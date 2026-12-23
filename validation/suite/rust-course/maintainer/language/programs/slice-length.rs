// A slice's length in type-level constants, through a library's constants.
//# lib l
pub const NAMES: &[&str] = &["a", "b", "c"];
pub const fn width(names: &[&str]) -> usize { let mut n = 0; let mut i = 0; while i < names.len() { n += names[i].len(); i += 1; } n }
//# bin main
const COUNT: usize = l::NAMES.len();
fn main() {
    let filled = [1u8; l::NAMES.len()];
    let text = [0u8; l::width(l::NAMES)];
    println!("{} {} {} {}", COUNT, filled.len(), text.len(), [2u16; COUNT].iter().sum::<u16>());
}
//# output
3 3 3 6
