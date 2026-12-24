use shapes::Size;

fn main() {
    // A field may be added, with a default or not.
    let size = Size { width: 3, ..Size::default() };
    println!("{}", size.width);
}
