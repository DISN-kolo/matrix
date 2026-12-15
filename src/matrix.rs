use std::fmt;

// Stored as one flat Vec in row-major order: element (row, col) lives at
// index `row * cols + col`. One allocation instead of a Vec per row.
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix<K> {
    rows: usize,
    cols: usize,
    data: Vec<K>,
}

impl<K> Matrix<K> {
    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }
}

// Enables `Matrix::from([[1., 2.], [3., 4.]])`, one inner array per row.
impl<K, const R: usize, const C: usize> From<[[K; C]; R]> for Matrix<K> {
    fn from(array: [[K; C]; R]) -> Self {
        let data: Vec<K> = array.into_iter().flatten().collect();
        Matrix {
            rows: R,
            cols: C,
            data,
        }
    }
}

// Prints one row per line:
// [1, 2]
// [3, 4]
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
                write!(f, "{}", self.data[row * self.cols + col])?;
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
        assert_eq!(m.rows(), 2);
        assert_eq!(m.cols(), 3);
    }

    #[test]
    fn display() {
        let m = Matrix::from([[1, 2], [3, 4]]);
        assert_eq!(m.to_string(), "[1, 2]\n[3, 4]");
    }
}
