//! Vector mathematics implementations

pub mod operations;
pub mod traits;
pub mod vector;
pub mod vector2d;
pub mod vector3d;
pub mod vector4d;

// Re-exports for convenience
// Generic vector struct
pub use vector::{Vector, VectorMetadata};

// Vector operation traits
pub use traits::{Vector2DOps, Vector3DOps, Vector4DOps, VectorOps};

// Utility traits for conversions and common operations
pub use operations::{VectorConversions, VectorUtils};

// Type aliases for common vector types
pub use vector2d::Vec2;
pub use vector3d::Vec3;
pub use vector4d::Vec4;
