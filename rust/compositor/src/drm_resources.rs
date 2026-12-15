//! Ownership boundary for one generation of the DRM/GBM/EGL resource graph.
//!
//! This module owns generation-local outputs, renderer and pending-frame state.
//! Cross-generation replacement is orchestrated by `hardware_probe`; field order
//! ensures outputs and renderer are dropped before GBM and DRM resources.

use std::{
    collections::HashMap,
    error::Error,
    fs::File,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use crate::{matrix_rain::MatrixTransitionSample, wayland_server::MappedToplevel};
use orrery_compositor::origami::{CameraProjection, FacetPose};

use smithay::{
    backend::{
        allocator::{
            dmabuf::{AsDmabuf, Dmabuf},
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
            Buffer, Fourcc, Modifier,
        },
        drm::{DrmDevice, DrmDeviceFd, DrmDeviceNotifier, DrmSurface, GbmBufferedSurface},
        egl::{context::EGLContext, fence::EGLFence, EGLDisplay},
        renderer::{
            element::{
                surface::{
                    render_elements_from_surface_tree, WaylandSurfaceRenderElement,
                    WaylandSurfaceTexture,
                },
                Element, Kind,
            },
            gles::{
                GlesPixelProgram, GlesRenderer, GlesTexProgram, GlesTexture, Uniform, UniformName,
                UniformType, UniformValue,
            },
            sync::SyncPoint,
            Bind, Color32F, ExportMem, Frame, ImportDma, Offscreen, Renderer, TextureMapping,
            Unbind,
        },
        session::{libseat::LibSeatSession, Session},
    },
    reexports::{
        drm::control::{connector, crtc, encoder, Device, Mode},
        drm::Device as DrmDeviceTrait,
        rustix::fs::OFlags,
        wayland_server::{protocol::wl_surface::WlSurface, Resource},
    },
    utils::{Buffer as BufferCoord, DeviceFd, Physical, Point, Rectangle, Scale, Size, Transform},
};

/// Opaque horizontal runs rasterised from the bundled SVG cursor.
///
/// Rendering these through the frame's scissored clear path avoids relying on
/// GLES memory-texture import/compositing for the system pointer.
#[derive(Debug, Clone, Copy)]
struct CursorRun {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    rgb: [u8; 3],
}

#[derive(Debug)]
struct CursorSprite {
    width: i32,
    height: i32,
    hotspot: (i32, i32),
    runs: Vec<CursorRun>,
}

/// Cached render elements for a toplevel. Wayland buffer imports and surface
/// tree traversal are repeated only when that surface tree commits or moves.
struct StartupHandoverImage {
    // Drop the imported texture before its backing DMA-BUF.
    texture: GlesTexture,
    _dmabuf: Dmabuf,
    size: Size<i32, BufferCoord>,
}

struct CachedSurfaceElements {
    surface: WlSurface,
    surface_revision: u64,
    location: (i32, i32),
    elements: Vec<WaylandSurfaceRenderElement<GlesRenderer>>,
}

/// Replace cached elements only when a mapped surface produces a usable tree.
///
/// A mapped XDG root can briefly yield no render elements while a client is
/// replacing or re-importing its committed buffer. Replacing a previously
/// visible tree with that empty result clears the client from the next full
/// output repaint, producing an intermittent flash of the compositor
/// background. An empty tree is therefore not accepted as a replacement for
/// a non-empty last-known-good tree. The caller leaves the cached revision
/// unchanged on rejection so a later dirty frame retries the import.
fn replace_cached_surface_elements<T>(current: &mut Vec<T>, next: Vec<T>) -> bool {
    if next.is_empty() && !current.is_empty() {
        return false;
    }
    *current = next;
    true
}

/// Project a surface corner directly through its owning facet's rigid frame.
/// The UI's vertical axis points towards the operator (+Z on the desk), while
/// facet V points away from the operator (-Z). Reversing the local V coordinate
/// keeps the application's top edge at the far side of the desk.
fn project_surface_corner(
    point: (f64, f64),
    window_centre: (f64, f64),
    facet_pose: FacetPose,
    facet_size: (f64, f64),
    camera: CameraProjection,
) -> Option<(f64, f64)> {
    let local = (point.0 - window_centre.0, point.1 - window_centre.1);
    let half_width = facet_size.0 * 0.5;
    let half_height = facet_size.1 * 0.5;
    let world = facet_pose.transform_point((half_width + local.0, half_height - local.1));
    let projected = camera.project_point(world)?;
    Some((
        f64::from(projected.position[0]),
        f64::from(projected.position[1]),
    ))
}

/// Solve the inverse homography mapping output-quad pixel coordinates to the
/// original app rectangle's unit UVs. The returned matrix is column-major GLSL.
fn inverse_homography_for_quad(
    quad: [(f64, f64); 4],
    bounds_origin: (i32, i32),
) -> Option<[f32; 9]> {
    let source_uv = [(0.0_f64, 0.0_f64), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let mut equations = [[0.0_f64; 9]; 8];
    for index in 0..4 {
        let x = quad[index].0 - f64::from(bounds_origin.0);
        let y = quad[index].1 - f64::from(bounds_origin.1);
        let (u, v) = source_uv[index];
        equations[index * 2] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
        equations[index * 2 + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
    }

    for column in 0..8 {
        let pivot = (column..8).max_by(|left, right| {
            equations[*left][column]
                .abs()
                .total_cmp(&equations[*right][column].abs())
        })?;
        if equations[pivot][column].abs() < 1.0e-10 {
            return None;
        }
        equations.swap(column, pivot);
        let divisor = equations[column][column];
        for entry in column..=8 {
            equations[column][entry] /= divisor;
        }
        for row in 0..8 {
            if row == column {
                continue;
            }
            let factor = equations[row][column];
            for entry in column..=8 {
                equations[row][entry] -= factor * equations[column][entry];
            }
        }
    }

    let solution: [f64; 8] = std::array::from_fn(|index| equations[index][8]);
    if solution
        .iter()
        .any(|value| !value.is_finite() || value.abs() > f64::from(f32::MAX))
    {
        return None;
    }
    let [a, b, c, d, e, f, g, h] = solution;
    Some([
        a as f32, d as f32, g as f32, b as f32, e as f32, h as f32, c as f32, f as f32, 1.0,
    ])
}

/// Render texture-backed Wayland elements through Smithay's normal texture
/// import, crop and buffer-transform path, replacing only the final quad map.
fn draw_projected_surface_elements(
    frame: &mut smithay::backend::renderer::gles::GlesFrame<'_>,
    shader: &GlesTexProgram,
    output_size: Size<i32, Physical>,
    toplevel: &MappedToplevel,
    elements: &[WaylandSurfaceRenderElement<GlesRenderer>],
) -> Result<(), Box<dyn Error>> {
    for element in elements {
        let geometry = element.geometry(Scale::from(1.0));
        if geometry.size.w <= 0 || geometry.size.h <= 0 {
            continue;
        }
        let (root_width, root_height) = toplevel
            .surface_size
            .unwrap_or((geometry.size.w, geometry.size.h));
        let window_centre = toplevel.facet_anchor.unwrap_or((
            f64::from(toplevel.location.0) + f64::from(root_width) * 0.5,
            f64::from(toplevel.location.1) + f64::from(root_height) * 0.5,
        ));
        let (_, yaw, pitch, zoom) = toplevel.workspace_pose;
        let Some(camera) = CameraProjection::new((output_size.w, output_size.h), yaw, pitch, zoom)
        else {
            continue;
        };
        // Do not translate the projected facet back to the window's old
        // 2D location: that cancels the fold transform and detaches the app.
        let left = f64::from(geometry.loc.x);
        let top = f64::from(geometry.loc.y);
        let right = left + f64::from(geometry.size.w);
        let bottom = top + f64::from(geometry.size.h);
        let quad = [
            project_surface_corner(
                (left, top),
                window_centre,
                toplevel.facet_pose,
                toplevel.facet_size,
                camera,
            ),
            project_surface_corner(
                (right, top),
                window_centre,
                toplevel.facet_pose,
                toplevel.facet_size,
                camera,
            ),
            project_surface_corner(
                (right, bottom),
                window_centre,
                toplevel.facet_pose,
                toplevel.facet_size,
                camera,
            ),
            project_surface_corner(
                (left, bottom),
                window_centre,
                toplevel.facet_pose,
                toplevel.facet_size,
                camera,
            ),
        ];
        let Some(quad) = quad.into_iter().collect::<Option<Vec<_>>>() else {
            continue;
        };
        let quad: [(f64, f64); 4] = quad
            .try_into()
            .map_err(|_| "invalid projected surface quad")?;
        let min_x = quad
            .iter()
            .map(|point| point.0)
            .fold(f64::INFINITY, f64::min);
        let min_y = quad
            .iter()
            .map(|point| point.1)
            .fold(f64::INFINITY, f64::min);
        let max_x = quad
            .iter()
            .map(|point| point.0)
            .fold(f64::NEG_INFINITY, f64::max);
        let max_y = quad
            .iter()
            .map(|point| point.1)
            .fold(f64::NEG_INFINITY, f64::max);
        let left = min_x
            .floor()
            .clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32;
        let top = min_y
            .floor()
            .clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32;
        let right = max_x.ceil().clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32;
        let bottom = max_y.ceil().clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32;
        let width = right.saturating_sub(left);
        let height = bottom.saturating_sub(top);
        if width <= 0 || height <= 0 {
            continue;
        }
        let destination = Rectangle::new(
            Point::<i32, Physical>::from((left, top)),
            Size::<i32, Physical>::from((width, height)),
        );
        let alpha = element.alpha() * toplevel.opacity;
        match element.texture() {
            WaylandSurfaceTexture::Texture(texture) => {
                let Some(inverse) = inverse_homography_for_quad(quad, (left, top)) else {
                    continue;
                };
                let uniforms = [
                    Uniform::new(
                        "u_inverse_homography",
                        UniformValue::Matrix3x3 {
                            matrices: vec![inverse],
                            transpose: false,
                        },
                    ),
                    Uniform::new(
                        "u_destination_size",
                        UniformValue::_2f(width as f32, height as f32),
                    ),
                ];
                let local_damage = [Rectangle::from_size(destination.size)];
                frame.render_texture_from_to(
                    texture,
                    element.src(),
                    destination,
                    &local_damage,
                    &[],
                    element.transform(),
                    alpha,
                    Some(shader),
                    &uniforms,
                )?;
            }
            WaylandSurfaceTexture::SolidColor(color) => {
                // Single-pixel protocol surfaces are rare; retain their colour
                // and alpha semantics until they share the texture warp path.
                frame.draw_solid(destination, &[destination], *color * alpha)?;
            }
        }
    }
    Ok(())
}

/// Identify Mesa and other common software rasterisers. ORRERY requires a
/// hardware-backed GLES renderer; silently running on a CPU rasteriser is
/// explicitly unsupported.
const GPU_FENCE_WAIT_TIMEOUT: Duration = Duration::from_millis(16);

/// Wait for GPU completion without allowing Smithay's DRM submission path to
/// fall back to an unbounded SyncPoint::wait(). A missing fence is already
/// complete; an unsupported fence type or timeout is a hard submission failure.
fn wait_for_gpu_completion(
    sync: &SyncPoint,
    frame_id: u64,
    frame_kind: &str,
) -> Result<(), String> {
    if let Some(fence) = sync.get::<EGLFence>() {
        return match fence.client_wait(Some(GPU_FENCE_WAIT_TIMEOUT), true) {
            Ok(true) => Ok(()),
            Ok(false) => Err(format!(
                "GPU completion fence timed out after {} ms; refusing to submit {frame_kind} frame={frame_id}",
                GPU_FENCE_WAIT_TIMEOUT.as_millis()
            )),
            Err(error) => Err(format!(
                "GPU completion fence wait failed for {frame_kind} frame={frame_id}: {error}; refusing KMS submission"
            )),
        };
    }

    if sync.contains_fence() {
        return Err(format!(
            "unsupported GPU fence type for {frame_kind} frame={frame_id}; refusing KMS submission rather than performing an unbounded wait"
        ));
    }

    Ok(())
}

fn is_software_renderer(renderer: &str) -> bool {
    let renderer = renderer.to_ascii_lowercase();
    [
        "llvmpipe",
        "softpipe",
        "swrast",
        "software rasterizer",
        "software renderer",
    ]
    .iter()
    .any(|needle| renderer.contains(needle))
}

/// Write a tightly-packed RGBA framebuffer as a top-down 32-bit BMP.
///
/// BMP stores pixels as BGRA. A negative height marks the image top-down.
fn write_screenshot_bmp(
    path: &Path,
    width: u32,
    height: u32,
    rgba: &[u8],
    framebuffer_flipped: bool,
) -> Result<(), Box<dyn Error>> {
    let row_bytes = width.checked_mul(4).ok_or("screenshot row size overflow")? as usize;
    let image_bytes = row_bytes
        .checked_mul(height as usize)
        .ok_or("screenshot image size overflow")?;
    if rgba.len() != image_bytes {
        return Err(format!(
            "screenshot pixel buffer has {} bytes; expected {image_bytes}",
            rgba.len()
        )
        .into());
    }
    let file_bytes = u32::try_from(14_usize + 40 + image_bytes)?;
    let mut writer = BufWriter::new(File::create(path)?);

    writer.write_all(b"BM")?;
    writer.write_all(&file_bytes.to_le_bytes())?;
    writer.write_all(&[0; 4])?;
    writer.write_all(&54_u32.to_le_bytes())?;
    writer.write_all(&40_u32.to_le_bytes())?;
    writer.write_all(&i32::try_from(width)?.to_le_bytes())?;
    let signed_height = i32::try_from(height)?
        .checked_neg()
        .ok_or("screenshot height cannot be represented")?;
    writer.write_all(&signed_height.to_le_bytes())?;
    writer.write_all(&1_u16.to_le_bytes())?;
    writer.write_all(&32_u16.to_le_bytes())?;
    writer.write_all(&0_u32.to_le_bytes())?;
    writer.write_all(&(image_bytes as u32).to_le_bytes())?;
    writer.write_all(&2835_i32.to_le_bytes())?;
    writer.write_all(&2835_i32.to_le_bytes())?;
    writer.write_all(&0_u32.to_le_bytes())?;
    writer.write_all(&0_u32.to_le_bytes())?;

    let mut bgra = vec![0_u8; image_bytes];
    for output_y in 0..height as usize {
        // A flipped mapping is already top-down relative to the
        // framebuffer's lower-left origin. The BMP is also written top-down
        // (negative height), so preserve its row order. Only reverse mappings
        // that are not marked flipped.
        let source_y = if framebuffer_flipped {
            output_y
        } else {
            height as usize - 1 - output_y
        };
        for x in 0..width as usize {
            let source = source_y * row_bytes + x * 4;
            let target = output_y * row_bytes + x * 4;
            bgra[target] = rgba[source + 2];
            bgra[target + 1] = rgba[source + 1];
            bgra[target + 2] = rgba[source];
            bgra[target + 3] = rgba[source + 3];
        }
    }
    writer.write_all(&bgra)?;
    writer.flush()?;
    Ok(())
}

/// Reject captures containing only the compositor background and pointer.
/// A structurally valid readback is not evidence that a client was captured.
fn screenshot_contains_client_content(pixels: &[u8], width: u32, height: u32) -> bool {
    let pixel_count = (width as usize).saturating_mul(height as usize);
    if pixel_count == 0 || pixels.len() != pixel_count.saturating_mul(4) {
        return false;
    }

    // Kitty's rendered glyphs and normal terminal UI contain high-luminance
    // pixels. The threshold is deliberately much larger than a pointer sprite,
    // so a cursor-only capture cannot pass as a desktop screenshot.
    let visible_pixels = pixels
        .chunks_exact(4)
        .filter(|pixel| pixel[0].max(pixel[1]).max(pixel[2]) >= 160)
        .count();
    visible_pixels >= 256.max(pixel_count / 500)
}

/// Rasterise the bundled ORRERY SVG cursor into opaque scanline runs.
///
/// tiny-skia returns premultiplied RGBA. We unpremultiply visible pixels and
/// draw them as small opaque rectangles. This deliberately bypasses
/// GlesRenderer::import_memory: that texture path was accepted by Mesa but the
/// cursor texture never appeared in the captured KMS framebuffer.
fn load_cursor_sprite(
    _renderer: &mut GlesRenderer,
) -> Result<Option<CursorSprite>, Box<dyn Error>> {
    const SVG: &[u8] = include_bytes!("../assets/orrery-cursor.svg");
    let options = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(SVG, &options)?;
    let width = tree.size().width().ceil() as u32;
    let height = tree.size().height().ceil() as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)
        .ok_or("could not allocate ORRERY SVG cursor pixmap")?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );

    // Merge identical horizontal runs across adjacent scanlines. The old
    // representation issued one GLES clear call per scanline run; these
    // rectangles preserve the exact opaque raster while sharply reducing
    // per-frame driver calls for flat-colour SVG regions.
    let mut runs: Vec<CursorRun> = Vec::new();
    let mut previous_row: HashMap<(usize, usize, [u8; 3]), usize> = HashMap::new();
    for y in 0..height as usize {
        let mut current_row = HashMap::new();
        let mut x = 0usize;
        while x < width as usize {
            let offset = (y * width as usize + x) * 4;
            let alpha = pixmap.data()[offset + 3];
            if alpha < 16 {
                x += 1;
                continue;
            }
            let unpremultiply =
                |channel: u8| ((u16::from(channel) * 255 / u16::from(alpha)).min(255)) as u8;
            let rgb = [
                unpremultiply(pixmap.data()[offset]),
                unpremultiply(pixmap.data()[offset + 1]),
                unpremultiply(pixmap.data()[offset + 2]),
            ];
            let start_x = x;
            x += 1;
            while x < width as usize {
                let next = (y * width as usize + x) * 4;
                let next_alpha = pixmap.data()[next + 3];
                if next_alpha < 16 {
                    break;
                }
                let next_rgb = [
                    ((u16::from(pixmap.data()[next]) * 255 / u16::from(next_alpha)).min(255)) as u8,
                    ((u16::from(pixmap.data()[next + 1]) * 255 / u16::from(next_alpha)).min(255))
                        as u8,
                    ((u16::from(pixmap.data()[next + 2]) * 255 / u16::from(next_alpha)).min(255))
                        as u8,
                ];
                if next_rgb != rgb {
                    break;
                }
                x += 1;
            }
            let run_width = x - start_x;
            let key = (start_x, run_width, rgb);
            let index = if let Some(index) = previous_row.remove(&key) {
                runs[index].height += 1;
                index
            } else {
                let index = runs.len();
                runs.push(CursorRun {
                    x: start_x as i32,
                    y: y as i32,
                    width: run_width as i32,
                    height: 1,
                    rgb,
                });
                index
            };
            current_row.insert(key, index);
        }
        previous_row = current_row;
    }

    let width = i32::try_from(width)?;
    let height = i32::try_from(height)?;
    println!(
        "ORRERY SVG cursor rasterised: {}x{} visible_rectangles={} hotspot=5,4",
        width,
        height,
        runs.len()
    );
    Ok(Some(CursorSprite {
        width,
        height,
        hotspot: (5, 4),
        runs,
    }))
}

/// Draw the SVG-derived cursor as scanline rectangles after all client elements.
/// This path uses the same GLES frame clear operation as the framebuffer
/// background and does not depend on texture import or texture sampling.
fn draw_mouse_cursor<F: Frame>(
    frame: &mut F,
    size: Size<i32, Physical>,
    position: (f64, f64),
    sprite: Option<&CursorSprite>,
) -> Result<(), F::Error> {
    let Some(sprite) = sprite else {
        return Ok(());
    };
    let pointer_x = (position.0.clamp(0.0, 1.0) * f64::from(size.w)).round() as i32;
    let pointer_y = (position.1.clamp(0.0, 1.0) * f64::from(size.h)).round() as i32;
    let origin_x = (pointer_x - sprite.hotspot.0).clamp(0, (size.w - sprite.width).max(0));
    let origin_y = (pointer_y - sprite.hotspot.1).clamp(0, (size.h - sprite.height).max(0));

    for run in &sprite.runs {
        let x = origin_x + run.x;
        let y = origin_y + run.y;
        if x < 0 || y < 0 || x >= size.w || y >= size.h {
            continue;
        }
        let width = run.width.min(size.w - x);
        let height = run.height.min(size.h - y);
        if width <= 0 || height <= 0 {
            continue;
        }
        frame.clear(
            Color32F::new(
                f32::from(run.rgb[0]) / 255.0,
                f32::from(run.rgb[1]) / 255.0,
                f32::from(run.rgb[2]) / 255.0,
                1.0,
            ),
            &[Rectangle::new((x, y).into(), (width, height).into())],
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
    Buffered {
        surface: GbmBufferedSurface<GbmAllocator<DrmDeviceFd>, u64>,
        supports_explicit_fencing: bool,
    },
}

impl ManagedOutputSurface {
    fn drm_surface(&self) -> &DrmSurface {
        match self {
            Self::Unbuffered(surface) => surface,
            Self::Buffered { surface, .. } => surface.surface(),
        }
    }

    fn is_buffered(&self) -> bool {
        matches!(self, Self::Buffered { .. })
    }

    fn frame_submitted(&mut self) -> Result<Option<u64>, Box<dyn Error>> {
        match self {
            Self::Unbuffered(_) => Ok(None),
            Self::Buffered { surface, .. } => Ok(surface.frame_submitted()?),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct DurationStats {
    count: u64,
    total_ns: u128,
    max_ns: u128,
    buckets: [u64; 10],
}
impl DurationStats {
    const LIMITS_MS: [u128; 10] = [1, 2, 4, 8, 16, 33, 50, 100, 250, 500];
    fn record(&mut self, duration: Duration) {
        let ns = duration.as_nanos();
        self.count = self.count.saturating_add(1);
        self.total_ns = self.total_ns.saturating_add(ns);
        self.max_ns = self.max_ns.max(ns);
        let ms = ns / 1_000_000;
        let bucket = Self::LIMITS_MS
            .iter()
            .position(|limit| ms <= *limit)
            .unwrap_or(9);
        self.buckets[bucket] = self.buckets[bucket].saturating_add(1);
    }
    fn percentile_bucket_ms(&self, percentile: u64) -> &'static str {
        if self.count == 0 {
            return "n/a";
        }
        let target = (self.count.saturating_mul(percentile).saturating_add(99)) / 100;
        let mut cumulative = 0_u64;
        for (index, count) in self.buckets.iter().enumerate() {
            cumulative = cumulative.saturating_add(*count);
            if cumulative >= target {
                return match index {
                    0 => "<=1",
                    1 => "<=2",
                    2 => "<=4",
                    3 => "<=8",
                    4 => "<=16",
                    5 => "<=33",
                    6 => "<=50",
                    7 => "<=100",
                    8 => "<=250",
                    9 => "<=500",
                    _ => ">500",
                };
            }
        }
        ">500"
    }
    fn report(&self) -> String {
        if self.count == 0 {
            return "count=0".to_owned();
        }
        format!(
            "count={} avg={:.2}ms p50={}ms p95={}ms max={:.2}ms",
            self.count,
            self.total_ns as f64 / self.count as f64 / 1_000_000.0,
            self.percentile_bucket_ms(50),
            self.percentile_bucket_ms(95),
            self.max_ns as f64 / 1_000_000.0
        )
    }
}
#[derive(Debug, Clone, Copy, Default)]
struct FrameTimingStats {
    scene_build: DurationStats,
    surface_import: DurationStats,
    surface_tree_build: DurationStats,
    draw: DurationStats,
    render_target: DurationStats,
    render_begin: DurationStats,
    target_clear: DurationStats,
    surface_draw: DurationStats,
    cursor_draw: DurationStats,
    finish: DurationStats,
    unbind: DurationStats,
    fence_probe: DurationStats,
    fence_wait_failures: u64,
    queue: DurationStats,
    queue_to_flip: DurationStats,
    input_to_page_flip: DurationStats,
    cursor_drawn_frames: u64,
}
impl FrameTimingStats {
    fn report(&self) {
        println!("Frame timing aggregate: scene_build [{}] surface_import [{}] surface_tree_build [{}] draw [{}] render_target [{}] render_begin [{}] target_clear [{}] surface_draw [{}] cursor_draw [{}] finish [{}] unbind [{}] fence_probe [{}] fence_wait_failures={} gbm_queue [{}] queue_to_flip [{}]",
            self.scene_build.report(), self.surface_import.report(), self.surface_tree_build.report(), self.draw.report(), self.render_target.report(),
            self.render_begin.report(), self.target_clear.report(), self.surface_draw.report(), self.cursor_draw.report(), self.finish.report(),
            self.unbind.report(), self.fence_probe.report(), self.fence_wait_failures, self.queue.report(), self.queue_to_flip.report());
        println!(
            "Input-to-page-flip aggregate: {}",
            self.input_to_page_flip.report()
        );
        println!(
            "Cursor rendering aggregate: cursor_draw_invocations={}",
            self.cursor_drawn_frames
        );
    }
}
#[derive(Debug, Clone, Copy)]
struct PendingFrame {
    id: u64,
    queued_at: Instant,
    input_at: Option<Instant>,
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

type CompletedFrame = (u64, Duration, Option<Duration>);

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

    fn frame_submitted(&mut self) -> Result<Option<CompletedFrame>, Box<dyn Error>> {
        let completed = self.surface.frame_submitted()?;
        let queued_at = self.pending_frame.map(|pending| pending.queued_at);
        let input_at = self.pending_frame.and_then(|pending| pending.input_at);
        let (pending, completed) = reconcile_pending_frame(self.pending_frame, completed)
            .map_err(|error| format!("{error} for CRTC {:?}", self.crtc))?;
        self.pending_frame = pending;
        Ok(completed.map(|frame_id| {
            let elapsed = queued_at.map(|queued| queued.elapsed()).unwrap_or_default();
            let input_elapsed = input_at.map(|input| input.elapsed());
            (frame_id, elapsed, input_elapsed)
        }))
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
    // Renderer-owned textures/elements/programs must drop before the GLES
    // context; output surfaces retire before their allocator/DRM generation.
    outputs: Vec<ManagedDrmOutput>,
    matrix_shader: Option<GlesPixelProgram>,
    /// Full-output GPU pass for the continuous, camera-relative workspace sheet.
    workspace_sheet_shader: Option<GlesPixelProgram>,
    /// Projective texture pass for application surfaces attached to folded facets.
    facet_surface_shader: Option<GlesTexProgram>,
    startup_handover: Option<StartupHandoverImage>,
    cursor_sprite: Option<CursorSprite>,
    surface_element_cache: Vec<CachedSurfaceElements>,
    renderer: Option<GlesRenderer>,
    gbm: GbmDevice<DrmDeviceFd>,
    drm: DrmDevice,
    session: LibSeatSession,
    identity: SelectedDrmDevice,
    next_frame_id: u64,
    frame_timing: FrameTimingStats,
    /// One-shot screenshot destination requested by the diagnostic/test launcher.
    screenshot_path: Option<PathBuf>,
    /// Do not capture the first buffer-bearing frame: terminals commonly commit
    /// an initial empty/configure buffer before painting their first visible frame.
    screenshot_ready_since: Option<Instant>,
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
                matrix_shader: None,
                workspace_sheet_shader: None,
                facet_surface_shader: None,
                startup_handover: None,
                cursor_sprite: None,
                surface_element_cache: Vec::new(),
                renderer: None,
                gbm,
                drm,
                session,
                identity,
                next_frame_id: 1,
                frame_timing: FrameTimingStats::default(),
                screenshot_path: std::env::var_os("ORRERY_SCREENSHOT_PATH").map(PathBuf::from),
                screenshot_ready_since: None,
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
        println!("GLES shader compilation: matrix_rain.glsl (normal + debug variants)");
        let matrix_shader = renderer
            .compile_custom_pixel_shader(
                include_str!("../assets/shaders/matrix_rain.glsl"),
                &[UniformName::new("u_transition", UniformType::_4f)],
            )
            .map_err(|error| {
                format!("GLES shader compilation failed for matrix_rain.glsl: {error:?}")
            })?;

        println!("GLES shader compilation: origami_workspace_sheet.glsl (normal + debug variants)");
        let workspace_sheet_shader = renderer
            .compile_custom_pixel_shader(
                include_str!("../assets/shaders/origami_workspace_sheet.glsl"),
                &[UniformName::new("u_camera", UniformType::_4f)],
            )
            .map_err(|error| {
                format!(
                    "GLES shader compilation failed for origami_workspace_sheet.glsl: {error:?}"
                )
            })?;

        println!("GLES shader compilation: origami_surface.frag (texture normal + debug variants)");
        let facet_surface_shader = renderer
            .compile_custom_texture_shader(
                include_str!("../assets/shaders/origami_surface.frag"),
                &[
                    UniformName::new("u_inverse_homography", UniformType::Matrix3x3),
                    UniformName::new("u_destination_size", UniformType::_2f),
                ],
            )
            .map_err(|error| {
                format!("GLES shader compilation failed for origami_surface.frag: {error:?}")
            })?;
        let dmabuf_format_count = renderer
            .egl_context()
            .dmabuf_render_formats()
            .iter()
            .count();
        let gl_info = renderer.with_context(|gl| unsafe {
            let read = |value: *const u8| {
                if value.is_null() {
                    "unknown".to_owned()
                } else {
                    std::ffi::CStr::from_ptr(value.cast())
                        .to_string_lossy()
                        .into_owned()
                }
            };
            (
                read(gl.GetString(smithay::backend::renderer::gles::ffi::VENDOR)),
                read(gl.GetString(smithay::backend::renderer::gles::ffi::RENDERER)),
                read(gl.GetString(smithay::backend::renderer::gles::ffi::VERSION)),
            )
        })?;
        println!(
            "EGL/GLES renderer initialised: vendor={} renderer={} version={} dmabuf_render_formats={}",
            gl_info.0,
            gl_info.1,
            gl_info.2,
            dmabuf_format_count
        );
        if is_software_renderer(&gl_info.1) {
            return Err(format!(
                "HARDWARE RENDERING REQUIRED: refusing software GLES renderer '{}'.                  ORRERY will not start with llvmpipe, softpipe, or swrast;                  verify the DRM device, EGL/GBM setup, and host GPU driver.",
                gl_info.1
            ).into());
        }
        self.cursor_sprite = cursor_sprite;
        self.matrix_shader = Some(matrix_shader);
        self.workspace_sheet_shader = Some(workspace_sheet_shader);
        self.facet_surface_shader = Some(facet_surface_shader);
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
    /// Toplevel positions and vector order come from the Wayland scene snapshot;
    /// damage tracking, output transforms and multi-output policy remain pending.
    pub fn render_client_frame_for_crtc(
        &mut self,
        crtc: crtc::Handle,
        surfaces: &[MappedToplevel],
        cursor_position: (f64, f64),
        input_at: Option<Instant>,
        fade_black_alpha: f32,
        matrix_transition: Option<MatrixTransitionSample>,
    ) -> Result<Option<u64>, Box<dyn Error>> {
        let startup_image = self
            .startup_handover
            .as_ref()
            .map(|image| (image.texture.clone(), image.size));
        let renderer = self
            .renderer
            .as_mut()
            .ok_or("cannot render client surfaces without an EGL/GLES renderer")?;

        for output in &mut self.outputs {
            if output.crtc != crtc {
                continue;
            }
            let ManagedOutputSurface::Buffered {
                surface: buffered,
                supports_explicit_fencing,
            } = &mut output.surface
            else {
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
            // because the frame borrows the GLES renderer mutably. Record slow
            // stages only; per-frame logging would itself perturb this hot path.
            let render_started = Instant::now();
            let scene_build_started = Instant::now();
            // Keep one renderer-element set per committed toplevel. The previous
            // implementation rebuilt every surface tree on every output frame,
            // even when the client had not committed a new buffer. On large SHM
            // terminal surfaces that repeated import/traversal dominated frame time.
            self.surface_element_cache.retain(|cached| {
                surfaces
                    .iter()
                    .any(|toplevel| toplevel.surface == cached.surface)
            });
            let surface_import_elapsed = Duration::ZERO;
            let mut surface_tree_build_elapsed = Duration::ZERO;
            for toplevel in surfaces {
                let cached = self
                    .surface_element_cache
                    .iter_mut()
                    .find(|cached| cached.surface == toplevel.surface);
                if let Some(cached) = cached {
                    if cached.surface_revision != toplevel.surface_revision
                        || cached.location != toplevel.location
                    {
                        // WaylandSurfaceRenderElement::from_surface imports the
                        // committed buffer itself. Do not eagerly import the whole
                        // surface tree as well: that duplicates buffer traversal
                        // and can block the compositor event loop on SHM uploads.
                        let tree_started = Instant::now();
                        let replacement = render_elements_from_surface_tree(
                            renderer,
                            &toplevel.surface,
                            toplevel.location,
                            1.0,
                            1.0,
                            Kind::Unspecified,
                        );
                        let replacement_count = replacement.len();
                        let replaced =
                            replace_cached_surface_elements(&mut cached.elements, replacement);
                        if replaced {
                            cached.surface_revision = toplevel.surface_revision;
                            cached.location = toplevel.location;
                        } else {
                            eprintln!(
                                "Client surface render tree was empty; retaining last-known-good presentation: surface={:?} previous_revision={} rejected_revision={} cached_elements={}",
                                toplevel.surface.id(),
                                cached.surface_revision,
                                toplevel.surface_revision,
                                cached.elements.len()
                            );
                        }
                        println!(
                            "Client surface render tree rebuilt: surface={:?} location={:?} logical_size={:?} render_elements={} accepted={}",
                            toplevel.surface.id(),
                            toplevel.location,
                            toplevel.surface_size,
                            replacement_count,
                            replaced
                        );
                        surface_tree_build_elapsed += tree_started.elapsed();
                    }
                } else {
                    // A destroyed client may no longer expose a live wl_surface.
                    // Its cached GLES elements are the retained presentation for
                    // the exit animation; never attempt to import it again.
                    if toplevel.closing {
                        continue;
                    }
                    // The render-element constructor performs the required
                    // per-surface import; an eager import_surface_tree here was
                    // redundant and could stall the event loop before rendering.
                    let tree_started = Instant::now();
                    let elements = render_elements_from_surface_tree(
                        renderer,
                        &toplevel.surface,
                        toplevel.location,
                        1.0,
                        1.0,
                        Kind::Unspecified,
                    );
                    println!(
                        "Client surface render tree created: surface={:?} location={:?} logical_size={:?} render_elements={}",
                        toplevel.surface.id(),
                        toplevel.location,
                        toplevel.surface_size,
                        elements.len()
                    );
                    surface_tree_build_elapsed += tree_started.elapsed();
                    if elements.is_empty() {
                        // Do not establish an empty cache entry for a mapped
                        // root. A later dirty frame will retry the import.
                        eprintln!(
                            "Client surface render tree is empty; deferring initial cache: surface={:?} revision={}",
                            toplevel.surface.id(),
                            toplevel.surface_revision
                        );
                    } else {
                        self.surface_element_cache.push(CachedSurfaceElements {
                            surface: toplevel.surface.clone(),
                            surface_revision: toplevel.surface_revision,
                            location: toplevel.location,
                            elements,
                        });
                    }
                }
            }
            let scene_build_elapsed = scene_build_started.elapsed();

            let (dmabuf, _age) = buffered.next_buffer()?;
            renderer.bind(dmabuf.clone())?;
            let size = Size::<i32, Physical>::from((
                output.mode.size().0 as i32,
                output.mode.size().1 as i32,
            ));
            let draw_started = Instant::now();
            let target_started = Instant::now();
            let render_begin_started = Instant::now();
            let mut frame = renderer.render(size, Transform::Normal)?;
            let render_begin_elapsed = render_begin_started.elapsed();
            let full = Rectangle::from_size(size);
            let target_clear_started = Instant::now();
            frame.clear(Color32F::new(0.025, 0.055, 0.10, 1.0), &[full])?;
            // Reconstruct the canonical articulated sheet per fragment.
            // Each candidate facet uses OrigamiWorkspace::facet_pose_at's
            // hinge origin/orientation and CameraProjection's inverse camera
            // ray, so background creases share the app-facet geometry.
            let sheet_shader = self
                .workspace_sheet_shader
                .as_ref()
                .ok_or("workspace sheet shader was not compiled for this renderer generation")?;
            let (fold_degrees, camera_yaw, camera_pitch, camera_zoom) = surfaces
                .first()
                .map(|surface| surface.workspace_pose)
                .unwrap_or((0.0, -0.38, 0.72, 1.0));
            let sheet_uniform = Uniform::new(
                "u_camera",
                UniformValue::_4f(
                    fold_degrees.to_radians() as f32,
                    camera_yaw as f32,
                    camera_pitch as f32,
                    camera_zoom as f32,
                ),
            );
            let buffer_size = Size::<i32, BufferCoord>::from((size.w, size.h));
            frame.render_pixel_shader_to(
                sheet_shader,
                Rectangle::from_size(buffer_size).to_f64(),
                full,
                buffer_size,
                Some(&[full]),
                1.0,
                &[sheet_uniform],
            )?;
            if let Some((texture, texture_size)) = startup_image.as_ref() {
                <_ as Frame>::render_texture_from_to(
                    &mut frame,
                    texture,
                    Rectangle::from_size(*texture_size).to_f64(),
                    full,
                    &[full],
                    &[],
                    Transform::Normal,
                    fade_black_alpha.clamp(0.0, 1.0),
                )?;
            }
            let target_clear_elapsed = target_clear_started.elapsed();
            let render_target_elapsed = target_started.elapsed();
            let surfaces_started = Instant::now();
            let mut element_count = 0usize;
            for toplevel in surfaces {
                if let Some(cached) = self
                    .surface_element_cache
                    .iter()
                    .find(|cached| cached.surface == toplevel.surface)
                {
                    element_count += cached.elements.len();
                    let facet_shader = self.facet_surface_shader.as_ref().ok_or(
                        "facet surface shader was not compiled for this renderer generation",
                    )?;
                    draw_projected_surface_elements(
                        &mut frame,
                        facet_shader,
                        size,
                        toplevel,
                        &cached.elements,
                    )?;
                }
            }
            let surface_draw_elapsed = surfaces_started.elapsed();
            let cursor_started = Instant::now();
            draw_mouse_cursor(
                &mut frame,
                size,
                cursor_position,
                self.cursor_sprite.as_ref(),
            )?;
            // The transition is a single compositor-owned GLES pixel shader.
            // It draws the rain and black transition field in one GPU pass.
            let fade_alpha = fade_black_alpha.clamp(0.0, 1.0);
            if startup_image.is_none() && fade_alpha > 0.0 {
                frame.draw_solid(full, &[full], Color32F::new(0.0, 0.0, 0.0, fade_alpha))?;
            }
            if let Some(sample) = matrix_transition {
                let shader = self.matrix_shader.as_ref().ok_or(
                    "matrix transition shader was not compiled for this renderer generation",
                )?;
                let transition_uniform = Uniform::new(
                    "u_transition",
                    UniformValue::_4f(
                        sample.elapsed_seconds,
                        sample.progress,
                        if sample.cover { 1.0 } else { 0.0 },
                        sample.seed,
                    ),
                );
                let buffer_size = Size::<i32, BufferCoord>::from((size.w, size.h));
                frame.render_pixel_shader_to(
                    shader,
                    Rectangle::from_size(buffer_size).to_f64(),
                    full,
                    buffer_size,
                    Some(&[full]),
                    1.0,
                    &[transition_uniform],
                )?;
            }
            let cursor_draw_elapsed = cursor_started.elapsed();
            self.frame_timing.cursor_drawn_frames =
                self.frame_timing.cursor_drawn_frames.saturating_add(1);
            let draw_elapsed = draw_started.elapsed();
            let finish_started = Instant::now();
            let sync = frame.finish()?;
            let finish_elapsed = finish_started.elapsed();

            // Read back only when explicitly requested, after scene and cursor
            // rendering, before unbinding the GBM target. Normal frames incur no
            // readback or synchronization penalty.
            // A toplevel can request a render before its first buffer commit.
            // Keep the one-shot capture armed until at least one client render
            // element has been drawn; otherwise the uploaded image would merely
            // show the compositor's initial background.
            if element_count > 0 {
                let ready_since = self.screenshot_ready_since.get_or_insert_with(Instant::now);
                // Allow the client to progress beyond its initial configure/empty
                // buffer. Capturing the first frame with a render element was too
                // early: it could contain only the background and pointer.
                if ready_since.elapsed() >= Duration::from_secs(2) {
                    if let Some(path) = self.screenshot_path.clone() {
                        let capture = (|| -> Result<(), Box<dyn Error>> {
                            let capture_size = Size::<i32, BufferCoord>::from((size.w, size.h));
                            let mapping = renderer.copy_framebuffer(
                                Rectangle::from_size(capture_size),
                                Fourcc::Abgr8888,
                            )?;
                            let pixels = renderer.map_texture(&mapping)?.to_vec();
                            if !screenshot_contains_client_content(
                                &pixels,
                                size.w as u32,
                                size.h as u32,
                            ) {
                                return Err(
                                    "framebuffer readback contains no substantial client content"
                                        .into(),
                                );
                            }
                            write_screenshot_bmp(
                                &path,
                                size.w as u32,
                                size.h as u32,
                                &pixels,
                                mapping.flipped(),
                            )?;
                            Ok(())
                        })();
                        match capture {
                            Ok(()) => {
                                self.screenshot_path = None;
                                println!(
                                    "Compositor screenshot captured: path={} size={}x{} format=BMP32 client-content=verified",
                                    path.display(),
                                    size.w,
                                    size.h
                                );
                            }
                            Err(error) => eprintln!(
                                "Compositor screenshot capture deferred; will retry: path={} error={error}",
                                path.display()
                            ),
                        }
                    }
                }
            } else {
                self.screenshot_ready_since = None;
            }

            let unbind_started = Instant::now();
            renderer.unbind()?;
            let unbind_elapsed = unbind_started.elapsed();
            // Prefer KMS IN_FENCE_FD when native export is available. When it
            // is not, require an affirmative bounded EGL fence completion
            // before queueing. Never pass an unsignaled SyncPoint to Smithay's
            // queue_buffer: its fallback calls SyncPoint::wait(), which is
            // unbounded. A timeout/error therefore fails closed and leaves the
            // currently scanned-out buffer untouched.
            let fence_probe_started = Instant::now();
            let native_fence_exported = *supports_explicit_fencing && sync.export().is_some();
            let fence_wait = if native_fence_exported {
                Ok(())
            } else {
                wait_for_gpu_completion(&sync, frame_id, "client")
            };
            let fence_probe_elapsed = fence_probe_started.elapsed();
            self.frame_timing.fence_probe.record(fence_probe_elapsed);
            if let Err(error) = fence_wait {
                self.frame_timing.fence_wait_failures =
                    self.frame_timing.fence_wait_failures.saturating_add(1);
                // A single missed GPU deadline is a dropped frame, not a
                // compositor-fatal DRM failure. The existing scanout buffer
                // remains untouched; the caller schedules a bounded retry.
                return Err(error.into());
            }
            if *supports_explicit_fencing && !native_fence_exported {
                eprintln!(
                    "DRM native fence export unavailable; bounded GPU completion confirmed for frame={frame_id}"
                );
            }
            let queue_started = Instant::now();
            let submit_sync = native_fence_exported.then_some(sync);
            buffered.queue_buffer(submit_sync, None, frame_id)?;
            // The source texture is no longer needed once the final fade frame's
            // GPU work has completed; the queued output buffer is independent.
            if startup_image.is_some() && fade_black_alpha <= 0.0 {
                self.startup_handover = None;
                println!("Startup terminal handover retired after final fade frame GPU completion");
            }
            let queue_elapsed = queue_started.elapsed();
            self.frame_timing.scene_build.record(scene_build_elapsed);
            self.frame_timing
                .surface_import
                .record(surface_import_elapsed);
            self.frame_timing
                .surface_tree_build
                .record(surface_tree_build_elapsed);
            self.frame_timing.draw.record(draw_elapsed);
            self.frame_timing
                .render_target
                .record(render_target_elapsed);
            self.frame_timing.render_begin.record(render_begin_elapsed);
            self.frame_timing.target_clear.record(target_clear_elapsed);
            self.frame_timing.surface_draw.record(surface_draw_elapsed);
            self.frame_timing.cursor_draw.record(cursor_draw_elapsed);
            self.frame_timing.finish.record(finish_elapsed);
            self.frame_timing.unbind.record(unbind_elapsed);
            self.frame_timing.queue.record(queue_elapsed);
            output.pending_frame = Some(PendingFrame {
                id: frame_id,
                queued_at: Instant::now(),
                input_at,
            });
            let total_elapsed = render_started.elapsed();
            if total_elapsed >= Duration::from_millis(8) {
                eprintln!(
                    "Slow compositor frame: total={:.2}ms scene_build={:.2}ms draw={:.2}ms finish={:.2}ms unbind={:.2}ms fence_export={:.2}ms native_fence_exported={} queue={:.2}ms elements={} output={}x{}",
                    total_elapsed.as_secs_f64() * 1000.0,
                    scene_build_elapsed.as_secs_f64() * 1000.0,
                    draw_elapsed.as_secs_f64() * 1000.0,
                    finish_elapsed.as_secs_f64() * 1000.0,
                    unbind_elapsed.as_secs_f64() * 1000.0,
                    fence_probe_elapsed.as_secs_f64() * 1000.0,
                    native_fence_exported,
                    queue_elapsed.as_secs_f64() * 1000.0,
                    element_count,
                    size.w,
                    size.h,
                );
            }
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
            let ManagedOutputSurface::Buffered {
                surface,
                supports_explicit_fencing,
            } = &mut output.surface
            else {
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

            let fence_probe_started = Instant::now();
            let native_fence_exported = *supports_explicit_fencing && sync.export().is_some();
            let fence_wait = if native_fence_exported {
                Ok(())
            } else {
                wait_for_gpu_completion(&sync, frame_id, "diagnostic")
            };
            self.frame_timing
                .fence_probe
                .record(fence_probe_started.elapsed());
            if let Err(error) = fence_wait {
                self.frame_timing.fence_wait_failures =
                    self.frame_timing.fence_wait_failures.saturating_add(1);
                return Err(error.into());
            }
            if *supports_explicit_fencing && !native_fence_exported {
                eprintln!(
                    "DRM native fence export unavailable; bounded GPU completion confirmed for diagnostic frame={frame_id}"
                );
            }
            let submit_sync = native_fence_exported.then_some(sync);
            surface.queue_buffer(submit_sync, None, frame_id)?;
            output.pending_frame = Some(PendingFrame {
                id: frame_id,
                queued_at: Instant::now(),
                input_at: None,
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
    /// Emit bounded aggregate render-stage statistics collected without hot-path logging.
    pub fn report_frame_timing(&self) {
        self.frame_timing.report();
    }

    /// Outputs that can accept a frame now. A pending page flip must retire first.
    pub fn available_buffered_crtcs(&self) -> Vec<crtc::Handle> {
        self.outputs
            .iter()
            .filter(|output| {
                output.pending_frame.is_none()
                    && matches!(&output.surface, ManagedOutputSurface::Buffered { .. })
            })
            .map(|output| output.crtc)
            .collect()
    }

    /// Whether any output still has a queued frame awaiting page-flip retirement.
    /// Graceful compositor shutdown must keep the DRM owner alive until the final
    /// fade-to-black buffer has become the current scanout.
    pub fn has_pending_frames(&self) -> bool {
        self.outputs
            .iter()
            .any(|output| output.pending_frame.is_some())
    }

    /// Returns the frame identifiers that transitioned from pending to current.
    /// A vblank without a queued buffer is valid and does not advance the swapchain.
    pub fn handle_vblank(&mut self, crtc: crtc::Handle) -> Result<Vec<u64>, Box<dyn Error>> {
        let mut completed = Vec::new();
        for output in self.outputs.iter_mut().filter(|output| output.crtc == crtc) {
            if let Some((frame_id, queue_to_flip, input_to_flip)) = output.frame_submitted()? {
                completed.push(frame_id);
                self.frame_timing.queue_to_flip.record(queue_to_flip);
                if let Some(input_to_flip) = input_to_flip {
                    self.frame_timing.input_to_page_flip.record(input_to_flip);
                }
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
            let primary_plane = surface.plane();
            let primary_properties = self.drm.get_properties(primary_plane)?;
            let has_in_fence_fd = primary_properties.iter().any(|(property, _)| {
                self.drm
                    .get_property(*property)
                    .map(|info| info.name().to_string_lossy() == "IN_FENCE_FD")
                    .unwrap_or(false)
            });
            let supports_syncobj = self
                .drm
                .get_driver_capability(smithay::reexports::drm::DriverCapability::SyncObj)
                .map(|value| value != 0)
                .unwrap_or(false);
            let explicit_fencing_capable =
                !surface.is_legacy() && supports_syncobj && has_in_fence_fd;
            // Native SyncPoint::export() is not reliably non-blocking across
            // EGL/DRM drivers. Issue #32 measured 260ms average / 431ms peak
            // in this call, stalling input and every compositor frame.
            // Use dma-buf implicit synchronization until an asynchronous
            // fence-export path is available and verified on real hardware.
            let supports_explicit_fencing = false;
            println!(
                "DRM explicit fencing: atomic={} syncobj={} primary_in_fence_fd={} capable={} enabled={}",
                !surface.is_legacy(),
                supports_syncobj,
                has_in_fence_fd,
                explicit_fencing_capable,
                supports_explicit_fencing
            );
            ManagedOutputSurface::Buffered {
                surface: GbmBufferedSurface::new(
                    surface,
                    allocator,
                    &[
                        Fourcc::Abgr2101010,
                        Fourcc::Argb2101010,
                        Fourcc::Abgr8888,
                        Fourcc::Argb8888,
                    ],
                    renderer_formats,
                )?,
                supports_explicit_fencing,
            }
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

    pub fn pause(&mut self) {
        self.drm.pause();
    }

    /// Reactivate the existing DRM device after libseat restores this session.
    ///
    /// Keep the libseat-opened FD, GBM device, EGL context and output surfaces
    /// alive across a VT switch. Reopening the same node during activation is
    /// unnecessary and can fail in seat backends that invalidate/revoke the
    /// previous device handle as part of the disable handshake.
    pub fn activate(&mut self) -> Result<(), Box<dyn Error>> {
        // The foreground VT may have changed connector/CRTC/plane state or
        // modeset the output while ORRERY was suspended. Smithay's
        // activate(true) reacquires DRM master and resets the device state,
        // refreshing every retained DrmSurface before our next GBM commit.
        // The pending surface configuration (mode/connectors) is retained,
        // so the first compositor frame re-establishes ORRERY's scanout.
        self.drm.activate(true)?;
        // A VT switch invalidates queued page-flip bookkeeping and GBM
        // buffer-age history. Force every swapchain to repaint from a clean age.
        for output in &mut self.outputs {
            output.pending_frame = None;
            if let ManagedOutputSurface::Buffered { surface, .. } = &mut output.surface {
                surface.reset_buffers();
            }
        }
        Ok(())
    }

    pub fn session_is_active(&self) -> bool {
        self.session.is_active()
    }

    pub fn gbm_device(&self) -> &GbmDevice<DrmDeviceFd> {
        &self.gbm
    }

    /// Retain the outgoing VT scanout as a renderer texture for the startup fade.
    /// The caller invokes this before creating output surfaces or submitting a modeset.
    /// Failure is deliberately non-fatal; normal startup then uses the black reveal.
    pub fn retain_startup_handover(&mut self, dmabuf: Dmabuf) -> Result<(), Box<dyn Error>> {
        let renderer = self
            .renderer
            .as_mut()
            .ok_or("startup handover requires an initialised GLES renderer")?;
        let format = dmabuf.format();
        if !renderer.has_dmabuf_format(format) {
            return Err(format!(
                "startup scanout format {:?} is not importable by the selected GLES renderer",
                format
            )
            .into());
        }
        let size = dmabuf.size();
        let texture = renderer
            .import_dmabuf(&dmabuf, None)
            .map_err(|error| format!("startup scanout EGLImage import failed: {error}"))?;
        self.startup_handover = Some(StartupHandoverImage {
            _dmabuf: dmabuf,
            texture,
            size,
        });
        println!(
            "Startup terminal handover retained: size={}x{}; hardware GLES texture ready; fade begins on first compositor frame",
            size.w, size.h
        );
        Ok(())
    }

    /// Import and sample the outgoing scanout through this generation's own
    /// Smithay EGL/GLES renderer. Sampling is validated by rendering a small
    /// GPU-only offscreen frame; no CPU readback or KMS submission occurs.
    pub fn probe_scanout_import(&mut self, dmabuf: &Dmabuf) -> Result<(), Box<dyn Error>> {
        let renderer = self
            .renderer
            .as_mut()
            .ok_or("scanout import probe requires an initialised Smithay GLES renderer")?;
        let format = dmabuf.format();

        println!(
            "Scanout import capability: generation={} renderer_device={} size={}x{} fourcc={:?} modifier={:?} planes={} supported={}",
            self.identity.generation(),
            self.identity.resolved_node_path().display(),
            dmabuf.size().w,
            dmabuf.size().h,
            format.code,
            format.modifier,
            dmabuf.num_planes(),
            renderer.has_dmabuf_format(format)
        );

        if !renderer.has_dmabuf_format(format) {
            return Err(format!(
                "Smithay EGL/GLES renderer does not advertise scanout DMA-BUF format {:?}",
                format
            )
            .into());
        }

        println!("Importing outgoing scanout through the selected-device EGL display...");
        let texture = renderer
            .import_dmabuf(dmabuf, None)
            .map_err(|error| format!("Smithay EGL DMA-BUF import failed: {error}"))?;
        println!(
            "Scanout EGLImage import succeeded: texture={}x{}; beginning GPU-only sampling test",
            dmabuf.size().w,
            dmabuf.size().h
        );

        // Sample the imported image into a small renderer-owned texture. This
        // proves the imported EGLImage is usable by the compositor's shader
        // path without reading pixels back to the CPU or touching KMS state.
        let target_size = Size::<i32, BufferCoord>::from((64, 64));
        let target: GlesTexture = renderer.create_buffer(Fourcc::Argb8888, target_size)?;
        renderer.bind(target)?;
        let output_size = Size::<i32, Physical>::from((64, 64));
        let destination = Rectangle::from_size(output_size);
        let frame = renderer.render(output_size, Transform::Normal)?;
        let mut frame = frame;
        <_ as Frame>::render_texture_from_to(
            &mut frame,
            &texture,
            Rectangle::from_size(dmabuf.size()).to_f64(),
            destination,
            std::slice::from_ref(&destination),
            &[],
            Transform::Normal,
            1.0,
        )?;
        let sync = frame.finish()?;
        renderer.unbind()?;
        wait_for_gpu_completion(&sync, 0, "scanout sampling").map_err(std::io::Error::other)?;

        println!(
            "Scanout GPU sampling succeeded: source={}x{} target=64x64; GPU completion fence retired; no CPU readback or KMS presentation attempted",
            dmabuf.size().w,
            dmabuf.size().h
        );

        // Keep the texture alive until the offscreen sample has completed.
        // The caller retains the Dmabuf for this entire operation.
        drop(texture);
        Ok(())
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
    use super::{
        inverse_homography_for_quad, project_surface_corner, replace_cached_surface_elements,
        SelectedDrmDevice,
    };

    #[test]
    fn application_surface_is_embedded_and_upright_on_the_folded_facet() {
        use orrery_compositor::origami::{CameraProjection, FacetCoordinate, OrigamiWorkspace};

        let mut workspace = OrigamiWorkspace::default();
        let facet_size = (200.0, 100.0);
        let camera = CameraProjection::new((800, 600), 0.0, 0.5, 1.0).unwrap();
        let centre = (100.0, 50.0);
        let flat =
            workspace.facet_pose_at(FacetCoordinate { x: 0, y: 0 }, facet_size.0, facet_size.1);
        let top = project_surface_corner((0.0, 0.0), centre, flat, facet_size, camera).unwrap();
        let bottom =
            project_surface_corner((0.0, 100.0), centre, flat, facet_size, camera).unwrap();

        assert!(
            top.1 < bottom.1,
            "the UI top edge must face away from the operator"
        );

        workspace.set_fold_degrees(22.0);
        let folded =
            workspace.facet_pose_at(FacetCoordinate { x: 1, y: 0 }, facet_size.0, facet_size.1);
        let folded_top =
            project_surface_corner((0.0, 0.0), centre, folded, facet_size, camera).unwrap();
        let folded_bottom =
            project_surface_corner((0.0, 100.0), centre, folded, facet_size, camera).unwrap();

        assert!(
            (folded_top.0 - top.0).abs() > 1.0 || (folded_top.1 - top.1).abs() > 1.0,
            "folded application corner must move with its facet, not remain screen-anchored"
        );
        assert!(folded_top.1 < folded_bottom.1);
    }

    #[test]
    fn inverse_homography_maps_projected_corners_to_surface_uvs() {
        let quad = [(15.0, 24.0), (120.0, 32.0), (108.0, 140.0), (8.0, 118.0)];
        let matrix = inverse_homography_for_quad(quad, (8, 24))
            .expect("non-degenerate projected quad has an inverse homography");
        let project = |point: (f64, f64)| {
            let x = point.0 - 8.0;
            let y = point.1 - 24.0;
            let x_out = f64::from(matrix[0]) * x + f64::from(matrix[3]) * y + f64::from(matrix[6]);
            let y_out = f64::from(matrix[1]) * x + f64::from(matrix[4]) * y + f64::from(matrix[7]);
            let w_out = f64::from(matrix[2]) * x + f64::from(matrix[5]) * y + f64::from(matrix[8]);
            (x_out / w_out, y_out / w_out)
        };

        for (point, expected) in
            quad.into_iter()
                .zip([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
        {
            let actual = project(point);
            assert!((actual.0 - expected.0).abs() < 1.0e-4);
            assert!((actual.1 - expected.1).abs() < 1.0e-4);
        }
    }

    #[test]
    fn empty_surface_reimport_preserves_last_known_good_elements() {
        let mut cached = vec![1_u8, 2, 3];
        assert!(!replace_cached_surface_elements(&mut cached, Vec::new()));
        assert_eq!(cached, vec![1, 2, 3]);
    }

    #[test]
    fn non_empty_surface_reimport_replaces_cached_elements() {
        let mut cached = vec![1_u8, 2, 3];
        assert!(replace_cached_surface_elements(&mut cached, vec![4, 5]));
        assert_eq!(cached, vec![4, 5]);
    }

    #[test]
    fn initial_empty_surface_tree_remains_empty_and_retryable() {
        let mut cached = Vec::<u8>::new();
        assert!(replace_cached_surface_elements(&mut cached, Vec::new()));
        assert!(cached.is_empty());
    }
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
            input_at: None,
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
            input_at: None,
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
            input_at: None,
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

#[cfg(test)]
mod screenshot_tests {
    use super::{is_software_renderer, write_screenshot_bmp};

    #[test]
    fn rejects_software_renderers_and_accepts_hardware_renderers() {
        for renderer in [
            "llvmpipe (LLVM 18)",
            "softpipe",
            "swrast",
            "Mesa Software Rasterizer",
        ] {
            assert!(is_software_renderer(renderer), "must reject {renderer}");
        }
        for renderer in [
            "AMD Radeon RX 6800",
            "NVIDIA GeForce RTX 4070",
            "Intel UHD Graphics",
        ] {
            assert!(!is_software_renderer(renderer), "must accept {renderer}");
        }
    }
    use std::{fs, path::PathBuf};

    #[test]
    fn screenshot_bmp_preserves_top_down_flipped_mapping_rows() {
        let path: PathBuf =
            std::env::temp_dir().join(format!("orrery-screenshot-test-{}.bmp", std::process::id()));
        // A flipped Smithay mapping is already top-down: red/green then blue/white.
        let rgba = [
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ];
        write_screenshot_bmp(&path, 2, 2, &rgba, true).expect("write BMP screenshot");
        let bytes = fs::read(&path).expect("read BMP screenshot");
        assert_eq!(&bytes[0..2], b"BM");
        assert_eq!(u32::from_le_bytes(bytes[18..22].try_into().unwrap()), 2);
        assert_eq!(i32::from_le_bytes(bytes[22..26].try_into().unwrap()), -2);
        assert_eq!(u16::from_le_bytes(bytes[28..30].try_into().unwrap()), 32);
        // Top row remains red/green; BMP pixels are BGRA.
        assert_eq!(&bytes[54..62], &[0, 0, 255, 255, 0, 255, 0, 255]);
        // Bottom row remains blue/white.
        assert_eq!(&bytes[62..70], &[255, 0, 0, 255, 255, 255, 255, 255]);
        fs::remove_file(path).expect("remove BMP screenshot");
    }

    #[test]
    fn screenshot_bmp_reverses_non_flipped_mapping_rows() {
        let path: PathBuf = std::env::temp_dir().join(format!(
            "orrery-screenshot-unflipped-{}.bmp",
            std::process::id()
        ));
        let rgba = [
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ];
        write_screenshot_bmp(&path, 2, 2, &rgba, false).expect("write BMP screenshot");
        let bytes = fs::read(&path).expect("read BMP screenshot");
        assert_eq!(&bytes[54..62], &[255, 0, 0, 255, 255, 255, 255, 255]);
        assert_eq!(&bytes[62..70], &[0, 0, 255, 255, 0, 255, 0, 255]);
        fs::remove_file(path).expect("remove BMP screenshot");
    }

    #[test]
    fn screenshot_bmp_rejects_incomplete_pixel_data() {
        let path = std::env::temp_dir().join(format!(
            "orrery-screenshot-invalid-{}.bmp",
            std::process::id()
        ));
        assert!(write_screenshot_bmp(&path, 2, 2, &[0; 4], false).is_err());
        assert!(!path.exists());
    }
}
