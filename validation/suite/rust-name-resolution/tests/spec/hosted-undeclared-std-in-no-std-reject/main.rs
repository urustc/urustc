#![no_std]

mod declares {
    // This names `std` in this module only.
    extern crate std;

    pub fn show(value: usize) {
        std::println!("{value}");
    }
}

fn main() {
    declares::show(core::mem::size_of::<u32>());
    std::process::exit(0);
}
