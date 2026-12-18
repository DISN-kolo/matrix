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
