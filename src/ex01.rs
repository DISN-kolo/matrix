use crate::Scalar;
use crate::Vector;

use std::iter::zip;

impl<K: Scalar> Vector<K> {
    pub fn linear_combination(u: &[Vector<K>], coefs: &[K]) -> Vector<K> {
        assert_ne!(u.len(), 0, "Inputs can't be empty (Vector array)");
        assert_ne!(coefs.len(), 0, "Inputs can't be empty (coefficients array)");
        assert_eq!(
            u.len(),
            coefs.len(),
            "The len of the Vector array doesn't match the len of the coefficients array"
        );
        let l: usize = u[0].size();
        let mut result: Vector<K> = Vector {
            data: vec![K::zero(); l],
        };
        for (v, i) in zip(u.iter(), coefs.iter()) {
            let mut local_v: Vector<K> = v.clone();
            local_v.scl(*i);
            result += &local_v;
        }
        result
    }
}
