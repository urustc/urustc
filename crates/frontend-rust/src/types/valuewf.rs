//! The semantic view's well-formedness goals (PA20): where a body proves
//! the trait predicates of an aggregate it names, and in what order
//! ([`Body::finish_wf`]). The aggregate's own type is what is proved, never
//! again for a value that only passes through:
//!
//! - A written type's aggregates, each at its own type node, after every
//!   other goal ([`Body::written_wf`]); a projection over lifetimes proves
//!   those in its arguments once more at its path ([`Body::applied_wf`]).
//! - A constructor's at its call, taken as its path is typed
//!   ([`Body::constructor_wf`]), and a struct expression's at its path,
//!   before its fields' ([`Body::literal_goals`]); a constant's at the
//!   value that reads it ([`Body::constant_wf`]).
//! - The prefix a type-relative path writes, at its segment
//!   ([`Body::prefix_wf`]).
//! - A `let` without annotation, those of the type its initializer gave it,
//!   at its pattern ([`Body::let_wf`]).
//! - A call through a function pointer or callable bound, those its output
//!   and formal inputs name, before the body's other goals, and those of
//!   the output itself with the others ([`Body::pointer_wf`]).
//! - A call to an item, those of its signature's aggregates that store a
//!   projection, after its arguments ([`Body::result_wf`]).
//! - A constant's or static's declared type at its value
//!   ([`Body::declared_value_wf`]).
//!
//! A function's parameters and result are declarations
//! ([`Body::param_goals`]). The rules come from reduced probes diffed
//! against the reference compiler (`student.tests/pa20/listing-rows`).

use super::TResult;
use super::body::Body;
use super::body::Expect;
use super::infer::{T, View};
use super::solve::Goal;
use super::ty::{List, Region, Subst, TyId, TyKind};
use crate::names::{DefKind, FxMap, Ns};
use crate::syntax::{Kind, NodeId};

/// The semantic view's well-formedness goals of a body, in the order they
/// are proved ([`Body::finish_wf`]).
#[derive(Default)]
pub struct WfGoals {
    /// What the calls through function pointers name.
    pub calls: Vec<Goal>,
    /// The values', as they are typed.
    pub values: Vec<Value>,
    /// The calls whose items declare an input as a projection over
    /// lifetimes, after the values.
    pub results: Vec<CallResult>,
    /// The written types, each at its node: its own, or with the flag all
    /// that it names.
    pub written: Vec<(NodeId, T, bool)>,
}

/// What a value of the body proves.
pub enum Value {
    One(Goal),
    /// A constructor's goal, twice when it names a lifetime
    /// ([`Body::constructor_wf`]).
    Paired(Goal),
    /// A `let`'s of a struct expression declared with a field that is a
    /// projection: its lifetimes are the body's universal aliases.
    Bound(Goal),
    /// A call to an item ([`Body::result_wf`]).
    Call(CallResult),
}

/// A call to an item, whose signature is known as the body ends.
pub struct CallResult {
    node: NodeId,
    callee: T,
    signature: T,
    /// The type arguments its path gives, when an input is declared as a
    /// projection and none as one over lifetimes.
    known: Vec<T>,
}

/// What the well-formedness of a call still needs once its arguments are
/// typed ([`Body::end_call_wf`]).
pub struct CallWf {
    /// The output of a call through a function pointer or callable bound.
    through: Option<T>,
    /// Whether the call is a constructor's.
    constructs: bool,
    /// [`CallResult::known`].
    known: Vec<T>,
    /// The nodes typed before the arguments.
    typed: usize,
}

impl Body<'_, '_> {
    /// The value of struct expression `node` well formed outside the
    /// semantic view: rustc proves the expression type's predicates (E0277
    /// for `W { t: Some(4u16) }` with `struct W<T: P>` and no `u16: P`),
    /// here with the body's other goals, as a constructor path's are: before
    /// integer defaults (`W { t: 3 }` with only `impl P for u8` infers `u8`,
    /// as `W(3)` does), and once per expression (each nested value's were
    /// proved at its own expression: re-proving them made `let w2 = W { t:
    /// w1 };` chains O(n^4)). The types view has them at the pattern of a
    /// `let` the expression initializes (the reference's).
    pub(super) fn struct_wf(&mut self, node: NodeId, t: T) {
        if self.cx.semantics {
            return;
        }
        let node = match self.sem.let_init {
            Some((init, pat)) if init == node => pat,
            _ => node,
        };
        self.push_own_goals(node, t);
    }

    /// Pushes the trait predicates of `t`'s own aggregate as goals at
    /// `node`.
    pub(super) fn push_own_goals(&mut self, node: NodeId, t: T) {
        let View::Adt(def, children) = self.view(t) else {
            return;
        };
        let preds = self.cx.use_preds(def);
        if preds.is_empty() {
            return;
        }
        let types = &self.cx.out.types;
        let targs: Vec<T> = (0..self.inf.child_count(children, types))
            .map(|at| self.inf.child(children, types, at))
            .collect();
        match self.inf.adt_args(t, types).filter(|&l| l != List::EMPTY) {
            Some(args) => {
                let raws = types.list(args).iter();
                let regions: Vec<Region> = raws.map(|&r| Region::from_raw(r)).collect();
                self.push_goals_at(node, &preds, &targs, &regions);
            }
            None => self.push_goals(node, &preds, &targs),
        }
    }

