use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    pub fn determinant(&mut self) -> K {
        assert_eq!(self.rows, self.cols, "Matrix must be square");
        if self.rows == 2 {
            // "we make a special trip - just for you - same low price"
            return self.data[0] * self.data[3] - self.data[1] * self.data[2];
        }
        let tolerances = self.column_tolerances();
        let mut helper_m = self.clone();
        let mut rows_solved: usize = 0;
        let mut det_sign = K::one();
        let mut result = K::one();
        for c in 0..helper_m.cols {
            let curcol: &[K] = &helper_m.data[(helper_m.rows * c)..(helper_m.rows * (c + 1))];
            let pivot_index_helper_m =
                Self::find_pivot(curcol, rows_solved, helper_m.rows, tolerances[c]);
            match pivot_index_helper_m {
                Some(pivot_index) => {
                    // first make the pivot row be 1 at pivot. oh, and put it at rows_solved
                    // row-wise index before that.
                    // IF NOT ALREADY!
                    if pivot_index != rows_solved {
                        let mut tmp_exchange_element;
                        for col_for_tmp_storage in c..helper_m.cols {
                            tmp_exchange_element =
                                helper_m.data[helper_m.rows * col_for_tmp_storage + rows_solved];
                            helper_m.data[helper_m.rows * col_for_tmp_storage + rows_solved] =
                                helper_m.data[helper_m.rows * col_for_tmp_storage + pivot_index];
                            helper_m.data[helper_m.rows * col_for_tmp_storage + pivot_index] =
                                tmp_exchange_element;
                        }
                        det_sign *= -K::one();
                    }
                    let pivot_value = helper_m.data[helper_m.rows * c + rows_solved];
                    // do not /= by the pivot value since we're here for the determinant.
                    // go thru the rest of the rows. multiply the corresponding columns
                    // by this row's starting number and subtract.
                    for r in (rows_solved + 1)..helper_m.rows {
                        let rowhead = helper_m.data[helper_m.rows * c + r];
                        for col_for_rowwise in c..helper_m.cols {
                            let mutable_item_just_for_this = helper_m.data
                                [helper_m.rows * col_for_rowwise + rows_solved]
                                / pivot_value
                                * rowhead;
                            //println!("the multiplier: {}", mutable_item_just_for_this);
                            helper_m.data[helper_m.rows * col_for_rowwise + r] -=
                                mutable_item_just_for_this;
                        }
                    }
                    rows_solved += 1;
                }
                None => {
                    return K::zero();
                }
            }
            //println!("thus far:");
            //println!("{}", helper_m);
            result *= helper_m.data[c * helper_m.rows + c];
        }
        //println!("helper_m:\n{}", helper_m);
        result * det_sign
    }
}
