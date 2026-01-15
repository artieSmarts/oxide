// Video scaling compute shader for resolution adjustment

struct Uniforms {
    src_width: u32,
    src_height: u32,
    dst_width: u32,
    dst_height: u32,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var input_texture: texture_2d<f32>;
@group(0) @binding(2) var output_texture: texture_storage_2d<rgba8unorm, write>;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let x = global_id.x;
    let y = global_id.y;

    if (x >= uniforms.dst_width || y >= uniforms.dst_height) {
        return;
    }

    // Bilinear interpolation
    let src_x = f32(x) * f32(uniforms.src_width) / f32(uniforms.dst_width);
    let src_y = f32(y) * f32(uniforms.src_height) / f32(uniforms.dst_height);

    let x0 = u32(floor(src_x));
    let y0 = u32(floor(src_y));
    let x1 = min(x0 + 1, uniforms.src_width - 1);
    let y1 = min(y0 + 1, uniforms.src_height - 1);

    let wx = src_x - f32(x0);
    let wy = src_y - f32(y0);

    let c00 = textureLoad(input_texture, vec2<i32>(i32(x0), i32(y0)), 0);
    let c10 = textureLoad(input_texture, vec2<i32>(i32(x1), i32(y0)), 0);
    let c01 = textureLoad(input_texture, vec2<i32>(i32(x0), i32(y1)), 0);
    let c11 = textureLoad(input_texture, vec2<i32>(i32(x1), i32(y1)), 0);

    let interpolated = (1.0 - wx) * (1.0 - wy) * c00 +
                       wx * (1.0 - wy) * c10 +
                       (1.0 - wx) * wy * c01 +
                       wx * wy * c11;

    textureStore(output_texture, vec2<u32>(x, y), interpolated);
}