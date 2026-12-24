// `Copy` has the supertrait `Clone`, so a type can only be `Copy` when it
// is `Clone` too.
struct Marker(u8);

impl Copy for Marker {}

fn main() {
    let marker = Marker(3);
    println!("{}", marker.0);
}
