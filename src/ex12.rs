use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    pub fn rank(&mut self) -> usize {
        // pun not intended
        // 1. row-echelon-formed matrix -> 2. see where the 0 rows begin -> 3. count before that is
        // the rank, since row rank = col rank = rank.
        // https://en.wikipedia.org/wiki/Rank_(linear_algebra)
        let re_formed = Self::row_echelon(self);
        let mut good_rows = 0;
        for r in 0..re_formed.rows {
            let mut good_values = 0_usize;
            for c in 0..re_formed.cols {
                if re_formed.data[c * re_formed.rows + r].abs() > K::eps() {
                    good_values += 1;
                }
            }
            if good_values == 0_usize {
                break ;
            }
            good_rows += 1;
        }
        good_rows
    }
}
