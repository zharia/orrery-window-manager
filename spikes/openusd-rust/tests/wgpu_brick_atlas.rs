use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

const MIN_INDEX: [i32; 3] = [-4, -4, -4];
const VOXEL_EXTENT: [u32; 3] = [8, 8, 8];
const BRICK_DIMS: [u32; 3] = [2, 2, 2];
const BRICK_SIZE: u32 = 4;
const BRICK_VOXEL_COUNT: u32 = BRICK_SIZE * BRICK_SIZE * BRICK_SIZE;
const SAMPLE_COUNT: usize = 4096;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BrickAtlasParams {
    min_index: [i32; 4],
    voxel_extent: [u32; 4],
    brick_dims: [u32; 4],
    brick_size: u32,
    brick_voxel_count: u32,
    sample_count: u32,
    padding: u32,
    world_to_index: [f32; 16],
}

fn density_at(x: i32, y: i32, z: i32) -> f32 {
    let radius = ((x * x + y * y + z * z) as f32).sqrt();
    if radius >= 3.5 {
        0.0
    } else {
        1.0 - radius / 4.0
    }
}

fn build_brick_atlas() -> (Vec<u32>, Vec<f32>) {
    let mut map = vec![u32::MAX; (BRICK_DIMS[0] * BRICK_DIMS[1] * BRICK_DIMS[2]) as usize];
    let mut values = Vec::new();

    for bz in 0..BRICK_DIMS[2] {
        for by in 0..BRICK_DIMS[1] {
            for bx in 0..BRICK_DIMS[0] {
                let mut brick = Vec::with_capacity(BRICK_VOXEL_COUNT as usize);
                let mut occupied = false;
                for lz in 0..BRICK_SIZE {
                    for ly in 0..BRICK_SIZE {
                        for lx in 0..BRICK_SIZE {
                            let x = MIN_INDEX[0] + (bx * BRICK_SIZE + lx) as i32;
                            let y = MIN_INDEX[1] + (by * BRICK_SIZE + ly) as i32;
                            let z = MIN_INDEX[2] + (bz * BRICK_SIZE + lz) as i32;
                            let value = density_at(x, y, z);
                            occupied |= value != 0.0;
                            brick.push(value);
                        }
                    }
                }

                let map_index = ((bz * BRICK_DIMS[1] + by) * BRICK_DIMS[0] + bx) as usize;
                if occupied {
                    map[map_index] = (values.len() / BRICK_VOXEL_COUNT as usize) as u32;
                    values.extend(brick);
                }
            }
        }
    }

    (map, values)
}

fn fetch_voxel(map: &[u32], values: &[f32], coord: [i32; 3]) -> f32 {
    let relative = [
        coord[0] - MIN_INDEX[0],
        coord[1] - MIN_INDEX[1],
        coord[2] - MIN_INDEX[2],
    ];
    if relative.iter().any(|v| *v < 0 || *v >= 8) {
        return 0.0;
    }

    let brick_coord = [
        relative[0] as u32 / BRICK_SIZE,
        relative[1] as u32 / BRICK_SIZE,
        relative[2] as u32 / BRICK_SIZE,
    ];
    let map_index = ((brick_coord[2] * BRICK_DIMS[1] + brick_coord[1]) * BRICK_DIMS[0]
        + brick_coord[0]) as usize;
    let brick_index = map[map_index];
    if brick_index == u32::MAX {
        return 0.0;
    }

    let local = [
        relative[0] as u32 % BRICK_SIZE,
        relative[1] as u32 % BRICK_SIZE,
        relative[2] as u32 % BRICK_SIZE,
    ];
    let local_index = (local[2] * BRICK_SIZE + local[1]) * BRICK_SIZE + local[0];
    values[(brick_index * BRICK_VOXEL_COUNT + local_index) as usize]
}

fn cpu_sample(map: &[u32], values: &[f32], index: [f32; 3]) -> f32 {
    let base = [
        index[0].floor() as i32,
        index[1].floor() as i32,
        index[2].floor() as i32,
    ];
    let fraction = [
        index[0] - index[0].floor(),
        index[1] - index[1].floor(),
        index[2] - index[2].floor(),
    ];
    let lerp = |a: f32, b: f32, t: f32| a * (1.0 - t) + b * t;
    let at = |x, y, z| fetch_voxel(map, values, [x, y, z]);

    let c00 = lerp(
        at(base[0], base[1], base[2]),
        at(base[0] + 1, base[1], base[2]),
        fraction[0],
    );
    let c10 = lerp(
        at(base[0], base[1] + 1, base[2]),
        at(base[0] + 1, base[1] + 1, base[2]),
        fraction[0],
    );
    let c01 = lerp(
        at(base[0], base[1], base[2] + 1),
        at(base[0] + 1, base[1], base[2] + 1),
        fraction[0],
    );
    let c11 = lerp(
        at(base[0], base[1] + 1, base[2] + 1),
        at(base[0] + 1, base[1] + 1, base[2] + 1),
        fraction[0],
    );
    let c0 = lerp(c00, c10, fraction[1]);
    let c1 = lerp(c01, c11, fraction[1]);
    lerp(c0, c1, fraction[2])
}

