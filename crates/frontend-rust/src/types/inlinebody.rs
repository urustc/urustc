//! Inline constants and closures as semantic bodies of their own (PA25,
//! the semantic view's type table, which the constants view prints).
//!
//! The reference types an inline constant `const { .. }` as a body of its
//! own, with its own regions, and its holder meets it through a
//! generalized signature (probes `student.tests/pa25/l211/inline/`,
//! `l211/tyids/`):
//!
//! - An inline constant whose expected type is known as it is typed (an
//!   annotation, a call's parameter, a return type) takes that type
//!   generalized, each free region a bound region in preorder (`&'b00
//!   u8`), then the body's universal alias of each bound region (`&'r
//!   u8`), interned there. The constants view prints the generalized
//!   type.
//! - Otherwise its body's own result comes first (a borrow's value
//!   reaches a fresh result, interned before the borrow); the rest of
//!   its types intern with the holder's writeback, and leaving the
//!   constant writes the holder's node type, then interns the holder's
//!   instance of it (a fresh inference region per free region at the
//!   constant) unless that node type was it, its generalized type, and
//!   the body's universal aliases. The constants view prints the body's
//!   result.
//! - A closure's body is typed as its holder's writeback reaches it: a
//!   called closure's signature generalized, and the body's universal
//!   aliases, first; its type, which its expression hid, once the walk
//!   leaves it.
//!
//! A type without free regions has no such forms. Known differences: the
//! reference interns an inline body's types while typing its holder,
//! before the holder's own writeback types (`l211/inline/a2`), and its
//! closure body's instance and signature forms after the body
//! (`l211/tyids/v10`).

use super::body::Body;
use super::infer::T;
use super::ty::{Region, TyId, TyKind};
use crate::names::node_key;
use crate::syntax::NodeId;

impl Body<'_, '_> {
    /// The generalized type of inline constant `node` whose expected type
    /// `ty` is known as it is typed, with its universal aliases interned
    /// after it.
    pub(super) fn inline_signature(&mut self, node: NodeId, ty: TyId) -> TyId {
        let mut next = 0;
        let general = self.bound_form(ty, 0, &mut next);
        if next > 0 {
            let aliases: Vec<Region> = (0..next)
                .map(|_| self.fresh_region(node, "universal-alias"))
                .collect();
            let _ = self.alias_form(general, &aliases);
        }
        general
    }

    /// Leaving inline constant `node` of result `ty` in the writeback
    /// walk: its holder's instance (unless `instance`, the node's type
    /// the walk interned just now, is it), its generalized type and its
    /// universal aliases.
    pub(super) fn inline_instance(&mut self, node: NodeId, ty: TyId, instance: bool) {
        let mut next = 0;
        if !self.free_regions(ty) {
            return;
        }
        if !instance {
            let _ = self.generalize(node, ty, 0);
        }
        let general = self.bound_form(ty, 0, &mut next);
        let aliases: Vec<Region> = (0..next)
            .map(|_| self.fresh_region(node, "universal-alias"))
            .collect();
        let _ = self.alias_form(general, &aliases);
    }

    /// Records inline constant `node`'s printed type: its known expected
    /// type `t` generalized when the semantic view types it, else
    /// waits for writeback.
    pub(super) fn inline_expected(&mut self, node: NodeId, t: T) -> bool {
        if self.cx.semantics
            && let Some(ty) = self.inf.shallow(t).as_canon()
        {
            let general = self.inline_signature(node, ty);
            let key = node_key(self.file, node.index());
            self.cx.out.inline_types.insert(key, general);
            return true;
        }
        if !self.cx.semantics {
            self.inline_expect.push((node, t));
        }
        false
    }

    /// The semantic view's type of inline constant `node` without a known
    /// expected type whose block has type `t`: a borrow's value reaches
    /// the body's own result, a fresh inference region at the constant
    /// per reference, interned as the writeback walk reaches it (the
    /// reference's `region-coercion` of the body).
    pub(super) fn inline_result(&mut self, node: NodeId, t: T) -> T {
        if !self.cx.semantics {
            return t;
        }
        let result = match self.lazy_referent(t) {
            Some(_) => match self.inferred_reference(node, node, t) {
                Some(own) => {
                    self.sem.inline_own.insert(node.index(), ());
                    own
                }
                None => t,
            },
            None => t,
        };
        self.inline_expect.push((node, result));
        self.sem.inline_exits.push((node.index(), result));
        result
    }

