struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) tex_coords: vec4<f32>,
    @location(1) color: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> globals: mat4x4<f32>;

@group(1) @binding(0)
var font_atlas: texture_2d<f32>;
@group(1) @binding(1)
var font_sampler: sampler;

@vertex
fn vs_main(
    @builtin(vertex_index) vertex_index: u32,
    @location(0) position: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) tex_coords: vec4<f32>,
    @location(3) color: vec4<f32>,
    @location(4) transform_row0: vec2<f32>,
    @location(5) transform_row1: vec2<f32>,
    @location(6) transform_translation: vec2<f32>,
) -> VertexOutput {
    var quad_positions = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0)
    );

    let pos = quad_positions[vertex_index];
    let local_pos = pos * size;

    // Apply 2x3 transform matrix
    let transformed_x = transform_row0.x * local_pos.x + transform_row1.x * local_pos.y + position.x + transform_translation.x;
    let transformed_y = transform_row0.y * local_pos.x + transform_row1.y * local_pos.y + position.y + transform_translation.y;

    // Calculate UV coordinates from tex_coords rect
    let u = tex_coords.x + pos.x * tex_coords.z;
    let v = tex_coords.y + pos.y * tex_coords.w;

    var output: VertexOutput;
    output.position = globals * vec4<f32>(transformed_x, transformed_y, 0.0, 1.0);
    output.tex_coords = vec4<f32>(u, v, tex_coords.z, tex_coords.w);
    output.color = color;
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let tex_color = textureSample(font_atlas, font_sampler, input.tex_coords.xy);

    // Use subgroup operations for efficient text rendering
    let subgroup_id = subgroupInvocationId();
    let subgroup_size = subgroupSize();

    // Broadcast alpha value for consistent processing
    let alpha = subgroupBroadcast(tex_color.a, 0);

    // Perform subgroup reduction for anti-aliasing optimization
    let total_alpha = subgroupAdd(alpha);
    let avg_alpha = total_alpha / f32(subgroup_size);

    // Enhanced SDF rendering with subgroup operations
    let distance = (tex_color.r * 64.0) - 32.0; // Unscale SDF distance
    let smooth_distance = subgroupMin(distance); // Min distance in subgroup for better edges

    let edge = 0.5;
    let smoothed_alpha = 1.0 - smoothstep(edge - 0.1, edge + 0.1, smooth_distance);

    // HDR color processing
    let base_color = input.color.rgb;
    let tonemapped = base_color / (base_color + vec3<f32>(1.0));

    return vec4<f32>(tonemapped, smoothed_alpha * input.color.a);
}