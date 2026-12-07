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
    {
        let hal_adapter = unsafe { adapter.as_hal::<wgpu::hal::api::Gles>() }
            .expect("native GLES adapter should expose its HAL context");
        assert!(
            hal_adapter.adapter_context().raw_display().is_some(),
            "wgpu-owned EGL adapter should expose its EGLDisplay for DMA-BUF import"
        );
        assert!(
            hal_adapter.adapter_context().egl_version().is_some(),
            "wgpu-owned EGL adapter should report its EGL version"
        );
    }

    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .expect("wgpu should create a GLES device");

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("orrery-gles-offscreen-probe"),
        size: wgpu::Extent3d {
            width: 64,
            height: 64,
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
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("orrery-gles-triangle-shader"),
        source: wgpu::ShaderSource::Wgsl(
            r#"
                @vertex
                fn vs_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
                    let positions = array<vec2<f32>, 3>(
                        vec2<f32>(-0.8, -0.8),
                        vec2<f32>(0.8, -0.8),
                        vec2<f32>(0.0, 0.8),
                    );
                    return vec4<f32>(positions[index], 0.0, 1.0);
                }

                @fragment
                fn fs_main() -> @location(0) vec4<f32> {
                    return vec4<f32>(0.95, 0.2, 0.1, 1.0);
                }
            "#
            .into(),
        ),
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("orrery-gles-triangle-pipeline"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba8Unorm,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("orrery-gles-offscreen-clear"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("orrery-gles-offscreen-clear-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&pipeline);
        pass.draw(0..3, 0..1);
    }
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("orrery-gles-readback"),
        size: 64 * 256,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: Some(64),
            },
        },
        wgpu::Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));

    let buffer_slice = readback.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    buffer_slice.map_async(wgpu::MapMode::Read, move |result| {
        sender
            .send(result)
            .expect("map result receiver should remain open");
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("GLES device should complete the offscreen render");
    receiver
        .recv()
        .expect("GLES map callback should run")
        .expect("offscreen render target should be readable");
    let pixels = buffer_slice
        .get_mapped_range()
        .expect("mapped buffer range should be valid");
    let center_pixel = (32 * 256 + 32 * 4) as usize;
    assert!(
        pixels[center_pixel] > 200,
        "center pixel should contain red triangle output"
    );
    assert!(
        pixels[center_pixel + 1] < 100,
        "center pixel should not be green"
    );
    drop(pixels);
    readback.unmap();
}
