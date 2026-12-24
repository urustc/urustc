//! Two inputs name lifetimes, so the output has to say which one it borrows.

fn longest<'a>(pick: &dyn Fn(&'a str, &str) -> &str, text: &'a str) -> usize {
    pick(text, "other").len()
}

fn main() {
    println!("{}", longest(&|first, _| first, "text"));
}
