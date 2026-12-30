// Crate root. A file in src/ only becomes part of the crate once it is
// declared here with `mod`. Add one line per exercise as you go, e.g.:
// mod ex00;
mod ex00;
mod ex01;
mod ex02;
mod ex03;
mod ex04;
mod ex05;
mod ex06;
mod ex07;
mod ex08;
mod ex09;
mod ex10;
mod ex11;
mod ex12;
mod ex13;
mod ex14;
pub mod matrix;
pub mod scalar;
pub mod vector;

// Re-exports, so users write `use matrix::Vector` instead of
// `use matrix::vector::Vector`.
pub use crate::matrix::Matrix;
pub use crate::scalar::Scalar;
pub use crate::vector::Vector;

pub use crate::ex02::MulAdd;
pub use crate::ex02::lerp;
