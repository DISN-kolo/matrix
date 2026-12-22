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
