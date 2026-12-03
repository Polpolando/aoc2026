use std::fmt;
use std::ops::Range;
pub use gridview::GridView;
mod gridview;

pub struct Grid<T> {
    matrix: Vec<T>,
    pub size_x: usize,
    pub size_y: usize,
}

impl<T> Grid<T> {
    fn new(matrix: Vec<T>, size_x: usize, size_y: usize) -> Self {
        Self { matrix, size_x, size_y } 
    }
    /// Returns a zero-copy 2D rectangular view over `x_range` and `y_range`.
    pub fn slice(&self, x_range: Range<usize>, y_range: Range<usize>) -> Option<GridView<'_, T>> {
        if x_range.start > x_range.end
            || y_range.start > y_range.end
            || x_range.end > self.size_x
            || y_range.end > self.size_y
        {
            return None;
        }

        let size_x = x_range.len();
        let size_y = y_range.len();

        // Handle empty slice safely without out-of-bounds offset math
        if size_x == 0 || size_y == 0 {
            return Some(GridView::new (
                &[],
                self.size_x,
                size_x,
                size_y,
            ));
        }

        let offset = y_range.start * self.size_x + x_range.start;

        Some(GridView::new (
            &self.matrix[offset..],
            self.size_x,
            size_x,
            size_y,
        ))
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        if x < self.size_x && y < self.size_y {
            Some(&self.matrix[y * self.size_x + x])
        } else {
            None
        }
    }
}

impl Grid<char> {
        pub fn from_lines(lines: Vec<String>) -> Self {
        let (size_x, size_y) = Self::get_vstring_size(&lines).expect("Invalid input data");
        let matrix: Vec<char> = lines.join("").chars().collect();
        
        Self::new(matrix, size_x, size_y)
    }
    fn get_vstring_size(lines: &Vec<String>) -> Result<(usize, usize), InputError> {
        let size_x: usize = match lines.get(0) {
            Some(s) => s.len(),
            None => return Err(InputError::Empty),
        };
        let size_y: usize = lines.len();

        for line in &lines[1..] {
            if line.len() != size_x { return Err(InputError::InvalidSize); }
        }

        Ok((size_x, size_y))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum InputError {
    InvalidSize,
    Empty,
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InputError::InvalidSize => write!(f, "Invalid input size"),
            InputError::Empty => write!(f, "Input is empty"),
        }
    }
}

impl std::error::Error for InputError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_grid_from_valid_lines() {
        let lines = vec![
            String::from("abc"),
            String::from("def"),
        ];

        let grid = Grid::from_lines(lines);

        assert_eq!(grid.size_x, 3);
        assert_eq!(grid.size_y, 2);
        assert_eq!(grid.matrix, vec!['a', 'b', 'c', 'd', 'e', 'f']);
    }

    #[test]
    #[should_panic(expected = "Invalid input data: Empty")]
    fn panics_when_input_is_empty() {
        let lines: Vec<String> = vec![];
        Grid::from_lines(lines);
    }

    #[test]
    #[should_panic(expected = "Invalid input data: InvalidSize")]
    fn panics_when_second_line_is_one_char_too_large() {
        let lines = vec![
            String::from("abc"),
            String::from("abcd"), // 4 chars instead of 3
        ];
        Grid::from_lines(lines);
    }

    #[test]
    #[should_panic(expected = "Invalid input data: InvalidSize")]
    fn panics_when_second_line_is_one_char_too_small() {
        let lines = vec![
            String::from("abc"),
            String::from("ab"), // 2 chars instead of 3
        ];
        Grid::from_lines(lines);
    }

    #[test]
    #[should_panic(expected = "Invalid input data: InvalidSize")]
    fn panics_when_first_line_is_one_char_too_large() {
        let lines = vec![
            String::from("abcd"), // sets expected width to 4
            String::from("abc"),  // fails at 3
        ];
        Grid::from_lines(lines);
    }

    #[test]
    #[should_panic(expected = "Invalid input data: InvalidSize")]
    fn panics_when_first_line_is_one_char_too_small() {
        let lines = vec![
            String::from("ab"),  // sets expected width to 2
            String::from("abc"), // fails at 3
        ];
        Grid::from_lines(lines);
    }
}
