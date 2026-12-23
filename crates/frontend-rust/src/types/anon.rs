//! Anonymous constants as const arguments (PA18): `A<{1+2}>`, `A<C>`,
//! `f::<{E::B as usize}>()`, a default `{S(3).0}`.
//!
//! rustc evaluates such an argument through queries wherever a type
//! names it. Here an argument is typed and evaluated when it is lowered,
//! in signatures, aliases, defaults and body annotations alike, so its
//! type is an ordinary value term at once.
//!
//! - The first argument forces every aggregate declaration, field type
//!   and constructor type, which its expression may read.
//! - The expression is typed like a constant initializer against the
//!   parameter's type, in its own scratch. A constant or static it names
//!   gets its item type on demand.
//! - It is evaluated by the constant evaluator ([`super::discr`]). A
//!   dependency whose body is not checked yet (a constant, a static or an
//!   enum's discriminants) stops the solve; that body is checked and the
//!   solve resumes. Every main-loop check skips a body checked here.
//! - The evaluator reads facts through an index of the facts recorded
//!   so far. Each newly recorded tail is sorted in place once (a node's
//!   facts come from one body), so the final sort finds the same order.
//! - Re-entering an argument being evaluated, or a body being checked
//!   for one, is a cycle. Arguments nest at most [`NESTING_LIMIT`]
//!   levels deep (a bounded diagnostic, not a stack overflow).

use std::cell::Cell;

use super::body::{self, Scratch};
use super::discr::{CYCLE, Dep, NOT_CONSTANT, Solved, Value};
use super::ty::{TyId, TyKind};
use super::{Cx, TResult, TypeError};

/// A module's syntax span and the module.
type ModuleSpan = (u32, u32, u32);

const BODY_CYCLE: &str = "cycle in constant initializer body dependencies";
const DECLARATION_CYCLE: &str = "cycle in constant initializer declaration dependencies";
/// The nesting of argument evaluations (each level types and evaluates
/// recursively: a chain of signatures or impl headers whose arguments
/// read the next) stays within the stack.
const NESTING_LIMIT: u32 = 256;
const NESTING: &str = "constant argument evaluation nesting exceeds 256 levels";
use crate::names::{DefKind, FxMap, NONE, node_key};
use crate::syntax::NodeId;

/// The fact index of the evaluations before the final sort.
#[derive(Default)]
pub struct EarlyFacts {
    /// A node key's facts `lo..hi` in [`super::Typed::facts`].
    pub index: FxMap<u64, (u32, u32)>,
    /// The facts indexed so far.
    indexed: usize,
}

