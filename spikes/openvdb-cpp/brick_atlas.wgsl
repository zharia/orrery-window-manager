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