    /// [`Body::push_own_goals`]' goals, taken off the pending ones.
    fn own_goals(&mut self, node: NodeId, t: T) -> Vec<Goal> {
        let mark = self.goals.len();
        self.push_own_goals(node, t);
        self.goals.split_off(mark)
    }

    /// The semantic view of struct expression `node` of type `ty` at its
    /// `path`: its own trait predicates, or where its value goes when one of
    /// its fields is declared with a projection (its storage is what needs
    /// them). In the trait views a `let`'s initializer is proved at the
    /// pattern alone.
    pub(super) fn literal_goals(&mut self, node: NodeId, path: NodeId, ty: T) {
        let View::Adt(def, _) = self.view(ty) else {
            return;
        };
        if let Some((init, pat)) = self.sem.let_init
            && init == node
            && self.cx.quantifiers
        {
            let goals = self.own_goals(pat, ty);
            let value = match self.stores_projection(def) {
                true => Value::Bound,
                false => Value::One,
            };
            self.sem.wf.values.extend(goals.into_iter().map(value));
            return;
        }
        let at = self.literal_site(node, path, def);
        // A constant's own value proves its declared type there.
        if self.sem.declared_value != Some(at) {
            self.value_goals(at, ty);
        }
    }

    /// Where struct expression `node` of aggregate `def` with path `path` is
    /// proved: at its path, or, when one of its fields is declared with a
    /// projection, at the field initializer it is the value of or itself.
    fn literal_site(&mut self, node: NodeId, path: NodeId, def: u32) -> NodeId {
        match self.stores_projection(def) {
            true if self.sem.field_value.is_some_and(|f| f.value == node) => self.consumer(node),
            true => node,
            false => path,
        }
    }

    /// [`Body::own_goals`] as a value's.
    fn value_goals(&mut self, node: NodeId, t: T) {
        let goals = self.own_goals(node, t);
        self.sem.wf.values.extend(goals.into_iter().map(Value::One));
    }

    /// The outlives predicates of struct expression `node` of type `ty`, at
    /// the pattern of the `let` it initializes when it has trait predicates
    /// too, else where [`Body::literal_goals`] proves those.
    pub(super) fn literal_wf(&mut self, node: NodeId, path: NodeId, ty: T) {
        let View::Adt(def, children) = self.view(ty) else {
            return;
        };
        let preds = self.cx.use_preds(def);
        let pattern = match self.sem.let_init {
            Some((init, pat)) if init == node => Some(pat),
            _ => None,
        };
        let bound = pattern.filter(|_| !preds.is_empty() && self.cx.quantifiers);
        let at = match bound {
            Some(pat) => pat,
            None => self.literal_site(node, path, def),
        };
        let types = &self.cx.out.types;
        let targs: Vec<T> = (0..self.inf.child_count(children, types))
            .map(|at| self.inf.child(children, types, at))
            .collect();
        let args = self.inf.adt_args(ty, types).unwrap_or(List::EMPTY);
        let regions: Vec<Region> = types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        self.use_outlives(at, def, &targs, Some(&regions));
    }

    /// Whether a field of aggregate `def` is declared with a projection of
    /// its parameters or lifetimes.
    fn stores_projection(&mut self, def: u32) -> bool {
        if let Some(&known) = self.cx.fields_projected.get(&def) {
            return known;
        }
        let fields = self.cx.field_types(def);
        let types = &self.cx.out.types;
        let projected = fields
            .into_iter()
            .any(|f| types.has_projections(f) && (types.has_params(f) || types.has_regions(f)));
        self.cx.fields_projected.insert(def, projected);
        projected
    }

