// Artie emergence shader for AI avatar generation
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
    @location(3) emergence_factor: f32,
};

struct Uniforms {
    view_proj: mat4x4<f32>,
    time: f32,
    emergence_center: vec3<f32>,
    emergence_progress: f32,
    intelligence_level: f32,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    
    // AI consciousness emergence effect
    let to_center = input.position - uniforms.emergence_center;
    let distance = length(to_center);
    
    // Neural network activation pattern
    let activation = sin(distance * 5.0 + uniforms.time * 3.0) * 
                     cos(uniforms.intelligence_level * 2.0);
    
    // Emergence field distortion
    let emergence_field = uniforms.emergence_progress * activation;
    let distorted_pos = input.position + input.normal * emergence_field * 0.1;
    
    // Transform to clip space
    let world_pos = vec4<f32>(distorted_pos, 1.0);
    output.position = uniforms.view_proj * world_pos;
    
    output.world_position = distorted_pos;
    output.normal = input.normal;
    output.uv = input.uv;
    output.emergence_factor = emergence_field;
    
    return output;
}

struct FragmentInput {
    @location(0) world_position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) emergence_factor: f32,
};

@fragment
fn fs_main(input: FragmentInput) -> @location(0) vec4<f32> {
    let to_center = input.world_position - uniforms.emergence_center;
    let distance = length(to_center);
    
    // AI consciousness visualization
    let consciousness_glow = exp(-distance * 0.5) * uniforms.emergence_progress;
    
    // Neural activity pattern
    let neural_activity = sin(distance * 8.0 + uniforms.time * 4.0) * 0.5 + 0.5;
    let intelligence_color = uniforms.intelligence_level;
    
    // Color based on AI development stage
    let base_color = vec3<f32>(
        intelligence_color * 0.3 + neural_activity * 0.2,
        intelligence_color * 0.6 + consciousness_glow * 0.4,
        intelligence_color * 1.0 + neural_activity * 0.3
    );
    
    // Emergence particles effect
    let particle_effect = sin(uniforms.time * 10.0 + distance * 15.0) * 
                         uniforms.emergence_progress * 0.5;
    
    let final_color = base_color + vec3<f32>(particle_effect * 0.3);
    let alpha = clamp(consciousness_glow + neural_activity * 0.3, 0.0, 1.0);
    
    return vec4<f32>(final_color, alpha);
}
