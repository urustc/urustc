//! Bodies compiled here and in a dependent, over closures of `base`.
use std::any::TypeId;

pub fn id<T: 'static>(_: &T) -> TypeId {
    TypeId::of::<T>()
}

#[inline]
pub fn lengths(row: &base::Row<String>) -> usize {
    row.values().map(|text| text.len()).sum()
}

#[inline]
pub fn adder(value: u64) -> impl Fn(u64) -> u64 + Copy {
    base::adder(value)
}

#[inline]
pub fn identity(value: u64) -> TypeId {
    id(&base::adder(value))
}

pub fn texts(value: u64) -> Vec<String> {
    base::repeater(value.to_string())()
}

#[inline]
pub fn bytes() -> impl Fn() -> Vec<u8> {
    base::repeater(7u8)
}

pub async fn chain<V>(value: V) -> (V, u8) {
    (base::later(value).await, base::later(2u8).await)
}
