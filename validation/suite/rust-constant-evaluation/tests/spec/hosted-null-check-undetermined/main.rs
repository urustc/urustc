//! No constant can say whether an address outside its allocation is null.
static WORD: u32 = 1;
const NULL: bool = (&raw const WORD).wrapping_sub(1).is_null();

fn main() {
    println!("{NULL}");
}
