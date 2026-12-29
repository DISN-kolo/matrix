use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    pub fn rank(&mut self) -> usize {
        // pun not intended
        // 1. row-echelon-formed matrix -> 2. count cols without any close-to-0
        // row rank = col rank = rank  :hesrightyouknow:  https://en.wikipedia.org/wiki/Rank_(linear_algebra)
        let re_formed = Self::row_echelon(self);
        let mut zero_col_ctr = 0_usize;
        for c in 0..re_formed.cols {
            let tolerances = re_formed.column_tolerances();
            for r in 0..re_formed.rows {
                if re_formed.data[c * re_formed.rows + r].abs() > tolerances[c] {
                    continue ;
                }
                if r == re_formed.rows - 1 {
                    // if you're here, you've managed to avoid being '<= tolerance' for this current
                    // column for the entirety of it, last row included. this means you're in a
                    // column that's full of zeros or something considered zero-ish enough. if we
                    // were going through rows, we could have placed a "yeah just return the amt of
                    // the rest of the rows left in the loop" here, but since it's cols we need to
                    // actually count. welp
                    zero_col_ctr += 1;
                }
            }
        }
        re_formed.cols - zero_col_ctr
    }
}
