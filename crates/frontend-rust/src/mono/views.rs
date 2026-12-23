//! An object's views (PA46): the fixed form of its vtables in a crate
//! that is compiled apart from its dependents.
//!
//! A whole program's vtable ends with the upcast tables its functions
//! demand, in demand order. Crates compiled apart must agree on a table
//! before any upcast is known, so theirs ends with the table of each
//! supertrait application of the object's principal, in the order the
//! slots' walk meets them. A supertrait's table is a view of the
//! object's: some of its slots, then its own supertraits' tables. One
//! whose view has no slot (a marker's) needs no table: any will do.

use super::object::Slot;
use crate::names::{FxMap, NONE};
use crate::types::ty::{List, TyId};

/// The slots a trait application of an object's closure selects from the
/// object's, and its supertraits' tables.
#[derive(Clone, Debug)]
pub struct View {
    /// The application: the trait and its arguments
    /// ([`Slot::args`]).
    pub trait_def: u32,
    pub args: List,
    /// The object's slots its table has, by index.
    pub slots: Vec<u32>,
    /// The views whose tables follow its slots.
    pub supers: Vec<u32>,
}

impl View {
    /// An object's without a principal (`dyn Send`).
    pub(super) const NONE: View = View {
        trait_def: NONE,
        args: List::EMPTY,
        slots: Vec::new(),
        supers: Vec::new(),
    };
}

/// A trait application of an object's closure: its trait and arguments.
pub(super) type App = (u32, List);

/// The applications rustc's supertrait walk pops from a stack, from
/// `start` (each application marked when pushed): their indices in
/// `apps`, whose supertraits' are `supers`.
pub(super) fn walk(apps: &[App], supers: &[Vec<u32>], start: usize) -> Vec<usize> {
    let mut seen = vec![apps[start]];
    let mut stack = vec![start];
    let mut order = Vec::new();
    while let Some(i) = stack.pop() {
        order.push(i);
        for &j in supers.get(i).map_or(&[][..], Vec::as_slice) {
            let app = apps[j as usize];
            if !seen.contains(&app) {
                seen.push(app);
                stack.push(j as usize);
            }
        }
    }
    order
}

/// The views of an object with the closure `apps` and the slots `layout`:
/// its own first, then those of its supertraits with a slot.
pub(super) fn views(apps: &[App], supers: &[Vec<u32>], layout: &[Slot]) -> Vec<View> {
    let mut ranges: FxMap<App, (u32, u32)> = FxMap::default();
    for (at, slot) in (0u32..).zip(layout) {
        let range = ranges.entry(apps[slot.app as usize]).or_insert((at, at));
        range.1 = at + 1;
    }
    let mut views: Vec<(View, Vec<usize>)> = Vec::new();
    let mut of: FxMap<App, u32> = FxMap::default();
    for start in walk(apps, supers, 0) {
        let order = walk(apps, supers, start);
        let slots = order.iter().filter_map(|&i| ranges.get(&apps[i]));
        let slots: Vec<u32> = slots.flat_map(|&(from, to)| from..to).collect();
        if start != 0 && slots.is_empty() {
            continue;
        }
        let (trait_def, args) = apps[start];
        of.insert(apps[start], views.len() as u32);
        let view = View {
            trait_def,
            args,
            slots,
            supers: Vec::new(),
        };
        views.push((view, order));
    }
    let known = |i: &usize| of.get(&apps[*i]).copied();
    (views.into_iter())
        .map(|(view, order)| View {
            supers: order[1..].iter().filter_map(known).collect(),
            ..view
        })
        .collect()
}

impl super::Mono {
    /// The view of object `from` that object `to` is upcast to: `from`'s
    /// own for the same principal or one without slots. `None` when `to`
    /// is no supertrait's.
    pub fn upcast_view(&self, from: TyId, to: TyId) -> Option<u32> {
        let (views, target) = (self.views.get(&from)?, self.views.get(&to)?.first()?);
        if target.slots.is_empty() {
            return Some(0);
        }
        let same = |view: &View| (view.trait_def, view.args) == (target.trait_def, target.args);
        views.iter().position(same).map(|at| at as u32)
    }

    /// Where view 0 of object `from` holds the table of its view `view`,
    /// counted from its slots' start.
    pub fn view_entry(&self, from: TyId, view: u32) -> Option<u64> {
        let own = self.views.get(&from)?.first()?;
        let at = own.supers.iter().position(|&held| held == view)?;
        Some((own.slots.len() + at) as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::{NONE, Slot, View, views};
    use crate::types::ty::List;

    /// `trait A: M + B + C`, `trait B: D`, `trait C: D`, `M` a marker.
    #[test]
    fn a_supertrait_shares_its_objects_slots() {
        let apps = [0, 1, 2, 3, 4].map(|def| (def, List::EMPTY));
        let supers = [vec![1, 2, 3], vec![], vec![4], vec![4], vec![]];
        // The walk pops C, D, then B, M.
        let layout = [(10, 0), (11, 3), (12, 4), (13, 4), (14, 2)].map(|(method, app)| Slot {
            method,
            app,
            args: List::EMPTY,
            output: NONE,
        });
        let found = views(&apps, &supers, &layout);
        let shown = |view: &View| (view.trait_def, view.slots.clone(), view.supers.clone());
        assert_eq!(
            found.iter().map(shown).collect::<Vec<_>>(),
            [
                (0, vec![0, 1, 2, 3, 4], vec![1, 2, 3]),
                (3, vec![1, 2, 3], vec![2]),
                (4, vec![2, 3], vec![]),
                (2, vec![4, 2, 3], vec![2]),
            ]
        );
    }
}
