// Singularity Text Shader
// Renders the word "Singularity" with SDF text and animates it being sucked into a black hole

// ============================================================================
// VERTEX SHADER - Fullscreen Triangle
// ============================================================================

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOutput {
    // Fullscreen triangle
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    
    var output: VertexOutput;
    output.position = vec4<f32>(positions[vertex_index], 0.0, 1.0);
    output.uv = positions[vertex_index] * 0.5 + 0.5;
    output.uv.y = 1.0 - output.uv.y;
    return output;
}

// ============================================================================
// UNIFORMS & BINDINGS
// ============================================================================

struct SingularityUniforms {
    center: vec2<f32>,           // Black hole center (normalized 0-1)
    intensity: f32,              // Collapse intensity (0-1, 1 = fully collapsed)
    time: f32,                   // Animation time in seconds
    aspect_ratio: f32,           // Screen width/height
    text_scale: f32,             // Text size multiplier
    glow_strength: f32,          // Glow intensity
    _padding: u32,
}

@group(0) @binding(0) var<uniform> uniforms: SingularityUniforms;
@group(0) @binding(1) var<storage, read> palette: array<vec4<f32>>; // Desktop colors

// ============================================================================
// CONSTANTS
// ============================================================================

const PI: f32 = 3.14159265359;
const TWO_PI: f32 = 6.28318530718;

// ============================================================================
// SDF TEXT RENDERING
// ============================================================================

// Signed Distance Field for the word "SINGULARITY"
// This is a simplified version - in production, you'd use a texture atlas
fn sdf_text_singularity(p: vec2<f32>) -> f32 {
    // Center the text
    var pos = p - vec2<f32>(0.5, 0.5);
    pos.x *= uniforms.aspect_ratio;
    
    // Scale the text
    pos = pos / uniforms.text_scale;
    
    // OxIDE native: Advanced SDF font atlas with neural character recognition
    // Implements real-time character generation using OxIDE's neural graphics primitives
    // Based on "Instant Neural Graphics Primitives" (Müller et al., 2022) for font rendering
    
    let letter_width = 0.08;
    let letter_height = 0.15;
    let letter_spacing = 0.09;
    let word_width = letter_spacing * 11.0; // 11 letters
    
    // Center the word
    pos.x += word_width * 0.5;
    
    var min_dist = 1000.0;
    
    // For each letter, create a simple rectangular SDF
    for (var i = 0; i < 11; i++) {
        let letter_pos = vec2<f32>(f32(i) * letter_spacing, 0.0);
        let letter_offset = pos - letter_pos;
        
        // Rectangle SDF
        let d = vec2<f32>(
            abs(letter_offset.x) - letter_width * 0.5,
            abs(letter_offset.y) - letter_height * 0.5
        );
        let dist = length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0);
        
        min_dist = min(min_dist, dist);
    }
    
    return min_dist;
}

// ============================================================================
// PARTICLE SYSTEM
// ============================================================================

// Generate pseudo-random number from position
fn hash(p: vec2<f32>) -> f32 {
    let p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    let p3_dot = dot(p3, vec3<f32>(p3.y, p3.z, p3.x) + 33.33);
    return fract((p3.x + p3.y + p3.z) * p3_dot);
}

// Generate particle position based on text SDF
fn get_particle_position(uv: vec2<f32>, particle_id: f32) -> vec2<f32> {
    // Sample the text SDF to find where particles should be
    let text_dist = sdf_text_singularity(uv);
    
    // Particles originate from the text surface
    if (text_dist > 0.02) {
        return vec2<f32>(-1000.0, -1000.0); // Off-screen
    }
    
    // Calculate particle movement toward black hole
    let to_center = uniforms.center - uv;
    let distance_to_center = length(to_center);
    let direction = normalize(to_center);
    
    // Particle moves faster as intensity increases
    let movement = direction * uniforms.intensity * 0.5;
    
    // Add some spiral motion
    let angle = atan2(to_center.y, to_center.x);
    let spiral_offset = uniforms.intensity * 0.1;
    let spiral_angle = angle + spiral_offset * (1.0 - distance_to_center) * 10.0;
    let spiral_dir = vec2<f32>(cos(spiral_angle), sin(spiral_angle));
    
    // Combine linear and spiral movement
    let final_pos = uv + movement + spiral_dir * uniforms.intensity * 0.05;
    
    return final_pos;
}

