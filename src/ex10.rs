use crate::Matrix;
use crate::Scalar;

impl<K: Scalar> Matrix<K> {
    fn find_pivot(col: &[K], from: usize, totalrows: usize) -> Option<usize> {
        // XXX will it go and get cloned like a float?... or is it gonna be a yoink from the
        // slice.... who knows!
        let mut max_index = 0_usize;
        for r in from..totalrows {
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
        // XXX are THESE clones?
        let mut result = Matrix {
            rows: self.rows,
            cols: self.cols,
            data: self.data,
        };
        let mut rows_solved: usize = 0;
        for c in 0..result.cols {
            let mut curcol: &[K] = &result.data[(result.rows * c)..(result.rows * (c + 1))];
            let mut pivot_index_result = Self::find_pivot(curcol, rows_solved, result.rows);
            match pivot_index_result {
                Some(pivot_index) => {
                    // first make the pivot row be 1 at pivot
                    // XXX once again the quesiton of cloning the value arises, cuz in the next for
                    // we're literally changing the pivot value - is it saved as a separate clone
                    // here?
                    // or maybe it'd get dynamically updated when we start dividing? that'd suck,
                    // cuz we need to divide the whole row by it and not by it and then by 1 1 1 1
                    // all over
                    let mut pivot_value = curcol[pivot_index];
                    for col_for_rowwise in c..result.cols {
                        result.data[result.rows * col_for_rowwise + pivot_index + rows_solved] /= pivot_value;
                    }
                    // right, now go thru the rest of the rows. multiply the corresponding columns
                    // by this row's starting number and subtract.
                    for r in rows_solved..result.rows {
                        if r == pivot_index {
                            continue ;
                        }
                        // XXX see the previous warning comment
                        let mut rowhead = curcol[r];
                        for col_for_rowwise in c..result.cols {
                            result.data[result.rows * col_for_rowwise + r] -= rowhead * result.data[result.rows * col_for_rowwise + pivot_index];
                        }
                    }
                },
                None => {
                    println!("No pivot spotted");
                    continue ;
                }
            }
        }
        result
    }
}
