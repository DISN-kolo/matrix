use matrix::Matrix;

fn main() {
    /*
    let mut u = Matrix::from([
    [ 1., -1.],
    [-1., 1.],
    ]);
    println!("{}", u.determinant());
    // 0.0
    let mut u = Matrix::from([
    [2., 0., 0.],
    [0., 2., 0.],
    [0., 0., 2.],
    ]);
    println!("{}", u.determinant());
    // 8.0
    let mut u = Matrix::from([
    [8., 4., 7.],
    [5., 7., 6.],
    [-2., 20., 1.],
    ]);
    println!("{}", u.determinant());
    // -174.0
    */
    let mut u = Matrix::from([
    [ 8., 4., 8., 28.],
    [ 5., 2.5, 5., -4.],
    [ -2., 20., 1., 17.],
    [4., 4., 4., 1.],
    ]);
    println!("{}", u);
    println!("{}", u.determinant());
    // 1032
}
