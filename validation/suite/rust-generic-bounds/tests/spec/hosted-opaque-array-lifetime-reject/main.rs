//! The bound of an opaque element holds for its hidden type.

use std::fmt::Debug;

fn kept(text: &str) -> [impl Debug + 'static; 1] {
    [text]
}

fn main() {
    let element = {
        let text = String::from("dropped");
        kept(&text)
    };
    println!("{element:?}");
}
