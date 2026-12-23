//! Associated constant uses: what a use of a generic associated
//! constant requires of the body's regions.
//!
//! A constant's value carries no signature to relate, but its use is
//! still an instance of its item (rustc's `instantiate_value_path`): its
//! lifetimes are fresh, its type arguments type checking's with fresh
//! regions, its user `Self` type and written trait arguments relate to
//! them at the path ([`Walk::user_types`]), or at the block of the body
//! whose own value it is ([`Walk::const_site`]), its impl header is well
//! formed at the path, and its outlives predicates and trait selections
//! ([`Walk::use_needs`]) hold at the body block (the reference blames a
//! constant's unpaid lifetime bound there,
//! `constants/pattern/lowir/lifetime-bound-debt`). A pattern constant is
//! the same use, reached through the selected pattern its expansion keeps
//! the use's node in.

use super::Walk;
use crate::names::{DefKind, FxMap, NONE, node_key};
use crate::regions::graph::{self, Graph, Rg};
use crate::regions::rty::{self, RTy};
use crate::syntax::{BlockFlavor, Kind, NodeId};
use crate::types::ty::{self, Region, TyKind};

impl Walk<'_, '_> {
    /// Requires what the associated constant use at `node` (if it is one)
    /// requires of its lifetimes; returns the use's regions for the
    /// constant's own lifetimes.
    pub(super) fn const_use(&mut self, node: NodeId, pattern: bool) -> Vec<Rg> {
        self.const_use_args(node, pattern).0
    }

    /// [`Walk::const_use`] with the use's type arguments under fresh
    /// regions.
    fn const_use_args(&mut self, node: NodeId, pattern: bool) -> (Vec<Rg>, ty::List) {
        let typed = self.rx.typed;
        let Some(&(def, args)) = typed.const_uses.get(&node_key(self.file, node.index())) else {
            return (Vec::new(), ty::List::EMPTY);
        };
        let count = typed.generics_of(def).0.len();
        let full: Vec<Rg> = (0..count).map(|_| self.var()).collect();
        let targs = self.fresh_list(args);
        let site = match pattern {
            true => self.own_body(),
            false => self.const_site(node),
        };
        if site != node {
            // Its type arguments are given at the body's block.
            for item in self.rx.rt.list(targs).to_vec() {
                let g = &mut self.rx.g;
                (self.rx.rt).visit(item, 0, &mut |r, _| {
                    rty::rg(r).into_iter().for_each(|rg| g.unshare(rg))
                });
            }
        }
        let preds = self.const_preds(def);
        let root = self.root;
        let mut pairs = Vec::new();
        // A type's outlives predicate is required at the path (the
        // reference's `type-outlives` source, as a function item's;
        // `rigid-pattern-context/unpaid-outlives`), a lifetime's at the
        // body block.
        for at in preds.0..preds.1 {
            let site = match self.rx.decls.preds[at as usize].subject {
                Ok(_) => root,
                Err(_) => node,
            };
            self.rx
                .predicate_pairs((at, at + 1), &full, targs, &mut pairs);
            for (long, short) in pairs.drain(..) {
                self.require(long, short, site);
            }
        }
        let edges = self.rx.g.edges.len() as u32;
        self.use_needs(node, &full, targs);
        let end = self.rx.g.edges.len() as u32;
        // A trait constant's selected impl header is the use's own
        // requirement (`trait-lifetime-debt`); an inherent one's
        // where-clauses are its initializer's premises.
        let inherent = !typed.traits.member_of.contains_key(&def);
        if end > edges && inherent {
            self.rx.premise_tests.push(Premise {
                edges: edges..end,
                file: self.file,
                node: node.index(),
                def,
                pattern,
            });
        }
        self.local_needs(node);
        self.header_wf(node, def, &full, targs);
        self.user_types((node, site), def, &full, targs);
        (full, targs)
    }

    /// Where the lifetimes that the path of constant use `node` gives are
    /// required: at the path, but
    ///
    /// - the constant that is the own value of a function's or a closure's
    ///   body, through plain blocks and a `return` alone, is typed as that
    ///   body is, at whose block they are, and
    /// - an initializer's constant of a type parameter has what the owner's
    ///   bounds state, as the initializer as a whole does.
    fn const_site(&mut self, node: NodeId) -> NodeId {
        let body = self.own_body();
        if body == self.root && self.owner.is_none_or(|def| !self.is_function(def)) {
            return match self.of_parameter(node) {
                true => body,
                false => node,
            };
        }
        if self.own_value.0 != body.index() {
            let mut at = body;
            while let Kind::Group(inner)
            | Kind::Return(Some(inner))
            | Kind::Block {
                tail: Some(inner),
                flavor: BlockFlavor::Plain,
                ..
            } = self.ast.node(at).kind
            {
                at = inner;
            }
            self.own_value = (body.index(), at.index());
        }
        match self.own_value.1 == node.index() {
            true => body,
            false => node,
        }
    }