    /// The message of value goal `g` ([`Body::finish_wf`]) failing at
    /// a written type, or of a goal [`Body::let_autos`] moved to its `let`:
    /// a body's well-formedness obligation, a quantified one's own. Any
    /// other goal's is the trait obligation, a constructor path's and a
    /// struct expression's too (the reference's).
    pub(super) fn written_message(&self, g: &super::solve::Goal) -> Option<&'static str> {
        let written = (self.sem.value_wf || !self.cx.semantics)
            && self.sem.wf_written.contains_key(&g.node.index());
        written.then_some(match g.binder > 0 {
            true => super::solve::UNPROVED,
            false => super::declproof::NOMINAL_BODY,
        })
    }

    /// The failure of the first `let` whose own type is an aggregate with a
    /// quantified bound nothing proves: the reference checks those before
    /// it reports any goal of the body (`let w = K(3u16); let v = H(4u16);`
    /// of `struct K<T: P>` and `struct H<T: for<'a> A<'a>>` at `v`), and
    /// leaves what the type's parts need to the values they come from.
    pub(super) fn unproved_local(&mut self) -> Option<super::TypeError> {
        if self.cx.semantics || self.inf.probing() || self.cx.out.traits.quantified.is_empty() {
            return None;
        }
        for at in 0..self.region_uses.len() {
            let super::useneeds::RegionUse::Local(t, site, _) = self.region_uses[at].1 else {
                continue;
            };
            let Some(ty) = self.complete(t) else {
                continue;
            };
            let TyKind::Adt { def, args, targs } = self.cx.out.types.kind(ty) else {
                continue;
            };
            if self
                .cx
                .quantified_unproved(self.def, (def, args, targs), (self.file, site))
            {
                return Some(self.error(site, super::solve::UNPROVED));
            }
        }
        None
    }

    /// Reports at `site`, the annotation or pattern of a `let` of type `t`,
    /// the auto traits of opaque types its initializer left unproved, where
    /// `t` is itself the aggregate that requires them: they are the local's
    /// own well-formedness (`let v = W(make());` of `struct W<T: Send>(T)`
    /// at `v`, a mere `W(make());` at `W`; the reference's). The hidden type
    /// is settled or not: they are the goals from serial `goals` on, or the
    /// leaks from `leaks` on.
    pub(super) fn let_autos(&mut self, site: NodeId, t: T, (goals, leaks): (u32, usize)) {
        let first = self.goals_since(goals);
        if self.cx.semantics || first == self.goals.len() && leaks == self.cx.leaks.records.len() {
            return;
        }
        let ty = self.complete(t).map(|ty| self.cx.out.types.kind(ty));
        let Some(TyKind::Adt { def, targs, .. }) = ty else {
            return;
        };
        let targs = self.cx.out.types.list(targs).to_vec();
        for p in self.cx.use_preds(def) {
            if !self.cx.out.traits.is_auto(p.def) {
                continue;
            }
            let needed = self.cx.instantiate_pred(p, &targs, None);
            if !matches!(self.cx.out.types.kind(needed[0]), TyKind::Opaque { .. }) {
                continue;
            }
            for at in first..self.goals.len() {
                if self.goals[at].def == p.def
                    && self.complete(self.goals[at].targs[0]) == Some(needed[0])
                {
                    self.goals[at].node = site;
                    self.sem.wf_written.insert(site.index(), ());
                }
            }
            let error = self.error(site, super::declproof::NOMINAL_BODY);
            for leak in &mut self.cx.leaks.records[leaks..] {
                if leak.def == p.def && leak.targs == needed {
                    (leak.node, leak.error) = (site, error.clone());
                }
            }
        }
    }

    /// The semantic view's goals of call `node` with callee `head` before
    /// its arguments are typed: a constructor's own `goals`, and those of
    /// the output of one `through` a function pointer or callable bound.
    pub(super) fn begin_call_wf(
        &mut self,
        (node, head): (NodeId, NodeId),
        (goals, known): (Option<Vec<Goal>>, Vec<T>),
        expect: Expect,
        through: Option<T>,
    ) -> CallWf {
        let constructs = goals.is_some();
        if self.cx.semantics {
            self.constructor_wf((node, head), goals.unwrap_or_default(), expect);
            if let Some(output) = through {
                self.value_goals(node, output);
            }
        }
        CallWf {
            through,
            constructs,
            known,
            typed: self.nodes.len(),
        }
    }

    /// Those of call `(node, callee, signature)` with `args` for `inputs`
    /// after them.
    pub(super) fn end_call_wf(
        &mut self,
        wf: CallWf,
        call: (NodeId, T, T),
        args: &[u32],
        inputs: &[T],
    ) {
        if !self.cx.semantics {
            return;
        }
        let (node, callee, signature) = call;
        match wf.through {
            Some(output) => self.pointer_wf((node, wf.typed), args, inputs, output),
            None => self.result_wf(node, callee, signature, wf.known),
        }
        if wf.constructs {
            self.note_built(call);
        }
    }

    /// Constructor call `node`'s own predicates `goals`, which its path
    /// `head` pushed: proved at the call once the body's types are known.
    /// The value of a constant proves its declared type there, and leaves
    /// the constructor's at the path. In a body with universal aliases, one
    /// checked against an expected type is typed under them and without: its
    /// goals naming a lifetime are two (`fn f<'x>(x: &'x u8) -> W<&'x u8> {
    /// W(x) }`; the reference's). One assigned to a place whose inputs are
    /// a projection's and a lifetime's leaves its goals at the path too.
    fn constructor_wf(&mut self, (node, head): (NodeId, NodeId), goals: Vec<Goal>, expect: Expect) {
        let site = match self.sem.declared_value == Some(node) {
            true => head,
            false => node,
        };
        if self.sem.assigned == Some(node) && self.projects_constructor(head) {
            let kept = goals.iter().cloned().map(Value::One);
            self.sem.wf.values.extend(kept);
        }
        let paired = !self.aliases.is_empty()
            && matches!(expect, Expect::Has(e) if !matches!(self.view(e), View::Var(_)));
        let sited = goals.into_iter().map(|g| Goal { node: site, ..g });
        let values = &mut self.sem.wf.values;
        match paired {
            true => values.extend(sited.map(Value::Paired)),
            false => values.extend(sited.map(Value::One)),
        }
    }

    /// Call `node` to item `callee`, whose signature here is `signature`
    /// and whose path gave the type arguments `known`
    /// ([`Body::projecting_arguments`]): a value it takes or gives is proved
    /// where the call moves it, after its arguments' own, when its aggregate
    /// is declared with a field that is a projection
    /// ([`Body::result_goals`]).
    pub(super) fn result_wf(&mut self, node: NodeId, callee: T, signature: T, known: Vec<T>) {
        let View::FnItem(def, ..) = self.view(callee) else {
            return;
        };
        if self.cx.k.defs[def as usize].kind == DefKind::Function {
            let call = CallResult {
                node,
                callee,
                signature,
                known,
            };
            match self.projects_lifetimes(callee) {
                true => self.sem.wf.results.push(call),
                false => self.sem.wf.values.push(Value::Call(call)),
            }
        }
    }

    /// The inputs and the result item `callee` declares.
    pub(super) fn declared_signature(&mut self, callee: T) -> Option<(List, TyId)> {
        let View::FnItem(def, ..) = self.view(callee) else {
            return None;
        };
        let (types, out) = (&self.cx.out.types, &self.cx.out);
        let declared = out.assoc.declared_fns.get(&def);
        let TyKind::FnItem { sig, .. } = types.kind(*declared.unwrap_or(&out.def_ty[def as usize]))
        else {
            return None;
        };
        match types.kind(sig) {
            TyKind::Function { params, result, .. } => Some((params, result)),
            _ => None,
        }
    }

    /// Whether item `callee` declares an input as a projection over
    /// lifetimes.
    fn projects_lifetimes(&mut self, callee: T) -> bool {
        let Some((params, _)) = self.declared_signature(callee) else {
            return false;
        };
        let types = &self.cx.out.types;
        types.list(params).iter().any(
            |&t| matches!(types.kind(t), TyKind::Projection { args, .. } if args != List::EMPTY),
        )
    }

    /// The type arguments of item `callee`, all known before its arguments
    /// are typed, when it declares an input as a projection and none as one
    /// over lifetimes (the semantic view).
    pub(super) fn projecting_arguments(&mut self, callee: T) -> Vec<T> {
        if !self.cx.semantics {
            return Vec::new();
        }
        let Some((params, _)) = self.declared_signature(callee) else {
            return Vec::new();
        };
        let View::FnItem(_, _, list) = self.view(callee) else {
            return Vec::new();
        };
        let types = &self.cx.out.types;
        let mut projects = false;
        for &t in types.list(params) {
            if let TyKind::Projection { args, .. } = types.kind(t) {
                if args != List::EMPTY {
                    return Vec::new();
                }
                projects = true;
            }
        }
        let mut known = Vec::new();
        if !projects {
            return known;
        }
        for at in 0..self.inf.child_count(list, types) {
            let t = self.inf.child(list, types, at);
            let t = self.inf.shallow(t);
            if t.as_canon().is_none() {
                return Vec::new();
            }
            known.push(t);
        }
        known
    }

    /// Pushes the trait goals of the projections the item of `call` declares
    /// its inputs as, each once.
    fn push_input_goals(&mut self, call: &CallResult) {
        let Some((params, _)) = self.declared_signature(call.callee) else {
            return;
        };
        let types = &self.cx.out.types;
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut inputs = Vec::new();
        for &t in types.list(params) {
            if let TyKind::Projection {
                owner, args, targs, ..
            } = types.kind(t)
                && seen.insert(t, ()).is_none()
            {
                inputs.push(super::traits::TraitRef {
                    def: owner,
                    args,
                    targs,
                });
            }
        }
        self.push_goals(call.node, &inputs, &call.known);
    }

    /// Whether constructor path `head` names a tuple struct over lifetimes
    /// with a field declared as a projection.
    fn projects_constructor(&mut self, head: NodeId) -> bool {
        let t = self.nodes.iter().rev().find(|&&(n, _)| n == head.index());
        let Some(&(_, t)) = t else {
            return false;
        };
        let View::FnItem(_, sig, _) = self.view(t) else {
            return false;
        };
        let View::Function { result, .. } = self.view(sig) else {
            return false;
        };
        matches!(self.view(result), View::Adt(def, _) if self.projects_inputs(def))
    }

    /// Whether aggregate `def` is a tuple struct over lifetimes with a field
    /// declared as a projection.
    fn projects_inputs(&mut self, def: u32) -> bool {
        let records = &self.cx.out.records;
        let tuple = records.of_def.get(&def).is_some_and(|&at| {
            let a = records.adts[at as usize];
            !a.is_enum && records.variants[a.first as usize].ctor != crate::names::NONE
        });
        tuple && !self.cx.out.generics_of(def).0.is_empty() && self.stores_projection(def)
    }

    /// The semantic view of call `node` through a function pointer or a
    /// callable bound, its `args` typed since the body recorded `typed`
    /// node types: what its `output` and each formal input name, the latter
    /// at its argument (the path of a constructor call there, the call
    /// itself for one that diverges).
    fn pointer_wf(
        &mut self,
        (node, typed): (NodeId, usize),
        args: &[u32],
        inputs: &[T],
        output: T,
    ) {
        let mut goals = self.named_goals(node, output);
        let named: Vec<Vec<Goal>> = (args.iter().zip(inputs))
            .map(|(&arg, &t)| self.named_goals(NodeId::from_index(arg), t))
            .collect();
        // The arguments' types, recorded in their order.
        let mut sites = vec![node; named.len()];
        let mut from = self.nodes.len();
        for at in (0..named.len()).rev().filter(|&at| !named[at].is_empty()) {
            let arg = NodeId::from_index(args[at]);
            let found = self.nodes[typed..from]
                .iter()
                .rposition(|&(n, _)| n == args[at]);
            let Some(found) = found else {
                sites[at] = arg;
                continue;
            };
            from = typed + found;
            if !self.is_never(self.nodes[from].1) {
                sites[at] = self.constructor_path(arg).unwrap_or(arg);
            }
        }
        for (named, site) in named.into_iter().zip(sites) {
            goals.extend(named.into_iter().map(|g| Goal { node: site, ..g }));
        }
        self.sem.wf.calls.extend(goals);
    }

    /// The path of constructor call `node`.
    fn constructor_path(&self, node: NodeId) -> Option<NodeId> {
        let Kind::Call { callee, .. } = self.ast.node(node).kind else {
            return None;
        };
        let def = (self.cx).reference(self.file, self.ungrouped(callee), Ns::Value)?;
        let kind = self.cx.k.defs[def as usize].kind;
        matches!(kind, DefKind::Constructor | DefKind::Variant).then_some(callee)
    }

    /// Constant `def`'s value read at path `node`, of type `t`: an early
    /// evaluation elaborates its storage ([`Cx::ready_storage`]), and the
    /// semantic view proves it well formed at its consumer (PA20:
    /// `<u8 as A>::C: W<u8>` proves `u8: P` at the path, or at the tuple
    /// or `let` pattern it goes into).
    pub(super) fn constant_wf(&mut self, node: NodeId, def: u32, t: T) -> TResult<()> {
        let kind = self.cx.k.defs[def as usize].kind;
        // An ordinary body's read value is laid out after its writeback
        // ([`Body::value_layouts`]).
        if self.cx.semantics && self.cx.anon.depth == 0 {
            match (kind, t.as_canon()) {
                (DefKind::Const, _) => self.sem.value_reads.push(t),
                (DefKind::Static, Some(ty)) => self.value_layout(ty),
                _ => {}
            }
        }
        if kind != DefKind::Const {
            return Ok(());
        }
        // A trait constant's waits for its selection, after the body's
        // writeback in the semantic view ([`Body::early_read_storage`]).
        if self.cx.semantics
            && self.cx.out.traits.member_of.contains_key(&def)
            && self.cx.anon.depth > 0
            && !self.cx.ready.indexed
        {
            self.sem.early_reads.push(t);
        } else if let Some(ty) = t.as_canon() {
            self.cx.ready_storage(ty, false)?;
        }
        if self.cx.semantics && self.cx.out.traits.member_of.contains_key(&def) {
            self.read_wf(node, t);
        }
        Ok(())
    }

    /// The semantic view of associated constant `node`'s value of type `t`:
    /// in a constant a declaration writes, whose storage it readies, each
    /// aggregate it names, where the value goes unless it is no aggregate;
    /// in a body only a tuple struct's over lifetimes whose field is a
    /// projection.
    fn read_wf(&mut self, node: NodeId, t: T) {
        let own = match self.view(t) {
            View::Adt(def, _) => Some(def),
            _ => None,
        };
        if self.sem.declared_constant {
            let site = own.map_or(node, |_| self.consumer(node));
            let goals = self.named_goals(site, t);
            self.sem.wf.values.extend(goals.into_iter().map(Value::One));
        } else if own.is_some_and(|def| self.projects_inputs(def)) {
            self.value_goals(node, t);
        }
    }

    /// The semantic view of a constant's or static's declared type `ty`:
    /// what it names at its value.
    pub(super) fn declared_value_wf(&mut self, ty: TyId) {
        if self.cx.semantics {
            let goals = self.named_goals(self.root, T::canon(ty));
            self.sem.wf.values.extend(goals.into_iter().map(Value::One));
        }
    }

    /// The semantic view of the types the body wrote since `first` (an
    /// index into its typed nodes): each names its own type's predicates at
    /// its node, an alias what it stands for. A projection over lifetimes,
    /// one of `sites` or settled before, repeats what its arguments name.
    pub(super) fn written_wf(&mut self, first: usize, sites: &[(u32, TyId, u32)]) {
        if !self.cx.semantics {
            return;
        }
        let sites: FxMap<u32, TyId> = sites.iter().map(|&(node, t, _)| (node, t)).collect();
        for at in first..self.nodes.len() {
            let (node, t) = self.nodes[at];
            let key = super::node_key(self.file, node);
            let settled = &self.cx.annotation_regions.settled;
            let applied = (sites.get(&node).copied()).or(settled.get(&key).map(|&(_, t)| t));
            let node = NodeId::from_index(node);
            if let Some(ty) = applied.filter(|&t| t != crate::names::NONE) {
                self.applied_wf(node, ty);
            }
            if !matches!(self.view(t), View::Adt(..)) || self.names_assoc_type(node) {
                continue;
            }
            if self.has_goals(t) {
                self.sem.wf_written.insert(node.index(), ());
                self.sem.wf.written.push((node, t, false));
            }
        }
    }

    /// Whether aggregate `t` is declared with trait predicates.
    fn has_goals(&mut self, t: T) -> bool {
        match self.view(t) {
            View::Adt(def, _) => !self.cx.use_preds(def).is_empty(),
            _ => false,
        }
    }

    /// Whether type path `node` names a trait's associated type.
    fn names_assoc_type(&self, node: NodeId) -> bool {
        matches!(self.ast.node(node).kind, Kind::Qualified { .. })
            || self
                .cx
                .reference(self.file, node, Ns::Type)
                .is_some_and(|def| self.cx.out.traits.member_of.contains_key(&def))
    }

    /// The semantic view of projection `ty` written at `node`: what its
    /// arguments name, once more at its path when it is over a lifetime
    /// other than `'static`.
    fn applied_wf(&mut self, node: NodeId, ty: TyId) {
        let mut regions = Vec::new();
        super::semantic::regions_of(&self.cx.out.types, ty, &mut regions);
        if regions.iter().all(|&r| r == Region::STATIC) {
            return;
        }
        let TyKind::Projection { targs, .. } = self.cx.out.types.kind(ty) else {
            return;
        };
        let targs = self.cx.out.types.list(targs).to_vec();
        let targs = targs.into_iter().map(|t| (node, T::canon(t), true));
        self.sem.wf.written.extend(targs);
    }

    /// A `let` of type `t`, before its initializer is typed. LowIR has the
    /// quantified predicates of the aggregates its annotation names, or of
    /// the aggregate its initializer is, at the pattern
    /// ([`Typed::local_needs`]).
    pub(super) fn let_needs(
        &mut self,
        pat: NodeId,
        init: Option<NodeId>,
        annotation: Option<NodeId>,
        t: T,
    ) {
        if !self.cx.semantics
            && !self.cx.out.traits.quantified.is_empty()
            && (annotation.is_some() || init.is_some())
        {
            let site = annotation.unwrap_or(pat);
            let local = super::useneeds::RegionUse::Local(t, site, annotation.is_some());
            self.region_uses.push((pat, local));
        }
    }

    /// The semantic view of a `let` without annotation whose initializer
    /// `init` gave it type `t`: its own type's predicates at its pattern.
    /// One not known then, or assigned later, proves nothing; nor does an
    /// aggregate declared with a field that is a projection moved from
    /// another place, proved where it was made. The trait views took a
    /// struct expression's before its fields ([`Body::literal_goals`]).
    pub(super) fn let_wf(&mut self, pat: NodeId, init: NodeId, t: T) {
        let literal = self.cx.quantifiers
            && matches!(
                self.ast.node(self.ungrouped(init)).kind,
                Kind::Struct { .. }
            );
        if !self.cx.semantics || literal {
            return;
        }
        if let View::Adt(def, _) = self.view(t)
            && self.stores_projection(def)
            && self.moves_place(init)
        {
            return;
        }
        self.value_goals(pat, t);
    }

    /// Whether expression `node` reads a local or a place inside one.
    fn moves_place(&self, node: NodeId) -> bool {
        let mut node = self.ungrouped(node);
        loop {
            node = self.ungrouped(match self.ast.node(node).kind {
                Kind::Field { value, .. }
                | Kind::Index { value, .. }
                | Kind::Unary {
                    op: crate::syntax::UnOp::Deref,
                    operand: value,
                } => value,
                Kind::Name | Kind::Path { .. } => {
                    let def = self.cx.reference(self.file, node, Ns::Value);
                    let kind = def.map(|def| self.cx.k.defs[def as usize].kind);
                    return matches!(kind, Some(DefKind::Local | DefKind::Parameter));
                }
                _ => return false,
            });
        }
    }

    /// The type `t` that segment `node` of a value path writes or projects
    /// before a member it selects: its own type's predicates there.
    pub(super) fn prefix_wf(&mut self, node: NodeId, t: T) {
        if self.cx.semantics {
            self.value_goals(node, t);
        }
    }

    /// Where a `let`'s own type is proved well formed ([`Body::let_wf`]):
    /// its pattern when it is a by-value binding or `_`, else its
    /// initializer (a by-ref binding borrows a temporary).
    pub(super) fn let_wf_site(&self, pat: NodeId, init: Option<NodeId>) -> NodeId {
        let simple = matches!(
            self.ast.node(pat).kind,
            Kind::Wildcard
                | Kind::Binding {
                    sub: None,
                    by_ref: false,
                    ..
                }
        );
        match init {
            Some(init) if !simple => init,
            _ => pat,
        }
    }

    /// The trait predicates of each aggregate `t` names at `node`, each
    /// type once: components last first, a function pointer's inputs last
    /// first, then its output (the reference's well-formedness walk). An
    /// aggregate over a lifetime its function pointer binds is that
    /// pointer's.
    fn named_goals(&mut self, node: NodeId, t: T) -> Vec<Goal> {
        let mark = self.goals.len();
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut stack = vec![(t, false)];
        // Types nest at most PA4's nesting budget.
        let mut budget = 4096u32;
        while let Some((t, pointer)) = stack.pop() {
            let known = self.inf.resolved_ty(t);
            if budget == 0 || known.is_some_and(|ty| seen.insert(ty, ()).is_some()) {
                continue;
            }
            budget -= 1;
            let mut within = pointer;
            let list = match self.view(t) {
                View::Adt(_, list) => {
                    let types = &self.cx.out.types;
                    let args = self.inf.adt_args(t, types).unwrap_or(List::EMPTY);
                    let bound = |&r: &u32| Region::from_raw(r).as_bound().is_some();
                    if !pointer || !types.list(args).iter().any(bound) {
                        self.push_own_goals(node, t);
                    }
                    list
                }
                View::Tuple(list) => list,
                View::Reference(_, _, e)
                | View::Pointer(_, e)
                | View::Slice(e)
                | View::Array(e, _)
                | View::ArrayN(e, _) => {
                    stack.push((e, pointer));
                    continue;
                }
                View::Function { params, result, .. } => {
                    within = true;
                    stack.push((result, true));
                    params
                }
                _ => continue,
            };
            let types = &self.cx.out.types;
            for at in 0..self.inf.child_count(list, types) {
                stack.push((self.inf.child(list, types, at), within));
            }
        }
        self.goals.split_off(mark)
    }

    /// The body's well-formedness goals ([`WfGoals`]) over types still
    /// unknown.
    pub(super) fn open_wf_goals(&mut self) -> Vec<Goal> {
        let wf = std::mem::take(&mut self.sem.wf);
        let mut goals: Vec<Goal> = wf.calls.clone();
        for value in &wf.values {
            if let Value::One(goal) | Value::Paired(goal) | Value::Bound(goal) = value {
                goals.push(goal.clone());
            }
        }
        for &(node, t, _) in &wf.written {
            if self.has_vars(t) {
                goals.extend(self.own_goals(node, t));
            }
        }
        self.sem.wf = wf;
        goals.retain(|g| g.targs.iter().any(|&t| self.has_vars(t)));
        goals
    }

    /// Proves the body's well-formedness goals ([`WfGoals`]) as it ends:
    /// those of its calls through function pointers, then its values', then
    /// its written types'.
    pub(super) fn finish_wf(&mut self) -> TResult<()> {
        let mut wf = std::mem::take(&mut self.sem.wf);
        if !wf.calls.is_empty() {
            self.goals.append(&mut wf.calls);
            self.finish_goals()?;
        }
        if wf.values.is_empty() && wf.results.is_empty() && wf.written.is_empty() {
            return Ok(());
        }
        self.sem.value_wf = true;
        let done = self.prove_values(wf);
        self.sem.value_wf = false;
        done
    }

    /// Proves the goals `wf` holds after the calls through pointers'.
    fn prove_values(&mut self, wf: WfGoals) -> TResult<()> {
        for value in wf.values {
            match value {
                Value::One(goal) => self.goals.push(goal),
                Value::Paired(goal) => {
                    if self.names_lifetime(&goal) {
                        self.goals.push(goal.clone());
                    }
                    self.goals.push(goal);
                }
                Value::Call(call) => self.result_goals(call),
                Value::Bound(mut goal) => {
                    if self.names_lifetime(&goal) {
                        // The aliases are numbered in the goals' order.
                        self.finish_goals()?;
                        self.alias_value(&mut goal);
                    }
                    self.goals.push(goal);
                }
            }
        }
        for result in wf.results {
            self.result_goals(result);
        }
        self.finish_goals()?;
        // The assumptions under the body's aliases are interned before the
        // written types' predicates.
        if !wf.written.is_empty() && !self.aliases.is_empty() {
            self.aliased_env();
        }
        for (node, t, named) in wf.written {
            match named {
                true => {
                    let goals = self.named_goals(node, t);
                    self.goals.extend(goals);
                }
                false => self.push_own_goals(node, t),
            }
        }
        self.sem.written_wf = true;
        let done = self.finish_goals();
        self.sem.written_wf = false;
        done
    }

    /// Puts goal `g`, whose types are known, under the body's universal
    /// aliases, created at its node when the body has none.
    fn alias_value(&mut self, g: &mut Goal) {
        self.ensure_aliases(g.node);
        let aliases = std::mem::take(&mut self.aliases);
        for t in g.targs.iter_mut() {
            if let Some(ty) = self.complete(*t) {
                *t = T::canon(self.cx.out.types.substitute(ty, &aliases));
            }
        }
        if let Some(regions) = g.regions {
            let raws = self.cx.out.types.list(regions).iter();
            let regions: Vec<u32> = raws
                .map(|&r| super::semantic::alias(&aliases, Region::from_raw(r)).raw())
                .collect();
            g.regions = Some(self.cx.out.types.intern_list(&regions));
        }
        self.aliases = aliases;
    }

    /// The goals of call `call` ([`Body::result_wf`]): each type its result
    /// and inputs are that is an aggregate declared with a field that is a
    /// projection, after those of the projections its inputs are. Without
    /// one, an input over lifetimes that only its result stores proves both
    /// the result and the aggregate that stores it.
    fn result_goals(&mut self, call: CallResult) {
        let View::Function { params, result, .. } = self.view(call.signature) else {
            return;
        };
        let count = self.inf.child_count(params, &self.cx.out.types);
        let mut stored: Vec<T> = Vec::new();
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        for at in 0..=count {
            let t = match at {
                0 => result,
                _ => self.inf.child(params, &self.cx.out.types, at - 1),
            };
            if let View::Adt(def, _) = self.view(t)
                && self.stores_projection(def)
                && let Some(ty) = self.complete(t)
                && seen.insert(ty, ()).is_none()
            {
                stored.push(t);
            }
        }
        if !stored.is_empty() {
            if !call.known.is_empty() {
                self.push_input_goals(&call);
            }
        } else if let Some(ty) = self.storing_aggregate(call.callee, result) {
            stored = vec![result, T::canon(ty)];
        }
        for t in stored {
            self.push_own_goals(call.node, t);
        }
    }

    /// The aggregate inside a call's result `result` that stores an input
    /// of item `callee`: the only one declared as some projection over
    /// lifetimes, held once, by structs alone.
    fn storing_aggregate(&mut self, callee: T, result: T) -> Option<TyId> {
        let (params, declared) = self.declared_signature(callee)?;
        let types = &self.cx.out.types;
        let mut inputs: FxMap<TyId, u32> = FxMap::default();
        for &t in types.list(params) {
            if matches!(types.kind(t), TyKind::Projection { args, .. } if args != List::EMPTY) {
                *inputs.entry(t).or_default() += 1;
            }
        }
        inputs.retain(|_, count| *count == 1);
        if inputs.is_empty() || !matches!(types.kind(declared), TyKind::Adt { .. }) {
            return None;
        }
        // The structs the result holds, as declared and here, each with the
        // one it was first met in and whether another holds it too.
        let mut held = vec![(declared, self.complete(result)?, usize::MAX, false)];
        let mut index: FxMap<TyId, usize> = FxMap::default();
        let mut storing = None;
        let mut at = 0;
        while at < held.len() {
            let (as_declared, here, ..) = held[at];
            if let TyKind::Adt { def, .. } = self.cx.out.types.kind(as_declared)
                && self.is_struct(def)
            {
                for field in self.cx.field_types(def) {
                    let nominal = matches!(self.cx.out.types.kind(field), TyKind::Adt { .. });
                    let declared = self.field_under(field, as_declared);
                    if inputs.contains_key(&declared) {
                        if storing.replace(at).is_some() {
                            return None;
                        }
                    } else if let Some(&seen) = index.get(&declared) {
                        held[seen].3 = true;
                    } else if nominal {
                        index.insert(declared, held.len());
                        let here = self.field_under(field, here);
                        held.push((declared, here, at, false));
                    }
                }
            }
            at += 1;
        }
        let storing = storing?;
        let mut up = storing;
        while up != usize::MAX {
            if held[up].3 {
                return None;
            }
            up = held[up].2;
        }
        Some(held[storing].1)
    }

    fn is_struct(&self, def: u32) -> bool {
        let records = &self.cx.out.records;
        let adt = records.of_def.get(&def);
        adt.is_some_and(|&at| !records.adts[at as usize].is_enum)
    }

    /// Field type `field` of aggregate type `ty`, under its arguments.
    fn field_under(&mut self, field: TyId, ty: TyId) -> TyId {
        let TyKind::Adt { args, targs, .. } = self.cx.out.types.kind(ty) else {
            return field;
        };
        let types = &mut self.cx.out.types;
        let regions: Vec<Region> = (types.list(args).iter())
            .map(|&r| Region::from_raw(r))
            .collect();
        let targs = types.list(targs).to_vec();
        types.subst(
            field,
            Subst {
                regions: Some(&regions),
                types: &targs,
            },
        )
    }

    /// Whether an argument of goal `g` names a lifetime.
    fn names_lifetime(&mut self, g: &Goal) -> bool {
        g.regions.is_some_and(|l| l != List::EMPTY)
            || (g.targs.iter()).any(|&t| {
                (self.inf.resolved_ty(t)).is_some_and(|ty| self.cx.out.types.has_regions(ty))
            })
    }
}

