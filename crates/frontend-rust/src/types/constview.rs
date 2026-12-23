//! The constants view's values (PA25), collected once typing ends.
//!
//! `--emit-constants` prints the value graph of a checked crate: each
//! closed initializer's value, the values its bodies' promoted borrows
//! keep, its inline constants' values and the associated constant
//! instances its bodies name. The constant evaluator ([`super::discr`])
//! computes them here, while the typer's facts are indexed, and the view
//! ([`crate::constants`]) selects and prints them after the remaining
//! checks: which borrows are promoted is PA15's decision.
//!
//! - Closed initializers are those `evaluate_initializers` solved (a
//!   `static mut`'s too, evaluated here).
//! - Each borrow's operand is evaluated on its own, so a promotion's
//!   value has its own allocations, as the reference's promoted bodies
//!   do. The evaluation is only run for the view.
//! - The associated instances are the closed ones typing selected
//!   ([`super::assocconst`]), by constant.

use super::discr::{Arena, Solved, Value};
use super::ty::{List, TyId, TyKind};
use super::{Cx, Fact};
use crate::names::{DefKind, FxMap, NONE, node_key};
use crate::syntax::{ItemKind, Kind, NodeId, UnOp};

/// An inline constant: its block, its parent's node, its type, its
/// status and its value, if it is checked and the evaluator computes it.
#[derive(Clone, Copy, Debug)]
pub struct InlineConst {
    pub file: u32,
    pub node: u32,
    pub parent: u32,
    pub ty: TyId,
    pub status: super::inlineconst::InlineStatus,
    /// An instance's callable type ([`NONE`] otherwise): a template the
    /// evaluator computes once, reported at that instance.
    pub instance: TyId,
    pub value: Option<Value>,
}

/// A named declaration: a function, constant or static.
#[derive(Clone, Copy, Debug)]
pub struct Decl {
    pub def: u32,
    pub kind: &'static str,
    /// A function's signature, or the item's declared type.
    pub ty: TyId,
    pub is_const: bool,
    pub status: &'static str,
}

/// The values the constants view prints.
#[derive(Default)]
pub struct ConstData {
    /// The named declarations in definition order.
    pub decls: Vec<Decl>,
    pub arena: Arena,
    /// Each closed free constant's and static's value, by definition.
    pub values: FxMap<u32, Value>,
    /// Each evaluated borrow operand's value, by the operand's node key.
    pub operands: FxMap<u64, Value>,
    /// The inline constants, in source order.
    pub inline: Vec<InlineConst>,
    /// The associated-value rows' facts ([`super::assocrows`]).
    pub assoc: super::assocrows::AssocFacts,
}

