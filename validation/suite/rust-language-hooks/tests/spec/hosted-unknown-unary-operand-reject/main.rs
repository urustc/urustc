//! What follows an operator does not tell the type of its operand.
fn main() {
    let total: i64 = -[1i64, 2].iter().sum();
    println!("{total}");
}
