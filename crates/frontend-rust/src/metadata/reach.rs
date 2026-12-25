//! What of a crate its clients can reach: what its metadata publishes.
//!
//! A client starts at the public names. From a declaration it reaches what
//! its record names: the types of a signature or a field, private ones
//! included, the traits of its bounds, a public type's public members. It
//! reaches an implementation once it can name the trait and every type in
//! its header, and from a body that it compiles all that the body calls. A
//! private function that only ordinary functions call is reached by none:
//! those are compiled here and called by their symbols.
//!
//! The answer is needed before the crate is lowered, as the published
//! declarations come first in its numbering ([`super::numbers`]) and the
//! numbers are part of symbols and type identities. What the exporter meets
//! beyond it is published too, with a later number
//! ([`super::export`]): a walk that misses something costs a dependent a
//! compilation, but no declaration.

use crate::bodies::{Bodies, BodyKind, Place, Rvalue, StmtKind};
use crate::names::{Crate, DefKind, FxMap, NONE, Ns, PUBLIC};
use crate::syntax::{AsmDir, ItemKind, Kind, NodeId};
use crate::types::traits::TraitRef;
use crate::types::ty::{List, TyId, TyKind, Types};
use crate::types::{Subject, Typed};

/// The most values of a function whose calls an optimized crate may expand
/// in the bodies that it publishes ([`super::inlining`]): about twice what
/// one costs there.
const EXPANDED: usize = 48;

/// The bodies of a crate and which of them its clients compile.
#[derive(Clone, Copy)]
pub struct Templates<'a> {
    pub bodies: &'a Bodies,
    /// The number of the crate's own.
    pub count: usize,
    /// The functions that the crate's object defines for its clients.
    pub provided: &'a FxMap<u32, ()>,
    /// The functions' hints for their generated code.
    pub hints: &'a FxMap<u32, u8>,
    /// Whether small calls are expanded in the published bodies.
    pub optimized: bool,
}

/// Whether the clients of `k` may be told only of what they reach. A `macro`
/// names what its own module sees, private or not.
pub fn limits(k: &Crate) -> bool {
    let scoped = |def: u32| {
        let d = &k.defs[def as usize];
        let ast = |file: u32| &k.files[file as usize].ast;
        d.kind == DefKind::Macro
            && d.file != NONE
            && matches!(ast(d.file).node(NodeId::from_index(d.node)).kind, Kind::Item(id)
                if matches!(ast(d.file).item(id).kind, ItemKind::MacroDef { .. }))
    };
    !k.own_defs().any(scoped)
}

/// The own definitions that the public names of `k` are bound to: those of
/// its public modules, whatever modules define them.
fn public(k: &Crate) -> Vec<u32> {
    let mut module_of: FxMap<u32, u32> = FxMap::default();
    module_of.extend((0..).zip(&k.modules).map(|(m, module)| (module.def, m)));
    let unnamed = super::unnamed::public(k);
    let mut seen = vec![false; k.modules.len()];
    let mut queue = vec![0];
    seen[0] = true;
    let mut found = Vec::new();
    while let Some(module) = queue.pop() {
        let scope = k.modules[module as usize].scope;
        for b in k.each_binding(scope) {
            if b.access != PUBLIC || b.member || b.ambiguous || b.ns == Ns::Macro {
                continue;
            }
            found.push(b.def);
            if let Some(&m) = module_of.get(&b.def)
                && !std::mem::replace(&mut seen[m as usize], true)
            {
                queue.push(m);
            }
        }
        found.extend(super::unnamed::of_scope(&unnamed, scope).map(|&(_, def)| def));
    }
    found
}

/// The definitions of `k` that a client reaches from its public names and
/// from `roots`, by definition.
pub fn reached(
    k: &Crate,
    typed: &Typed,
    templates: Templates<'_>,
    roots: impl IntoIterator<Item = u32>,
) -> Vec<bool> {
    let mut walk = Walk::new(k, typed, templates);
    for def in public(k).into_iter().chain(roots) {
        walk.reach(def);
    }
    walk.run();
    walk.found
}

