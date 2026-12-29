use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    pub fn inverse(&mut self) -> Result<Matrix<K>, String> {
        if self.cols != self.rows {
            return Err(String::from("Matrix must be square"));
        }
        // join an I (identity) matrix "to the right" of the A (input) matrix
        let mut ai = self.clone();
        ai.cols = self.cols * 2;
        ai.data.resize(self.cols * self.cols * 2, K::zero());
        // ok now actually make it an identity matrix xd
        for c in 0..self.cols {
            ai.data[self.cols * self.cols + c + c * self.rows] = K::one();
        }
        let ai_reform = ai.row_echelon();
        // ooookay and the matrix can also be non-invertible if it doesn't have the rank to match
        // its dimension
        for cc in 0..self.cols {
            if ai_reform.data[self.cols * cc + cc] == K::zero() {
                return Err(String::from("Matrix is singular"));
            }
        }
        Ok(Matrix {
            rows: self.rows,
            cols: self.cols,
            data: ai_reform.data[(self.cols * self.rows)..].to_vec(),
        })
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
        assert_matrix_close(&u.inverse().unwrap(), &u);

        let mut u = Matrix::from([[2., 0., 0.], [0., 2., 0.], [0., 0., 2.]]);
        let expected = Matrix::from([[0.5, 0., 0.], [0., 0.5, 0.], [0., 0., 0.5]]);
        assert_matrix_close(&u.inverse().unwrap(), &expected);

        let mut u = Matrix::from([[8., 4., 7.], [5., 7., 6.], [-2., 20., 1.]]);
        let expected = Matrix::from([
            [0.649425287, -0.781609195, 0.143678161],
            [0.097701149, -0.126436782, 0.074712644],
            [-0.655172414, 0.965517241, -0.206896552],
        ]);
        assert_matrix_close(&u.inverse().unwrap(), &expected);
    }

    #[test]
    fn one_by_one() {
        let mut u = Matrix::from([[4.]]);
        assert_matrix_close(&u.inverse().unwrap(), &Matrix::from([[0.25]]));
    }

    #[test]
    fn zero_on_the_diagonal_is_still_invertible() {
        let mut u = Matrix::from([[0., 2.], [4., 0.]]);
        let expected = Matrix::from([[0., 0.25], [0.5, 0.]]);
        assert_matrix_close(&u.inverse().unwrap(), &expected);
    }

    #[test]
    fn product_with_the_inverse_is_identity() {
        let mut u = Matrix::from([[8., 4., 7.], [5., 7., 6.], [-2., 20., 1.]]);
        let mut inverse = u.inverse().unwrap();
        let identity = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
        assert_matrix_close(&u.mul_mat(inverse.clone()), &identity);
        assert_matrix_close(&inverse.mul_mat(u.clone()), &identity);
    }

    // No zeros on the diagonal of the input, and the elimination leaves rounding noise
    #[test]
    fn singular_is_an_error_f32() {
        let mut u = Matrix::from([[1.0_f32, 4., 7.], [2., 5., 8.], [3., 6., 9.]]);
        assert_eq!(u.inverse(), Err(String::from("Matrix is singular")));
    }

    #[test]
    fn singular_is_an_error_f64() {
        let mut u = Matrix::from([[1.0_f64, 4., 7.], [2., 5., 8.], [3., 6., 9.]]);
        assert_eq!(u.inverse(), Err(String::from("Matrix is singular")));
    }

    #[test]
    fn zero_matrix_is_singular() {
        let mut u = Matrix::from([[0., 0.], [0., 0.]]);
        assert_eq!(u.inverse(), Err(String::from("Matrix is singular")));
    }

    #[test]
    fn non_square_is_an_error() {
        let mut u = Matrix::from([[1., 2., 3.], [4., 5., 6.]]);
        assert_eq!(u.inverse(), Err(String::from("Matrix must be square")));
    }

    #[test]
    fn leaves_the_original_untouched() {
        let mut u = Matrix::from([[0., 2.], [4., 0.]]);
        u.inverse().unwrap();
        assert_eq!(u, Matrix::from([[0., 2.], [4., 0.]]));
    }
}
