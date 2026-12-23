//! Associated constants whose type names the implementation's lifetime.
use std::marker::PhantomData;

#[derive(Clone, Copy)]
pub struct Token<'id> {
    raw: u32,
    brand: PhantomData<fn(&'id ()) -> &'id ()>,
}

impl<'id> Token<'id> {
    pub const NONE: Self = Token { raw: 7, brand: PhantomData };

    pub fn raw(self) -> u32 {
        self.raw
    }

    pub fn same(self, other: Token<'id>) -> bool {
        self.raw == other.raw
    }
}

#[derive(Clone, Copy)]
pub struct View<'a> {
    pub value: &'a u32,
}

impl<'a> View<'a> {
    pub const FIVE: Self = View { value: &5 };
}

pub fn with<R>(body: impl for<'id> FnOnce(Token<'id>) -> R) -> R {
    body(Token { raw: 1, brand: PhantomData })
}
