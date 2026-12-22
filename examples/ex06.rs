use matrix::Vector;

fn main() {
    let u = Vector::from([0., 0., 1.]);
    let v = Vector::from([1., 0., 0.]);
    println!("Having the vectors:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's compute their cross product");
    println!("Result:");
    println!("{}", Vector::cross_product(&u, &v));
    // [0.]
    // [1.]
    // [0.]
    println!();
    let u = Vector::from([1., 2., 3.]);
    let v = Vector::from([4., 5., 6.]);
    println!("Having the vectors:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's compute their cross product");
    println!("Result:");
    println!("{}", Vector::cross_product(&u, &v));
    // [-3.]
    // [6.]
    // [-3.]
    println!();
    let u = Vector::from([4., 2., -3.]);
    let v = Vector::from([-2., -5., 16.]);
    println!("Having the vectors:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's compute their cross product");
    println!("Result:");
    println!("{}", Vector::cross_product(&u, &v));
    // [17.]
    // [-58.]
    // [-16.]
}
