//! The Rust frontend: one crate's sources and the metadata of the crates it
//! uses in, its checked program in the shared LowIR model out.
//!
//! [`compile`] is the entry. A driver states what to compile in a
//! [`compile::Request`] and lends the frontend the process it runs in as a
//! [`compile::Host`]. The frontend starts no process and writes no file.

mod ast_text;
mod attr;
mod backend;
mod bodies;
pub mod cfg;
pub mod compile;
mod constants;
pub mod diag;
mod drops;
pub mod edition;
pub mod expand;
mod frames;
mod isa;
mod lexer;
pub mod lints;
mod literal;
mod literals;
mod loans;
mod lower;
mod lowir;
mod macros;
pub mod metadata;
mod mono;
pub mod names;
mod ownership;
mod records;
mod regions;
pub mod root;
pub mod session;
mod short;
pub mod source;
mod syntax;
mod sysroot;
mod tokens;
mod tree;
mod trees;
mod types;
