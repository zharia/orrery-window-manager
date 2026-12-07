ORRERY_DRM_DEVICE=/dev/dri/by-path/pci-0000:26:00.0-card \
  cargo run --manifest-path rust/Cargo.toml \
  -p orrery-compositor -- --probe-gbm-export
