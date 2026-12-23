#![feature(unsafe_pinned)]
// Types whose values a second pointer may reach while a `&mut` is in use.
use std::marker::PhantomPinned;
use std::pin::UnsafePinned;

/// An intrusive node: its neighbors keep its address.
pub struct Node {
    pub value: u64,
    pub pin: PhantomPinned,
}

/// Says that it may move, though a part of it is pinned.
pub struct Stubborn {
    pub node: Node,
}
impl Unpin for Stubborn {}

/// Only a part of it is shared.
pub struct Slot {
    pub key: u64,
    pub shared: UnsafePinned<u64>,
}

/// A record like another. The pinned types may be its parts.
pub struct Row<T> {
    pub value: u64,
    pub part: T,
}
