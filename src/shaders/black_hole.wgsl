// Black hole shader for singularity transitions
// Oxidation-generated shader with zero-dependency WGSL

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct Uniforms {
    view_proj: mat4x4<f32>,
    time: f32,
    black_hole_center: vec3<f32>,
    event_horizon_radius: f32,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    
    // Apply gravitational lensing effect
    let to_center = input.position - uniforms.black_hole_center;
    let distance = length(to_center);
    let lensing_strength = max(0.0, 1.0 - distance / uniforms.event_horizon_radius);
    
    // Distort position around black hole
    let distorted_pos = input.position + normalize(to_center) * lensing_strength * 0.5;
    
    // Transform to clip space
    let world_pos = vec4<f32>(distorted_pos, 1.0);
    output.position = uniforms.view_proj * world_pos;
    
    output.world_position = distorted_pos;
    output.normal = input.normal;
    output.uv = input.uv;
    
    return output;
}

struct FragmentInput {
    @location(0) world_position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

@fragment
fn fs_main(input: FragmentInput) -> @location(0) vec4<f32> {
    let to_center = input.world_position - uniforms.black_hole_center;
    let distance = length(to_center);
    
    // Event horizon visualization
    if (distance < uniforms.event_horizon_radius) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0); // Black hole core
    }
    
    // Gravitational redshift effect
    let redshift = 1.0 + (uniforms.event_horizon_radius / max(distance, 0.1));
    let intensity = 1.0 / redshift;
    
    // Accretion disk simulation
    let disk_intensity = smoothstep(
        uniforms.event_horizon_radius * 1.5,
        uniforms.event_horizon_radius * 3.0,
        distance
    );
    
    let color = vec3<f32>(
        1.0 * intensity * disk_intensity,
        0.5 * intensity * disk_intensity,
        0.1 * intensity * disk_intensity
    );
    
    return vec4<f32>(color, 1.0);
}
