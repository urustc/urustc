// Only the library may call the enum's private method.
use levels::Level;

fn main() {
    println!("{}", Level::High.doubled());
    println!("{}", Level::High.value());
}
