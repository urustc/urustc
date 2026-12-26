/// The sizes are known when a function is compiled for its types.
fn sum(values: [u16; 3]) -> u32 {
    let wide: u32 = unsafe { std::mem::transmute(values) };
    wide
}

fn main() {
    println!("{}", sum([1, 2, 3]));
}
