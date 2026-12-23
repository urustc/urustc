//! Placing an item in a section is unsafe, and edition 2024 asks to say so.
#[link_section = "placed"]
static VALUE: u32 = 1;

fn main() {
    println!("{VALUE}");
}
