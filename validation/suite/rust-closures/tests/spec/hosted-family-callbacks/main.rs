//! Stored callbacks that take an associated type of their call's lifetime.

trait Event {
    type Data<'a>;
    fn data<'a>(&self, line: &'a str) -> Self::Data<'a>;
}

struct Measured;

impl Event for Measured {
    type Data<'a> = (&'a str, usize);
    fn data<'a>(&self, line: &'a str) -> (&'a str, usize) {
        (line, line.len())
    }
}

/// An event whose data also holds a borrow that outlives the call.
struct Tagged<'t>(&'t str);

impl<'t> Event for Tagged<'t> {
    type Data<'a> = (&'a str, &'t str);
    fn data<'a>(&self, line: &'a str) -> (&'a str, &'t str) {
        (line, self.0)
    }
}

type Callback<E> = Box<dyn Fn(<E as Event>::Data<'_>) -> usize>;

struct Callbacks<E: Event>(E, Vec<Callback<E>>);

impl<E: Event> Callbacks<E> {
    fn on(mut self, callback: Callback<E>) -> Self {
        self.1.push(callback);
        self
    }

    fn send(&self, line: &str) -> usize {
        let calls = self.1.iter().map(|callback| callback(self.0.data(line)));
        calls.sum()
    }
}

/// Hands its callback to another generic function.
fn only<E: Event>(event: E, callback: Callback<E>) -> Callbacks<E> {
    let kept: Callback<E> = callback;
    Callbacks(event, Vec::new()).on(kept)
}

fn first_word((line, _): (&str, usize)) -> usize {
    line.split(' ').next().map_or(0, str::len)
}

fn run<E: Event>(event: &E, callback: Box<dyn Fn(E::Data<'_>) + '_>) {
    let line = String::from("short lived");
    callback(event.data(&line));
}

fn main() {
    let callbacks = only(Measured, Box::new(|data| data.1))
        .on(Box::new(|(line, size): (&str, usize)| line.len() + 10 * size))
        .on(Box::new(first_word));
    for count in 1..3 {
        let line = "red green ".repeat(count);
        println!("{}", callbacks.send(&line));
    }

    let name = String::from("name");
    let last = std::cell::Cell::new("none");
    run(&Tagged(&name), Box::new(|(_, tag)| last.set(tag)));
    println!("{}", last.get());
}
