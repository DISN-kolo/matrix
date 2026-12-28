use crate::Matrix;
use crate::Scalar;
use crate::Vector;

use std::iter::zip;
use std::ops::{Add, Mul, Sub};

// `self * a + b`, rounded once. For vectors and matrices `a` is a scalar and
// `b` is another vector/matrix of the same shape.
pub trait MulAdd<K> {
    fn mul_add(self, a: K, b: Self) -> Self;
}

pub fn lerp<V>(u: V, v: V, t: f32) -> V
where
    V: Clone + Sub<Output = V> + MulAdd<f32>,
{
    // (v - u) * t + u
    (v - u.clone()).mul_add(t, u)
}

impl MulAdd<f32> for f32 {
    fn mul_add(self, a: f32, b: f32) -> f32 {
        f32::mul_add(self, a, b)
    }
}

impl MulAdd<f64> for f64 {
    fn mul_add(self, a: f64, b: f64) -> f64 {
        f64::mul_add(self, a, b)
    }
}

impl<K: Scalar> MulAdd<K> for Vector<K> {
    fn mul_add(mut self, a: K, b: Self) -> Self {
        assert_eq!(self.size(), b.size(), "Vectors of different size");
        for (x, y) in zip(self.data.iter_mut(), b.data.iter()) {
            *x = x.mul_add(a, *y);
        }
        self
    }
}

impl<K: Scalar> MulAdd<K> for Matrix<K> {
    fn mul_add(mut self, a: K, b: Self) -> Self {
        assert_eq!(self.cols(), b.cols(), "Matrices of different col size");
        assert_eq!(self.rows(), b.rows(), "Matrices of different row size");
        for (x, y) in zip(self.data.iter_mut(), b.data.iter()) {
            *x = x.mul_add(a, *y);
        }
        self
    }
}

impl<K: Scalar> Add for Vector<K> {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self {
        Self::add(&mut self, &rhs);
        self
    }
}

impl<K: Scalar> Sub for Vector<K> {
    type Output = Self;

    fn sub(mut self, rhs: Self) -> Self {
        Self::sub(&mut self, &rhs);
        self
    }
}

impl<K: Scalar> Mul<K> for Vector<K> {
    type Output = Self;

    fn mul(mut self, rhs: K) -> Self {
        self.scl(rhs);
        self
    }
}

impl<K: Scalar> Add for Matrix<K> {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self {
        Self::add(&mut self, &rhs);
        self
    }
}

impl<K: Scalar> Sub for Matrix<K> {
    type Output = Self;

    fn sub(mut self, rhs: Self) -> Self {
        Self::sub(&mut self, &rhs);
        self
    }
}

impl<K: Scalar> Mul<K> for Matrix<K> {
    type Output = Self;

    fn mul(mut self, rhs: K) -> Self {
        self.scl(rhs);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Relative tolerance: f32 spacing grows with magnitude (~2e-6 around 27)
    fn assert_close(a: f32, b: f32) {
        let tolerance = 1e-6 * b.abs().max(1.);
        assert!((a - b).abs() <= tolerance, "{} is not close to {}", a, b);
    }

    #[test]
    fn scalar_subject_examples() {
        assert_eq!(lerp(0., 1., 0.), 0.);
        assert_eq!(lerp(0., 1., 1.), 1.);
        assert_eq!(lerp(0., 1., 0.5), 0.5);
        assert_close(lerp(21., 42., 0.3), 27.3);
    }

    #[test]
    fn scalar_endpoints_are_exact() {
        let u = 0.1_f32;
        let v = 0.3_f32;
        assert_eq!(lerp(u, v, 0.), u);
        assert_eq!(lerp(u, v, 1.), v);
    }

    #[test]
    fn vector_subject_example() {
        let result = lerp(Vector::from([2., 1.]), Vector::from([4., 2.]), 0.3);
        assert_close(result.data[0], 2.6);
        assert_close(result.data[1], 1.3);
    }

    #[test]
    fn matrix_subject_example() {
        let u = Matrix::from([[2., 1.], [3., 4.]]);
        let v = Matrix::from([[20., 10.], [30., 40.]]);
        let result = lerp(u, v, 0.5);
        assert_eq!(result, Matrix::from([[11., 5.5], [16.5, 22.]]));
    }

    #[test]
    #[should_panic(expected = "Vectors of different size")]
    fn vector_mul_add_size_mismatch_panics() {
        let u = Vector::from([1., 2.]);
        u.mul_add(2., Vector::from([1., 2., 3.]));
    }

    #[test]
    #[should_panic(expected = "Matrices of different col size")]
    fn matrix_mul_add_col_mismatch_panics() {
        let m = Matrix::from([[1., 2.], [3., 4.]]);
        m.mul_add(2., Matrix::from([[1., 2.]]));
    }

    #[test]
    #[should_panic(expected = "Matrices of different row size")]
    fn matrix_mul_add_row_mismatch_panics() {
        let m = Matrix::from([[1., 2.], [3., 4.]]);
        m.mul_add(2., Matrix::from([[1.], [2.]]));
    }

    #[test]
    fn scalar_mul_add_f64() {
        assert_eq!(MulAdd::mul_add(2.0_f64, 3., 1.), 7.);
    }

    #[test]
    fn vector_operators() {
        let u = Vector::from([1., 2.]);
        let v = Vector::from([3., -4.]);
        assert_eq!(u.clone() + v.clone(), Vector::from([4., -2.]));
        assert_eq!(u.clone() - v, Vector::from([-2., 6.]));
        assert_eq!(u * 3., Vector::from([3., 6.]));
    }

    #[test]
    fn matrix_operators() {
        let u = Matrix::from([[1., 2.], [3., 4.]]);
        let v = Matrix::from([[5., -6.], [7., 8.]]);
        assert_eq!(u.clone() + v.clone(), Matrix::from([[6., -4.], [10., 12.]]));
        assert_eq!(u.clone() - v, Matrix::from([[-4., 8.], [-4., -4.]]));
        assert_eq!(u * 2., Matrix::from([[2., 4.], [6., 8.]]));
    }
}
