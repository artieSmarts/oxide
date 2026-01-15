struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
};

struct GlobalUniforms {
    view_proj: mat4x4<f32>,
};

@group(0) @binding(0)
var<uniform> globals: GlobalUniforms;

@vertex
fn vs_main(
    @builtin(vertex_index) vertex_index: u32,
    @location(0) position: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) transform_row0: vec2<f32>,
    @location(4) transform_row1: vec2<f32>,
    @location(5) transform_translation: vec2<f32>,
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

    var output: VertexOutput;
    output.position = globals.view_proj * vec4<f32>(transformed_x, transformed_y, 0.0, 1.0);
    output.color = color;
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    // Use subgroup operations for parallel color processing
    let subgroup_size = subgroupSize();
    let subgroup_id = subgroupInvocationId();

    // Broadcast color from the first invocation in the subgroup
    let base_color = subgroupBroadcast(input.color, 0);

    // Perform subgroup arithmetic for HDR tonemapping simulation
    let luminance = dot(base_color.rgb, vec3<f32>(0.299, 0.587, 0.114));
    let adjusted_luminance = subgroupAdd(luminance) / f32(subgroup_size);

    // Simple tonemapping for HDR
    let tonemapped = base_color.rgb / (base_color.rgb + vec3<f32>(1.0));

    return vec4<f32>(tonemapped, base_color.a);
}