use matrix::Matrix;

fn print_inverse(mut u: Matrix<f64>) {
    println!("Having the matrix:");
    println!("{}", u);
    println!("Let's compute its inverse");
    println!("Result:");
    match u.inverse() {
        Ok(inverse) => {
            println!("{}", inverse);
        }
        Err(message) => {
            println!("Error: {}", message);
        }
    }
}

fn main() {
    let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
    print_inverse(u);
    // [1.0, 0.0, 0.0]
    // [0.0, 1.0, 0.0]
    // [0.0, 0.0, 1.0]
    println!();
    let u = Matrix::from([[2., 0., 0.], [0., 2., 0.], [0., 0., 2.]]);
    print_inverse(u);
    // [0.5, 0.0, 0.0]
    // [0.0, 0.5, 0.0]
    // [0.0, 0.0, 0.5]
    println!();
    let u = Matrix::from([[8., 4., 7.], [5., 7., 6.], [-2., 20., 1.]]);
    print_inverse(u);
    // [0.649425287, 0.097701149, -0.655172414]
    // [-0.781609195, -0.126436782, 0.965517241]
    // [0.143678161, 0.074712644, -0.206896552]
    println!();
    let u = Matrix::from([[0., 2.], [4., 0.]]);
    print_inverse(u);
    // [0.0, 0.5]
    // [0.25, 0.0]
    println!();
    let u = Matrix::from([[1., 4., 7.], [2., 5., 8.], [3., 6., 9.]]);
    print_inverse(u);
    // Error: Matrix is singular
    println!();
    let u = Matrix::from([[1., 2., 3.], [4., 5., 6.]]);
    print_inverse(u);
    // Error: Matrix must be square
}
