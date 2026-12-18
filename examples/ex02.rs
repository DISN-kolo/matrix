use matrix::Matrix;
use matrix::Vector;
use matrix::lerp;

fn main() {
    let u = 0.;
    let v = 1.;
    let t = 0.;
    println!("Having the scalars: {}, {}", u, v);
    println!("Let's lerp them with t = {}", t);
    println!("Result:");
    println!("{}", lerp(u, v, t));
    // 0
    println!();
    let t = 1.;
    println!("Having the scalars: {}, {}", u, v);
    println!("Let's lerp them with t = {}", t);
    println!("Result:");
    println!("{}", lerp(u, v, t));
    // 1
    println!();
    let t = 0.5;
    println!("Having the scalars: {}, {}", u, v);
    println!("Let's lerp them with t = {}", t);
    println!("Result:");
    println!("{}", lerp(u, v, t));
    // 0.5
    println!();
    let u = 21.;
    let v = 42.;
    let t = 0.3;
    println!("Having the scalars: {}, {}", u, v);
    println!("Let's lerp them with t = {}", t);
    println!("Result:");
    println!("{}", lerp(u, v, t));
    // 27.3
    println!();
    let u = Vector::from([2., 1.]);
    let v = Vector::from([4., 2.]);
    let t = 0.3;
    println!("Having the vectors:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's lerp them with t = {}", t);
    println!("Result:");
    println!("{}", lerp(u, v, t));
    // [ 2.6 ]
    // [ 1.3 ]
    println!();
    let u = Matrix::from([[2., 1.], [3., 4.]]);
    let v = Matrix::from([[20., 10.], [30., 40.]]);
    let t = 0.5;
    println!("Having the matrices:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's lerp them with t = {}", t);
    println!("Result:");
    println!("{}", lerp(u, v, t));
    // [11, 16.5]
    // [5.5, 22]
}
