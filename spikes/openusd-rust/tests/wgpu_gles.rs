#[test]
fn wgpu_selects_gles_backend_and_creates_device_resources() {
    let mut instance_descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    instance_descriptor.backends = wgpu::Backends::GL;
    let instance = wgpu::Instance::new(instance_descriptor);
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        compatible_surface: None,
        force_fallback_adapter: true,
        ..Default::default()
    }))
    .expect("Mesa software GLES adapter should be available in CI");

    let info = adapter.get_info();
    println!("wgpu adapter: {} ({:?})", info.name, info.backend);
    assert_eq!(info.backend, wgpu::Backend::Gl);

    let (device, _queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .expect("wgpu should create a GLES device");

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("orrery-gles-offscreen-probe"),
        size: wgpu::Extent3d {
            width: 32,
            height: 32,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let _view = texture.create_view(&wgpu::TextureViewDescriptor::default());
}