#[derive(Default)]
pub struct AnonState {
    /// Each evaluated argument expression's value term, with its type
    /// and bits when it is a value ([`Cx::anon_value`]).
    values: FxMap<u64, (TyId, Option<(TyId, u128)>)>,
    /// The argument expressions being evaluated, and their nesting.
    open: FxMap<u64, ()>,
    nesting: Vec<u64>,
    /// The argument expressions whose evaluation exceeded the nesting
    /// limit, with the nesting they started at: lowering one again at
    /// that nesting (the semantic view interns a signature's types before
    /// declaring it) fails the same way, so each level of a too-deep
    /// chain is walked once, not twice per level below it.
    too_deep: FxMap<u64, (u32, TypeError)>,
    /// The argument expressions whose evaluation failed, with how many
    /// times: one retry evaluates again (a failure can depend on its
    /// context: an open aggregate or argument, an unready impl), later
    /// demands take the last error. The semantic view lowers a
    /// signature's types twice, ignoring the first lowering's errors, so
    /// without the bound a failing chain `fn fi() -> X<{(f{i+1},
    /// 3usize).1}>` was walked 2^n times.
    failed: FxMap<u64, (u32, TypeError)>,
    /// The constants, statics and enums whose bodies are checked.
    pub checked: FxMap<u32, ()>,
    /// The selected impl constants whose types an early evaluation
    /// compared with their declarations ([`Cx::early_const_type`]).
    const_typed: FxMap<u32, ()>,
    /// The bodies being checked for an argument.
    checking: FxMap<u32, ()>,
    /// The aggregates whose declarations are elaborated.
    pub declared: FxMap<u32, ()>,
    /// Whether every declaration, field and constructor type is forced.
    forced: bool,
    /// Whether the impl headers are declared (the semantic view checks
    /// aggregate defaults after them).
    pub headers_done: bool,
    solved: Solved,
    /// The fact index, from the first argument evaluation until the
    /// final sort.
    pub early: Option<EarlyFacts>,
    /// Whether a constant scan without its typed range reads method
    /// callees from the facts in their final sorted order: the demands
    /// after typing (constant uses, pattern ranges and constants) do; the
    /// eager initializer pass leaves a method call to the demand that
    /// reads it (PA26 `mutable-static-unsafe`: `const N: usize =
    /// A.len()` over a `static mut` reports the unsafe access first).
    pub facts_sorted: bool,
    /// The definition whose unchecked body stopped the last solve.
    pub missing: Cell<Option<u32>>,
    /// The imported `const fn` or constant whose undecoded body stopped
    /// the last solve ([`Cx::demand_const_body`]).
    pub missing_import: Cell<Option<u32>>,
    /// The `const fn`s whose bodies the constant machine const-checked
    /// before first running them ([`super::constfn::check_on_entry`]).
    pub const_checked: std::cell::RefCell<FxMap<u32, ()>>,
    /// Per `const fn` the machine called, the unit variants its body
    /// casts directly ([`super::Cx::body_cast_variants`]).
    pub cast_deps: std::cell::RefCell<FxMap<u32, Vec<u32>>>,
    /// The aggregate whose unelaborated fields stopped the last solve's
    /// constant layout ([`super::constlayout`]).
    pub missing_fields: Cell<Option<u32>>,
    /// Whether the argument being typed reads a constant whose type names
    /// a lifetime.
    pub lifetimes: bool,
    /// The nesting of argument evaluations under way (trait goals they
    /// select make their impls ready, [`super::readiness`]).
    pub depth: u32,
    /// The module of the body whose repeat count is evaluated, for an
    /// expression without a scope of its own (PA20's associated paths
    /// check privacy there).
    pub module: Option<u32>,
    /// Which of the range pattern family's language items (`RangeMin`,
    /// `RangeMax`, `RangeSub`) a range pattern type's ends may owe the
    /// crate or its source core declares, found at the first one (PA32,
    /// [`super::patterntype`]).
    pub range_family: Option<[bool; 3]>,
    /// Per file, its modules' syntax spans (`lo`, `hi`, module): an
    /// inline `mod` item's, or the whole file for its root module; built
    /// at the first argument outside a block and a repeat count
    /// ([`Cx::module_at`]).
    module_spans: Option<FxMap<u32, Vec<ModuleSpan>>>,
}

/// The nesting of an aggregate const argument's value term, and the
/// elements of a repeat expression one may expand (PA25: each element's
/// bits are stored).
const VALUE_DEPTH: u32 = 256;
const REPEAT_TERM_LIMIT: u64 = 1 << 16;

