use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    fn find_pivot(col &[K], from: usize) -> Option<usize> {
        // XXX will it go and get cloned like a float?... or is it gonna be a yoink from the
        // slice.... who knows!
        let mut max_index = 0_usize;
        for r in from..self.rows {
            if col[r] == K::zero() {
                continue ;
            }
            if col[r] > col[max_index] {
                max_index = r;
            }
        }
        if col[max_index] == K::zero() {
            return None;
        }
        return Some(max_index);
    }
    pub fn row_echelon(&mut self) -> Matrix<K> {
        let mut rows_solved: usize = 0;
        for c in 0..self.cols {
            let curclor: &[K] = self.data[(self.rows * c)..(self.rows * (c + 1))];
            // TODO stopped here. use find pivot to find the pivot from the rows_solved row!
        }
    }
}
