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

// input is column-major
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subject_examples() {
        let mut u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
        assert_eq!(u.rank(), 3);

        let mut u = Matrix::from([[1., 2., -1.], [2., 4., 2.], [0., 0., 1.], [0., 0., 1.]]);
        assert_eq!(u.rank(), 2);

        let mut u = Matrix::from([[8., 4., 7., 21.], [5., 7., 6., 18.], [-2., 20., 1., 7.]]);
        assert_eq!(u.rank(), 3);
    }

    #[test]
    fn transpose_has_the_same_rank() {
        let mut u = Matrix::from([[1., 2., -1.], [2., 4., 2.], [0., 0., 1.], [0., 0., 1.]]);
        assert_eq!(u.transpose().rank(), 2);

        let mut u = Matrix::from([[8., 4., 7., 21.], [5., 7., 6., 18.], [-2., 20., 1., 7.]]);
        assert_eq!(u.transpose().rank(), 3);
    }

    #[test]
    fn zero_matrix_has_rank_zero() {
        let mut u = Matrix::from([[0., 0.], [0., 0.]]);
        assert_eq!(u.rank(), 0);
    }

    #[test]
    fn leading_zero_column_is_not_counted() {
        let mut u = Matrix::from([[0., 0.], [2., 4.], [3., 5.]]);
        assert_eq!(u.rank(), 2);
    }

    // The leftovers of rounding must not be counted as an extra rank
    #[test]
    fn rank_deficient_f32() {
        let mut u = Matrix::from([[1.0_f32, 4., 7.], [2., 5., 8.], [3., 6., 9.]]);
        assert_eq!(u.rank(), 2);
    }

    #[test]
    fn rank_deficient_f64() {
        let mut u = Matrix::from([[1.0_f64, 4., 7.], [2., 5., 8.], [3., 6., 9.]]);
        assert_eq!(u.rank(), 2);
    }
}
