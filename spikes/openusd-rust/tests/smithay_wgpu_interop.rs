use smithay::backend::{
    egl::{EGLContext, EGLDisplay, get_proc_address, native::EGLSurfacelessDisplay},
    renderer::gles::GlesRenderer,
};

#[test]
fn wgpu_can_wrap_a_smithay_owned_egl_gles_context() {
    let display = unsafe { EGLDisplay::new(EGLSurfacelessDisplay) }
        .expect("Mesa surfaceless EGL display should initialise");
    let context = EGLContext::new(&display).expect("Smithay EGL GLES context should initialise");
    let mut renderer =
        unsafe { GlesRenderer::new(context) }.expect("Smithay GLES renderer should initialise");

    let result = renderer.with_context(|_| {
        let exposed = unsafe {
            wgpu::hal::gles::Adapter::new_external(
                |symbol| unsafe { get_proc_address(symbol) },
                wgpu::GlBackendOptions::default(),
            )
        }
        .expect("wgpu-hal should expose the current Smithay-owned GLES context");

        let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        descriptor.backends = wgpu::Backends::GL;
        let instance = wgpu::Instance::new(descriptor);
        let adapter = unsafe {
            instance.create_adapter_from_hal::<wgpu::hal::api::Gles>(exposed)
        };
        assert_eq!(adapter.get_info().backend, wgpu::Backend::Gl);

        let (device, _queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor::default(),
        ))
        .expect("wgpu should create a device on the Smithay EGL context");

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("orrery-smithay-shared-context-probe"),
            size: wgpu::Extent3d {
                width: 16,
                height: 16,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let _view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        drop(texture);
        drop(device);
        drop(adapter);
        drop(instance);
    });
    result.expect("wgpu operations should execute while Smithay keeps EGL current");
}
