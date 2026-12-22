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
