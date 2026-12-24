//! Parenthesized arguments on a source core's callable traits: `F:
//! Fn(A, B) -> R` on the `fn`/`fn_mut`/`fn_once` language traits is
//! rustc's `F: Fn<(A, B)>` with `<F as FnOnce<(A, B)>>::Output == R`
//! (`()` without an output), in that order.
//!
//! An elided lifetime of an input (`&T`, `'_`) is the bound's own late
//! lifetime, after any `for<..>` binder's (rustc's `for<'a> Fn(&'a T)`):
//! the bound is a quantified predicate ([`super::quantified`]) whose
//! binder also counts them. The output's elided lifetime is the only one
//! that the inputs name, written or elided, when one input alone names any
//! (fn signature elision: `Fn(&'static str, u8) -> &str` gives `'static`).
//!
//! A trait object's parenthesized source callable principal (`dyn
//! Fn(&T) -> &U`) takes its elided input lifetimes into the object's own
//! binder the same way, after any written `for<..>` lifetimes (rustc's
//! `dyn for<'a> Fn(&'a T) -> &'a U`), in the canonical form
//! (`bound(0, i)`, [`super::object`]).
//!
//! The async callable traits' are sugar for the same arguments, with
//! `<F as AsyncFnOnce<(A, B)>>::Output == R`, the value of the future a
//! call gives.
//!
//! The course library's callable traits keep closure typing's model
//! ([`super::callable`]); this one serves the source traits, whose
//! declarations are the pinned core's.

use super::elab::{CALL_OUTPUT, Lower, Mode};
use super::infer::T;
use super::traits::{Lang, TraitPred, TraitRef};
use super::ty::{TyId, TyKind};
use super::{Cx, TResult};
use crate::names::NONE;
use crate::syntax::{Kind, NodeId};

/// A callable bound's output names no callable trait's `Output`.
const NO_OUTPUT: &str = "parenthesized callable arguments require the fn_once_output declaration";

/// The parenthesized arguments being lowered in one bound or object
/// principal: elided lifetimes at frame depth `depth` take the binder
/// indices from `base`; `count` were taken; `output` while its output
/// lowers; `canonical` for an object's binder (`bound(0, i)`, not a
/// quantified predicate's slot); `levels` the binders of the objects
/// being lowered inside it (`FnOnce(&dyn P<'_>)`); `input` what the input
/// being lowered names, `elision` what an elided output lifetime is.
#[derive(Clone, Copy, Debug)]
pub struct Sugar {
    pub depth: usize,
    pub base: u32,
    pub count: u32,
    pub output: bool,
    pub canonical: bool,
    pub levels: u32,
    pub input: Named,
    pub elision: Named,
}

/// A lifetime that a parenthesized input names: one it elides by binder
/// index, one written by definition, which means the same wherever the
/// output lowers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Name {
    Elided(u32),
    Written(u32),
    Static,
}

/// The distinct lifetimes that parenthesized inputs name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    None,
    One(Name),
    Many,
}

impl Sugar {
    /// The region of binder index `index`.
    pub fn region(&self, index: u32) -> super::ty::Region {
        let depth = if self.canonical {
            0
        } else {
            super::quantified::QDEPTH
        };
        super::ty::Region::bound(depth + self.levels, index)
    }

    /// A fresh state for a bound lowering in `lower` whose binder
    /// declares `declared` lifetimes: the elided ones follow them.
    pub(super) fn after(lower: &Lower<'_>, declared: usize) -> Sugar {
        Sugar {
            depth: lower.frame_depth(),
            base: declared as u32,
            count: 0,
            output: false,
            canonical: false,
            levels: 0,
            input: Named::None,
            elision: Named::None,
        }
    }

    /// The state inside an object type among the arguments.
    pub fn nested(self) -> Sugar {
        Sugar {
            levels: self.levels + 1,
            ..self
        }
    }

    /// The next elided lifetime of the input being lowered, or an output's,
    /// `None` when the inputs do not decide it.
    pub fn elided(&mut self) -> Option<Name> {
        if self.output {
            return match self.elision {
                Named::One(name) => Some(name),
                Named::None | Named::Many => None,
            };
        }
        self.count += 1;
        let name = Name::Elided(self.base + self.count - 1);
        self.names(name);
        Some(name)
    }

    /// Notes that the input being lowered names `name`.
    pub fn names(&mut self, name: Name) {
        self.input = match self.input {
            Named::None => Named::One(name),
            Named::One(one) if one == name => return,
            _ => Named::Many,
        };
    }

