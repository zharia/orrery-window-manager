//! Ownership boundary for one generation of the DRM/GBM/EGL resource graph.
//!
//! This module owns generation-local outputs, renderer and pending-frame state.
//! Cross-generation replacement is orchestrated by `hardware_probe`; field order
//! ensures outputs and renderer are dropped before GBM and DRM resources.

use std::{
    error::Error,
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

use crate::wayland_server::MappedToplevel;

use smithay::{
    backend::{
        allocator::{
            dmabuf::AsDmabuf,
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
            Buffer, Fourcc, Modifier,
        },
        drm::{DrmDevice, DrmDeviceFd, DrmDeviceNotifier, DrmSurface, GbmBufferedSurface},
        egl::{context::EGLContext, EGLDisplay},
        renderer::{
            element::{
                surface::{render_elements_from_surface_tree, WaylandSurfaceRenderElement},
                Kind,
            },
            gles::{GlesRenderer, GlesTexture},
            utils::draw_render_elements,
            Bind, Color32F, Frame, ImportMem, Renderer, Unbind,
        },
        session::{libseat::LibSeatSession, Session},
    },
    reexports::{
        drm::control::{connector, crtc, encoder, Device, Mode},
        rustix::fs::OFlags,
    },
    utils::{Buffer as BufferCoord, DeviceFd, Physical, Rectangle, Size, Transform},
};

/// A cursor image imported into the generation-owned GLES renderer.
#[derive(Debug)]
struct CursorSprite {
    texture: GlesTexture,
    hotspot: (i32, i32),
}

/// Load the requested Xcursor theme's default arrow, preserving artwork and hotspot.
fn load_cursor_sprite(renderer: &mut GlesRenderer) -> Result<Option<CursorSprite>, Box<dyn Error>> {
    let theme_name =
        std::env::var("ORRERY_CURSOR_THEME").unwrap_or_else(|_| "Simp1e Nord".to_owned());
    let theme_candidates = [
        theme_name.as_str(),
        "Simp1e-Nord",
        "Simp1e Nord Dark",
        "Simp1e-Nord-Dark",
    ];
    let resolved = theme_candidates.iter().find_map(|candidate| {
        let theme = xcursor::CursorTheme::load(candidate);
        ["left_ptr", "default", "arrow"]
            .iter()
            .find_map(|name| theme.load_icon(name))
            .map(|path| ((*candidate).to_owned(), path))
    });
    let Some((theme_name, icon_path)) = resolved else {
        eprintln!(
            "Cursor theme unavailable: {theme_name:?}; install Simp1e Nord or set ORRERY_CURSOR_THEME"
        );
        return Ok(None);
    };

    let bytes = fs::read(&icon_path)?;
    let mut images = xcursor::parser::parse_xcursor(&bytes)
        .ok_or_else(|| format!("invalid Xcursor image: {}", icon_path.display()))?;
    let image = images
        .drain(..)
        .min_by_key(|image| {
            if image.size >= 48 {
                (0_u8, image.size - 48)
            } else {
                (1_u8, 48 - image.size)
            }
        })
        .ok_or("Xcursor arrow contains no image frames")?;
    let width = i32::try_from(image.width)?;
    let height = i32::try_from(image.height)?;
    if width <= 0 || height <= 0 {
        return Err("Xcursor arrow has invalid dimensions".into());
    }
    let texture = renderer.import_memory(
        &image.pixels_rgba,
        Fourcc::Abgr8888,
        Size::<i32, BufferCoord>::from((width, height)),
        true,
    )?;
    println!(
        "Cursor theme loaded: theme={theme_name:?} asset={} image={}x{} nominal={} hotspot={},{}",
        icon_path.display(),
        width,
        height,
        image.size,
        image.xhot,
        image.yhot
    );
    Ok(Some(CursorSprite {
        texture,
        hotspot: (i32::try_from(image.xhot)?, i32::try_from(image.yhot)?),
    }))
}

/// Draw the selected Xcursor image; use the procedural diagnostic pointer only
/// when the requested theme is not installed.
fn draw_mouse_cursor<F: Frame<TextureId = GlesTexture>>(
    frame: &mut F,
    size: Size<i32, Physical>,
    position: (f64, f64),
    sprite: Option<&CursorSprite>,
) -> Result<(), F::Error> {
    // Inclusive horizontal spans for a 24x32 pointer silhouette. The wider
    // head narrows into a swept handle, giving the cursor a recognisable arrow
    // shape without relying on texture uploads or renderer-specific primitives.
    const SPANS: [(i32, i32); 32] = [
        (0, 1),
        (0, 3),
        (0, 4),
        (0, 6),
        (0, 7),
        (0, 9),
        (0, 10),
        (0, 12),
        (0, 14),
        (0, 15),
        (0, 17),
        (0, 18),
        (0, 20),
        (0, 22),
        (0, 24),
        (0, 24),
        (0, 12),
        (0, 12),
        (0, 11),
        (0, 10),
        (0, 10),
        (0, 9),
        (0, 8),
        (0, 8),
        (7, 9),
        (8, 10),
        (9, 11),
        (10, 12),
        (11, 13),
        (12, 14),
        (13, 15),
        (14, 16),
    ];
    let scale = (size.w / 1920).clamp(1, 4);
    let cursor_width = 24 * scale;
    let cursor_height = 32 * scale;
    let x = ((position.0.clamp(0.0, 1.0) * f64::from(size.w)).round() as i32)
        .clamp(0, (size.w - cursor_width).max(0));
    let y = ((position.1.clamp(0.0, 1.0) * f64::from(size.h)).round() as i32)
        .clamp(0, (size.h - cursor_height).max(0));

    for (row, (first, last)) in SPANS.iter().copied().enumerate() {
        let row_y = y + row as i32 * scale;
        let left = x + first * scale;
        let width = (last - first + 1) * scale;

        // Soft-offset shadow separates the pointer from both light and dark
        // content; the graphite keyline preserves its silhouette.
        frame.clear(
            Color32F::new(0.0, 0.0, 0.0, 0.58),
            &[Rectangle::new(
                (left + scale, row_y + scale).into(),
                (width + 2 * scale, scale).into(),
            )],
        )?;
        frame.clear(
            Color32F::new(0.012, 0.025, 0.045, 1.0),
            &[Rectangle::new(
                (left - scale, row_y - scale).into(),
                (width + 2 * scale, 3 * scale).into(),
            )],
        )?;
        frame.clear(
            Color32F::new(0.94, 0.97, 1.0, 1.0),
            &[Rectangle::new((left, row_y).into(), (width, scale).into())],
        )?;

        // A fine cyan inlay follows the arrow's inner spine. It is intentionally
        // short enough not to compete with the cursor's white leading edge.
        if (3..=18).contains(&row) {
            frame.clear(
                Color32F::new(0.18, 0.82, 1.0, 1.0),
                &[Rectangle::new(
                    (left + 3 * scale, row_y).into(),
                    (scale, scale).into(),
                )],
            )?;
        }
    }

    // Keep the proven GLES clear-based pointer underneath the theme texture.
    // This is intentional: some driver/renderer combinations accept imported
    // Xcursor textures but fail to composite them reliably. The fallback makes
    // pointer visibility deterministic while the themed sprite is drawn above it.
    if let Some(sprite) = sprite {
        let pointer_x = (position.0.clamp(0.0, 1.0) * f64::from(size.w)).round() as i32;
        let pointer_y = (position.1.clamp(0.0, 1.0) * f64::from(size.h)).round() as i32;
        let origin = (pointer_x - sprite.hotspot.0, pointer_y - sprite.hotspot.1);
        frame.render_texture_at(
            &sprite.texture,
            origin.into(),
            1,
            1.0,
            Transform::Normal,
            &[Rectangle::from_size(size)],
            &[],
            1.0,
        )?;
    }
    Ok(())
}

/// Stable configured selector and transient identities for one resource generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedDrmDevice {
    configured_path: PathBuf,
    resolved_node_path: PathBuf,
    discovered_device_id: libc::dev_t,
    generation: u64,
}

