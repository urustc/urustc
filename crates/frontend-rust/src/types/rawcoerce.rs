//! Raw pointer coercions and comparisons.
//!
//! A reference or raw pointer coerces to a raw pointer whose mutability
//! is the same or weaker (rustc's `coerce_raw_ptr`), its pointee either
//! the same type up to regions or the unsized form of the source's: an
//! array as a slice of its element, a struct through its tail parameter
//! (rustc's `CoerceUnsized` for `*const`/`*mut`, tried first). The
//! region check relates the pointee pair under the target's variance;
//! lowering builds the wide pointer from the source's address and its
//! sized tail's length.
//!
//! A raw pointer compares with `==`/`!=` and the orderings (thin and
//! wide alike); its right operand coerces to the left's type, as rustc
//! coerces it to the `PartialEq`/`PartialOrd` impl's single input
//! (`*mut u8 == *const u8` strengthens the right operand and rejects,
//! the reverse weakens it).
//!
//! A safe function pointer coerces to the `unsafe` pointer of its
//! signature (rustc's `UnsafeFnPointer`, operator typing): the same
//! value, recorded as the reference does, an `equality` adjustment to
//! the target.

use super::body::Body;
use super::infer::{Shape, T, VarKind, View};
use super::writeback::{DeferredBorrow, PointerBorrow};
use super::{AdjustKind, RegionRecord, TResult};
use crate::names::NONE;
use crate::syntax::{Kind, NodeId};

impl Body<'_, '_> {
    /// Coerces `from`, a reference (`reference`) or raw pointer to `x`
    /// with mutability `m1`, to raw pointer type `to` (to `y` with
    /// mutability `m2`, never stronger) at `node`.
    pub(super) fn raw_coercion(
        &mut self,
        node: NodeId,
        from: T,
        to: T,
        (m1, x, reference): (bool, T, bool),
        (m2, y): (bool, T),
    ) -> TResult<()> {
        if reference {
            self.pointer_borrow(from);
        }
        let known = x.as_canon().is_some() && y.as_canon().is_some();
        let mut unsize = known && self.unsizes(x, y);
        if !unsize {
            match self.tail_unsizing(x, y) {
                // The tails reach an array and a slice: the other argument
                // pairs and the elements unify.
                Some((pairs, e, f)) => {
                    unsize = true;
                    for (a, b) in pairs {
                        self.unify(node, a, b)?;
                    }
                    self.unify(node, e, f)?;
                }
                // A raw pointer at its own mutability is the same type.
                None if !reference && m1 == m2 => return self.unify(node, from, to),
                None => self.unify(node, x, y)?,
            }
        }
        // A converted raw pointer or reference is the block or group
        // tail's (rustc's coercion site; the region check blames the
        // tail; a mutable reference reborrows its place there, the
        // reference's body IR for `fn f(n: &mut u32) -> *mut u32 { n }`,
        // `o9b`).
        if let Kind::Block {
            tail: Some(inner), ..
        }
        | Kind::Group(inner) = self.ast.node(node).kind
        {
            self.coerce(inner, from, to)?;
            self.record(node, to);
            return Ok(());
        }
        self.pointer_coercion(
            node,
            from,
            (reference, reference && m1, unsize),
            ((m2, x), to),
        );
        self.adjust(node, AdjustKind::RawPointer, to);
        Ok(())
    }

