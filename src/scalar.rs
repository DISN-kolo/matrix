use std::fmt::{Debug, Display};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

// Everything the exercises need from a number type. The supertraits after
// the colon are required of any implementor, so `K: Scalar` implies them all.
// No PartialOrd ( < ) as prep for complex nums.
pub trait Scalar:
    Copy
    + PartialEq
    + Debug
    + Display
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
    + DivAssign
{
    fn zero() -> Self;
    fn one() -> Self;
    fn mul_add(self, a: Self, b: Self) -> Self;
    fn abs(self) -> f32;
    fn to_f32(self) -> f32;
    fn pow(self, a: Self) -> Self;
    fn eps() -> f32;
}

impl Scalar for f32 {
    fn zero() -> Self {
        0.0
    }

    fn one() -> Self {
        1.0
    }

    fn mul_add(self, a: Self, b: Self) -> Self {
        f32::mul_add(self, a, b)
    }

    fn abs(self) -> f32 {
        if self < 0. {
            return -self;
        }
        self
    }

    fn to_f32(self) -> f32 {
        self
    }

    fn pow(self, a: Self) -> Self {
        f32::powf(self, a)
    }

    fn eps() -> f32 {
        f32::EPSILON
    }
}

impl Scalar for f64 {
    fn zero() -> Self {
        0.0
    }

    fn one() -> Self {
        1.0
    }

    fn mul_add(self, a: Self, b: Self) -> Self {
        f64::mul_add(self, a, b)
    }

    // this is happening because of the subject's signature having a f32
    fn abs(self) -> f32 {
        if self < 0. {
            return (-self) as f32;
        }
        self as f32
    }

    fn to_f32(self) -> f32 {
        self as f32
    }

    fn pow(self, a: Self) -> Self {
        f64::powf(self, a)
    }

    fn eps() -> f32 {
        f64::EPSILON as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A generic function only sees what the Scalar bound promises
    fn dot3<K: Scalar>(u: [K; 3], v: [K; 3]) -> K {
        let mut acc = K::zero();
        for i in 0..3 {
            acc = u[i].mul_add(v[i], acc);
        }
        acc
    }

    #[test]
    fn identities() {
        assert_eq!(f32::zero(), 0.0);
        assert_eq!(f64::one(), 1.0);
    }

    #[test]
    fn mul_add_matches_plain_math() {
        assert_eq!(2.0_f32.mul_add(3.0, 1.0), 7.0);
        assert_eq!(dot3([1.0_f64, 2.0, 3.0], [4.0, 5.0, 6.0]), 32.0);
    }

    // Called through the trait: on a concrete float, `.abs()` would pick
    // the inherent f32::abs / f64::abs instead
    #[test]
    fn abs_f32() {
        assert_eq!(Scalar::abs(-2.5_f32), 2.5);
        assert_eq!(Scalar::abs(2.5_f32), 2.5);
        assert_eq!(Scalar::abs(0.0_f32), 0.0);
        assert_eq!(Scalar::abs(-0.0_f32), 0.0);
    }

    #[test]
    fn abs_f64_returns_f32() {
        let result: f32 = Scalar::abs(-1.5_f64);
        assert_eq!(result, 1.5);
        assert_eq!(Scalar::abs(1.5_f64), 1.5);
    }

    #[test]
    fn abs_f64_beyond_f32_range_is_infinite() {
        assert_eq!(Scalar::abs(-1e300_f64), f32::INFINITY);
    }

    #[test]
    fn pow() {
        assert_eq!(Scalar::pow(2.0_f32, 3.0), 8.0);
        assert_eq!(Scalar::pow(9.0_f64, 0.5), 3.0);
        assert_eq!(Scalar::pow(5.0_f32, 0.0), 1.0);
    }

    #[test]
    fn to_f32() {
        assert_eq!(1.5_f32.to_f32(), 1.5);
        assert_eq!((-0.1_f64).to_f32(), -0.1_f32);
    }

    #[test]
    fn eps_matches_the_type() {
        assert_eq!(f32::eps(), f32::EPSILON);
        assert_eq!(f64::eps(), f64::EPSILON as f32);
    }
}
