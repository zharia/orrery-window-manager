mod hardware_probe;

use std::env;

fn main() {
    match env::args().nth(1).as_deref() {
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
        }
        Some("--probe-drm") => {
            if let Err(error) = hardware_probe::probe() {
                eprintln!("DRM hardware probe failed: {error}");
                std::process::exit(1);
            }
        }
        Some(argument) => {
            eprintln!("Unknown argument: {argument}");
            std::process::exit(2);
        }
        None => {
            eprintln!(
                "ORRERY compositor backend is not yet wired for interactive Wayland operation."
            );
            eprintln!("Run with --help for the opt-in DRM/GBM hardware preflight.");
            return;
        }
    }
}
