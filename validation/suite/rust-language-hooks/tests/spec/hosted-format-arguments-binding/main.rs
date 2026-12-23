//! A `let` keeps the values that its `format_args!` borrows.
use std::fmt::{Arguments, Display};

struct Sink(Vec<String>);

impl Sink {
    fn report(&mut self, first: impl FnOnce(&mut Sink), text: Arguments<'_>) {
        first(self);
        self.0.push(text.to_string());
    }
}

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn loud(name: &'static str) -> Loud {
    Loud(name)
}

fn unsupported(sink: &mut Sink, what: impl Display) {
    let message = format_args!("{what} is not supported, {} of {}", 1 + 1, String::from("3"));
    sink.report(|sink| sink.0.push(message.to_string()), format_args!("error: {message}"));
}

fn main() {
    let mut sink = Sink(Vec::new());
    unsupported(&mut sink, "this");
    println!("{:?}", sink.0);
    let text = format_args!("{} {}", loud("one").0, loud("two").0);
    println!("{text}");
}
