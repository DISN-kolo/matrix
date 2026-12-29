use matrix::Matrix;

fn print_rank(mut u: Matrix<f64>) {
    println!("Having the matrix:");
    println!("{}", u);
    println!("Let's compute its rank");
    println!("Result: {}", u.rank());
    let mut transposed = u.transpose();
    println!("Its transpose must have the same rank");
    println!("Result: {}", transposed.rank());
}

fn main() {
    let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
    print_rank(u);
    // 3
    println!();
    let u = Matrix::from([[1., 2., -1.], [2., 4., 2.], [0., 0., 1.], [0., 0., 1.]]);
    print_rank(u);
    // 2
    println!();
    let u = Matrix::from([[8., 4., 7., 21.], [5., 7., 6., 18.], [-2., 20., 1., 7.]]);
    print_rank(u);
    // 3
}