    /// The semantic records and types of coercing `from` (a mutable reference
    /// when `reborrow`; an unsizing coercion when `unsize`) to `x` into a raw
    /// pointer of mutability `m2` at `node`: an unsizing coercion's source
    /// pointee under the target pointer (rustc's `coerce_unsized`: `*const
    /// [u16; 2]` for `&v` as `*const [u16]`), then a mutable reference's
    /// reborrow through a fresh `inference` region as a reference of
    /// mutability `m2`, a `reborrow` coercion record listed first among the
    /// body's. The semantic view interns them in that order, after `from`, as
    /// writeback leaves `node` (`&mut v as *const u16` reborrows `&'1 mut
    /// u16` as `&'2 u16`; a shared reference does not reborrow). A cast's
    /// `node` is its ungrouped operand.
    ///
    /// A `reference` made pointer `to` whose pointee holds regions is
    /// related to it as `*m2 x` by a `pointer` record (`pointer-reborrow`
    /// after a reborrow), in typing order, `*m2 x` interned as an
    /// unsizing coercion's source (`&r as *const &u32` for `r: &'3 u32`
    /// relates `*const &'3 u32` to the target; an inferred pointee
    /// (`*const _`) or a pointer source has none).
    pub(super) fn pointer_coercion(
        &mut self,
        node: NodeId,
        from: T,
        (reference, reborrow, unsize): (bool, bool, bool),
        ((m2, x), to): ((bool, T), T),
    ) {
        let related = reference
            && !unsize
            && matches!(self.view(to), View::Pointer(_, y) if self.inf.holds_regions(y, &self.cx.out.types));
        if !reborrow && !unsize && !related {
            return;
        }
        let unsized_source = (unsize || related).then(|| self.inf.shape(Shape::Pointer(m2, x)));
        let (mut at, mut target) = (0, None);
        if reborrow {
            let region = self.fresh_region(node, "inference");
            at = self.regions.len();
            self.regions.push(RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual: NONE,
                expected: NONE,
                // Listed first among the body's coercions, as a method
                // receiver's.
                kind: "receiver:reborrow",
            });
            target = Some(self.inf.shape(Shape::Reference(m2, region, x)));
        }
        let record = related.then(|| {
            let at = self.regions.len() as u32;
            self.regions.push(RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual: NONE,
                expected: NONE,
                kind: if reborrow {
                    "pointer-reborrow"
                } else {
                    "pointer"
                },
            });
            (at, to)
        });
        let p = PointerBorrow {
            node: node.index(),
            from,
            unsized_source,
            reborrow: target,
            record,
        };
        if !self.cx.semantics || self.inf.probing() {
            return self.intern_pointer(at, p);
        }
        self.deferred_borrows.push(DeferredBorrow {
            lazy: None,
            late: None,
            record: at,
            fact: 0,
            under: None,
            borrow: None,
            target: None,
            open: None,
            pointer: Some(p),
        });
    }

    /// Interns pointer coercion `p`'s types, its reborrow's into record
    /// `at`.
    pub(super) fn intern_pointer(&mut self, at: usize, p: PointerBorrow) {
        let from = self.resolve(p.from);
        let source = p.unsized_source.and_then(|source| self.resolve(source));
        if let Some(to) = p.reborrow
            && let (Some(from), Some(to)) = (from, self.resolve(to))
            && let Some(RegionRecord::Coercion {
                actual, expected, ..
            }) = self.regions.get_mut(at)
        {
            (*actual, *expected) = (from, to);
        }
        if let Some((record, to)) = p.record
            && let (Some(source), Some(to)) = (source, self.resolve(to))
            && let Some(RegionRecord::Coercion {
                actual, expected, ..
            }) = self.regions.get_mut(record as usize)
        {
            (*actual, *expected) = (source, to);
        }
    }

    /// Whether the cast of a `from` value to `to` waits for later typing:
    /// a fn item, reference or struct as `_` (`let f: fn(u8) -> u8 = id as
    /// _`, `let b: Box<dyn Tr> = Box::new(x) as _`), an operand of unknown
    /// type as one a coercion may reach (`|key| key as &str`), a raw
    /// pointer whose pointee an inner cast leaves open as one to an object
    /// (`&v as *const _ as *const dyn Tr`), or a value as its own type with
    /// parts still inferred (`vec![] as Vec<_>`).
    pub(super) fn is_open_cast(&mut self, from: T, to: T) -> bool {
        match (self.view(from), self.view(to)) {
            (View::FnItem(..) | View::Reference(..) | View::Adt(..), View::Var(_)) => true,
            (
                View::Var(var),
                View::Reference(..)
                | View::Adt(..)
                | View::Pointer(..)
                | View::Function { .. }
                | View::Array(..)
                | View::ArrayN(..),
            ) => self.inf.var_kind(var) == VarKind::General,
            // The elements may still be inferred.
            (View::Array(..) | View::ArrayN(..), View::Array(..) | View::ArrayN(..)) => true,
            (View::Pointer(_, x), View::Pointer(_, y)) => {
                matches!(self.view(x), View::Var(_)) && self.unsized_tail(y)
            }
            _ => (self.has_vars(from) || self.has_vars(to)) && self.same_structure(from, to),
        }
    }

    /// Whether `from` and `to` are applications of one struct or enum, or
    /// tuples, that may still be the same type.
    pub(super) fn same_structure(&mut self, from: T, to: T) -> bool {
        let related = match (self.view(from), self.view(to)) {
            (View::Adt(a, _), View::Adt(b, _)) => a == b,
            (View::Tuple(..), View::Tuple(..)) => true,
            _ => false,
        };
        related && self.referents_unify(from, to)
    }

    /// Checks the casts later typing decides, in order: rustc checks every
    /// cast after fallback.
    pub(super) fn finish_casts(&mut self) -> TResult<()> {
        self.coercion_casts()?;
        for (node, value, from, to) in std::mem::take(&mut self.open_casts) {
            // What leaves a target unknown is reported, not its cast: a
            // goal on it (`map(keep as _)`), else the value it types.
            if let View::Var(_) = self.view(to) {
                continue;
            }
            self.check_cast(node, value, from, to)?;
            self.coercion_casts()?;
        }
        Ok(())
    }

    /// Meets each cast to a raw pointer whose pointee is still inferred
    /// once the numeric defaults apply as a coercion: rustc checks casts
    /// after fallback, a coercion first (`let p = &n as *const _;` is
    /// `*const u32`, `&5 as *const _` `*const i32`, `inf/`). A pointee a
    /// later use shaped but left open (alloc's `back as *mut _`
    /// dereferenced into `Dropper(&mut *drop_back)` for `&mut [?T]`)
    /// meets the operand's the same way when it unifies, or through the
    /// array's unsizing.
    fn coercion_casts(&mut self) -> TResult<()> {
        for (node, x, y) in std::mem::take(&mut self.coercion_casts) {
            if matches!(self.view(y), View::Var(_)) {
                self.unify(node, x, y)?;
            } else if self.has_vars(y) && self.pending_tail(x, y).is_none() {
                // (An object's open arguments are its pending goals'.)
                let unsizing = match self.referents_unify(x, y) {
                    true => None,
                    false => self.tail_unsizing(x, y),
                };
                match unsizing {
                    Some((pairs, e, f)) => {
                        for (a, b) in pairs {
                            self.unify(node, a, b)?;
                        }
                        self.unify(node, e, f)?;
                    }
                    None => self.unify(node, x, y)?,
                }
            }
        }
        Ok(())
    }

    /// A known borrow `from` that becomes a raw pointer (coerced or cast)
    /// is no lazy one: the semantic view interns it at its node in
    /// writeback order (`let p = &a as *const u32; id(5i8);` and `let p:
    /// *const u32 = &a;` intern `&'1 u32` before `id::<i8>`, a plain `let
    /// p = &a;` after).
    pub(super) fn pointer_borrow(&mut self, from: T) {
        if !self.lazy_borrows.is_empty() {
            let shape = self.inf.shallow(from);
            self.lazy_borrows.remove(&shape);
        }
    }

    /// Coerces safe function pointer `from` to `unsafe` function pointer
    /// type `to` at `node`.
    pub(super) fn unsafe_pointer(&mut self, node: NodeId, from: T, to: T) -> TResult<()> {
        let from = self.inf.as_unsafe(from, &mut self.cx.out.types);
        self.unify(node, from, to)?;
        self.adjust(node, AdjustKind::Equality, to);
        Ok(())
    }

    /// Whether `t` is a raw pointer type, its pointee possibly inferred.
    pub(super) fn is_raw_pointer(&mut self, t: T) -> bool {
        matches!(self.view(t), View::Pointer(..))
    }
}