impl Cx<'_> {
    /// Collects the view's values; `solved` holds the initializers'.
    pub(super) fn collect_constants(&self, solved: &mut Solved) -> ConstData {
        let mut data = ConstData::default();
        let bodied: FxMap<u32, ()> = self.out.functions.iter().map(|f| (f.def, ())).collect();
        for def in 0..self.k.defs.len() as u32 {
            if let Some(decl) = self.declaration(def, &bodied) {
                data.decls.push(decl);
            }
            let d = &self.k.defs[def as usize];
            if !matches!(d.kind, DefKind::Const | DefKind::Static)
                || d.file == NONE
                || !self.is_item_def(def)
                || self.const_owner(def).is_some()
            {
                continue;
            }
            let value = match self.item_of(def) {
                (
                    file,
                    _,
                    crate::syntax::Item {
                        kind:
                            ItemKind::Static {
                                mutable: true,
                                value: Some(value),
                                ..
                            },
                        ..
                    },
                ) => self.evaluate_node(solved, file, value, true),
                _ => solved.value_of(def),
            };
            if let Some(value) = value {
                data.values.insert(def, value);
            }
        }
        let borrowed = |&(_, fact): &(u64, Fact)| {
            matches!(
                fact,
                Fact::Method {
                    derefs: 0,
                    borrow: 1,
                    ..
                }
            )
        };
        for file in 0..self.k.files.len() as u32 {
            let ast = &self.k.files[file as usize].ast;
            let types = &self.out.node_types[file as usize];
            for index in 0..ast.nodes().len() as u32 {
                if types.get(index as usize).is_none_or(|&t| t == NONE) {
                    continue;
                }
                let node = NodeId::from_index(index);
                let operand = match ast.node(node).kind {
                    Kind::Unary {
                        op: UnOp::Borrow,
                        operand,
                    } => operand,
                    // A shared autoref borrows its receiver.
                    Kind::MethodCall(id) if self.facts_at(file, node).iter().any(borrowed) => {
                        ast.method(id).receiver
                    }
                    _ => continue,
                };
                // rustc promotes no call or statement. The
                // constant machine's borrows share the value.
                let shared = solved
                    .arena
                    .borrow()
                    .promoted
                    .get(&node_key(file, operand.index()))
                    .copied();
                let value = match shared {
                    Some(value) => value,
                    None => self.evaluate_node(solved, file, operand, false),
                };
                if let Some(value) = value {
                    // BodyIR's temporary has the innermost
                    // source: groups and tail-only blocks name
                    // their inner expression's value.
                    let mut at = operand;
                    loop {
                        data.operands.insert(node_key(file, at.index()), value);
                        at = match ast.node(at).kind {
                            Kind::Group(inner) => inner,
                            Kind::Block {
                                stmts,
                                tail: Some(tail),
                                ..
                            } if ast.list(stmts).is_empty() => tail,
                            _ => break,
                        };
                    }
                }
            }
        }
        for s in &self.out.inline_sites {
            let node = NodeId::from_index(s.node);
            let checked =
                s.status == super::inlineconst::InlineStatus::Checked || s.instance != NONE;
            data.inline.push(InlineConst {
                file: s.file,
                node: s.node,
                parent: s.parent,
                ty: match self.out.inline_types.get(&node_key(s.file, s.node)) {
                    Some(&ty) => ty,
                    None => self.out.node_types[s.file as usize][s.node as usize],
                },
                status: s.status,
                instance: s.instance,
                value: checked
                    .then(|| self.evaluate_node(solved, s.file, node, true))
                    .flatten(),
            });
        }
        data.assoc = self.assoc_facts();
        data.arena = std::mem::take(&mut *solved.arena.borrow_mut());
        data
    }

    /// The declaration row of `def`, if it has one: a source function,
    /// constant or static. A trait constant without a default has none.
    /// A body that names type or const parameters (its own, its impl's or
    /// its trait's `Self`) is a deferred template; an associated
    /// constant's initializer is deferred until an instance needs it.
    fn declaration(&self, def: u32, bodied: &FxMap<u32, ()>) -> Option<Decl> {
        let d = &self.k.defs[def as usize];
        // The library's slice `len`, once a probe published it: a
        // generic `const fn` (reference probes `l149/view/len*`).
        if def == self.k.library.slice_len
            && let Some(&ty) = self.out.def_ty.get(def as usize)
            && let TyKind::FnItem { sig, .. } = self.out.types.kind(ty)
        {
            return Some(Decl {
                def,
                kind: "function",
                ty: sig,
                is_const: true,
                status: "deferred-template",
            });
        }
        if d.file == NONE || !self.is_item_def(def) {
            return None;
        }
        let ty = *self.out.def_ty.get(def as usize)?;
        if ty == NONE {
            return None;
        }
        let (_, _, item) = self.item_of(def);
        match (d.kind, item.kind) {
            (DefKind::Function, ItemKind::Function(sig)) => {
                let TyKind::FnItem {
                    sig: signature,
                    targs,
                    ..
                } = self.out.types.kind(ty)
                else {
                    return None;
                };
                let bodied = bodied.contains_key(&def);
                let trait_member = self.out.traits.member_of.contains_key(&def);
                let status = if !bodied && !trait_member {
                    "declaration-only"
                } else if trait_member || targs != List::EMPTY {
                    "deferred-template"
                } else {
                    "checked-body"
                };
                Some(Decl {
                    def,
                    kind: "function",
                    ty: signature,
                    is_const: sig.is_const,
                    status,
                })
            }
            (DefKind::Const, ItemKind::Const { value, .. }) => {
                let owner = self.const_owner(def);
                if owner.is_some() && value.is_none() {
                    return None;
                }
                let status = match owner {
                    Some(_) => "deferred-initializer",
                    None => "checked-value",
                };
                Some(Decl {
                    def,
                    kind: "const",
                    ty,
                    is_const: true,
                    status,
                })
            }
            (DefKind::Static, ItemKind::Static { mutable, .. }) => Some(Decl {
                def,
                kind: if mutable { "static-mut" } else { "static" },
                ty,
                is_const: true,
                status: "checked-value",
            }),
            _ => None,
        }
    }
}