impl Cx<'_> {
    /// The value term of the const argument expression `expr` of type
    /// `ty`.
    pub(super) fn anon_value(&mut self, file: u32, expr: NodeId, ty: TyId) -> TResult<TyId> {
        let key = node_key(file, expr.index());
        // A value is interned again: the scratch mark it was first
        // interned under may have been rolled back (eighth audit: `trait B
        // where [u8; <u8 as A>::C]: Sized` was first evaluated in one
        // owner's trait-use check, whose types roll back, and the next
        // owner's lowering read the stale term). Evaluating again would
        // repeat the evaluation's records.
        match self.anon.values.get(&key) {
            Some(&(_, Some((ty, bits)))) => return Ok(self.out.types.const_value(ty, bits)),
            Some(&(term, None)) if (term as usize) < self.out.types.len() => return Ok(term),
            _ => {}
        }
        if self.anon.depth >= NESTING_LIMIT {
            return Err(self.error(file, expr, NESTING));
        }
        if let Some((depth, error)) = self.anon.too_deep.get(&key)
            && *depth == self.anon.depth
        {
            return Err(error.clone());
        }
        if let Some((failures, error)) = self.anon.failed.get(&key)
            && *failures >= 2
        {
            return Err(error.clone());
        }
        if self.anon.open.insert(key, ()).is_some() {
            return Err(self.error(file, expr, CYCLE));
        }
        self.anon.depth += 1;
        self.anon.nesting.push(key);
        let mut term = self.evaluate_anon(file, expr, ty);
        self.anon.nesting.pop();
        self.anon.depth -= 1;
        // A cycle through the body the main loop types is the outermost
        // argument's (each level places it at its own).
        if let Err(error) = &mut term
            && error.message == super::constframe::ARG_CYCLE
        {
            *error = self.error(file, expr, super::constframe::ARG_CYCLE);
        }
        // A failed argument is no longer under way: lowering it again
        // (the semantic view interns a signature's types before declaring
        // it, ignoring their errors) reports its own error, not a cycle.
        if let Err(error) = &term {
            self.anon.open.remove(&key);
            if error.message == NESTING {
                self.anon
                    .too_deep
                    .insert(key, (self.anon.depth, error.clone()));
            }
            let failed = self.anon.failed.entry(key).or_insert((0, error.clone()));
            *failed = (failed.0 + 1, error.clone());
        }
        let term = term?;
        let value = self.out.types.as_value(term);
        self.anon.values.insert(key, (term, value));
        Ok(term)
    }

    /// Types and evaluates a const argument expression.
    fn evaluate_anon(&mut self, file: u32, expr: NodeId, ty: TyId) -> TResult<TyId> {
        let key = node_key(file, expr.index());
        self.force_items()?;
        // The scope it appears in names its module (resolution records
        // it by file: a guest's units are numbered apart from its files);
        // a literal's is the module whose syntax holds it (PA32: `const
        // _: [(); f::<R>()]` names a private `R` of its module).
        let module = match (self.k.anon_scopes.get(&key), self.anon.module) {
            (Some(&(scope, _)), _) => self.k.scopes[scope as usize].module,
            (None, Some(module)) => module,
            (None, None) => self.module_at(file, expr),
        };
        let saved = self.next_region;
        let typed_from = self.ready.order.len();
        let uses_from = self.consts.use_count();
        let outer = std::mem::replace(&mut self.anon.lifetimes, false);
        // A const argument's body has no annotation pass regions.
        let annotations = self.suspend_annotation_regions();
        // The storage of the constants its readied impls declare is
        // elaborated after the body's types are written back (PA20
        // `storage-unused-projection`: the tuple `(<u8 as A>::C, 3usize)`
        // before `C: W<u8>`'s field projection `<u8 as P>::Out`).
        let outer_storage = self.ready.storage_deferred.replace(Vec::new());
        let outer_fields = self.ready.fields_deferred.replace(Vec::new());
        let mut checked = check_anon(self, file, expr, ty, module);
        let fields =
            std::mem::replace(&mut self.ready.fields_deferred, outer_fields).unwrap_or_default();
        if checked.is_ok() {
            checked = self.ready_deferred_fields(fields);
        }
        let deferred =
            std::mem::replace(&mut self.ready.storage_deferred, outer_storage).unwrap_or_default();
        for storage in deferred {
            let _ = self.ready_storage(storage, true);
        }
        self.resume_annotation_regions(annotations);
        let mut lifetimes = std::mem::replace(&mut self.anon.lifetimes, outer);
        checked?;
        // An associated constant whose (normalized) type names a lifetime
        // proves it too (`v1-projected-reference`).
        lifetimes |= self.reads_lifetime(uses_from);
        self.next_region = saved;
        // The reference proves an argument's lifetimes in a body of its
        // own, numbered with the ordinary concrete bodies (PA20
        // `value-readiness`, `const-arguments/static-trait-argument`).
        if lifetimes || self.writes_lifetime(file, expr) {
            self.out.lifetime_anons += 1;
        }
        self.resolve_early_uses()?;
        // The semantic view proves its demanded selections again (PA20
        // loop 111, [`super::evalproof`]).
        if self.semantics {
            self.anon_eval_proofs(file, expr);
        }
        let evaluated_from = self.ready.order.len();
        let value = self.early_value(Dep::Anon(file, expr.index()))?;
        // When the argument's evaluation readies impls beyond those its
        // typing did, the reference validates all of them in definition
        // order (`v3-default-override-breaks-cycle`: the default's
        // `<u8 as A>` first; `value-readiness/initializer-finite-*`: the
        // typed `<u8 as A>` before its initializer's `<u16 as B>`).
        if evaluated_from > typed_from && self.ready.order.len() > evaluated_from {
            self.ready.order[typed_from..].sort_unstable();
        }
        self.anon.open.remove(&key);
        match self.value_bits(ty, value, 0) {
            Some(bits) => Ok(self.out.types.const_value(ty, bits)),
            None => Err(self.error(file, expr, NOT_CONSTANT)),
        }
    }

    /// The value term bits of a const argument's `value` of type `ty`: a
    /// scalar's bits, or an aggregate's interned index (PA25
    /// `adt_const_params`; [`super::ty::Types::const_aggregate`]).
    fn value_bits(&mut self, ty: TyId, value: Value, depth: u32) -> Option<u128> {
        // Nesting follows the type's: a written aggregate is finite.
        if depth > VALUE_DEPTH {
            return None;
        }
        let element = |cx: &Self, at: u32| cx.anon.solved.arena.borrow().values[at as usize];
        let (variant, fields): (u32, Vec<(TyId, Value)>) = match (self.out.types.kind(ty), value) {
            (_, Value::Int(bits, _)) => return Some(bits),
            (_, Value::Bool(b)) => return Some(u128::from(b)),
            (_, Value::Char(c)) => return Some(u128::from(c)),
            (TyKind::Tuple(_), Value::Unit) => (NONE, Vec::new()),
            (TyKind::Tuple(list), Value::Tuple(first, len)) => {
                let types: Vec<TyId> = self.out.types.list(list).to_vec();
                (
                    NONE,
                    (0..len)
                        .map(|i| (types[i as usize], element(self, first + i)))
                        .collect(),
                )
            }
            (TyKind::Array { elem, .. }, Value::Array(first, len)) => (
                NONE,
                (0..len).map(|i| (elem, element(self, first + i))).collect(),
            ),
            (
                TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                },
                Value::Repeat(at, count),
            ) if (u64::from(len_hi) << 32 | u64::from(len_lo)) == count
                && count <= REPEAT_TERM_LIMIT =>
            {
                (NONE, vec![(elem, element(self, at)); count as usize])
            }
            (TyKind::Adt { .. }, Value::Variant(v)) => (v, Vec::new()),
            (TyKind::Adt { args, targs, .. }, Value::Adt(v, first)) => {
                let variant = self.out.records.variants[v as usize];
                let regions: Vec<super::ty::Region> = self
                    .out
                    .types
                    .list(args)
                    .iter()
                    .map(|&raw| super::ty::Region::from_raw(raw))
                    .collect();
                let types: Vec<TyId> = self.out.types.list(targs).to_vec();
                let mut fields = Vec::with_capacity(variant.count as usize);
                for i in 0..variant.count {
                    let mut fty = self.out.records.fields[(variant.first + i) as usize].ty;
                    if !types.is_empty() || !regions.is_empty() {
                        fty = self.out.types.subst(
                            fty,
                            super::ty::Subst {
                                regions: Some(&regions),
                                types: &types,
                            },
                        );
                    }
                    fields.push((fty, element(self, first + i)));
                }
                (v, fields)
            }
            _ => return None,
        };
        let mut bits = Vec::with_capacity(fields.len());
        for (fty, value) in fields {
            bits.push(self.value_bits(fty, value, depth + 1)?);
        }
        let term = self
            .out
            .types
            .const_aggregate(ty, variant, bits.into_boxed_slice());
        self.out.types.as_value(term).map(|(_, bits)| bits)
    }

    /// Whether argument expression `expr` writes a lifetime (a `'name`
    /// token that is not a character literal).
    fn writes_lifetime(&self, file: u32, expr: NodeId) -> bool {
        let span = self.k.files[file as usize].ast.node(expr).span;
        let text = self.k.files[file as usize].text[span.range()].as_bytes();
        let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
        let mut at = 0;
        while at < text.len() {
            if text[at] != b'\'' {
                at += 1;
                continue;
            }
            let start = at + 1;
            let mut end = start;
            while end < text.len() && ident(text[end]) {
                end += 1;
            }
            if end > start && !text[start].is_ascii_digit() && text.get(end) != Some(&b'\'') {
                return true;
            }
            // A character literal: skip to its closing quote.
            at = end.max(start + 1);
            while at < text.len() && text[at] != b'\'' {
                at += if text[at] == b'\\' { 2 } else { 1 };
            }
            at += 1;
        }
        false
    }

    /// Elaborates an aggregate's declaration and defaults once.
    pub(super) fn declare_adt(&mut self, def: u32) -> TResult<()> {
        if self.anon.declared.insert(def, ()).is_some() {
            return Ok(());
        }
        self.adt_declaration(def)?;
        // The semantic view checks them after the impl headers
        // (`declaration-default-lifetime-impl`).
        if self.semantics && !self.anon.headers_done {
            return Ok(());
        }
        self.check_defaults(def)
    }

    /// The item type of a constant or static, elaborated on demand.
    pub(super) fn ensure_item_type(&mut self, def: u32) -> TResult<()> {
        if self.out.def_ty[def as usize] == NONE {
            self.item_type(def)?;
        }
        Ok(())
    }

    /// Every aggregate declaration, field type and constructor type, once.
    fn force_items(&mut self) -> TResult<()> {
        if self.anon.forced {
            return Ok(());
        }
        self.anon.forced = true;
        let k = self.k;
        let sourced = |def: u32| k.defs[def as usize].file != NONE;
        for def in k.own_defs().filter(|&def| sourced(def)) {
            if matches!(k.defs[def as usize].kind, DefKind::Struct | DefKind::Enum) {
                self.declare_adt(def)?;
            }
        }
        // Field and constructor types are elaborated as an expression
        // reads them ([`Cx::ready_fields`], PA20 value readiness).
        Ok(())
    }

    /// Evaluates `root`, checking the bodies its dependencies need.
    fn early_value(&mut self, root: Dep) -> TResult<Value> {
        let mut solved = std::mem::take(&mut self.anon.solved);
        let mut resume = false;
        let result = loop {
            self.index_facts();
            self.anon.missing.set(None);
            self.anon.missing_fields.set(None);
            self.anon.missing_import.set(None);
            let step = match resume {
                true => self.resume_root(&mut solved, root),
                false => self.solve_root(&mut solved, root),
            };
            match step {
                Ok(value) => break Ok(value),
                Err(error) => {
                    // A stop at an aggregate's unelaborated fields resumes
                    // once they are, as a read of its value elaborates them
                    // ([`Cx::ready_fields`]).
                    if let Some(def) = self.anon.missing_fields.take() {
                        if let Err(error) = self.ready_fields(def) {
                            solved.reopen();
                            break Err(error);
                        }
                        resume = true;
                        continue;
                    }
                    if let Some(def) = self.anon.missing_import.take() {
                        if let Err(error) = self.demand_const_body(def) {
                            solved.reopen();
                            break Err(error);
                        }
                        resume = true;
                        continue;
                    }
                    // A stop at an unchecked body resumes once it is
                    // checked; any other failure reopens the solve.
                    let Some(def) = self.anon.missing.take() else {
                        solved.reopen();
                        break Err(error);
                    };
                    if let Err(error) = self.check_dependency(def) {
                        solved.reopen();
                        break Err(error);
                    }
                    resume = true;
                }
            }
        };
        self.anon.solved = solved;
        result
    }

    /// The definition whose body `dep` reads, while it is unchecked
    /// before the final evaluation.
    pub(super) fn unchecked_body(&self, dep: Dep) -> Option<u32> {
        self.anon.early.as_ref()?;
        let def = match dep {
            Dep::Def(def) => def,
            Dep::Variant(v) => {
                let variant = self.out.records.variants[v as usize];
                if variant.discr_node == NONE {
                    return None;
                }
                let ty = self.out.records.adts[variant.adt as usize].ty;
                match self.out.types.kind(ty) {
                    super::ty::TyKind::Adt { def, .. } => def,
                    _ => return None,
                }
            }
            Dep::Inst(i) => self.consts.insts[i as usize].0,
            Dep::Enum(_) | Dep::Anon(..) => return None,
        };
        // An imported constant's value is its provider's (PA29
        // `nested-constant-owners`: `[0; base::FREE[0] as usize]`).
        if self.k.imported.contains(def) {
            return None;
        }
        (!self.anon.checked.contains_key(&def) || self.anon.checking.contains_key(&def))
            .then_some(def)
    }

    /// Checks the initializer of a constant or static, or an enum's
    /// discriminants, for an argument's evaluation, with the unchecked
    /// bodies its static dependencies read (a chain at once, not one per
    /// solve).
    fn check_dependency(&mut self, def: u32) -> TResult<()> {
        if self.anon.checking.contains_key(&def) {
            if self.const_owner(def).is_some() {
                return Err(self.initializer_cycle(def));
            }
            let d = self.k.defs[def as usize];
            return Err(self.error(d.file, NodeId::from_index(d.node), CYCLE));
        }
        let mut work = vec![def];
        let mut scratch = Scratch::default();
        while let Some(def) = work.pop() {
            if self.anon.checked.contains_key(&def) || self.anon.checking.contains_key(&def) {
                continue;
            }
            self.anon.checking.insert(def, ());
            let saved = self.suspend_annotation_regions();
            // Its reads' instantiated field storage follows its writeback
            // ([`Cx::ready_fields`]).
            let outer_fields = self.ready.fields_deferred.replace(Vec::new());
            let mut checked = self.check_dependency_body(&mut scratch, def);
            let fields = std::mem::replace(&mut self.ready.fields_deferred, outer_fields)
                .unwrap_or_default();
            if checked.is_ok() {
                checked = self.ready_deferred_fields(fields);
            }
            self.resume_annotation_regions(saved);
            // A failed body is no longer being checked: a later demand
            // reports its own error, not a cycle.
            self.anon.checking.remove(&def);
            checked?;
            self.anon.checked.insert(def, ());
            self.resolve_early_uses()?;
            // Its scan reads its typed method callees (PA32).
            self.index_facts();
            for dep in self.body_deps(def)? {
                if let Some(next) = self.unchecked_body(dep) {
                    work.push(next);
                }
            }
        }
        Ok(())
    }

    /// Checks the body of dependency `def` alone, for an evaluation proof
    /// walk ([`super::evalproof`]): its static dependencies wait for
    /// their own demand.
    pub(super) fn check_single(&mut self, def: u32) -> TResult<()> {
        if self.anon.checked.contains_key(&def) || self.anon.checking.contains_key(&def) {
            return Ok(());
        }
        let mut scratch = Scratch::default();
        self.anon.checking.insert(def, ());
        let saved = self.suspend_annotation_regions();
        let checked = self.check_dependency_body(&mut scratch, def);
        self.resume_annotation_regions(saved);
        self.anon.checking.remove(&def);
        checked?;
        self.anon.checked.insert(def, ());
        self.resolve_early_uses()
    }

    /// Checks the body of dependency `def`: a constant's or static's
    /// initializer, or an enum's discriminants.
    fn check_dependency_body(&mut self, scratch: &mut Scratch, def: u32) -> TResult<()> {
        match self.k.defs[def as usize].kind {
            DefKind::Const | DefKind::Static => {
                self.ensure_item_type(def)?;
                // A selected impl constant's type matches its
                // declaration before its value is read (PA20).
                self.early_const_type(def)?;
                self.ready_impl_initializer(def)?;
                body::check_initializer(self, scratch, def)
            }
            DefKind::Enum => body::check_discriminants(self, scratch, def),
            // A `const fn` an early evaluation calls (PA25), as the main
            // loop would check it; the loop then skips it.
            DefKind::Function if def < self.leaks.next || self.leaks.early.contains_key(&def) => {
                Ok(())
            }
            DefKind::Function if self.leaks.active.contains_key(&def) => {
                Err(super::TypeError::new(0, 0, super::constframe::BODY_CYCLE))
            }
            DefKind::Function => {
                self.leaks.early.insert(def, ());
                let body = self.out.library_types.body;
                let checked = self.check_leaking(scratch, def);
                self.out.library_types.body = body;
                checked
            }
            _ => Ok(()),
        }
    }

    /// Compares selected impl constant `def`'s type with its declaration
    /// for an early evaluation, once ([`Cx::check_const_type`]).
    pub(super) fn early_const_type(&mut self, def: u32) -> TResult<()> {
        let Some(&at) = self.out.traits.impl_member.get(&def) else {
            return Ok(());
        };
        if self.anon.const_typed.contains_key(&def) {
            return Ok(());
        }
        self.ensure_item_type(def)?;
        self.check_const_type(at, def, false)?;
        self.anon.const_typed.insert(def, ());
        Ok(())
    }

    /// Re-entering associated constant `def`'s initializer while it is
    /// checked (PA20): a declaration cycle at the argument being
    /// evaluated when the initializer writes it, else a body cycle at
    /// the initializer.
    fn initializer_cycle(&self, def: u32) -> super::TypeError {
        let (file, node, item) = self.item_of(def);
        let init = match item.kind {
            crate::syntax::ItemKind::Const {
                value: Some(value), ..
            } => value,
            _ => node,
        };
        let ast = &self.k.files[file as usize].ast;
        let span = ast.node(init).span;
        if let Some(&key) = self.anon.nesting.last()
            && (key >> 32) as u32 == file
        {
            let arg = NodeId::from_index(key as u32);
            let at = ast.node(arg).span;
            if span.lo <= at.lo && at.hi <= span.hi {
                return self.error(file, arg, DECLARATION_CYCLE);
            }
        }
        self.error(file, init, BODY_CYCLE)
    }

    /// Indexes the facts recorded since the last evaluation.
    fn index_facts(&mut self) {
        let early = self.anon.early.get_or_insert_with(EarlyFacts::default);
        let facts = &mut self.out.facts;
        let from = early.indexed;
        facts[from..].sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.rank().cmp(&b.1.rank())));
        let mut at = from;
        while at < facts.len() {
            let key = facts[at].0;
            let lo = at;
            while at < facts.len() && facts[at].0 == key {
                at += 1;
            }
            early.index.insert(key, (lo as u32, at as u32));
        }
        early.indexed = facts.len();
    }
}

