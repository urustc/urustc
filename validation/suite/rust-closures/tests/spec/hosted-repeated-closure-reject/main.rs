//! A closure that owns a `String` is not `Copy`, so an array cannot repeat
//! it.

fn main() {
    let word = String::from("four");
    let length = move || word.len();
    let cells = [length; 2];
    println!("{}", cells[1]());
}
