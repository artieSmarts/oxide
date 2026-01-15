struct Particle {
    position: vec2<f32>,
    velocity: vec2<f32>,
    color_index: f32,
    life: f32,
};

struct Uniforms {
    time: f32,
    state: f32,  // 0=materializing, 1=idle, 2=reacting, 3=speaking, 4=privacy
    center: vec2<f32>,
    base_size: f32,
    padding: vec3<f32>,
};

@group(0) @binding(0) var<uniform> u_data: Uniforms;
@group(0) @binding(1) var<storage, read> particles: array<Particle>;
@group(0) @binding(2) var palette_tex: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
};

@vertex
fn vs_main(
    @builtin(vertex_index) vertex_idx: u32,
    @builtin(instance_index) instance_idx: u32
) -> VertexOutput {
    var out: VertexOutput;
    
    let particle = particles[instance_idx];
    
    // Quad vertices for particle billboard
    let quad_verts = array<vec2<f32>, 4>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>(-1.0,  1.0),
        vec2<f32>( 1.0,  1.0)
    );
    
    let vert = quad_verts[vertex_idx];
    
    // Particle size based on state
    var size = 0.005;
    if (u_data.state == 0.0) {
        // Materializing: grow from small
        size *= particle.life;
    } else if (u_data.state == 2.0) {
        // Reacting: pulsing
        size *= 1.0 + 0.3 * sin(u_data.time * 10.0);
    } else if (u_data.state == 4.0) {
        // Privacy: smaller particles
        size *= 0.7;
    }
    
    let pos = particle.position + vert * size;
    out.position = vec4<f32>(pos, 0.0, 1.0);
    
    // Sample color from palette
    let palette_uv = vec2<f32>(particle.color_index, 0.5);
    var color = textureSample(palette_tex, samp, palette_uv);
    
    // Privacy mode desaturation
    if (u_data.state == 4.0) {
        let gray = dot(color.rgb, vec3<f32>(0.299, 0.587, 0.114));
        color = vec4<f32>(gray, gray, gray, color.a * 0.5);
    }
    
    out.color = color;
    out.uv = vert * 0.5 + 0.5;
    
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Circular particle shape
    let dist = length(in.uv - 0.5) * 2.0;
    if (dist > 1.0) {
        discard;
    }
    
    let alpha = 1.0 - smoothstep(0.8, 1.0, dist);
    return vec4<f32>(in.color.rgb, in.color.a * alpha);
}
