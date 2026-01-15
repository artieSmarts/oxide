// Video vertex shader for oxide native graphics pipeline
// Enterprise-grade vertex processing for hardware-accelerated video rendering

struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) tex_coord: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) tex_coord: vec2<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    
    // Transform 2D position to clip space with oxide native optimization
    out.position = vec4<f32>(in.position, 0.0, 1.0);
    
    // Pass through texture coordinates for hardware-accelerated sampling
    out.tex_coord = in.tex_coord;
    
    return out;
}