/// A trait implementation or an inherent one that waits for its header.
struct Header {
    /// Its `Self` definition.
    def: u32,
    /// How many of the definitions it names are not reached.
    missing: u32,
}

struct Walk<'a> {
    k: &'a Crate,
    typed: &'a Typed,
    templates: Templates<'a>,
    found: Vec<bool>,
    defs: Vec<u32>,
    types: Vec<TyId>,
    /// The types that were met.
    seen: Vec<bool>,
    /// The types whose names [`Walk::named`] looks for.
    parts: Vec<TyId>,
    headers: Vec<Header>,
    /// The headers that name each definition.
    waiting: Lists,
    /// Each inherent implementation's members.
    members: FxMap<u32, Vec<u32>>,
    /// The type definition of each variant.
    variants: FxMap<u32, u32>,
    /// The type that is stated for each definition.
    stated: Vec<TyId>,
    /// Each definition's bodies: its own, its closures' and its inline
    /// constants'.
    bodies: Lists,
}

/// A list of numbers for each definition.
struct Lists {
    /// Each definition's first item in `items`.
    first: Vec<u32>,
    /// Each item and the next one's place.
    items: Vec<(u32, u32)>,
}

impl Lists {
    fn new(defs: usize) -> Lists {
        Lists {
            first: vec![NONE; defs],
            items: Vec::new(),
        }
    }

    fn add(&mut self, def: u32, item: u32) {
        let first = &mut self.first[def as usize];
        self.items.push((item, *first));
        *first = self.items.len() as u32 - 1;
    }

    /// The items of `def`: a cursor for [`Lists::next`].
    fn of(&self, def: u32) -> u32 {
        self.first[def as usize]
    }

    fn next(&self, cursor: &mut u32) -> Option<u32> {
        let &(item, next) = self.items.get(*cursor as usize)?;
        *cursor = next;
        Some(item)
    }
}

/// Calls `each` with the types that `ty` is built of.
#[inline]
fn parts(types: &Types, ty: TyId, mut each: impl FnMut(TyId)) {
    match types.kind(ty) {
        TyKind::Never | TyKind::Prim(_) | TyKind::Foreign { .. } | TyKind::Param { .. } => {}
        TyKind::Tuple(items) => types.list(items).iter().for_each(|&part| each(part)),
        TyKind::Array { elem, .. } | TyKind::Slice(elem) => each(elem),
        TyKind::ArrayN { elem, len } => {
            each(elem);
            each(len);
        }
        TyKind::Pattern { base, .. } => each(base),
        TyKind::Pointer { pointee, .. } => each(pointee),
        TyKind::Reference { referent, .. } => each(referent),
        TyKind::Function { params, result, .. } => {
            types.list(params).iter().for_each(|&part| each(part));
            each(result);
        }
        TyKind::ConstParam { ty, .. } | TyKind::ConstValue { ty, .. } => each(ty),
        TyKind::FnItem { sig, targs, .. } => {
            each(sig);
            types.list(targs).iter().for_each(|&part| each(part));
        }
        TyKind::Adt { targs, .. }
        | TyKind::Dynamic { targs, .. }
        | TyKind::Projection { targs, .. }
        | TyKind::Closure { targs, .. }
        | TyKind::Opaque { targs, .. } => types.list(targs).iter().for_each(|&part| each(part)),
    }
}

