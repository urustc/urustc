//! The value of `S::Item<'a>` need not name `'a`, so an input of that type
//! does not choose the lifetime of the result. A second input `&'a ()` would.

trait Source {
    type Item<'a>;
    fn item<'a>(&self, text: &'a str) -> Self::Item<'a>;
}

fn twice<S, F>(source: &S, change: F)
where
    S: Source,
    F: for<'a> Fn(S::Item<'a>) -> S::Item<'a>,
{
    let text = String::from("text");
    change(change(source.item(&text)));
}

fn main() {}
