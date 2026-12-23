//! A constant pattern compares the constant's parts, each at its own type:
//! the storage of a `NonZero<T>` is an associated type of `T`, an integer
//! restricted to a range.
use std::num::{NonZeroI32, NonZeroU8, NonZeroU128};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Code(NonZeroI32);

impl Code {
    const START: i32 = 1 << 16;
    const UNSUPPORTED: Code = Code::internal(0);
    const UNEXPECTED: Code = Code::internal(1);
    const LOWEST: Code = Code(NonZeroI32::MIN);

    const fn internal(n: u16) -> Code {
        Code(NonZeroI32::new(Code::START + n as i32).unwrap())
    }

    fn describe(&self) -> &'static str {
        match *self {
            Code::UNSUPPORTED => "unsupported",
            Code::UNEXPECTED => "unexpected",
            Code::LOWEST => "lowest",
            _ => "other",
        }
    }
}

const SEVEN: Option<NonZeroU8> = NonZeroU8::new(7);
const ZERO: Option<NonZeroU8> = NonZeroU8::new(0);
const ENDS: (NonZeroU128, &[NonZeroU8]) = (NonZeroU128::MAX, &[NonZeroU8::MIN, NonZeroU8::MAX]);

fn small(n: Option<NonZeroU8>) -> &'static str {
    match n {
        SEVEN => "seven",
        ZERO => "none",
        Some(NonZeroU8::MAX) => "greatest",
        Some(_) => "some",
        None => unreachable!(),
    }
}

fn main() {
    let codes = [Code::UNSUPPORTED, Code::UNEXPECTED, Code::LOWEST, Code::internal(2)];
    println!("{:?}", codes.map(|code| code.describe()));
    println!("{:?}", [7, 0, 255, 8].map(|n| small(NonZeroU8::new(n))));
    let (one, all) = (NonZeroU8::MIN, NonZeroU8::MAX);
    println!("{}", matches!((NonZeroU128::MAX, &[one, all][..]), ENDS));
    println!("{}", matches!((NonZeroU128::MAX, &[one, one][..]), ENDS));
}
