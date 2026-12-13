//! Translation of dev/src/syntax/ast.h.
//! Unit nodes and child slices live in the syntax arena until owner destruction
//! or rewind. Identifiers and token spellings borrow the upstream owners.
//! The written syntax and unresolved alternatives remain available to analysis.
//! Nodes stay behind raw pointers. Annotation writes require no conflicting
//! references; do not retain a whole-node reference across an analysis demand.
//! C++ mutable members keep their exact defaults and may be written through raw
//! projections of const node identities, without creating aliased mutable refs.
pub use super::ast_declarations_h::*;
pub use super::ast_expressions_h::*;
pub use super::ast_names_h::*;
pub use super::ast_statements_h::*;
pub use super::ast_types_h::*;
