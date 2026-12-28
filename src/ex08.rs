use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    pub fn trace(&mut self) -> K {
        assert_eq!(
            self.cols, self.rows,
            "The matrix must be square to be traceable"
        );
        let mut res = K::zero();
        for i in 0..self.cols {
            res += self.data[i + i * self.rows];
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subject_examples() {
        let mut u = Matrix::from([[1., 0.], [0., 1.]]);
        assert_eq!(u.trace(), 2.);

        let mut u = Matrix::from([[2., 4., -2.], [-5., 3., 3.], [0., 7., 4.]]);
        assert_eq!(u.trace(), 9.);

        let mut u = Matrix::from([[-2., 1., 0.], [-8., -23., 6.], [4., 4., 4.]]);
        assert_eq!(u.trace(), -21.);
    }

    #[test]
    fn single_element() {
        let mut u = Matrix::from([[7.]]);
        assert_eq!(u.trace(), 7.);
    }

    #[test]
    fn off_diagonal_is_ignored() {
        let mut u = Matrix::from([[0., 5.], [9., 0.]]);
        assert_eq!(u.trace(), 0.);
    }

    #[test]
    #[should_panic(expected = "The matrix must be square to be traceable")]
    fn non_square_panics() {
        let mut u = Matrix::from([[1., 2., 3.], [4., 5., 6.]]);
        u.trace();
    }
}
