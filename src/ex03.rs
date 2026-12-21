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
