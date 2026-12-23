// A method that takes `&mut self` borrows the contents of an immutable box.

fn main() {
    let names = Box::new(vec!["a"]);
    names.push("b");
    println!("{names:?}");
}
