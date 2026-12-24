//! A lifetime clause on an associated type is about the type that it stands
//! for.

use std::fmt::Debug;

trait Same {
    type Type;
}

impl<T> Same for T {
    type Type = T;
}

trait First {
    type Item;
}

impl<A, B> First for (A, B) {
    type Item = A;
}

/// `T: 'static`.
fn boxed<T: Debug>(value: T) -> Box<dyn Debug>
where
    <T as Same>::Type: 'static,
{
    Box::new(value)
}

struct Holder<T>(T);

impl<T: Debug> Holder<T> {
    /// `T: 'a`, and nothing about `B`.
    fn boxed<'a, B>(self, _: B) -> Box<dyn Debug + 'a>
    where
        <(T, B) as First>::Item: 'a,
    {
        Box::new(self.0)
    }
}

/// The equality decides `I::Item`.
fn next<J: Debug, I: Iterator<Item = J>>(mut items: I) -> Box<dyn Debug>
where
    I::Item: 'static,
{
    Box::new(items.next())
}

#[cfg(other_parameter)]
fn denied<T: Debug, B>(value: T, _: B) -> Box<dyn Debug>
where
    <(B, T) as First>::Item: 'static,
{
    Box::new(value)
}

// The clause is a requirement for the caller.
#[cfg(short_argument)]
fn denied(text: &str) -> Box<dyn Debug> {
    boxed(text)
}

fn main() {
    let text = String::from("text");
    println!("{:?} {:?}", boxed(3), Holder(&text).boxed(4));
    println!("{:?}", next([5, 6].into_iter()));
}
