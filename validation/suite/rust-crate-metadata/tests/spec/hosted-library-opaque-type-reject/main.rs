// The client knows the bounds of the result, not that it is a `u32`.
fn main() {
    let count: u32 = counts::count();
    println!("{count}");
}