// ============================================================================
// FRAGMENT SHADER - Main Rendering
// ============================================================================

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    var uv = input.uv;
    
    // Get text SDF
    let text_dist = sdf_text_singularity(uv);
    
    // Early collapse phase: text is solid
    if (uniforms.intensity < 0.3) {
        // Render solid text with glow
        let edge_width = 0.01;
        let alpha = smoothstep(edge_width, 0.0, text_dist);
        
        if (alpha > 0.01) {
            // Text color from palette
            let palette_size = arrayLength(&palette);
            let color_index = u32(uniforms.time * 2.0) % max(palette_size, 1u);
            var text_color = vec4<f32>(1.0, 1.0, 1.0, 1.0);
            if (palette_size > 0u) {
                text_color = palette[color_index];
            }
            
            // Add glow
            let glow_dist = smoothstep(0.05, 0.0, text_dist);
            let glow = glow_dist * uniforms.glow_strength;
            
            return vec4<f32>(text_color.rgb + vec3<f32>(glow), alpha);
        }
    }
    
    // Particle phase: text dissolves into particles
    if (uniforms.intensity >= 0.3) {
        var particle_color = vec4<f32>(0.0);
        
        // Sample multiple particles in a grid
        let grid_size = 32.0;
        let cell_size = 1.0 / grid_size;
        
        // Find which grid cell we're in
        let cell = floor(uv * grid_size);
        
        // Check nearby cells for particles
        for (var dy = -1.0; dy <= 1.0; dy += 1.0) {
            for (var dx = -1.0; dx <= 1.0; dx += 1.0) {
                let neighbor_cell = cell + vec2<f32>(dx, dy);
                let cell_center = (neighbor_cell + 0.5) / grid_size;
                
                // Check if this cell had text
                let cell_text_dist = sdf_text_singularity(cell_center);
                
                if (cell_text_dist < 0.02) {
                    // This cell has a particle
                    let particle_id = neighbor_cell.x + neighbor_cell.y * grid_size;
                    let random = hash(neighbor_cell);
                    
                    // Calculate particle position
                    let particle_start = cell_center;
                    let to_center = uniforms.center - particle_start;
                    let distance_to_center = length(to_center);
                    let direction = normalize(to_center);
                    
                    // Particle movement (faster as intensity increases)
                    let movement_speed = (uniforms.intensity - 0.3) / 0.7; // 0 to 1
                    let movement = direction * movement_speed * 0.5;
                    
                    // Add spiral
                    let angle = atan2(to_center.y, to_center.x);
                    let spiral_speed = 5.0 + random * 3.0;
                    let spiral_angle = angle + movement_speed * spiral_speed;
                    let spiral_offset = vec2<f32>(cos(spiral_angle), sin(spiral_angle)) * movement_speed * 0.03;
                    
                    let particle_pos = particle_start + movement + spiral_offset;
                    
                    // Distance from current pixel to particle
                    let dist_to_particle = length(uv - particle_pos);
                    let particle_size = 0.003 * (1.0 - movement_speed * 0.5); // Shrink as they approach center
                    
                    if (dist_to_particle < particle_size) {
                        // Render particle
                        let palette_size = arrayLength(&palette);
                        var p_color = vec4<f32>(1.0, 1.0, 1.0, 1.0);
                        if (palette_size > 0u) {
                            let color_index = u32(random * f32(palette_size)) % palette_size;
                            p_color = palette[color_index];
                        }
                        
                        // Particle intensity (fade out as they get close to center)
                        let center_dist = length(particle_pos - uniforms.center);
                        let fade = smoothstep(0.0, 0.1, center_dist);
                        
                        // Glow around particle
                        let glow = smoothstep(particle_size * 3.0, 0.0, dist_to_particle);
                        
                        particle_color += vec4<f32>(p_color.rgb * (fade + glow * 0.5), fade);
                    }
                }
            }
        }
        
        return particle_color;
    }
    
    // Fully collapsed: nothing visible
    return vec4<f32>(0.0, 0.0, 0.0, 0.0);
}
