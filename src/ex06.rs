use crate::Scalar;
use crate::Vector;

impl<K: Scalar> Vector<K> {
    pub fn cross_product(u: &Vector<K>, v: &Vector<K>) -> Vector<K> {
        assert_eq!(u.size(), 3, "Vector u is not 3-dimensional");
        assert_eq!(v.size(), 3, "Vector v is not 3-dimensional");
        Vector::from([
            u.data[1].mul_add(v.data[2], -(u.data[2] * v.data[1])),
            u.data[2].mul_add(v.data[0], -(u.data[0] * v.data[2])),
            u.data[0].mul_add(v.data[1], -(u.data[1] * v.data[0])),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subject_examples() {
        let u = Vector::from([0., 0., 1.]);
        let v = Vector::from([1., 0., 0.]);
        assert_eq!(Vector::cross_product(&u, &v), Vector::from([0., 1., 0.]));

        let u = Vector::from([1., 2., 3.]);
        let v = Vector::from([4., 5., 6.]);
        assert_eq!(Vector::cross_product(&u, &v), Vector::from([-3., 6., -3.]));

        let u = Vector::from([4., 2., -3.]);
        let v = Vector::from([-2., -5., 16.]);
        assert_eq!(
            Vector::cross_product(&u, &v),
            Vector::from([17., -58., -16.])
        );
    }

    #[test]
    fn swapping_operands_flips_the_sign() {
        let u = Vector::from([1., 2., 3.]);
        let v = Vector::from([4., 5., 6.]);
        let mut swapped = Vector::cross_product(&v, &u);
        swapped.scl(-1.);
        assert_eq!(Vector::cross_product(&u, &v), swapped);
    }

    #[test]
    fn parallel_vectors_give_zero() {
        let u = Vector::from([1., 2., 3.]);
        let v = Vector::from([-2., -4., -6.]);
        assert_eq!(Vector::cross_product(&u, &v), Vector::from([0., 0., 0.]));
    }

    #[test]
    fn result_is_orthogonal_to_both() {
        let u = Vector::from([4., 2., -3.]);
        let v = Vector::from([-2., -5., 16.]);
        let result = Vector::cross_product(&u, &v);
        assert_eq!(result.dot(u), 0.);
        assert_eq!(result.dot(v), 0.);
    }

    #[test]
    #[should_panic(expected = "Vector u is not 3-dimensional")]
    fn first_not_3d_panics() {
        let u = Vector::from([1., 2.]);
        let v = Vector::from([1., 2., 3.]);
        Vector::cross_product(&u, &v);
    }

    #[test]
    #[should_panic(expected = "Vector v is not 3-dimensional")]
    fn second_not_3d_panics() {
        let u = Vector::from([1., 2., 3.]);
        let v = Vector::from([1., 2., 3., 4.]);
        Vector::cross_product(&u, &v);
    }
}
