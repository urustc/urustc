//! Constants of enum and struct types that a dependent matches on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Word,
    Number(u8),
    Space,
}

impl Kind {
    pub const TEXT: Kind = Kind::Word;
    pub const ONE: Kind = Kind::Number(1);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

pub const EMPTY: Span = Span { start: 0, end: 0 };
