use crate::math::vector::Vec2;
use super::Collision;

/// Sphere collision detection and response implementation
/// Handles collision between spherical particles
pub struct SphereCollision {
    /// Coefficient of restitution (bounciness)
    pub restitution: f32,
    /// Coefficient of friction
    pub friction: f32,
}

impl SphereCollision {
    /// Create a new sphere collision handler
    pub fn new(restitution: f32, friction: f32) -> Self {
        Self {
            restitution: restitution.clamp(0.0, 1.0),
            friction: friction.clamp(0.0, 1.0),
        }
    }

    /// Check if two particles are colliding
    fn are_colliding(&self, p1: &crate::physics::Particle, p2: &crate::physics::Particle) -> bool {
        let distance = p1.position.distance(&p2.position);
        distance < (p1.radius + p2.radius)
    }

    /// Resolve collision between two particles
    fn resolve_collision(&self, p1: &mut crate::physics::Particle, p2: &mut crate::physics::Particle) {
        let relative_pos = p2.position - p1.position;
        let distance = relative_pos.length();

        // Avoid division by zero
        if distance == 0.0 {
            return;
        }

        let overlap = (p1.radius + p2.radius) - distance;
        if overlap <= 0.0 {
            return;
        }

        // Separate particles
        let separation = relative_pos.normalize() * (overlap * 0.5);
        p1.position = p1.position - separation;
        p2.position = p2.position + separation;

        // Calculate relative velocity
        let relative_vel = p2.velocity - p1.velocity;

        // Normal vector
        let normal = relative_pos.normalize();

        // Relative velocity along normal
        let vel_along_normal = relative_vel.dot(&normal);

        // Don't resolve if velocities are separating
        if vel_along_normal > 0.0 {
            return;
        }

        // Calculate restitution
        let restitution = (self.restitution + self.restitution) * 0.5;

        // Impulse scalar
        let impulse_scalar = -(1.0 + restitution) * vel_along_normal;
        let total_mass = p1.mass + p2.mass;

        // Apply impulse
        let impulse = normal * (impulse_scalar / total_mass);
        p1.apply_impulse(impulse * (-p2.mass));
        p2.apply_impulse(impulse * p1.mass);

        // Apply friction
        let tangent = relative_vel - (normal * vel_along_normal);
        let tangent_magnitude = tangent.length();

        if tangent_magnitude > 0.001 {
            let tangent_unit = tangent * (1.0 / tangent_magnitude);
            let friction_scalar = -tangent.dot(&relative_vel) / total_mass;

            // Limit friction to prevent over-application
            let max_friction = vel_along_normal.abs() * self.friction;
            let friction_impulse = tangent_unit * friction_scalar.min(max_friction);

            p1.apply_impulse(friction_impulse * (-p2.mass));
            p2.apply_impulse(friction_impulse * p1.mass);
        }
    }
}

impl Collision for SphereCollision {
    fn handle_collisions(&self, particles: &mut [crate::physics::Particle]) {
        let len = particles.len();

        // Check all pairs of particles
        for i in 0..len {
            for j in (i + 1)..len {
                if self.are_colliding(&particles[i], &particles[j]) {
                    self.resolve_collision(&mut particles[i], &mut particles[j]);
                }
            }
        }
    }
}