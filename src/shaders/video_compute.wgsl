// Video compute shader for oxide native hardware acceleration
// Enterprise-grade GPU compute for video processing

struct ComputeParams {
    resolution: vec2<f32>,
    time: f32,
    brightness: f32,
    contrast: f32,
    saturation: f32,
};

@group(0) @binding(0) var<uniform> params: ComputeParams;
@group(0) @binding(1) var input_texture: texture_2d<f32>;
@group(0) @binding(2) var output_texture: texture_storage_2d<rgba8unorm, read_write>;

// Video processing compute shader
@compute @workgroup_size(16, 16)
fn video_compute_main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let texel_size = 1.0 / params.resolution;
    let coord = vec2<f32>(global_id.xy) * texel_size;
    
    // Sample input texture
    var color = textureSampleLevel(input_texture, coord, 0.0);
    
    // Apply brightness adjustment
    color.rgb += vec3<f32>(params.brightness - 1.0);
    
    // Apply contrast adjustment
    let contrast_factor = (1.0 + params.contrast) * 0.5;
    color.rgb = (color.rgb - vec3<f32>(0.5)) * contrast_factor + vec3<f32>(0.5);
    
    // Apply saturation adjustment
    let luminance = dot(color.rgb, vec3<f32>(0.299, 0.587, 0.114));
    color.rgb = mix(vec3<f32>(luminance), color.rgb, params.saturation);
    
    // Write to output texture
    textureStore(output_texture, global_id.xy, color);
}