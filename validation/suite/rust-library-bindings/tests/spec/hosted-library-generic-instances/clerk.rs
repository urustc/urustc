//! Instantiates the shelf's functions for its own use.
use shelf::{Label, Shelf, labels, total, widest};

pub fn stock() -> Shelf<String> {
    let mut shelf = Shelf::new("clerk");
    shelf.put("ink".to_owned()).put("nib".to_owned());
    shelf
}

pub fn miss(shelf: &Shelf<String>) -> u32 {
    *shelf.at(9).unwrap_err_line()
}

trait Line {
    fn unwrap_err_line(&self) -> &u32;
}

impl<T> Line for Result<&T, u32> {
    fn unwrap_err_line(&self) -> &u32 {
        self.as_ref().err().expect("nothing there")
    }
}

pub fn wide(widths: [u32; 3]) -> u32 {
    widest(widths)
}

pub fn sum(bytes: &[u8]) -> u8 {
    total(bytes)
}

pub fn boxed() -> Box<dyn Label> {
    labels(stock())
}
