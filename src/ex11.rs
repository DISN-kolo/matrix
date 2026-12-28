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

// input is column-major
#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close<K: Scalar>(a: K, b: K) {
        let tolerance = 1e-5 * b.abs().max(1.);
        assert!((a - b).abs() <= tolerance, "{} is not close to {}", a, b);
    }

    fn subject_4x4() -> Matrix<f64> {
        Matrix::from([
            [8., 4., 8., 28.],
            [5., 2.5, 5., -4.],
            [-2., 20., 1., 17.],
            [4., 4., 4., 1.],
        ])
    }

    #[test]
    fn subject_examples() {
        let mut u = Matrix::from([[1., -1.], [-1., 1.]]);
        assert_close(u.determinant(), 0.);

        let mut u = Matrix::from([[2., 0., 0.], [0., 2., 0.], [0., 0., 2.]]);
        assert_close(u.determinant(), 8.);

        let mut u = Matrix::from([[8., 4., 7.], [5., 7., 6.], [-2., 20., 1.]]);
        assert_close(u.determinant(), -174.);

        // the diagonals method gives 444 here
        assert_close(subject_4x4().determinant(), 1032.);
    }

    #[test]
    fn one_by_one_is_its_only_element() {
        let mut u = Matrix::from([[-5.]]);
        assert_close(u.determinant(), -5.);
    }

    #[test]
    fn non_singular_2x2() {
        let mut u = Matrix::from([[1., 3.], [2., 4.]]);
        assert_close(u.determinant(), -2.);
    }

    #[test]
    fn five_by_five_triangular_is_the_diagonal_product() {
        let mut u = Matrix::from([
            [1., 0., 0., 0., 0.],
            [9., 2., 0., 0., 0.],
            [8., 7., 3., 0., 0.],
            [6., 5., 4., 4., 0.],
            [3., 2., 1., 9., 5.],
        ]);
        assert_close(u.determinant(), 120.);
    }

    // A column without a pivot used to be skipped, which gave 1 here
    #[test]
    fn singular_with_equal_columns() {
        let mut u = Matrix::from([[1., 1., 1.], [1., 1., 1.], [1., 1., 1.]]);
        assert_eq!(u.determinant(), 0.);
    }

    #[test]
    fn singular_with_zero_column() {
        let mut u = Matrix::from([[1., 2., 3.], [0., 0., 0.], [4., 5., 7.]]);
        assert_eq!(u.determinant(), 0.);
    }

    #[test]
    fn singular_with_dependent_columns() {
        let mut u = Matrix::from([[1.0_f32, 2., 3.], [4., 5., 6.], [7., 8., 9.]]);
        assert_close(u.determinant(), 0.);
    }

    #[test]
    fn every_row_swap_flips_the_sign() {
        // one swap away from the identity
        let mut u = Matrix::from([[0., 1., 0.], [1., 0., 0.], [0., 0., 1.]]);
        assert_close(u.determinant(), -1.);

        // two swaps away
        let mut u = Matrix::from([[0., 1., 0.], [0., 0., 1.], [1., 0., 0.]]);
        assert_close(u.determinant(), 1.);
    }

    #[test]
    fn transpose_has_the_same_determinant() {
        let mut u = subject_4x4();
        let mut transposed = u.transpose();
        assert_close(transposed.determinant(), u.determinant());
    }

    #[test]
    fn product_multiplies_determinants() {
        let mut a = Matrix::from([[8., 4., 7.], [5., 7., 6.], [-2., 20., 1.]]);
        let mut b = Matrix::from([[1., 0., 2.], [3., 1., 0.], [0., 2., 1.]]);
        let mut product = a.mul_mat(b.clone());
        let expected = a.determinant() * b.determinant();
        assert_close(product.determinant(), expected);
    }

    #[test]
    fn leaves_the_original_untouched() {
        let mut u = subject_4x4();
        u.determinant();
        assert_eq!(u, subject_4x4());
    }

    #[test]
    #[should_panic(expected = "Matrix must be square")]
    fn non_square_panics() {
        let mut u = Matrix::from([[1., 2., 3.], [4., 5., 6.]]);
        u.determinant();
    }
}
