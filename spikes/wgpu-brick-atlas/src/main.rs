use bytemuck::{Pod, Zeroable};
use std::{error::Error, mem::size_of, sync::mpsc, time::Instant};
use wgpu::util::DeviceExt;

const SAMPLE_COUNT: usize = 65_536;
const MIN_INDEX: i32 = -24;
const VOXEL_EXTENT: usize = 49;
const BRICK_SIZE: usize = 4;
const BRICK_DIMS: usize = 13;
const BRICK_VOXEL_COUNT: usize = BRICK_SIZE * BRICK_SIZE * BRICK_SIZE;
const MISSING_BRICK: u32 = u32::MAX;
const WORKGROUP_SIZE: u32 = 64;

#[repr(C, align(16))]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Params {
    min_index: [i32; 4],
    voxel_extent: [u32; 4],
    brick_dims: [u32; 4],
    brick_size: u32,
    brick_voxel_count: u32,
    sample_count: u32,
    padding: u32,
    // WGSL mat4x4 is column-major; each inner array is one column.
    world_to_index: [[f32; 4]; 4],
}

const _: () = assert!(size_of::<Params>() == 128);

struct BrickAtlas {
    map: Vec<u32>,
    values: Vec<f32>,
    brick_count: u32,
}

fn map_offset(x: usize, y: usize, z: usize) -> usize {
    (z * BRICK_DIMS + y) * BRICK_DIMS + x
}

fn build_atlas() -> BrickAtlas {
    let mut map = vec![MISSING_BRICK; BRICK_DIMS * BRICK_DIMS * BRICK_DIMS];
    let mut brick_count = 0u32;

    // Match the C++ evaluation's z/y/x traversal and 4^3 brick assignment.
    for z in 0..VOXEL_EXTENT {
        for y in 0..VOXEL_EXTENT {
            for x in 0..VOXEL_EXTENT {
                let ix = x as i32 + MIN_INDEX;
                let iy = y as i32 + MIN_INDEX;
                let iz = z as i32 + MIN_INDEX;
                let distance_squared = (ix * ix + iy * iy + iz * iz) as f32;
                if distance_squared > 24.0 * 24.0 {
                    continue;
                }
                let bx = x / BRICK_SIZE;
                let by = y / BRICK_SIZE;
                let bz = z / BRICK_SIZE;
                let slot = map_offset(bx, by, bz);
                if map[slot] == MISSING_BRICK {
                    map[slot] = brick_count;
                    brick_count += 1;
                }
            }
        }
    }

    let mut values = vec![0.0f32; brick_count as usize * BRICK_VOXEL_COUNT];
    for bz in 0..BRICK_DIMS {
        for by in 0..BRICK_DIMS {
            for bx in 0..BRICK_DIMS {
                let brick = map[map_offset(bx, by, bz)];
                if brick == MISSING_BRICK {
                    continue;
                }
                for lz in 0..BRICK_SIZE {
                    for ly in 0..BRICK_SIZE {
                        for lx in 0..BRICK_SIZE {
                            let x = bx * BRICK_SIZE + lx;
                            let y = by * BRICK_SIZE + ly;
                            let z = bz * BRICK_SIZE + lz;
                            if x >= VOXEL_EXTENT || y >= VOXEL_EXTENT || z >= VOXEL_EXTENT {
                                continue;
                            }
                            let ix = x as i32 + MIN_INDEX;
                            let iy = y as i32 + MIN_INDEX;
                            let iz = z as i32 + MIN_INDEX;
                            let distance = ((ix * ix + iy * iy + iz * iz) as f32).sqrt();
                            if distance <= 24.0 {
                                let local = (lz * BRICK_SIZE + ly) * BRICK_SIZE + lx;
                                values[brick as usize * BRICK_VOXEL_COUNT + local] =
                                    1.0 - distance / 30.0;
                            }
                        }
                    }
                }
            }
        }
    }

    BrickAtlas {
        map,
        values,
        brick_count,
    }
}

