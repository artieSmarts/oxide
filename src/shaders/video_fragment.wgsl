// Video fragment shader for oxide native graphics pipeline
// Enterprise-grade fragment processing for hardware-accelerated video rendering

@group(0) @binding(0) var video_texture: texture_2d<f32>;
@group(0) @binding(1) var video_sampler: sampler;

struct FragmentInput {
    @location(0) tex_coord: vec2<f32>,
};

struct FragmentOutput {
    @location(0) color: vec4<f32>,
};

@fragment
fn fs_main(in: FragmentInput) -> FragmentOutput {
    var out: FragmentOutput;
    
    // Sample video texture using hardware-accelerated texture sampling
    out.color = textureSampleLevel(video_texture, video_sampler, in.tex_coord, 0.0);
    
    return out;
}