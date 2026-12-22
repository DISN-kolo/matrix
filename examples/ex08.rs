use matrix::Matrix;

// input fixed to be column-major
fn main() {
    let mut u = Matrix::from([[1., 0.], [0., 1.]]);
    println!("Having the matrix:");
    println!("{}", u);
    println!("Let's compute its trace");
    println!("Result:");
    println!("{}", u.trace());
    // 2.0
    println!();
    let mut u = Matrix::from([[2., 4., -2.], [-5., 3., 3.], [0., 7., 4.]]);
    println!("Having the matrix:");
    println!("{}", u);
    println!("Let's compute its trace");
    println!("Result:");
    println!("{}", u.trace());
    // 9.0
    println!();
    let mut u = Matrix::from([[-2., 1., 0.], [-8., -23., 6.], [4., 4., 4.]]);
    println!("Having the matrix:");
    println!("{}", u);
    println!("Let's compute its trace");
    println!("Result:");
    println!("{}", u.trace());
    // -21.0
}
