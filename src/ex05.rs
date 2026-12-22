use crate::Scalar;
use crate::Vector;

impl<K: Scalar> Vector<K> {
    pub fn angle_cos(u: &Vector<K>, v: &Vector<K>) -> f32 {
        u.dot(v.clone()).to_f32() / (u.clone().norm() * v.clone().norm())
    }
}
