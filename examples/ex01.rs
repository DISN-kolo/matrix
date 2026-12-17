use matrix::Vector;

fn main() {
    let e1 = Vector::from([1., 0., 0.]);
    let e2 = Vector::from([0., 1., 0.]);
    let e3 = Vector::from([0., 0., 1.]);
    let v1 = Vector::from([1., 2., 3.]);
    let v2 = Vector::from([0., 10., -100.]);
    let lambda1 = [10., -2., 0.5];
    let lambda2 = [10., -2.];
    println!("Having the vectors:\n1.");
    println!("{}", e1);
    println!("2.");
    println!("{}", e2);
    println!("3.");
    println!("{}", e3);
    println!("Let's lincomb them with {:?}", lambda1);
    println!("Result:");
    println!("{}", Vector::linear_combination(
        &[e1, e2, e3],
        &lambda1
    ));
    // [10.]
    // [-2.]
    // [0.5]
    println!();
    println!("Having the vectors:\n1.");
    println!("{}", v1);
    println!("2.");
    println!("{}", v2);
    println!("Let's lincomb them with {:?}", lambda2);
    println!("Result:");
    println!("{}", Vector::linear_combination(
        &[v1, v2],
        &lambda2
    ));
    // [10.]
    // [0.]
    // [230.]
}
