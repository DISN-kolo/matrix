use crate::Scalar;

use std::fmt;
use std::ops::AddAssign;

// `K` is the scalar type (f32, f64, later a complex number for the bonus).
// derive gives us `{:?}` printing, `.clone()` and `==` for free.
#[derive(Debug, Clone, PartialEq)]
pub struct Vector<K> {
    pub(crate) data: Vec<K>,
}

impl<K> Vector<K> {
    pub fn size(&self) -> usize {
        self.data.len()
    }
}

// Enables `Vector::from([1., 2., 3.])`, the syntax the subject uses.
// `const N: usize` makes this work for arrays of any length.
impl<K, const N: usize> From<[K; N]> for Vector<K> {
    fn from(array: [K; N]) -> Self {
        assert_ne!(N, 0, "Vector can't be of 0 dimensions");
        Vector {
            data: Vec::from(array),
        }
    }
}

// Enables `println!("{}", v)`, printed as `[1, 2, 3]`.
impl<K: fmt::Display> fmt::Display for Vector<K> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let l = self.size();
        for (i, value) in self.data.iter().enumerate() {
            write!(f, "[ {} ]", value)?;
            if i != l - 1 {
                write!(f, "\n")?;
            }
        }
        Ok(())
    }
}

impl<K: Scalar> AddAssign<&Vector<K>> for Vector<K> {
    fn add_assign(&mut self, rhs: &Vector<K>) {
        self.add(rhs);
    }
}

// Unit tests live next to the code and only compile under `cargo test`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_array() {
        let v = Vector::from([1, 2, 3]);
        assert_eq!(v.size(), 3);
    }

    #[test]
    fn display() {
        let v = Vector::from([1, 2, 3]);
        assert_eq!(v.to_string(), "[ 1 ]\n[ 2 ]\n[ 3 ]");
    }

    #[test]
    fn add_assign_elementwise() {
        let mut u = Vector::from([1.0_f32, 2.0, 3.0]);
        let v = Vector::from([4.0_f32, 5.0, 6.0]);
        u += &v;
        assert_eq!(u, Vector::from([5.0, 7.0, 9.0]));
    }

    #[test]
    fn add_assign_f64() {
        let mut u = Vector::from([0.5_f64, -1.5]);
        let v = Vector::from([0.25_f64, 1.5]);
        u += &v;
        assert_eq!(u, Vector::from([0.75, 0.0]));
    }

    #[test]
    fn add_assign_leaves_rhs_untouched() {
        let mut u = Vector::from([1.0_f32, 2.0]);
        let v = Vector::from([3.0_f32, 4.0]);
        u += &v;
        assert_eq!(v, Vector::from([3.0, 4.0]));
    }

    #[test]
    fn add_assign_zero_is_identity() {
        let mut u = Vector::from([1.0_f32, -2.0, 3.0]);
        let zero = Vector::from([0.0_f32, 0.0, 0.0]);
        u += &zero;
        assert_eq!(u, Vector::from([1.0, -2.0, 3.0]));
    }

    #[test]
    fn add_assign_accumulates() {
        let mut acc = Vector::from([0.0_f32, 0.0]);
        let step = Vector::from([1.0_f32, -2.0]);
        for _ in 0..3 {
            acc += &step;
        }
        assert_eq!(acc, Vector::from([3.0, -6.0]));
    }

    #[test]
    fn add_assign_own_clone() {
        let mut u = Vector::from([1.0_f32, 2.0]);
        let copy = u.clone();
        u += &copy;
        assert_eq!(u, Vector::from([2.0, 4.0]));
    }

    #[test]
    #[should_panic(expected = "Vectors of different size")]
    fn add_assign_size_mismatch_panics() {
        let mut u = Vector::from([1.0_f32, 2.0]);
        let v = Vector::from([1.0_f32, 2.0, 3.0]);
        u += &v;
    }

    #[test]
    #[should_panic(expected = "Vector can't be of 0 dimensions")]
    fn from_empty_array_panics() {
        let _ = Vector::<f32>::from([]);
    }
}
