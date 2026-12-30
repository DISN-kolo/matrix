use matrix::Matrix;
use std::env;
use std::process;

// Prints one col per line, `{:?}` keeps the trailing `.0` of whole floats
fn print_col_major(m: &Matrix<f32>) {
    for col in m.as_slice().chunks(m.rows()) {
        let elements: Vec<String> = col.iter().map(|x| format!("{:?}", x)).collect();
        println!("{}", elements.join(", "));
    }
}

fn parse_arg(name: &str, arg: &str) -> f32 {
    match arg.parse() {
        Ok(value) => value,
        Err(error) => {
            eprintln!("Error: {} '{}': {}", name, arg, error);
            process::exit(1);
        }
    }
}

// Only the matrix goes to stdout, so it can be redirected to a file
fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let projection = match args.as_slice() {
        // Default values, so the example also runs without arguments
        [] => Matrix::projection(90_f32.to_radians(), 1., 0.1, 100.),
        [fov, ratio, near, far] => Matrix::projection(
            parse_arg("fov", fov),
            parse_arg("ratio", ratio),
            parse_arg("near", near),
            parse_arg("far", far),
        ),
        _ => {
            eprintln!("Usage: ex14 [<fov in radians> <ratio> <near> <far>]");
            process::exit(1);
        }
    };
    print_col_major(&projection);
}