impl Cx<'_> {
    /// The module whose syntax holds `node` of `file`: the innermost
    /// inline `mod` item containing it, else the file's root module (the
    /// crate root for a file without one).
    fn module_at(&mut self, file: u32, node: NodeId) -> u32 {
        let k = self.k;
        let spans = self.anon.module_spans.get_or_insert_with(|| {
            let mut spans: FxMap<u32, Vec<ModuleSpan>> = FxMap::default();
            for (at, m) in k.modules.iter().enumerate() {
                let (lo, hi) = match m.body {
                    crate::names::load::Body::FileRoot => (0, u32::MAX),
                    crate::names::load::Body::Inline(item) => {
                        let span = k.files[m.file as usize]
                            .ast
                            .node(NodeId::from_index(item))
                            .span;
                        (span.lo, span.hi)
                    }
                };
                spans.entry(m.file).or_default().push((lo, hi, at as u32));
            }
            spans
        });
        let at = k.files[file as usize].ast.node(node).span;
        let containing = spans
            .get(&file)
            .into_iter()
            .flatten()
            .filter(|&&(lo, hi, _)| lo <= at.lo && at.hi <= hi);
        containing
            .min_by_key(|&&(lo, hi, _)| hi - lo)
            .map_or(0, |&(_, _, module)| module)
    }
}

