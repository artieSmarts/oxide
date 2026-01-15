// Compute shader for GPU-accelerated layout constraint solving
// Uses parallel Gauss-Seidel iteration for constraint resolution

struct Constraint {
    // Linear constraint: a*x + b*y + c*z + ... = d
    coefficients: array<f32, 16>, // Up to 16 variables per constraint
    constant: f32,
    variable_count: u32,
    strength: f32,
};

struct Variable {
    value: f32,
    delta: f32,
};

struct LayoutParams {
    viewport_width: f32,
    viewport_height: f32,
    iteration_count: u32,
    relaxation_factor: f32,
};

@group(0) @binding(0)
var<storage, read> constraints: array<Constraint>;

@group(0) @binding(1)
var<storage, read_write> variables: array<Variable>;

@group(0) @binding(2)
var<uniform> params: LayoutParams;

@group(0) @binding(3)
var<storage, read_write> convergence: array<f32>; // Track convergence per workgroup

// Shared memory for variables in workgroup
var<workgroup> shared_vars: array<f32, 256>; // Max 256 variables per workgroup

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>,
        @builtin(local_invocation_id) local_id: vec3<u32>,
        @builtin(workgroup_id) wg_id: vec3<u32>) {

    let constraint_idx = global_id.x;
    let var_start = wg_id.x * 256u;

    // Load variables into shared memory
    for (var i = local_id.x; i < 256u; i += 64u) {
        if (var_start + i < arrayLength(&variables)) {
            shared_vars[i] = variables[var_start + i].value;
        }
    }
    workgroupBarrier();

    if (constraint_idx >= arrayLength(&constraints)) {
        return;
    }

    let constraint = constraints[constraint_idx];
    var sum = 0.0;
    var max_coeff = 0.0;
    var pivot_var = 0u;

    // Compute constraint violation using shared memory with SIMD
    var i = 0u;
    for (; i + 3u < constraint.variable_count; i += 4u) {
        let coeffs = vec4<f32>(
            constraint.coefficients[i],
            constraint.coefficients[i+1],
            constraint.coefficients[i+2],
            constraint.coefficients[i+3]
        );
        let var_indices = vec4<u32>(
            u32(constraint.coefficients[i + 8]),
            u32(constraint.coefficients[i + 9]),
            u32(constraint.coefficients[i + 10]),
            u32(constraint.coefficients[i + 11])
        );
        let var_values = vec4<f32>(
            shared_vars[var_indices.x - var_start],
            shared_vars[var_indices.y - var_start],
            shared_vars[var_indices.z - var_start],
            shared_vars[var_indices.w - var_start]
        );
        sum += dot(coeffs, var_values);

        let abs_coeffs = abs(coeffs);
        if (abs_coeffs.x > abs(max_coeff)) {
            max_coeff = abs_coeffs.x;
            pivot_var = var_indices.x;
        }
        if (abs_coeffs.y > abs(max_coeff)) {
            max_coeff = abs_coeffs.y;
            pivot_var = var_indices.y;
        }
        if (abs_coeffs.z > abs(max_coeff)) {
            max_coeff = abs_coeffs.z;
            pivot_var = var_indices.z;
        }
        if (abs_coeffs.w > abs(max_coeff)) {
            max_coeff = abs_coeffs.w;
            pivot_var = var_indices.w;
        }
    }
    // Handle remaining
    for (; i < constraint.variable_count; i++) {
        let coeff = constraint.coefficients[i];
        let var_idx = u32(constraint.coefficients[i + 8]);
        let var_value = shared_vars[var_idx - var_start];
        sum += coeff * var_value;

        if (abs(coeff) > abs(max_coeff)) {
            max_coeff = coeff;
            pivot_var = var_idx;
        }
    }

    let violation = constraint.constant - sum;
    let adjustment = violation / max_coeff * constraint.strength * params.relaxation_factor;

    // Apply adjustment to pivot variable
    if (pivot_var >= var_start && pivot_var < var_start + 256u) {
        shared_vars[pivot_var - var_start] += adjustment;
    }

    workgroupBarrier();

    // Write back to global memory
    for (var i = local_id.x; i < 256u; i += 64u) {
        if (var_start + i < arrayLength(&variables)) {
            variables[var_start + i].value = shared_vars[i];
            variables[var_start + i].delta = abs(shared_vars[i] - variables[var_start + i].value);
        }
    }

    // Track convergence
    if (local_id.x == 0u) {
        convergence[wg_id.x] = max(convergence[wg_id.x], abs(violation));
    }
}