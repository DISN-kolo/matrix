use matrix::Matrix;
use matrix::Vector;

// input fixed to be column-major
fn main() {
    let mut u = Matrix::from([[1., 0.], [0., 1.]]);
    let v = Vector::from([4., 2.]);
    println!("Having the matrix:");
    println!("{}", u);
    println!("and the vector:");
    println!("{}", v);
    println!("Let's multiply them");
    println!("Result:");
    println!("{}", u.mul_vec(v));
    // [4.]
    // [2.]
    println!();
    let mut u = Matrix::from([[2., 0.], [0., 2.]]);
    let v = Vector::from([4., 2.]);
    println!("Having the matrix:");
    println!("{}", u);
    println!("and the vector:");
    println!("{}", v);
    println!("Let's multiply them");
    println!("Result:");
    println!("{}", u.mul_vec(v));
    // [8.]
    // [4.]
    println!();
    let mut u = Matrix::from([[2., -2.], [-2., 2.]]);
    let v = Vector::from([4., 2.]);
    println!("Having the matrix:");
    println!("{}", u);
    println!("and the vector:");
    println!("{}", v);
    println!("Let's multiply them");
    println!("Result:");
    println!("{}", u.mul_vec(v));
    // [4.]
    // [-4.]
    println!();
    let mut u = Matrix::from([[1., 0.], [0., 1.]]);
    let v = Matrix::from([[1., 0.], [0., 1.]]);
    println!("Having the matrices:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's multiply them");
    println!("Result:");
    println!("{}", u.mul_mat(v));
    // [1., 0.]
    // [0., 1.]
    println!();
    let mut u = Matrix::from([[1., 0.], [0., 1.]]);
    let v = Matrix::from([[2., 4.], [1., 2.]]);
    println!("Having the matrices:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's multiply them");
    println!("Result:");
    println!("{}", u.mul_mat(v));
    // [2., 1.]
    // [4., 2.]
    println!();
    let mut u = Matrix::from([[3., 6.], [-5., 8.]]);
    let v = Matrix::from([[2., 4.], [1., 2.]]);
    println!("Having the matrices:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's multiply them");
    println!("Result:");
    println!("{}", u.mul_mat(v));
    // [-14., -7.]
    // [44., 22.]
}
