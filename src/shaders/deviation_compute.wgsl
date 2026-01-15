// Compute shader for pixel deviation detection using Euclidean distance in RGB space
// Calculates per-pixel change between consecutive frames for variable framerate optimization

struct DeviationParams {
    width: u32,
    height: u32,
    alpha: f32, // Temporal filtering coefficient (0.3)
    threshold: f32, // Minimum deviation threshold
};

@group(0) @binding(0)
var<storage, read> previous_frame: array<vec4<f32>>; // RGBA pixels

@group(0) @binding(1)
var<storage, read> current_frame: array<vec4<f32>>; // RGBA pixels

@group(0) @binding(2)
var<storage, read_write> deviation_buffer: array<f32>; // Output deviation values

@group(0) @binding(3)
var<storage, read_write> filtered_deviation: array<f32>; // Temporal filtered values

@group(0) @binding(4)
var<uniform> params: DeviationParams;

@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let x = global_id.x;
    let y = global_id.y;

    if (x >= params.width || y >= params.height) {
        return;
    }

    let pixel_idx = y * params.width + x;

    // Get RGB values (ignore alpha for deviation calculation)
    let prev_rgb = previous_frame[pixel_idx].rgb;
    let curr_rgb = current_frame[pixel_idx].rgb;

    // Calculate Euclidean distance in RGB space
    let diff = curr_rgb - prev_rgb;
    let deviation = sqrt(dot(diff, diff));

    // Store raw deviation
    deviation_buffer[pixel_idx] = deviation;

    // Apply temporal filtering: filtered = alpha * current + (1 - alpha) * previous
    let prev_filtered = filtered_deviation[pixel_idx];
    let new_filtered = params.alpha * deviation + (1.0 - params.alpha) * prev_filtered;

    // Store filtered deviation
    filtered_deviation[pixel_idx] = new_filtered;
}