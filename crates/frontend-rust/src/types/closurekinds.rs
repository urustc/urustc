//! Which use a closure of too weak a kind fails at (PA24).
//!
//! What a closure's body does with its captures decides its kind, once the
//! body is typed; the callable goals met before are checked then
//! ([`Cx::analyze_captures`]). An adapter holding the closure (`xs.map(move
//! |_| s)`) implements its trait only where the closure is callable enough,
//! so what a later use selects through the adapter fails first: a method
//! called on it does not apply, a `for` over it has no iterator. Else the
//! call the closure is passed to fails, and a bound of the opaque type its
//! body defines only where nothing else does.
//!
//! (rustc fixes the kind to the expected one, and reports the closure's
//! move, E0507.)

use super::Cx;
use super::capture::KIND_MISMATCH;
use super::closure::{ORDINARY, VIA_REFERENCE};
use super::declproof::{PROJECTION_VALIDATED, QUANTIFIED_BODY};
use super::ty::{TyId, TyKind};
use crate::names::{FxMap, NONE};
use crate::syntax::{Kind, NodeId};

/// Where a failure is (unit and offset), and its message.
pub(super) type KindFailure = ((u32, u32), &'static str);

/// How early a failing use is met.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Met {
    Selection,
    Call,
    Opaque,
}

impl Cx<'_> {
    /// Whether closure `id` is no callable of the kind `kind` asks for.
    pub(super) fn lacks_kind(&self, id: u32, kind: u8) -> bool {
        let needed = kind & !(VIA_REFERENCE | ORDINARY);
        self.out.types.closures[id as usize].kind > needed
            || kind & ORDINARY != 0 && needed < 2 && self.out.types.lends(id)
    }

    /// The failure reported of callable goals `needs` (a closure, the kind
    /// needed, and the use's unit and node), some of which fail: the first
    /// body's, there the earliest met.
    pub(super) fn kind_failure(&self, needs: &[(u32, u8, u32, u32)]) -> Option<KindFailure> {
        let lo = |file, node| self.span(file, NodeId::from_index(node)).lo;
        let failing = (needs.iter()).filter(|&&(id, kind, ..)| self.lacks_kind(id, kind));
        let ranked = failing.map(|&(id, kind, file, node)| {
            let at = (file, lo(file, node));
            let body = self.k.defs[self.out.closures.recs[id as usize].def as usize];
            let owner = match body.file {
                NONE => at,
                of => (of, lo(of, body.node)),
            };
            let opaque = || (self.out.opaques.decls.iter()).any(|d| d.source == (file, node));
            let (met, message) = match () {
                _ if kind & VIA_REFERENCE != 0 => (Met::Call, PROJECTION_VALIDATED),
                _ if let Some(message) = self.selects_through(id, file, node) => {
                    (Met::Selection, message)
                }
                // (`match-captures/shared-callback`: `impl Fn(u8) -> u8`
                // for a closure calling an `FnMut`.)
                _ if opaque() => (Met::Opaque, QUANTIFIED_BODY),
                _ => (Met::Call, KIND_MISMATCH),
            };
            (owner, met, at, message)
        });
        let first = ranked.min_by_key(|&(owner, met, at, _)| (owner, met, at));
        first.map(|(.., at, message)| (at, message))
    }

    /// The error of use `node` of unit `file` when it is a method call on,
    /// or a `for` over, a value whose type holds closure `id`.
    fn selects_through(&self, id: u32, file: u32, node: u32) -> Option<&'static str> {
        let ast = &self.k.files[file as usize].ast;
        let (value, message) = match ast.node(NodeId::from_index(node)).kind {
            Kind::MethodCall(id) => (ast.method(id).receiver, self.no_method(file, node)),
            Kind::GenericMethodCall { receiver, .. } => (receiver, self.no_method(file, node)),
            Kind::For { iter, .. } => (iter, PROJECTION_VALIDATED),
            _ => return None,
        };
        let ty = self.out.node_types[file as usize][value.index() as usize];
        (ty != NONE && self.holds_closure(ty, id)).then_some(message)
    }

    /// The words of a picked method that turns out not to apply to the
    /// receiver of method call `node`.
    fn no_method(&self, file: u32, node: u32) -> &'static str {
        let inherent = |def| self.out.inherent.members.contains_key(&def);
        match self.picked_method(file, node).is_some_and(inherent) {
            true => super::method::NO_INHERENT_METHOD,
            false => super::method::NO_METHOD,
        }
    }

    /// Whether type `ty` names closure `id`.
    fn holds_closure(&self, ty: TyId, id: u32) -> bool {
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut stack = vec![ty];
        while let Some(ty) = stack.pop() {
            if seen.insert(ty, ()).is_some() {
                continue;
            }
            let kind = self.out.types.kind(ty);
            if matches!(kind, TyKind::Closure { id: at, .. } if at == id) {
                return true;
            }
            super::variance::push_children(&self.out.types, kind, &mut stack);
        }
        false
    }
}
