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
