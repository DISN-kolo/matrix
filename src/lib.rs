// Crate root. A file in src/ only becomes part of the crate once it is
// declared here with `mod`. Add one line per exercise as you go, e.g.:
// mod ex00;
pub mod matrix;
pub mod scalar;
pub mod vector;
mod ex00;
mod ex01;
mod ex02;

// Re-exports, so users write `use matrix::Vector` instead of
// `use matrix::vector::Vector`.
pub use crate::matrix::Matrix;
pub use crate::scalar::Scalar;
pub use crate::vector::Vector;

pub use crate::ex02::lerp;
