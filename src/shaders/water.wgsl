// Water effect shader with animated ripples and underwater coloring
// GPU-accelerated water simulation with sine wave ripples

struct VertexInput {
    @location(0) position: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

struct GlobalUniforms {
    time: f32,
    resolution: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> globals: GlobalUniforms;

// Vertex shader for full-screen quad
@vertex
fn vs_main(@location(0) position: vec2<f32>) -> VertexOutput {
    var output: VertexOutput;
    output.position = vec4<f32>(position, 0.0, 1.0);
    output.uv = position * 0.5 + 0.5; // Convert from [-1,1] to [0,1]
    return output;
}

// Fragment shader for water effect
@fragment
fn fs_main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let time = globals.time * 0.5;

    // Create multiple ripple layers
    var height = 0.0;
    var ripple_count = 3;

    for (var i = 0; i < 3; i = i + 1) {
        let layer_time = time + f32(i) * 2.0;
        let freq = 10.0 + f32(i) * 5.0;
        let speed = 0.5 + f32(i) * 0.3;

        // Create ripple centers that move over time
        let center1 = vec2<f32>(
            sin(layer_time * 0.7) * 0.3 + 0.5,
            cos(layer_time * 0.5) * 0.3 + 0.5
        );
        let center2 = vec2<f32>(
            sin(layer_time * 0.3 + 3.14) * 0.4 + 0.5,
            cos(layer_time * 0.8 + 1.57) * 0.4 + 0.5
        );

        // Calculate distances from ripple centers
        let dist1 = distance(uv, center1);
        let dist2 = distance(uv, center2);

        // Create ripple waves
        let wave1 = sin(dist1 * freq - layer_time * speed) * exp(-dist1 * 3.0);
        let wave2 = sin(dist2 * (freq * 0.7) - layer_time * (speed * 1.2)) * exp(-dist2 * 2.5);

        height += wave1 * (1.0 / f32(i + 1)) + wave2 * (1.0 / f32(i + 1));
    }

    // Normalize height
    height = height * 0.3;

    // Create underwater color gradient
    let base_color = vec3<f32>(0.1, 0.3, 0.6); // Deep blue base
    let surface_color = vec3<f32>(0.4, 0.7, 0.9); // Light blue surface

    // Mix colors based on "depth"
    var color = mix(base_color, surface_color, clamp(height + 0.5, 0.0, 1.0));

    // Add some caustics/refraction effect
    let caustic_uv = uv + height * 0.1;
    let caustic_pattern = sin(caustic_uv.x * 20.0 + time) *
                         sin(caustic_uv.y * 15.0 - time * 0.7) * 0.1;

    color += vec3<f32>(0.1, 0.15, 0.2) * caustic_pattern;

    // Add subtle specular highlights
    let normal_x = height * 2.0;
    let normal_y = height * 1.5;
    let light_dir = normalize(vec3<f32>(1.0, 1.0, 0.5));
    let normal = normalize(vec3<f32>(normal_x, normal_y, 1.0));
    let spec = pow(max(dot(reflect(-light_dir, normal), vec3<f32>(0.0, 0.0, 1.0)), 0.0), 32.0);

    color += vec3<f32>(1.0, 1.0, 0.8) * spec * 0.3;

    return vec4<f32>(color, 0.95); // Slight transparency for glass effect
}