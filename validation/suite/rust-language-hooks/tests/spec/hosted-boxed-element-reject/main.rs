// An index can be any element, so nothing records which one was moved out.

fn main() {
    let names = Box::new(["a".to_string(), "b".to_string()]);
    let at = std::env::args().count() % 2;
    let name: String = names[at];
    println!("{name}");
}
