//! ORRERY native Wayland compositor entry point.

mod drm_resources;
mod hardware_probe;
mod kms_discovery;
mod wayland_server;

fn main() {
    let result = match std::env::args().nth(1).as_deref() {
        Some("--probe-drm") => hardware_probe::run(false),
        Some("--monitor-drm") => hardware_probe::run(true),
        Some("--wayland-smoke") => wayland_server::run(),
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
            println!();
            println!("The DRM probe acquires a libseat session and initialises Smithay DRM/GBM");
            println!("without modesetting or changing connector state.");
            println!("--monitor-drm runs a persistent event monitor until SIGINT/SIGTERM,");
            println!("but is not yet an interactive Wayland compositor.");
            println!("--wayland-smoke exposes only wl_compositor/wl_subcompositor for protocol bootstrap testing.");
            return;
        }
        Some(other) => {
            eprintln!("Unknown argument: {other}");
            eprintln!("Run with --help for usage.");
            std::process::exit(2);
        }
        None => {
            eprintln!(
                "ORRERY compositor backend is not yet wired for interactive Wayland operation."
            );
            eprintln!("Run with --help for the opt-in DRM/GBM hardware preflight.");
            return;
        }
    };

    if let Err(error) = result {
        eprintln!("ORRERY DRM backend failed: {error}");
        std::process::exit(1);
    }
}