fn fetch_voxel(atlas: &BrickAtlas, coord: [i32; 3]) -> f32 {
    let relative = [
        coord[0] - MIN_INDEX,
        coord[1] - MIN_INDEX,
        coord[2] - MIN_INDEX,
    ];
    if relative
        .iter()
        .any(|value| *value < 0 || *value >= VOXEL_EXTENT as i32)
    {
        return 0.0;
    }
    let relative = [
        relative[0] as usize,
        relative[1] as usize,
        relative[2] as usize,
    ];
    let brick = atlas.map[map_offset(
        relative[0] / BRICK_SIZE,
        relative[1] / BRICK_SIZE,
        relative[2] / BRICK_SIZE,
    )];
    if brick == MISSING_BRICK {
        return 0.0;
    }
    let local = [
        relative[0] % BRICK_SIZE,
        relative[1] % BRICK_SIZE,
        relative[2] % BRICK_SIZE,
    ];
    let offset = (local[2] * BRICK_SIZE + local[1]) * BRICK_SIZE + local[0];
    atlas.values[brick as usize * BRICK_VOXEL_COUNT + offset]
}

fn sample_cpu(atlas: &BrickAtlas, world: [f32; 3]) -> f32 {
    let index = [world[0] * 2.0, world[1] * 2.0, world[2] * 2.0];
    let base = [
        index[0].floor() as i32,
        index[1].floor() as i32,
        index[2].floor() as i32,
    ];
    let fraction = [
        index[0] - base[0] as f32,
        index[1] - base[1] as f32,
        index[2] - base[2] as f32,
    ];
    let c00 = fetch_voxel(atlas, base) * (1.0 - fraction[0])
        + fetch_voxel(atlas, [base[0] + 1, base[1], base[2]]) * fraction[0];
    let c10 = fetch_voxel(atlas, [base[0], base[1] + 1, base[2]]) * (1.0 - fraction[0])
        + fetch_voxel(atlas, [base[0] + 1, base[1] + 1, base[2]]) * fraction[0];
    let c01 = fetch_voxel(atlas, [base[0], base[1], base[2] + 1]) * (1.0 - fraction[0])
        + fetch_voxel(atlas, [base[0] + 1, base[1], base[2] + 1]) * fraction[0];
    let c11 = fetch_voxel(atlas, [base[0], base[1] + 1, base[2] + 1]) * (1.0 - fraction[0])
        + fetch_voxel(atlas, [base[0] + 1, base[1] + 1, base[2] + 1]) * fraction[0];
    let c0 = c00 * (1.0 - fraction[1]) + c10 * fraction[1];
    let c1 = c01 * (1.0 - fraction[1]) + c11 * fraction[1];
    c0 * (1.0 - fraction[2]) + c1 * fraction[2]
}

