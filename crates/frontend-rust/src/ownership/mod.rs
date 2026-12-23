//! Ownership: moves, definite initialization and assignment permissions
//! of every constructed body, on attribute checking's typed CFG.
//!
//! [`init`] is the proof: per block, the definitely initialized and the
//! possibly written locals, and ([`moves`]) the possibly moved paths below
//! them, propagated by a worklist that queues only changed successors and
//! charges the words, statements and joins it visits. Its replay diagnoses
//! reads of uninitialized or moved places, second writes to immutable
//! locals, field writes into a missing parent, writes through an immutable
//! local, writes through a shared or moved reference, moves through array
//! indexing or out of static storage, and indexing a possibly moved array.
//! [`protect`] checks pattern checking's guard views and protected places
//! with it.
//!
//! The same proof runs for `--emit-lowir` (before lowering) and
//! `--emit-ownership`; only the latter retains per-body [`Inspection`]
//! facts: the demanded move paths with their subtree bit intervals
//! ([`paths`]), the copy/move class of each selected read, and the blocks
//! the proof reached, real and imaginary edges alike. [`text`] renders
//! them, then one synthesized body per tuple constructor.
//!
//! [`copy`] classifies Copy once per canonical type.

mod copy;
mod init;
mod moves;
mod paths;
mod protect;
mod text;

pub use copy::CopyTable;
pub use init::{MAX_CELLS, check_bodies, check_one};
pub use paths::{PathRec, Step};
pub use text::write_view;

/// Marks a use record's value as moved rather than copied.
pub const MOVE: u32 = 1 << 31;

/// The ownership facts of one checked body: ranges of the
/// [`Inspection`] arenas.
#[derive(Clone, Copy, Debug, Default)]
pub struct BodyFacts {
    pub paths: (u32, u32),
    pub uses: (u32, u32),
    pub blocks: (u32, u32),
}

/// The retained per-body facts of `--emit-ownership`.
#[derive(Default)]
pub struct Inspection {
    pub bodies: Vec<BodyFacts>,
    pub paths: Vec<PathRec>,
    /// Selected reads in value order: the value, marked [`MOVE`] when the
    /// read moves.
    pub uses: Vec<u32>,
    /// Per block, whether the proof reached it.
    pub reached: Vec<bool>,
}