/// Types a const argument expression against its parameter's type, like
/// a constant initializer in module `module` (PA18).
fn check_anon(cx: &mut Cx<'_>, file: u32, value: NodeId, ty: TyId, module: u32) -> TResult<()> {
    let owner = cx.k.root_def;
    // Its traits in scope are those where it appears, not the crate
    // root's (PA35: a guest's `[u8; Self::MAX_STR_LEN]`).
    let scope =
        cx.k.anon_scopes
            .get(&node_key(file, value.index()))
            .map(|&(scope, _)| scope);
    let mut scratch = Scratch::default();
    let mut body = body::Body::new(cx, &mut scratch, file, value, None);
    body.module = module;
    body.def = owner;
    body.sem.declared_constant = true;
    body.scopes.extend(scope);
    let t = body.expr(value, body::Expect::Has(super::infer::T::canon(ty)))?;
    body.coerce(value, t, super::infer::T::canon(ty))?;
    body.finish()?;
    cx.out.anon_typed.push((file, value.index(), ty));
    let mark = cx.out.types.len() as u32;
    cx.out.anon_marks.insert((file, value.index()), mark);
    Ok(())
}

/// An anonymous constant's body (PA16): an explicit enum discriminant
/// ([`super::adt::Adts::discriminant_bodies`]) or a typed const
/// argument, array length or repeat count, checked like a constant
/// initializer of type `ty` (rustc borrow-checks every anonymous
/// constant).
#[derive(Clone, Copy, Debug)]
pub struct AnonBody {
    /// The owner: the enum, or the crate root for a const argument.
    pub def: u32,
    pub file: u32,
    /// The expression.
    pub node: u32,
    pub ty: TyId,
}

