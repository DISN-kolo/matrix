use crate::Matrix;

impl Matrix<f32>{
    pub fn projection(fov: f32, ratio: f32, near: f32, far: f32) -> Matrix<f32> {
        let t = 1. / (fov / 2.).tan();
        let a = far / (near - far);
        let b = far * near / (near - far);
        Matrix::<f32>::from([
                     [t / ratio, 0., 0., 0.,],
                     [0., t, 0., 0.,],
                     [0., 0., a, -1.,],
                     [0., 0., b, 0.,],])
    }
}
