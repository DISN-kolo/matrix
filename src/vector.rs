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
        assert_eq!(N, 0, "Vector can't be of 0 dimensions");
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
}
