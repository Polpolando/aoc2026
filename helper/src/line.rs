#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub a: (usize, usize),
    pub b: (usize, usize),
}

impl Line {
    /// Returns endpoints in a canonical sorted order so (a, b) == (b, a).
    fn normalized(&self) -> ((usize, usize), (usize, usize)) {
        if self.a <= self.b {
            (self.a, self.b)
        } else {
            (self.b, self.a)
        }
    }
}

impl PartialEq for Line {
    fn eq(&self, other: &Self) -> bool {
        self.normalized() == other.normalized()
    }
}

impl Eq for Line {}
