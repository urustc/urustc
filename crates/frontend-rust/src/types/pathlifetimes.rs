//! Lifetime arguments written on value and struct paths: which segment
//! may carry them and how many a definition takes.

use super::body::Body;
use super::ty::TyKind;
use super::{TResult, Typed};
use crate::names::DefKind;
use crate::syntax::{Kind, NodeId};

pub(super) const OWNER_SEGMENT: &str =
    "lifetime arguments require the selected type or enum path segment";
const MEMBER_SEGMENT: &str = "generic arguments require the type or method segment";
const ENUM_AND_VARIANT: &str = "lifetime arguments cannot occur on both enum and variant";
const NO_LIFETIME_ARGS: &str = "function does not accept lifetime arguments";
pub(super) const LATE_EXPLICIT: &str =
    "explicit lifetime arguments must match early-bound parameters";

impl Typed {
    /// How many of member function `def`'s lifetimes are its impl's or
    /// trait's: its signature binds them first.
    pub fn outer_lifetimes(&self, def: u32) -> u32 {
        let traits = &self.traits;
        match (traits.member_of.get(&def), traits.impl_member.get(&def)) {
            (Some(&t), _) => traits.decls[t as usize].lifetimes,
            (_, Some(&i)) => traits.impls[i as usize].lifetimes,
            _ => self.generics.get(&def).map_or(0, |g| g.outer),
        }
    }

    /// The indices of the early lifetimes function `def` declares itself,
    /// in declaration order. Written lifetime arguments stand for them,
    /// and so do those of an implementation's method for its trait's.
    pub fn own_early(&self, def: u32) -> Vec<u32> {
        if let Some(order) = self.early_order.get(&def) {
            return order.clone();
        }
        let outer = self.outer_lifetimes(def);
        (0u32..)
            .zip(self.generics_of(def).0)
            .filter(|&(at, p)| at >= outer && p.early)
            .map(|(at, _)| at)
            .collect()
    }
}

impl Body<'_, '_> {
    /// Checks the lifetime arguments written on a value or struct path
    /// to `def`: a function's last segment, a struct's own segment, and
    /// either an enum's or its variant's segment, never both; arguments
    /// on any other segment are an error. A function with late-bound
    /// parameters takes exactly its early ones; other definitions take
    /// exactly their parameters.
    pub(super) fn explicit_lifetimes(&mut self, node: NodeId, def: u32) -> TResult<()> {
        let ast = self.ast;
        let Kind::Path { segments, .. } = ast.node(node).kind else {
            return Ok(());
        };
        let segments = ast.list(segments);
        let args = |at: usize| match ast.node(NodeId::from_index(segments[at])).kind {
            Kind::Applied { args, .. } => Some(ast.list(args)),
            _ => None,
        };
        let last = segments.len() - 1;
        let kind = self.cx.k.defs[def as usize].kind;
        // A variant's enum segment may carry its aggregate's arguments,
        // an inherent member's type segment its `Self` type's, a trait
        // member's trait segment the trait's, a primitive constant's
        // prefix (`W::<u16>::MAX`) its alias's.
        let member = self.cx.out.inherent.members.contains_key(&def)
            || self.cx.out.traits.member_of.contains_key(&def)
            || self.cx.primitive_const(def).is_some();
        let owner = ((kind == DefKind::Variant || member) && last > 0).then(|| last - 1);
        for at in 0..last {
            if Some(at) != owner && args(at).is_some_and(|a| !a.is_empty()) {
                return Err(self.error(
                    node,
                    if member {
                        MEMBER_SEGMENT
                    } else {
                        OWNER_SEGMENT
                    },
                ));
            }
        }
        // The member segment writes no arguments in this profile.
        if member {
            return Ok(());
        }
        // rustc's `probe_generic_path_segments`: an enum segment with an
        // argument list (even `::<>`) is the selected one, and the
        // variant's segment may then carry no arguments.
        let written = match (owner.and_then(args), args(last)) {
            (Some(_), Some(a)) if !a.is_empty() => return Err(self.error(node, ENUM_AND_VARIANT)),
            (Some(a), _) | (None, Some(a)) => a,
            (None, None) => return Ok(()),
        };
        // Only the leading lifetimes are lifetime arguments.
        let text = &self.cx.k.files[self.file as usize].text;
        let lifetimes = written
            .iter()
            .take_while(|&&raw| {
                let n = NodeId::from_index(raw);
                matches!(ast.node(n).kind, Kind::Name)
                    && text[ast.node(n).span.range()].starts_with('\'')
            })
            .count();
        let typed = lifetimes != written.len();
        let written = &written[..lifetimes];
        if typed && written.is_empty() {
            return Ok(());
        }
        if written.is_empty() {
            return Ok(());
        }
        let count = written.len();
        let generics_def = match kind {
            DefKind::Variant | DefKind::Constructor | DefKind::Struct => self
                .cx
                .out
                .records
                .variant_of
                .get(&def)
                .map(|&v| {
                    self.cx.out.records.adts[self.cx.out.records.variants[v as usize].adt as usize]
                        .ty
                })
                .and_then(|ty| match self.cx.out.types.kind(ty) {
                    TyKind::Adt { def, .. } => Some(def),
                    _ => None,
                }),
            _ => Some(def),
        };
        let (params, _) = self.cx.out.generics_of(generics_def.unwrap_or(def));
        if kind == DefKind::Function {
            let early = params.iter().filter(|p| p.early).count();
            if params.is_empty() {
                return Err(self.error(node, NO_LIFETIME_ARGS));
            }
            if early != params.len() {
                return match count == early {
                    true => self.lifetimes_beside_late(NodeId::from_index(written[0])),
                    false => Err(self.error(node, LATE_EXPLICIT)),
                };
            }
        }
        if count != params.len() && params.iter().all(|p| p.early) {
            return Err(self.error(node, super::elab::LIFETIME_COUNT));
        }
        Ok(())
    }

    /// Reports the lifetime arguments from `first` on, given to a function
    /// that also has late-bound lifetimes, for the lint
    /// `late_bound_lifetime_arguments`.
    pub(super) fn lifetimes_beside_late(&mut self, first: NodeId) -> TResult<()> {
        let site = super::foreign::UnsafeLint {
            file: self.file,
            def: self.def,
            root: self.root.index(),
            node: first.index(),
            offset: self.ast.node(first).span.lo,
        };
        self.cx
            .site_lint(site, super::SiteLint::LifetimesBesideLate)
    }
}
