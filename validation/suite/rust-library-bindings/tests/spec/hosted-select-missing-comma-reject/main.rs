//! A call does not end in a block, so a comma must separate it from the next
//! branch.
fn twice(value: u32) -> u32 {
    value * 2
}

fn main() {
    let value = cfg_select! {
        any() => twice(1)
        _ => twice(2)
    };
    println!("{value}");
}
