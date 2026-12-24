//! Destructor headers: implementations of the language `Drop` trait for
//! local structs and enums.
//!
//! The trait is recognized by its resolved identity (the library
//! `ops::Drop`), however the path names it. [`Cx::find_drop_impls`] marks
//! each such impl and its members before signatures are elaborated, so a
//! member's signature waits for its impl's header. [`Cx::check_drop_impls`]
//! then checks each impl in definition order, once every aggregate and its
//! inferred outlives predicates are known: the impl's form, its target (an
//! aggregate whose lifetime arguments are distinct impl parameters),
//! `Copy`, duplicates, its members, the lifetime requirements its bounds
//! add, and its one `drop` method's qualifiers and signature. The method
//! signature puts the impl's parameters first (early bound), so `Self` is
//! the impl's target template over binder indices `0..count`.

use super::elab::{Lower, Mode};
use super::ty::{self, Region, TyId, TyKind};
use super::{Cx, LifetimeParam, Predicate, Subject, TResult, UNSUPPORTED};
use crate::names::{DefKind, FxMap, NONE, Ns, node_key, walk};
use crate::syntax::{GenericKind, Item, ItemKind, Kind, NodeId, Safety};

const POSITIVE: &str = "Drop requires a positive safe impl without trait arguments";
pub(super) const LOCAL_TARGET: &str = "Drop requires a local struct or enum target";
const ELIDED_TARGET: &str = "impl target requires explicit lifetime arguments";
pub(super) const SPECIALIZED: &str =
    "Drop target requires distinct lifetime parameters without specialization";
pub(super) const COPY_DROP: &str = "a type cannot implement both Copy and Drop";
const CONFLICT: &str = "conflicting Drop implementations for the same nominal type";
const MISSING: &str = "Drop impl is missing its drop method";
const ONE_METHOD: &str =
    "Drop requires exactly one drop or pin_drop method and no other associated items";
const REQUIREMENTS: &str = "Drop impl adds lifetime requirements to its nominal type";
const QUALIFIERS: &str = "Drop method must be a safe, non-const, non-async Rust method with an inherited visibility and a body";
const LATER: &str = "type/const parameters and lifetime bounds require later semantic assignments";
const ONE_RECEIVER: &str = "Drop requires exactly one receiver parameter";
const NOT_METHOD: &str = "Drop method requires a self receiver";
const OWNED_SELF: &str = "Drop receiver must borrow self mutably";
const SHARED_SELF: &str = "Drop receiver must have type &mut Self";
const INDEPENDENT: &str = "Drop receiver requires an independent lifetime and the exact Self type";
const RETURN_UNIT: &str = "Drop method must return unit";
const EARLY: &str = "Drop method cannot introduce early-bound lifetime parameters";
pub const EXPLICIT_CALL: &str = "explicit destructor calls or function values are forbidden";

/// The `Self` of a checked Drop impl: its target over the impl's
/// parameters `bound(0, 0..count)`.
#[derive(Clone, Copy, Debug)]
pub struct SelfInfo {
    pub template: TyId,
    pub count: u32,
}

/// The impl frame a drop method's signature extends: the impl's named
/// lifetime parameters with their indices, its parameter count, its
/// `Self` definition and its item.
#[derive(Clone)]
pub struct ImplFrame {
    pub lifetimes: Vec<(u32, u32)>,
    pub count: u32,
    pub self_def: u32,
    pub item: Item,
}

/// The Drop impls of the crate, by their `Self` definition.
#[derive(Default)]
pub struct DropImpls {
    /// Each Drop impl's `Self` definition, in definition order.
    pub impls: Vec<u32>,
    /// The member functions of Drop impls, to their `Self` definition.
    pub members: FxMap<u32, u32>,
    /// Each Drop impl's member functions in definition order, by its
    /// `Self` definition.
    pub methods: FxMap<u32, Vec<u32>>,
    /// The checked impls' `Self` types.
    pub selfs: FxMap<u32, SelfInfo>,
    /// The value paths name resolution resolved to an associated item
    /// of a type or trait, by node key: the type or trait definition.
    pub associated: FxMap<u64, u32>,
    /// Per generic impl, its parameters' target ordinals.
    pub inverse: FxMap<u32, Vec<u32>>,
    /// A source core's `#[lang = "drop"]` trait, its own or imported;
    /// `NONE` otherwise.
    pub source_trait: u32,
}