fn make_positions() -> Vec<[f32; 4]> {
    (0..SAMPLE_COUNT)
        .map(|i| {
            [
                (((i * 37) % 129) as f32 - 64.0) * 0.25,
                (((i * 53) % 129) as f32 - 64.0) * 0.25,
                (((i * 97) % 129) as f32 - 64.0) * 0.25,
                0.0,
            ]
        })
        .collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let fallback = std::env::args().any(|arg| arg == "--fallback");
    let atlas = build_atlas();
    if atlas.brick_count != 1166 {
        return Err(format!("unexpected 4^3 brick count: {}", atlas.brick_count).into());
    }
    let positions = make_positions();
    let cpu_results: Vec<f32> = positions
        .iter()
        .map(|position| sample_cpu(&atlas, [position[0], position[1], position[2]]))
        .collect();

    let params = Params {
        min_index: [MIN_INDEX, MIN_INDEX, MIN_INDEX, 0],
        voxel_extent: [
            VOXEL_EXTENT as u32,
            VOXEL_EXTENT as u32,
            VOXEL_EXTENT as u32,
            0,
        ],
        brick_dims: [BRICK_DIMS as u32, BRICK_DIMS as u32, BRICK_DIMS as u32, 0],
        brick_size: BRICK_SIZE as u32,
        brick_voxel_count: BRICK_VOXEL_COUNT as u32,
        sample_count: SAMPLE_COUNT as u32,
        padding: 0,
        world_to_index: [
            [2.0, 0.0, 0.0, 0.0],
            [0.0, 2.0, 0.0, 0.0],
            [0.0, 0.0, 2.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };

    let mut instance_descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    instance_descriptor.backends = wgpu::Backends::GL;
    let instance = wgpu::Instance::new(instance_descriptor);
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: fallback,
        compatible_surface: None,
        ..Default::default()
    }))?;
    let adapter_info = adapter.get_info();
    if adapter_info.backend != wgpu::Backend::Gl {
        return Err(format!("expected GLES backend, received {:?}", adapter_info.backend).into());
    }
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))?;

    let shader_source = include_str!("../../openvdb-cpp/brick_atlas.wgsl");
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("ORRERY brick-atlas WGSL"),
        source: wgpu::ShaderSource::Wgsl(shader_source.into()),
    });

    let storage_layout = |binding| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage {
                read_only: binding != 3,
            },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    };
    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("brick-atlas bind-group layout"),
        entries: &[
            storage_layout(0),
            storage_layout(1),
            storage_layout(2),
            storage_layout(3),
            wgpu::BindGroupLayoutEntry {
                binding: 4,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(size_of::<Params>() as u64),
                },
                count: None,
            },
        ],
    });

    let map_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("brick map"),
        contents: bytemuck::cast_slice(&atlas.map),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let values_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("brick values"),
        contents: bytemuck::cast_slice(&atlas.values),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let positions_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("world-space samples"),
        contents: bytemuck::cast_slice(&positions),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let params_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("brick atlas parameters"),
        contents: bytemuck::bytes_of(&params),
        usage: wgpu::BufferUsages::UNIFORM,
    });
    let output_size = (SAMPLE_COUNT * size_of::<[f32; 4]>()) as u64;
    let output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("GPU sample results"),
        size: output_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("GPU sample readback"),
        size: output_size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("brick-atlas bind group"),
        layout: &bind_group_layout,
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
                resource: output_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: params_buffer.as_entire_binding(),
            },
        ],
    });

    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("brick-atlas pipeline layout"),
        bind_group_layouts: &[&bind_group_layout],
        push_constant_ranges: &[],
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("brick-atlas sample pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some("sample_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });

    let start = Instant::now();
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("brick-atlas compute encoder"),
    });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("brick-atlas compute pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups((SAMPLE_COUNT as u32).div_ceil(WORKGROUP_SIZE), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&output_buffer, 0, &readback_buffer, 0, output_size);
    queue.submit(Some(encoder.finish()));

    let readback_slice = readback_buffer.slice(..);
    let (sender, receiver) = mpsc::channel();
    readback_slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    device.poll(wgpu::PollType::wait_indefinitely())?;
    receiver.recv()??;
    let mapped = readback_slice
        .get_mapped_range()
        .expect("GPU readback range should be mapped");
    let gpu_results: &[[f32; 4]] = bytemuck::cast_slice(&mapped);

    let mut max_error = 0.0f32;
    let mut error_sum = 0.0f64;
    let mut checksum = 0.0f64;
    for (index, result) in gpu_results.iter().enumerate() {
        let error = (result[0] - cpu_results[index]).abs();
        max_error = max_error.max(error);
        error_sum += error as f64;
        checksum += result[0] as f64;
    }
    drop(mapped);
    readback_buffer.unmap();

    let mean_error = error_sum / SAMPLE_COUNT as f64;
    if max_error > 1e-4 {
        return Err(format!("GPU/CPU parity failed: max error {max_error}").into());
    }
    let dispatch_readback_ns = start.elapsed().as_nanos();
    println!(
        "wgpu_compute_parity,adapter={},device_type={:?},backend={:?},fallback={},samples={},brick_count={},map_bytes={},value_bytes={},max_abs_error={},mean_abs_error={},checksum={},dispatch_readback_ns={}",
        adapter_info.name,
        adapter_info.device_type,
        adapter_info.backend,
        fallback,
        SAMPLE_COUNT,
        atlas.brick_count,
        atlas.map.len() * size_of::<u32>(),
        atlas.values.len() * size_of::<f32>(),
        max_error,
        mean_error,
        checksum,
        dispatch_readback_ns
    );
    Ok(())
}
