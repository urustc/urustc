//! Instruction-set facts of the course's Linux x86-64 target (PA42): the
//! `#[target_feature]` names, their language gates and implications. (Not
//! `target/`: the PA37 driver's source copy skips directories of that
//! name.)
//!
//! The attribute contracts ([`crate::lints::targetfeatures`]) report invalid
//! requests before typing; typing keeps each function's enabled set
//! ([`crate::types::Typed::fn_features`]) for its call, coercion and
//! assembly checks, and metadata publishes it for consumers.

pub mod features;
pub mod llvmx86;