    /// Whether `let` initializer `init` of type `value` is an inline
    /// constant whose result is its own (a borrow's fresh result, or a
    /// tuple of its elements' coercion targets): the local takes it
    /// without a copy of its own. An aggregate's result is the local's
    /// copy (probes `a1`, `a3`, `b4`).
    pub(super) fn inline_initializer(&mut self, init: NodeId, value: T) -> bool {
        self.cx.semantics
            && matches!(
                self.ast.node(init).kind,
                crate::syntax::Kind::Block {
                    flavor: crate::syntax::BlockFlavor::Const,
                    ..
                }
            )
            && (self.sem.inline_own.contains_key(&init.index())
                || matches!(self.view(value), super::infer::View::Tuple(_)))
    }

    /// Entering called closure `id` in the writeback walk: its signature
    /// generalized, then its body's universal aliases, part by part (the
    /// reference types the closure's body under that signature).
    pub(super) fn closure_enter(&mut self, id: u32) {
        let sig = self.closure_sig(id);
        let Some(sig) = self.resolve(sig) else {
            return;
        };
        let TyKind::Function { params, result, .. } = self.cx.out.types.kind(sig) else {
            return;
        };
        let mut parts: Vec<TyId> = self.cx.out.types.list(params).to_vec();
        parts.push(result);
        if !parts.iter().any(|&p| self.free_regions(p)) {
            return;
        }
        let mut next = 0;
        let general: Vec<TyId> = parts
            .into_iter()
            .map(|p| self.bound_form(p, 0, &mut next))
            .collect();
        let aliases: Vec<Region> = (0..next)
            .map(|_| self.fresh_region(self.root, "universal-alias"))
            .collect();
        for g in general {
            let _ = self.alias_form(g, &aliases);
        }
    }

    /// Whether closure `id`'s type lists as the writeback walk enters it,
    /// before its body's types: its signature, as far as it is known,
    /// names no free region (nothing interned) and its body holds no
    /// inline constant typed on exit. The reference types a closure as a
    /// body of its own as its holder's writeback begins (`let f: fn(u8)
    /// -> u8 = |x| { let t = (x, 1u64); t.0 };` lists the closure before
    /// `(u8, u64)`), after the inline constants it holds, typed as their
    /// checks end (`l211/open/io2`); the walk lists the others as it
    /// leaves them.
    pub(super) fn closure_listed_on_entry(&mut self, id: u32) -> bool {
        self.closure_listing(id) == Some(true)
    }

    /// [`Body::closure_listed_on_entry`], or `None` while the signature's
    /// open parts may still decide it (a free region it names already
    /// decides it).
    fn closure_listing(&mut self, id: u32) -> Option<bool> {
        if self.sem.closure_inline.contains_key(&id) {
            return Some(false);
        }
        let sig = self.closure_sig(id);
        let mut regions = Vec::new();
        let complete = self.inf.regions_in(sig, &self.cx.out.types, &mut regions);
        match regions.iter().any(|&r| free(r, 0)) {
            true => Some(false),
            false => complete.then_some(true),
        }
    }

    /// Lists the hidden closures whose types the writeback walk would
    /// list on entry ([`Body::closure_listed_on_entry`]) before a typing
    /// resolution interns a borrowed value holding them: the reference
    /// lists them as the holder's writeback begins, before the borrowed
    /// array of closures coerced to function pointers that this body
    /// interns as it checks the borrow's coercion (`audit143/joins/a19`:
    /// `ap(&[|x| x, |x| x + 1])`).
    /// A closure decided to list on exit moves to
    /// [`closure_late`](super::semantic::Pending::closure_late), so each
    /// is decided once.
    pub(super) fn list_pending_closures(&mut self) {
        let pending = std::mem::take(&mut self.sem.closure_exits);
        let mut kept = Vec::with_capacity(pending.len());
        for (node, id, ty) in pending {
            match self.closure_listing(id) {
                Some(true) => self.closure_exit(id, ty),
                Some(false) => self.sem.closure_late.push((node, id, ty)),
                None => kept.push((node, id, ty)),
            }
        }
        self.sem.closure_exits = kept;
    }

    /// Leaving closure `id` of type `ty` in the writeback walk: its
    /// signature, then its type, which its expression hid.
    pub(super) fn closure_exit(&mut self, id: u32, ty: TyId) {
        let sig = self.closure_sig(id);
        let _ = self.resolve(sig);
        let kind = self.cx.out.types.kind(ty);
        let _ = self.cx.out.types.intern(kind);
    }