/// [`signature_uses`] of a parameter's or a result's type `ty` in the
/// reference's walk order (last component first; a function pointer's
/// inputs last first, then its output), each aggregate type once outside
/// function pointers and once inside them.
pub(super) fn param_uses(
    types: &super::ty::Types,
    ty: TyId,
) -> Vec<(u32, Vec<TyId>, Vec<Region>, u32)> {
    let mut uses = Vec::new();
    let mut seen: FxMap<(TyId, bool), ()> = FxMap::default();
    let mut stack = vec![(ty, 0u32)];
    while let Some((t, depth)) = stack.pop() {
        if seen.insert((t, depth > 0), ()).is_some() {
            continue;
        }
        match types.kind(t) {
            TyKind::Adt { def, args, targs } => {
                let items: Vec<TyId> = types.list(targs).to_vec();
                let regions: Vec<Region> = types
                    .list(args)
                    .iter()
                    .map(|&r| Region::from_raw(r))
                    .collect();
                stack.extend(items.iter().map(|&t| (t, depth)));
                uses.push((def, items, regions, depth));
            }
            TyKind::Reference { referent: e, .. }
            | TyKind::Pointer { pointee: e, .. }
            | TyKind::Slice(e) => stack.push((e, depth)),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push((elem, depth)),
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&t| (t, depth))),
            TyKind::Function { params, result, .. } => {
                stack.push((result, depth + 1));
                stack.extend(types.list(params).iter().map(|&t| (t, depth + 1)));
            }
            _ => {}
        }
    }
    uses
}
