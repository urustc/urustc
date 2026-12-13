//! Translation of dev/src/sema/template_packs.h.
//! FrameExpander borrows its stationary Analyzer; the pack vector owns only
//! identifier identities/counts. Implementation bodies stay in the cpp mapping.
#![forbid(unsafe_code)]
use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::ast_clone_h::PackExpander;
use super::identifier_table_h::Identifier;
use crate::compat::{BadAlloc, vector};

pub(super) const kAnyDepth: u32 = 0xffffffff;

// C++ nested class and virtual interface become a concrete module type and a
// borrowed trait object. Reverse fields preserve C++ member destruction order.
pub(super) struct FrameExpander<'s, 'a> {
    pub(super) packs_: Vec<(*const Identifier, u32)>,
    pub(super) analyzer_: &'s Analyzer<'a>,
}
impl<'s, 'a> FrameExpander<'s, 'a> {
    /// Lend this expander as one cloner callback. An existence test can
    /// reuse the returned option: no callback changes the discovered packs.
    pub(super) fn get<'exp, 'ident>(
        &'exp mut self,
    ) -> Option<&'exp mut (dyn PackExpander<'ident, Error = AnalyzerFailure> + 'exp)>
    where
        'a: 'ident,
        's: 'exp,
    {
        if self.packs_.is_empty() {
            None
        } else {
            Some(self)
        }
    }
    pub(super) fn add(&mut self, name: *const Identifier, count: u32) -> Result<(), BadAlloc> {
        vector::push(&mut self.packs_, (name, count))
    }
}
