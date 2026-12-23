// Which derived clones the library may replace by a copy of the bytes:
// those marked `TrivialClone`.
#![feature(trivial_clone)]
#![forbid(unsafe_code)]
#![allow(dead_code)]
use std::clone::TrivialClone;
use std::marker::PhantomData;

struct Is<T>(PhantomData<T>);

trait Marked {
    fn marked(&self) -> bool;
}

impl<T: TrivialClone> Marked for Is<T> {
    fn marked(&self) -> bool {
        true
    }
}

// Found one reference later, for a type without the marker.
trait Unmarked {
    fn marked(&self) -> bool;
}

impl<T> Unmarked for &Is<T> {
    fn marked(&self) -> bool {
        false
    }
}

#[derive(Clone, Copy)]
struct Row(u64, [u8; 4]);

#[derive(Copy, Clone)]
enum Kind {
    One(Row),
    Two { x: u32 },
    Three,
}

#[derive(Clone, Copy)]
enum Never {}

#[derive(Clone, Copy)]
union Either {
    a: u8,
    b: u32,
}

#[derive(Clone, Copy)]
struct Borrowed<'a, const N: usize>(&'a [u8; N])
where
    [u8; N]: Sized;

// Its own `clone` is not what a derived one around it calls.
#[derive(Copy)]
struct Counted(u32);

impl Clone for Counted {
    fn clone(&self) -> Self {
        Counted(self.0 + 1)
    }
}

#[derive(Clone, Copy)]
struct Around(Counted);

// `T` may have a clone of its own.
#[derive(Clone, Copy)]
struct Generic<T>(T);

#[derive(Clone)]
struct Only(u8);

// The clone is derived before the copy is known.
#[derive(Clone)]
#[derive(Copy)]
struct Before(Counted);

#[derive(Copy)]
#[derive(Clone)]
struct After(Counted);

macro_rules! show {
    ($($t:ty),*) => {
        $(println!("{} {}", stringify!($t), (&Is::<$t>(PhantomData)).marked());)*
    };
}

fn main() {
    show!(Row, Kind, Never, Either, Borrowed<'static, 3>, Around, After);
    show!(Counted, Generic<u8>, Only, Before);
    show!(u8, (Row, Kind), [Row; 2], Option<Row>, String);
    println!("{}", vec![Around(Counted(1))].to_vec()[0].0.0);
    println!("{}", vec![After(Counted(1))].to_vec()[0].0.0);
    println!("{}", vec![Before(Counted(1))].to_vec()[0].0.0);
    println!("{}", vec![Generic(Counted(1))].to_vec()[0].0.0);
}
