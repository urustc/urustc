//! A library that keeps values as `dyn Any` and asks later what they are.

use std::any::{Any, TypeId};

/// What a handler may ask of the program that runs it.
pub trait Host {
    fn name(&self) -> String;
}

pub trait Codec<T> {
    type In;
    type Out;
}

pub type Handler = fn(host: &dyn Host, words: &[&str]) -> String;

/// A handler whose type is erased.
#[derive(Clone, Copy)]
pub struct Entry(pub &'static (dyn Any + Send + Sync));

pub const fn entry(handler: &'static Handler) -> Entry {
    Entry(handler)
}

pub fn run(entry: Entry, host: &dyn Host, words: &[&str]) -> Option<String> {
    let handler = entry.0.downcast_ref::<Handler>()?;
    Some(handler(host, words))
}

fn greet(host: &dyn Host, words: &[&str]) -> String {
    format!("{} greets {}", host.name(), words.join(" and "))
}

pub const GREET: Entry = entry(&(greet as Handler));

/// The identities of these types, as this crate knows them.
pub fn objects() -> [TypeId; 6] {
    [
        TypeId::of::<dyn Host>(),
        TypeId::of::<Box<dyn Host + Send>>(),
        TypeId::of::<dyn Host + Sync + Unpin + Send>(),
        TypeId::of::<dyn Codec<u8, In = u16, Out = u32>>(),
        TypeId::of::<dyn Fn(&dyn Host) -> Box<dyn Any + Send>>(),
        TypeId::of::<dyn Iterator<Item = u8> + Send>(),
    ]
}

/// Values of types that no other crate can write.
pub fn unnamed() -> Vec<Box<dyn Any>> {
    let count = 7;
    vec![
        Box::new(|| 1),
        Box::new(move || count),
        Box::new(async { 2 }),
        Box::new(counter()),
    ]
}

pub fn counter() -> impl Fn(u32) -> u32 {
    |n| n + 1
}

pub fn identity<T: 'static>(_: &T) -> TypeId {
    TypeId::of::<T>()
}
