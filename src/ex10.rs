use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    // TODO (maybe) just pass a chunk of the column? none of that "from" stuff?
    fn find_pivot(col: &[K], from: usize, totalrows: usize, tolerance: f32) -> Option<usize> {
        let mut max_index = from;
        for r in from..totalrows {
            if col[r].abs() > col[max_index].abs() {
                max_index = r;
            }
        }
        // TODO add a tolerance that depends on the largest abs in the original matrix
        if col[max_index].abs() <= tolerance {
            return None;
        }
        return Some(max_index);
    }
    fn column_tolerances(&self) -> Vec<f32> {
        let longest_side = self.rows.max(self.cols) as f32;
        let mut result = Vec::with_capacity(self.cols);
        for col in self.data.chunks(self.rows) {
            let mut largest: f32 = 0.;
            for x in col {
                largest = largest.max(x.abs());
            }
            result.push(largest * K::eps() * longest_side);
        }
        result
    }
    pub fn row_echelon(&mut self) -> Matrix<K> {
        let tolerances = self.column_tolerances();
        let mut result = self.clone();
        let mut rows_solved: usize = 0;
        for c in 0..result.cols {
            //println!("Welcome to the col {}", c);
            if rows_solved == result.rows {
                break;
            }
            let mut curcol: &[K] = &result.data[(result.rows * c)..(result.rows * (c + 1))];
            //println!("It's {:?}", curcol);
            let mut pivot_index_result =
                Self::find_pivot(curcol, rows_solved, result.rows, tolerances[c]);
            match pivot_index_result {
                Some(pivot_index) => {
                    //println!("Found a pivot index. It's {}, valued at {}", pivot_index, result.data[result.rows * c + pivot_index]);
                    //println!("Pre:");
                    //println!("{}", result);
                    // first make the pivot row be 1 at pivot. oh, and put it at rows_solved
                    // row-wise index before that.
                    // IF NOT ALREADY!
                    if pivot_index != rows_solved {
                        let mut tmp_exchange_element;
                        for col_for_tmp_storage in c..result.cols {
                            tmp_exchange_element =
                                result.data[result.rows * col_for_tmp_storage + rows_solved];
                            result.data[result.rows * col_for_tmp_storage + rows_solved] =
                                result.data[result.rows * col_for_tmp_storage + pivot_index];
                            result.data[result.rows * col_for_tmp_storage + pivot_index] =
                                tmp_exchange_element;
                        }
                        //println!("We did need a swap. Resulting matrix:");
                        //println!("{}", result);
                    }
                    let mut pivot_value = result.data[result.rows * c + rows_solved];
                    for col_for_rowwise in c..result.cols {
                        result.data[result.rows * col_for_rowwise + rows_solved] /= pivot_value;
                    }
                    //println!("After /='ing the row {} by {}, we have", rows_solved, pivot_value);
                    //println!("{}", result);
                    // right, now go thru the rest of the rows. multiply the corresponding columns
                    // by this row's starting number and subtract.
                    for r in 0..result.rows {
                        if r == rows_solved {
                            continue;
                        }
                        //println!("processing row {}...", r);
                        let mut rowhead = result.data[result.rows * c + r];
                        //println!("rowhead is {}", rowhead);
                        for col_for_rowwise in c..result.cols {
                            let mut mutable_item_just_for_this =
                                result.data[result.rows * col_for_rowwise + rows_solved];
                            //println!("we're gonna subtract THIS: {}", mutable_item_just_for_this);
                            //println!("times THIS: {}", rowhead);
                            result.data[result.rows * col_for_rowwise + r] -=
                                rowhead * mutable_item_just_for_this;
                            //println!("result: {}", result.data[result.rows * col_for_rowwise + r]);
                        }
                    }
                    rows_solved += 1;
                    //println!("Post:");
                    //println!("{}", result);
                }
                None => {
                    //println!("No pivot spotted");
                    continue;
                }
            }
        }
        result
    }
}
