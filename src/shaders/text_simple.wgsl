struct Uniforms {
    screen_size: vec2<f32>,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var font_atlas: texture_2d<f32>;
@group(0) @binding(2) var font_sampler: sampler;

struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) tex_coords: vec2<f32>,
    @location(2) color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) tex_coords: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(model: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let pixel_pos = model.position;
    let normalized_x = (pixel_pos.x / uniforms.screen_size.x) * 2.0 - 1.0;
    let normalized_y = (1.0 - (pixel_pos.y / uniforms.screen_size.y)) * 2.0 - 1.0;
    out.clip_position = vec4<f32>(normalized_x, normalized_y, 0.0, 1.0);
    out.tex_coords = model.tex_coords;
    out.color = model.color;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let tex_alpha = textureSample(font_atlas, font_sampler, in.tex_coords).r;
    return vec4<f32>(in.color.rgb, in.color.a * tex_alpha);
}
