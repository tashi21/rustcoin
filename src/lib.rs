pub mod bitcoin;
pub mod ecc;

// Re-export commonly used types for convenience
pub use {
    bitcoin::{S256Curve, S256Field, S256FieldElement, S256Point},
    ecc::{Curve, Field, FieldElement, Point},
};
