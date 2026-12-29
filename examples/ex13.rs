use matrix::Matrix;

fn main() {
    let mut u = Matrix::from([
    [1., 0., 0.],
    [0., 1., 0.],
    [0., 0., 1.],
    ]);
    println!("{}", u.rank());
    // 3
    let mut u = Matrix::from([
    [ 1., 2., 0., 0.],
    [ 2., 4., 0., 0.],
    [-1., 2., 1., 1.],
    ]);
    let mut v = u.transpose();
    println!("{}", u.rank());
    println!("{}", v.rank());
    // 2
    let mut u = Matrix::from([
    [ 8., 5., -2.],
    [ 4., 7., 20.],
    [ 7., 6., 1.],
    [21., 18., 7.],
    ]);
    let mut v = u.transpose();
    println!("{}", u.rank());
    println!("{}", v.rank());
    // 3
}
