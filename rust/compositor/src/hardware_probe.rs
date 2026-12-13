//! Native DRM/GBM compositor backend and opt-in hardware diagnostics.
//!
//! `--compositor-smoke` runs the persistent Smithay/Wayland compositor, imports
//! XDG surface trees and presents client buffers through the DRM/GBM output.
//! `--probe-drm` and `--monitor-drm` remain diagnostic-only modes.

use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    error::Error,
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};

use calloop::{LoopHandle, RegistrationToken};

use crate::{
    drm_resources::{DrmResourceOwner, SelectedDrmDevice},
    input::{DeviceCapabilities, InputDeviceRegistry},
    matrix_rain::{MatrixTransitionSample, TRANSITION_DURATION},
    wayland_server::CompositorLoopData,
};

const DRM_FRAME_COMPLETION_TIMEOUT: Duration = Duration::from_secs(3);
const DRM_MONITOR_POLL_INTERVAL: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FadeDirection {
    In,
    Out,
}

#[derive(Debug, Clone, Copy)]
struct FadeTransition {
    started_at: Instant,
    direction: FadeDirection,
}

impl FadeTransition {
    fn new(direction: FadeDirection) -> Self {
        Self {
            started_at: Instant::now(),
            direction,
        }
    }

    fn frame(self, now: Instant) -> (f32, bool) {
        let progress = (now.saturating_duration_since(self.started_at).as_secs_f64()
            / TRANSITION_DURATION.as_secs_f64())
        .clamp(0.0, 1.0) as f32;
        (progress, progress >= 1.0)
    }
}

fn selected_output_extent(owner: &DrmResourceOwner) -> Option<(i32, i32)> {
    owner
        .output_surfaces()
        .iter()
        .find(|output| output.is_buffered())
        .map(|output| {
            let (width, height) = output.mode().size();
            (i32::from(width), i32::from(height))
        })
}

fn update_relative_cursor_position(
    position: (f64, f64),
    delta: (f64, f64),
    extent: (i32, i32),
) -> (f64, f64) {
    let width = f64::from(extent.0.max(1));
    let height = f64::from(extent.1.max(1));
    (
        (position.0 + delta.0 / width).clamp(0.0, 1.0),
        (position.1 + delta.1 / height).clamp(0.0, 1.0),
    )
}

