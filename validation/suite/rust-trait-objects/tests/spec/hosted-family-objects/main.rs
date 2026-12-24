//! An object whose trait takes an associated type of the object's own
//! lifetime: each call may give a view of another text.

trait Source {
    type View<'a>;
    fn view<'a>(&self, text: &'a str) -> Self::View<'a>;
}

struct Words;

impl Source for Words {
    type View<'a> = Vec<&'a str>;
    fn view<'a>(&self, text: &'a str) -> Vec<&'a str> {
        text.split(' ').collect()
    }
}

struct Size;

impl Source for Size {
    type View<'a> = usize;
    fn view<'a>(&self, text: &'a str) -> usize {
        text.len()
    }
}

trait Sink<V> {
    fn take(&self, view: V) -> usize;
}

struct Longest;

impl<'a> Sink<Vec<&'a str>> for Longest {
    fn take(&self, view: Vec<&'a str>) -> usize {
        view.iter().map(|word| word.len()).max().unwrap_or(0)
    }
}

struct Double;

impl Sink<usize> for Double {
    fn take(&self, view: usize) -> usize {
        2 * view
    }
}

type AnySink<S> = dyn for<'a> Sink<<S as Source>::View<'a>>;

/// The text of each call lives no longer than the call.
fn feed<S: Source>(source: &S, sink: Box<AnySink<S>>) -> usize {
    let mut total = 0;
    for count in 1..4 {
        let text = "one three ".repeat(count);
        total += sink.take(source.view(&text));
    }
    total
}

fn measure<S: Source + 'static>(source: &S, sink: &AnySink<S>, text: &str) -> usize {
    let local: &AnySink<S> = sink;
    local.take(source.view(text))
}

/// Gives another generic function its own object.
fn both<S: Source + 'static>(source: &S, sink: Box<AnySink<S>>, text: &str) -> usize {
    let first = measure(source, &*sink, text);
    first * 100 + feed(source, sink)
}

fn main() {
    println!("{}", both(&Words, Box::new(Longest), "a quick test"));
    println!("{}", both(&Size, Box::new(Double), "a quick test"));
}
