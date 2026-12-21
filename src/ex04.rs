use crate::Scalar;
use crate::Vector;

impl<K: Scalar> Vector<K> {
    pub fn norm_1(&mut self) -> f32 {
        let mut result: f32 = 0.;
        for x in self.data.iter() {
            // XXX the abs should actually give the modulus for the complex numbers. if your code
            // f's up here, maybe you forgot to implement that.
            result += x.abs();
        }
        result
    }
    pub fn norm(&mut self) -> f32 {
        let mut result: f32 = 0.;
        for x in self.data.iter() {
            let xabs: f32 = x.abs();
            result = xabs.mul_add(xabs, result);
        }
        result.powf(0.5)
    }
    pub fn norm_inf(&mut self) -> f32 {
        let mut result: f32 = 0.;
        for x in self.data.iter() {
            result = result.max(x.abs());
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Relative tolerance: powf(0.5) is not guaranteed to match sqrt bit for bit
    fn assert_close(a: f32, b: f32) {
        let tolerance = 1e-6 * b.abs().max(1.);
        assert!((a - b).abs() <= tolerance, "{} is not close to {}", a, b);
    }

    #[test]
    fn subject_examples() {
        let mut u = Vector::from([0., 0., 0.]);
        assert_eq!(u.norm_1(), 0.);
        assert_eq!(u.norm(), 0.);
        assert_eq!(u.norm_inf(), 0.);

        let mut u = Vector::from([1., 2., 3.]);
        assert_eq!(u.norm_1(), 6.);
        assert_close(u.norm(), 3.74165738);
        assert_eq!(u.norm_inf(), 3.);

        let mut u = Vector::from([-1., -2.]);
        assert_eq!(u.norm_1(), 3.);
        assert_close(u.norm(), 2.236067977);
        assert_eq!(u.norm_inf(), 2.);
    }

    #[test]
    fn pythagorean_triple() {
        let mut u = Vector::from([3., 4.]);
        assert_close(u.norm(), 5.);
    }

    #[test]
    fn single_component_norms_all_equal_its_abs() {
        let mut u = Vector::from([-7.5]);
        assert_eq!(u.norm_1(), 7.5);
        assert_close(u.norm(), 7.5);
        assert_eq!(u.norm_inf(), 7.5);
    }

    #[test]
    fn norm_inf_compares_absolute_values() {
        // A signed max would pick 1 here
        let mut u = Vector::from([-5., 1.]);
        assert_eq!(u.norm_inf(), 5.);
    }

    #[test]
    fn negatives_match_positives() {
        let mut u = Vector::from([1., -2., 3., -4.]);
        let mut v = Vector::from([1., 2., 3., 4.]);
        assert_eq!(u.norm_1(), v.norm_1());
        assert_eq!(u.norm(), v.norm());
        assert_eq!(u.norm_inf(), v.norm_inf());
    }

    #[test]
    fn norms_are_ordered() {
        // inf <= euclidean <= taxicab holds for every vector
        let mut u = Vector::from([1.5, -2., 0.25, 3.]);
        let inf = u.norm_inf();
        let euclidean = u.norm();
        let taxicab = u.norm_1();
        assert!(inf <= euclidean, "{} > {}", inf, euclidean);
        assert!(euclidean <= taxicab, "{} > {}", euclidean, taxicab);
    }

    #[test]
    fn scaling_scales_norms_by_abs_of_factor() {
        let mut u = Vector::from([3., -4.]);
        u.scl(-2.);
        assert_eq!(u.norm_1(), 14.);
        assert_close(u.norm(), 10.);
        assert_eq!(u.norm_inf(), 8.);
    }

    #[test]
    fn f32_and_f64_vectors_agree() {
        let mut u = Vector::from([1.0_f32, -2.0, 3.0]);
        let mut v = Vector::from([1.0_f64, -2.0, 3.0]);
        assert_eq!(u.norm_1(), v.norm_1());
        assert_close(u.norm(), v.norm());
        assert_eq!(u.norm_inf(), v.norm_inf());
    }
}
