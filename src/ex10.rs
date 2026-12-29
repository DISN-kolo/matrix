use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    pub(crate) fn find_pivot(
        col: &[K],
        from: usize,
        totalrows: usize,
        tolerance: f32,
    ) -> Option<usize> {
        let mut max_index = from;
        for r in from..totalrows {
            if col[r].abs() > col[max_index].abs() {
                max_index = r;
            }
        }
        if col[max_index].abs() <= tolerance {
            return None;
        }
        return Some(max_index);
    }
    // unfortunately an f32, might need to do something about it - ESPECIALLY considering complex
    // numbers down the line. XXX
    pub(crate) fn column_tolerances(&self) -> Vec<f32> {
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
            let curcol: &[K] = &result.data[(result.rows * c)..(result.rows * (c + 1))];
            //println!("It's {:?}", curcol);
            let pivot_index_result =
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
                    let pivot_value = result.data[result.rows * c + rows_solved];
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
                        let rowhead = result.data[result.rows * c + r];
                        //println!("rowhead is {}", rowhead);
                        for col_for_rowwise in c..result.cols {
                            let mutable_item_just_for_this =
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
                    // rounding noise cleanup (see: tolerance)
                    for r in rows_solved..result.rows {
                        result.data[result.rows * c + r] = K::zero();
                    }
                }
            }
        }
        result
    }
}

// input is column-major
#[cfg(test)]
mod tests {
    use super::*;

    fn assert_matrix_close<K: Scalar>(a: &Matrix<K>, b: &Matrix<K>) {
        assert_eq!(a.rows, b.rows, "Row counts differ");
        assert_eq!(a.cols, b.cols, "Col counts differ");
        for i in 0..a.data.len() {
            let difference = (a.data[i] - b.data[i]).abs();
            let tolerance = 1e-5 * b.data[i].abs().max(1.);
            assert!(difference <= tolerance, "\n{}\nis not close to\n{}", a, b);
        }
    }

    #[test]
    fn subject_examples() {
        let mut u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
        assert_matrix_close(&u.row_echelon(), &u);

        let mut u = Matrix::from([[1., 3.], [2., 4.]]);
        let expected = Matrix::from([[1., 0.], [0., 1.]]);
        assert_matrix_close(&u.row_echelon(), &expected);

        let mut u = Matrix::from([[1., 2.], [2., 4.]]);
        let expected = Matrix::from([[1., 0.], [2., 0.]]);
        assert_matrix_close(&u.row_echelon(), &expected);

        let mut u = Matrix::from([
            [8., 4., 8.],
            [5., 2.5, 5.],
            [-2., 20., 1.],
            [4., 4., 4.],
            [28., -4., 17.],
        ]);
        let expected = Matrix::from([
            [1., 0., 0.],
            [0.625, 0., 0.],
            [0., 1., 0.],
            [0., 0., 1.],
            [-12.1666667, -3.6666667, 29.5],
        ]);
        assert_matrix_close(&u.row_echelon(), &expected);
    }

    #[test]
    fn zero_on_the_diagonal_needs_a_swap() {
        let mut u = Matrix::from([[0., 2.], [3., 0.]]);
        let expected = Matrix::from([[1., 0.], [0., 1.]]);
        assert_matrix_close(&u.row_echelon(), &expected);
    }

    #[test]
    fn leading_zero_column_is_skipped() {
        let mut u = Matrix::from([[0., 0.], [2., 4.], [3., 5.]]);
        let expected = Matrix::from([[0., 0.], [1., 0.], [0., 1.]]);
        assert_matrix_close(&u.row_echelon(), &expected);
    }

    #[test]
    fn zero_matrix_is_unchanged() {
        let mut u = Matrix::from([[0., 0.], [0., 0.]]);
        assert_eq!(u.row_echelon(), u);
    }

    #[test]
    fn more_rows_than_cols() {
        let mut u = Matrix::from([[1., 2., 3.], [4., 5., 6.]]);
        let expected = Matrix::from([[1., 0., 0.], [0., 1., 0.]]);
        assert_matrix_close(&u.row_echelon(), &expected);
    }

    // The leftovers of rounding must not be mistaken for a third pivot
    #[test]
    fn rank_deficient_f32() {
        let mut u = Matrix::from([[1.0_f32, 2., 3.], [4., 5., 6.], [7., 8., 9.]]);
        let expected = Matrix::from([[1., 0., 0.], [0., 1., 0.], [-1., 2., 0.]]);
        assert_matrix_close(&u.row_echelon(), &expected);
    }

    #[test]
    fn rank_deficient_f64() {
        let mut u = Matrix::from([[1.0_f64, 2., 3.], [4., 5., 6.], [7., 8., 9.]]);
        let expected = Matrix::from([[1., 0., 0.], [0., 1., 0.], [-1., 2., 0.]]);
        assert_matrix_close(&u.row_echelon(), &expected);
    }

    // Dividing by the pivot (7) is inexact, so the last column ends up with rounding noise where
    // a third pivot would be. It must be an exact 0, not just close to it
    #[test]
    fn pivotless_column_leftovers_are_exactly_zero_f32() {
        let mut u = Matrix::from([[1.0_f32, 4., 7.], [2., 5., 8.], [3., 6., 9.]]);
        let result = u.row_echelon();
        assert_eq!(result.data[2 * result.rows + 2], 0.);
    }

    #[test]
    fn pivotless_column_leftovers_are_exactly_zero_f64() {
        let mut u = Matrix::from([[1.0_f64, 4., 7.], [2., 5., 8.], [3., 6., 9.]]);
        let result = u.row_echelon();
        assert_eq!(result.data[2 * result.rows + 2], 0.);
    }

    #[test]
    fn tiny_values_still_count_as_pivots() {
        let mut u = Matrix::from([[1e-10, 0.], [0., 1e-10]]);
        let expected = Matrix::from([[1., 0.], [0., 1.]]);
        assert_matrix_close(&u.row_echelon(), &expected);
    }

    #[test]
    fn leaves_the_original_untouched() {
        let mut u = Matrix::from([[1., 3.], [2., 4.]]);
        u.row_echelon();
        assert_eq!(u, Matrix::from([[1., 3.], [2., 4.]]));
    }

    #[test]
    fn find_pivot_picks_largest_absolute_value() {
        let col = [1., -7., 3.];
        assert_eq!(Matrix::find_pivot(&col, 0, 3, 0.), Some(1));
    }

    #[test]
    fn find_pivot_ignores_rows_before_from() {
        let col = [100., 2., 3.];
        assert_eq!(Matrix::find_pivot(&col, 1, 3, 0.), Some(2));
    }

    #[test]
    fn find_pivot_rejects_values_within_tolerance() {
        let col = [0.001, -0.002];
        assert_eq!(Matrix::find_pivot(&col, 0, 2, 0.01), None);
    }
}
