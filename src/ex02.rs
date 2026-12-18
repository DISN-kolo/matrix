use crate::Matrix;
use crate::Scalar;
use crate::Vector;

use std::ops::{Add, Mul, Sub};

pub fn lerp<V>(u: V, v: V, t: f32) -> V
where
    V: Clone + Add<Output = V> + Sub<Output = V> + Mul<f32, Output = V>,
{
    u.clone() + (v - u) * t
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
