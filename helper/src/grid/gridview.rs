use crate::grid::Grid;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridView<'a, T> {
    data: &'a [T],
    stride: usize, // width of the original parent grid
    pub size_x: usize,
    pub size_y: usize,
}

impl<'a, T> GridView<'a, T> {
    pub fn new(data: &'a [T], stride: usize, size_x: usize, size_y: usize) -> Self {
        Self { data, stride, size_x, size_y }
    }
    /// Access an element relative to this view's top-left corner (0, 0).
    pub fn get(&self, x: usize, y: usize) -> Option<&'a T> {
        if x >= self.size_x || y >= self.size_y {
            return None;
        }
        self.data.get(y * self.stride + x)
    }

    /// Iterate over each row in the rectangular slice as a `&[T]`.
    pub fn rows(&self) -> impl Iterator<Item = &'a [T]> {
        (0..self.size_y).map(move |y| {
            let start = y * self.stride;
            &self.data[start..start + self.size_x]
        })
    }

    /// Convert the borrowed rectangular slice into a new owned `Grid<T>` if needed.
    pub fn to_owned_grid(&self) -> Grid<T>
    where
        T: Clone,
    {
        let mut matrix = Vec::with_capacity(self.size_x * self.size_y);
        for row in self.rows() {
            matrix.extend_from_slice(row);
        }
        Grid::new(matrix, self.size_x, self.size_y)
    }
}
