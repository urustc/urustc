//! A field `&'a fn(R::Value)` is well formed only if `R::Value: 'a`, so the
//! struct requires that without a clause. A function that takes the struct can
//! rely on it.

trait Range {
    type Value;

    fn value(&self) -> Self::Value;
}

impl Range for u8 {
    type Value = u16;

    fn value(&self) -> u16 {
        u16::from(*self) + 256
    }
}

struct Labels<'a, R: Range> {
    range: R,
    label: &'a fn(R::Value) -> String,
}

/// The function pointer does not bind `'a`, and its input requires the same.
struct Writers<'a, R: Range> {
    range: R,
    write: fn(&u8, Kept<'a, R::Value>) -> String,
}

struct Kept<'a, T>(&'a T);

/// Asks for `T: 'a` where it is named.
struct Limit<'a, T: 'a> {
    limit: Option<&'a T>,
}

impl<'a, R: Range> Labels<'a, R> {
    fn first(&self) -> String {
        let limit: Limit<'a, R::Value> = Limit { limit: None };
        (self.label)(self.range.value()) + &limit.limit.is_some().to_string()
    }
}

fn written<R: Range>(writers: &Writers<'_, R>, kept: &R::Value) -> bool {
    fn limited<'a, R: Range>(_: &Writers<'a, R>) -> Option<&'a R::Value> {
        let limit = Limit::<'a, R::Value> { limit: None };
        limit.limit
    }
    let _ = kept;
    limited(writers).is_some()
}

/// `R::Value` need not live as long as `'a` here.
#[cfg(no_struct)]
fn unlimited<'a, R: Range>(_: &'a u8, _: R) -> bool {
    Limit::<'a, R::Value> { limit: None }.limit.is_some()
}

/// A lifetime that the pointer binds says nothing about `'a`.
#[cfg(own_lifetime)]
struct Own<'a, R: Range> {
    byte: &'a u8,
    write: for<'b> fn(&'b u8, Kept<'b, R::Value>) -> String,
}

#[cfg(own_lifetime)]
fn own<'a, R: Range>(_: &Own<'a, R>) -> bool {
    Limit::<'a, R::Value> { limit: None }.limit.is_some()
}

fn main() {
    let label: fn(u16) -> String = |value| format!("<{value}>");
    let labels = Labels { range: 3u8, label: &label };
    println!("{}", labels.first());

    let writers = Writers::<u8> { range: 4, write: |byte, kept| format!("{byte} {}", kept.0) };
    let value = writers.range.value();
    println!("{} {}", (writers.write)(&5, Kept(&value)), written(&writers, &value));
}
