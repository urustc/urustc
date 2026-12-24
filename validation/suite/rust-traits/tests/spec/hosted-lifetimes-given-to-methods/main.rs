//! A method call may give lifetimes to a method that also has a late-bound one,
//! such as that of `&self`. They go to the early-bound ones, as declared.

struct Shelf(&'static str);

trait Finder {
    // Named in the signature: `'long`, then `'short`.
    fn find<'short, 'long: 'short>(&self, first: &'long str, second: &'short str) -> &'short str;
}

impl Finder for Shelf {
    fn find<'short, 'long: 'short>(&self, first: &'long str, second: &'short str) -> &'short str {
        if first == self.0 { first } else { second }
    }
}

impl Shelf {
    fn pick<'short, 'long: 'short>(&self, first: &'long str, second: &'short str) -> &'short str {
        if second == self.0 { second } else { first }
    }

    // `'text` is late-bound, and so is the lifetime of `&self`.
    fn same<'text>(&self, text: &'text str) -> &'text str {
        text
    }
}

fn titles<'x>(shelf: &Shelf, title: &'x str) -> [&'x str; 6] {
    [
        shelf.find::<'x, 'static>("atlas", title),
        shelf.pick::<'x, 'static>("atlas", title),
        shelf.pick::<'_, 'static>("atlas", title),
        shelf.pick::<'x>("atlas", title),
        Shelf::pick::<'x, 'static>(shelf, "atlas", title),
        shelf.same::<'x>(title),
    ]
}

// `title` does not live for `'static`.
#[cfg(swapped_arguments)]
fn swapped<'x>(shelf: &Shelf, title: &'x str) -> &'x str {
    shelf.pick::<'static, 'x>("atlas", title)
}

// A path has to give every early-bound lifetime.
#[cfg(one_in_a_path)]
fn one<'x>(shelf: &Shelf, title: &'x str) -> &'x str {
    Shelf::pick::<'x>(shelf, "atlas", title)
}

fn main() {
    let title = String::from("poems");
    println!("{:?}", titles(&Shelf("poems"), &title));
    println!("{:?}", titles(&Shelf("atlas"), &title));
}
