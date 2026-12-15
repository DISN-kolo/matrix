// Run with: cargo run --example ex00
// Each exercise gets a file like this, mirroring the subject's sample main.
use matrix::{Matrix, Vector};

fn main() {
    let u = Vector::from([2., 3.]);
    let m = Matrix::from([[1., 2.], [3., 4.]]);
    println!("{}", u);
    println!("{}", m);
}
