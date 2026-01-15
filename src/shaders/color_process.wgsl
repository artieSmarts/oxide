// Color processing compute shader for HDR-to-SDR conversion and color correction

struct Uniforms {
    width: u32,
    height: u32,
    is_hdr: u32, // 1 if input is HDR
    gamma: f32,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var input_texture: texture_2d<f32>;
@group(0) @binding(2) var output_texture: texture_storage_2d<rgba8unorm, write>;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let x = global_id.x;
    let y = global_id.y;

    if (x >= uniforms.width || y >= uniforms.height) {
        return;
    }

    let color = textureLoad(input_texture, vec2<i32>(i32(x), i32(y)), 0);

    var processed_color = color.rgb;

    // HDR to SDR tone mapping if HDR
    if (uniforms.is_hdr == 1u) {
        // Reinhard tone mapping
        let luminance = dot(processed_color, vec3<f32>(0.2126, 0.7152, 0.0722));
        let mapped_luminance = luminance / (luminance + 1.0);
        processed_color = processed_color * (mapped_luminance / luminance);
    }

    // Gamma correction
    processed_color = pow(processed_color, vec3<f32>(1.0 / uniforms.gamma));

    // Clamp to [0, 1]
    processed_color = clamp(processed_color, vec3<f32>(0.0), vec3<f32>(1.0));

    textureStore(output_texture, vec2<u32>(x, y), vec4<f32>(processed_color, color.a));
}