impl SelectedDrmDevice {
    pub fn new(
        configured_path: PathBuf,
        resolved_node_path: PathBuf,
        discovered_device_id: libc::dev_t,
        generation: u64,
    ) -> Self {
        Self {
            configured_path,
            resolved_node_path,
            discovered_device_id,
            generation,
        }
    }

    pub fn configured_path(&self) -> &std::path::Path {
        &self.configured_path
    }

    pub fn resolved_node_path(&self) -> &std::path::Path {
        &self.resolved_node_path
    }

    pub fn discovered_device_id(&self) -> libc::dev_t {
        self.discovered_device_id
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }
}

/// One owned output surface within a DRM resource generation.
///
/// Constructing this object claims Smithay's primary plane but does not commit
/// a modeset. The surface is dropped before GBM and DRM during generation teardown.
#[derive(Debug)]
enum ManagedOutputSurface {
    Unbuffered(DrmSurface),
    Buffered(GbmBufferedSurface<GbmAllocator<DrmDeviceFd>, u64>),
}

impl ManagedOutputSurface {
    fn drm_surface(&self) -> &DrmSurface {
        match self {
            Self::Unbuffered(surface) => surface,
            Self::Buffered(surface) => surface.surface(),
        }
    }

    fn is_buffered(&self) -> bool {
        matches!(self, Self::Buffered(_))
    }

