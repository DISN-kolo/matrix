use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    pub fn transpose(&mut self) -> Matrix<K> {
        let mut bvec = vec![K::zero(); self.cols * self.rows];
        for c in 0..self.cols {
            for r in 0..self.rows {
                bvec[r * self.cols + c] = self.data[c * self.rows + r];
            }
        }
        Matrix {
            data: bvec,
            rows: self.cols,
            cols: self.rows,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square() {
        let mut u = Matrix::from([[2., 4., -2.], [-5., 3., 3.], [0., 7., 4.]]);
        let expected = Matrix::from([[2., -5., 0.], [4., 3., 7.], [-2., 3., 4.]]);
        assert_eq!(u.transpose(), expected);
    }

    #[test]
    fn non_square_swaps_dimensions() {
        let mut u = Matrix::from([[1., 2., 3.], [4., 5., 6.]]);
        let result = u.transpose();
        assert_eq!(result.rows(), 2);
        assert_eq!(result.cols(), 3);
        assert_eq!(result, Matrix::from([[1., 4.], [2., 5.], [3., 6.]]));
    }

    #[test]
    fn single_column_becomes_single_row() {
        let mut u = Matrix::from([[1., 2., 3.]]);
        assert_eq!(u.transpose(), Matrix::from([[1.], [2.], [3.]]));
    }

    #[test]
    fn symmetric_is_unchanged() {
        let mut u = Matrix::from([[1., 2.], [2., 3.]]);
        assert_eq!(u.transpose(), u);
    }

    #[test]
    fn twice_gives_the_original() {
        let mut u = Matrix::from([[1., 2., 3.], [4., 5., 6.]]);
        let mut transposed = u.transpose();
        assert_eq!(transposed.transpose(), u);
    }
}
