use std::fmt;

// Stored as one flat Vec in col-major order: element (row, col) lives at
// index `col * rows + row`.
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix<K> {
    pub(crate) rows: usize,
    pub(crate) cols: usize,
    pub(crate) data: Vec<K>,
}

impl<K> Matrix<K> {
    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    // Raw elements in col-major order
    pub fn as_slice(&self) -> &[K] {
        &self.data
    }
}

// Enables `Matrix::from([[1., 3.], [2., 4.]])`, one inner array per col.
impl<K, const C: usize, const R: usize> From<[[K; R]; C]> for Matrix<K> {
    fn from(array: [[K; R]; C]) -> Self {
        assert_ne!(C, 0, "A side of a Matrix can't be 0 in length (cols)");
        assert_ne!(R, 0, "A side of a Matrix can't be 0 in length (rows)");
        let data: Vec<K> = array.into_iter().flatten().collect();
        Matrix {
            cols: C,
            rows: R,
            data,
        }
    }
}

// Prints one row per line
impl<K: fmt::Display> fmt::Display for Matrix<K> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in 0..self.rows {
            if row > 0 {
                writeln!(f)?;
            }
            write!(f, "[")?;
            for col in 0..self.cols {
                if col > 0 {
                    write!(f, ", ")?;
                }
                write!(f, "{}", self.data[col * self.rows + row])?;
            }
            write!(f, "]")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_nested_array() {
        let m = Matrix::from([[1, 2, 3], [4, 5, 6]]);
        assert_eq!(m.cols(), 2);
        assert_eq!(m.rows(), 3);
    }

    #[test]
    fn as_slice_is_col_major() {
        let m = Matrix::from([[1, 2, 3], [4, 5, 6]]);
        assert_eq!(m.as_slice(), &[1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn display() {
        let m = Matrix::from([[1, 2], [3, 4]]);
        assert_eq!(m.to_string(), "[1, 3]\n[2, 4]");
    }

    #[test]
    fn display_non_square() {
        // 2 cols of 3, so it prints as 3 rows of 2
        let m = Matrix::from([[1, 2, 3], [4, 5, 6]]);
        assert_eq!(m.to_string(), "[1, 4]\n[2, 5]\n[3, 6]");
    }

    #[test]
    #[should_panic(expected = "A side of a Matrix can't be 0 in length (cols)")]
    fn zero_cols_panics() {
        let array: [[f32; 2]; 0] = [];
        let _ = Matrix::from(array);
    }

    #[test]
    #[should_panic(expected = "A side of a Matrix can't be 0 in length (rows)")]
    fn zero_rows_panics() {
        let array: [[f32; 0]; 2] = [[], []];
        let _ = Matrix::from(array);
    }
}
