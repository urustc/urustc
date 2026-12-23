//! Hygiene contexts of names (PA8): the marks of rustc's `SyntaxContext`,
//! outermost expansion last.
//!
//! A token of a macro's rules has the mark of the expansion that wrote it.
//! When the rules were themselves written by an expansion, the marks the
//! token had in them follow: in
//!
//! ```text
//! macro_rules! m { ($f:ident, $x:ident) => { macro_rules! $f { () => { ($x, x) } } } }
//! ```
//!
//! `$f!()`'s `$x` has the caller's marks below its own and `x` those of
//! `m!`'s expansion. Passing a macro's definition point removes the mark of
//! its expansion (rustc's `MacroDefinition` rib).

use super::FxMap;
use crate::expand::State;

/// The bit of a context of several marks, an index of [`Contexts::nested`]
/// below it; any other context is the root (0) or one expansion's.
const NESTED: u32 = 1 << 31;

/// The contexts of several marks a resolution has met.
#[derive(Default)]
pub(super) struct Contexts {
    /// The last mark of each and the context of the others.
    nested: Vec<(u32, u32)>,
    ids: FxMap<(u32, u32), u32>,
    marks: Vec<u32>,
}

impl Contexts {
    /// The context of the syntax at `offset` of unit `file`.
    pub(super) fn at(&mut self, state: &State, file: u32, offset: u32) -> u32 {
        let mut at = Some((file, offset));
        self.marks.clear();
        while let Some((file, offset)) = at {
            let Some((mark, written)) = state.mark_at(file, offset) else {
                break;
            };
            self.marks.push(mark);
            at = written;
        }
        let mut context = 0;
        while let Some(mark) = self.marks.pop() {
            context = self.marked(context, mark);
        }
        context
    }

    /// `context` with expansion `mark` after it.
    fn marked(&mut self, context: u32, mark: u32) -> u32 {
        if context == 0 {
            return mark;
        }
        let next = NESTED | self.nested.len() as u32;
        let id = *self.ids.entry((mark, context)).or_insert(next);
        if id == next {
            self.nested.push((mark, context));
        }
        id
    }

    /// The last mark of `context`, if any, and the context without it.
    pub(super) fn split(&self, context: u32) -> Option<(u32, u32)> {
        match context {
            0 => None,
            c if c & NESTED == 0 => Some((c, 0)),
            c => Some(self.nested[(c & !NESTED) as usize]),
        }
    }
}
