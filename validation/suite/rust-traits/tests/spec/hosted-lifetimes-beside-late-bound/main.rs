//! `late_bound_lifetime_arguments` warns about lifetime arguments for a
//! function that also has a late-bound lifetime, such as that of `&self`.

#![deny(late_bound_lifetime_arguments)]
#![deny(unfulfilled_lint_expectations)]

struct Shelf(&'static str);

impl Shelf {
    fn pick<'text>(&self, text: &'text str) -> &'text str {
        text
    }
}

fn longer<'any, 'long: 'long>(first: &'any str, second: &'long str) -> usize {
    first.len().max(second.len())
}

/// Every lifetime is early-bound: there is no warning.
fn early<'text: 'text>(text: &'text str) -> &'text str {
    text
}

#[allow(late_bound_lifetime_arguments)]
fn allowed(shelf: &Shelf) -> &str {
    shelf.pick::<'static>("allowed")
}

#[cfg(method_call)]
fn denied(shelf: &Shelf) -> &str {
    shelf.pick::<'static>("denied")
}

#[cfg(function_value)]
fn denied() -> usize {
    let longer = longer::<'static>;
    longer("two", "three")
}

#[cfg(unfulfilled)]
#[expect(late_bound_lifetime_arguments)]
fn denied(shelf: &Shelf) -> &str {
    shelf.pick("inferred")
}

fn main() {
    let shelf = Shelf("atlas");
    println!("{} {}", shelf.pick(shelf.0), allowed(&shelf));
    #[expect(late_bound_lifetime_arguments)]
    let length = longer::<'static>("two", "three");
    println!("{length} {}", early::<'static>("early"));
}
