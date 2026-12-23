//! The calling convention is part of a function pointer's type. `fn(u8)` and `extern "C" fn(u8)` can have different
//! implementations of a trait, with different associated types, and a bound on one says nothing about the other.

trait Callback {
    type Token;
    const NAME: &'static str;
    fn describe(&self) -> &'static str {
        Self::NAME
    }
}

impl Callback for fn(u8) {
    type Token = u8;
    const NAME: &'static str = "Rust";
}

impl Callback for extern "C" fn(u8) {
    type Token = u32;
    const NAME: &'static str = "C";
}

impl Callback for unsafe extern "C" fn(u8) {
    type Token = u64;
    const NAME: &'static str = "unsafe C";
}

fn plain(_: u8) {}
extern "C" fn foreign(_: u8) {}
unsafe extern "C" fn dangerous(_: u8) {}

fn token<T: Callback>(_: &T) -> usize {
    size_of::<T::Token>()
}

/// Under one bound, the other type's implementation is still found.
fn under_bounds<A>() -> (usize, usize)
where
    fn(A): Callback,
    extern "C" fn(A): Callback,
{
    let rust = size_of::<<fn(A) as Callback>::Token>();
    let c = size_of::<<extern "C" fn(A) as Callback>::Token>();
    (rust, c)
}

/// The trait argument, not only `Self`, is told apart.
struct Registry;

trait Register<F> {
    fn slot(&self) -> u32;
}

impl Register<fn(&u8)> for Registry {
    fn slot(&self) -> u32 {
        1
    }
}

impl Register<extern "C" fn(&u8)> for Registry {
    fn slot(&self) -> u32 {
        2
    }
}

fn slot_of<F>(_: F) -> u32
where
    Registry: Register<F>,
{
    <Registry as Register<F>>::slot(&Registry)
}

fn reads(_: &u8) {}
extern "C" fn reads_foreign(_: &u8) {}

fn main() {
    let rust: fn(u8) = plain;
    let c: extern "C" fn(u8) = foreign;
    let raw: unsafe extern "C" fn(u8) = dangerous;
    println!("{} {} {}", rust.describe(), c.describe(), raw.describe());
    println!("{} {} {}", token(&rust), token(&c), token(&raw));
    println!("{:?}", under_bounds::<u8>());
    println!("{} {}", slot_of(reads as fn(&u8)), slot_of(reads_foreign as extern "C" fn(&u8)));
}
