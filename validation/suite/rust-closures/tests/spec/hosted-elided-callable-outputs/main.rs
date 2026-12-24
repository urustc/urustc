//! The output of a callable trait elides the one lifetime its inputs name.

type Label = Box<dyn Fn(&'static str, usize) -> &str>;

struct Fields<'t> {
    text: &'t str,
    next: Box<dyn Fn(&'t str) -> Option<&str>>,
}

impl<'t> Fields<'t> {
    /// The results borrow from the text, not from `self`.
    fn all(self) -> Vec<&'t str> {
        std::iter::successors(Some(self.text), |text| (self.next)(*text)).collect()
    }
}

fn shorten<'t, F: Fn(&'t str, usize) -> &str>(text: &'t str, cut: F) -> &'t str {
    cut(text, 4)
}

/// The lifetime of the binder around the function pointer counts too.
trait Apply<F> {
    fn apply(&self, function: F) -> usize;
}

impl<'a> Apply<fn(&'a str) -> &'a str> for String {
    fn apply(&self, function: fn(&'a str) -> &'a str) -> usize {
        function(" padded ").len()
    }
}

fn padded<T>(value: T) -> usize
where
    for<'a> T: Apply<fn(&'a str) -> &str>,
{
    value.apply(str::trim)
}

/// The callback's lifetimes are its own: the result borrows from `text`.
fn visit<'a>(text: &str, name: Box<dyn Fn() -> &'a str>) -> &str {
    println!("{}", name());
    text
}

fn main() {
    let label: Label = Box::new(|text, at| &text[at..]);
    let suffix: &'static str = label("prefix", 3);
    println!("{suffix}");

    let text = String::from("a,b,c");
    let fields = Fields {
        text: &text,
        next: Box::new(|text| text.split_once(',').map(|parts| parts.1)),
    };
    println!("{:?}", fields.all());
    println!("{}", shorten("lifetime", |text, end| &text[..end]));
    println!("{}", padded(String::new()));
    println!("{}", visit("text", Box::new(|| "name")));
}