#[test]
fn wgsl_brick_atlas_compute_matches_cpu_reference() {
    let (map, values) = build_brick_atlas();
    assert!(
        map.iter().any(|index| *index == u32::MAX),
        "fixture must exercise absent bricks"
    );
    assert!(!values.is_empty());

    let positions: Vec<[f32; 4]> = (0..SAMPLE_COUNT)
        .map(|i| {
            [
                ((i * 37 % 101) as f32 / 100.0) * 10.0 - 5.0,
                ((i * 53 % 101) as f32 / 100.0) * 10.0 - 5.0,
                ((i * 97 % 101) as f32 / 100.0) * 10.0 - 5.0,
                1.0,
            ]
        })
        .collect();
    let params = BrickAtlasParams {
        min_index: [MIN_INDEX[0], MIN_INDEX[1], MIN_INDEX[2], 0],
        voxel_extent: [VOXEL_EXTENT[0], VOXEL_EXTENT[1], VOXEL_EXTENT[2], 0],
        brick_dims: [BRICK_DIMS[0], BRICK_DIMS[1], BRICK_DIMS[2], 0],
        brick_size: BRICK_SIZE,
        brick_voxel_count: BRICK_VOXEL_COUNT,
        sample_count: SAMPLE_COUNT as u32,
        padding: 0,
        world_to_index: [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
    };

    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::GL;
    let instance = wgpu::Instance::new(descriptor);
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        compatible_surface: None,
        force_fallback_adapter: true,
        ..Default::default()
    }))
    .expect("Mesa software GLES adapter should be available");
    assert_eq!(adapter.get_info().backend, wgpu::Backend::Gl);
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .expect("wgpu should create a GLES compute device");

    let map_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("orrery-brick-map"),
        contents: bytemuck::cast_slice(&map),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let values_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("orrery-brick-values"),
        contents: bytemuck::cast_slice(&values),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let positions_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("orrery-sample-positions"),
        contents: bytemuck::cast_slice(&positions),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let results_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("orrery-sample-results"),
        size: (SAMPLE_COUNT * 16) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let params_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("orrery-brick-atlas-params"),
        contents: bytemuck::bytes_of(&params),
        usage: wgpu::BufferUsages::UNIFORM,
    });
    let readback_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("orrery-brick-atlas-readback"),
        size: (SAMPLE_COUNT * 16) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("orrery-brick-atlas-wgsl"),
        source: wgpu::ShaderSource::Wgsl(include_str!("../../openvdb-cpp/brick_atlas.wgsl").into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("orrery-brick-atlas-compute"),
        layout: None,
        module: &shader,
        entry_point: Some("sample_main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("orrery-brick-atlas-bind-group"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: map_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: values_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: positions_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: results_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: params_buffer.as_entire_binding(),
            },
        ],
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("orrery-brick-atlas-compute-encoder"),
    });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("orrery-brick-atlas-compute-pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(SAMPLE_COUNT.div_ceil(64) as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(
        &results_buffer,
        0,
        &readback_buffer,
        0,
        (SAMPLE_COUNT * 16) as u64,
    );
    queue.submit(Some(encoder.finish()));

    let slice = readback_buffer.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        sender
            .send(result)
            .expect("map result receiver remains alive");
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("compute submission should complete");
    receiver
        .recv()
        .expect("map callback should run")
        .expect("compute results should be readable");
    let mapped = slice
        .get_mapped_range()
        .expect("readback range should be mapped");
    let gpu_results: &[f32] = bytemuck::cast_slice(&mapped);
    assert_eq!(gpu_results.len(), SAMPLE_COUNT * 4);

    let mut max_error = 0.0f32;
    for (index, position) in positions.iter().enumerate() {
        let expected = cpu_sample(&map, &values, [position[0], position[1], position[2]]);
        let actual = gpu_results[index * 4];
        max_error = max_error.max((expected - actual).abs());
        assert!(
            (expected - actual).abs() <= 1e-4,
            "sample {index}: CPU={expected}, GPU={actual}, error={}",
            (expected - actual).abs()
        );
        assert_eq!(gpu_results[index * 4 + 1], 0.0);
        assert_eq!(gpu_results[index * 4 + 2], 0.0);
        assert_eq!(gpu_results[index * 4 + 3], 1.0);
    }
    println!(
        "wgpu brick atlas: adapter={}, samples={}, bricks={}, values={}, max_abs_error={max_error}",
        adapter.get_info().name,
        SAMPLE_COUNT,
        map.iter().filter(|index| **index != u32::MAX).count(),
        values.len()
    );
    drop(mapped);
    readback_buffer.unmap();
}
