use matrix::Matrix;

fn main() {
    let mut u = Matrix::from([[1., 0.], [0., 1.]]);
    println!("Having the matrix:");
    println!("{}", u);
    println!("Let's compute its transpose");
    println!("Result:");
    println!("{}", u.transpose());
    println!();
    let mut u = Matrix::from([[2., 4., -2.], [-5., 3., 3.], [0., 7., 4.]]);
    println!("Having the matrix:");
    println!("{}", u);
    println!("Let's compute its transpose");
    println!("Result:");
    println!("{}", u.transpose());
    println!();
    let mut u = Matrix::from([[-2., 1., 0.], [-8., -23., 6.], [4., 4., 4.], [5., 5., 5.]]);
    println!("Having the matrix:");
    println!("{}", u);
    println!("Let's compute its transpose");
    println!("Result:");
    println!("{}", u.transpose());
}
