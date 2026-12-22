use matrix::Vector;

fn main() {
    let u = Vector::from([1., 0.]);
    let v = Vector::from([1., 0.]);
    println!("Having the vectors:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's compute the cosine of the angle between them");
    println!("Result:");
    println!("{}", Vector::angle_cos(&u, &v));
    // 1.0
    println!();
    let u = Vector::from([1., 0.]);
    let v = Vector::from([0., 1.]);
    println!("Having the vectors:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's compute the cosine of the angle between them");
    println!("Result:");
    println!("{}", Vector::angle_cos(&u, &v));
    // 0.0
    println!();
    let u = Vector::from([-1., 1.]);
    let v = Vector::from([ 1., -1.]);
    println!("Having the vectors:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's compute the cosine of the angle between them");
    println!("Result:");
    println!("{}", Vector::angle_cos(&u, &v));
    // -1.0
    println!();
    let u = Vector::from([2., 1.]);
    let v = Vector::from([4., 2.]);
    println!("Having the vectors:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's compute the cosine of the angle between them");
    println!("Result:");
    println!("{}", Vector::angle_cos(&u, &v));
    // 1.0
    println!();
    let u = Vector::from([1., 2., 3.]);
    let v = Vector::from([4., 5., 6.]);
    println!("Having the vectors:\n1.");
    println!("{}", u);
    println!("2.");
    println!("{}", v);
    println!("Let's compute the cosine of the angle between them");
    println!("Result:");
    println!("{}", Vector::angle_cos(&u, &v));
    // 0.974631846
}
