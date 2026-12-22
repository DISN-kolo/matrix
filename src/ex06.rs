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