impl Cx<'_> {
    /// Whether `def` is the language `Drop` trait.
    pub fn is_drop_trait(&self, def: u32) -> bool {
        let d = &self.k.defs[def as usize];
        d.kind == DefKind::BuiltinTrait
            && d.file == NONE
            && d.scope == self.k.library.ops
            // `Drop` alone has no member scope.
            && d.members == NONE
    }

    /// Records each impl of a source core's `Drop`, an ordinary trait
    /// impl, as its aggregate's destructor the way
    /// [`Self::check_drop_impl`] records the course's: its `drop` member
    /// (a default body is none), the impl parameters' aggregate ordinals.
    pub fn register_source_drops(&mut self) {
        self.register_source_drops_of(self.drops.source_trait, 0);
    }

    /// [`Self::register_source_drops`] of the impls from `from` of
    /// `Drop` trait `source`.
    pub(super) fn register_source_drops_of(&mut self, source: u32, from: usize) {
        if source == NONE {
            return;
        }
        for at in from..self.out.traits.impls.len() {
            let imp = &self.out.traits.impls[at];
            let (self_def, method) = (imp.self_def, imp.members.first().map_or(NONE, |m| m.1));
            if imp.tref.def != source || method == NONE {
                continue;
            }
            let Some(template) = self.out.traits.selfs.get(&self_def).map(|s| s.template) else {
                continue;
            };
            let TyKind::Adt {
                def: adt_def,
                targs,
                ..
            } = self.out.types.kind(template)
            else {
                continue;
            };
            let Some(&adt) = self.out.records.of_def.get(&adt_def) else {
                continue;
            };
            // Each impl parameter's aggregate ordinal (rustc's E0366 holds
            // them distinct and complete).
            let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
            let mut order = vec![NONE; params.len()];
            for (at, &arg) in self.out.types.list(targs).iter().enumerate() {
                if let TyKind::Param { def, .. } | TyKind::ConstParam { def, .. } =
                    self.out.types.kind(arg)
                    && let Some(j) = params.iter().position(|&p| p == def)
                {
                    order[j] = at as u32;
                }
            }
            if order.contains(&NONE) {
                continue;
            }
            self.out.records.adts[adt as usize].drop = method;
            self.record_eyepatch(adt, self_def, &order);
            if !order.is_empty() {
                self.out.records.drop_args.insert(adt, order);
            }
            self.out.records.adts[adt as usize].castable = false;
        }
    }

    /// Records the target ordinals of Drop impl `self_def`'s
    /// `#[may_dangle]` type parameters (`order` maps each impl parameter
    /// to its ordinal) as aggregate `adt`'s blind arguments (rustc's
    /// `destructor_constraints`): its destruction does not require their
    /// regions (`Vec<&'a T>` dropped after `'a` ends). An imported
    /// impl's metadata names them.
    fn record_eyepatch(&mut self, adt: u32, self_def: u32, order: &[u32]) {
        if let Some(blind) = self.out.decoding.blind.get(&self_def) {
            let blind = blind.clone().into_boxed_slice();
            self.out.records.blind.insert(adt, blind);
            return;
        }
        let d = self.k.defs[self_def as usize];
        if d.file == NONE || d.node == NONE || self.k.imported.contains(self_def) {
            return;
        }
        let (file, _, item) = self.item_of(self_def);
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        let forest = ast.attr_forest();
        let mut blind = Vec::new();
        for &raw in ast.list(item.generics) {
            let node = NodeId::from_index(raw);
            let Kind::Attributed { owned, .. } = ast.node(node).kind else {
                continue;
            };
            let Kind::Generic(g) = ast.node(owned).kind else {
                continue;
            };
            let g = ast.generic(g);
            let dangles = self.expansion.effective_attrs(ast, &source.text, file, node).is_ok_and(|attrs| {
                attrs.iter().any(|e| matches!(e.attr.kind, crate::attr::AttrKind::Normal(a) if a.path.is_word(forest, &source.text, "may_dangle")))
            });
            if !dangles || g.kind != GenericKind::Type {
                continue;
            }
            let name = &source.text[g.name.lo as usize..g.name.hi as usize];
            let params = self.params_of(self_def);
            if let Some(j) = params
                .iter()
                .position(|p| self.k.name(self.k.defs[p.def as usize].name) == name)
                && let Some(&at) = order.get(j)
            {
                blind.push(at);
            }
        }
        if !blind.is_empty() {
            self.out.records.blind.insert(adt, blind.into_boxed_slice());
        }
    }

    /// Marks the impls of the language `Drop` trait and their members.
    pub fn find_drop_impls(&mut self) {
        let k = self.k;
        // A source core's `Drop`: a client's imported role, the core's
        // own lang trait.
        self.drops.source_trait = match k.source_layout {
            true => k
                .imported
                .source_role(crate::metadata::LANG_ROLE, "drop")
                .or_else(|| {
                    k.own_defs().find(|&def| {
                        let d = &k.defs[def as usize];
                        d.kind == DefKind::Trait
                            && d.file != NONE
                            && self
                                .item_lang_as(def, |s| (s == "drop").then_some(()))
                                .is_some()
                    })
                }),
            false => None,
        }
        .unwrap_or(NONE);
        let mut by_scope = FxMap::default();
        for (def, d) in k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize]))
        {
            if d.kind != DefKind::SelfType || d.file == NONE {
                continue;
            }
            let ast = &k.files[d.file as usize].ast;
            let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
                continue;
            };
            let ItemKind::Impl {
                trait_path: Some(path),
                ..
            } = ast.item(id).kind
            else {
                continue;
            };
            if self
                .reference(d.file, path, Ns::Type)
                .is_some_and(|t| self.is_drop_trait(t))
            {
                self.drops.impls.push(def as u32);
                by_scope.insert(d.members, def as u32);
            }
        }
        if by_scope.is_empty() {
            return;
        }
        for (def, d) in k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize]))
        {
            if d.kind == DefKind::Function
                && let Some(&self_def) = by_scope.get(&d.scope)
            {
                self.drops.members.insert(def as u32, self_def);
                self.drops
                    .methods
                    .entry(self_def)
                    .or_default()
                    .push(def as u32);
            }
        }
    }

    /// Lowers every Drop impl's target ahead of the other declarations
    /// (the declaration order); its method's signature follows in
    /// definition order and its checks after the aggregates' derives.
    pub fn drop_headers(&mut self) -> TResult<()> {
        for self_def in self.drops.impls.clone() {
            let (file, node, item) = self.item_of(self_def);
            let ItemKind::Impl {
                is_unsafe,
                negative,
                trait_path,
                ty: target,
                ..
            } = item.kind
            else {
                unreachable!("a Drop impl item");
            };
            let trait_args = trait_path.is_some_and(|path| !self.path_args(file, path).is_empty());
            if is_unsafe || negative || trait_args {
                return Err(self.error(file, node, POSITIVE));
            }
            let (frame, template) = self.impl_target(file, node, target, &item, LOCAL_TARGET)?;
            self.drops.selfs.insert(
                self_def,
                SelfInfo {
                    template,
                    count: frame.count,
                },
            );
            self.impl_frames.insert(
                self_def,
                ImplFrame {
                    lifetimes: frame.lifetimes,
                    count: frame.count,
                    self_def,
                    item,
                },
            );
        }
        Ok(())
    }

    /// Checks every Drop impl once its method's signature is elaborated.
    pub fn check_drop_impls(&mut self) -> TResult<()> {
        let impls = std::mem::take(&mut self.drops.impls);
        let mut targets: FxMap<u32, ()> = FxMap::default();
        for &self_def in &impls {
            self.check_drop_impl(self_def, &mut targets)?;
        }
        self.drops.impls = impls;
        Ok(())
    }

    fn check_drop_impl(&mut self, self_def: u32, targets: &mut FxMap<u32, ()>) -> TResult<()> {
        let (file, node, item) = self.item_of(self_def);
        let ItemKind::Impl { items, .. } = item.kind else {
            unreachable!("a Drop impl item");
        };
        let frame = self.impl_frames[&self_def].clone();
        let template = self.drops.selfs[&self_def].template;
        let TyKind::Adt {
            def: adt_def, args, ..
        } = self.out.types.kind(template)
        else {
            unreachable!("a checked target");
        };
        let adt = self.out.records.of_def[&adt_def];
        if self.out.records.adts[adt as usize].derives & super::adt::COPY != 0 {
            return Err(self.error(file, node, COPY_DROP));
        }
        if targets.insert(adt_def, ()).is_some() {
            return Err(self.error(file, node, CONFLICT));
        }
        let args: Vec<u32> = self.out.types.list(args).to_vec();
        let mut seen = vec![false; frame.count as usize];
        for &raw in &args {
            match Region::from_raw(raw).as_bound() {
                Some((0, index)) if !std::mem::replace(&mut seen[index as usize], true) => {}
                _ => return Err(self.error(file, node, SPECIALIZED)),
            }
        }
        self.check_target_params(file, node, self_def, template)?;
        let method = self.drop_member(file, node, items)?;
        self.out.records.adts[adt as usize].drop = method;
        if let Some(order) = self.drops.inverse.get(&self_def).filter(|o| !o.is_empty()) {
            let order = order.clone();
            self.record_eyepatch(adt, self_def, &order);
            self.out.records.drop_args.insert(adt, order);
        }
        // A destructor's enum is never cast to an integer.
        self.out.records.adts[adt as usize].castable = false;
        self.check_method_header(method)?;
        if self.out.def_ty[method as usize] == NONE {
            self.drop_signature(method, &frame)?;
        }
        self.check_requirements(file, node, adt_def, &args, method, frame.count)?;
        self.check_param_bounds(file, node, self_def, adt_def, method, &args)?;
        self.check_method_signature(method, frame.count)
    }

    /// Elaborates a Drop method's signature in definition order.
    pub fn drop_method_signature(&mut self, method: u32) -> TResult<()> {
        let self_def = self.drops.members[&method];
        let frame = self.impl_frames[&self_def].clone();
        let (file, node, item) = self.item_of(self_def);
        let ItemKind::Impl { items, .. } = item.kind else {
            unreachable!("a Drop impl item");
        };
        // The impl holds exactly one method, `drop`.
        if self.drop_member(file, node, items)? != method {
            return Ok(());
        }
        self.check_method_header(method)?;
        self.drop_signature(method, &frame)
    }

    /// The impl's target as a template over its parameters: a path
    /// naming a local aggregate (directly or through an alias), with
    /// explicit lifetime arguments when it has lifetime parameters. An
    /// anonymous `'_` argument is a fresh impl parameter; the named ones
    /// no argument uses follow in declaration order.
    pub(super) fn impl_target(
        &mut self,
        file: u32,
        node: NodeId,
        target: NodeId,
        item: &Item,
        local_message: &'static str,
    ) -> TResult<(TargetFrame, TyId)> {
        let ast = &self.k.files[file as usize].ast;
        let mut ty_node = target;
        while let Kind::Group(inner) = ast.node(ty_node).kind {
            ty_node = inner;
        }
        // An inherent impl may name an object type.
        let inherent = local_message == super::inherent::LOCAL;
        let object = inherent
            && matches!(
                ast.node(ty_node).kind,
                Kind::TraitType { is_impl: false, .. }
            );
        let named = matches!(ast.node(ty_node).kind, Kind::Name | Kind::Path { .. });
        let nominal = |def: u32| {
            matches!(
                self.k.defs[def as usize].kind,
                DefKind::Struct | DefKind::Enum | DefKind::Alias
            )
        };
        // A crate whose coherence is the core's may name a primitive
        // target (`impl<T> [T]`, `impl u8`).
        let primitive = inherent
            && self.owns_primitives(file)
            && !object
            && !named
                .then(|| self.reference(file, ty_node, Ns::Type))
                .flatten()
                .is_some_and(nominal);
        if !object && !primitive {
            let def = named
                .then(|| self.reference(file, ty_node, Ns::Type))
                .flatten();
            let Some(def) = def.filter(|&def| nominal(def)) else {
                // An extern type has no inherent members.
                let foreign = inherent
                    && def.is_some_and(|d| self.k.defs[d as usize].kind == DefKind::ForeignType);
                return Err(self.error(
                    file,
                    node,
                    if foreign {
                        super::inherent::EXTERN_TARGET
                    } else {
                        local_message
                    },
                ));
            };
            let generic = match self.k.defs[def as usize].kind {
                DefKind::Alias => {
                    self.alias_target(def)?;
                    !self.out.generics_of(def).0.is_empty()
                }
                _ => !self.out.generics_of(def).0.is_empty(),
            };
            if generic && self.path_args(file, ty_node).is_empty() {
                return Err(self.error(file, ty_node, ELIDED_TARGET));
            }
        }
        let lifetimes = self.impl_lifetimes(file, item)?;
        let mut nodes = Vec::new();
        let (t, mut lifetimes, count, uses) = {
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.push_impl_frame(lifetimes);
            lower.nominal = inherent.then(Vec::new);
            let t = self.lower(&mut lower, ty_node)?;
            let (lifetimes, count) = lower.pop_frame();
            let uses = lower.nominal.take().unwrap_or_default();
            (t, lifetimes, count, uses)
        };
        self.record_nodes(file, &nodes);
        let mut next = count;
        for slot in &mut lifetimes {
            if slot.1 == NONE {
                slot.1 = next;
                next += 1;
            }
        }
        let template = t.0;
        // A library aggregate (`Option`) has records but is not local; an
        // object's principal must be a local trait.
        let extended =
            |def: u32| inherent && self.k.imported.contains(def) && self.extends_foreign(file);
        let local = match self.out.types.kind(template) {
            TyKind::Adt { def, .. } => {
                self.out.records.of_def.contains_key(&def)
                    && (self.k.defs[def as usize].file != NONE || extended(def))
            }
            _ if primitive => super::inherent::primitive_owner(&self.out.types, template).is_some(),
            TyKind::Dynamic { shape, .. } if inherent => {
                let principal = self.out.types.dyn_shape(shape).principal;
                if principal == NONE {
                    return Err(self.error(file, target, super::inherent::OBJECT_PRINCIPAL));
                }
                self.k.defs[principal as usize].file != NONE || extended(principal)
            }
            _ => false,
        };
        if !local {
            // An inherent impl of a library or imported nominal: the
            // reference names the foreign permissions it lacks.
            let message = match self.out.types.kind(template) {
                TyKind::Adt { .. } if inherent => super::inherent::FOREIGN_NOMINAL,
                TyKind::Dynamic { .. } if inherent => super::inherent::OBJECT_PRINCIPAL,
                // An extern type has no inherent members.
                TyKind::Foreign { .. } if inherent => super::inherent::EXTERN_TARGET,
                _ => local_message,
            };
            return Err(self.error(file, node, message));
        }
        Ok((
            TargetFrame {
                lifetimes,
                count: next,
                uses,
            },
            template,
        ))
    }

    /// An impl's lifetime parameters; a type or constant parameter is
    /// outside the profile.
    fn impl_lifetimes(&self, file: u32, item: &Item) -> TResult<Vec<(u32, u32)>> {
        let ast = &self.k.files[file as usize].ast;
        let mut lifetimes = Vec::new();
        for &raw in ast.list(item.generics) {
            let generic = NodeId::from_index(raw);
            let def = self.def_at.get(&node_key(file, raw)).copied();
            match (ast.node(generic).kind, def) {
                (Kind::Generic(id), Some(def)) if ast.generic(id).kind == GenericKind::Lifetime => {
                    lifetimes.push((def, NONE));
                }
                // Type and const parameters are the impl's declared
                // parameters.
                (Kind::Generic(_), Some(_)) => {}
                _ => return Err(self.error(file, generic, UNSUPPORTED)),
            }
        }
        Ok(lifetimes)
    }

    /// The impl's one `drop` method: its active members must be exactly
    /// one function named `drop`.
    fn drop_member(&self, file: u32, node: NodeId, items: crate::syntax::ListId) -> TResult<u32> {
        let source = &self.k.files[file as usize];
        let members: Vec<NodeId> = source
            .ast
            .list(items)
            .iter()
            .filter_map(|&raw| {
                walk::active(&source.ast, &source.configured, NodeId::from_index(raw))
            })
            .collect();
        let &[member] = members.as_slice() else {
            let message = if members.is_empty() {
                MISSING
            } else {
                ONE_METHOD
            };
            return Err(self.error(file, node, message));
        };
        let def = self.def_at.get(&node_key(file, member.index())).copied();
        let Some(def) = def.filter(|&def| {
            self.k.defs[def as usize].kind == DefKind::Function
                && self.k.names.get(self.k.defs[def as usize].name) == "drop"
        }) else {
            return Err(self.error(file, node, ONE_METHOD));
        };
        Ok(def)
    }

    /// The method's qualifiers, generics and receiver syntax, before its
    /// signature is elaborated.
    fn check_method_header(&self, method: u32) -> TResult<()> {
        let (file, node, item) = self.item_of(method);
        let ItemKind::Function(sig) = item.kind else {
            return Err(self.error(file, node, ONE_METHOD));
        };
        let rust_abi = !sig.is_extern || sig.abi.is_some_and(|abi| self.is_rust_abi(file, abi));
        if sig.is_const
            || sig.is_async
            || sig.safety != Safety::Default
            || !rust_abi
            || sig.body.is_none()
            || item.vis.get().is_some()
        {
            return Err(self.error(file, node, QUALIFIERS));
        }
        let ast = &self.k.files[file as usize].ast;
        for &raw in ast.list(item.generics) {
            let lifetime = match ast.node(NodeId::from_index(raw)).kind {
                Kind::Generic(id) => ast.generic(id).kind == GenericKind::Lifetime,
                _ => false,
            };
            if !lifetime {
                return Err(self.error(file, node, LATER));
            }
        }
        let params = ast.list(sig.params);
        let &[param] = params else {
            return Err(self.error(file, node, ONE_RECEIVER));
        };
        let param = NodeId::from_index(param);
        let Kind::Parameter { pat, ty } = ast.node(param).kind else {
            return Err(self.error(file, param, NOT_METHOD));
        };
        match (receiver_form(ast, pat), ty) {
            (Some((true, _)), None) => Ok(()),
            (Some((false, _)), None) => Err(self.error(file, param, SHARED_SELF)),
            _ if !self.is_self_binding(file, pat) => Err(self.error(file, param, NOT_METHOD)),
            (_, Some(_)) => Ok(()),
            (_, None) => Err(self.error(file, param, OWNED_SELF)),
        }
    }

    /// Whether a parameter pattern is the `self` binding.
    pub(super) fn is_self_binding(&self, file: u32, pat: NodeId) -> bool {
        let source = &self.k.files[file as usize];
        match source.ast.node(pat).kind {
            Kind::Binding {
                name, sub: None, ..
            } => &source.text[name.range()] == "self",
            _ => false,
        }
    }

    /// Whether an ABI string is the literal `"Rust"`.
    pub fn is_rust_abi(&self, file: u32, abi: NodeId) -> bool {
        let source = &self.k.files[file as usize];
        match source.ast.node(abi).kind {
            Kind::Literal(lit) => matches!(
                source.ast.literal_value(&source.text, lit),
                crate::literal::Literal::Str("Rust")
            ),
            _ => false,
        }
    }

    /// The impl's and method's outlives predicates over the impl's
    /// parameters must follow from the target aggregate's predicates
    /// (explicit and inferred): every requirement between two parameters
    /// the target uses (or one and `'static`), through unused ones.
    fn check_requirements(
        &mut self,
        file: u32,
        node: NodeId,
        adt_def: u32,
        args: &[u32],
        method: u32,
        count: u32,
    ) -> TResult<()> {
        let n = count as usize;
        // Node `n` is `'static`.
        let slot = |r: Region| -> Option<usize> {
            if r == Region::STATIC {
                return Some(n);
            }
            match r.as_bound() {
                Some((0, index)) if (index as usize) < n => Some(index as usize),
                _ => None,
            }
        };
        let (_, preds) = self.out.generics_of(method);
        let mut edges: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
        for p in preds {
            if let (Subject::Region(s), Some(b)) = (p.subject, slot(p.bound))
                && let Some(s) = slot(s)
                && s != b
            {
                edges[s].push(b);
            }
        }
        // The aggregate's predicates under the target's arguments.
        let mut implied: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
        let position: Vec<Option<usize>> = args
            .iter()
            .map(|&raw| slot(Region::from_raw(raw)))
            .collect();
        let at = |r: Region| -> Option<usize> {
            if r == Region::STATIC {
                return Some(n);
            }
            match r.as_bound() {
                Some((0, index)) => position.get(index as usize).copied().flatten(),
                _ => None,
            }
        };
        for p in self.out.generics_of(adt_def).1 {
            if let (Subject::Region(s), Some(b)) = (p.subject, at(p.bound))
                && let Some(s) = at(s)
            {
                implied[s].push(b);
            }
        }
        let used: Vec<bool> = (0..=n)
            .map(|i| i == n || position.contains(&Some(i)))
            .collect();
        for start in (0..n).filter(|&i| used[i]) {
            let required = reach(&edges, start);
            let held = reach(&implied, start);
            if required
                .iter()
                .any(|&r| used[r] && r != start && !held.contains(&r))
            {
                return Err(self.error(file, node, REQUIREMENTS));
            }
        }
        Ok(())
    }

    /// The elaborated method's result, early-bound lifetimes and
    /// receiver type.
    fn check_method_signature(&mut self, method: u32, count: u32) -> TResult<()> {
        let (file, node, item) = self.item_of(method);
        let ItemKind::Function(sig) = item.kind else {
            unreachable!("a checked drop method");
        };
        let signature =
            super::elab::signature_of(&self.out.types, self.out.def_ty[method as usize]);
        let TyKind::Function { params, result, .. } = self.out.types.kind(signature) else {
            unreachable!("a function signature");
        };
        if result != ty::UNIT {
            return Err(self.error(file, node, RETURN_UNIT));
        }
        let (lifetimes, _) = self.out.generics_of(method);
        let early = |p: &LifetimeParam| p.early;
        if lifetimes.iter().skip(count as usize).any(early) {
            return Err(self.error(file, node, EARLY));
        }
        let receiver = self.out.types.list(params)[0];
        let self_def = self.drops.members[&method];
        let info = self.drops.selfs[&self_def];
        let args: Vec<Region> = (0..info.count).map(|i| Region::bound(0, i)).collect();
        let self_ty = self.out.types.substitute(info.template, &args);
        let exact = match self.out.types.kind(receiver) {
            TyKind::Reference {
                mutable: true,
                region,
                referent,
            } => {
                referent == self_ty
                    && region
                        .as_bound()
                        .is_some_and(|(depth, index)| depth == 0 && index >= count)
            }
            _ => false,
        };
        if !exact {
            let ast = &self.k.files[file as usize].ast;
            let param = NodeId::from_index(ast.list(sig.params)[0]);
            return Err(self.error(file, param, INDEPENDENT));
        }
        Ok(())
    }

    /// Whether a value path names the destructor method: an associated
    /// `drop` of a Drop impl's `Self`, a destructor's aggregate or the
    /// `Drop` trait.
    pub fn is_destructor_path(&self, file: u32, node: NodeId) -> bool {
        let Some(&base) = self.drops.associated.get(&node_key(file, node.index())) else {
            return false;
        };
        if self.multi_associated(file, node) {
            return false;
        }
        let source = &self.k.files[file as usize];
        let Kind::Path { segments, .. } = source.ast.node(node).kind else {
            return false;
        };
        let Some(&last) = source.ast.list(segments).last() else {
            return false;
        };
        let last = NodeId::from_index(last);
        let span = match source.ast.node(last).kind {
            Kind::Applied { base, .. } => source.ast.node(base).span,
            _ => source.ast.node(last).span,
        };
        if &source.text[span.range()] != "drop" {
            return false;
        }
        let d = &self.k.defs[base as usize];
        match d.kind {
            DefKind::SelfType => self.drops.selfs.contains_key(&base),
            DefKind::Struct | DefKind::Enum => self
                .out
                .records
                .of_def
                .get(&base)
                .is_some_and(|&a| self.out.records.adts[a as usize].drop != NONE),
            _ => self.is_drop_trait(base),
        }
    }

    /// The `Self` type of a checked Drop or inherent impl in a lowering
    /// whose outermost frame is its method's binder.
    pub fn drop_self_type(&mut self, depth: u32, self_def: u32) -> Option<TyId> {
        let info = self.self_info(self_def)?;
        let args: Vec<Region> = (0..info.count).map(|i| Region::bound(depth, i)).collect();
        Some(self.out.types.substitute(info.template, &args))
    }

    /// What typing knows of the `Self` of an impl.
    pub(super) fn self_info(&self, self_def: u32) -> Option<SelfInfo> {
        let own = self.drops.selfs.get(&self_def);
        own.or_else(|| self.out.inherent.selfs.get(&self_def))
            .or_else(|| self.out.traits.selfs.get(&self_def))
            .copied()
    }

    /// Normalizes the `Self` types of the impls written over projections
    /// (`impl S<<T as Tr>::Out>`), which bodies name and meet members'
    /// receivers with.
    pub(super) fn normalize_selfs(&mut self) {
        let of = |selfs: &FxMap<u32, SelfInfo>, types: &super::ty::Types| -> Vec<(u32, TyId)> {
            let projected = selfs.iter().map(|(&def, info)| (def, info.template));
            projected
                .filter(|&(_, t)| types.has_projections(t))
                .collect()
        };
        let types = &self.out.types;
        let mut selfs = of(&self.out.inherent.selfs, types);
        selfs.extend(of(&self.out.traits.selfs, types));
        selfs.retain(|&(def, _)| !self.out.traits.of_self(def));
        selfs.sort_unstable();
        for (def, template) in selfs {
            let env = self.assumptions(def);
            let template = self.normalize_keeping(template, &env);
            let info = match self.out.inherent.selfs.get_mut(&def) {
                Some(info) => Some(info),
                None => self.out.traits.selfs.get_mut(&def),
            };
            info.expect("an impl's `Self`").template = template;
        }
    }

    /// Interns member `method`'s shorthand reference receiver before its
    /// own generic parameters, as the reference's member inventory does
    /// (`single-controls/inherent-callable-scopes`): the receiver is the
    /// signature's first type, so an elided or own lifetime takes the
    /// first slot after the owner's and an owner lifetime keeps its own.
    pub fn intern_receiver_first(&mut self, method: u32, frame: &ImplFrame) {
        let (file, _, item) = self.item_of(method);
        let ItemKind::Function(sig) = item.kind else {
            return;
        };
        let ast = &self.k.files[file as usize].ast;
        let Some(&first) = ast.list(sig.params).first() else {
            return;
        };
        let Kind::Parameter { pat, ty: None } = ast.node(NodeId::from_index(first)).kind else {
            return;
        };
        let Some((mutable, named)) = receiver_form(ast, pat) else {
            return;
        };
        let region = match named {
            Some(span) => match &self.k.files[file as usize].text[span.range()] {
                "'static" => Region::STATIC,
                "'_" => Region::bound(0, frame.count),
                _ => {
                    let def = self.reference(file, pat, Ns::Lifetime);
                    let owner = frame
                        .lifetimes
                        .iter()
                        .find(|&&(d, at)| Some(d) == def && at != NONE);
                    Region::bound(0, owner.map_or(frame.count, |&(_, at)| at))
                }
            },
            None => Region::bound(0, frame.count),
        };
        let Some(referent) = self.drop_self_type(0, frame.self_def) else {
            return;
        };
        self.out.types.intern(TyKind::Reference {
            mutable,
            region,
            referent,
        });
    }

    /// The impl predicates a drop method's body may assume, lowered in
    /// the method's declaration frame.
    pub fn impl_predicates(
        &mut self,
        lower: &mut Lower<'_>,
        frame: &ImplFrame,
    ) -> TResult<Vec<Predicate>> {
        self.item_predicates(lower, &frame.item)
    }
}

