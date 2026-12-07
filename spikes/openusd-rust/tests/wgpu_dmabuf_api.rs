//! Compile-time contract check for the native wgpu GLES DMA-BUF import bridge.
//!
//! This deliberately does not fabricate a DMA-BUF FD. Real import and
//! synchronization require a GBM allocation from the selected DRM device and
//! are covered by the hardware-gated integration acceptance test.

#![cfg(target_os = "linux")]

use std::{error::Error, os::fd::OwnedFd};

/// Import a single-plane GBM allocation as a wgpu render target.
///
/// The caller must retain the GBM allocation until all wgpu work using the
/// returned texture has completed, and must synchronize producer/consumer
/// access. The descriptor and DRM metadata must exactly describe the same BO.
#[allow(dead_code)]
fn import_gbm_render_target(
    device: &wgpu::Device,
    fd: OwnedFd,
    descriptor: &wgpu::TextureDescriptor<'_>,
    drm_format: u32,
    drm_modifier: Option<u64>,
    stride: u64,
    offset: u64,
) -> Result<wgpu::Texture, Box<dyn Error>> {
    let hal_device = unsafe { device.as_hal::<wgpu::hal::api::Gles>() }
        .ok_or("wgpu device is not backed by the native GLES HAL")?;

    let hal_descriptor = wgpu::hal::TextureDescriptor {
        label: descriptor.label,
        size: descriptor.size,
        mip_level_count: descriptor.mip_level_count,
        sample_count: descriptor.sample_count,
        dimension: descriptor.dimension,
        format: descriptor.format,
        usage: wgpu::wgt::TextureUses::COLOR_TARGET,
        memory_flags: wgpu::hal::MemoryFlags::empty(),
        texture_binding_view_dimension: Some(wgpu::TextureViewDimension::D2),
        view_formats: descriptor.view_formats.to_vec(),
    };

    // SAFETY: The caller guarantees the FD, fourcc, modifier, stride, offset,
    // and descriptor describe the same single-plane DMA-BUF allocation.
    let hal_texture = unsafe {
        hal_device.texture_from_dmabuf_fd(
            fd,
            &hal_descriptor,
            drm_format,
            drm_modifier,
            stride,
            offset,
        )
    }?;

    // SAFETY: The HAL texture was created by this exact device and its
    // descriptor/initial usage are the values supplied above.
    Ok(unsafe {
        device.create_texture_from_hal::<wgpu::hal::api::Gles>(
            hal_texture,
            descriptor,
            wgpu::wgt::TextureUses::COLOR_TARGET,
            false,
        )
    })
}

#[test]
fn native_gles_hal_exposes_dma_buf_texture_import() {
    // Compile-time coverage of the backend marker and the import/wrapping
    // signature. No synthetic FD is passed to the driver.
    let _: fn(&wgpu::Device) -> bool = |device| unsafe {
        device.as_hal::<wgpu::hal::api::Gles>().is_some()
    };
}
