use crate::Matrix;
use std::f32::consts::PI;

impl Matrix<f32> {
    pub fn projection(fov: f32, ratio: f32, near: f32, far: f32) -> Matrix<f32> {
        assert!(fov > 0. && fov < PI, "fov must be between 0 and PI radians");
        assert!(ratio > 0., "ratio must be greater than 0");
        assert!(near > 0., "near must be greater than 0");
        assert!(near < far, "near must be less than far");
        let t = 1. / (fov / 2.).tan();
        let a = far / (near - far);
        let b = far * near / (near - far);
        Matrix::<f32>::from([
            [t / ratio, 0., 0., 0.],
            [0., t, 0., 0.],
            [0., 0., a, -1.],
            [0., 0., b, 0.],
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Vector;

    const FOV: f32 = 1.2;
    const RATIO: f32 = 1.5;
    const NEAR: f32 = 0.5;
    const FAR: f32 = 50.;

    fn assert_close(a: f32, b: f32) {
        assert!((a - b).abs() <= 1e-5, "{} is not close to {}", a, b);
    }

    // Projects a view space point and applies the perspective divide by w
    fn project(x: f32, y: f32, z: f32) -> [f32; 3] {
        let mut projection = Matrix::projection(FOV, RATIO, NEAR, FAR);
        let clip = projection.mul_vec(Vector::from([x, y, z, 1.]));
        let w = clip.data[3];
        [clip.data[0] / w, clip.data[1] / w, clip.data[2] / w]
    }

    #[test]
    fn known_values() {
        let projection = Matrix::projection(std::f32::consts::FRAC_PI_2, 2., 1., 3.);
        let expected = Matrix::from([
            [0.5, 0., 0., 0.],
            [0., 1., 0., 0.],
            [0., 0., -1.5, -1.],
            [0., 0., -1.5, 0.],
        ]);
        assert_eq!(projection.rows, 4);
        assert_eq!(projection.cols, 4);
        for i in 0..expected.data.len() {
            assert_close(projection.data[i], expected.data[i]);
        }
    }

    // The camera looks towards -z
    #[test]
    fn depth_goes_from_zero_to_one() {
        assert_close(project(0., 0., -NEAR)[2], 0.);
        assert_close(project(0., 0., -FAR)[2], 1.);
    }

    #[test]
    fn frustum_edges_land_on_one() {
        for distance in [NEAR, FAR] {
            let top = distance * (FOV / 2.).tan();
            let right = RATIO * top;

            let corner = project(right, top, -distance);
            assert_close(corner[0], 1.);
            assert_close(corner[1], 1.);

            let opposite_corner = project(-right, -top, -distance);
            assert_close(opposite_corner[0], -1.);
            assert_close(opposite_corner[1], -1.);
        }
    }

    #[test]
    #[should_panic(expected = "fov must be between 0 and PI radians")]
    fn zero_fov_panics() {
        let _ = Matrix::projection(0., RATIO, NEAR, FAR);
    }

    #[test]
    #[should_panic(expected = "fov must be between 0 and PI radians")]
    fn fov_of_pi_panics() {
        let _ = Matrix::projection(PI, RATIO, NEAR, FAR);
    }

    #[test]
    #[should_panic(expected = "ratio must be greater than 0")]
    fn zero_ratio_panics() {
        let _ = Matrix::projection(FOV, 0., NEAR, FAR);
    }

    #[test]
    #[should_panic(expected = "near must be greater than 0")]
    fn zero_near_panics() {
        let _ = Matrix::projection(FOV, RATIO, 0., FAR);
    }

    #[test]
    #[should_panic(expected = "near must be less than far")]
    fn near_equal_to_far_panics() {
        let _ = Matrix::projection(FOV, RATIO, NEAR, NEAR);
    }

    #[test]
    #[should_panic(expected = "fov must be between 0 and PI radians")]
    fn nan_fov_panics() {
        let _ = Matrix::projection(f32::NAN, RATIO, NEAR, FAR);
    }
}
