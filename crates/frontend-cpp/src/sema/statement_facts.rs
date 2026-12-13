//! Translation of dev/src/sema/statement_facts.h.
//! The implicit range-for syntax is stored once and shared by its later demands.
#![forbid(unsafe_code)]

use super::ast_declarations_h::InitDeclarator;
use super::ast_expressions_h::Expr;
use crate::compat::CppDefault;
use crate::compat::arena_link::Link;
use std::mem::MaybeUninit;

// 6.5.4p1: a range-based for statement is its equivalent
//   { auto&& __range = range-init;
//     for (auto __begin = begin-expr, __end = end-expr; __begin != __end;
//          ++__begin) { for-range-declaration = *__begin; statement } }
// whose implicit declarations and expressions the analysis made once,
// typed as written ones (their variables' names are not found by lookup).
// An array range takes the course's form: an index `__idx` from 0 while
// less than the bound, the element `__range[__idx]`. A range that is an
// id-expression naming a variable has no __range: each use names the
// variable again (the course's form; the name has no effect to repeat).
#[repr(C)]
pub struct RangeForFacts {
    // `auto&& __range = range-init;` (a braced-init-list's hidden array
    // `const E __range[] = {...};`), or null.
    pub range: Link<InitDeclarator>,
    // `auto __begin = begin-expr;` or `int __idx = 0;`, and `auto __end =
    // end-expr;` (null for an array).
    pub begin: Link<InitDeclarator>,
    pub end: Link<InitDeclarator>,
    // `__begin != __end` converted to bool, or `__idx < bound`; and
    // `++__begin` or `++__idx`.
    pub condition: Link<Expr>,
    pub increment: Link<Expr>,
    // The for-range-declaration initialized by `*__begin` (or the element).
    pub declaration: InitDeclarator,
}
impl CppDefault for RangeForFacts {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::<Self>::uninit();
        crate::construction::write_uninit_field!(
            Self,
            &mut storage,
            declaration,
            InitDeclarator::cpp_default()
        );
        storage
    }
}

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for RangeForFacts {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
