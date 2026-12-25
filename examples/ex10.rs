use matrix::Matrix;

// input fixed to be column-major
fn main() {
    let mut u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
    println!("Having the matrix:");
    println!("{}", u);
    println!("Let's compute its reduced row echelon form");
    println!("Result:");
    println!("{}", u.row_echelon());
    // [1.0, 0.0, 0.0]
    // [0.0, 1.0, 0.0]
    // [0.0, 0.0, 1.0]
    println!();
    let mut u = Matrix::from([[1., 3.], [2., 4.]]);
    println!("Having the matrix:");
    println!("{}", u);
    println!("Let's compute its reduced row echelon form");
    println!("Result:");
    println!("{}", u.row_echelon());
    // [1.0, 0.0]
    // [0.0, 1.0]
    println!();
    let mut u = Matrix::from([[1., 2.], [2., 4.]]);
    println!("Having the matrix:");
    println!("{}", u);
    println!("Let's compute its reduced row echelon form");
    println!("Result:");
    println!("{}", u.row_echelon());
    // [1.0, 2.0]
    // [0.0, 0.0]
    println!();
    let mut u = Matrix::from([
        [8., 4., 8.],
        [5., 2.5, 5.],
        [-2., 20., 1.],
        [4., 4., 4.],
        [28., -4., 17.],
    ]);
    println!("Having the matrix:");
    println!("{}", u);
    println!("Let's compute its reduced row echelon form");
    println!("Result:");
    println!("{}", u.row_echelon());
    // [1.0, 0.625, 0.0, 0.0, -12.1666667]
    // [0.0, 0.0, 1.0, 0.0, -3.6666667]
    // [0.0, 0.0, 0.0, 1.0, 29.5]
}
