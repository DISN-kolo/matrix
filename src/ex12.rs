use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    pub fn inverse(&mut self) -> Result<Matrix<K>, String> {
        if self.cols != self.rows {
            return Err(String::from("Matrix must be square"));
        }
        // join an I (identity) matrix "to the right" of the A (input) matrix
        let mut ai = self.clone();
        ai.cols = self.cols * 2;
        ai.data.resize(self.cols * self.cols * 2, K::zero());
        // ok now actually make it an identity matrix xd
        for c in 0..self.cols {
            ai.data[self.cols * self.cols + c + c * self.rows] = K::one();
        }
        let ai_reform = ai.row_echelon();
        // ooookay and the matrix can also be non-invertible if it doesn't have the rank to match
        // its dimension
        for cc in 0..self.cols {
            if ai_reform.data[self.cols * cc + cc] == K::zero() {
                return Err(String::from("Matrix is singular"));
            }
        }
        Ok(Matrix {
            rows: self.rows,
            cols: self.cols,
            data: ai_reform.data[(self.cols * self.rows)..].to_vec(),
        })
    }
}
