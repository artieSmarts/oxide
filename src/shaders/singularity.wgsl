// Singularity shader for advanced transition effects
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
    singularity_center: vec3<f32>,
    singularity_strength: f32,
    phase: f32,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    
    // Apply singularity transformation
    let to_singularity = input.position - uniforms.singularity_center;
    let distance = length(to_singularity);
    
    // Spacetime curvature effect
    let curvature = uniforms.singularity_strength / max(distance, 0.1);
    let distorted_pos = input.position + normalize(to_singularity) * curvature * 0.3;
    
    // Phase-based morphing
    let morph_factor = sin(uniforms.phase) * 0.2;
    let morphed_pos = distorted_pos + input.normal * morph_factor;
    
    // Transform to clip space
    let world_pos = vec4<f32>(morphed_pos, 1.0);
    output.position = uniforms.view_proj * world_pos;
    
    output.world_position = morphed_pos;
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
    let to_singularity = input.world_position - uniforms.singularity_center;
    let distance = length(to_singularity);
    
    // Quantum foam effect
    let foam_intensity = sin(distance * 10.0 + uniforms.time * 5.0) * 0.5 + 0.5;
    
    // Singularity core glow
    let core_glow = exp(-distance * uniforms.singularity_strength);
    
    // Phase-based color shifting
    let phase_color = vec3<f32>(
        sin(uniforms.phase + 0.0),
        sin(uniforms.phase + 2.094), // 120 degrees
        sin(uniforms.phase + 4.189)  // 240 degrees
    );
    
    // Combine effects
    let color = phase_color * core_glow + vec3<f32>(foam_intensity * 0.3);
    
    // Alpha based on proximity to singularity
    let alpha = clamp(core_glow * 2.0, 0.0, 1.0);
    
    return vec4<f32>(color, alpha);
}