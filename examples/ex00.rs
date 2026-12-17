// Run with: cargo run --example ex00
// Each exercise gets a file like this, mirroring the subject's sample main.
use matrix::{Matrix, Vector};

fn main() {
    println!("# Vectors:\n");
    let mut u = Vector::from([2., 3.]);
    let v = Vector::from([5., 7.]);
    println!("Summing a\n{}\nand a\n{}\nThe result is:", u, v);
    u.add(&v);
    println!("{}", u);
    // [7.0]
    // [10.0]

    println!();
    let mut u = Vector::from([2., 3.]);
    let v = Vector::from([5., 7.]);
    println!("Subtracting\n{}\nfrom\n{}\nThe result is:", v, u);
    u.sub(&v);
    println!("{}", u);
    // [-3.0]
    // [-4.0]

    println!();
    let mut u = Vector::from([2., 3.]);
    let scale_factor = 2.;
    println!("Scaling\n{} by {}\nThe result is:", u, scale_factor);
    u.scl(scale_factor);
    println!("{}", u);
    // [4.0]
    // [6.0]

    println!("# Matrices:\n");
    let mut u = Matrix::from([
        [1., 2.],
        [3., 4.]
    ]);
    let v = Matrix::from([
        [7., 4.],
        [-2., 2.]
    ]);
    println!("Summing a\n{}\nand a\n{}\nThe result is:", u, v);
    u.add(&v);
    println!("{}", u);
    // [8.0, 1.0]
    // [6.0, 6.0]

    println!();
    let mut u = Matrix::from([
        [1., 2.],
        [3., 4.]
    ]);
    let v = Matrix::from([
        [7., 4.],
        [-2., 2.]
    ]);
    println!("Subtracting\n{}\nfrom\n{}\nThe result is:", v, u);
    u.sub(&v);
    println!("{}", u);
    // [-6.0, 5.0]
    // [-2.0, 2.0]

    println!();
    let mut u = Matrix::from([
        [1., 2.],
        [3., 4.]
    ]);
    let scale_factor = 2.;
    println!("Scaling\n{} by {}\nThe result is:", u, scale_factor);
    u.scl(scale_factor);
    println!("{}", u);
    // [2.0, 6.0]
    // [4.0, 8.0]
}
