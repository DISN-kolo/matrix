use matrix::Vector;

fn main() {
    let mut u = Vector::from([0., 0., 0.]);
    println!("Having the vector:");
    println!("{}", u);
    println!("Let's compute its taxicab, euclidean and supremum norms");
    println!("Result:");
    println!("{}, {}, {}", u.norm_1(), u.norm(), u.norm_inf());
    // 0.0, 0.0, 0.0
    println!();
    let mut u = Vector::from([1., 2., 3.]);
    println!("Having the vector:");
    println!("{}", u);
    println!("Let's compute its taxicab, euclidean and supremum norms");
    println!("Result:");
    println!("{}, {}, {}", u.norm_1(), u.norm(), u.norm_inf());
    // 6.0, 3.74165738, 3.0
    println!();
    let mut u = Vector::from([-1., -2.]);
    println!("Having the vector:");
    println!("{}", u);
    println!("Let's compute its taxicab, euclidean and supremum norms");
    println!("Result:");
    println!("{}, {}, {}", u.norm_1(), u.norm(), u.norm_inf());
    // 3.0, 2.236067977, 2.0
}
