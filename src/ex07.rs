use crate::Matrix;
use crate::Scalar;
use crate::Vector;

use std::iter::zip;

impl<K: Scalar> Matrix<K> {
    // A*vec = vec[0]*col_0 + vec[1]*col_1 + ... + vec[n-1]*col_{n-1} = u
    fn mul_slice(&self, x: &[K]) -> Vec<K> {
        let mut result = vec![K::zero(); self.rows];
        for col in 0..self.cols {
            let column: &[K] = &self.data[(col * self.rows)..((col + 1) * self.rows)];
            for (u_i, column_i) in zip(result.iter_mut(), column.iter()) {
                *u_i = column_i.mul_add(x[col], *u_i);
            }
        }
        result
    }
    pub fn mul_vec(&mut self, vec: Vector<K>) -> Vector<K> {
        assert_eq!(
            self.cols,
            vec.size(),
            "The amount of columns must match the length of the vector"
        );
        Vector {
            data: self.mul_slice(&vec.data),
        }
    }
    pub fn mul_mat(&mut self, mat: Matrix<K>) -> Matrix<K> {
        assert_eq!(
            self.cols, mat.rows,
            "The amount of columns of the first matrix must match the amount of rows of the second one"
        );
        let mut res = Vec::<K>::with_capacity(self.rows * mat.cols);
        for col in 0..mat.cols {
            let m2_col: &[K] = &mat.data[(col * mat.rows)..((col + 1) * mat.rows)];
            res.extend(self.mul_slice(m2_col));
        }
        Matrix {
            cols: mat.cols,
            rows: self.rows,
            data: res,
        }
    }
}

// input is column-major
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mul_vec_subject_examples() {
        let mut m = Matrix::from([[1., 0.], [0., 1.]]);
        assert_eq!(m.mul_vec(Vector::from([4., 2.])), Vector::from([4., 2.]));

        let mut m = Matrix::from([[2., 0.], [0., 2.]]);
        assert_eq!(m.mul_vec(Vector::from([4., 2.])), Vector::from([8., 4.]));

        let mut m = Matrix::from([[2., -2.], [-2., 2.]]);
        assert_eq!(m.mul_vec(Vector::from([4., 2.])), Vector::from([4., -4.]));
    }

    #[test]
    fn mul_mat_subject_examples() {
        let identity = Matrix::from([[1., 0.], [0., 1.]]);
        assert_eq!(identity.clone().mul_mat(identity.clone()), identity);

        let mut m = Matrix::from([[1., 0.], [0., 1.]]);
        let n = Matrix::from([[2., 4.], [1., 2.]]);
        assert_eq!(m.mul_mat(n.clone()), n);

        let mut m = Matrix::from([[3., 6.], [-5., 8.]]);
        let n = Matrix::from([[2., 4.], [1., 2.]]);
        assert_eq!(m.mul_mat(n), Matrix::from([[-14., 44.], [-7., 22.]]));
    }

    #[test]
    fn mul_vec_non_square() {
        // 2 rows, 3 cols: takes a 3D vector, gives a 2D one
        let mut m = Matrix::from([[1., 2.], [3., 4.], [5., 6.]]);
        let result = m.mul_vec(Vector::from([1., 2., 3.]));
        assert_eq!(result, Vector::from([22., 28.]));
    }

    #[test]
    fn mul_mat_non_square() {
        // 2x3 * 3x1 = 2x1, then 3x1 * 1x2 = 3x2
        let mut m = Matrix::from([[1., 2.], [3., 4.], [5., 6.]]);
        let result = m.mul_mat(Matrix::from([[1., 2., 3.]]));
        assert_eq!(result, Matrix::from([[22., 28.]]));

        let mut m = Matrix::from([[1., 2., 3.]]);
        let result = m.mul_mat(Matrix::from([[1.], [-1.]]));
        assert_eq!(result, Matrix::from([[1., 2., 3.], [-1., -2., -3.]]));
    }

    #[test]
    fn mul_mat_order_matters() {
        let mut a = Matrix::from([[1., 0.], [1., 1.]]);
        let mut b = Matrix::from([[1., 1.], [0., 1.]]);
        let ab = a.mul_mat(b.clone());
        let ba = b.mul_mat(a);
        assert_eq!(ab, Matrix::from([[2., 1.], [1., 1.]]));
        assert_eq!(ba, Matrix::from([[1., 1.], [1., 2.]]));
    }

    #[test]
    #[should_panic(expected = "must match the length of the vector")]
    fn mul_vec_size_mismatch_panics() {
        let mut m = Matrix::from([[1., 2.], [3., 4.]]);
        m.mul_vec(Vector::from([1., 2., 3.]));
    }

    #[test]
    #[should_panic(expected = "must match the amount of rows of the second one")]
    fn mul_mat_size_mismatch_panics() {
        let mut m = Matrix::from([[1., 2.], [3., 4.]]);
        m.mul_mat(Matrix::from([[1., 2., 3.], [4., 5., 6.]]));
    }
}
