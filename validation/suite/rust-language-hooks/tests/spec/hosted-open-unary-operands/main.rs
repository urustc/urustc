//! The type of a unary operator's operand selects the operator, and what the
//! operand's calls still owe can tell that type. The branches of an operand
//! say nothing of the type of the whole expression, which `!` may change.
use std::ops::{Neg, Not};

#[derive(Clone, Copy, Debug)]
struct Offset(i64);

impl Neg for Offset {
    type Output = Offset;
    fn neg(self) -> Offset {
        Offset(-self.0)
    }
}

impl Not for Offset {
    type Output = bool;
    fn not(self) -> bool {
        self.0 == 0
    }
}

/// Only the implementation for `Option<T>` tells what `named` gives.
trait Named<T> {
    fn named(self, name: &str) -> Result<T, String>;
}

impl<T> Named<T> for Option<T> {
    fn named(self, name: &str) -> Result<T, String> {
        self.ok_or_else(|| format!("no {name}"))
    }
}

fn find(at: usize) -> Option<Offset> {
    [Offset(3), Offset(0)].get(at).copied()
}

fn negated(at: usize) -> Result<Offset, String> {
    let offset = if at == 9 {
        Offset(1)
    } else {
        -find(at).named("offset")?
    };
    Ok(offset)
}

fn is_zero(at: usize) -> Result<bool, String> {
    let zero = !find(at).named("offset")?;
    Ok(zero)
}

fn main() {
    println!("{:?} {:?} {:?}", negated(0), negated(9), negated(2));
    println!("{:?} {:?} {:?}", is_zero(0), is_zero(1), is_zero(2));
    let last = (-find(0).named("last").unwrap()).0;
    let either = !if last < 0 { Offset(0) } else { Offset(1) };
    let matched = !match last {
        -3 => Offset(5),
        _ => Offset(0),
    };
    println!("{last} {either} {matched}");
}
