use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    pub fn transpose(&mut self) -> Matrix<K> {
        let mut bvec = vec![K::zero(); self.cols * self.rows];
        for c in 0..self.cols {
            for r in 0..self.rows {
                bvec[r * self.cols + c] = self.data[c * self.rows + r];
            }
        }
        Matrix {
            data: bvec,
            rows: self.cols,
            cols: self.rows,
        }
    }
}
