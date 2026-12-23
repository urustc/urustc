// The binding is immutable, so the box's contents are too.

fn main() {
    let pair = Box::new((1, [2, 3]));
    pair.1[0] = 4;
    println!("{pair:?}");
}
