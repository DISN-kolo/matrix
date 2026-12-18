use crate::Matrix;
use crate::Scalar;
use crate::Vector;

use std::iter::zip;

impl<K: Scalar> Vector<K> {
    pub fn add(&mut self, v: &Vector<K>) {
        assert_eq!(self.size(), v.size(), "Vectors of different size");
        for (x, y) in zip(self.data.iter_mut(), v.data.iter()) {
            *x += *y;
        }
    }
    pub fn sub(&mut self, v: &Vector<K>) {
        assert_eq!(self.size(), v.size(), "Vectors of different size");
        for (x, y) in zip(self.data.iter_mut(), v.data.iter()) {
            *x -= *y;
        }
    }
    pub fn scl(&mut self, a: K) {
        for x in self.data.iter_mut() {
            *x *= a;
        }
    }
}
impl<K: Scalar> Matrix<K> {
    pub fn add(&mut self, v: &Matrix<K>) {
        assert_eq!(self.cols(), v.cols(), "Matrices of different col size");
        assert_eq!(self.rows(), v.rows(), "Matrices of different row size");
        for (x, y) in zip(self.data.iter_mut(), v.data.iter()) {
            *x += *y;
        }
    }
    pub fn sub(&mut self, v: &Matrix<K>) {
        assert_eq!(self.cols(), v.cols(), "Matrices of different col size");
        assert_eq!(self.rows(), v.rows(), "Matrices of different row size");
        for (x, y) in zip(self.data.iter_mut(), v.data.iter()) {
            *x -= *y;
        }
    }
    pub fn scl(&mut self, a: K) {
        for x in self.data.iter_mut() {
            *x *= a;
        }
    }
}
