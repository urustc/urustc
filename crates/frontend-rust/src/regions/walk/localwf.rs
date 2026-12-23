//! A `let`'s local type well formed at its site before its initializer
//! (PA21): the pairs the quantified predicates of the aggregates the
//! local's type names require of their own regions
//! ([`crate::types::Typed::local_needs`]), each own region a placeholder
//! of one instantiation, each existential (an impl's private lifetime) a
//! variable of its universe, as a use's ([`Walk::use_needs`]), each body
//! owner lifetime its universal (an annotation's, as [`Walk::annotation`]
//! takes a written one). The reference blames such an obligation where
//! the local is declared (its annotation, its pattern, or its initializer
//! when the pattern destructures or borrows), before the value's own use.

use super::Walk;
use crate::names::node_key;
use crate::regions::graph::{self, Rg, STATIC};
use crate::syntax::NodeId;
use crate::types::RNode;
use crate::types::quantified::{EXISTENTIAL, local_slot};
use crate::types::ty::Region;

impl Walk<'_, '_> {
    /// Requires the local needs of the `let` whose pattern is `pat`, or
    /// of the function item path `pat` (its type arguments').
    pub(super) fn local_needs(&mut self, pat: NodeId) {
        let typed = self.rx.typed;
        let Some(needs) = typed.local_needs.get(&node_key(self.file, pat.index())) else {
            return;
        };
        let mut locals: Vec<(u32, Rg)> = Vec::new();
        let mut existentials: Vec<(u32, Rg)> = Vec::new();
        for &(site, long, short) in needs {
            let (RNode::Region(long), RNode::Region(short)) = (long, short) else {
                continue;
            };
            let long = self.local_region(long, &mut locals, &mut existentials);
            let short = self.local_region(short, &mut locals, &mut existentials);
            self.require(long, short, NodeId::from_index(site));
        }
    }

    /// A local need's region: a placeholder, an existential's variable of
    /// the placeholders' universe, an owner lifetime's universal (one the
    /// body has none for `'static`, as [`Walk::annotation`]'s), or
    /// `'static`.
    fn local_region(
        &mut self,
        r: Region,
        locals: &mut Vec<(u32, Rg)>,
        existentials: &mut Vec<(u32, Rg)>,
    ) -> Rg {
        if let Some(i) = local_slot(r, 0) {
            return self.rx.local(i, locals, true);
        }
        if let Some((0, j)) = r.as_bound() {
            return match j < self.rx.g.universals {
                true => graph::universal(j),
                false => STATIC,
            };
        }
        match r.as_var() {
            Some(n) if n > EXISTENTIAL => {
                if let Some(&(_, rg)) = existentials.iter().find(|(m, _)| *m == n) {
                    return rg;
                }
                self.rx.local(0, locals, true);
                let rg = self.rx.g.hidden(self.rx.universe, false);
                existentials.push((n, rg));
                rg
            }
            _ => STATIC,
        }
    }
}
