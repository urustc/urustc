//! Translation of dev/src/syntax/ast_clone.h.
pub use super::ast_clone_cpp::PackExpander;
use super::ast_h::*;
use super::identifier_table_h::Identifier;
use crate::compat::BadAlloc;
use crate::compat::arena_h::DiscardArena;

// Result carries the zero-sized marker; the thrown object is the kind, which
// rests in the slot selected by the expander's error type.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum CloneFailure<E: CloneThrown> as CloneFailureKind {
        Allocation(BadAlloc),
        Expansion(E),
    }
}
crate::compat::thrown_slot!(BadAlloc => CloneFailureKind<BadAlloc>);
crate::compat::thrown_slot!(
    super::analyzer_h::AnalyzerFailure => CloneFailureKind<super::analyzer_h::AnalyzerFailure>
);
// The validation probes expand packs with an integer expander error.
crate::compat::thrown_slot!(u32 => CloneFailureKind<u32>);
impl<E: CloneThrown> From<BadAlloc> for CloneFailure<E> {
    #[inline]
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}

/// Non-arena cloner bookkeeping, kept separate from [`DiscardArena`] so
/// pack-discovery calls can rebind the arena to a rank-2 `'tmp` discard scope
/// while preserving exact C++ reverse member destruction order.
pub(super) struct CloneState<'exp, 'ident, E> {
    pub(super) shadows_: Vec<(Option<&'ident Identifier>, i32)>,
    pub(super) this_uses_: u32,
    pub(super) pack_sizes_: u32,
    pub(super) nested_: Option<Vec<&'ident Identifier>>,
    pub(super) expansions_: u32,
    pub(super) parameter_packs_: Vec<ParameterPack>,
    pub(super) collecting_: Option<Vec<&'ident Identifier>>,
    pub(super) renames_: Vec<(Option<&'ident Identifier>, Option<&'ident Identifier>)>,
    pub(super) expander_: Option<&'exp mut (dyn PackExpander<'ident, Error = E> + 'exp)>,
    pub(super) collecting_expansion_: bool,
    pub(super) bodies_: bool,
}

/// Reverse field order retains C++ reverse member destruction. Every node and
/// slice operation uses safe arena-scoped handles (`DiscardArena<'out>`,
/// `Node<'src, T>`, `RefNode<'src, T>`, `DraftNode<'out, T>`).
pub struct SyntaxCloner<'out, 'exp, 'ident, E> {
    pub(super) state_: CloneState<'exp, 'ident, E>,
    pub(super) arena_: DiscardArena<'out>,
}

impl<'out, 'exp, 'ident, E: CloneThrown> SyntaxCloner<'out, 'exp, 'ident, E> {
    pub fn new(
        arena: DiscardArena<'out>,
        bodies: bool,
        expander: Option<&'exp mut (dyn PackExpander<'ident, Error = E> + 'exp)>,
    ) -> Self {
        Self {
            state_: CloneState {
                shadows_: Vec::new(),
                this_uses_: 0,
                pack_sizes_: 0,
                nested_: None,
                expansions_: 0,
                parameter_packs_: Vec::new(),
                collecting_: None,
                renames_: Vec::new(),
                expander_: expander,
                collecting_expansion_: false,
                bodies_: bodies,
            },
            arena_: arena,
        }
    }

    #[inline]
    pub fn nested_expansions(&self) -> u32 {
        self.state_.expansions_
    }
    #[inline]
    pub fn pack_sizes(&self) -> u32 {
        self.state_.pack_sizes_
    }
    #[inline]
    pub fn this_uses(&self) -> u32 {
        self.state_.this_uses_
    }
    #[inline]
    pub fn parameter_packs(&self) -> &Vec<ParameterPack> {
        &self.state_.parameter_packs_
    }
}
