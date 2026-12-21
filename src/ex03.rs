use crate::Scalar;
use crate::Vector;

use std::iter::zip;

impl<K: Scalar> Vector<K> {
    pub fn dot(&self, v: Vector<K>) -> K {
        assert_eq!(self.size(), v.size(), "Vectors of different size");
        let mut result: K = K::zero();
        for (x, y) in zip(self.data.iter(), v.data.iter()) {
            result = x.mul_add(*y, result);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subject_examples() {
        assert_eq!(Vector::from([0., 0.]).dot(Vector::from([1., 1.])), 0.);
        assert_eq!(Vector::from([1., 1.]).dot(Vector::from([1., 1.])), 2.);
        assert_eq!(Vector::from([-1., 6.]).dot(Vector::from([3., 2.])), 9.);
    }

    #[test]
    fn orthogonal_vectors_give_zero() {
        assert_eq!(Vector::from([1., 0.]).dot(Vector::from([0., 1.])), 0.);
        assert_eq!(Vector::from([2., 3.]).dot(Vector::from([-3., 2.])), 0.);
    }

    #[test]
    fn is_symmetric() {
        let u = Vector::from([1., -2., 3.]);
        let v = Vector::from([4., 5., -6.]);
        assert_eq!(u.dot(v.clone()), v.dot(u));
    }

    #[test]
    fn with_itself_is_sum_of_squares() {
        let u = Vector::from([1., -2., 3.]);
        assert_eq!(u.dot(u.clone()), 14.);
    }

    #[test]
    #[should_panic(expected = "Vectors of different size")]
    fn size_mismatch_panics() {
        Vector::from([1., 2.]).dot(Vector::from([1., 2., 3.]));
    }
}
