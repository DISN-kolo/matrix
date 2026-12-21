use matrix::Vector;

fn main() {
    let u = Vector::from([0., 0.]);
    let v = Vector::from([1., 1.]);
    println!("Having the vectors:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's compute their dot product");
    println!("Result:");
    println!("{}", u.dot(v));
    // 0.0
    println!();
    let u = Vector::from([1., 1.]);
    let v = Vector::from([1., 1.]);
    println!("Having the vectors:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's compute their dot product");
    println!("Result:");
    println!("{}", u.dot(v));
    // 2.0
    println!();
    let u = Vector::from([-1., 6.]);
    let v = Vector::from([3., 2.]);
    println!("Having the vectors:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's compute their dot product");
    println!("Result:");
    println!("{}", u.dot(v));
    // 9.0
}
