// A value only a condition gives disagrees as its projection.
//# bin main
fn sum(items: impl Iterator<Item = u8>) -> u8 { items.sum() }
fn main() {
    println!("{}", sum((0..5).map(|n| n == 1)));
}
//# error associated type requires an unambiguous validated implementation