fn monotonic_millis() -> Result<u32, String> {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: clock_gettime writes one timespec to the valid pointer provided.
    let result = unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut time) };
    if result != 0 {
        return Err(format!(
            "CLOCK_MONOTONIC read failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    let milliseconds = (time.tv_sec as u64)
        .saturating_mul(1000)
        .saturating_add((time.tv_nsec as u64) / 1_000_000);
    Ok(milliseconds as u32)
}

use smithay::{
    backend::{
        drm::{DrmDevice, DrmDeviceNotifier, DrmEvent, DrmNode},
        input::{
            AbsolutePositionEvent, Device as InputDevice, DeviceCapability,
            Event as BackendInputEvent, InputEvent, KeyboardKeyEvent as BackendKeyboardKeyEvent,
            PointerButtonEvent as BackendPointerButtonEvent, PointerMotionEvent,
        },
        libinput::{LibinputInputBackend, LibinputSessionInterface},
        session::{libseat::LibSeatSession, Event as SessionEvent, Session},
        udev::{UdevBackend, UdevEvent},
    },
    reexports::{
        calloop::EventLoop,
        drm::control::{connector, property, Device as DrmControlDevice},
        input::{event::keyboard::KeyboardEventTrait, Libinput},
    },
};

/// Read the connector's EDID blob from the DRM device, when published.
fn connector_edid(drm: &DrmDevice, connector: connector::Handle) -> Option<Vec<u8>> {
    let properties = drm.get_properties(connector).ok()?;
    for (handle, value) in properties.iter() {
        let info = match drm.get_property(*handle) {
            Ok(info) => info,
            Err(_) => continue,
        };
        if info.name().to_str() == Ok("EDID") && info.value_type() == property::ValueType::Blob {
            return drm.get_property_blob(*value).ok();
        }
    }
    None
}

/// Extract `(make, model)` from an EDID base block (1.4 layout).
///
/// `make` is the 3-letter PNP manufacturer ID; `model` is the `0xFC`
/// monitor-name descriptor. Returns `None` when either is absent or not
/// printable ASCII so the caller can keep its placeholder identity.
fn parse_edid_identity(edid: &[u8]) -> Option<(String, String)> {
    if edid.len() < 128 || edid[..8] != [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00] {
        return None;
    }
    let packed = u16::from_be_bytes([edid[8], edid[9]]);
    let mut make = String::with_capacity(3);
    for shift in [10u16, 5, 0] {
        let letter = b'@' + (((packed >> shift) & 0x1F) as u8);
        if !letter.is_ascii_uppercase() {
            return None;
        }
        make.push(letter as char);
    }
    let mut model = None;
    for offset in [54usize, 72, 90, 108] {
        let descriptor = edid.get(offset..offset + 18)?;
        if descriptor[..3] != [0, 0, 0] || descriptor[3] != 0xFC {
            continue;
        }
        let text: String = descriptor[4..]
            .iter()
            .take_while(|byte| **byte != 0x0A && **byte != 0x0D)
            .map(|byte| *byte as char)
            .filter(|character| character.is_ascii_graphic() || *character == ' ')
            .collect();
        let text = text.trim();
        if !text.is_empty() {
            model = Some(text.to_owned());
        }
        break;
    }
    Some((make, model?))
}

#[derive(Debug, Clone, Copy, Default)]
struct InputCallbackStats {
    count: u64,
    total_ns: u128,
    max_ns: u128,
    buckets: [u64; 8],
}

impl InputCallbackStats {
    const LIMITS_MS: [u128; 7] = [1, 2, 4, 8, 16, 33, 100];

    fn record(&mut self, duration: Duration) {
        let ns = duration.as_nanos();
        self.count = self.count.saturating_add(1);
        self.total_ns = self.total_ns.saturating_add(ns);
        self.max_ns = self.max_ns.max(ns);
        let ms = ns / 1_000_000;
        let index = Self::LIMITS_MS
            .iter()
            .position(|limit| ms <= *limit)
            .unwrap_or(7);
        self.buckets[index] = self.buckets[index].saturating_add(1);
    }

    fn percentile_bucket_ms(&self, percentile: u64) -> &'static str {
        if self.count == 0 {
            return "n/a";
        }
        let target = self.count.saturating_mul(percentile).saturating_add(99) / 100;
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
                    6 => "<=100",
                    _ => ">100",
                };
            }
        }
        ">100"
    }

    fn report(&self) {
        if self.count == 0 {
            println!("Input callback work aggregate: count=0");
            return;
        }
        println!(
            "Input callback work aggregate: count={} avg={:.2}ms p50={}ms p95={}ms max={:.2}ms",
            self.count,
            self.total_ns as f64 / self.count as f64 / 1_000_000.0,
            self.percentile_bucket_ms(50),
            self.percentile_bucket_ms(95),
            self.max_ns as f64 / 1_000_000.0
        );
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct InputLatencyStats {
    count: u64,
    total_ms: u128,
    max_ms: u32,
    buckets: [u64; 8],
    input_to_frame_count: u64,
    input_to_frame_total_ms: u128,
    input_to_frame_max_ms: u32,
    input_to_frame_buckets: [u64; 8],
}
impl InputLatencyStats {
    const LIMITS_MS: [u32; 8] = [1, 2, 4, 8, 16, 33, 100, 500];

    fn record(&mut self, delay_ms: u32) {
        self.count = self.count.saturating_add(1);
        self.total_ms = self.total_ms.saturating_add(u128::from(delay_ms));
        self.max_ms = self.max_ms.max(delay_ms);
        let index = Self::LIMITS_MS
            .iter()
            .position(|limit| delay_ms <= *limit)
            .unwrap_or(7);
        self.buckets[index] = self.buckets[index].saturating_add(1);
    }

    fn record_input_to_frame(&mut self, delay: Duration) {
        let delay_ms = delay.as_millis().min(u128::from(u32::MAX)) as u32;
        self.input_to_frame_count = self.input_to_frame_count.saturating_add(1);
        self.input_to_frame_total_ms = self
            .input_to_frame_total_ms
            .saturating_add(u128::from(delay_ms));
        self.input_to_frame_max_ms = self.input_to_frame_max_ms.max(delay_ms);
        let index = Self::LIMITS_MS
            .iter()
            .position(|limit| delay_ms <= *limit)
            .unwrap_or(7);
        self.input_to_frame_buckets[index] = self.input_to_frame_buckets[index].saturating_add(1);
    }

    fn report(&self) {
        if self.count == 0 {
            println!("Input event-to-dispatch latency: count=0");
        } else {
            let target = (self.count * 95).div_ceil(100);
            let mut cumulative = 0_u64;
            let mut p95 = ">500";
            for (index, count) in self.buckets.iter().enumerate() {
                cumulative = cumulative.saturating_add(*count);
                if cumulative >= target {
                    p95 = match index {
                        0 => "<=1",
                        1 => "<=2",
                        2 => "<=4",
                        3 => "<=8",
                        4 => "<=16",
                        5 => "<=33",
                        6 => "<=100",
                        _ => "<=500",
                    };
                    break;
                }
            }
            println!(
                "Input event-to-dispatch latency: count={} avg={:.2}ms p95={}ms max={}ms",
                self.count,
                self.total_ms as f64 / self.count as f64,
                p95,
                self.max_ms
            );
        }
        if self.input_to_frame_count == 0 {
            println!("Input-to-frame-queue latency: count=0");
        } else {
            let target = (self.input_to_frame_count * 95).div_ceil(100);
            let mut cumulative = 0_u64;
            let mut frame_p95 = ">500";
            for (index, count) in self.input_to_frame_buckets.iter().enumerate() {
                cumulative = cumulative.saturating_add(*count);
                if cumulative >= target {
                    frame_p95 = match index {
                        0 => "<=1",
                        1 => "<=2",
                        2 => "<=4",
                        3 => "<=8",
                        4 => "<=16",
                        5 => "<=33",
                        6 => "<=100",
                        _ => "<=500",
                    };
                    break;
                }
            }
            println!(
                "Input-to-frame-queue latency: count={} avg={:.2}ms p95={}ms max={}ms",
                self.input_to_frame_count,
                self.input_to_frame_total_ms as f64 / self.input_to_frame_count as f64,
                frame_p95,
                self.input_to_frame_max_ms
            );
        }
    }
}

fn record_input_dispatch_age(stats: &Rc<RefCell<InputLatencyStats>>, event_time_ms: u32) {
    if let Ok(now_ms) = monotonic_millis() {
        stats
            .borrow_mut()
            .record(now_ms.wrapping_sub(event_time_ms));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum BackendLifecycle {
    #[default]
    Activating,
    Active,
    Paused,
    Stopping,
    Failed,
}

impl BackendLifecycle {
    fn pause(&mut self) {
        if matches!(self, Self::Active) {
            *self = Self::Paused;
        }
    }

    fn begin_activation(&mut self) -> bool {
        if matches!(self, Self::Paused) {
            *self = Self::Activating;
            true
        } else {
            false
        }
    }

    fn activate(&mut self) -> bool {
        if matches!(self, Self::Activating) {
            *self = Self::Active;
            true
        } else {
            false
        }
    }

    fn stop(&mut self) {
        if !matches!(self, Self::Failed) {
            *self = Self::Stopping;
        }
    }

    fn fail(&mut self) {
        *self = Self::Failed;
    }
}

#[derive(Default)]
struct ProbeEventState {
    lifecycle: BackendLifecycle,
    session_events: u64,
    udev_events: u64,
    drm_events: u64,
    drm_vblanks: u64,
    submitted_frames: u64,
    completed_frames: u64,
    selected_device_removed: bool,
    session_callback_error: Option<String>,
    drm_callback_error: Option<String>,
    shutdown_requested: bool,
    resource_generation: u64,
}

impl ProbeEventState {
    fn accepts_generation(&self, generation: u64) -> bool {
        self.resource_generation == generation
    }
}

fn register_drm_notifier<D: CompositorLoopData>(
    handle: &LoopHandle<'static, D>,
    notifier: DrmDeviceNotifier,
    state: Rc<RefCell<ProbeEventState>>,
    resources: Rc<RefCell<Option<DrmResourceOwner>>>,
    generation: u64,
    cursor_position: Rc<std::cell::Cell<(f64, f64)>>,
) -> Result<RegistrationToken, String> {
    handle
        .insert_source(notifier, move |event, _metadata, data: &mut D| {
            if !state.borrow().accepts_generation(generation) {
                return;
            }

            match event {
                DrmEvent::VBlank(crtc) => {
                    let completed = match resources.borrow_mut().as_mut() {
                        Some(owner) => owner.handle_vblank(crtc),
                        None => Err("DRM resource owner absent while processing vblank".into()),
                    };
                    match completed {
                        Ok(completed) => {
                            {
                                let mut state = state.borrow_mut();
                                state.drm_events += 1;
                                state.drm_vblanks += 1;
                                state.completed_frames += completed.len() as u64;
                            }
                            if let Some(wayland) = data.wayland_state() {
                                match monotonic_millis() {
                                    Ok(time_ms) => {
                                        for frame_id in &completed {
                                            let _callbacks = wayland
                                                .complete_frame_callbacks(*frame_id, time_ms);
                                        }
                                    }
                                    Err(error) => {
                                        let mut state = state.borrow_mut();
                                        state.drm_callback_error = Some(error);
                                        state.lifecycle.fail();
                                        state.shutdown_requested = true;
                                        return;
                                    }
                                }
                            }
                            // The diagnostic-only monitor retains its continuous test
                            // pattern. The interactive compositor is rendered below,
                            // after event dispatch, when its scene is dirty.
                            if data.wayland_state().is_none() && !completed.is_empty() {
                                let next = resources
                                    .borrow_mut()
                                    .as_mut()
                                    .ok_or_else(|| "DRM resource owner absent".to_owned())
                                    .and_then(|owner| {
                                        owner
                                            .render_diagnostic_frame_for_crtc(
                                                crtc,
                                                cursor_position.get(),
                                            )
                                            .map_err(|error| error.to_string())
                                    });
                                match next {
                                    Ok(Some(_)) => state.borrow_mut().submitted_frames += 1,
                                    Ok(None) => {}
                                    Err(error) => {
                                        let mut state = state.borrow_mut();
                                        state.drm_callback_error = Some(error);
                                        state.lifecycle.fail();
                                        state.shutdown_requested = true;
                                    }
                                }
                            }
                        }
                        Err(error) => {
                            let mut state = state.borrow_mut();
                            eprintln!("DRM buffer retirement failed for CRTC {crtc:?}: {error}");
                            state.drm_callback_error = Some(error.to_string());
                            state.lifecycle.fail();
                            state.shutdown_requested = true;
                        }
                    }
                }
                DrmEvent::Error(error) => {
                    let mut state = state.borrow_mut();
                    state.drm_events += 1;
                    eprintln!("DRM notifier reported a fatal event-processing error: {error}");
                    state.drm_callback_error = Some(error.to_string());
                    state.lifecycle.fail();
                    state.shutdown_requested = true;
                }
            }
        })
        .map_err(|error| format!("could not register DRM notifier: {error:?}"))
}
pub fn run(persistent: bool) -> Result<(), Box<dyn Error>> {
    run_internal::<()>(persistent, false, false, false, false)
}

/// Probe the currently attached KMS scanout framebuffer through the existing
/// libseat-owned DRM FD, before ORRERY creates output surfaces or modesets.
pub fn run_current_scanout_probe() -> Result<(), Box<dyn Error>> {
    run_internal::<()>(false, false, false, true, false)
}

/// Import the current CRTC scanout into ORRERY's selected-device Smithay EGL/GLES renderer.
pub fn run_scanout_import_probe() -> Result<(), Box<dyn Error>> {
    run_internal::<()>(false, false, false, false, true)
}

/// Allocate and export a real GBM buffer through ORRERY's selected DRM owner.
pub fn run_gbm_export_probe() -> Result<(), Box<dyn Error>> {
    run_internal::<()>(false, true, false, false, false)
}

/// Run the DRM diagnostic backend and Wayland protocol server on one calloop
/// event loop. This is an integration smoke path, not yet client presentation.
pub fn run_with_wayland() -> Result<(), Box<dyn Error>> {
    run_internal::<crate::wayland_server::WaylandState>(true, false, false, false, false)
}

/// Validate the current connector/CRTC/primary-plane atomic state with
/// DRM_MODE_ATOMIC_TEST_ONLY. This never applies a display-state change.
pub fn run_kms_test_only_probe() -> Result<(), Box<dyn Error>> {
    run_internal::<()>(false, false, true, false, false)
}

/// `D` is the calloop userdata: diagnostic modes dispatch `()`, while the
/// Wayland-enabled compositor dispatches the live `WaylandState` so display
/// requests, XWM callbacks and device events share one state instance.
fn run_internal<D: CompositorLoopData>(
    persistent: bool,
    gbm_export_probe: bool,
    kms_test_only_probe: bool,
    current_scanout_probe: bool,
    scanout_import_probe: bool,
) -> Result<(), Box<dyn Error>> {
    let diagnostic_started = Instant::now();
    println!("DIAGNOSTIC_PHASE phase=initialisation elapsed_ms=0");
    let mut event_loop: EventLoop<'static, D> = EventLoop::try_new()?;
    let mut loop_data = D::create(&mut event_loop)?;
    let with_wayland = loop_data.wayland_state().is_some();
    if let Some(state) = loop_data.wayland_state() {
        println!(
            "Wayland protocol server shares the DRM event loop: socket={}",
            state.socket_name()
        );
        println!(
            "XWayland compatibility status: {}",
            state.xwayland_status().describe()
        );
    }

    if persistent {
        println!("Starting persistent DRM event monitor; press Ctrl-C to stop.");
        println!("Shutdown is handled from libinput because the compositor owns the VT keyboard.");
    }

    let configured_path = std::env::var_os("ORRERY_DRM_DEVICE")
        .map(PathBuf::from)
        .ok_or("ORRERY_DRM_DEVICE must name the DRM primary node (for example /dev/dri/by-path/pci-0000:26:00.0-card)")?;
    let device_path = configured_path.canonicalize()?;

    let (session, session_notifier) = LibSeatSession::new()?;
    let seat = session.seat();
    let session_active = session.is_active();
    println!("libseat session acquired: {seat}; active={session_active}");
    if !session_active {
        return Err("libseat session is not active; refusing DRM device acquisition".into());
    }

    // Libinput uses the same libseat session as DRM. It opens input nodes
    // through the session interface, never through direct process permissions.
    let input_registry = Rc::new(RefCell::new(InputDeviceRegistry::default()));
    let input_events_seen = Rc::new(std::cell::Cell::new(0_u64));
    let input_dispatch_latency = Rc::new(RefCell::new(InputLatencyStats::default()));
    let input_callback_stats = Rc::new(RefCell::new(InputCallbackStats::default()));
    let last_input_at = Rc::new(Cell::new(None::<Instant>));
    // VT switching is a compositor/session operation, not a Wayland client
    // shortcut. Track the physical modifier state at the libinput boundary.
    let ctrl_pressed = Rc::new(Cell::new(false));
    let alt_pressed = Rc::new(Cell::new(false));
    let consumed_vt_keys = Rc::new(RefCell::new(HashSet::<u32>::new()));
    let cursor_position = Rc::new(std::cell::Cell::new((0.5_f64, 0.5_f64)));
    // Start the interactive output fully veiled; the calloop render loop
    // advances this transition without blocking protocol or input dispatch.
    let fade_transition = Rc::new(Cell::new(Some(FadeTransition::new(FadeDirection::In))));
    let pending_vt = Rc::new(Cell::new(None::<i32>));
    let cursor_extent = Rc::new(std::cell::Cell::new((1_i32, 1_i32)));
    let fade_black_queued = Rc::new(Cell::new(false));
    // After VT activation, submit a fresh opaque frame before starting the reveal.
    // This prevents the animation clock from advancing against a stale scanout.
    let fade_reveal_pending = Rc::new(Cell::new(false));

    // Shared event state must exist before input callbacks are registered:
    // those callbacks capture it to report fatal seat-capability failures.
    let event_state = Rc::new(RefCell::new(ProbeEventState {
        lifecycle: BackendLifecycle::Active,
        resource_generation: 0,
        ..ProbeEventState::default()
    }));

    // Keep a second libseat handle outside the input callback so the event
    // loop can issue a deferred VT request after the final black page flip.
    let mut vt_session_for_loop = session.clone();
    let input_context = if with_wayland || persistent {
        let mut context = Libinput::new_with_udev::<LibinputSessionInterface<LibSeatSession>>(
            session.clone().into(),
        );
        context
            .udev_assign_seat(&seat)
            .map_err(|_| format!("libinput could not be assigned to libseat seat {seat}"))?;

        let context = Rc::new(RefCell::new(context));
        let registry = Rc::clone(&input_registry);
        let event_counter = Rc::clone(&input_events_seen);
        let dispatch_latency = Rc::clone(&input_dispatch_latency);
        let callback_stats = Rc::clone(&input_callback_stats);
        let last_input = Rc::clone(&last_input_at);
        let input_event_state = Rc::clone(&event_state);
        let vt_ctrl_pressed = Rc::clone(&ctrl_pressed);
        let vt_alt_pressed = Rc::clone(&alt_pressed);
        let vt_consumed_keys = Rc::clone(&consumed_vt_keys);
        let mut vt_session_for_input = session.clone();
        let input_fade_transition = Rc::clone(&fade_transition);
        let input_fade_black_queued = Rc::clone(&fade_black_queued);
        let input_pending_vt = Rc::clone(&pending_vt);
        let pointer_position = Rc::clone(&cursor_position);
        let pointer_extent = Rc::clone(&cursor_extent);
        event_loop.handle().insert_source(
            LibinputInputBackend::new(context.borrow().clone()),
            move |event, _, data: &mut D| {
                let callback_started = Instant::now();
                match event {
                    InputEvent::DeviceAdded { device } => {
                        let id = device.id();
                        let capabilities = DeviceCapabilities {
                            keyboard: InputDevice::has_capability(&device, DeviceCapability::Keyboard),
                            pointer: InputDevice::has_capability(&device, DeviceCapability::Pointer),
                            touch: InputDevice::has_capability(&device, DeviceCapability::Touch),
                        };
                        registry.borrow_mut().add(id.clone(), capabilities);
                        if let Some(wayland) = data.wayland_state() {
                            let aggregate = registry.borrow().capabilities();
                            if let Err(error) = wayland.update_input_capabilities(
                                aggregate.keyboards > 0,
                                aggregate.pointers > 0,
                            ) {
                                eprintln!("Wayland seat capability update failed: {error}");
                                let mut state = input_event_state.borrow_mut();
                                state.lifecycle.fail();
                                state.session_callback_error =
                                    Some(format!("Wayland seat capability update failed: {error}"));
                                state.shutdown_requested = true;
                            }
                        }
                        println!(
                            "libinput device added: id={id} name={:?} keyboard={} pointer={} touch={}",
                            InputDevice::name(&device),
                            capabilities.keyboard,
                            capabilities.pointer,
                            capabilities.touch
                        );
                    }
                    InputEvent::DeviceRemoved { device } => {
                        let id = device.id();
                        let removed = registry.borrow_mut().remove(&id);
                        if let Some(wayland) = data.wayland_state() {
                            let aggregate = registry.borrow().capabilities();
                            if let Err(error) = wayland.update_input_capabilities(
                                aggregate.keyboards > 0,
                                aggregate.pointers > 0,
                            ) {
                                eprintln!("Wayland seat capability update failed: {error}");
                                let mut state = input_event_state.borrow_mut();
                                state.lifecycle.fail();
                                state.session_callback_error =
                                    Some(format!("Wayland seat capability update failed: {error}"));
                                state.shutdown_requested = true;
                            }
                        }
                        println!("libinput device removed: id={id} tracked={removed}");
                    }
                    InputEvent::PointerMotion { event } => {
                        last_input.set(Some(Instant::now()));
                        record_input_dispatch_age(
                            &dispatch_latency,
                            BackendInputEvent::time_msec(&event),
                        );
                        let (width, height) = pointer_extent.get();
                        let (x, y) = pointer_position.get();
                        let (next_x, next_y) = update_relative_cursor_position(
                            (x, y),
                            (event.delta_x(), event.delta_y()),
                            (width, height),
                        );
                        pointer_position.set((next_x, next_y));
                        if let Some(wayland) = data.wayland_state() {
                            let location = smithay::utils::Point::from((
                                next_x * f64::from(width.max(1)),
                                next_y * f64::from(height.max(1)),
                            ));
                            wayland.pointer_motion(location, BackendInputEvent::time_msec(&event));
                        }
                        event_counter.set(event_counter.get().saturating_add(1));
                    }
                    InputEvent::PointerMotionAbsolute { event } => {
                        last_input.set(Some(Instant::now()));
                        record_input_dispatch_age(
                            &dispatch_latency,
                            BackendInputEvent::time_msec(&event),
                        );
                        let (width, height) = pointer_extent.get();
                        let width = width.max(1);
                        let height = height.max(1);
                        let position = (
                            (event.x_transformed(width) / f64::from(width)).clamp(0.0, 1.0),
                            (event.y_transformed(height) / f64::from(height)).clamp(0.0, 1.0),
                        );
                        pointer_position.set(position);
                        if let Some(wayland) = data.wayland_state() {
                            let location = smithay::utils::Point::from((
                                position.0 * f64::from(width),
                                position.1 * f64::from(height),
                            ));
                            wayland.pointer_motion(location, BackendInputEvent::time_msec(&event));
                        }
                        event_counter.set(event_counter.get().saturating_add(1));
                    }
                    InputEvent::Keyboard { event } => {
                        last_input.set(Some(Instant::now()));
                        record_input_dispatch_age(
                            &dispatch_latency,
                            BackendInputEvent::time_msec(&event),
                        );

                        // Ctrl+Alt+F1..F12 are Linux VT-switch requests. Once
                        // libinput owns the keyboard, do not assume the kernel's
                        // legacy tty keyboard handler will still see this chord:
                        // explicitly ask the active libseat session to switch.
                        // The F-key edges are consumed so the focused client does
                        // not receive a stray function key from a VT command.
                        let evdev_key = event.key();
                        let pressed = event.state()
                            == smithay::backend::input::KeyState::Pressed;
                        match evdev_key {
                            29 | 97 => vt_ctrl_pressed.set(pressed), // left/right Ctrl
                            56 | 100 => vt_alt_pressed.set(pressed), // left/right Alt
                            _ => {}
                        }
                        let vt_number = match evdev_key {
                            59..=68 => Some((evdev_key - 58) as i32), // F1..F10
                            87 => Some(11), // F11
                            88 => Some(12), // F12
                            _ => None,
                        };
                        let already_consumed = if pressed {
                            false
                        } else {
                            vt_consumed_keys.borrow_mut().remove(&evdev_key)
                        };
                        let switch_requested = pressed
                            && vt_ctrl_pressed.get()
                            && vt_alt_pressed.get()
                            && vt_number.is_some()
                            && !vt_consumed_keys.borrow().contains(&evdev_key);
                        if switch_requested {
                            let vt = vt_number.expect("checked above");
                            vt_consumed_keys.borrow_mut().insert(evdev_key);
                            if data.wayland_state().is_some() {
                                // Keep the current VT until a fully black frame
                                // has completed its page flip. The target is then
                                // handed to libseat by the compositor loop.
                                input_pending_vt.set(Some(vt));
                                input_fade_black_queued.set(false);
                                input_fade_transition.set(Some(FadeTransition::new(FadeDirection::Out)));
                                if let Some(server) = data.wayland_state() {
                                    server.request_render();
                                }
                                println!("VT matrix cover started: target=tty{vt}");
                            } else {
                                match vt_session_for_input.change_vt(vt) {
                                    Ok(()) => println!("VT switch requested through libseat: target=tty{vt}"),
                                    Err(error) => eprintln!("VT switch request failed through libseat: target=tty{vt} error={error}"),
                                }
                            }
                        }
                        if already_consumed || switch_requested {
                            event_counter.set(event_counter.get().saturating_add(1));
                        } else {
                            // Keyboard shortcuts belong to the focused client unless
                            // explicitly reserved by ORRERY's window-manager policy.
                            // In particular Ctrl+C must reach terminal applications as
                            // the normal key sequence; it is never a compositor exit key.
                            eprintln!(
                            "libinput keyboard event: evdev_key={} xkb_keycode={} state={:?}",
                                event.key(),
                                event.key_code().raw(),
                                event.key_state()
                            );
                            event_counter.set(event_counter.get().saturating_add(1));
                            if let Some(wayland) = data.wayland_state() {
                                wayland.keyboard_input(
                                    event.key_code(),
                                    event.state(),
                                    BackendInputEvent::time_msec(&event),
                                );
                            }
                        }
                    }
                    InputEvent::PointerButton { event } => {
                        last_input.set(Some(Instant::now()));
                        record_input_dispatch_age(
                            &dispatch_latency,
                            BackendInputEvent::time_msec(&event),
                        );
                        if let Some(wayland) = data.wayland_state() {
                            wayland.pointer_button(
                                event.button_code(),
                                event.state(),
                                BackendInputEvent::time_msec(&event),
                            );
                        }
                        event_counter.set(event_counter.get().saturating_add(1));
                    }
                    _ => event_counter.set(event_counter.get().saturating_add(1)),
                }
                callback_stats
                    .borrow_mut()
                    .record(callback_started.elapsed());
            },
        )?;
        Some(context)
    } else {
        None
    };

    // UdevBackend supplies only subsequent changes after registration. Its initial
    // device snapshot must be inspected before insertion into calloop.
    let udev = UdevBackend::new(&seat)?;
    let selected_device = udev
        .device_list()
        .find(|(_, path)| path == &device_path)
        .map(|(device_id, _)| device_id);
    let Some(selected_device) = selected_device else {
        return Err(format!(
            "selected node {} was not discovered on seat {seat}",
            device_path.display()
        )
        .into());
    };

    let node = DrmNode::from_path(&device_path)?;
    println!("selected DRM node: {node} ({})", device_path.display());

    let (mut resources, drm_notifier) = DrmResourceOwner::acquire(
        session,
        SelectedDrmDevice::new(configured_path, device_path, selected_device, 1),
    )?;
    if current_scanout_probe {
        crate::kms_discovery::probe_current_scanout(&resources)?;
        println!("Current scanout probe complete: no KMS state was changed.");
        return Ok(());
    }
    if scanout_import_probe {
        let dmabuf = crate::kms_discovery::export_current_scanout_dmabuf(&resources)?
            .ok_or("no active CRTC scanout framebuffer was available for DMA-BUF import")?;
        resources.initialize_renderer()?;
        resources.probe_scanout_import(&dmabuf)?;
        println!(
            "Scanout import probe complete: EGLImage import and GPU sampling succeeded; no CPU readback or KMS state change occurred."
        );
        return Ok(());
    }
    if persistent {
        // Capture and import the outgoing VT scanout before output surfaces are
        // created. Every failure is best-effort and preserves the black reveal.
        let outgoing_scanout = match crate::kms_discovery::export_current_scanout_dmabuf(&resources)
        {
            Ok(Some(dmabuf)) => Some(dmabuf),
            Ok(None) => {
                eprintln!("Startup terminal handover unavailable: no exportable active CRTC framebuffer; using black reveal");
                None
            }
            Err(error) => {
                eprintln!("Startup terminal handover capture failed; using black reveal: {error}");
                None
            }
        };
        resources.initialize_renderer()?;
        if let Some(dmabuf) = outgoing_scanout {
            if let Err(error) = resources.retain_startup_handover(dmabuf) {
                eprintln!("Startup terminal handover import failed; using black reveal: {error}");
            }
        }
    }
    println!(
        "Smithay DRM device initialised: atomic_modesetting={}, crtcs={}, generation={}, selector={}, resolved_node={}, dev_t={}",
        resources.drm().is_atomic(),
        resources.drm().crtcs().len(),
        resources.identity().generation(),
        resources.identity().configured_path().display(),
        resources.identity().resolved_node_path().display(),
        resources.identity().discovered_device_id()
    );
    crate::kms_discovery::report_connector_inventory(&mut resources)?;
    println!(
        "DIAGNOSTIC_PHASE phase=host_inventory_complete elapsed_ms={}",
        diagnostic_started.elapsed().as_millis()
    );
    if let Some(output) = resources.output_surfaces().first() {
        let mode_size = output.mode().size();
        cursor_extent.set((mode_size.0 as i32, mode_size.1 as i32));
        println!(
            "Software cursor enabled: output_extent={}x{} initial_position=50%,50%",
            mode_size.0, mode_size.1
        );
    }
    if kms_test_only_probe {
        crate::kms_discovery::probe_atomic_test_only(&resources)?;
        println!("KMS TEST_ONLY probe complete: no display-state changes were applied.");
        return Ok(());
    }
    if gbm_export_probe {
        resources.initialize_renderer()?;
        resources.probe_gbm_export()?;
        println!(
            "GBM export probe complete: allocation and DMA-BUF export verified; wgpu import, same-device EGL proof, synchronization and Smithay consumption remain outstanding."
        );
        return Ok(());
    }
    let resource_generation = resources.identity().generation();
    // The input source is registered before DRM resources are fully initialised.
    // Publish the real generation before the event loop begins dispatching.
    event_state.borrow_mut().resource_generation = resource_generation;
    let initial_extent = selected_output_extent(&resources)
        .ok_or("no buffered DRM output is available for pointer coordinate mapping")?;
    cursor_extent.set(initial_extent);
    println!(
        "Software cursor coordinate extent: {}x{}",
        initial_extent.0, initial_extent.1
    );
    let resources = Rc::new(RefCell::new(Some(resources)));
    let session_active = {
        let owner = resources.borrow();
        let owner = owner
            .as_ref()
            .ok_or("DRM resource owner unexpectedly absent")?;
        let _gbm = owner.gbm_device();
        owner.session_is_active()
    };
    println!("Smithay GBM device initialised successfully; libseat_active={session_active}");
    println!(
        "DIAGNOSTIC_PHASE phase=compositor_ready elapsed_ms={}",
        diagnostic_started.elapsed().as_millis()
    );

    let session_state = Rc::clone(&event_state);
    let session_resources = Rc::clone(&resources);
    let session_fade_transition = Rc::clone(&fade_transition);
    let session_fade_black_queued = Rc::clone(&fade_black_queued);
    let session_fade_reveal_pending = Rc::clone(&fade_reveal_pending);
    let session_handle = event_loop.handle().clone();
    let session_cursor_position = Rc::clone(&cursor_position);
    let session_input_context = input_context.clone();
    event_loop
        .handle()
        .insert_source(session_notifier, move |event, _, data| match event {
            SessionEvent::PauseSession => {
                let was_active = {
                    let mut state = session_state.borrow_mut();
                    state.session_events += 1;
                    let was_active = state.lifecycle == BackendLifecycle::Active;
                    state.lifecycle.pause();
                    was_active
                };
                if was_active {
                    println!("libseat event: session paused; suspending input and DRM operations while retaining device resources");
                    if let Some(context) = session_input_context.as_ref() {
                        context.borrow_mut().suspend();
                    }
                    if let Some(owner) = session_resources.borrow_mut().as_mut() {
                        owner.pause();
                    }
                } else {
                    println!("libseat pause acknowledged; DRM/input were already suspended after the VT handoff request");
                }
                // The outgoing VT now owns the display. Keep no active animation
                // timer while paused; activation begins a fresh reveal.
                session_fade_transition.set(None);
                session_fade_black_queued.set(false);
                session_fade_reveal_pending.set(false);
            }
            SessionEvent::ActivateSession => {
                println!("libseat event: session activated; resuming input and reactivating retained DRM resources");
                if let Some(context) = session_input_context.as_ref() {
                    if context.borrow_mut().resume().is_err() {
                        let mut state = session_state.borrow_mut();
                        state.lifecycle.fail();
                        state.session_callback_error =
                            Some("libinput resume failed".to_owned());
                        state.shutdown_requested = true;
                        return;
                    }
                }
                {
                    let mut state = session_state.borrow_mut();
                    state.session_events += 1;
                    if !state.lifecycle.begin_activation() {
                        state.lifecycle.fail();
                        state.session_callback_error = Some(
                            "session activation arrived outside the Paused lifecycle state"
                                .to_owned(),
                        );
                        state.shutdown_requested = true;
                        return;
                    }
                }

                let activation_result = session_resources
                    .borrow_mut()
                    .as_mut()
                    .ok_or_else(|| "DRM resource owner absent during session activation".to_owned())
                    .and_then(|owner| {
                        owner.activate().map_err(|error| {
                            format!("retained DRM device activation failed: {error}")
                        })
                    });

                match activation_result {
                    Ok(()) => {
                        {
                            let mut state = session_state.borrow_mut();
                            if !state.lifecycle.activate() {
                                state.lifecycle.fail();
                                state.session_callback_error = Some(
                                    "backend lifecycle rejected activation of retained DRM resources"
                                        .to_owned(),
                                );
                                state.shutdown_requested = true;
                                return;
                            }
                        }
                        let generation = session_resources
                            .borrow()
                            .as_ref()
                            .map(|owner| owner.identity().generation())
                            .unwrap_or_default();
                        println!(
                            "DRM resource generation {generation} reactivated successfully; retained FD, GBM, EGL and output surfaces"
                        );
                        // The interactive compositor must repaint its retained
                        // scene after VT activation. Diagnostic test-pattern frames
                        // are reserved for the standalone DRM monitor and must never
                        // be submitted on the Wayland compositor path.
                        if let Some(server) = data.wayland_state() {
                            // First repaint an opaque frame on the reactivated KMS
                            // device. Start the reveal clock only after that frame is
                            // accepted for presentation by the output swapchain.
                            session_fade_transition.set(None);
                            session_fade_black_queued.set(false);
                            session_fade_reveal_pending.set(true);
                            server.request_render();
                        } else {
                            let render_result = session_resources
                                .borrow_mut()
                                .as_mut()
                                .ok_or_else(|| "DRM resource owner disappeared after activation".to_owned())
                                .and_then(|owner| {
                                    owner.render_diagnostic_frames(session_cursor_position.get()).map_err(|error| {
                                        format!("diagnostic frame submission failed: {error}")
                                    })
                                });
                            match render_result {
                                Ok(submitted) => {
                                    session_state.borrow_mut().submitted_frames += submitted as u64;
                                }
                                Err(error) => {
                                    eprintln!("DRM diagnostic rendering failed after resume: {error}");
                                    let mut state = session_state.borrow_mut();
                                    state.session_callback_error = Some(error);
                                    state.lifecycle.fail();
                                    state.shutdown_requested = true;
                                }
                            }
                        }
                    }
                    Err(error) => {
                        eprintln!("DRM device reactivation failed: {error}");
                        let mut state = session_state.borrow_mut();
                        state.session_callback_error = Some(error);
                        state.lifecycle.fail();
                        state.shutdown_requested = true;
                    }
                }
            }
        })?;

    let udev_state = Rc::clone(&event_state);
    event_loop
        .handle()
        .insert_source(udev, move |event, _, _| {
            let mut state = udev_state.borrow_mut();
            state.udev_events += 1;
            match event {
                UdevEvent::Added { device_id, path } => {
                    println!("udev: DRM device added: {device_id} at {}", path.display());
                }
                UdevEvent::Changed { device_id } => {
                    println!("udev: DRM device changed: {device_id}");
                }
                UdevEvent::Removed { device_id } => {
                    println!("udev: DRM device removed: {device_id}");
                    if device_id == selected_device {
                        state.selected_device_removed = true;
                        state.lifecycle.fail();
                        state.shutdown_requested = true;
                    }
                }
            }
        })?;

    // Retain the DRM notifier registration across VT switches; the same DRM
    // FD and device remain alive and resume through DrmDevice::activate(false).
    let initial_drm_token = register_drm_notifier(
        &session_handle,
        drm_notifier,
        Rc::clone(&event_state),
        Rc::clone(&resources),
        resource_generation,
        Rc::clone(&cursor_position),
    )
    .map_err(std::io::Error::other)?;
    let _drm_registration = initial_drm_token;

    let dispatch_error = if persistent {
        use calloop::signals::{Signal, Signals};

        // calloop's signalfd source integrates shutdown into the same event loop.
        // Signals are blocked on this thread and unblocked when the source is dropped.
        let signal_state = Rc::clone(&event_state);
        event_loop.handle().insert_source(
            Signals::new(&[Signal::SIGINT, Signal::SIGTERM])?,
            move |event, _, _| {
                println!("Shutdown signal received: {:?}", event.signal());
                let mut state = signal_state.borrow_mut();
                state.lifecycle.stop();
                state.shutdown_requested = true;
            },
        )?;

        // The DRM notifier is registered before the first commit so page-flip
        // completion cannot race an absent event source. It remains registered
        // across VT switches alongside the retained DRM device.
        // Queue a real compositor-owned clear/scene frame before publishing
        // Wayland outputs. The old diagnostic renderer paints a numbered test
        // pattern and is strictly limited to the standalone --monitor-drm mode.
        let initial_render = {
            let mut owner = resources.borrow_mut();
            let owner = owner
                .as_mut()
                .ok_or("DRM resource owner disappeared before initial rendering")?;
            if with_wayland {
                let crtcs = owner.available_buffered_crtcs();
                let mut submitted = 0usize;
                for crtc in crtcs {
                    if owner
                        .render_client_frame_for_crtc(
                            crtc,
                            &[],
                            cursor_position.get(),
                            None,
                            1.0,
                            None,
                        )?
                        .is_some()
                    {
                        submitted += 1;
                    }
                }
                Ok::<usize, Box<dyn Error>>(submitted)
            } else {
                owner.render_diagnostic_frames(cursor_position.get())
            }
        };
        match initial_render {
            Ok(submitted) => {
                event_state.borrow_mut().submitted_frames += submitted as u64;
                println!(
                    "Initial {} frames queued: {submitted}",
                    if with_wayland {
                        "compositor"
                    } else {
                        "diagnostic"
                    }
                );

                // Advertise only outputs whose generation-owned GBM surfaces
                // accepted their initial frame submission. A retained KMS
                // surface or test-only validation alone is not an active output.
                if let Some(server) = loop_data.wayland_state() {
                    let descriptors = resources
                        .borrow()
                        .as_ref()
                        .map(|owner| {
                            owner
                                .output_surfaces()
                                .iter()
                                .filter(|output| output.is_buffered())
                                .map(|output| {
                                    let identity = connector_edid(owner.drm(), output.connector())
                                        .and_then(|edid| parse_edid_identity(&edid));
                                    (
                                        format!("ORRERY-{}", u32::from(output.connector())),
                                        smithay::output::Mode::from(output.mode()),
                                        identity,
                                    )
                                })
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_default();

                    if submitted != descriptors.len() {
                        let error = format!(
                            "refusing to advertise Wayland outputs: queued initial frames={submitted}, buffered outputs={}",
                            descriptors.len()
                        );
                        eprintln!("{error}");
                        let mut state = event_state.borrow_mut();
                        state.drm_callback_error = Some(error);
                        state.lifecycle.fail();
                        state.shutdown_requested = true;
                    } else if let Err(error) = server.publish_outputs(&descriptors) {
                        eprintln!("Wayland output publication failed: {error}");
                        let mut state = event_state.borrow_mut();
                        state.drm_callback_error = Some(error);
                        state.lifecycle.fail();
                        state.shutdown_requested = true;
                    }
                }
            }
            Err(error) => {
                let mut state = event_state.borrow_mut();
                state.drm_callback_error =
                    Some(format!("initial output rendering failed: {error}"));
                state.lifecycle.fail();
                state.shutdown_requested = true;
            }
        }

        // Begin the startup reveal only after the initial opaque-black KMS
        // frame has been queued; renderer and DRM initialisation time must not
        // consume the visible transition duration.
        if with_wayland {
            fade_transition.set(Some(FadeTransition::new(FadeDirection::In)));
        }

        // Launch Kitty only after the matrix reveal has been presented.
        let mut launch_client_pending = with_wayland;

        let mut dispatch_error = None;
        // Publish the initial globals, wl_output state and any pre-loop events
        // before the loop blocks on the event sources.
        if let Some(server) = loop_data.wayland_state() {
            if let Err(error) = server.flush_clients() {
                dispatch_error = Some(error);
            }
        }
        let mut shutdown_fade_started = false;
        while dispatch_error.is_none()
            && !event_state.borrow().shutdown_requested
            && !loop_data
                .wayland_state()
                .is_some_and(|wayland| wayland.shutdown_complete())
        {
            let window_animation_active = loop_data
                .wayland_state()
                .is_some_and(|server| server.window_animations_active());
            let transition_active = fade_transition.get().is_some()
                || fade_reveal_pending.get()
                || window_animation_active;
            let dispatch_interval = if transition_active {
                Duration::from_millis(16)
            } else {
                DRM_MONITOR_POLL_INTERVAL
            };
            if let Err(error) = event_loop.dispatch(Some(dispatch_interval), &mut loop_data) {
                dispatch_error = Some(error.to_string());
                break;
            }

            // Drain every event queued during that dispatch: key presses, focus
            // changes, pointer events and completed wl_callback.done all sit in
            // wayland-backend's per-client write buffer until an explicit
            // flush. The display source is read-only, so it only wakes when a
            // client sends a request; an idle client waiting on a frame
            // callback would otherwise deadlock against the server.
            if let Some(server) = loop_data.wayland_state() {
                if let Err(error) = server.flush_clients() {
                    dispatch_error = Some(error);
                    break;
                }
            }

            if let Some(server) = loop_data.wayland_state() {
                server.advance_window_animations(Instant::now());
                // Super+Shift+Q is an orderly exit: fade the live scene to
                // black before releasing the DRM/GBM/EGL resource generation.
                // A pending VT transition owns its own fade and takes priority.
                if server.shutdown_requested()
                    && pending_vt.get().is_none()
                    && !shutdown_fade_started
                {
                    shutdown_fade_started = true;
                    fade_black_queued.set(false);
                    fade_transition.set(Some(FadeTransition::new(FadeDirection::Out)));
                    server.request_render();
                    println!("Compositor matrix cover started: duration=1600ms; waiting for final black page flip");
                }

                // Never touch DRM/GBM while libseat has paused the VT session.
                // Leave the scene invalidation pending; activation re-enables the
                // retained DRM device before this loop can render again.
                let session_active = event_state.borrow().lifecycle == BackendLifecycle::Active;
                let transition = fade_transition.get();
                let reveal_pending = fade_reveal_pending.get();
                let now = Instant::now();
                let (transition_progress, fade_finished) = transition
                    .map(|transition| transition.frame(now))
                    .unwrap_or((0.0, false));
                let fade_alpha = if reveal_pending {
                    1.0
                } else {
                    match transition.map(|transition| transition.direction) {
                        Some(FadeDirection::In) => 1.0 - transition_progress,
                        Some(FadeDirection::Out) | None => 0.0,
                    }
                };
                let matrix_transition = transition.map(|transition| MatrixTransitionSample {
                    elapsed_seconds: now
                        .saturating_duration_since(transition.started_at)
                        .as_secs_f32(),
                    progress: transition_progress,
                    cover: matches!(transition.direction, FadeDirection::Out),
                    seed: 23.0,
                });
                if transition.is_some() || reveal_pending {
                    // A final endpoint frame is required even when the easing
                    // curve has reached 1.0 between two event-loop iterations.
                    server.request_render();
                }
                let available_crtcs = if session_active {
                    resources
                        .borrow()
                        .as_ref()
                        .map(DrmResourceOwner::available_buffered_crtcs)
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                let mut switched_vt_this_iteration = false;
                let black_frame_retired = resources
                    .borrow()
                    .as_ref()
                    .is_some_and(|owner| !owner.has_pending_frames());
                if pending_vt.get().is_some()
                    && fade_finished
                    && fade_black_queued.get()
                    && black_frame_retired
                    && !available_crtcs.is_empty()
                {
                    if let Some(vt) = pending_vt.take() {
                        match vt_session_for_loop.change_vt(vt) {
                            Ok(()) => {
                                switched_vt_this_iteration = true;
                                // libseat's VT request is asynchronous. Suspend input
                                // and KMS only after every submitted frame has retired,
                                // so the next event-loop tick cannot race the kernel's
                                // VT ownership change with another page-flip commit.
                                if let Some(context) = input_context.as_ref() {
                                    context.borrow_mut().suspend();
                                }
                                if let Some(owner) = resources.borrow_mut().as_mut() {
                                    owner.pause();
                                }
                                event_state.borrow_mut().lifecycle.pause();
                                println!("VT switch requested after all matrix-cover page flips retired; input and DRM paused pending libseat acknowledgement: target=tty{vt}");
                            }
                            Err(error) => {
                                eprintln!("VT switch request failed after fade-out: target=tty{vt} error={error}");
                                pending_vt.set(None);
                                fade_transition.set(Some(FadeTransition::new(FadeDirection::In)));
                                fade_black_queued.set(false);
                                server.request_render();
                            }
                        }
                    }
                }
                if !switched_vt_this_iteration
                    && !available_crtcs.is_empty()
                    && server.take_render_request()
                {
                    for crtc in available_crtcs {
                        let surfaces = server.mapped_toplevels();
                        let input_at = last_input_at.take();
                        let rendered = resources
                            .borrow_mut()
                            .as_mut()
                            .ok_or_else(|| {
                                "DRM resource owner disappeared during scene rendering".to_owned()
                            })
                            .and_then(|owner| {
                                owner
                                    .render_client_frame_for_crtc(
                                        crtc,
                                        &surfaces,
                                        cursor_position.get(),
                                        input_at,
                                        fade_alpha,
                                        matrix_transition,
                                    )
                                    .map_err(|error| error.to_string())
                            });
                        match rendered {
                            Ok(Some(frame_id)) => {
                                if let Some(input_at) = input_at {
                                    input_dispatch_latency
                                        .borrow_mut()
                                        .record_input_to_frame(input_at.elapsed());
                                }
                                if let Err(error) =
                                    server.capture_frame_callbacks(frame_id, &surfaces)
                                {
                                    let mut state = event_state.borrow_mut();
                                    state.drm_callback_error = Some(error);
                                    state.lifecycle.fail();
                                    state.shutdown_requested = true;
                                    break;
                                }
                                event_state.borrow_mut().submitted_frames += 1;
                                if reveal_pending {
                                    fade_reveal_pending.set(false);
                                    fade_transition
                                        .set(Some(FadeTransition::new(FadeDirection::In)));
                                } else if fade_finished {
                                    match transition.map(|t| t.direction) {
                                        Some(FadeDirection::In) => fade_transition.set(None),
                                        Some(FadeDirection::Out) => {
                                            fade_black_queued.set(true);
                                            if server.shutdown_requested()
                                                && pending_vt.get().is_none()
                                            {
                                                // The endpoint has been queued; stop
                                                // requesting animation frames and wait
                                                // for the page-flip retirement below.
                                                fade_transition.set(None);
                                            }
                                        }
                                        None => {}
                                    }
                                    if launch_client_pending
                                        && fade_finished
                                        && transition.map(|t| t.direction)
                                            == Some(FadeDirection::In)
                                    {
                                        launch_client_pending = false;
                                        match server.launch_diagnostic_client() {
                                            Ok(pid) => println!("Startup matrix reveal completed; Kitty launched: pid={pid}"),
                                            Err(error) => eprintln!("Startup matrix reveal completed; Kitty launch failed: {error}"),
                                        }
                                    }
                                }
                            }
                            Ok(None) => {}
                            Err(error)
                                if error.contains("GPU completion fence timed out")
                                    || error.contains("GPU completion fence wait failed")
                                    || error.contains("unsupported GPU fence type") =>
                            {
                                // A transient GPU completion miss is a dropped
                                // frame, not a reason to terminate the Wayland
                                // session. KMS keeps scanning out the last good
                                // buffer; retry on the next event-loop interval.
                                eprintln!(
                                    "DRM frame deferred for CRTC {crtc:?}; retaining last scanout and retrying: {error}"
                                );
                                server.request_render();
                            }
                            Err(error) => {
                                eprintln!(
                                    "DRM client-scene rendering failed for CRTC {crtc:?}: {error}"
                                );
                                let mut state = event_state.borrow_mut();
                                state.drm_callback_error = Some(error);
                                state.lifecycle.fail();
                                state.shutdown_requested = true;
                                break;
                            }
                        }
                    }
                }

                if shutdown_fade_started && fade_black_queued.get() {
                    let final_black_frame_retired = resources
                        .borrow()
                        .as_ref()
                        .is_some_and(|owner| !owner.has_pending_frames());
                    if final_black_frame_retired {
                        println!(
                            "Compositor matrix cover completed: final black frame page-flip retired"
                        );
                        server.complete_shutdown();
                    }
                }
            }

            let expired_frames = resources
                .borrow()
                .as_ref()
                .map(|owner| {
                    owner.expired_pending_frames(Instant::now(), DRM_FRAME_COMPLETION_TIMEOUT)
                })
                .unwrap_or_default();
            if !expired_frames.is_empty() {
                let detail = expired_frames
                    .iter()
                    .map(|(crtc, frame_id)| format!("CRTC {crtc:?} frame {frame_id}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                eprintln!(
                    "DRM page-flip completion deadline exceeded ({DRM_FRAME_COMPLETION_TIMEOUT:?}): {detail}"
                );
                let mut state = event_state.borrow_mut();
                state.drm_callback_error = Some(format!("page-flip completion timeout: {detail}"));
                state.lifecycle.fail();
                state.shutdown_requested = true;
            }
        }
        dispatch_error
    } else {
        // Bounded source-registration smoke; not a persistent lifecycle test.
        event_loop
            .dispatch(Some(Duration::from_millis(100)), &mut loop_data)
            .err()
            .map(|error| error.to_string())
    };

    let wayland_dispatch_error = loop_data
        .wayland_state()
        .and_then(|wayland| wayland.dispatch_error());
    if wayland_dispatch_error.is_some() {
        let mut state = event_state.borrow_mut();
        state.lifecycle.fail();
        state.shutdown_requested = true;
    }

    println!(
        "DIAGNOSTIC_PHASE phase=shutdown elapsed_ms={}",
        diagnostic_started.elapsed().as_millis()
    );
    if let Some(owner) = resources.borrow().as_ref() {
        owner.report_frame_timing();
    }
    println!(
        "Diagnostic input aggregate: non_device_events_observed={}",
        input_events_seen.get()
    );
    input_dispatch_latency.borrow().report();
    input_callback_stats.borrow().report();
    if let Some(server) = loop_data.wayland_state() {
        let (received, forwarded, intercepted, unavailable) = server.keyboard_diagnostic_summary();
        println!(
            "Keyboard aggregate: received={} forwarded={} compositor_shortcuts={} unavailable={}",
            received, forwarded, intercepted, unavailable
        );
        println!(
            "XWayland compatibility status: {}",
            server.xwayland_status().describe()
        );
    }

    let input_capabilities = input_registry.borrow().capabilities();
    println!(
        "Input monitor stopped: devices={}, keyboards={}, pointers={}, touchscreens={}, non-device_events_observed={}",
        input_capabilities.devices,
        input_capabilities.keyboards,
        input_capabilities.pointers,
        input_capabilities.touchscreens,
        input_events_seen.get()
    );

    let state = event_state.borrow();
    let session_callback_error = state.session_callback_error.clone();
    let drm_callback_error = state.drm_callback_error.clone();
    let selected_device_removed = state.selected_device_removed;
    println!(
        "DRM/GBM monitor stopped: lifecycle={:?}, session_events={}, udev_events={}, drm_events={}, drm_vblanks={}, submitted_frames={}, completed_frames={}, selected_device_removed={}, drm_active={}",
        state.lifecycle,
        state.session_events,
        state.udev_events,
        state.drm_events,
        state.drm_vblanks,
        state.submitted_frames,
        state.completed_frames,
        selected_device_removed,
        resources
            .borrow()
            .as_ref()
            .map(|owner| owner.drm().is_active())
            .unwrap_or(false)
    );
    drop(state);

    // Stop dispatching before teardown. The owner releases GBM first; the DRM
    // notifier and libseat notifier remain in calloop until the event loop drops.
    // This matters because Smithay's LibSeatSession is a Weak handle while its
    // notifier owns the strong session implementation. The Wayland/XWayland
    // dispatch state is released before the event loop drops its registered
    // display, socket and XWayland sources.
    drop(loop_data);
    drop(resources);
    drop(event_loop);

    if let Some(error) = wayland_dispatch_error {
        return Err(format!("Wayland protocol dispatch failed: {error}").into());
    }
    if let Some(error) = dispatch_error {
        return Err(format!("calloop dispatch failed: {error}").into());
    }
    if let Some(error) = session_callback_error {
        return Err(format!("DRM reactivation failed during session callback: {error}").into());
    }
    if let Some(error) = drm_callback_error {
        return Err(format!("DRM event processing failed: {error}").into());
    }
    if selected_device_removed {
        return Err("selected DRM device was removed during the preflight".into());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        parse_edid_identity, update_relative_cursor_position, BackendLifecycle, FadeDirection,
        FadeTransition, ProbeEventState, TRANSITION_DURATION,
    };
    use std::time::{Duration, Instant};

    #[test]
    fn cover_and_reveal_use_the_same_transition_progress() {
        let started_at = Instant::now();
        let fade_in = FadeTransition {
            started_at,
            direction: FadeDirection::In,
        };
        let fade_out = FadeTransition {
            started_at,
            direction: FadeDirection::Out,
        };

        for elapsed in [Duration::ZERO, TRANSITION_DURATION / 2, TRANSITION_DURATION] {
            let now = started_at + elapsed;
            let (in_progress, in_finished) = fade_in.frame(now);
            let (out_progress, out_finished) = fade_out.frame(now);
            assert!((in_progress - out_progress).abs() < 0.00001);
            assert_eq!(in_finished, out_finished);
        }
    }

    #[test]
    fn relative_pointer_motion_is_scaled_by_output_extent() {
        let position = update_relative_cursor_position((0.5, 0.5), (960.0, -540.0), (3840, 2160));
        assert!((position.0 - 0.75).abs() < f64::EPSILON);
        assert!((position.1 - 0.25).abs() < f64::EPSILON);
    }

    #[test]
    fn relative_pointer_motion_is_clamped_to_output_bounds() {
        assert_eq!(
            update_relative_cursor_position((0.98, 0.02), (500.0, -500.0), (1920, 1080)),
            (1.0, 0.0)
        );
    }

    #[test]
    fn relative_pointer_motion_handles_zero_sized_extent_without_division_by_zero() {
        assert_eq!(
            update_relative_cursor_position((0.5, 0.5), (1.0, -1.0), (0, 0)),
            (1.0, 0.0)
        );
    }

    #[test]
    fn stale_resource_generation_callbacks_are_rejected() {
        let state = ProbeEventState {
            resource_generation: 2,
            ..ProbeEventState::default()
        };

        assert!(state.accepts_generation(2));
        assert!(!state.accepts_generation(1));
    }

    #[test]
    fn activation_is_only_permitted_from_paused() {
        for initial in [
            BackendLifecycle::Activating,
            BackendLifecycle::Active,
            BackendLifecycle::Stopping,
            BackendLifecycle::Failed,
        ] {
            let mut lifecycle = initial;
            assert!(!lifecycle.begin_activation());
            assert_eq!(lifecycle, initial);
        }
        let mut lifecycle = BackendLifecycle::Paused;
        assert!(lifecycle.begin_activation());
        assert_eq!(lifecycle, BackendLifecycle::Activating);
    }

    #[test]
    fn activation_is_only_permitted_after_acquisition() {
        for initial in [
            BackendLifecycle::Active,
            BackendLifecycle::Paused,
            BackendLifecycle::Stopping,
            BackendLifecycle::Failed,
        ] {
            let mut lifecycle = initial;
            assert!(!lifecycle.activate());
            assert_eq!(lifecycle, initial);
        }
        let mut lifecycle = BackendLifecycle::Activating;
        assert!(lifecycle.activate());
        assert_eq!(lifecycle, BackendLifecycle::Active);
    }

    #[test]
    fn session_resume_reactivates_retained_resources() {
        let mut lifecycle = BackendLifecycle::Active;
        lifecycle.pause();
        assert_eq!(lifecycle, BackendLifecycle::Paused);

        // Reactivation preserves the existing DRM/GBM/EGL resource generation.
        assert!(lifecycle.begin_activation());
        assert_eq!(lifecycle, BackendLifecycle::Activating);
        assert!(lifecycle.activate());
        assert_eq!(lifecycle, BackendLifecycle::Active);
    }

    #[test]
    fn session_resume_failure_is_terminal() {
        let mut lifecycle = BackendLifecycle::Active;
        lifecycle.pause();
        lifecycle.fail();
        assert_eq!(lifecycle, BackendLifecycle::Failed);

        lifecycle.stop();
        assert_eq!(lifecycle, BackendLifecycle::Failed);
    }

    #[test]
    fn selected_device_failure_is_terminal() {
        let mut lifecycle = BackendLifecycle::Active;
        lifecycle.fail();
        assert_eq!(lifecycle, BackendLifecycle::Failed);
    }

    #[test]
    fn orderly_shutdown_transitions_active_or_paused_state() {
        let mut lifecycle = BackendLifecycle::Active;
        lifecycle.stop();
        assert_eq!(lifecycle, BackendLifecycle::Stopping);

        lifecycle = BackendLifecycle::Paused;
        lifecycle.stop();
        assert_eq!(lifecycle, BackendLifecycle::Stopping);
    }

    #[test]
    fn invalid_or_repeated_transitions_do_not_resurrect_failed_state() {
        let mut lifecycle = BackendLifecycle::Failed;
        lifecycle.pause();
        lifecycle.stop();
        assert_eq!(lifecycle, BackendLifecycle::Failed);
    }

    #[test]
    fn edid_identity_decodes_manufacturer_and_monitor_name() {
        let mut edid = vec![0u8; 128];
        edid[..8].copy_from_slice(&[0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00]);
        // "SAM": S=19, A=1, M=13 packed into the 5-bit PNP fields.
        edid[8..10].copy_from_slice(&0x4C2Du16.to_be_bytes());
        edid[90..108].copy_from_slice(&[
            0, 0, 0, 0xFC, 0x00, b'U', b'3', b'2', b'J', b'5', b'9', b'x', 0x0A, b' ', b' ', b' ',
            b' ', b' ',
        ]);
        let (make, model) = parse_edid_identity(&edid).expect("identity");
        assert_eq!(make, "SAM");
        assert_eq!(model, "U32J59x");
    }

    #[test]
    fn edid_identity_rejects_bad_header_and_missing_name() {
        let mut edid = vec![0u8; 128];
        assert_eq!(parse_edid_identity(&edid), None);
        edid[..8].copy_from_slice(&[0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00]);
        edid[8..10].copy_from_slice(&0x4C2Du16.to_be_bytes());
        assert_eq!(parse_edid_identity(&edid), None);
    }
}