impl super::Typed {
    /// The anonymous constants' bodies in source order (the reference
    /// lists them after the functions and initializers by node).
    pub fn anon_bodies(&self, k: &crate::names::Crate) -> Vec<AnonBody> {
        self.anon_bodies_of(k, &self.adts)
    }

    /// [`Self::anon_bodies`] with `adts` the declarations so far.
    pub(super) fn anon_bodies_of(
        &self,
        k: &crate::names::Crate,
        adts: &super::adt::Adts,
    ) -> Vec<AnonBody> {
        let mut out = adts.discriminant_bodies(&self.types);
        let def = k.root_def;
        out.extend(self.anon_typed.iter().map(|&(file, node, ty)| AnonBody {
            def,
            file,
            node,
            ty,
        }));
        out.sort_by_key(|b| (b.file, b.node));
        out.dedup_by_key(|b| (b.file, b.node));
        out
    }
}

impl AnonBody {
    /// Whether the checking views list this body: when some node's type
    /// names a region (the reference lists `B = *&3`, `[0; {let v = 1;
    /// let p = &v; *p}]` and `B = *K` for a `&'static` constant `K`, not
    /// `B = { let a = [1, 2]; a[1] }`).
    pub fn listed(&self, k: &crate::names::Crate, typed: &super::Typed) -> bool {
        let ast = &k.files[self.file as usize].ast;
        let types = &typed.node_types[self.file as usize];
        let mut stack = vec![NodeId::from_index(self.node)];
        let mut children = Vec::new();
        while let Some(node) = stack.pop() {
            let ty = types.get(node.index() as usize).copied().unwrap_or(NONE);
            if ty != NONE && typed.types.mentions_region(ty) {
                return true;
            }
            children.clear();
            crate::names::walk::children(ast, node, &mut children);
            // A nested item is a body of its own.
            let own = |c: &NodeId| !matches!(ast.node(*c).kind, crate::syntax::Kind::Item(_));
            stack.extend(children.iter().copied().filter(own));
        }
        false
    }
}
