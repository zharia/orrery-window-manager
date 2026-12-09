//! ORRERY native Wayland compositor entry point.

mod drm_resources;
mod hardware_probe;
mod input;
mod kms_discovery;
#[allow(dead_code)]
mod matrix_rain;
mod wayland_server;
mod window_animation;

fn main() {
    let result = match std::env::args().nth(1).as_deref() {
        Some("--probe-drm") => hardware_probe::run(false),
        Some("--monitor-drm") => hardware_probe::run(true),
        Some("--probe-gbm-export") => hardware_probe::run_gbm_export_probe(),
        Some("--probe-current-scanout") => hardware_probe::run_current_scanout_probe(),
        Some("--probe-scanout-import") => hardware_probe::run_scanout_import_probe(),
        Some("--probe-kms-test-only") => hardware_probe::run_kms_test_only_probe(),
        Some("--wayland-smoke") => wayland_server::run(),
        Some("--compositor-smoke") => hardware_probe::run_with_wayland(),
        Some("--help") | Some("-h") => {
            println!("ORRERY compositor");
            println!();
            println!("Usage:");
            println!(
                "  ORRERY_DRM_DEVICE=/dev/dri/by-path/<pci>-card orrery-compositor --probe-drm"
            );
            println!(
                "  ORRERY_DRM_DEVICE=/dev/dri/by-path/<pci>-card orrery-compositor --monitor-drm"
            );
            println!(
                "  ORRERY_DRM_DEVICE=/dev/dri/by-path/<pci>-card orrery-compositor --probe-gbm-export"
            );
            println!(
                "  ORRERY_DRM_DEVICE=/dev/dri/by-path/<pci>-card orrery-compositor --probe-current-scanout"
            );
            println!(
                "  ORRERY_DRM_DEVICE=/dev/dri/by-path/<pci>-card orrery-compositor --probe-scanout-import"
            );
            println!(
                "  ORRERY_DRM_DEVICE=/dev/dri/by-path/<pci>-card orrery-compositor --probe-kms-test-only"
            );
            println!(
                "  ORRERY_DRM_DEVICE=/dev/dri/by-path/<pci>-card orrery-compositor --compositor-smoke"
            );
            println!();
            println!("The DRM probe acquires a libseat session and initialises Smithay DRM/GBM");
            println!("without modesetting or changing connector state.");
            println!("--monitor-drm runs a persistent event monitor until SIGINT/SIGTERM,");
            println!("but is not yet an interactive Wayland compositor.");
            println!(
                "--probe-kms-test-only validates current connector/CRTC/primary-plane atomic state"
            );
            println!("with DRM_MODE_ATOMIC_TEST_ONLY; it does not apply display changes.");
            println!("--probe-gbm-export allocates and exports a real single-plane GBM BO");
            println!("from the selected device; it does not yet test wgpu or zero-copy.");
            println!("--probe-current-scanout inspects the currently attached CRTC framebuffer");
            println!(
                "and attempts PRIME export before ORRERY creates output surfaces; it is read-only."
            );
            println!("--probe-scanout-import imports the current scanout DMA-BUF into the selected-device");
            println!("Smithay EGL/GLES renderer; it does not render or modeset.");
            println!(
                "--wayland-smoke exposes compositor, SHM and XDG shell; it has no physical input backend."
            );
            println!(
                "--compositor-smoke combines the Wayland server, DRM client presentation and libinput routing on one calloop event loop."
            );
            println!(
                "It publishes wl_output after initial DRM frame submission; wl_seat keyboard/pointer capabilities are available before clients bind."
            );
            println!(
                "Keyboard events are delivered to the focused client; pointer motion/buttons use mapped XDG surface hit-testing and click-to-focus."
            );
            println!(
                "MVP controls: middle-button drag moves a window; Alt+Arrow resizes; Alt+F4 requests close."
            );
            println!(
                "Target-hardware MVP acceptance and remaining interaction verification are still required."
            );
            return;
        }
        Some(other) => {
            eprintln!("Unknown argument: {other}");
            eprintln!("Run with --help for usage.");
            std::process::exit(2);
        }
        None => {
            eprintln!("No compositor mode selected.");
            eprintln!("Run with --compositor-smoke from a Linux VT to start the interactive DRM/Wayland compositor.");
            eprintln!("Run with --help to see diagnostic and protocol-smoke modes.");
            std::process::exit(2);
        }
    };

    if let Err(error) = result {
        eprintln!("ORRERY DRM backend failed: {error}");
        std::process::exit(1);
    }
}
