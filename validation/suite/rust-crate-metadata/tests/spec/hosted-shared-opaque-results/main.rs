//! A client reaches functions with opaque results only through the generic
//! methods of their library.

use shelf::Shelf;

fn main() {
    let shelf = Shelf {
        places: [None, Some(3), Some(8), Some(5)],
    };
    println!("{}", shelf.total());
    println!("{}", shelf.count(|item| *item > 4));
    println!("{:?}", shelf.use_first(|place, text| (text, place)));
}
