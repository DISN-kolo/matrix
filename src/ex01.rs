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
        for (v, coef) in zip(u.iter(), coefs.iter()) {
            assert_eq!(v.size(), l, "Vectors of different size");
            for (res_item, v_item) in zip(result.data.iter_mut(), v.data.iter()) {
                *res_item = v_item.mul_add(*coef, *res_item);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subject_examples() {
        let e1 = Vector::from([1., 0., 0.]);
        let e2 = Vector::from([0., 1., 0.]);
        let e3 = Vector::from([0., 0., 1.]);
        let result = Vector::linear_combination(&[e1, e2, e3], &[10., -2., 0.5]);
        assert_eq!(result, Vector::from([10., -2., 0.5]));

        let v1 = Vector::from([1., 2., 3.]);
        let v2 = Vector::from([0., 10., -100.]);
        let result = Vector::linear_combination(&[v1, v2], &[10., -2.]);
        assert_eq!(result, Vector::from([10., 0., 230.]));
    }

    #[test]
    fn single_vector_with_coef_one_is_identity() {
        let v = Vector::from([1., -2., 3.]);
        let result = Vector::linear_combination(&[v.clone()], &[1.]);
        assert_eq!(result, v);
    }

    #[test]
    fn zero_coefs_give_zero_vector() {
        let u = [Vector::from([1., 2.]), Vector::from([3., 4.])];
        let result = Vector::linear_combination(&u, &[0., 0.]);
        assert_eq!(result, Vector::from([0., 0.]));
    }

    #[test]
    #[should_panic(expected = "Vectors of different size")]
    fn vectors_of_different_size_panic() {
        let u = [Vector::from([1., 2.]), Vector::from([1., 2., 3.])];
        Vector::linear_combination(&u, &[1., 1.]);
    }

    #[test]
    #[should_panic(expected = "Vectors of different size")]
    fn shorter_later_vector_panics() {
        let u = [Vector::from([1., 2., 3.]), Vector::from([1., 2.])];
        Vector::linear_combination(&u, &[1., 1.]);
    }

    #[test]
    #[should_panic(expected = "Inputs can't be empty (Vector array)")]
    fn empty_vector_array_panics() {
        Vector::<f32>::linear_combination(&[], &[]);
    }

    #[test]
    #[should_panic(expected = "Inputs can't be empty (coefficients array)")]
    fn empty_coefs_panic() {
        Vector::linear_combination(&[Vector::from([1.])], &[]);
    }

    #[test]
    #[should_panic(expected = "doesn't match the len of the coefficients array")]
    fn mismatched_lengths_panic() {
        let u = [Vector::from([1., 2.]), Vector::from([3., 4.])];
        Vector::linear_combination(&u, &[1.]);
    }
}
