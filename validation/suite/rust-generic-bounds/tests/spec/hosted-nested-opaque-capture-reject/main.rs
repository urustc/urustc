//! The items of `names` are opaque and capture nothing, so they cannot be
//! borrows of the words.
fn names(words: &[String]) -> impl Iterator<Item = impl AsRef<str> + use<>> {
    words.iter()
}

fn main() {
    let words = ["one".to_string()];
    for name in names(&words) {
        println!("{}", name.as_ref());
    }
}
