use crate::Matrix;
use crate::Scalar;
use crate::Vector;

use std::iter::zip;

impl<K: Scalar> Matrix<K> {
    // A*vec = vec[0]*col_0 + vec[1]*col_1 + ... + vec[n-1]*col_{n-1}
    pub fn mul_vec(&mut self, vec: Vector<K>) -> Vector<K> {
        let mut vecresult = vec![K::zero(); self.rows];
        for col in 0..self.cols {
            let column: &[K] = &self.data[(col * self.rows)..((col + 1) * self.rows)];
            for (out, a) in zip(vecresult.iter_mut(), column.iter()) {
                *out = a.mul_add(vec.data[col], *out);
            }
        }
        Vector {
            data: vecresult,
        }
    }
//    pub fn mul_mat(&mut self, mat: Matrix<K>) -> Matrix<K>;
}
