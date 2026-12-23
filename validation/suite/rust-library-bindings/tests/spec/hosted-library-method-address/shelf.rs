//! Methods of a library, which every crate that uses them calls in the
//! library's own object.

pub struct Shelf {
    books: Vec<(u64, u8)>,
}

impl Shelf {
    /// An empty vector's pointer is its element's alignment, a constant
    /// that a constant function of core computes.
    #[inline(never)]
    pub fn empty() -> Shelf {
        Shelf { books: Vec::new() }
    }

    #[inline(never)]
    pub fn add(&mut self, book: u64) -> usize {
        self.books.push((book, 1));
        self.books.len()
    }
}