    /// Ends an input: with a second one that names lifetimes an output's
    /// elided one is undecided, even where both name the same.
    fn end_input(&mut self) {
        self.elision = match (
            self.elision,
            std::mem::replace(&mut self.input, Named::None),
        ) {
            (elision, Named::None) => elision,
            (Named::None, input) => input,
            _ => Named::Many,
        };
    }
}

impl Cx<'_> {
    /// The parenthesized last segment of `path` when it names source
    /// callable trait `trait_def`.
    pub(super) fn callable_sugar(&self, file: u32, path: NodeId, trait_def: u32) -> Option<NodeId> {
        (self.out.traits.lang_of(trait_def)).filter(|lang| lang.is_callable())?;
        let ast = &self.k.files[file as usize].ast;
        let Kind::Path { segments, .. } = ast.node(path).kind else {
            return None;
        };
        let last = NodeId::from_index(*ast.list(segments).last()?);
        matches!(ast.node(last).kind, Kind::Applied { paren: true, .. }).then_some(last)
    }

    /// The tuple type of parenthesized segment `segment`'s inputs, local
    /// over a body annotation's inferred ones (`Box<dyn Fn(_) -> _>`).
    pub(super) fn sugar_inputs(&mut self, lower: &mut Lower<'_>, segment: NodeId) -> TResult<T> {
        let file = lower.file;
        let Kind::Applied { args, .. } = self.k.files[file as usize].ast.node(segment).kind else {
            return Err(self.error(file, segment, super::UNSUPPORTED));
        };
        let inputs: Vec<NodeId> = self.k.files[file as usize]
            .ast
            .list(args)
            .iter()
            .map(|&a| NodeId::from_index(a))
            .collect();
        let mut items = Vec::with_capacity(inputs.len());
        for input in inputs {
            items.push(self.lower(lower, input)?);
            if let Some(sugar) = lower.sugar.as_mut() {
                sugar.end_input();
            }
        }
        let known: Option<Vec<TyId>> = items.iter().map(|t| t.as_canon()).collect();
        let Some(items) = known else {
            let infer = lower.infer.as_mut().expect("a body annotation");
            return Ok(infer.tuple(&items));
        };
        let list = self.out.types.intern_list(&items);
        Ok(T::canon(self.out.types.intern(TyKind::Tuple(list))))
    }

    /// Pushes callable bound `tref`'s output equality `<S as
    /// FnOnce<Args>>::Output == R` for parenthesized segment `segment`,
    /// under the quantifier the bound opened (`sugar`: its elided input
    /// lifetimes).
    pub(super) fn push_sugar_output(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        segment: NodeId,
        tref: TraitRef,
        sugar: Sugar,
    ) -> TResult<()> {
        let Kind::Applied { output, .. } = self.k.files[file as usize].ast.node(segment).kind
        else {
            return Ok(());
        };
        let at = output.unwrap_or(segment);
        let Some((decl, app)) = self.sugar_output_target(tref) else {
            return Err(self.error(file, at, NO_OUTPUT));
        };
        let value = match output {
            Some(ty) => {
                let mut nodes = Vec::new();
                let value = {
                    let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
                    lower.declare(lifetimes.to_vec());
                    self.quantify(&mut lower);
                    lower.sugar = Some(Sugar {
                        depth: lower.frame_depth(),
                        output: true,
                        ..sugar
                    });
                    self.lower(&mut lower, ty)?
                };
                self.record_nodes(file, &nodes);
                let Some(value) = value.as_canon() else {
                    return Err(self.error(file, ty, super::UNSUPPORTED));
                };
                value
            }
            None => self.unit_ty(),
        };
        let mut items: Vec<TyId> = self.out.types.list(app.targs).to_vec();
        items.push(value);
        let targs = self.out.types.intern_list(&items);
        let eq = self.env_ref(TraitRef {
            def: decl,
            args: app.args,
            targs,
        });
        if self.quantifier.is_some() && self.unmapped_value(eq, true) {
            return Err(self.error(file, at, CALL_OUTPUT));
        }
        self.out.traits.push_pred(TraitPred {
            tref: eq,
            file,
            node: at.index(),
        });
        self.note_quantified(file, at.index());
        Ok(())
    }

    /// The `fn_once_output` declaration and the `FnOnce` application among
    /// `tref`'s supertrait closure.
    fn sugar_output_target(&mut self, tref: TraitRef) -> Option<(u32, TraitRef)> {
        let apps = self.super_apps(tref);
        self.output_among(&apps)
    }

    /// The `fn_once_output` declaration and the `FnOnce` application among
    /// supertrait closure `apps`, or an async callable trait's.
    pub(super) fn output_among(&self, apps: &[TraitRef]) -> Option<(u32, TraitRef)> {
        let (app, role) = apps.iter().find_map(|a| {
            let role = match self.out.traits.lang_of(a.def)? {
                Lang::FnOnce => "fn_once_output",
                Lang::AsyncFnOnce => "async_fn_once_output",
                _ => return None,
            };
            Some((*a, role))
        })?;
        Some((self.assoc_role(app.def, role)?, app))
    }

    /// The associated type of trait `trait_def` that language item
    /// `role` names.
    pub(super) fn assoc_role(&self, trait_def: u32, role: &str) -> Option<u32> {
        let &at = self.out.traits.of_def.get(&trait_def)?;
        let assoc = &self.out.traits.decls[at as usize].assoc;
        let named = |a: u32| self.item_lang_as(a, |s| (s == role).then_some(()));
        assoc.iter().copied().find(|&a| named(a).is_some())
    }

    /// An object principal's output equality `(Output, R)` (`()` without
    /// an output) when path `value` writes source callable trait `def`
    /// parenthesized; `apps` is the principal's supertrait closure, `known`
    /// when no input of it is inferred.
    pub(super) fn sugar_binding(
        &mut self,
        lower: &mut Lower<'_>,
        value: NodeId,
        def: u32,
        (apps, known): (&[TraitRef], bool),
    ) -> TResult<Option<(u32, T)>> {
        let file = lower.file;
        let Some(segment) = self.callable_sugar(file, value, def) else {
            return Ok(None);
        };
        let Kind::Applied { output, .. } = self.k.files[file as usize].ast.node(segment).kind
        else {
            return Ok(None);
        };
        let at = output.unwrap_or(segment);
        let Some((decl, app)) = self.output_among(apps) else {
            return Err(self.error(file, at, NO_OUTPUT));
        };
        let value = self.sugar_result(lower, value, def)?;
        let written = value.and_then(|t| t.as_canon()).filter(|_| known);
        if written.is_some_and(|t| !self.binding_constrained(t, app)) {
            return Err(self.error(file, at, CALL_OUTPUT));
        }
        Ok(value.map(|value| (decl, value)))
    }

    /// The output type (`()` without one) path `value` writes when it
    /// applies source callable trait `def` parenthesized, lowered after
    /// its inputs.
    pub(super) fn sugar_result(
        &mut self,
        lower: &mut Lower<'_>,
        value: NodeId,
        def: u32,
    ) -> TResult<Option<T>> {
        let file = lower.file;
        let Some(segment) = self.callable_sugar(file, value, def) else {
            return Ok(None);
        };
        let Kind::Applied { output, .. } = self.k.files[file as usize].ast.node(segment).kind
        else {
            return Ok(None);
        };
        Ok(Some(match output {
            Some(ty) => {
                // Its elided lifetime is the one elided input's.
                if let Some(sugar) = lower.sugar.as_mut() {
                    sugar.output = true;
                }
                self.lower(lower, ty)?
            }
            None => T::canon(self.unit_ty()),
        }))
    }

    /// The unit type `()`.
    fn unit_ty(&mut self) -> TyId {
        let unit = self.out.types.intern_list(&[]);
        self.out.types.intern(TyKind::Tuple(unit))
    }

    /// Opens the quantifier of a callable bound whose inputs elided
    /// `sugar.count` lifetimes: the active binder's lifetimes, then one
    /// slot each ([`NONE`]: no definition names them).
    pub(super) fn open_sugar_binder(
        &mut self,
        sugar: Option<Sugar>,
    ) -> Option<(Option<Vec<u32>>, bool)> {
        let count = sugar.map_or(0, |s| s.count) as usize;
        if count == 0 {
            return None;
        }
        let mut own = self.quantifier.clone().unwrap_or_default();
        own.resize(own.len() + count, NONE);
        Some(self.open_quantifier(Some(own)))
    }

    /// A fresh sugar state for a bound lowering in `lower`.
    pub(super) fn sugar_state(&self, lower: &Lower<'_>) -> Sugar {
        Sugar::after(lower, self.quantifier.as_ref().map_or(0, Vec::len))
    }

    /// The sugar state of an object whose principal is source callable
    /// trait `def` written parenthesized at path `value`, its binder
    /// writing `written` lifetimes: elided input lifetimes continue the
    /// object's binder.
    pub(super) fn object_sugar(
        &self,
        lower: &Lower<'_>,
        value: NodeId,
        def: u32,
        written: u32,
    ) -> Option<Sugar> {
        self.callable_sugar(lower.file, value, def)?;
        Some(Sugar {
            depth: lower.frame_depth(),
            base: written,
            count: 0,
            output: false,
            canonical: true,
            levels: 0,
            input: Named::None,
            elision: Named::None,
        })
    }
}
