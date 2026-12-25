//! The lifetimes of hidden types in published signatures.
//!
//! A function with an opaque result publishes its signature with the
//! hidden type in place ([`crate::metadata`]'s version 26), and a client
//! relates the lifetimes it finds there: a future over `x: &'a u8` holds
//! `'a`'s loans while it lives, whichever crate's it is. Bound checking
//! records a hidden type with its regions erased, so the defining body's
//! check states each one's choice (rustc's member constraints,
//! [`super::member`]): one of the opaque type's captured lifetimes, over
//! its owner's `bound(0, k)`, or `'static`. An `async fn`'s future holds
//! its parameters, whose written types name theirs.
//!
//! A slot is a region of the hidden type not bound inside it, in
//! preorder. Type checking names some types without theirs: a closure
//! has one per region of its fields ([`rty::env_regions`]), a struct
//! expression's aggregate one per lifetime parameter.

use super::facts::Retained;
use super::rty;
use crate::names::NONE;
use crate::types::Typed;
use crate::types::regionfold::{RegionFold, fold_regions};
use crate::types::ty::{List, Region, TyKind, Types};

/// The slots of each opaque declaration's hidden type.
pub type Slots = Vec<(u32, Vec<Region>)>;

impl Retained {
    /// States the hidden types' lifetimes the bodies' checks chose, for a
    /// crate that publishes its signatures.
    pub fn state_hidden(&mut self, typed: &mut Typed) {
        let mut slots = std::mem::take(&mut self.hidden);
        for future in typed.async_fns.values() {
            let mut own = Vec::new();
            rty::visit_env(&typed.types, future.closure, &mut |r| own.push(r));
            slots.push((future.opaque, own));
        }
        for (id, slots) in slots {
            let hidden = typed.opaques.decls[id as usize].hidden;
            if hidden == NONE {
                continue;
            }
            let mut fill = Fill {
                rt: &self.rt,
                slots: &slots,
                at: 0,
            };
            let filled = fold_regions(&mut typed.types, hidden, 0, &mut fill);
            let met = fill.at == slots.len();
            let stated = if met { filled } else { NONE };
            typed.opaques.regional.insert(id, stated);
        }
    }
}

/// A type taking its slots' regions in order.
struct Fill<'a> {
    rt: &'a rty::RTypes,
    slots: &'a [Region],
    at: usize,
}

impl RegionFold for Fill<'_> {
    /// The region of the next slot, or `r` bound inside the type. Slots
    /// past the last are counted: such a type is not stated.
    fn region(&mut self, r: Region, depth: u32) -> Region {
        match r.as_bound() {
            Some((d, _)) if d < depth => r,
            _ => {
                self.at += 1;
                let chosen = self.slots.get(self.at - 1).copied().unwrap_or(r);
                match chosen.as_bound() {
                    Some((0, k)) => Region::bound(depth, k),
                    _ => chosen,
                }
            }
        }
    }

    /// `args`, or an erased region for each type checking named the
    /// type without.
    fn named(&self, types: &mut Types, kind: TyKind, args: List) -> List {
        let count = match kind {
            _ if args != List::EMPTY => return args,
            TyKind::Closure { id, .. } => rty::env_regions(types, id),
            TyKind::Adt { def, .. } => (self.rt.adt_lifetimes.get(&def)).map_or(0, |&n| n as usize),
            TyKind::FnItem { def, .. } => {
                (self.rt.fn_lifetimes.get(&def)).map_or(0, |&n| n as usize)
            }
            _ => 0,
        };
        types.intern_list(&vec![Region::STATIC.raw(); count])
    }
}
