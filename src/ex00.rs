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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_sub() {
        let mut u = Vector::from([5., 7., 9.]);
        u.sub(&Vector::from([4., 5., 6.]));
        assert_eq!(u, Vector::from([1., 2., 3.]));
    }

    #[test]
    fn vector_scl() {
        let mut u = Vector::from([1., -2., 3.]);
        u.scl(2.);
        assert_eq!(u, Vector::from([2., -4., 6.]));
    }

    #[test]
    fn vector_add_then_sub_round_trips() {
        let original = Vector::from([1., 2., 3.]);
        let v = Vector::from([10., -20., 30.]);
        let mut u = original.clone();
        u.add(&v);
        u.sub(&v);
        assert_eq!(u, original);
    }

    #[test]
    #[should_panic(expected = "Vectors of different size")]
    fn vector_sub_size_mismatch_panics() {
        let mut u = Vector::from([1., 2.]);
        u.sub(&Vector::from([1., 2., 3.]));
    }

    #[test]
    fn matrix_add() {
        let mut m = Matrix::from([[1., 2.], [3., 4.]]);
        m.add(&Matrix::from([[7., 4.], [-2., 2.]]));
        assert_eq!(m, Matrix::from([[8., 6.], [1., 6.]]));
    }

    #[test]
    fn matrix_sub() {
        let mut m = Matrix::from([[1., 2.], [3., 4.]]);
        m.sub(&Matrix::from([[7., 4.], [-2., 2.]]));
        assert_eq!(m, Matrix::from([[-6., -2.], [5., 2.]]));
    }

    #[test]
    fn matrix_scl() {
        let mut m = Matrix::from([[1., 2.], [3., 4.]]);
        m.scl(2.);
        assert_eq!(m, Matrix::from([[2., 4.], [6., 8.]]));
    }

    #[test]
    fn matrix_add_then_sub_round_trips() {
        let original = Matrix::from([[1., 2., 3.], [4., 5., 6.]]);
        let n = Matrix::from([[10., -20., 30.], [-40., 50., -60.]]);
        let mut m = original.clone();
        m.add(&n);
        m.sub(&n);
        assert_eq!(m, original);
    }

    #[test]
    #[should_panic(expected = "Matrices of different col size")]
    fn matrix_add_col_mismatch_panics() {
        let mut m = Matrix::from([[1., 2.], [3., 4.]]);
        m.add(&Matrix::from([[1., 2.]]));
    }

    #[test]
    #[should_panic(expected = "Matrices of different row size")]
    fn matrix_add_row_mismatch_panics() {
        let mut m = Matrix::from([[1., 2.], [3., 4.]]);
        m.add(&Matrix::from([[1.], [2.]]));
    }

    #[test]
    #[should_panic(expected = "Matrices of different col size")]
    fn matrix_sub_col_mismatch_panics() {
        let mut m = Matrix::from([[1., 2.], [3., 4.]]);
        m.sub(&Matrix::from([[1., 2.]]));
    }

    #[test]
    #[should_panic(expected = "Matrices of different row size")]
    fn matrix_sub_row_mismatch_panics() {
        let mut m = Matrix::from([[1., 2.], [3., 4.]]);
        m.sub(&Matrix::from([[1.], [2.]]));
    }
}
