use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    fn next_nonzero(col &[K]) -> // TODO {
    }
    pub fn row_echelon(&mut self) -> Matrix<K> {
        let mut rows_solved: usize = 0;
        for c in 0..self.cols {
            let curclor: &[K] = self.data[(self.rows * c)..(self.rows * (c + 1))];
        }
    }
}