    /// The innermost body being walked: a closure's, or the function's or
    /// initializer's itself.
    fn own_body(&self) -> NodeId {
        let closure = (self.rx.g.scope_node(self.scope.0)).filter(|_| self.scope.1 != NONE);
        match closure.map(|n| self.ast.node(NodeId::from_index(n)).kind) {
            Some(Kind::Closure { body, .. }) => body,
            _ => self.root,
        }
    }

    fn is_function(&self, def: u32) -> bool {
        matches!(self.rx.k.defs[def as usize].kind, DefKind::Function)
    }

    /// Whether constant use `node` is of a trait's constant for a type
    /// parameter.
    fn of_parameter(&self, node: NodeId) -> bool {
        let typed = self.rx.typed;
        let key = node_key(self.file, node.index());
        (typed.const_uses.get(&key)).is_some_and(|&(def, args)| {
            typed.traits.member_of.contains_key(&def)
                && (typed.types.list(args).first())
                    .is_some_and(|&t| matches!(typed.types.kind(t), TyKind::Param { .. }))
        })
    }

    /// The use's regions for the body's `aliases` when `node` is a
    /// constant's use whose path gives its trait's lifetimes, `own`.
    pub(super) fn constant_aliases(
        &mut self,
        node: NodeId,
        aliases: &[Rg],
        own: impl Fn(usize) -> Option<Rg>,
    ) -> Option<Renamed> {
        let key = node_key(self.file, node.index());
        let &(def, _) = self.rx.typed.const_uses.get(&key)?;
        let count = self.rx.typed.generics_of(def).0.len();
        let site = self.const_site(node);
        (count > 0 && site != self.root).then(|| Renamed {
            site,
            own: (0..count).filter_map(own).collect(),
            aliases: (aliases.iter().copied())
                .zip((0..).map(graph::universal))
                .collect(),
            regions: FxMap::default(),
        })
    }

    /// `ty`, type checking's type of the constant use at `node`, with
    /// the body's lifetimes named by their aliases where it is the
    /// body's value.
    pub(super) fn aliased_type(&mut self, node: NodeId, ty: RTy) -> RTy {
        match self.const_site(node) == self.root {
            true => self.alias_universals(ty),
            false => ty,
        }
    }

    /// The type of the use at `node` of associated constant `def` whose
    /// type names its lifetimes or type parameters: its declared type under
    /// the use's regions for them and the use's type arguments. rustc types
    /// the path by the impl's `Self` under fresh regions, which the written
    /// prefix constrains (`OptIdx::NONE` of `impl<'id> OptIdx<'id>` is an
    /// `OptIdx<'?0>` in any body); type checking's type keeps the impl's
    /// lifetimes, which are not the body's of their index, and the regions
    /// of an inferred argument are any value's. A type that names
    /// projections is the one normalized at the use ([`Walk::use_sig`]).
    pub(super) fn own_const_type(&mut self, node: NodeId, def: u32) -> Option<RTy> {
        let typed = self.rx.typed;
        if !typed.inherent_headers.contains_key(&def) && !typed.traits.member_of.contains_key(&def)
        {
            return None;
        }
        let declared = typed.def_type(def)?;
        let projected = typed.types.has_projections(declared);
        let regions = typed.types.has_regions(declared);
        if !projected && !regions && !typed.types.has_params(declared) {
            return None;
        }
        // Another crate's constant lists none of its lifetimes.
        if regions && typed.generics_of(def).0.is_empty() && self.rx.k.imported.contains(def) {
            return None;
        }
        let (full, targs) = self.const_use_args(node, false);
        if projected {
            if let Some(given) = self.use_sig(node, &full, targs)
                && let TyKind::Function { result, .. } = self.rx.rt.kind(given)
            {
                return Some(self.aliased_type(node, result));
            }
            // Normalized by arguments that take no slots: type
            // checking's type.
            let ty = self.node_type(node);
            if !self.rx.rt.t.has_projections(ty) {
                return Some(self.aliased_type(node, ty));
            }
        }
        let mut region = |r: Region, depth: u32| match r.as_bound() {
            Some((d, j)) if d == depth => full.get(j as usize).map_or(r, |&rg| rty::region(rg)),
            _ => r,
        };
        let mut ty = self.rx.rt.import(&typed.types, declared, &mut region);
        if targs != ty::List::EMPTY {
            let items: Vec<RTy> = self.rx.rt.t.list(targs).to_vec();
            ty = self.rx.rt.t.subst(
                ty,
                ty::Subst {
                    regions: None,
                    types: &items,
                },
            );
        }
        Some(ty)
    }

