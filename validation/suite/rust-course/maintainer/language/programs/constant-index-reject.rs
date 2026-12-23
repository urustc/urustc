// A constant's initializer cannot move out of an array index.
//# bin main
struct Width(usize);
const WIDTHS: [Width; 2] = [Width(4), Width(9)];
const FIRST: Width = WIDTHS[0];
fn main() {
    println!("{}", FIRST.0);
}
//# error cannot move a non-Copy value through an array index