/// A shorthand reference receiver's mutability and written lifetime:
/// `&self`/`&mut self` (a reference pattern over the `self` binding) or
/// `&'a self`/`&'a mut self` (a receiver node, which records its
/// lifetime reference).
pub fn receiver_form(
    ast: &crate::syntax::Ast,
    pat: NodeId,
) -> Option<(bool, Option<crate::lexer::Span>)> {
    match ast.node(pat).kind {
        Kind::ReferencePattern {
            mutable,
            pat: inner,
        } if is_self_name(ast, inner) => Some((mutable, None)),
        Kind::Receiver { mutable, lifetime } => Some((mutable, Some(lifetime))),
        _ => None,
    }
}

/// The node of the `self` binding of parameter `param` when it is a
/// shorthand reference receiver (only a self parameter has no type).
pub fn receiver_binding(ast: &crate::syntax::Ast, param: NodeId) -> Option<NodeId> {
    let Kind::Parameter { pat, ty: None } = ast.node(param).kind else {
        return None;
    };
    match ast.node(pat).kind {
        Kind::ReferencePattern { pat: inner, .. } if is_self_name(ast, inner) => Some(inner),
        Kind::Receiver { .. } => Some(pat),
        _ => None,
    }
}

/// Whether a self parameter's pattern is the plain `self` binding.
fn is_self_name(ast: &crate::syntax::Ast, pat: NodeId) -> bool {
    matches!(
        ast.node(pat).kind,
        Kind::Binding {
            by_ref: false,
            sub: None,
            mutable: false,
            ..
        }
    )
}

/// The impl frame after its target is lowered.
pub(super) struct TargetFrame {
    pub(super) lifetimes: Vec<(u32, u32)>,
    pub(super) count: u32,
    /// An inherent target's aggregate uses.
    pub(super) uses: Vec<super::elab::NominalUse>,
}

/// The nodes reachable from `start` along `edges`.
fn reach(edges: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut seen = vec![false; edges.len()];
    let mut stack = vec![start];
    let mut out = Vec::new();
    seen[start] = true;
    while let Some(node) = stack.pop() {
        for &next in &edges[node] {
            if !seen[next] {
                seen[next] = true;
                out.push(next);
                stack.push(next);
            }
        }
    }
    out
}
