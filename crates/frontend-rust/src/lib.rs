//! The Rust frontend: one crate's sources and the metadata of the crates it
//! uses in, its checked program in the shared LowIR model out.
//!
//! [`compile`] is the entry. A driver states what to compile in a
//! [`compile::Request`] and lends the frontend the process it runs in as a
//! [`compile::Host`]. The frontend starts no process and writes no file.
//!
//! In comments, "the reference" is the compiler that produced the Rust
//! course's expected outputs, "rustc" is the pinned Rust 1.98, and a name such
//! as `binders/nested/predicate` is a course fixture or a reduction of one.

mod ast_text;
mod attr;
mod backend;
mod bodies;
pub mod compile;
pub mod configuration;
mod constants;
pub mod diagnostics;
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
mod monomorphization;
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

/// Runs `test` with the stack of a compilation, which recursion needs where
/// the code is not optimized.
#[cfg(test)]
fn on_a_deep_stack(test: impl FnOnce() + Send + 'static) {
    let thread = std::thread::Builder::new().stack_size(256 << 20);
    let thread = thread.spawn(test).expect("a thread");
    if let Err(panic) = thread.join() {
        std::panic::resume_unwind(panic);
    }
}
