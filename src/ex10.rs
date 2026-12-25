use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    fn find_pivot(col &[K], from: usize) -> Option<usize> {
        // XXX will it go and get cloned like a float?... or is it gonna be a yoink from the
        // slice.... who knows!
        let mut max_index = 0_usize;
        for r in from..self.rows {
            if col[r] == K::zero() {
                continue ;
            }
            if col[r] > col[max_index] {
                max_index = r;
            }
        }
        // XXX I don't know if we have any comparison ability or we have to implement it or
        // how it'd play out with ~0 stuff for floats
        // Like the idea is it's probably fucked up to divide by 0.000003 if you get to a second
        // column which is all zeroes from the previous operations and one number is like whoops
        if col[max_index] == K::zero() {
            return None;
        }
        return Some(max_index);
    }
    pub fn row_echelon(&mut self) -> Matrix<K> {
        let mut rows_solved: usize = 0;
        for c in 0..self.cols {
            let mut curclor: &[K] = self.data[(self.rows * c)..(self.rows * (c + 1))];
            let mut pivot_index_result = find_pivot(curclor, rows_solved);
            match pivot_index_result {
                Some(pivot_index) => {
                    // TODO divide by itself in a for loop from solved to fin (w/o pivot index)
                },
                None => {
                    println!("No pivot spotted");
                }
            }
            // TODO stopped here. use find pivot to find the pivot from the rows_solved row!
        }
    }
}