    /// The predicate templates of constant `def`, declared on first use.
    fn const_preds(&mut self, def: u32) -> (u32, u32) {
        if let Some(&preds) = self.rx.decls.consts.get(&def) {
            return preds;
        }
        let typed = self.rx.typed;
        let preds = self.rx.declare_predicates(typed.generics_of(def).1);
        self.rx.decls.consts.insert(def, preds);
        preds
    }

    /// A selected pattern's node that is a constant use not yet seen
    /// (an expanded constant's patterns all keep its node).
    pub(super) fn pattern_const(&mut self, node: u32) {
        if node == self.const_pat {
            return;
        }
        let key = node_key(self.file, node);
        if self.rx.typed.const_uses.contains_key(&key) {
            self.const_pat = node;
            let _ = self.const_use(NodeId::from_index(node), true);
        }
    }
}

/// The regions of one constant use for its body's lifetimes, equal to them
/// where the path gives them.
pub(super) struct Renamed {
    site: NodeId,
    /// The use's regions for the constant's own lifetimes.
    own: Vec<Rg>,
    /// The lifetime each alias of the body is of.
    aliases: FxMap<Rg, Rg>,
    regions: FxMap<Rg, Rg>,
}

impl Renamed {
    /// Requirement `pair` of the use, which equates one of the constant's
    /// own lifetimes to the body's where the path gives it.
    pub(super) fn given(&mut self, g: &mut Graph, (long, short): (Rg, Rg)) -> (Rg, Rg) {
        match (self.own.contains(&long), self.own.contains(&short)) {
            (true, false) => (long, self.region(g, short)),
            (false, true) => (self.region(g, long), short),
            _ => (long, short),
        }
    }

    /// `rg`, or the use's region for the lifetime it is an alias of.
    fn region(&mut self, g: &mut Graph, rg: Rg) -> Rg {
        let Some(&given) = self.aliases.get(&rg) else {
            return rg;
        };
        let site = self.site.index();
        *self.regions.entry(rg).or_insert_with(|| {
            let own = g.var();
            g.require(given, own, site);
            g.require(own, given, site);
            own
        })
    }
}

/// An associated constant use's selection requirements: its edges, its
/// node and constant, and whether a pattern reads it.
#[derive(Clone, Debug)]
pub struct Premise {
    pub edges: std::ops::Range<u32>,
    pub file: u32,
    pub node: u32,
    pub def: u32,
    pub pattern: bool,
}

impl crate::regions::Rx<'_> {
    /// Where a failure through a premise requirement on `path` is
    /// reported, if one is on it: a pattern's at the constant's
    /// initializer (whose value the pattern needs), others at the
    /// innermost inline constant holding the use, else at the body
    /// ([`NONE`]: the caller's default).
    pub(crate) fn premise_site(&self, path: &[u32]) -> Option<u32> {
        let p = self
            .premise_tests
            .iter()
            .find(|p| path.iter().any(|k| p.edges.contains(k)))?;
        let typed = self.typed;
        if p.pattern
            && let Some(init) = typed.initializers.iter().find(|i| i.def == p.def)
        {
            return Some(init.value.1);
        }
        let ast = &self.k.files[p.file as usize].ast;
        let span = |n: u32| ast.node(NodeId::from_index(n)).span;
        let at = span(p.node);
        let inline = typed
            .inline_sites
            .iter()
            .filter(|s| s.file == p.file && s.node != p.node)
            .filter(|s| {
                let sp = span(s.node);
                sp.lo <= at.lo && at.hi <= sp.hi
            })
            .min_by_key(|s| {
                let sp = span(s.node);
                sp.hi - sp.lo
            });
        Some(inline.map_or(NONE, |s| s.node))
    }
}