impl<'a> Walk<'a> {
    fn new(k: &'a Crate, typed: &'a Typed, templates: Templates<'a>) -> Walk<'a> {
        let mut bodies = Lists::new(k.defs.len());
        for (at, body) in (0..).zip(&templates.bodies.bodies[..templates.count]) {
            bodies.add(body.def, at);
        }
        let own = |def: &u32| !k.imported.contains(*def);
        let mut members: FxMap<u32, Vec<u32>> = FxMap::default();
        for (&member, &header) in &typed.inherent_impls {
            if own(&member) {
                members.entry(header).or_default().push(member);
            }
        }
        let variants = (typed.adts.variant_of.iter())
            .filter(|&(def, _)| own(def) && k.defs[*def as usize].ns == Ns::Type)
            .map(|(&def, &variant)| (variant, def));
        let mut stated = vec![NONE; k.defs.len()];
        for &(def, ty) in &typed.def_types {
            stated[def as usize] = ty;
        }
        let mut walk = Walk {
            k,
            typed,
            templates,
            found: vec![false; k.defs.len()],
            defs: Vec::new(),
            types: Vec::new(),
            seen: vec![false; typed.types.len()],
            parts: Vec::new(),
            headers: Vec::new(),
            waiting: Lists::new(k.defs.len()),
            variants: variants.collect(),
            members,
            stated,
            bodies,
        };
        let mut named = Vec::new();
        for imp in &typed.traits.impls {
            if own(&imp.self_def) && imp.tref.def != NONE {
                named.push(imp.tref.def);
                walk.named(typed.types.list(imp.tref.targs), &mut named);
                walk.wait(imp.self_def, &mut named);
            }
        }
        let inherent: Vec<(u32, u32)> = (walk.members.iter())
            .filter_map(|(&header, members)| Some((header, *members.first()?)))
            .collect();
        for (header, member) in inherent {
            if let Some(ty) = typed.inherent_headers.get(&member) {
                walk.named(std::slice::from_ref(ty), &mut named);
            }
            walk.wait(header, &mut named);
        }
        walk
    }

    /// Reaches implementation `def` once all of `named` are; empties that.
    fn wait(&mut self, def: u32, named: &mut Vec<u32>) {
        let at = self.headers.len() as u32;
        named.retain(|&def| !self.k.imported.contains(def));
        named.sort_unstable();
        named.dedup();
        let missing = named.len() as u32;
        self.headers.push(Header { def, missing });
        named.drain(..).for_each(|def| self.waiting.add(def, at));
        if missing == 0 {
            self.header(at);
        }
    }

    /// Adds the nominal types, traits and extern types that `types` name.
    fn named(&mut self, types: &[TyId], named: &mut Vec<u32>) {
        let types_of = &self.typed.types;
        let mut stack = std::mem::take(&mut self.parts);
        stack.extend(types);
        while let Some(ty) = stack.pop() {
            match types_of.kind(ty) {
                TyKind::Adt { def, targs, .. } => {
                    named.push(def);
                    stack.extend(types_of.list(targs));
                }
                TyKind::Foreign { def } => named.push(def),
                TyKind::Dynamic { shape, targs, .. } => {
                    let shape = types_of.dyn_shape(shape);
                    named.extend(Some(shape.principal).filter(|&def| def != NONE));
                    named.extend(shape.autos);
                    stack.extend(types_of.list(targs));
                }
                _ => parts(types_of, ty, |part| stack.push(part)),
            }
        }
        self.parts = stack;
    }

    fn reach(&mut self, def: u32) {
        let own = (def as usize) < self.found.len() && !self.k.imported.contains(def);
        if own && !std::mem::replace(&mut self.found[def as usize], true) {
            self.defs.push(def);
        }
    }

    fn reach_all(&mut self, defs: impl IntoIterator<Item = u32>) {
        defs.into_iter().for_each(|def| self.reach(def));
    }

    fn ty(&mut self, ty: TyId) {
        if let Some(seen) = self.seen.get_mut(ty as usize)
            && !std::mem::replace(seen, true)
        {
            self.types.push(ty);
        }
    }

    fn list(&mut self, types: List) {
        let typed = self.typed;
        typed.types.list(types).iter().for_each(|&ty| self.ty(ty));
    }

    fn bound(&mut self, tref: TraitRef) {
        self.reach(tref.def);
        self.list(tref.targs);
    }

    fn bounds(&mut self, range: (u32, u32)) {
        let typed = self.typed;
        for pred in &typed.traits.preds[range.0 as usize..range.1 as usize] {
            self.bound(pred.tref);
        }
    }

    fn run(&mut self) {
        loop {
            if let Some(ty) = self.types.pop() {
                self.name(ty);
            } else if let Some(def) = self.defs.pop() {
                self.declare(def);
            } else {
                return;
            }
        }
    }

    /// Reaches what type `ty` names.
    fn name(&mut self, ty: TyId) {
        let typed = self.typed;
        parts(&typed.types, ty, |part| self.ty(part));
        match typed.types.kind(ty) {
            TyKind::Adt { def, .. }
            | TyKind::Foreign { def }
            | TyKind::Param { def, .. }
            | TyKind::ConstParam { def, .. }
            | TyKind::FnItem { def, .. } => self.reach(def),
            TyKind::Dynamic { shape, .. } => {
                let shape = typed.types.dyn_shape(shape);
                self.reach(shape.principal);
                self.reach_all(shape.assoc.iter().chain(shape.autos).copied());
            }
            TyKind::Projection { def, owner, .. } => self.reach_all([def, owner]),
            TyKind::Opaque { id, .. } => {
                let owner = typed.opaques.decls[id as usize].owner;
                self.reach(owner);
            }
            TyKind::Closure { id, .. } => self.closure(id),
            _ => {}
        }
    }

    /// Reaches what closure `id`'s record names, and its body.
    fn closure(&mut self, id: u32) {
        let typed = self.typed;
        let (rec, shape) = (
            &typed.closures.recs[id as usize],
            &typed.types.closures[id as usize],
        );
        if rec.origin.is_some() {
            return;
        }
        self.reach(rec.def);
        for ty in [shape.sig, shape.ty, shape.call, shape.yields] {
            self.ty(ty);
        }
        for list in [Some(shape.fields), Some(shape.identity), shape.witnesses] {
            self.list(list.unwrap_or(List::EMPTY));
        }
        self.bodies(rec.def, |closure| closure == id);
    }

    /// Reaches what the record of definition `def` names.
    fn declare(&mut self, def: u32) {
        let (k, typed) = (self.k, self.typed);
        let traits = &typed.traits;
        let kind = k.defs[def as usize].kind;
        // (Its owner states what a parameter is.)
        if matches!(kind, DefKind::Generic | DefKind::Lifetime) {
            return;
        }
        let mut waiting = self.waiting.of(def);
        while let Some(at) = self.waiting.next(&mut waiting) {
            let header = &mut self.headers[at as usize];
            header.missing -= 1;
            if header.missing == 0 {
                self.header(at);
            }
        }
        let stated = self.stated[def as usize];
        self.ty(stated);
        self.generics(def);
        match kind {
            DefKind::Struct | DefKind::Enum => self.record(def),
            DefKind::Variant | DefKind::Constructor => {
                if let Some(&variant) = typed.adts.variant_of.get(&def) {
                    let adt = typed.adts.variants[variant as usize].adt;
                    self.ty(typed.adts.adts[adt as usize].ty);
                }
            }
            DefKind::Trait | DefKind::TraitAlias => {
                for range in [traits.supers.get(&def), traits.pred_range.get(&def)] {
                    self.bounds(range.copied().unwrap_or_default());
                }
                for &at in traits.where_supers.get(&def).into_iter().flatten() {
                    self.bounds((at, at + 1));
                }
                if let Some(&at) = traits.of_def.get(&def) {
                    let decl = &traits.decls[at as usize];
                    self.reach(decl.self_def);
                    let own = [&decl.members, &decl.assoc, &decl.consts];
                    self.reach_all(own.into_iter().flatten().copied());
                }
            }
            DefKind::Function => self.function(def),
            DefKind::Const | DefKind::Static => {
                let valued = stated != NONE && super::export::scalar_const(stated);
                // (An associated constant that nothing here reads has none.)
                if !valued || !crate::lower::module_level(k, def) {
                    self.bodies(def, |_| true);
                }
            }
            DefKind::Alias => {
                if let Some(&at) = traits.assoc_of.get(&def) {
                    self.reach(traits.decls[at as usize].def);
                }
                self.ty(traits.assoc_ty.get(&def).copied().unwrap_or(NONE));
                if let Some(family) = traits.families.get(&def) {
                    self.bounds(family.preds);
                }
            }
            _ => {}
        }
        if matches!(kind, DefKind::Function | DefKind::Const | DefKind::Alias) {
            // A member's owner.
            if let Some(&at) = traits.member_of.get(&def) {
                self.reach(traits.decls[at as usize].def);
            }
            if let Some(&header) = typed.inherent_impls.get(&def) {
                self.reach(header);
            }
            self.ty(typed.inherent_headers.get(&def).copied().unwrap_or(NONE));
        } else if let Some(&at) = traits.impl_of.get(&def) {
            self.implementation(at);
        }
    }

    /// Reaches `def`'s parameters and what its predicates name.
    fn generics(&mut self, def: u32) {
        let typed = self.typed;
        let g = typed.generics.get(&def).copied().unwrap_or_default();
        let (first, last) = (g.params.0 as usize, g.params.1 as usize);
        for (at, param) in (first..last).zip(&typed.params[first..last]) {
            self.reach(param.def);
            self.ty(param.ty);
            if param.default != NONE {
                self.ty(typed.param_defaults.get(at).copied().unwrap_or(NONE));
            }
        }
        let preds = typed.traits.pred_range.get(&def);
        self.bounds(preds.copied().unwrap_or_default());
        let own = &typed.predicates[g.predicates.0 as usize..g.predicates.1 as usize];
        let header = typed.header_outlives.get(&def).into_iter().flatten();
        for pred in own.iter().chain(header) {
            if let Subject::Type(ty) = pred.subject {
                self.ty(ty);
            }
        }
    }

    /// Reaches the fields and variants of nominal type `def`.
    fn record(&mut self, def: u32) {
        let adts = &self.typed.adts;
        let Some(&at) = adts.of_def.get(&def) else {
            return;
        };
        let adt = &adts.adts[at as usize];
        for at in adt.first..adt.first + adt.count {
            let variant = &adts.variants[at as usize];
            for field in &adts.fields[variant.first as usize..][..variant.count as usize] {
                self.ty(field.ty);
            }
            self.reach(variant.ctor);
            if let Some(&def) = self.variants.get(&at) {
                self.reach(def);
            }
        }
    }

    /// Reaches function `def`'s opaque results, and what its body names if a
    /// client may compile that.
    fn function(&mut self, def: u32) {
        let typed = self.typed;
        for &id in typed.opaques.owned.get(&def).into_iter().flatten() {
            let decl = &typed.opaques.decls[id as usize];
            self.ty(decl.app);
            decl.refs.iter().for_each(|&tref| self.bound(tref));
            let hidden = typed.opaques.published.get(&id).copied();
            let hidden = hidden.or_else(|| typed.opaques.hidden_regions(&typed.types, id));
            self.ty(hidden.unwrap_or(NONE));
        }
        self.ty(typed.opaques.revealed.get(&def).copied().unwrap_or(NONE));
        if self.compiled(def) {
            self.bodies(def, |_| true);
        }
    }

    /// Whether a client may compile the body of function `def`, or a body that
    /// it is expanded in: one that the crate's object does not define, that a
    /// constant may call or that an optimized client copies.
    fn compiled(&self, def: u32) -> bool {
        let t = &self.templates;
        let copied = |at: u32| {
            let body = &t.bodies.bodies[at as usize];
            let [_, values, ..] = t.bodies.ranges(at as usize);
            let hints = t.hints.get(&def).copied().unwrap_or(0);
            body.closure == NONE
                && body.inline == NONE
                && (t.optimized && values.len() <= EXPANDED
                    || super::copied::copied(&self.typed.types, t.bodies, at as usize, hints))
        };
        !t.provided.contains_key(&def)
            || super::export::is_const_fn(self.k, def)
            || self.typed.const_callable(self.k, def)
            || self.has_body(def, copied)
    }

    fn has_body(&self, def: u32, such: impl Fn(u32) -> bool) -> bool {
        let mut own = self.bodies.of(def);
        std::iter::from_fn(|| self.bodies.next(&mut own)).any(such)
    }

    /// Reaches what trait implementation `at` states.
    fn implementation(&mut self, at: u32) {
        let traits = &self.typed.traits;
        let imp = &traits.impls[at as usize];
        self.bound(imp.tref);
        let own = [&imp.members, &imp.assoc, &imp.consts];
        self.reach_all(own.into_iter().flatten().map(|&(_, own)| own));
        for (_, own) in &imp.assoc {
            self.ty(traits.assoc_ty.get(own).copied().unwrap_or(NONE));
        }
        if let Some(&parent) = traits.spec_parent.get(&at) {
            self.reach(traits.impls[parent as usize].self_def);
        }
    }

    /// Reaches the implementation whose header `at` is reached: a trait's, or
    /// the public members of an inherent one.
    fn header(&mut self, at: u32) {
        let def = self.headers[at as usize].def;
        if self.typed.traits.impl_of.contains_key(&def) {
            return self.reach(def);
        }
        let public = |&member: &u32| self.k.defs[member as usize].access == PUBLIC;
        let members = self.members.get(&def).into_iter().flatten();
        let members: Vec<u32> = members.copied().filter(public).collect();
        self.reach_all(members);
    }

    /// Reaches what the bodies of `def` name whose closure (or [`NONE`])
    /// `takes` holds.
    fn bodies(&mut self, def: u32, takes: impl Fn(u32) -> bool) {
        let bodies = self.templates.bodies;
        let mut own = self.bodies.of(def);
        while let Some(at) = self.bodies.next(&mut own) {
            if takes(bodies.bodies[at as usize].closure) {
                self.body(at as usize);
            }
        }
    }

    /// Reaches what body `at` names: what [`super::template::write`] writes
    /// of it.
    fn body(&mut self, at: usize) {
        let b = self.templates.bodies;
        let record = &b.bodies[at];
        let [locals, values, stmts, _, projections] = b.ranges(at);
        if let BodyKind::Function { signature } = record.kind {
            self.ty(signature);
        }
        self.ty(record.result);
        for local in &b.locals[locals] {
            self.ty(local.ty);
        }
        for value in &b.values[values] {
            self.ty(value.ty);
            self.value(value.rvalue);
        }
        for projection in &b.projections[projections] {
            self.ty(projection.ty);
            self.place(projection.base);
        }
        for stmt in &b.stmts[stmts] {
            match stmt.kind {
                StmtKind::Mention(place)
                | StmtKind::FakeRead(place)
                | StmtKind::Store { place, .. }
                | StmtKind::Drop { place, .. } => self.place(place),
                StmtKind::BindView(at) => {
                    if let Some(view) = b.view_binds.get(at as usize) {
                        self.place(view.place);
                    }
                }
                _ => {}
            }
        }
    }

    fn place(&mut self, place: Place) {
        if let Place::Static(def) = place {
            self.reach(def);
        }
    }

    fn value(&mut self, value: Rvalue) {
        let typed = self.typed;
        match value {
            Rvalue::Read(place)
            | Rvalue::Borrow(place)
            | Rvalue::Len(place)
            | Rvalue::Validate(place)
            | Rvalue::TextEq { place, .. } => self.place(place),
            Rvalue::Function(def) | Rvalue::Constant(def) => self.reach(def),
            Rvalue::Assoc { def, args } => {
                self.reach(def);
                self.list(args);
            }
            Rvalue::Call { signature, .. } => self.ty(signature),
            Rvalue::Aggregate { variant, .. } => self.variant(variant),
            Rvalue::IsVariant { variant, place } => {
                self.variant(variant);
                self.place(place);
            }
            Rvalue::Asm(record) => {
                let operands = typed.asms.get(record as usize).map(|a| &a.operands[..]);
                for operand in operands.unwrap_or_default() {
                    if operand.dir == AsmDir::Sym {
                        self.reach(operand.symbol);
                    }
                }
            }
            Rvalue::Unit
            | Rvalue::Resumed
            | Rvalue::Scalar(_)
            | Rvalue::Reify(_)
            | Rvalue::Constrain(_)
            | Rvalue::Unary { .. }
            | Rvalue::Binary { .. }
            | Rvalue::Cast { .. }
            | Rvalue::Repeat(_)
            | Rvalue::Text(_) => {}
        }
    }

    fn variant(&mut self, variant: u32) {
        let adts = &self.typed.adts;
        if let Some(variant) = adts.variants.get(variant as usize) {
            self.ty(adts.adts[variant.adt as usize].ty);
        }
    }
}
