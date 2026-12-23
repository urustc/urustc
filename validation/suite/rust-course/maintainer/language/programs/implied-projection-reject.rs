// A projection the signature bounds is tested as a type, not by its parameter's lifetime
//# bin main
trait Source {
    type Item;
}
fn keep<X: Source>(value: &X::Item) {
    let _: Option<&'static X::Item> = None;
    let _ = value;
}
fn main() {}
//# error required type does not outlive its target
