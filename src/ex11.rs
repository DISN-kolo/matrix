use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K>{
    fn calculate_the_rest(&mut self, positive: bool, starting_col: i32) -> K {
        let mut result = K::one();
        if positive == true {
            for i in 1..self.cols {
                // local_r should just be "i", always. I think
                let local_c = (i as i32 + starting_col).rem_euclid(self.cols as i32);
                println!("  let's go to coordinate c: {} r: {}", local_c, i);
                println!("    the value: {}", self.data[self.rows * local_c as usize + i]);
                result *= self.data[self.rows * local_c as usize + i];
            }
        }
        else {
            for i in 1..self.cols {
                let local_c = (starting_col - i as i32).rem_euclid(self.cols as i32);
                println!("  let's go to coordinate c: {} r: {}", local_c, i);
                println!("    the value: {}", self.data[self.rows * local_c as usize + i]);
                result *= self.data[self.rows * local_c as usize + i];
            }
        }
        result
    }
    pub fn determinant(&mut self) -> K {
        assert_eq!(self.rows, self.cols, "Matrix must be square");
        let mut result = K::zero();
        // positive diagonals first
        for c in 0..self.cols {
            println!("Time to calculate the positive diagonal {}", c);
            let the_rest_of_the_diagonal = self.calculate_the_rest(true, c as i32);
            println!("...while the first number in that mult is {}", self.data[self.rows * c]);
            println!("so the diagonal mult is: {}", self.data[self.rows * c] * the_rest_of_the_diagonal);
            result = self.data[self.rows * c].mul_add(the_rest_of_the_diagonal, result);
        }
        // then the negatives
        for c in 0..self.cols {
            println!("Time to calculate the negative diagonal {}", c);
            let the_rest_of_the_diagonal = self.calculate_the_rest(false, c as i32);
            println!("...while the first number in that mult is {}", self.data[self.rows * c]);
            println!("so the diagonal mult is: {}", self.data[self.rows * c] * -the_rest_of_the_diagonal);
            result = self.data[self.rows * c].mul_add(-the_rest_of_the_diagonal, result);
        }
        result
    }
}
