struct BrickAtlasParams {
    min_index: vec4<i32>,
    voxel_extent: vec4<u32>,
    brick_dims: vec4<u32>,
    brick_size: u32,
    brick_voxel_count: u32,
    sample_count: u32,
    _padding: u32,
    world_to_index: mat4x4<f32>,
};

@group(0) @binding(0)
var<storage, read> brick_map: array<u32>;

@group(0) @binding(1)
var<storage, read> brick_values: array<f32>;

@group(0) @binding(2)
var<storage, read> sample_positions: array<vec4<f32>>;

@group(0) @binding(3)
var<storage, read_write> sample_results: array<vec4<f32>>;

@group(0) @binding(4)
var<uniform> params: BrickAtlasParams;

fn fetch_voxel(coord: vec3<i32>) -> f32 {
    let min_index = params.min_index.xyz;
    let max_index = min_index + vec3<i32>(params.voxel_extent.xyz);
    if any(coord < min_index) || any(coord >= max_index) {
        return 0.0;
    }

    let relative_u = vec3<u32>(coord - min_index);

    if params.brick_size == 0u || params.brick_voxel_count == 0u {
        return 0.0;
    }

    let brick_size = vec3<u32>(params.brick_size);
    let brick_coord = relative_u / brick_size;
    if any(brick_coord >= params.brick_dims.xyz) {
        return 0.0;
    }

    let map_index = (brick_coord.z * params.brick_dims.y + brick_coord.y)
        * params.brick_dims.x + brick_coord.x;
    if map_index >= arrayLength(&brick_map) {
        return 0.0;
    }
    let brick_index = brick_map[map_index];
    if brick_index == 0xffffffffu {
        return 0.0;
    }
    if brick_index >= arrayLength(&brick_values) / params.brick_voxel_count {
        return 0.0;
    }

    let local = relative_u % brick_size;
    let local_index = (local.z * params.brick_size + local.y)
        * params.brick_size + local.x;
    if local_index >= params.brick_voxel_count {
        return 0.0;
    }
    let value_index = brick_index * params.brick_voxel_count + local_index;
    if value_index >= arrayLength(&brick_values) {
        return 0.0;
    }
    return brick_values[value_index];
}

fn sample_density(index: vec3<f32>) -> f32 {
    let base = vec3<i32>(floor(index));
    let fraction = fract(index);

    let c00 = mix(fetch_voxel(base), fetch_voxel(base + vec3<i32>(1, 0, 0)), fraction.x);
    let c10 = mix(
        fetch_voxel(base + vec3<i32>(0, 1, 0)),
        fetch_voxel(base + vec3<i32>(1, 1, 0)),
        fraction.x
    );
    let c01 = mix(
        fetch_voxel(base + vec3<i32>(0, 0, 1)),
        fetch_voxel(base + vec3<i32>(1, 0, 1)),
        fraction.x
    );
    let c11 = mix(
        fetch_voxel(base + vec3<i32>(0, 1, 1)),
        fetch_voxel(base + vec3<i32>(1, 1, 1)),
        fraction.x
    );
    let c0 = mix(c00, c10, fraction.y);
    let c1 = mix(c01, c11, fraction.y);
    return mix(c0, c1, fraction.z);
}

@compute @workgroup_size(64)
fn sample_main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let sample_index = invocation.x;
    if sample_index >= params.sample_count {
        return;
    }

    let world = sample_positions[sample_index].xyz;
    let index = (params.world_to_index * vec4<f32>(world, 1.0)).xyz;
    let density = sample_density(index);
    sample_results[sample_index] = vec4<f32>(density, 0.0, 0.0, 1.0);
}

struct RaymarchParams {
    raymarch: vec4<f32>,
    counts: vec4<u32>,
};

@group(0) @binding(5)
var opaque_depth_texture: texture_2d<f32>;

@group(0) @binding(6)
var<storage, read_write> raymarch_results: array<vec4<f32>>;

@group(0) @binding(7)
var<uniform> raymarch_params: RaymarchParams;

@group(0) @binding(8)
var<storage, read_write> raymarch_sample_counts: array<u32>;

@compute @workgroup_size(64)
fn raymarch_main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let ray_index = invocation.x;
    let ray_count = raymarch_params.counts.y;
    if ray_index >= ray_count
        || ray_index >= arrayLength(&raymarch_results)
        || ray_index >= arrayLength(&raymarch_sample_counts) {
        return;
    }

    let image_size = raymarch_params.counts.x;
    if image_size <= 1u {
        raymarch_results[ray_index] = vec4<f32>(0.0);
        raymarch_sample_counts[ray_index] = 0u;
        return;
    }

    let pixel_count = image_size * image_size;
    let scenario = ray_index / pixel_count;
    let pixel_index = ray_index % pixel_count;
    let px = pixel_index % image_size;
    let py = pixel_index / image_size;
    let depth_y = scenario * image_size + py;
    let depth_dimensions = textureDimensions(opaque_depth_texture);
    if px >= depth_dimensions.x || depth_y >= depth_dimensions.y {
        raymarch_results[ray_index] = vec4<f32>(0.0);
        raymarch_sample_counts[ray_index] = 0u;
        return;
    }

    let x = (f32(px) / f32(image_size - 1u) - 0.5) * 20.0;
    let y = (0.5 - f32(py) / f32(image_size - 1u)) * 20.0;
    let opaque_depth = textureLoad(
        opaque_depth_texture,
        vec2<i32>(i32(px), i32(depth_y)),
        0
    ).r;

    let camera_z = raymarch_params.raymarch.x;
    let step_size = raymarch_params.raymarch.y;
    let extinction = raymarch_params.raymarch.z;
    if step_size <= 0.0 || extinction < 0.0 {
        raymarch_results[ray_index] = vec4<f32>(0.0);
        raymarch_sample_counts[ray_index] = 0u;
        return;
    }

    var z = camera_z;
    var transmittance = 1.0;
    var accumulated_color = vec3<f32>(0.0);
    var integrated_samples = 0u;
    for (var step = 0u; step < raymarch_params.counts.z; step = step + 1u) {
        if z <= opaque_depth || transmittance < 0.01 {
            break;
        }
        let world = vec4<f32>(x, y, z, 1.0);
        let index = (params.world_to_index * world).xyz;
        let density = sample_density(index);
        if density > 0.0 {
            let sample_alpha = 1.0 - exp(-density * extinction * step_size);
            let contribution = transmittance * sample_alpha;
            accumulated_color += vec3<f32>(0.72, 0.82, 1.0) * contribution;
            transmittance *= 1.0 - sample_alpha;
        }
        integrated_samples += 1u;
        z -= step_size;
    }

    let alpha = 1.0 - transmittance;
    raymarch_results[ray_index] = vec4<f32>(accumulated_color, alpha);
    raymarch_sample_counts[ray_index] = integrated_samples;
}
