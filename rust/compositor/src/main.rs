//! ORRERY native Wayland compositor entry point.

mod hardware_probe;

fn main() {
    let result = match std::env::args().nth(1).as_deref() {
        Some("--probe-drm") => hardware_probe::run(),
        Some("--help") | Some("-h") => {
            println!("ORRERY compositor");
            println!();
            println!("Usage:");
            println!(
                "  ORRERY_DRM_DEVICE=/dev/dri/by-path/<pci>-card orrery-compositor --probe-drm"
            );
            println!();
            println!("The DRM probe acquires a libseat session and initialises Smithay DRM/GBM");
            println!("without modesetting or changing connector state.");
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
        eprintln!("ORRERY DRM probe failed: {error}");
        std::process::exit(1);
    }
}
