//! A body assumes its clauses with their associated types normalized. The
//! clauses themselves are normalized under the assumptions as written: there,
//! `U: Takes<<T as Unit>::Out>` does not give `U: Takes<u8>`.

trait Unit {
    type Out;
}

impl<T: Copy> Unit for T {
    type Out = u8;
}

trait Takes<A> {
    fn take(&self, value: A) -> u32;
}

impl Takes<u8> for u16 {
    fn take(&self, value: u8) -> u32 {
        u32::from(*self) + u32::from(value)
    }
}

trait Total {
    type Sum;
}

impl<T: Takes<u8>> Total for T {
    type Sum = u32;
}

/// `U: Total` holds in the body, and in the signature.
fn in_body<T: Copy, U: Takes<<T as Unit>::Out>>(_: T, taker: U) -> <U as Total>::Sum {
    taker.take(3)
}

/// A lifetime clause comes last, after the others.
fn with_lifetime<T: Copy, U: Takes<<T as Unit>::Out>>(_: T, taker: U) -> u32
where
    <U as Total>::Sum: 'static,
{
    taker.take(4)
}

/// `U: Takes<u8>` is written too.
fn with_both<T: Copy, U: Takes<<T as Unit>::Out> + Takes<u8>>(_: T, taker: U) -> u32
where
    <U as Total>::Sum: Copy,
{
    taker.take(5)
}

#[cfg(as_subject)]
fn denied<T: Copy, U: Takes<<T as Unit>::Out>>(_: T, _: U)
where
    <U as Total>::Sum: Copy,
{
}

#[cfg(as_argument)]
fn denied<T: Copy, U: Takes<<T as Unit>::Out>, F: Fn(<U as Total>::Sum)>(_: T, _: U, _: F) {}

// `I::Item` is `J` in the clause, but the second clause does not say so.
#[cfg(after_equality)]
fn denied<J, I: Iterator<Item = J>>(_: I)
where
    I::Item: IntoIterator,
    <I::Item as IntoIterator>::Item: Copy,
{
}

fn main() {
    println!("{}", in_body('x', 10u16));
    println!("{} {}", with_lifetime('x', 10u16), with_both('x', 10u16));
}
