@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4<f32> {
    var positions = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, -1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, 1.0)
    );
    return vec4<f32>(positions[vertex_index], 0.0, 1.0);
}

@group(0) @binding(0)
var input_texture: texture_2d<f32>;
@group(0) @binding(1)
var input_sampler: sampler;

@fragment
fn fs_main(@builtin(position) frag_coord: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = frag_coord.xy / vec2<f32>(textureDimensions(input_texture).xy);

    // Use subgroup operations for efficient effect processing
    let subgroup_id = subgroupInvocationId();
    let subgroup_size = subgroupSize();

    // Sample neighboring pixels for blur effect
    let offsets = array<vec2<f32>, 9>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(0.0, -1.0), vec2<f32>(1.0, -1.0),
        vec2<f32>(-1.0, 0.0), vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0),
        vec2<f32>(-1.0, 1.0), vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 1.0)
    );

    var color_sum = vec4<f32>(0.0);
    for (var i = 0; i < 9; i = i + 1) {
        let sample_uv = uv + offsets[i] * 0.01; // Blur radius
        color_sum += textureSample(input_texture, input_sampler, sample_uv);
    }
    let blurred = color_sum / 9.0;

    // Subgroup reduction for glow effect
    let luminance = dot(blurred.rgb, vec3<f32>(0.299, 0.587, 0.114));
    let max_luminance = subgroupMax(luminance);

    // Create glow based on luminance
    let glow_factor = max(0.0, (luminance - 0.5) / 0.5);
    let glow_color = vec3<f32>(1.0, 0.8, 0.6) * glow_factor;

    // Combine blur and glow
    let final_color = mix(blurred.rgb, glow_color, 0.3);

    // HDR tonemapping
    let tonemapped = final_color / (final_color + vec3<f32>(1.0));

    return vec4<f32>(tonemapped, blurred.a);
}