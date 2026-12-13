#![forbid(unsafe_code)]
//! Translation of dev/src/sema/constant_floating.h.
pub use super::constant_evaluator_cpp::floating_payload::{
    Binary128Comparison, Binary128Fits, Binary128Operation, Binary128Zero,
    CStaticFloatingZeroDivision, ConstantFloatingSignaling, ConstantSine, ConvertBinary128,
};
