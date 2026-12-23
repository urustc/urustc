//! A type meets the lifetime bounds of every trait it is bounded by, of
//! their supertraits as well. A clause that needs `T: 'static` or `T: 'a`
//! takes them from there.

use std::any::Any;
use std::fmt::Debug;

/// Its argument must live for the whole program.
trait Convert<T: 'static>: Copy {
    fn convert(self) -> T;
}

impl Convert<f32> for u8 {
    fn convert(self) -> f32 {
        f32::from(self)
    }
}

impl Convert<Vec<f32>> for u8 {
    fn convert(self) -> Vec<f32> {
        vec![f32::from(self); 2]
    }
}

trait Number: Debug + Copy + 'static {}
trait Real: Number {}
impl Number for f32 {}
impl Real for f32 {}

// `T: Number` says `T: 'static`.
fn number<T: Number>(value: u8) -> T
where
    u8: Convert<T>,
{
    value.convert()
}

// So does a trait further up, and the bound may stand in the clauses.
fn real<T>(value: u8) -> T
where
    u8: Convert<T>,
    T: Real,
{
    value.convert()
}

// The clause may need it of a type made from the parameter.
fn list<T: Any>(value: u8) -> Vec<T>
where
    u8: Convert<Vec<T>>,
{
    value.convert()
}

// Types, traits and implementations assume the same as functions.
struct Scaled<T: Number>(T)
where
    u8: Convert<T>;

impl<T: Number> Scaled<T>
where
    u8: Convert<T>,
{
    fn reset(&mut self) {
        self.0 = 1.convert();
    }
}

trait Unit: Number {
    fn unit() -> Self
    where
        u8: Convert<Self>,
    {
        1.convert()
    }
}
impl Unit for f32 {}

/// A view of data that lives for `'a`.
trait View<'a>: 'a {
    fn first(&self) -> &'a str;
}

impl<'a> View<'a> for &'a [String] {
    fn first(&self) -> &'a str {
        &self[0]
    }
}

trait Read<'a, V: 'a> {
    fn read(&self, view: V) -> &'a str;
}

struct First;

impl<'a, V: View<'a>> Read<'a, V> for First {
    fn read(&self, view: V) -> &'a str {
        view.first()
    }
}

// `V: View<'a>` says `V: 'a`.
fn read<'a, V: View<'a>, R: Read<'a, V>>(reader: R, view: V) -> &'a str {
    reader.read(view)
}

fn main() {
    println!("{:?} {:?} {:?}", number::<f32>(3), real::<f32>(4), list::<f32>(5));
    let mut scaled = Scaled(2.5f32);
    scaled.reset();
    println!("{} {}", scaled.0, <f32 as Unit>::unit());
    let words = [String::from("one"), String::from("two")];
    println!("{}", read(First, &words[..]));
}