    /// Whether `ty` names a region that is neither `'static` nor bound.
    fn free_regions(&self, ty: TyId) -> bool {
        let types = &self.cx.out.types;
        if !types.has_regions(ty) {
            return false;
        }
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            match types.kind(t) {
                TyKind::Reference {
                    region, referent, ..
                } => {
                    if free(region, 0) {
                        return true;
                    }
                    stack.push(referent);
                }
                TyKind::Adt { args, targs, .. } => {
                    if types
                        .list(args)
                        .iter()
                        .any(|&r| free(Region::from_raw(r), 0))
                    {
                        return true;
                    }
                    stack.extend_from_slice(types.list(targs));
                }
                TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
                TyKind::Array { elem, .. } | TyKind::Slice(elem) => stack.push(elem),
                _ => {}
            }
        }
        false
    }

    /// `ty` with each free region, in preorder, the next bound region of
    /// depth `depth`; types intern bottom-up.
    fn bound_form(&mut self, ty: TyId, depth: u32, next: &mut u32) -> TyId {
        self.map_free(ty, &mut |_, _| {
            let bound = Region::bound(depth, *next);
            *next += 1;
            bound
        })
    }

    /// Generalized `ty` with each bound region `bound:0:k` its alias
    /// `aliases[k]`.
    fn alias_form(&mut self, ty: TyId, aliases: &[Region]) -> TyId {
        self.map_bound(ty, aliases)
    }

    fn map_bound(&mut self, ty: TyId, aliases: &[Region]) -> TyId {
        let types = &mut self.cx.out.types;
        let at = |r: Region| match r.as_bound() {
            Some((0, k)) => aliases.get(k as usize).copied().unwrap_or(r),
            _ => r,
        };
        match types.kind(ty) {
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => {
                let referent = self.map_bound(referent, aliases);
                self.cx.out.types.intern(TyKind::Reference {
                    mutable,
                    region: at(region),
                    referent,
                })
            }
            TyKind::Adt { def, args, targs } => {
                let raws: Vec<u32> = types
                    .list(args)
                    .iter()
                    .map(|&r| at(Region::from_raw(r)).raw())
                    .collect();
                let items: Vec<TyId> = types.list(targs).to_vec();
                let items: Vec<TyId> = items
                    .into_iter()
                    .map(|t| self.map_bound(t, aliases))
                    .collect();
                let types = &mut self.cx.out.types;
                let (args, targs) = (types.intern_list(&raws), types.intern_list(&items));
                types.intern(TyKind::Adt { def, args, targs })
            }
            TyKind::Tuple(items) => {
                let items: Vec<TyId> = types.list(items).to_vec();
                let items: Vec<TyId> = items
                    .into_iter()
                    .map(|t| self.map_bound(t, aliases))
                    .collect();
                self.cx.out.types.tuple(&items)
            }
            TyKind::Slice(elem) => {
                let elem = self.map_bound(elem, aliases);
                self.cx.out.types.intern(TyKind::Slice(elem))
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let elem = self.map_bound(elem, aliases);
                self.cx.out.types.intern(TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                })
            }
            _ => ty,
        }
    }

    /// `ty` with each free region (in preorder) mapped by `f`; types
    /// intern bottom-up.
    fn map_free(&mut self, ty: TyId, f: &mut dyn FnMut(&mut Self, Region) -> Region) -> TyId {
        let types = &mut self.cx.out.types;
        match types.kind(ty) {
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => {
                let region = match free(region, 0) {
                    true => f(self, region),
                    false => region,
                };
                let referent = self.map_free(referent, f);
                self.cx.out.types.intern(TyKind::Reference {
                    mutable,
                    region,
                    referent,
                })
            }
            TyKind::Adt { def, args, targs } => {
                let raws: Vec<u32> = types.list(args).to_vec();
                let items: Vec<TyId> = types.list(targs).to_vec();
                let raws: Vec<u32> = raws
                    .into_iter()
                    .map(|raw| {
                        let r = Region::from_raw(raw);
                        match free(r, 0) {
                            true => f(self, r).raw(),
                            false => raw,
                        }
                    })
                    .collect();
                let items: Vec<TyId> = items.into_iter().map(|t| self.map_free(t, f)).collect();
                let types = &mut self.cx.out.types;
                let (args, targs) = (types.intern_list(&raws), types.intern_list(&items));
                types.intern(TyKind::Adt { def, args, targs })
            }
            TyKind::Tuple(items) => {
                let items: Vec<TyId> = types.list(items).to_vec();
                let items: Vec<TyId> = items.into_iter().map(|t| self.map_free(t, f)).collect();
                self.cx.out.types.tuple(&items)
            }
            TyKind::Slice(elem) => {
                let elem = self.map_free(elem, f);
                self.cx.out.types.intern(TyKind::Slice(elem))
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let elem = self.map_free(elem, f);
                self.cx.out.types.intern(TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                })
            }
            _ => ty,
        }
    }
}

/// Whether region `r` is free at binder depth `depth`: not `'static` and
/// not bound below it.
fn free(r: Region, depth: u32) -> bool {
    r != Region::STATIC && r.as_bound().is_none_or(|(d, _)| d >= depth)
}
