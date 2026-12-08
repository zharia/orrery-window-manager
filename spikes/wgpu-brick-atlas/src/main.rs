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
const RAYMARCH_IMAGE_SIZE: usize = 96;
const RAYMARCH_PIXELS: usize = RAYMARCH_IMAGE_SIZE * RAYMARCH_IMAGE_SIZE;
const RAYMARCH_SCENARIOS: usize = 4;
const MAX_RAYMARCH_STEPS: u32 = 96;
const RAYMARCH_COUNT: usize = RAYMARCH_PIXELS * RAYMARCH_SCENARIOS;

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

#[repr(C, align(16))]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RaymarchParams {
    raymarch: [f32; 4],
    counts: [u32; 4],
}

const _: () = assert!(size_of::<RaymarchParams>() == 32);

struct BrickAtlas {
    map: Vec<u32>,
    values: Vec<f32>,
    brick_count: u32,
}

fn map_offset(x: usize, y: usize, z: usize) -> usize {
    (z * BRICK_DIMS + y) * BRICK_DIMS + x
}

fn build_atlas(radius: f32, falloff: f32) -> BrickAtlas {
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
                if distance_squared > radius * radius {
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
                            if distance <= radius {
                                let local = (lz * BRICK_SIZE + ly) * BRICK_SIZE + lx;
                                values[brick as usize * BRICK_VOXEL_COUNT + local] =
                                    1.0 - distance / falloff;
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

fn sample_index(atlas: &BrickAtlas, index: [f32; 3]) -> f32 {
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

fn sample_cpu(atlas: &BrickAtlas, world: [f32; 3]) -> f32 {
    sample_index(atlas, [world[0] * 2.0, world[1] * 2.0, world[2] * 2.0])
}

fn raymarch_cpu(atlas: &BrickAtlas, x: f32, y: f32, opaque_depth: f32) -> ([f32; 4], u32) {
    let mut z = 12.0f32;
    let mut transmittance = 1.0f32;
    let mut accumulated_color = [0.0f32; 3];
    let mut integrated_samples = 0u32;
    for _ in 0..MAX_RAYMARCH_STEPS {
        if z <= opaque_depth || transmittance < 0.01 {
            break;
        }
        let density = sample_index(atlas, [x, y, z]);
        if density > 0.0 {
            let sample_alpha = 1.0 - (-density * 1.2 * 0.25).exp();
            let contribution = transmittance * sample_alpha;
            accumulated_color[0] += 0.72 * contribution;
            accumulated_color[1] += 0.82 * contribution;
            accumulated_color[2] += contribution;
            transmittance *= 1.0 - sample_alpha;
        }
        integrated_samples += 1;
        z -= 0.25;
    }
    (
        [
            accumulated_color[0],
            accumulated_color[1],
            accumulated_color[2],
            1.0 - transmittance,
        ],
        integrated_samples,
    )
}

fn make_depths() -> Vec<f32> {
    let mut depths = Vec::with_capacity(RAYMARCH_COUNT);
    for scenario in 0..RAYMARCH_SCENARIOS {
        for _py in 0..RAYMARCH_IMAGE_SIZE {
            for px in 0..RAYMARCH_IMAGE_SIZE {
                let depth = match scenario {
                    0 => 9.0,
                    1 => 0.0,
                    2 => -12.0,
                    _ => 12.0 - (px as f32 / (RAYMARCH_IMAGE_SIZE - 1) as f32) * 24.0,
                };
                depths.push(depth);
            }
        }
    }
    depths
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
    let atlas = build_atlas(24.0, 30.0);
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
        bind_group_layouts: &[Some(&bind_group_layout)],
        immediate_size: 0,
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

    // Mirror the OpenVDB CPU depth-compositing fixture: the volume has an
    // index/world radius of 8 and density falloff of 9, with a unit transform.
    let raymarch_atlas = build_atlas(8.0, 9.0);
    let raymarch_grid_params = Params {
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
        sample_count: 0,
        padding: 0,
        world_to_index: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };
    let raymarch_config = RaymarchParams {
        raymarch: [12.0, 0.25, 1.2, 0.0],
        counts: [
            RAYMARCH_IMAGE_SIZE as u32,
            RAYMARCH_COUNT as u32,
            MAX_RAYMARCH_STEPS,
            0,
        ],
    };
    let depths = make_depths();
    let mut cpu_raymarch: Vec<[f32; 4]> = Vec::with_capacity(RAYMARCH_COUNT);
    let mut cpu_alpha_sums = [0.0f64; RAYMARCH_SCENARIOS];
    let mut cpu_visible_pixels = [0usize; RAYMARCH_SCENARIOS];
    for scenario in 0..RAYMARCH_SCENARIOS {
        for py in 0..RAYMARCH_IMAGE_SIZE {
            for px in 0..RAYMARCH_IMAGE_SIZE {
                let x = (px as f32 / (RAYMARCH_IMAGE_SIZE - 1) as f32 - 0.5) * 20.0;
                let y = (0.5 - py as f32 / (RAYMARCH_IMAGE_SIZE - 1) as f32) * 20.0;
                let ray_index = scenario * RAYMARCH_PIXELS + py * RAYMARCH_IMAGE_SIZE + px;
                let (rgba, _) = raymarch_cpu(&raymarch_atlas, x, y, depths[ray_index]);
                cpu_raymarch.push(rgba);
                cpu_alpha_sums[scenario] += rgba[3] as f64;
                if rgba[3] > 0.02 {
                    cpu_visible_pixels[scenario] += 1;
                }
            }
        }
    }

    let raymarch_map_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("raymarch brick map"),
        contents: bytemuck::cast_slice(&raymarch_atlas.map),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let raymarch_values_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("raymarch brick values"),
        contents: bytemuck::cast_slice(&raymarch_atlas.values),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let raymarch_grid_params_buffer =
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("raymarch grid parameters"),
            contents: bytemuck::bytes_of(&raymarch_grid_params),
            usage: wgpu::BufferUsages::UNIFORM,
        });
    let raymarch_config_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("raymarch configuration"),
        contents: bytemuck::bytes_of(&raymarch_config),
        usage: wgpu::BufferUsages::UNIFORM,
    });
    let depth_texture_width = RAYMARCH_IMAGE_SIZE as u32;
    let depth_texture_height = (RAYMARCH_IMAGE_SIZE * RAYMARCH_SCENARIOS) as u32;
    let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("linear opaque scene-depth texture"),
        size: wgpu::Extent3d {
            width: depth_texture_width,
            height: depth_texture_height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R32Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: Some(wgpu::TextureViewDimension::D2),
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &depth_texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bytemuck::cast_slice(&depths),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(depth_texture_width * size_of::<f32>() as u32),
            rows_per_image: Some(depth_texture_height),
        },
        wgpu::Extent3d {
            width: depth_texture_width,
            height: depth_texture_height,
            depth_or_array_layers: 1,
        },
    );
    let depth_texture_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());
    let raymarch_output_size = (RAYMARCH_COUNT * size_of::<[f32; 4]>()) as u64;
    let raymarch_sample_count_size = (RAYMARCH_COUNT * size_of::<u32>()) as u64;
    let raymarch_readback_size = raymarch_output_size + raymarch_sample_count_size;
    let raymarch_output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("raymarch results"),
        size: raymarch_output_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let raymarch_sample_counts_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("raymarch integrated sample counts"),
        size: raymarch_sample_count_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let raymarch_readback_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("raymarch readback"),
        size: raymarch_readback_size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let raymarch_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("depth-aware volume raymarch pipeline"),
        layout: None,
        module: &shader,
        entry_point: Some("raymarch_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });
    let raymarch_bind_group_layout = raymarch_pipeline.get_bind_group_layout(0);
    let raymarch_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("depth-aware volume raymarch bind group"),
        layout: &raymarch_bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: raymarch_map_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: raymarch_values_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: raymarch_grid_params_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::TextureView(&depth_texture_view),
            },
            wgpu::BindGroupEntry {
                binding: 6,
                resource: raymarch_output_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 7,
                resource: raymarch_config_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 8,
                resource: raymarch_sample_counts_buffer.as_entire_binding(),
            },
        ],
    });

    let raymarch_start = Instant::now();
    let mut raymarch_encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("depth-aware volume raymarch encoder"),
    });
    {
        let mut pass = raymarch_encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("depth-aware volume raymarch pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&raymarch_pipeline);
        pass.set_bind_group(0, &raymarch_bind_group, &[]);
        pass.dispatch_workgroups((RAYMARCH_COUNT as u32).div_ceil(WORKGROUP_SIZE), 1, 1);
    }
    raymarch_encoder.copy_buffer_to_buffer(
        &raymarch_output_buffer,
        0,
        &raymarch_readback_buffer,
        0,
        raymarch_output_size,
    );
    raymarch_encoder.copy_buffer_to_buffer(
        &raymarch_sample_counts_buffer,
        0,
        &raymarch_readback_buffer,
        raymarch_output_size,
        raymarch_sample_count_size,
    );
    queue.submit(Some(raymarch_encoder.finish()));
    let raymarch_slice = raymarch_readback_buffer.slice(..);
    let (raymarch_sender, raymarch_receiver) = mpsc::channel();
    raymarch_slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = raymarch_sender.send(result);
    });
    device.poll(wgpu::PollType::wait_indefinitely())?;
    raymarch_receiver.recv()??;
    let raymarch_mapped = raymarch_slice
        .get_mapped_range()
        .expect("raymarch readback range should be mapped");
    let gpu_raymarch: &[[f32; 4]] =
        bytemuck::cast_slice(&raymarch_mapped[..raymarch_output_size as usize]);
    let gpu_sample_counts: &[u32] =
        bytemuck::cast_slice(&raymarch_mapped[raymarch_output_size as usize..]);
    let mut raymarch_max_error = 0.0f32;
    let mut raymarch_error_sum = 0.0f64;
    let mut gpu_alpha_sums = [0.0f64; RAYMARCH_SCENARIOS];
    let mut gpu_visible_pixels = [0usize; RAYMARCH_SCENARIOS];
    let mut max_sample_count_delta = 0u32;
    for (index, result) in gpu_raymarch.iter().enumerate() {
        let scenario = index / RAYMARCH_PIXELS;
        for channel in 0..4 {
            let error = (result[channel] - cpu_raymarch[index][channel]).abs();
            raymarch_max_error = raymarch_max_error.max(error);
            raymarch_error_sum += error as f64;
        }
        gpu_alpha_sums[scenario] += result[3] as f64;
        if result[3] > 0.02 {
            gpu_visible_pixels[scenario] += 1;
        }
        let (_, expected_samples) = raymarch_cpu(
            &raymarch_atlas,
            (index % RAYMARCH_PIXELS % RAYMARCH_IMAGE_SIZE) as f32
                / (RAYMARCH_IMAGE_SIZE - 1) as f32
                * 20.0
                - 10.0,
            10.0 - (index % RAYMARCH_PIXELS / RAYMARCH_IMAGE_SIZE) as f32
                / (RAYMARCH_IMAGE_SIZE - 1) as f32
                * 20.0,
            depths[index],
        );
        max_sample_count_delta =
            max_sample_count_delta.max(gpu_sample_counts[index].abs_diff(expected_samples));
    }
    let mut ppm = format!(
        "P6\n{} {}\n255\n",
        RAYMARCH_IMAGE_SIZE * 2,
        RAYMARCH_IMAGE_SIZE * 2
    )
    .into_bytes();
    for panel_y in 0..2 {
        for py in 0..RAYMARCH_IMAGE_SIZE {
            for panel_x in 0..2 {
                let scenario = panel_y * 2 + panel_x;
                for px in 0..RAYMARCH_IMAGE_SIZE {
                    let index = scenario * RAYMARCH_PIXELS + py * RAYMARCH_IMAGE_SIZE + px;
                    for channel in 0..3 {
                        let linear = gpu_raymarch[index][channel].clamp(0.0, 1.0);
                        let srgb = if linear <= 0.003_130_8 {
                            linear * 12.92
                        } else {
                            1.055 * linear.powf(1.0 / 2.4) - 0.055
                        };
                        ppm.push((srgb * 255.0 + 0.5) as u8);
                    }
                }
            }
        }
    }
    let image_path = std::path::PathBuf::from(
        std::env::var_os("ORRERY_RAYMARCH_IMAGE")
            .unwrap_or_else(|| "/tmp/orrery-brick-raymarch.ppm".into()),
    );
    let expected_image_bytes = ppm.len();
    let image_fnv1a64 = ppm.iter().fold(0xcbf29ce484222325u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    });
    if expected_image_bytes < 2 * RAYMARCH_IMAGE_SIZE * 2 * RAYMARCH_IMAGE_SIZE * 3 {
        return Err("raymarch PPM artifact is shorter than its RGB pixel payload".into());
    }
    std::fs::write(&image_path, &ppm)?;
    drop(raymarch_mapped);
    raymarch_readback_buffer.unmap();

    if raymarch_max_error > 1e-4 || max_sample_count_delta > 0 {
        return Err(format!(
            "GPU/CPU raymarch parity failed: max RGBA error {raymarch_max_error}, max sample-count delta {max_sample_count_delta}"
        )
        .into());
    }

    // The first panel is deliberately occluded before the volume; the other
    // three depth cases must retain visible volume contribution.
    if gpu_visible_pixels[0] != 0 || gpu_visible_pixels[1..].iter().any(|count| *count == 0) {
        return Err(format!(
            "raymarch image panel visibility invariant failed: {gpu_visible_pixels:?}"
        )
        .into());
    }
    let cxx_reference_alpha_sums = [
        0.0,
        3_403.101_206_205_719,
        4_036.663_136_525_058,
        2_868.885_349_465_513,
    ];
    for scenario in 0..RAYMARCH_SCENARIOS {
        if (gpu_alpha_sums[scenario] - cxx_reference_alpha_sums[scenario]).abs() > 0.5 {
            return Err(format!(
                "GPU/OpenVDB raymarch aggregate differs in scenario {scenario}: {}",
                gpu_alpha_sums[scenario]
            )
            .into());
        }
    }
    let raymarch_elapsed_ns = raymarch_start.elapsed().as_nanos();
    println!(
        "wgpu_raymarch_parity,adapter={},backend={:?},fallback={},rays={},volume_bricks={},max_abs_rgba_error={},mean_abs_rgba_error={},max_sample_count_delta={},alpha_sums={:?},visible_pixels={:?},cpu_alpha_sums={:?},dispatch_readback_ns={},image_path={},image_bytes={},image_fnv1a64={:016x}\",
        adapter_info.name,
        adapter_info.backend,
        fallback,
        RAYMARCH_COUNT,
        raymarch_atlas.brick_count,
        raymarch_max_error,
        raymarch_error_sum / (RAYMARCH_COUNT * 4) as f64,
        max_sample_count_delta,
        gpu_alpha_sums,
        gpu_visible_pixels,
        cpu_alpha_sums,
        raymarch_elapsed_ns,
        image_path.to_string_lossy(),
        ppm.len(),
        image_fnv1a64
    );
    Ok(())
}