    fn frame_submitted(&mut self) -> Result<Option<u64>, Box<dyn Error>> {
        match self {
            Self::Unbuffered(_) => Ok(None),
            Self::Buffered(surface) => Ok(surface.frame_submitted()?),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct PendingFrame {
    id: u64,
    queued_at: Instant,
}

fn pending_frame_expired(queued_at: Instant, now: Instant, timeout: Duration) -> bool {
    now.saturating_duration_since(queued_at) >= timeout
}

fn reconcile_pending_frame(
    pending: Option<PendingFrame>,
    completed: Option<u64>,
) -> Result<(Option<PendingFrame>, Option<u64>), String> {
    match (pending, completed) {
        (Some(pending), Some(frame_id)) if frame_id == pending.id => Ok((None, Some(frame_id))),
        (Some(pending), Some(frame_id)) => Err(format!(
            "GBM completion identifier mismatch: surface={frame_id}, owner={}",
            pending.id
        )),
        (None, Some(frame_id)) => Err(format!(
            "GBM returned unexpected completed frame {frame_id}"
        )),
        (Some(pending), None) => Ok((Some(pending), None)),
        (None, None) => Ok((None, None)),
    }
}

#[derive(Debug)]
pub struct ManagedDrmOutput {
    connector: connector::Handle,
    encoder: encoder::Handle,
    crtc: crtc::Handle,
    mode: Mode,
    surface: ManagedOutputSurface,
    pending_frame: Option<PendingFrame>,
}

impl ManagedDrmOutput {
    pub fn connector(&self) -> connector::Handle {
        self.connector
    }

    pub fn encoder(&self) -> encoder::Handle {
        self.encoder
    }

    pub fn crtc(&self) -> crtc::Handle {
        self.crtc
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn surface(&self) -> &DrmSurface {
        self.surface.drm_surface()
    }

    pub fn is_buffered(&self) -> bool {
        self.surface.is_buffered()
    }

    fn frame_submitted(&mut self) -> Result<Option<u64>, Box<dyn Error>> {
        let completed = self.surface.frame_submitted()?;
        let (pending, completed) = reconcile_pending_frame(self.pending_frame, completed)
            .map_err(|error| format!("{error} for CRTC {:?}", self.crtc))?;
        self.pending_frame = pending;
        Ok(completed)
    }
}

fn output_surface_conflict(
    existing: &[(u32, u32)],
    connector_id: u32,
    crtc_id: u32,
) -> Option<&'static str> {
    if existing
        .iter()
        .any(|(existing_connector, _)| *existing_connector == connector_id)
    {
        Some("connector already has an owned output surface")
    } else if existing
        .iter()
        .any(|(_, existing_crtc)| *existing_crtc == crtc_id)
    {
        Some("CRTC already has an owned output surface")
    } else {
        None
    }
}

/// Owns one initialised DRM/GBM resource generation.
///
/// Fields are declared allocator → DRM → libseat weak handle. The calloop
/// libseat notifier retains the strong session implementation and must outlive
/// this owner during orderly teardown.
pub struct DrmResourceOwner {
    // Drop output surfaces and renderer/context/display before GBM/DRM resources.
    outputs: Vec<ManagedDrmOutput>,
    renderer: Option<GlesRenderer>,
    gbm: GbmDevice<DrmDeviceFd>,
    drm: DrmDevice,
    session: LibSeatSession,
    identity: SelectedDrmDevice,
    next_frame_id: u64,
    cursor_sprite: Option<CursorSprite>,
}

impl DrmResourceOwner {
    pub fn acquire(
        mut session: LibSeatSession,
        identity: SelectedDrmDevice,
    ) -> Result<(Self, DrmDeviceNotifier), Box<dyn Error>> {
        if !session.is_active() {
            return Err("libseat session became inactive before DRM acquisition".into());
        }

        println!(
            "DRM acquisition stage: libseat open path={}",
            identity.resolved_node_path.display()
        );
        let fd = session
            .open(
                &identity.resolved_node_path,
                OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK,
            )
            .map_err(|error| {
                format!(
                    "DRM acquisition stage 'libseat session.open' failed for {}: {error}",
                    identity.resolved_node_path.display()
                )
            })?;
        // Smithay 0.4.4 attempts DRM master acquisition inside
        // DrmDeviceFd::new and records the result in private state. Do not
        // issue a second SET_MASTER here: libseat may pass an FD opened by
        // logind/seatd, for which the kernel can reject a second caller-PID
        // SET_MASTER with EACCES even when no client currently reports master.
        // Keep device/GBM initialisation independent from KMS master status;
        // actual modeset/commit operations remain the authoritative KMS test.
        println!(
            "DRM acquisition stage: Smithay DrmDeviceFd::new (includes initial master attempt)"
        );
        let drm_fd = DrmDeviceFd::new(DeviceFd::from(fd));

        // Do not disable connectors in the diagnostic path.
        println!("DRM acquisition stage: Smithay DrmDevice::new");
        let (drm, notifier) = DrmDevice::new(drm_fd.clone(), false).map_err(|error| {
            format!("DRM acquisition stage 'Smithay DrmDevice::new' failed: {error}")
        })?;

        println!("DRM acquisition stage: GBM device initialisation");
        let gbm = GbmDevice::new(drm_fd).map_err(|error| {
            format!("DRM acquisition stage 'GBM device initialisation' failed: {error}")
        })?;

        Ok((
            Self {
                outputs: Vec::new(),
                renderer: None,
                gbm,
                drm,
                session,
                identity,
                next_frame_id: 1,
                cursor_sprite: None,
            },
            notifier,
        ))
    }

    pub fn drm(&self) -> &DrmDevice {
        &self.drm
    }

    /// Initialise a renderer against this generation's GBM device.
    ///
    /// The renderer owns its EGL context, which in turn retains the EGL display
    /// and its native GBM device reference. Keeping it inside the generation
    /// ensures it is destroyed before the underlying GBM/DRM descriptors.
    pub fn initialize_renderer(&mut self) -> Result<(), Box<dyn Error>> {
        if self.renderer.is_some() {
            return Err("EGL/GLES renderer is already initialised for this generation".into());
        }

        println!("DRM acquisition stage: EGL display initialisation");
        let display = unsafe { EGLDisplay::new(self.gbm.clone()) }
            .map_err(|error| format!("EGL display initialisation failed: {error}"))?;
        println!("DRM acquisition stage: EGL context initialisation");
        let context = EGLContext::new(&display)
            .map_err(|error| format!("EGL context initialisation failed: {error}"))?;
        println!("DRM acquisition stage: Smithay GLES renderer initialisation");
        let mut renderer = unsafe { GlesRenderer::new(context) }
            .map_err(|error| format!("Smithay GLES renderer initialisation failed: {error}"))?;
        let cursor_sprite = load_cursor_sprite(&mut renderer)?;
        let formats = renderer.egl_context().dmabuf_render_formats();
        println!(
            "EGL/GLES renderer initialised: dmabuf_render_formats={}",
            formats.iter().count()
        );
        self.cursor_sprite = cursor_sprite;
        self.renderer = Some(renderer);
        Ok(())
    }

    pub fn output_surfaces(&self) -> &[ManagedDrmOutput] {
        &self.outputs
    }

    /// Render and queue one deterministic diagnostic frame on every buffered output.
    ///
    /// The first queue on a newly-created Smithay surface applies its pending
    /// modeset; later queues use page flips. Completion is retired by handle_vblank.
    pub fn render_diagnostic_frames(
        &mut self,
        cursor_position: (f64, f64),
    ) -> Result<usize, Box<dyn Error>> {
        Ok(self
            .render_diagnostic_frames_for(None, cursor_position)?
            .len())
    }

    /// Queue the next diagnostic frame only for the output that just completed.
    pub fn render_diagnostic_frame_for_crtc(
        &mut self,
        crtc: crtc::Handle,
        cursor_position: (f64, f64),
    ) -> Result<Option<u64>, Box<dyn Error>> {
        Ok(self
            .render_diagnostic_frames_for(Some(crtc), cursor_position)?
            .into_iter()
            .next())
    }

    /// Render mapped Wayland surface trees into the selected output's GBM buffer.
    /// This is a first content path: every mapped toplevel is placed at the origin;
    /// workspace geometry, stacking policy and damage tracking are still pending.
    pub fn render_client_frame_for_crtc(
        &mut self,
        crtc: crtc::Handle,
        surfaces: &[MappedToplevel],
        cursor_position: (f64, f64),
    ) -> Result<Option<u64>, Box<dyn Error>> {
        let renderer = self
            .renderer
            .as_mut()
            .ok_or("cannot render client surfaces without an EGL/GLES renderer")?;

        for output in &mut self.outputs {
            if output.crtc != crtc {
                continue;
            }
            let ManagedOutputSurface::Buffered(buffered) = &mut output.surface else {
                return Ok(None);
            };
            if output.pending_frame.is_some() {
                return Err(format!(
                    "refusing to queue a client frame before CRTC {crtc:?} retires its pending frame"
                ).into());
            }

            let frame_id = self.next_frame_id;
            self.next_frame_id = self
                .next_frame_id
                .checked_add(1)
                .ok_or("client frame identifier exhausted")?;
            // Import and construct surface elements before creating the frame,
            // because the frame borrows the GLES renderer mutably.
            let mut elements: Vec<WaylandSurfaceRenderElement<GlesRenderer>> = Vec::new();
            for toplevel in surfaces {
                elements.extend(render_elements_from_surface_tree(
                    renderer,
                    &toplevel.surface,
                    toplevel.location,
                    1.0,
                    1.0,
                    Kind::Unspecified,
                ));
            }

            let (dmabuf, _age) = buffered.next_buffer()?;
            renderer.bind(dmabuf.clone())?;
            let size = Size::<i32, Physical>::from((
                output.mode.size().0 as i32,
                output.mode.size().1 as i32,
            ));
            let mut frame = renderer.render(size, Transform::Normal)?;
            let full = Rectangle::from_size(size);
            frame.clear(Color32F::new(0.025, 0.055, 0.10, 1.0), &[full])?;
            draw_render_elements::<GlesRenderer, f64, WaylandSurfaceRenderElement<GlesRenderer>>(
                &mut frame,
                1.0,
                &elements,
                &[full],
            )?;
            draw_mouse_cursor(
                &mut frame,
                size,
                cursor_position,
                self.cursor_sprite.as_ref(),
            )?;

            let sync = frame.finish()?;
            renderer.unbind()?;
            buffered.queue_buffer(Some(sync), None, frame_id)?;
            output.pending_frame = Some(PendingFrame {
                id: frame_id,
                queued_at: Instant::now(),
            });
            println!(
                "DRM: queued client-scene frame={frame_id} crtc={crtc:?} mapped_toplevels={} size={}x{}",
                surfaces.len(), size.w, size.h
            );
            return Ok(Some(frame_id));
        }
        Ok(None)
    }

    fn render_diagnostic_frames_for(
        &mut self,
        crtc_filter: Option<crtc::Handle>,
        cursor_position: (f64, f64),
    ) -> Result<Vec<u64>, Box<dyn Error>> {
        let renderer = self
            .renderer
            .as_mut()
            .ok_or("cannot render diagnostic frames without an EGL/GLES renderer")?;
        let mut submitted = Vec::new();

        for output in &mut self.outputs {
            if crtc_filter.is_some_and(|crtc| output.crtc != crtc) {
                continue;
            }
            let ManagedOutputSurface::Buffered(surface) = &mut output.surface else {
                continue;
            };

            let frame_id = self.next_frame_id;
            self.next_frame_id = self
                .next_frame_id
                .checked_add(1)
                .ok_or("diagnostic frame identifier exhausted")?;

            if output.pending_frame.is_some() {
                return Err(format!(
                    "refusing to queue a second diagnostic frame before CRTC {:?} completes its pending frame",
                    output.crtc
                )
                .into());
            }

            let (dmabuf, _age) = surface.next_buffer()?;
            renderer.bind(dmabuf.clone())?;
            let size = Size::<i32, Physical>::from((
                output.mode.size().0 as i32,
                output.mode.size().1 as i32,
            ));
            let mut frame = renderer.render(size, Transform::Normal)?;
            let full = Rectangle::from_size(size);
            frame.clear(Color32F::new(0.025, 0.055, 0.10, 1.0), &[full])?;

            // A simple 3x5 bitmap numeral makes the frame identifier visible
            // without introducing a font, texture atlas or extra renderer path.
            let pixel = (size.w / 100).min(size.h / 60).max(2);
            let digit_rows = |digit: u8| -> [u8; 5] {
                match digit {
                    0 => [0b111, 0b101, 0b101, 0b101, 0b111],
                    1 => [0b010, 0b110, 0b010, 0b010, 0b111],
                    2 => [0b111, 0b001, 0b111, 0b100, 0b111],
                    3 => [0b111, 0b001, 0b111, 0b001, 0b111],
                    4 => [0b101, 0b101, 0b111, 0b001, 0b001],
                    5 => [0b111, 0b100, 0b111, 0b001, 0b111],
                    6 => [0b111, 0b100, 0b111, 0b101, 0b111],
                    7 => [0b111, 0b001, 0b010, 0b010, 0b010],
                    8 => [0b111, 0b101, 0b111, 0b101, 0b111],
                    _ => [0b111, 0b101, 0b111, 0b001, 0b111],
                }
            };
            let label = frame_id.to_string();
            let max_digits = (size.w / (pixel * 4)).max(1) as usize;
            let visible_digits = &label[label.len().saturating_sub(max_digits)..];
            let label_width = visible_digits.len() as i32 * pixel * 4 - pixel;
            let origin_x = ((size.w - label_width) / 2).max(0);
            let origin_y = ((size.h - pixel * 5) / 2).max(0);
            for (digit_index, character) in visible_digits.chars().enumerate() {
                let digit = character.to_digit(10).unwrap_or(0) as u8;
                for (row, bits) in digit_rows(digit).into_iter().enumerate() {
                    for column in 0..3 {
                        if bits & (1 << (2 - column)) == 0 {
                            continue;
                        }
                        let rect = Rectangle::new(
                            (
                                origin_x + digit_index as i32 * pixel * 4 + column * pixel,
                                origin_y + row as i32 * pixel,
                            )
                                .into(),
                            (pixel, pixel).into(),
                        );
                        frame.clear(Color32F::new(0.25, 0.78, 0.96, 1.0), &[rect])?;
                    }
                }
            }

            // A restrained reticle and edge markers expose orientation and
            // gross clipping while keeping the frame legible at low resolution.
            let marker = (size.w / 40).min(size.h / 40).max(2);
            let centre_x = size.w / 2;
            let centre_y = size.h / 2;
            for (x, y, width, height) in [
                (marker * 3, marker * 3, marker * 8, marker),
                (marker * 3, size.h - marker * 4, marker * 8, marker),
                (size.w - marker * 11, marker * 3, marker * 8, marker),
                (
                    size.w - marker * 11,
                    size.h - marker * 4,
                    marker * 8,
                    marker,
                ),
                (
                    centre_x - marker * 8,
                    centre_y + pixel * 4,
                    marker * 16,
                    marker,
                ),
            ] {
                let rect = Rectangle::new((x, y).into(), (width, height).into());
                frame.clear(Color32F::new(0.08, 0.42, 0.58, 1.0), &[rect])?;
            }
            draw_mouse_cursor(
                &mut frame,
                size,
                cursor_position,
                self.cursor_sprite.as_ref(),
            )?;
            let sync = frame.finish()?;
            renderer.unbind()?;

            surface.queue_buffer(Some(sync), None, frame_id)?;
            output.pending_frame = Some(PendingFrame {
                id: frame_id,
                queued_at: Instant::now(),
            });
            println!(
                "DRM: queued diagnostic frame={frame_id} crtc={:?} size={}x{}",
                output.crtc,
                output.mode.size().0,
                output.mode.size().1
            );
            submitted.push(frame_id);
        }

        Ok(submitted)
    }
    /// Retire a queued GBM buffer after its matching DRM page-flip/vblank event.
    ///
    /// Returns the frame identifiers that transitioned from pending to current.
    /// A vblank without a queued buffer is valid and does not advance the swapchain.
    pub fn handle_vblank(&mut self, crtc: crtc::Handle) -> Result<Vec<u64>, Box<dyn Error>> {
        let mut completed = Vec::new();
        for output in self.outputs.iter_mut().filter(|output| output.crtc == crtc) {
            if let Some(frame_id) = output.frame_submitted()? {
                completed.push(frame_id);
            }
        }
        Ok(completed)
    }

    /// Return queued frames that have exceeded the allowed completion interval.
    pub fn expired_pending_frames(
        &self,
        now: Instant,
        timeout: Duration,
    ) -> Vec<(crtc::Handle, u64)> {
        self.outputs
            .iter()
            .filter_map(|output| {
                output.pending_frame.and_then(|pending| {
                    pending_frame_expired(pending.queued_at, now, timeout)
                        .then_some((output.crtc, pending.id))
                })
            })
            .collect()
    }

    /// Construct and retain an output surface after validating the selected
    /// connector/encoder/CRTC/mode tuple against the current DRM snapshot.
    ///
    /// This claims Smithay's primary plane in-process but does not call
    /// DrmSurface::commit and therefore does not apply a KMS modeset.
    pub fn create_output_surface(
        &mut self,
        connector: connector::Handle,
        encoder: encoder::Handle,
        crtc: crtc::Handle,
        mode: Mode,
    ) -> Result<(), Box<dyn Error>> {
        if !self.drm.is_active() {
            return Err("cannot create an output surface while DRM is inactive".into());
        }

        let existing: Vec<(u32, u32)> = self
            .outputs
            .iter()
            .map(|output| (u32::from(output.connector), u32::from(output.crtc)))
            .collect();
        if let Some(reason) =
            output_surface_conflict(&existing, u32::from(connector), u32::from(crtc))
        {
            return Err(reason.into());
        }

        let resources = self.drm.resource_handles()?;
        if !resources.crtcs().contains(&crtc) {
            return Err("selected CRTC is absent from the current DRM resource snapshot".into());
        }

        let connector_info = self.drm.get_connector(connector, false)?;
        if connector_info.state() != smithay::reexports::drm::control::connector::State::Connected {
            return Err("selected connector is not connected".into());
        }
        if !connector_info.encoders().contains(&encoder) {
            return Err("selected encoder is not advertised by the connector".into());
        }
        if !connector_info.modes().contains(&mode) {
            return Err("selected mode is not advertised by the connector".into());
        }

        let encoder_info = self.drm.get_encoder(encoder)?;
        if !resources
            .filter_crtcs(encoder_info.possible_crtcs())
            .contains(&crtc)
        {
            return Err("selected encoder is not compatible with the CRTC".into());
        }

        let surface = self.drm.create_surface(crtc, mode, &[connector])?;
        let surface = if let Some(renderer) = self.renderer.as_ref() {
            // Keep the initial format policy deliberately conservative and
            // deterministic. Smithay tests candidates in order against both
            // the primary plane and EGL renderer modifier sets.
            let renderer_formats = renderer
                .egl_context()
                .dmabuf_render_formats()
                .iter()
                .copied()
                .collect::<Vec<_>>();
            let allocator = GbmAllocator::new(
                self.gbm.clone(),
                GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT,
            );
            ManagedOutputSurface::Buffered(GbmBufferedSurface::new(
                surface,
                allocator,
                &[
                    Fourcc::Abgr2101010,
                    Fourcc::Argb2101010,
                    Fourcc::Abgr8888,
                    Fourcc::Argb8888,
                ],
                renderer_formats,
            )?)
        } else {
            ManagedOutputSurface::Unbuffered(surface)
        };
        self.outputs.push(ManagedDrmOutput {
            connector,
            encoder,
            crtc,
            mode,
            surface,
            pending_frame: None,
        });
        Ok(())
    }

    pub fn identity(&self) -> &SelectedDrmDevice {
        &self.identity
    }

    /// Clone the weak session handle while the registered libseat notifier
    /// continues to own the strong session implementation.
    pub fn session_handle(&self) -> LibSeatSession {
        self.session.clone()
    }

    pub fn pause(&mut self) {
        self.drm.pause();
    }

    pub fn session_is_active(&self) -> bool {
        self.session.is_active()
    }

    pub fn gbm_device(&self) -> &GbmDevice<DrmDeviceFd> {
        &self.gbm
    }

    /// Allocate and export a small GBM buffer from this exact resource generation.
    ///
    /// This is the first hardware step toward wgpu interop: it verifies that
    /// ORRERY can allocate a renderable BO on its selected GBM device and export
    /// the real plane metadata. It does not import the BO into wgpu or establish
    /// producer/consumer synchronization.
    pub fn probe_gbm_export(&self) -> Result<(), Box<dyn Error>> {
        println!("DRM acquisition stage: GBM renderable buffer allocation");
        let mut allocator = GbmAllocator::new(self.gbm.clone(), GbmBufferFlags::RENDERING);
        let buffer = allocator
            .create_buffer_with_flags(
                64,
                64,
                Fourcc::Argb8888,
                &[Modifier::Linear, Modifier::Invalid],
                GbmBufferFlags::RENDERING,
            )
            .map_err(|error| format!("GBM renderable buffer allocation failed: {error}"))?;
        println!("DRM acquisition stage: GBM DMA-BUF export");
        let dmabuf = buffer
            .export()
            .map_err(|error| format!("GBM DMA-BUF export failed: {error}"))?;

        if dmabuf.num_planes() != 1 {
            return Err(format!(
                "wgpu GLES prototype currently requires one DMA-BUF plane; allocation has {}",
                dmabuf.num_planes()
            )
            .into());
        }

        let size = dmabuf.size();
        let format = dmabuf.format();
        let stride = dmabuf
            .strides()
            .next()
            .ok_or("DMA-BUF plane stride missing")?;
        let offset = dmabuf
            .offsets()
            .next()
            .ok_or("DMA-BUF plane offset missing")?;
        let fd = dmabuf.handles().next().ok_or("DMA-BUF plane FD missing")?;
        // Touch the borrowed FD to ensure the export is live while the BO is
        // retained. The GBM buffer and Dmabuf remain in scope through reporting.
        let raw_fd = std::os::fd::AsRawFd::as_raw_fd(&fd);

        println!(
            "GBM export probe: generation={} node={} size={}x{} fourcc={:?} modifier={:?} planes={} stride={} offset={} fd_valid={} node_hint={:?}",
            self.identity.generation(),
            self.identity.resolved_node_path().display(),
            size.w,
            size.h,
            format.code,
            format.modifier,
            dmabuf.num_planes(),
            stride,
            offset,
            raw_fd >= 0,
            dmabuf.node()
        );
        if raw_fd < 0 {
            return Err("GBM exported an invalid DMA-BUF file descriptor".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::SelectedDrmDevice;
    use std::path::PathBuf;

    #[test]
    fn output_surface_registry_rejects_duplicate_connector() {
        assert_eq!(
            super::output_surface_conflict(&[(10, 20)], 10, 30),
            Some("connector already has an owned output surface")
        );
    }

    #[test]
    fn output_surface_registry_rejects_duplicate_crtc() {
        assert_eq!(
            super::output_surface_conflict(&[(10, 20)], 11, 20),
            Some("CRTC already has an owned output surface")
        );
    }

    #[test]
    fn output_surface_registry_accepts_independent_connector_and_crtc() {
        assert_eq!(super::output_surface_conflict(&[(10, 20)], 11, 21), None);
    }

    #[test]
    fn matching_frame_completion_clears_pending_identity() {
        use std::time::Instant;

        let pending = super::PendingFrame {
            id: 42,
            queued_at: Instant::now(),
        };
        let (remaining, completed) =
            super::reconcile_pending_frame(Some(pending), Some(42)).unwrap();

        assert!(remaining.is_none());
        assert_eq!(completed, Some(42));
    }

    #[test]
    fn unrelated_vblank_preserves_pending_identity() {
        use std::time::Instant;

        let pending = super::PendingFrame {
            id: 42,
            queued_at: Instant::now(),
        };
        let (remaining, completed) = super::reconcile_pending_frame(Some(pending), None).unwrap();

        assert_eq!(remaining.map(|frame| frame.id), Some(42));
        assert!(completed.is_none());
    }

    #[test]
    fn mismatched_completion_identifier_is_rejected() {
        use std::time::Instant;

        let pending = super::PendingFrame {
            id: 42,
            queued_at: Instant::now(),
        };
        assert!(super::reconcile_pending_frame(Some(pending), Some(43)).is_err());
    }

    #[test]
    fn completion_without_an_owned_pending_frame_is_rejected() {
        assert!(super::reconcile_pending_frame(None, Some(42)).is_err());
    }

    #[test]
    fn empty_vblank_without_pending_frame_is_a_noop() {
        let (remaining, completed) = super::reconcile_pending_frame(None, None).unwrap();
        assert!(remaining.is_none());
        assert!(completed.is_none());
    }

    #[test]
    fn pending_frame_deadline_uses_monotonic_elapsed_time() {
        use std::time::{Duration, Instant};

        let queued_at = Instant::now();
        let timeout = Duration::from_secs(3);

        assert!(!super::pending_frame_expired(
            queued_at,
            queued_at + Duration::from_millis(2999),
            timeout
        ));
        assert!(super::pending_frame_expired(
            queued_at,
            queued_at + timeout,
            timeout
        ));
        assert!(!super::pending_frame_expired(
            queued_at,
            queued_at - Duration::from_millis(1),
            timeout
        ));
    }

    #[test]
    fn configured_selector_is_preserved_separately_from_resolved_node() {
        let identity = SelectedDrmDevice::new(
            PathBuf::from("/dev/dri/by-path/pci-0000:01:00.0-card"),
            PathBuf::from("/dev/dri/card1"),
            0x1234,
            7,
        );

        assert_eq!(
            identity.configured_path(),
            std::path::Path::new("/dev/dri/by-path/pci-0000:01:00.0-card")
        );
        assert_eq!(
            identity.resolved_node_path(),
            std::path::Path::new("/dev/dri/card1")
        );
        assert_eq!(identity.discovered_device_id(), 0x1234);
        assert_eq!(identity.generation(), 7);
    }
}
