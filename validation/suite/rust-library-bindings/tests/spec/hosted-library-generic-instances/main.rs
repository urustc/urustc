//! A generic function acts the same wherever its instance is compiled:
//! in this crate or in a library that already has the same one.
use shelf::{Label, Shelf, labels, total, widest};

const WIDEST: u32 = widest([3, 9, 4]);
static SHELF: Shelf<String> = Shelf::new("static");

fn main() {
    let mut own: Shelf<String> = Shelf::new("main");
    own.put("pen".to_owned());
    println!("{:?} {:?}", own.at(0), own.at(1));
    println!("{:?}", own.at(2));
    println!("line {}", clerk::miss(&own));

    println!("{WIDEST} {} {}", widest([5, 2, 7]), clerk::wide([1, 8, 6]));
    let run: fn([u32; 3]) -> u32 = widest;
    println!("{}", run([4, 4, 5]));

    println!("{} {}", total(&[1u8, 2, 3]), clerk::sum(&[100, 100]));
    for shelf in [clerk::boxed(), labels(own), labels(clerk::stock())] {
        println!("{}", shelf.label());
    }
    println!("{} {:?}", SHELF.label(), SHELF.at(0));
}
