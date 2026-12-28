use crate::Scalar;
use crate::Vector;

impl<K: Scalar> Vector<K> {
    pub fn angle_cos(u: &Vector<K>, v: &Vector<K>) -> f32 {
        let u_norm = u.clone().norm();
        let v_norm = v.clone().norm();
        assert_ne!(u_norm, 0., "Vector u can't be a zero vector");
        assert_ne!(v_norm, 0., "Vector v can't be a zero vector");
        u.dot(v.clone()).to_f32() / (u_norm * v_norm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: f32, b: f32) {
        let tolerance = 1e-6 * b.abs().max(1.);
        assert!((a - b).abs() <= tolerance, "{} is not close to {}", a, b);
    }

    #[test]
    fn subject_examples() {
        let u = Vector::from([1., 0.]);
        let v = Vector::from([1., 0.]);
        assert_close(Vector::angle_cos(&u, &v), 1.);

        let u = Vector::from([1., 0.]);
        let v = Vector::from([0., 1.]);
        assert_close(Vector::angle_cos(&u, &v), 0.);

        let u = Vector::from([-1., 1.]);
        let v = Vector::from([1., -1.]);
        assert_close(Vector::angle_cos(&u, &v), -1.);

        let u = Vector::from([2., 1.]);
        let v = Vector::from([4., 2.]);
        assert_close(Vector::angle_cos(&u, &v), 1.);

        let u = Vector::from([1., 2., 3.]);
        let v = Vector::from([4., 5., 6.]);
        assert_close(Vector::angle_cos(&u, &v), 0.974631846);
    }

    #[test]
    fn is_symmetric() {
        let u = Vector::from([1., -2., 3.]);
        let v = Vector::from([4., 5., -6.]);
        assert_close(Vector::angle_cos(&u, &v), Vector::angle_cos(&v, &u));
    }

    #[test]
    fn positive_scaling_keeps_the_angle() {
        let u = Vector::from([1., -2., 3.]);
        let v = Vector::from([4., 5., -6.]);
        let mut scaled = u.clone();
        scaled.scl(10.);
        assert_close(Vector::angle_cos(&scaled, &v), Vector::angle_cos(&u, &v));
    }

    #[test]
    #[should_panic(expected = "Vectors of different size")]
    fn size_mismatch_panics() {
        let u = Vector::from([1., 2.]);
        let v = Vector::from([1., 2., 3.]);
        Vector::angle_cos(&u, &v);
    }

    #[test]
    #[should_panic(expected = "Vector u can't be a zero vector")]
    fn first_zero_vector_panics() {
        let u = Vector::from([0., 0.]);
        let v = Vector::from([1., 2.]);
        Vector::angle_cos(&u, &v);
    }

    #[test]
    #[should_panic(expected = "Vector v can't be a zero vector")]
    fn second_zero_vector_panics() {
        let u = Vector::from([1., 2.]);
        let v = Vector::from([0., 0.]);
        Vector::angle_cos(&u, &v);
    }
}
