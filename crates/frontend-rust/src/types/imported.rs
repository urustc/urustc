//! Imported declarations: the typer states the declarations a client
//! names from its crate graph's metadata, as it states the library's
//! published items ([`super::library`]), in the tables a sourced item
//! fills from syntax.
//!
//! Only demanded declarations are decoded: those a resolved path names (and a
//! `main` an import binds), then the nominal types their types reach. A
//! function is its signature's item type, its lifetimes early or late as its
//! provider declared them (version 12; else its binder regions late-bound); a
//! nominal type's lifetimes are early, with their variances and outlives
//! predicates; a struct is a record aggregate whose private fields no client
//! module may access; a source core's enum is an aggregate with its
//! provider's variants and discriminants, each tuple or unit variant its own
//! constructor; a constant is its type with its provider-evaluated value
//! ([`Cx::imported_value`]); a static is its type, a `static mut` listed
//! ([`super::Typed::imported_mut_statics`]), an immutable one's packed value
//! read when a constant demands it ([`Cx::imported_static_value`]). The
//! provider proved each declaration: nothing is re-checked.

use super::adt::{Adt, Field, Repr};
use super::discr::{Arena, Value};
use super::library::LIBRARY_PRIVATE;
use super::ty::{self, List, Region, TyId, TyKind};
use super::{Cx, LifetimeParam, TResult, TypeError};
use crate::literal::FloatTy;
use crate::metadata::{Decl, DeclKind, PredRecord, TypeRecord, value};
use crate::names::{DEF_OPEN, FxMap, NONE, PUBLIC, Target};
use crate::syntax::Shape;

/// A nominal type, its crate and its outlives records.
type NominalOutlives = (
    u32,
    u32,
    Vec<(crate::metadata::nominal::OutlivesSubject, u32)>,
);

/// The decoding state: each crate's decoded type records, the structs
/// reserved but not yet filled and the functions whose templates are
/// demanded.
#[derive(Default)]
pub(crate) struct Decoding {
    types: FxMap<(u32, u32), TyId>,
    pending: Vec<u32>,
    /// The functions and constants a decoded type or template names, to
    /// declare; and those of them whose bodies are decoded with them
    /// ([`Cx::evaluable`]).
    callees: Vec<u32>,
    bodies: Vec<u32>,
    /// The callees declared.
    imported: FxMap<u32, ()>,
    /// Whether typing is over: a body is decoded when an instance demands
    /// it ([`super::Typed::demand_body`]), never for the constant
    /// evaluator.
    pub(super) late: bool,
    /// How many closures the generated bodies' protocols were found for
    /// ([`Cx::settle_imports`]): a closure decoded with a declaration's
    /// type, before the session settles, counts as well.
    pub(super) protocols: usize,
    /// How many impl members were declared at their first use
    /// ([`Typed::demand_member`]).
    pub(crate) demanded_members: u32,
    /// The source core's `Drop` trait once asked ([`NONE`] without one).
    pub(super) drop_role: Option<u32>,
    /// The reserved nominal types whose trait predicates wait, with their
    /// crates.
    bounds: Vec<(u32, u32, Vec<PredRecord>)>,
    /// Declared specializing impls' `Self` definitions with their
    /// parents', which [`Cx::state_impls`] links.
    pub(super) spec_parents: Vec<(u32, u32)>,
    /// Each stated destructor's `#[may_dangle]` parameters, by its impl's
    /// `Self` ([`super::Cx::record_eyepatch`]).
    pub(super) blind: FxMap<u32, Vec<u32>>,
    /// What the declarations stated after typing derive their records
    /// from ([`Cx::settle_late`]).
    pub(super) settled: super::importlate::Marks,
    /// Whether the Copy and Clone impls' bits were derived since typing
    /// ended ([`Cx::late_copy_impls`]).
    pub(super) copies_closed: bool,
    /// What the structs' last fields decided ([`Cx::settle_tails`]).
    pub(super) tails: super::tails::SettledTails,
    /// The declarations the client names: a refused template of one
    /// stops the client at once; another's stops it only when an
    /// instance demands it ([`crate::monomorphization`]).
    named: FxMap<u32, ()>,
    /// The type parameters of argument-position `impl` types, which no
    /// path writes ([`crate::metadata::ParamRecord::synthetic`]).
    pub(super) synthetic: FxMap<u32, ()>,
    /// The reserved structs' inherent members to register: owner, its
    /// crate and record ([`crate::metadata::MemberRecord`]).
    pub(super) members: Vec<(u32, u32, crate::metadata::MemberRecord)>,
    /// The declared constructors, typed once their structs' fields are.
    ctors: Vec<u32>,
    /// The imported object types' principals whose closures wait: a
    /// trait's own signatures can name an object of it or of a subtrait
    /// (`trait Op { fn typed(&self) -> &dyn Typed; }` with `trait Typed:
    /// Op`), before its supertraits are recorded.
    objects: Vec<u32>,
    /// The traits declared and the heads stated (a reserved nominal type,
    /// a declared trait as its objects' principal) whose impls wait
    /// ([`Cx::state_impls`]).
    pub(super) stated_traits: Vec<u32>,
    pub(super) stated_heads: Vec<u32>,
    /// The reserved nominal types' outlives predicates to record
    /// (version 12): the type, its crate and its records.
    outlives: Vec<NominalOutlives>,
    /// The reserved nominal types' parameter defaults to elaborate
    /// (version 25): the type, its crate and its parameter records.
    defaults: Vec<(u32, u32, Vec<crate::metadata::ParamRecord>)>,
    /// The graph's language traits the solver knows (`destruct`,
    /// `pointee_trait`), asked once ([`Cx::declare_imported_trait`]).
    pub(super) langs: Vec<(u32, super::traits::Lang)>,
    /// Bitmask of [`super::traits::Lang`] traits already demanded lazily via
    /// [`Cx::demand_lang_trait`], avoiding repeated role lookups when absent.
    lang_demanded: u64,
    /// The decoded template closures by crate and entry, and those whose
    /// body templates wait (version 26, [`super::importclosure`]).
    pub(super) closures: FxMap<(u32, u32), u32>,
    pub(super) closure_templates: Vec<super::importclosure::Pending>,
}

/// An imported object's traits: its principal, binder, equated
/// associated types and auto traits (identities).
type DynParts = (Option<(u32, u32)>, u32, Vec<(u32, u32)>, Vec<(u32, u32)>);

/// A malformed imported declaration (admission checked its framing).
pub(super) const BAD_IMPORT: &str = "imported declaration is outside the metadata profile";
/// The diagnostic item of the C string type.
const CSTR: &str = "cstr_type";
/// The language items of a `for` loop's protocol.
const FOR_PROTOCOL: [&str; 4] = ["into_iter", "next", "Some", "None"];
/// The language items of a `?` operator's protocol.
const TRY_PROTOCOL: [&str; 6] = [
    "Try",
    "branch",
    "from_output",
    "from_residual",
    "Continue",
    "Break",
];

/// The language traits a closure's type needs.
const CLOSURE_TRAITS: [&str; 4] = ["copy", "fn", "fn_mut", "fn_once"];

/// The language item an inclusive range calls.
pub(super) const RANGE_INCLUSIVE_NEW: &str = "range_inclusive_new";

/// [`super::generics::ParamDecl::default`] of an imported parameter whose
/// default [`Cx::import_defaults`] elaborated: not a syntax node, never
/// read as one (its elaborated default is always present).
const IMPORTED_DEFAULT: u32 = 0;
impl Cx<'_> {
    /// Declares every imported declaration the crate names.
    pub fn declare_imported(&mut self) -> TResult<()> {
        let k = self.k;
        if k.imported.is_empty() {
            return Ok(());
        }
        // The operator and `sync` language traits its source cores
        // declare ([`super::opcall::SOURCE_LANGS`]).
        if k.no_core {
            for (at, spelling) in super::opcall::SOURCE_LANGS.iter().enumerate() {
                if k.imported
                    .source_role(crate::metadata::LANG_ROLE, spelling)
                    .is_some()
                {
                    self.out.traits.source_langs |= 1 << at;
                }
            }
        }
        let mut demanded: Vec<u32> = (k.refs.iter())
            .filter_map(|r| match r.target {
                Target::Def(def) if k.imported.contains(def) => Some(def),
                // A member path of an imported declaration: an opaque
                // one's stops the client, a struct's names its inherent
                // members.
                Target::Associated(def) if k.imported.contains(def) => Some(def),
                _ => None,
            })
            .collect();
        // An imported trait a `use` binds is in scope for method calls
        // (`use dep::Score;` then `0u8.fixed()`); one its provider could
        // not transport stops the client only when named.
        let transported = |def: u32| matches!(k.imported.decl(def), Some((_, Decl::Trait { .. })));
        demanded.extend(
            k.import_bindings
                .iter()
                .map(|&at| &k.bindings[at as usize])
                .filter(|b| {
                    b.import != NONE
                        && b.ns == crate::names::Ns::Type
                        && k.imported.contains(b.def)
                        && transported(b.def)
                })
                .map(|b| b.def),
        );
        // So is one an underscore import or a glob of its unnamed public
        // re-export gives (`use narrow::prelude::*;`), if the crate
        // writes a member of its name.
        demanded.extend(
            (k.underscore_imports[k.imported.unnamed..].iter())
                .map(|&(_, def, _)| def)
                .filter(|&def| k.imported.contains(def) && self.writes_member_of(def)),
        );
        // An imported `main` (`use dep::entry as main;`) is named by its
        // binding alone.
        if let Some(name) = k.names.find("main")
            && let Some(b) = k.binding(k.modules[0].scope, crate::names::Ns::Value, name)
            && k.imported.contains(b.def)
        {
            demanded.push(b.def);
        }
        // A C string literal's type is the source `CStr`.
        if k.files.iter().any(|f| f.ast.has_c_strings())
            && let Some(cstr) = k
                .imported
                .source_role(crate::metadata::DIAGNOSTIC_ROLE, CSTR)
        {
            demanded.push(cstr);
        }
        // An inclusive range calls the source `RangeInclusive::new`; the
        // other forms build its range structs.
        if k.files.iter().any(|f| f.ast.has_inclusive_ranges())
            && let Some(new) = k
                .imported
                .source_role(crate::metadata::LANG_ROLE, RANGE_INCLUSIVE_NEW)
        {
            demanded.push(new);
        }
        if k.files.iter().any(|f| f.ast.has_ranges()) {
            for name in super::rangesource::RANGE_STRUCTS {
                demanded.extend(k.imported.source_role(crate::metadata::LANG_ROLE, name));
            }
        }
        // A variadic definition's arguments ([`Cx::va_list`]).
        if self.features.any(super::features::Feature::CVariadic) {
            demanded.extend(
                k.imported
                    .source_role(crate::metadata::LANG_ROLE, "va_list"),
            );
        }
        // A `for` loop's and a `?` operator's protocols are the source
        // core's tagged declarations ([`super::forsource`],
        // [`super::tryop`]), declared with their traits and enums.
        if k.files.iter().any(|f| f.ast.has_for_loops()) {
            for name in FOR_PROTOCOL {
                demanded.extend(k.imported.source_role(crate::metadata::LANG_ROLE, name));
            }
        }
        // The operators it writes call its source core's operator traits
        // ([`super::opcall`]), bound as a source core's own; an index
        // its `Index`/`IndexMut`, a dereference its `Deref`.
        if k.no_core {
            let written = k
                .files
                .iter()
                .fold(0, |bits, f| bits | super::opcall::written_operators(&f.ast));
            for (at, spelling) in super::opcall::SOURCE_LANGS.iter().enumerate() {
                if written & 1 << at != 0
                    && let Some(def) = k.imported.source_role(crate::metadata::LANG_ROLE, spelling)
                {
                    self.out.traits.source_defs.entry(at as u32).or_insert(def);
                    demanded.push(def);
                }
            }
            let index = written & 1 << super::opcall::LANG_INDEX != 0;
            for name in ["deref", "deref_mut"]
                .into_iter()
                .chain(index.then_some("index_mut"))
            {
                demanded.extend(k.imported.source_role(crate::metadata::LANG_ROLE, name));
            }
            // Its source core's `Drop` and that trait's impls: the
            // destructors of the core's records its instances hold
            // ([`super::Cx::register_source_drops`]: sort's
            // `CopyOnDrop`).
            demanded.extend(k.imported.source_role(crate::metadata::LANG_ROLE, "drop"));
            // The metadata of a pointer to an object
            // ([`super::pointee`]).
            demanded.extend(
                k.imported
                    .source_role(crate::metadata::LANG_ROLE, "dyn_metadata"),
            );
            // Its statics owe its source core's `Sync` and that trait's
            // impls (`static COUNTER: AtomicUsize`,
            // [`super::Cx::check_static_sync`]).
            if k.defs
                .iter()
                .any(|d| d.kind == crate::names::DefKind::Static && d.file != NONE)
            {
                demanded.extend(k.imported.source_role(crate::metadata::LANG_ROLE, "sync"));
            }
        }
        // A closure's type needs the source `Copy` and callable traits
        // ([`super::closure`]).
        if k.files.iter().any(|f| f.ast.has_closures()) {
            for name in CLOSURE_TRAITS {
                demanded.extend(k.imported.source_role(crate::metadata::LANG_ROLE, name));
            }
        }
        // A generated body's type needs its protocol's declarations, as an
        // imported one's does ([`Cx::import_protocol`]).
        if k.files.iter().any(|f| f.ast.has_generated_blocks()) {
            for name in (super::importclosure::PROTOCOLS.into_iter().flatten()).copied() {
                demanded.extend(k.imported.source_role(crate::metadata::LANG_ROLE, name));
            }
        }
        // An async closure's calls are its source core's
        // ([`super::asyncclosure`]).
        if k.files.iter().any(|f| f.ast.has_async_closures()) {
            for name in ["async_fn", "async_fn_mut", "async_fn_once"] {
                demanded.extend(k.imported.source_role(crate::metadata::LANG_ROLE, name));
            }
        }
        if k.files.iter().any(|f| f.ast.has_try_operators()) {
            // A `try` block's leaves it by `residual_into_try_type`.
            let blocks = self.feature(0, super::features::Feature::TryBlocks);
            for name in TRY_PROTOCOL
                .into_iter()
                .chain(blocks.then_some("into_try_type"))
            {
                demanded.extend(k.imported.source_role(crate::metadata::LANG_ROLE, name));
            }
        }
        self.demand_in_scope(&mut demanded);
        demanded.sort_unstable();
        demanded.dedup();
        use super::traits::Lang;
        let langs = [
            ("destruct", Lang::Destruct),
            ("pointee_trait", Lang::Pointee),
            ("discriminant_kind", Lang::DiscriminantKind),
            ("sized", Lang::Sized),
            ("meta_sized", Lang::Unsized),
            ("pointee_sized", Lang::Unsized),
            ("tuple_trait", Lang::Tuple),
            ("sync", Lang::Sync),
            ("fn_ptr_trait", Lang::FnPtr),
            ("copy", Lang::Copy),
            ("clone", Lang::Clone),
            ("trivial_clone", Lang::TrivialClone),
            ("index", Lang::Index),
            ("index_mut", Lang::IndexMut),
            ("deref", Lang::Deref),
            ("deref_mut", Lang::DerefMut),
            ("fn", Lang::Fn),
            ("fn_mut", Lang::FnMut),
            ("fn_once", Lang::FnOnce),
            ("iterator", Lang::Iterator),
            ("Try", Lang::Try),
            ("future_trait", Lang::Future),
            ("fused_iterator", Lang::FusedIterator),
            ("coroutine", Lang::Coroutine),
            ("unpin", Lang::Unpin),
            ("async_fn", Lang::AsyncFn),
            ("async_fn_mut", Lang::AsyncFnMut),
            ("async_fn_once", Lang::AsyncFnOnce),
            ("unsize", Lang::Unsize),
            ("coerce_unsized", Lang::CoerceUnsized),
            ("dispatch_from_dyn", Lang::DispatchFromDyn),
            ("legacy_receiver", Lang::LegacyReceiver),
            ("structural_peq", Lang::StructuralPeq),
            ("const_param_ty", Lang::ConstParamTy),
        ];
        for (spelling, lang) in langs {
            if let Some(def) = k.imported.source_role(crate::metadata::LANG_ROLE, spelling) {
                self.out.decoding.langs.push((def, lang));
            }
        }
        self.out
            .decoding
            .named
            .extend(demanded.iter().map(|&def| (def, ())));
        for def in demanded {
            self.declare_import(def)?;
        }
        self.primitive_members();
        self.settle_imports()
    }

    /// States the imported declarations the crate names, their impls
    /// indexed: an early evaluation may select one.
    pub(super) fn state_imported(&mut self) -> TResult<()> {
        self.out.with_host(|host| host.declare_imported())?;
        for at in 0..self.out.traits.impls.len() as u32 {
            if self.is_library_impl(at) {
                self.index_library_impl(at);
            }
        }
        Ok(())
    }

    /// Demands what the crate's bodies ask of its source core without
    /// naming it: the source `Copy` and `Clone`, whose impls decide what a
    /// use of an imported aggregate's value moves
    /// ([`Cx::source_copy_impls`]); and the source prelude's traits with
    /// a member of a name the crate writes as one, the candidates of its
    /// method calls and member paths (`x.try_into()` without an import).
    /// Unsizing and receiver lang traits (`unsize`, `coerce_unsized`,
    /// `dispatch_from_dyn`, `legacy_receiver`) are demanded lazily on first
    /// need via [`Cx::demand_lang_trait`].
    fn demand_in_scope(&self, demanded: &mut Vec<u32>) {
        let k = self.k;
        if k.no_core {
            for name in ["copy", "clone"] {
                demanded.extend(k.imported.source_role(crate::metadata::LANG_ROLE, name));
            }
        }
        let preludes =
            std::iter::once(k.source_prelude).chain(k.guests.iter().map(|g| g.source_prelude));
        for prelude in preludes.filter(|&scope| scope != NONE) {
            let mut at = k
                .scope_bindings
                .get(prelude as usize)
                .map_or(NONE, |&(first, _)| first);
            while at != NONE {
                let b = &k.bindings[at as usize];
                at = k.binding_next[at as usize];
                if b.ns == crate::names::Ns::Type
                    && k.imported.contains(b.def)
                    && self.writes_member_of(b.def)
                {
                    demanded.push(b.def);
                }
            }
        }
    }

    /// Whether the crate writes a member name of imported trait `def`.
    fn writes_member_of(&self, def: u32) -> bool {
        let k = self.k;
        let Some((
            c,
            Decl::Trait {
                members, consts, ..
            },
        )) = k.imported.decl(def)
        else {
            return false;
        };
        let named = |ordinal: u32| {
            let member = k.imported.def_of(c, ordinal);
            k.member_names.contains_key(&k.defs[member as usize].name.0)
        };
        members.iter().any(|&(m, _)| named(m)) || consts.iter().any(|&m| named(m))
    }

    /// A source core's primitive inherent members (version 16) of the
    /// client's member names: candidates for its method calls and member
    /// paths.
    fn primitive_members(&mut self) {
        let k = self.k;
        if k.member_names.is_empty() {
            return;
        }
        for (c, artifact) in k
            .imported
            .graph
            .crates
            .iter()
            .enumerate()
            .filter(|(_, a)| a.source.is_some())
        {
            for (code, records) in artifact.primitive_members() {
                for &m in records.iter().rev() {
                    let def = k.imported.def_of(c as u32, m.ordinal);
                    if k.member_names.contains_key(&k.defs[def as usize].name.0) {
                        self.out.decoding.members.push((
                            super::inherent::PRIMITIVE_OWNERS + code,
                            c as u32,
                            m,
                        ));
                        self.out.inherent.primitive = true;
                    }
                }
            }
        }
    }

    /// States what the declarations stated so far reach, until nothing
    /// waits: the reached structs' members, the named functions and
    /// constants, the bodies the constant evaluator may activate, the
    /// reached nominal types' fields, predicates and constructors.
    pub(super) fn settle_imports(&mut self) -> TResult<()> {
        loop {
            // A reached struct's members are its methods' candidates;
            // their types reach more.
            loop {
                while let Some(member) = self.out.decoding.members.pop() {
                    self.declare_member(member)?;
                }
                self.declare_callees()?;
                self.import_bodies()?;
                if self.out.decoding.members.is_empty() && self.out.decoding.callees.is_empty() {
                    break;
                }
            }
            // Their outlives predicates' types reach more (version 12).
            loop {
                while let Some(def) = self.out.decoding.pending.pop() {
                    match self.k.imported.kind(def) {
                        Some(DeclKind::Enum) => self.fill_enum(def)?,
                        _ => self.fill_struct(def)?,
                    }
                }
                self.fill_outlives()?;
                while let Some((def, c, params)) = self.out.decoding.defaults.pop() {
                    self.import_defaults(c, def, &params)?;
                }
                if self.out.decoding.pending.is_empty() {
                    break;
                }
            }
            while let Some(principal) = self.out.decoding.objects.pop() {
                self.object_closure(principal);
            }
            // Each constructor once, in first-demand order.
            let mut typed: FxMap<u32, ()> = FxMap::default();
            for ctor in std::mem::take(&mut self.out.decoding.ctors) {
                if typed.insert(ctor, ()).is_none() {
                    self.constructor_type(ctor)?;
                }
            }
            // The declared traits' impls for the stated heads; their
            // types and predicates reach more.
            self.state_impls()?;
            if self.out.decoding.idle() {
                break;
            }
        }
        // The protocols its imported generated bodies resume by: those
        // of the closures decoded since they were last found.
        let generated = self.out.decoding.protocols;
        self.out.decoding.protocols = self.out.types.closures.len();
        if (self.out.types.closures[generated..].iter()).any(|c| c.generated.is_some()) {
            self.suspension_known = None;
            self.suspension();
        }
        Ok(())
    }

    pub(super) fn declare_import(&mut self, def: u32) -> TResult<()> {
        if self.out.def_ty[def as usize] != NONE {
            return Ok(());
        }
        let Some((c, decl)) = self.k.imported.decl(def) else {
            return Ok(());
        };
        match decl {
            Decl::Module | Decl::Foreign => {}
            Decl::Function {
                sig,
                body,
                params,
                preds,
                regions,
                tracked,
                results,
                ..
            } => {
                // A source core's function is instantiated from its
                // template.
                if !matches!(body, crate::metadata::BodyRef::None) {
                    self.out.decoding.callees.push(def);
                }
                // Its callers pass a `Location`, whose struct is declared.
                if tracked {
                    self.out.callers.tracked.insert(def, ());
                    self.declare_location()?;
                }
                // A trait's member is declared with its trait (a template
                // may call one its client never names).
                if let Some(owner) = self.member_trait(def) {
                    self.declare_imported_trait(c, owner)?;
                    if self.out.def_ty[def as usize] != NONE {
                        return Ok(());
                    }
                }
                let targs = self.import_params(c, def, &params)?;
                self.param_bits(c, &params);
                // Its trait predicates, their traits declared.
                if !preds.is_empty() {
                    let range = self.import_preds(c, &preds)?;
                    self.out.traits.pred_range.insert(def, range);
                }
                if !results.is_empty() {
                    self.import_results(c, def, &results)?;
                }
                let mut sig = self.import_type(c, sig)?;
                if self.out.opaques.revealing {
                    sig = self.out.reveal(sig);
                }
                let TyKind::Function { binders, .. } = self.out.types.kind(sig) else {
                    return Err(bad_import());
                };
                self.out.def_ty[def as usize] = self.out.types.intern(TyKind::FnItem {
                    def,
                    sig,
                    args: List::EMPTY,
                    targs,
                });
                // Its lifetimes as its provider declared them, early or
                // late (version 12), with its outlives predicates; else
                // each binder region is a late-bound lifetime.
                let mut regions = regions;
                if regions.early.is_empty() {
                    regions.early = vec![false; usize::from(binders)];
                }
                self.import_item_regions(c, def, regions)?;
                self.member_by_def(def);
            }
            Decl::Struct { .. } | Decl::Enum { .. } => {
                self.reserve_nominal(def);
            }
            // A variant's enum; a tuple or unit variant is its own
            // constructor.
            Decl::Variant { owner, .. } => {
                let owner = self.k.imported.def_of(c, owner);
                self.reserve_nominal(owner);
                let v = self
                    .out
                    .records
                    .variant_of
                    .get(&def)
                    .ok_or_else(bad_import)?;
                if self.out.records.variants[*v as usize].ctor == def {
                    self.out.decoding.ctors.push(def);
                }
            }
            // A constant without a value is evaluated from its
            // initializer's template (version 24).
            Decl::Const {
                ty,
                value,
                init,
                params,
                regions,
                ..
            } => {
                if !params.is_empty() {
                    self.import_params(c, def, &params)?;
                    self.param_bits(c, &params);
                }
                self.out.def_ty[def as usize] = self.import_type(c, ty)?;
                self.import_item_regions(c, def, regions)?;
                if value.is_none() && init.is_some() {
                    self.out.decoding.callees.push(def);
                }
                // A trait's constant is declared with its trait, whose
                // impls select it (a template may read one its client
                // never names: core's `IsUnit::IS_UNIT`).
                if let Some(owner) = self.member_trait(def) {
                    self.declare_imported_trait(c, owner)?;
                }
                self.member_by_def(def);
            }
            // A source core's type alias (version 24): its target over its
            // parameters and lifetimes, as an elaborated alias's.
            Decl::Alias {
                ty,
                params,
                lifetimes,
            } => {
                if !params.is_empty() {
                    self.import_params(c, def, &params)?;
                    self.param_bits(c, &params);
                    self.import_defaults(c, def, &params)?;
                }
                if lifetimes > 0 {
                    let at = self.out.lifetimes.len() as u32;
                    self.out
                        .lifetimes
                        .extend((0..lifetimes).map(|_| LifetimeParam {
                            def: NONE,
                            early: true,
                        }));
                    self.out.generics.entry(def).or_default().lifetimes =
                        (at, self.out.lifetimes.len() as u32);
                }
                self.out.def_ty[def as usize] = self.import_type(c, ty)?;
            }
            Decl::Static {
                ty, mutable, value, ..
            } => {
                self.out.def_ty[def as usize] = self.import_type(c, ty)?;
                // The statics its value points to (version 32), whose
                // values a client's constants read through it.
                let mut targets = Vec::new();
                if let Some(mut packed) = value {
                    self.pointer_targets(self.out.def_ty[def as usize], &mut packed, &mut targets);
                }
                for (krate, ordinal) in targets {
                    let target = self.k.imported.def_in(c, krate, ordinal);
                    self.declare_import(target)?;
                }
                if mutable {
                    let list = &mut self.out.imported_mut_statics;
                    if let Err(at) = list.binary_search(&def) {
                        list.insert(at, def);
                    }
                }
            }
            Decl::Hidden { .. } => {}
            // An associated type is declared with its trait (version 12).
            Decl::AssocType { owner, .. } => {
                let owner = self.k.imported.def_of(c, owner);
                self.declare_imported_trait(c, owner)?;
            }
            // A source core's trait with its impls; an impl is declared
            // with its trait.
            Decl::Trait { .. } => self.declare_imported_trait(c, def)?,
            Decl::Impl { .. } | Decl::Inherent { .. } => {}
            // A constructor's struct records it ([`Cx::reserve_struct`]).
            Decl::Constructor { owner } => {
                let owner = self.k.imported.def_of(c, owner);
                self.reserve_struct(owner);
                if !self.out.records.variant_of.contains_key(&def) {
                    return Err(bad_import());
                }
                self.out.decoding.ctors.push(def);
            }
            // A declaration the provider could not transport stops the
            // client that names it.
            Decl::Opaque { .. } => self.refuse_import(def),
        }
        Ok(())
    }

    /// Stops the client at opaque imported declaration `def`, reporting
    /// the capability its provider lacked.
    pub(super) fn refuse_import(&self, def: u32) -> ! {
        if let Some((_, Decl::Opaque { missing, .. })) = self.k.imported.decl(def) {
            crate::diagnostics::give_up(missing);
        }
        crate::diagnostics::exit(crate::diagnostics::EXIT_UNIMPLEMENTED)
    }

    /// Reserves imported struct `def`'s identity and record; its fields
    /// are filled once every reached type is decoded.
    fn reserve_struct(&mut self, def: u32) -> TyId {
        if self.out.def_ty[def as usize] != NONE {
            return self.out.def_ty[def as usize];
        }
        let ty = self.out.types.intern(TyKind::Adt {
            def,
            args: List::EMPTY,
            targs: List::EMPTY,
        });
        self.out.def_ty[def as usize] = ty;
        self.out.decoding.stated_heads.push(def);
        let at = self.out.records.adts.len() as u32;
        self.out.records.of_def.insert(def, at);
        let first = self.out.records.variants.len() as u32;
        let (mut derives, mut shape, mut repr, mut ctor, mut is_union) =
            (0, Shape::Record, Repr::default(), NONE, false);
        if let Some((
            c,
            Decl::Struct {
                derives: d,
                shape: s,
                union,
                repr: r,
                members,
                params,
                variances,
                regions,
                ..
            },
        )) = self.k.imported.decl(def)
        {
            let stated = self.members_to_state(def, c, &members);
            self.out.decoding.members.extend(stated);
            (derives, shape, repr, is_union) = (d, s, r, union);
            self.import_regions(c, def, regions);
            // A generic struct's parameters and their variances.
            if !params.is_empty() {
                // A malformed value type of a const parameter leaves the
                // parameters undeclared; the admission checked records.
                let _ = self.import_params(c, def, &params);
                self.param_bits(c, &params);
                self.out.decoding.defaults.push((def, c, params.clone()));
                let first = self.out.variances.len() as u32;
                self.out.variances.extend_from_slice(&variances);
                self.out
                    .type_variances
                    .insert(def, (first, self.out.variances.len() as u32));
            }
            let imported = &self.k.imported;
            // Its constructor is the next declaration (definition order),
            // when published.
            let (_, ordinal) = imported.origin(def).expect("an imported struct");
            if let Some(next) = imported.artifact(c).head_at(ordinal + 1)
                && next.kind == crate::metadata::DeclKind::Constructor
                && matches!(imported.artifact(c).decl(ordinal + 1), Decl::Constructor { owner } if owner == ordinal)
            {
                ctor = def + 1;
            }
        }
        self.out.records.adts.push(Adt {
            ty,
            is_enum: false,
            is_union,
            first,
            count: 1,
            repr,
            derives,
            file: NONE,
            node: NONE,
            module: 0,
            castable: false,
            non_exhaustive: self.k.defs[def as usize].flags & DEF_OPEN != 0,
            drop: NONE,
        });
        self.push_variant(at, def, ctor, shape, NONE, NONE);
        self.out.decoding.pending.push(def);
        ty
    }

    /// Reserves imported nominal type `def`: a struct or an enum.
    pub(super) fn reserve_nominal(&mut self, def: u32) -> TyId {
        if self.out.def_ty[def as usize] != NONE {
            return self.out.def_ty[def as usize];
        }
        match self.k.imported.kind(def) {
            Some(DeclKind::Enum) => self.reserve_enum(def),
            _ => self.reserve_struct(def),
        }
    }

    /// Reserves imported enum `def`: its identity, parameters, variants
    /// with their constructors and discriminants, and inherent members;
    /// its fields are filled with the structs'.
    fn reserve_enum(&mut self, def: u32) -> TyId {
        if self.out.def_ty[def as usize] != NONE {
            return self.out.def_ty[def as usize];
        }
        let Some((
            c,
            Decl::Enum {
                derives,
                repr,
                variants,
                members,
                params,
                variances,
                regions,
                ..
            },
        )) = self.k.imported.decl(def)
        else {
            unreachable!("an imported enum");
        };
        let ty = self.out.types.intern(TyKind::Adt {
            def,
            args: List::EMPTY,
            targs: List::EMPTY,
        });
        self.out.def_ty[def as usize] = ty;
        self.out.decoding.stated_heads.push(def);
        self.import_regions(c, def, regions);
        let at = self.out.records.adts.len() as u32;
        self.out.records.of_def.insert(def, at);
        let stated = self.members_to_state(def, c, &members);
        self.out.decoding.members.extend(stated);
        if !params.is_empty() {
            let _ = self.import_params(c, def, &params);
            self.param_bits(c, &params);
            self.out.decoding.defaults.push((def, c, params.clone()));
            let first = self.out.variances.len() as u32;
            self.out.variances.extend_from_slice(&variances);
            self.out
                .type_variances
                .insert(def, (first, self.out.variances.len() as u32));
        }
        self.out.records.adts.push(Adt {
            ty,
            is_enum: true,
            is_union: false,
            first: self.out.records.variants.len() as u32,
            count: variants.len() as u32,
            repr,
            derives,
            file: NONE,
            node: NONE,
            module: 0,
            castable: false,
            non_exhaustive: self.k.defs[def as usize].flags & DEF_OPEN != 0,
            drop: NONE,
        });
        let imported = &self.k.imported;
        let ctors: Vec<(u32, u32, Shape, u128)> = (variants.iter())
            .map(|v| {
                let vdef = imported.def_of(c, v.ordinal);
                (
                    vdef,
                    if v.shape == Shape::Record { NONE } else { vdef },
                    v.shape,
                    v.discr,
                )
            })
            .collect();
        for (vdef, ctor, shape, discr) in ctors {
            self.push_variant(at, vdef, ctor, shape, NONE, NONE);
            *self
                .out
                .records
                .discrs
                .last_mut()
                .expect("a pushed variant") = discr;
        }
        self.out.decoding.pending.push(def);
        ty
    }

    /// Fills reserved enum `def`'s variants' fields (public, as an
    /// enum's are).
    fn fill_enum(&mut self, def: u32) -> TResult<()> {
        let Some((c, Decl::Enum { variants, .. })) = self.k.imported.decl(def) else {
            return Err(bad_import());
        };
        let at = self.out.records.of_def[&def];
        let first = self.out.records.adts[at as usize].first;
        for (variant, v) in (first..).zip(&variants) {
            let named = v.shape == Shape::Record;
            // Its fields follow the previous variant's, a field-less one's
            // start included: a field's ordinal in the enum is its index
            // past the first variant's start (`Option::Some`'s is 0).
            self.out.records.variants[variant as usize].first =
                self.out.records.fields.len() as u32;
            for field in &v.fields {
                let ty = self.import_type(c, field.ty)?;
                self.push_imported_field(
                    variant,
                    named.then_some(field.name),
                    Field { ty, access: PUBLIC },
                );
            }
        }
        // A field-less non-unit variant's written discriminant makes the
        // enum ineligible, as the provider's own
        // (`imported-enum-casts/reject-explicit-empty`).
        let explicit = variants
            .iter()
            .any(|v| v.explicit && v.shape != Shape::Unit);
        let a = self.out.records.adts[at as usize];
        let open = (a.first..a.first + a.count).any(|v| self.out.records.variants[v as usize].open);
        self.out.records.adts[at as usize].castable =
            self.out.records.payload_free(at) && !explicit && !open;
        Ok(())
    }

    /// A trait object of crate `c`'s records: its principal and auto
    /// traits (declared), binder, arguments and lifetime bound.
    fn import_dyn(
        &mut self,
        c: u32,
        (principal, binders, assoc, autos): DynParts,
        (args, targs, region): (Vec<u32>, Vec<u32>, u32),
    ) -> TResult<TyId> {
        let imported = &self.k.imported;
        let principal = principal.map(|(krate, ordinal)| imported.def_in(c, krate, ordinal));
        let assoc: Vec<u32> = assoc
            .iter()
            .map(|&(krate, ordinal)| imported.def_in(c, krate, ordinal))
            .collect();
        let mut autos: Vec<u32> = autos
            .iter()
            .map(|&(krate, ordinal)| imported.def_in(c, krate, ordinal))
            .collect();
        for t in principal.iter().chain(&autos).copied().collect::<Vec<_>>() {
            let (tc, _) = self.k.imported.origin(t).ok_or_else(bad_import)?;
            self.declare_imported_trait(tc, t)?;
        }
        // An equality's trait (a supertrait's, possibly) is declared too.
        for &a in &assoc {
            self.declare_import(a)?;
        }
        // Its principal's object closure, which its method calls and
        // goals read, once every trait being declared is (a written
        // object type's is computed where it is lowered).
        if let Some(p) = principal
            && !self.out.object_closures.contains_key(&p)
        {
            self.out.decoding.objects.push(p);
        }
        let mut targs = targs
            .into_iter()
            .map(|t| self.import_type(c, t))
            .collect::<TResult<Vec<_>>>()?;
        autos.sort_unstable();
        autos.dedup();
        // The equalities' values follow the principal's arguments, in
        // the shape's order: sorted by declaration.
        let own = targs
            .len()
            .checked_sub(assoc.len())
            .ok_or_else(bad_import)?;
        let mut equalities: Vec<(u32, TyId)> =
            assoc.into_iter().zip(targs.split_off(own)).collect();
        equalities.sort_unstable_by_key(|e| e.0);
        let assoc: Vec<u32> = equalities.iter().map(|e| e.0).collect();
        targs.extend(equalities.iter().map(|e| e.1));
        let shape =
            self.out
                .types
                .intern_dyn_shape(principal.unwrap_or(NONE), binders, &assoc, &autos);
        let args: Vec<Region> = args.into_iter().map(Region::from_raw).collect();
        Ok(self
            .out
            .types
            .dynamic(shape, &args, &targs, Region::from_raw(region)))
    }

    /// Records imported function or constant `def`'s lifetimes, each early
    /// or late, and its outlives predicates.
    fn import_item_regions(
        &mut self,
        c: u32,
        def: u32,
        regions: crate::metadata::nominal::ItemRegions,
    ) -> TResult<()> {
        if !regions.early.is_empty() {
            let at = self.out.lifetimes.len() as u32;
            let declared = (regions.early.iter()).map(|&early| LifetimeParam { def: NONE, early });
            self.out.lifetimes.extend(declared);
            let generics = self.out.generics.entry(def).or_default();
            generics.lifetimes = (at, self.out.lifetimes.len() as u32);
            generics.outer = regions.outer;
        }
        if !regions.order.is_empty() {
            self.out.early_order.insert(def, regions.order);
        }
        if !regions.outlives.is_empty() {
            let range = self.import_outlives(c, regions.outlives)?;
            self.out.generics.entry(def).or_default().predicates = range;
        }
        Ok(())
    }

    /// Records imported nominal type `def`'s lifetimes (version 12): each
    /// early, its variance, and its outlives predicates, as a sourced
    /// aggregate's ([`super::variance`]), and its trait predicates. A
    /// predicate's types are decoded once the struct is reserved, as its
    /// fields' are.
    fn import_regions(
        &mut self,
        c: u32,
        def: u32,
        regions: crate::metadata::nominal::RegionGenerics,
    ) {
        if !regions.preds.is_empty() {
            self.out.decoding.bounds.push((def, c, regions.preds));
        }
        if regions.variances.is_empty() {
            return;
        }
        let first = self.out.lifetimes.len() as u32;
        let count = regions.variances.len() as u32;
        self.out.lifetimes.extend((0..count).map(|_| LifetimeParam {
            def: NONE,
            early: true,
        }));
        let at = self.out.variances.len() as u32;
        self.out.variances.extend_from_slice(&regions.variances);
        let g = self.out.generics.entry(def).or_default();
        g.lifetimes = (first, first + count);
        g.variances = (at, at + count);
        if !regions.outlives.is_empty() {
            self.out.decoding.outlives.push((def, c, regions.outlives));
        }
    }

    /// Records the reserved nominal types' outlives and trait predicates,
    /// their types decoded.
    fn fill_outlives(&mut self) -> TResult<()> {
        while let Some((def, c, outlives)) = self.out.decoding.outlives.pop() {
            let range = self.import_outlives(c, outlives)?;
            self.out.generics.entry(def).or_default().predicates = range;
        }
        while let Some((def, c, preds)) = self.out.decoding.bounds.pop() {
            let range = self.import_preds(c, &preds)?;
            self.out.traits.pred_range.insert(def, range);
        }
        Ok(())
    }

    /// Records crate `c`'s outlives predicates as a range of
    /// [`super::Typed::predicates`].
    pub(super) fn import_outlives(
        &mut self,
        c: u32,
        outlives: Vec<(crate::metadata::nominal::OutlivesSubject, u32)>,
    ) -> TResult<(u32, u32)> {
        use crate::metadata::nominal::OutlivesSubject;
        let mut preds = Vec::with_capacity(outlives.len());
        for (subject, bound) in outlives {
            let subject = match subject {
                OutlivesSubject::Region(r) => super::Subject::Region(Region::from_raw(r)),
                OutlivesSubject::Type(t) => super::Subject::Type(self.import_type(c, t)?),
            };
            preds.push(super::Predicate {
                subject,
                bound: Region::from_raw(bound),
            });
        }
        let first = self.out.predicates.len() as u32;
        self.out.predicates.extend(preds);
        Ok((first, self.out.predicates.len() as u32))
    }

    /// Declares imported generic `def`'s type parameters (crate `c`'s
    /// ordinals and sizedness) as a sourced item's are declared: their
    /// identity arguments.
    pub(super) fn import_params(
        &mut self,
        c: u32,
        def: u32,
        params: &[crate::metadata::ParamRecord],
    ) -> TResult<List> {
        if params.is_empty() {
            return Ok(List::EMPTY);
        }
        let first = self.out.params.len() as u32;
        let mut terms = Vec::with_capacity(params.len());
        for (
            index,
            &crate::metadata::ParamRecord {
                ordinal,
                sized,
                synthetic,
                const_prim,
                const_ty,
                ..
            },
        ) in params.iter().enumerate()
        {
            let pdef = self.k.imported.def_of(c, ordinal);
            if synthetic {
                self.out.decoding.synthetic.insert(pdef, ());
            }
            // A const parameter of a primitive type (version 15) or of
            // its value type's record (version 28).
            let (term, ty) = match const_prim {
                crate::metadata::NOT_CONST => {
                    (self.out.types.param(pdef, index as u32, sized), NONE)
                }
                prim => {
                    let ty = match prim {
                        crate::metadata::CONST_TYPED => self.import_type(c, const_ty)?,
                        prim => ty::prim(u32::from(prim)),
                    };
                    (
                        self.out.types.intern(TyKind::ConstParam {
                            def: pdef,
                            index: index as u32,
                            ty,
                        }),
                        ty,
                    )
                }
            };
            self.out.params.push(super::generics::ParamDecl {
                def: pdef,
                term,
                ty,
                node: NONE,
                default: NONE,
            });
            self.out.param_defaults.push(NONE);
            self.out.param_terms.insert(pdef, term);
            terms.push(term);
        }
        self.out.generics.entry(def).or_default().params = (first, self.out.params.len() as u32);
        Ok(self.out.types.intern_list(&terms))
    }

    /// Elaborates imported generic `def`'s parameter defaults (version 25),
    /// once [`Self::import_params`] declared its parameters: each default's
    /// type over the earlier ones, as a sourced item's elaborated default.
    pub(super) fn import_defaults(
        &mut self,
        c: u32,
        def: u32,
        params: &[crate::metadata::ParamRecord],
    ) -> TResult<()> {
        if params
            .iter()
            .all(|p| p.default == crate::metadata::NO_DEFAULT)
        {
            return Ok(());
        }
        let first = self.out.generics.get(&def).map_or(0, |g| g.params.0) as usize;
        for (at, p) in params.iter().enumerate() {
            if p.default == crate::metadata::NO_DEFAULT {
                continue;
            }
            let ty = self.import_type(c, p.default)?;
            self.out.param_defaults[first + at] = ty;
            self.out.params[first + at].default = IMPORTED_DEFAULT;
        }
        Ok(())
    }

    /// The members of stated owner `owner` (crate `c`) to register, last
    /// first: those of a name the crate writes as a member's while it is
    /// typed (the candidates of its method calls and member paths), and
    /// those already declared by their definitions (a decoded body names
    /// a member by its definition: [`Cx::member_by_def`]). A client pays
    /// for the members it may name, not for every member of the types it
    /// reaches.
    pub(super) fn members_to_state(
        &self,
        owner: u32,
        c: u32,
        members: &[crate::metadata::MemberRecord],
    ) -> Vec<(u32, u32, crate::metadata::MemberRecord)> {
        let k = self.k;
        let typing = !self.out.decoding.late;
        let wanted = |c: u32, m: &crate::metadata::MemberRecord| {
            let def = k.imported.def_of(c, m.ordinal);
            self.out.def_ty[def as usize] != NONE
                || (typing && k.member_names.contains_key(&k.defs[def as usize].name.0))
        };
        // Then those the graph's libraries declare for another crate's
        // type.
        let extended = k.imported.extensions(owner).iter().rev();
        extended
            .filter(|(c, m)| wanted(*c, m))
            .map(|&(c, m)| (owner, c, m))
            .chain((members.iter().rev().filter(|m| wanted(c, m))).map(|&m| (owner, c, m)))
            .collect()
    }

    /// Queues `def`, declared by its definition, to register with its
    /// impl if it is an inherent member of a stated owner (an owner
    /// stated later registers its declared members itself).
    fn member_by_def(&mut self, def: u32) {
        if self.out.inherent.members.contains_key(&def) {
            return;
        }
        let Some((owner, c, m)) = self.member_owner(def) else {
            return;
        };
        if self.out.def_ty[owner as usize] != NONE || self.out.traits.of_def.contains_key(&owner) {
            self.out.decoding.members.push((owner, c, m));
        }
    }

    /// The nominal type or object trait whose inherent member `def` is,
    /// its crate and the member's record, as its provider's member table
    /// says.
    fn member_owner(&self, def: u32) -> Option<(u32, u32, crate::metadata::MemberRecord)> {
        let imported = &self.k.imported;
        let (c, ordinal) = imported.origin(def)?;
        if ordinal == crate::metadata::ROOT {
            return None;
        }
        match imported.artifact(c).member_owner(ordinal)? {
            crate::metadata::index::MemberOwner::Inherent((krate, owner), m) => {
                Some((imported.def_in(c, krate, owner), c, m))
            }
            crate::metadata::index::MemberOwner::Trait(_) => None,
        }
    }

    /// Registers imported struct `owner`'s inherent member (record `m`
    /// of crate `c`) with its impl: the impl's `Self` over its parameters,
    /// the member's first ones. A member its provider could not transport
    /// stops a client only when a method call names it.
    fn declare_member(
        &mut self,
        (owner, c, m): (u32, u32, crate::metadata::MemberRecord),
    ) -> TResult<()> {
        let def = self.k.imported.def_of(c, m.ordinal);
        let name = self.k.defs[def as usize].name.0;
        if let Some((_, Decl::Opaque { .. })) = self.k.imported.decl(def) {
            self.out.inherent.refused.insert((owner, name), def);
            return Ok(());
        }
        if self.out.inherent.members.contains_key(&def) {
            return Ok(());
        }
        self.declare_import(def)?;
        let impl_def = self.k.imported.def_of(c, m.owner);
        if !self.out.inherent.selfs.contains_key(&impl_def) {
            let Some((
                _,
                Decl::Inherent {
                    self_ty,
                    count,
                    preds,
                },
            )) = self.k.imported.decl(impl_def)
            else {
                return Err(bad_import());
            };
            let template = self.import_type(c, self_ty)?;
            let info = super::drops::SelfInfo { template, count };
            self.out.inherent.selfs.insert(impl_def, info);
            // Its predicates, which a use of any member proves.
            if !preds.is_empty() {
                let range = self.import_preds(c, &preds)?;
                self.out.traits.pred_range.insert(impl_def, range);
            }
            let first = self.out.generics.get(&def).map_or(0, |g| g.params.0);
            self.out.generics.entry(impl_def).or_default().params = (first, first + count);
            let params = &self.out.params[first as usize..(first + count) as usize];
            let types = &self.out.types;
            let sized = params
                .iter()
                .filter(|p| !types.is_unsized_param(p.def))
                .map(|p| (p.term, super::generics::SIZED_BOUND));
            let needs = sized.collect();
            self.out.inherent.needs.insert(impl_def, needs);
        }
        self.out.inherent.members.insert(def, impl_def);
        // A member stated after typing is listed as typing's are once it
        // ends ([`super::finish_crate`]).
        if self.out.decoding.late
            && let Some(info) = self.out.inherent.selfs.get(&impl_def)
        {
            self.out.inherent_headers.insert(def, info.template);
            self.out.inherent_impls.insert(def, impl_def);
        }
        // In definition order, whatever order they are stated in.
        let of_impl = self.out.inherent.of_impl.entry(impl_def).or_default();
        let at = of_impl.partition_point(|&other| other < def);
        of_impl.insert(at, def);
        let named = self.out.inherent.by_name.entry((owner, name)).or_default();
        let at = named.partition_point(|&(other, _)| other < def);
        named.insert(at, (def, impl_def));
        // A constant's name marks member paths as constants in patterns
        // (`i32::MIN..=-1`).
        if self.k.defs[def as usize].kind == crate::names::DefKind::Const {
            self.out
                .inherent
                .const_names
                .entry(name)
                .or_default()
                .push(def);
        }
        if m.receiver {
            self.out.inherent.receivers.insert(def, ());
        }
        Ok(())
    }

    /// Fills reserved struct `def`'s fields; a private field is
    /// accessible from no client module.
    fn fill_struct(&mut self, def: u32) -> TResult<()> {
        let Some((c, Decl::Struct { fields, .. })) = self.k.imported.decl(def) else {
            return Err(bad_import());
        };
        let variant = self.out.records.adts[self.out.records.of_def[&def] as usize].first;
        let named = self.out.records.variants[variant as usize].shape == Shape::Record;
        for field in fields {
            let ty = self.import_type(c, field.ty)?;
            let access = if field.public {
                PUBLIC
            } else {
                LIBRARY_PRIVATE
            };
            self.push_imported_field(variant, named.then_some(field.name), Field { ty, access });
        }
        // An unsized last field makes the struct unsized, sized where its
        // tail parameter's argument is (a `?Sized` parameter, directly or
        // as an aggregate's tail: `derived-sizing`); an aggregate tail
        // reserved sized settles with the crate's
        // ([`Cx::settle_tails`]).
        let last = self
            .out
            .records
            .variant_fields(variant)
            .last()
            .map(|f| f.ty);
        if let Some(last) = last
            && self.out.types.is_well_formed(last)
            && !self.out.types.is_sized(last)
        {
            let t = self.out.def_ty[def as usize];
            let tail = super::adt::tail_of(&self.out.types, last);
            self.out.types.mark_unsized(t, tail);
        }
        self.out.decoding.tails.filled.push(def);
        Ok(())
    }

    /// Appends a field to `variant`: a named one, or a positional one.
    fn push_imported_field(&mut self, variant: u32, name: Option<&str>, field: Field) {
        if let Some(name) = name {
            self.out.records.push_named_field(variant, name, field);
            return;
        }
        let at = self.out.records.fields.len() as u32;
        self.out.records.fields.push(field);
        self.out.records.field_names.push(NONE);
        let v = &mut self.out.records.variants[variant as usize];
        if v.count == 0 {
            v.first = at;
        }
        v.count += 1;
    }

    /// The source `CStr` type a C string literal refers to: a source
    /// core's own `#[lang = "CStr"]` struct (its storage checked by
    /// [`super::cstr`]), else its source graph's `cstr_type`. A source
    /// crate without one lacks its completed declaration; any other
    /// crate its actual one.
    pub(super) fn source_cstr(&self) -> Result<TyId, &'static str> {
        let own = (self.k.lang_structs.iter()).find(|(lang, _)| self.k.no_core && lang == "CStr");
        let def = own.map(|&(_, def)| def).or_else(|| {
            self.k
                .imported
                .source_role(crate::metadata::DIAGNOSTIC_ROLE, CSTR)
        });
        match def.map(|def| self.out.def_ty[def as usize]) {
            Some(t) if t != NONE && matches!(self.out.types.kind(t), TyKind::Adt { .. }) => Ok(t),
            _ if self.k.no_core => {
                Err("C string literals require their completed source declaration")
            }
            _ => Err("C string literals require their actual source declaration"),
        }
    }

    /// The canonical type of crate `c`'s type record `index`.
    pub(super) fn import_type(&mut self, c: u32, index: u32) -> TResult<TyId> {
        if let Some(&t) = self.out.decoding.types.get(&(c, index)) {
            return Ok(t);
        }
        let record = self
            .k
            .imported
            .artifact(c)
            .type_record(index)
            .map_err(|_| bad_import())?;
        let t = match record {
            TypeRecord::Never => ty::NEVER,
            TypeRecord::Prim(p) => ty::prim(u32::from(p)),
            TypeRecord::Tuple(items) => {
                let items = items
                    .into_iter()
                    .map(|i| self.import_type(c, i))
                    .collect::<TResult<Vec<_>>>()?;
                let list = self.out.types.intern_list(&items);
                self.out.types.intern(TyKind::Tuple(list))
            }
            TypeRecord::Array(elem, len) => {
                let elem = self.import_type(c, elem)?;
                self.out.types.intern(TyKind::Array {
                    elem,
                    len_lo: len as u32,
                    len_hi: (len >> 32) as u32,
                })
            }
            TypeRecord::Slice(elem) => {
                let elem = self.import_type(c, elem)?;
                self.out.types.intern(TyKind::Slice(elem))
            }
            TypeRecord::Pattern(base, ranges) => {
                let base = self.import_type(c, base)?;
                let pat = match ranges.is_empty() {
                    true => super::ty::NOT_NULL,
                    false => self.out.types.range_pattern(&ranges),
                };
                self.out.types.intern(TyKind::Pattern { base, pat })
            }
            TypeRecord::Pointer(mutable, pointee) => {
                let pointee = self.import_type(c, pointee)?;
                self.out.types.intern(TyKind::Pointer { mutable, pointee })
            }
            TypeRecord::Reference(mutable, region, referent) => {
                let referent = self.import_type(c, referent)?;
                self.out.types.intern(TyKind::Reference {
                    mutable,
                    region: Region::from_raw(region),
                    referent,
                })
            }
            TypeRecord::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let params = params
                    .into_iter()
                    .map(|i| self.import_type(c, i))
                    .collect::<TResult<Vec<_>>>()?;
                let result = self.import_type(c, result)?;
                let params = self.out.types.intern_list(&params);
                self.out.types.intern(TyKind::Function {
                    binders,
                    is_unsafe,
                    c_abi,
                    params,
                    result,
                })
            }
            TypeRecord::Foreign { krate, ordinal } => {
                let def = self.k.imported.def_in(c, krate, ordinal);
                self.out.types.intern(TyKind::Foreign { def })
            }
            TypeRecord::Adt {
                krate,
                ordinal,
                args,
                targs,
            } => {
                let def = self.k.imported.def_in(c, krate, ordinal);
                let base = self.reserve_nominal(def);
                if targs.is_empty() && args.is_empty() {
                    base
                } else {
                    // A generic nominal type's instance, its lifetime
                    // arguments raw regions (version 12).
                    let targs = targs
                        .into_iter()
                        .map(|i| self.import_type(c, i))
                        .collect::<TResult<Vec<_>>>()?;
                    let targs = self.out.types.intern_list(&targs);
                    let args = self.out.types.intern_list(&args);
                    self.out.types.intern(TyKind::Adt { def, args, targs })
                }
            }
            // A source core's type parameter.
            TypeRecord::Param {
                ordinal,
                index,
                sized,
            } => {
                let def = self.k.imported.def_of(c, ordinal);
                self.out.types.param(def, index, sized)
            }
            // Its const terms and arrays of a const length (version 15).
            TypeRecord::ConstParam { ordinal, index, ty } => {
                let def = self.k.imported.def_of(c, ordinal);
                let ty = self.import_type(c, ty)?;
                self.out.types.intern(TyKind::ConstParam { def, index, ty })
            }
            TypeRecord::ConstValue { ty, bits } => {
                let ty = self.import_type(c, ty)?;
                self.out.types.const_value(ty, bits)
            }
            // A fieldless aggregate value by its variant's position
            // (version 28), interned in the client's aggregates.
            TypeRecord::ConstAggregate { ty, position } => {
                let ty = self.import_type(c, ty)?;
                let variant = match (position, self.out.types.kind(ty)) {
                    (NONE, _) => NONE,
                    (position, TyKind::Adt { def, .. }) => {
                        let &at = self.out.records.of_def.get(&def).ok_or_else(bad_import)?;
                        let adt = self.out.records.adts[at as usize];
                        if position >= adt.count {
                            return Err(bad_import());
                        }
                        adt.first + position
                    }
                    _ => return Err(bad_import()),
                };
                self.out.types.const_aggregate(ty, variant, Box::new([]))
            }
            TypeRecord::ArrayN { elem, len } => {
                let (elem, len) = (self.import_type(c, elem)?, self.import_type(c, len)?);
                self.out.types.array_of(elem, len)
            }
            // A trait object, its traits declared.
            TypeRecord::Dyn {
                principal,
                binders,
                assoc,
                autos,
                args,
                targs,
                region,
            } => self.import_dyn(c, (principal, binders, assoc, autos), (args, targs, region))?,
            // An associated type projection (version 12), its trait
            // declared.
            TypeRecord::Projection {
                assoc,
                owner,
                args,
                targs,
            } => {
                let imported = &self.k.imported;
                let (def, owner) = (
                    imported.def_in(c, assoc.0, assoc.1),
                    imported.def_in(c, owner.0, owner.1),
                );
                let (tc, _) = imported.origin(owner).ok_or_else(bad_import)?;
                self.declare_imported_trait(tc, owner)?;
                let targs = targs
                    .into_iter()
                    .map(|i| self.import_type(c, i))
                    .collect::<TResult<Vec<_>>>()?;
                let targs = self.out.types.intern_list(&targs);
                let args = self.out.types.intern_list(&args);
                self.out.types.intern(TyKind::Projection {
                    def,
                    owner,
                    args,
                    targs,
                })
            }
            // A body template's function item, its declaration declared
            // with it. A template's closure (version 26), its entry
            // decoded once.
            TypeRecord::Closure {
                krate,
                entry,
                args,
                targs,
            } => {
                let from = self.k.imported.crate_named(c, krate);
                let id = self.import_closure(from, entry)?;
                let targs = targs
                    .into_iter()
                    .map(|i| self.import_type(c, i))
                    .collect::<TResult<Vec<_>>>()?;
                let targs = self.out.types.intern_list(&targs);
                let args = self.out.types.intern_list(&args);
                // An application states its environment, as each other maker
                // of one does; the closure's own type is met before its
                // record is read and has the record's.
                if self.out.types.closures[id as usize].ty != NONE {
                    self.out.types.closure_fields(id, targs);
                }
                self.out.types.intern(TyKind::Closure { id, args, targs })
            }
            TypeRecord::Opaque {
                krate,
                ordinal,
                index,
                args,
                targs,
            } => {
                let id = self.imported_result(c, (krate, ordinal), index)?;
                let targs = targs
                    .into_iter()
                    .map(|i| self.import_type(c, i))
                    .collect::<TResult<Vec<_>>>()?;
                let targs = self.out.types.intern_list(&targs);
                let args = self.out.types.intern_list(&args);
                self.out.types.intern(TyKind::Opaque { id, args, targs })
            }
            TypeRecord::FnItem {
                krate,
                ordinal,
                sig,
                targs,
            } => {
                let def = self.k.imported.def_in(c, krate, ordinal);
                let sig = self.import_type(c, sig)?;
                let targs = targs
                    .into_iter()
                    .map(|i| self.import_type(c, i))
                    .collect::<TResult<Vec<_>>>()?;
                let targs = self.out.types.intern_list(&targs);
                self.out.decoding.callees.push(def);
                self.out.types.intern(TyKind::FnItem {
                    def,
                    sig,
                    args: List::EMPTY,
                    targs,
                })
            }
        };
        self.out.decoding.types.insert((c, index), t);
        Ok(t)
    }

    /// The provider-evaluated value of imported constant `def`.
    pub(super) fn imported_value(&self, def: u32) -> Option<Value> {
        let (
            _,
            Decl::Const {
                value: Some(value), ..
            },
        ) = self.k.imported.decl(def)?
        else {
            return None;
        };
        match self.out.def_ty[def as usize] {
            ty::UNIT => Some(Value::Unit),
            t => scalar_value(t, value),
        }
    }

    /// The provider's value of imported aggregate constant `def`, from
    /// its packed leaves (version 31), its products in `arena`.
    pub(super) fn imported_const_leaves(&self, arena: &mut Arena, def: u32) -> Option<Value> {
        let (
            _,
            Decl::Const {
                leaves: Some(mut packed),
                ..
            },
        ) = self.k.imported.decl(def)?
        else {
            return None;
        };
        let value = self.unpack(
            arena,
            self.out.def_ty[def as usize],
            &mut packed,
            (0, &mut Vec::new()),
        )?;
        packed.is_empty().then_some(value)
    }

    /// Whether imported static `def` carries its value: an immutable
    /// static of a plain type ([`crate::metadata::value`]), or one whose
    /// initializer travels.
    pub(super) fn has_imported_value(&self, def: u32) -> bool {
        matches!(
            self.k.imported.decl(def),
            Some((
                _,
                Decl::Static {
                    mutable: false,
                    value: Some(_),
                    ..
                } | Decl::Static { init: Some(_), .. }
            ))
        )
    }

    /// The provider's value of imported static `def`, from its packed
    /// leaves, its products in `arena`; `None` for a static without one.
    pub(super) fn imported_static_value(&self, arena: &mut Arena, def: u32) -> Option<Value> {
        let slot = self.static_slot(arena, def, &mut Vec::new())?;
        Some(arena.values[slot as usize])
    }

    /// Unpacks imported static `def`'s value into an `arena` slot of its
    /// own, which its referents select from: the slot. `open` holds the
    /// statics being unpacked and their slots (a pointer leaf back to one
    /// refers to its slot, `static N: Node = Node { next: &N }`).
    fn static_slot(&self, arena: &mut Arena, def: u32, open: &mut Vec<(u32, u32)>) -> Option<u32> {
        let (
            c,
            Decl::Static {
                mutable: false,
                value: Some(mut packed),
                ..
            },
        ) = self.k.imported.decl(def)?
        else {
            return None;
        };
        let slot = arena.values.len() as u32;
        arena.values.push(Value::Unit);
        open.push((def, slot));
        let value = self.unpack(arena, self.out.def_ty[def as usize], &mut packed, (c, open));
        open.pop();
        arena.values[slot as usize] = value.filter(|_| packed.is_empty())?;
        Some(slot)
    }

    /// The referent of a pointer leaf of crate `c`'s static read from
    /// the front of `bytes` (version 32): a slot of its target's value.
    fn unpack_pointer(
        &self,
        arena: &mut Arena,
        bytes: &mut &[u8],
        (c, open): (u32, &mut Vec<(u32, u32)>),
    ) -> Option<Value> {
        let ((krate, ordinal), _, path, rest) = value::read_pointer(bytes)?;
        *bytes = rest;
        let target = self.k.imported.def_in(c, krate, ordinal);
        let mut at = match open.iter().find(|&&(d, _)| d == target) {
            Some(&(_, slot)) if path.is_empty() => slot,
            Some(_) => return None,
            None => self.static_slot(arena, target, open)?,
        };
        for step in path {
            at = match arena.values[at as usize] {
                Value::Tuple(first, len) | Value::Array(first, len) if step < len => first + step,
                Value::Repeat(element, len) if u64::from(step) < len => element,
                Value::Adt(_, first) => first + step,
                _ => return None,
            };
        }
        Some(Value::Ref(at))
    }

    /// A `t` value read from the front of packed leaves `bytes` of crate
    /// `c`'s static, the statics `open` being unpacked.
    fn unpack(
        &self,
        arena: &mut Arena,
        t: TyId,
        bytes: &mut &[u8],
        (c, open): (u32, &mut Vec<(u32, u32)>),
    ) -> Option<Value> {
        if let Some(size) = value::scalar_size(t) {
            let (leaf, rest) = bytes.split_at_checked(size as usize)?;
            *bytes = rest;
            return scalar_value(t, leaf);
        }
        if value::is_pointer_leaf(&self.out.types, self.out.types.kind(t)) {
            return self.unpack_pointer(arena, bytes, (c, open));
        }
        match self.out.types.kind(t) {
            TyKind::Tuple(items) if items == List::EMPTY => Some(Value::Unit),
            TyKind::Tuple(items) => {
                let items = self.out.types.list(items).to_vec();
                let at = self.unpack_all(arena, &items, bytes, (c, open))?;
                Some(Value::Tuple(at, items.len() as u32))
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                if len == 0 {
                    return Some(Value::Array(arena.values.len() as u32, 0));
                }
                // A zero-sized element consumes no leaf: one stands for
                // all. Any other consumes one, so a forged length runs out
                // of bytes.
                let before = bytes.len();
                let first = self.unpack(arena, elem, bytes, (c, open))?;
                if bytes.len() == before {
                    arena.values.push(first);
                    return Some(Value::Repeat(arena.values.len() as u32 - 1, len));
                }
                let mut values = vec![first];
                for _ in 1..len {
                    values.push(self.unpack(arena, elem, bytes, (c, open))?);
                }
                let at = arena.values.len() as u32;
                arena.values.extend_from_slice(&values);
                Some(Value::Array(at, len as u32))
            }
            TyKind::Adt { def, .. } => {
                let adt = self.out.records.adts[*self.out.records.of_def.get(&def)? as usize];
                if adt.is_enum || adt.is_union {
                    return None;
                }
                let fields: Vec<TyId> = self
                    .out
                    .records
                    .variant_fields(adt.first)
                    .iter()
                    .map(|f| f.ty)
                    .collect();
                if fields.is_empty() {
                    return Some(Value::Variant(adt.first));
                }
                Some(Value::Adt(
                    adt.first,
                    self.unpack_all(arena, &fields, bytes, (c, open))?,
                ))
            }
            _ => None,
        }
    }

    /// Collects the target identities of the pointer leaves of a packed
    /// `t` value read from the front of `bytes` (version 32), as
    /// [`Self::unpack`] reads its leaves; `None` past a malformed one.
    fn pointer_targets(&self, t: TyId, bytes: &mut &[u8], out: &mut Vec<(u32, u32)>) -> Option<()> {
        if let Some(size) = value::scalar_size(t) {
            *bytes = bytes.get(size as usize..)?;
            return Some(());
        }
        let kind = self.out.types.kind(t);
        if value::is_pointer_leaf(&self.out.types, kind) {
            let (identity, _, _, rest) = value::read_pointer(bytes)?;
            *bytes = rest;
            out.push(identity);
            return Some(());
        }
        match kind {
            TyKind::Tuple(items) => {
                let items = self.out.types.list(items).to_vec();
                items
                    .iter()
                    .try_for_each(|&item| self.pointer_targets(item, bytes, out))
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                // A zero-sized element's leaves stand for all (as packed).
                let before = bytes.len();
                for _ in 0..len.min(1) {
                    self.pointer_targets(elem, bytes, out)?;
                }
                if bytes.len() == before {
                    return Some(());
                }
                (1..len).try_for_each(|_| self.pointer_targets(elem, bytes, out))
            }
            TyKind::Adt { def, .. } => {
                let adt = self.out.records.adts[*self.out.records.of_def.get(&def)? as usize];
                let fields: Vec<TyId> = (self.out.records.variant_fields(adt.first).iter())
                    .map(|f| f.ty)
                    .collect();
                fields
                    .iter()
                    .try_for_each(|&f| self.pointer_targets(f, bytes, out))
            }
            _ => None,
        }
    }

    /// Values of types `parts` read in order, stored contiguously in
    /// `arena`: the first one's index.
    fn unpack_all(
        &self,
        arena: &mut Arena,
        parts: &[TyId],
        bytes: &mut &[u8],
        (c, open): (u32, &mut Vec<(u32, u32)>),
    ) -> Option<u32> {
        let mut values = Vec::with_capacity(parts.len());
        for &p in parts {
            values.push(self.unpack(arena, p, bytes, (c, &mut *open))?);
        }
        let at = arena.values.len() as u32;
        arena.values.extend_from_slice(&values);
        Some(at)
    }
}

pub(super) fn bad_import() -> TypeError {
    TypeError::new(0, 0, BAD_IMPORT)
}

/// The value of scalar type `t` whose little-endian image is `image`.
fn scalar_value(t: TyId, image: &[u8]) -> Option<Value> {
    let mut word = [0u8; 16];
    let len = image.len().min(16);
    word[..len].copy_from_slice(&image[..len]);
    let bits = u128::from_le_bytes(word);
    Some(match t {
        ty::BOOL => Value::Bool(bits != 0),
        ty::CHAR => Value::Char(bits as u32),
        ty::F64 => Value::Float(f64::from_bits(bits as u64), FloatTy::F64),
        t if t == ty::float_ty(FloatTy::F32) => {
            Value::Float(f64::from(f32::from_bits(bits as u32)), FloatTy::F32)
        }
        t => Value::Int(bits, ty::as_int(t)?),
    })
}

impl Cx<'_> {
    /// Declares the graph's `panic_location` language struct, the type
    /// of the locations a tracked function's callers pass.
    fn declare_location(&mut self) -> TResult<()> {
        match self
            .k
            .imported
            .source_role(crate::metadata::LANG_ROLE, "panic_location")
        {
            Some(def) => self.declare_import(def),
            None => Ok(()),
        }
    }

    /// Declares the functions and constants the decoded types and
    /// templates name. A body is decoded when an instance demands it
    /// ([`super::Typed::demand_body`]): a client pays for the bodies it
    /// instantiates, not for those its provider's declarations reach.
    /// Those the constant evaluator may activate while the crate is typed
    /// are decoded with their declarations ([`Cx::evaluable`]).
    fn declare_callees(&mut self) -> TResult<()> {
        while let Some(def) = self.out.decoding.callees.pop() {
            if self.out.decoding.imported.insert(def, ()).is_some() {
                continue;
            }
            self.declare_import(def)?;
            let named = self.out.decoding.named.contains_key(&def);
            // Only a named function's refusal and a nameable one's
            // template are asked for here.
            if !named && (self.out.decoding.late || !self.nameable(def)) {
                continue;
            }
            match self.body_of_import(def) {
                // A template its provider refused stops the client when it
                // names the function, else when an instance demands it
                // (a trait's other impls' and a type's other members'
                // templates are declared but may never be instantiated).
                Some((_, crate::metadata::BodyRef::Refused(missing), _)) if named => {
                    crate::diagnostics::give_up(missing);
                }
                Some((_, crate::metadata::BodyRef::Template(_), true))
                    if !self.out.decoding.late && self.nameable(def) =>
                {
                    self.out.decoding.bodies.push(def);
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Imported `def`'s crate and body, and whether the constant
    /// evaluator activates it: a `const fn`'s, or the initializer of a
    /// constant its provider did not evaluate (version 24) or of a static
    /// whose value is not packed (version 41).
    fn body_of_import(&self, def: u32) -> Option<(u32, crate::metadata::BodyRef<'_>, bool)> {
        match self.k.imported.decl(def)? {
            (c, Decl::Function { body, is_const, .. }) => Some((c, body, is_const)),
            (
                c,
                Decl::Const {
                    value: None,
                    init: Some(at),
                    ..
                },
            )
            | (c, Decl::Static { init: Some(at), .. }) => {
                Some((c, crate::metadata::BodyRef::Template(at), true))
            }
            _ => None,
        }
    }

    /// Whether the crate's own constant contexts may name imported `def`:
    /// by a path, or as a member of a name it writes.
    fn nameable(&self, def: u32) -> bool {
        self.out.decoding.named.contains_key(&def)
            || (self.k.member_names).contains_key(&self.k.defs[def as usize].name.0)
    }

    /// Decodes the bodies that wait: the evaluable ones and the decoded
    /// closures' (a closure's body is decoded with its record).
    fn import_bodies(&mut self) -> TResult<()> {
        loop {
            while let Some(def) = self.out.decoding.bodies.pop() {
                let at = self.out.imported_templates.len();
                self.import_body(def)?;
                // The functions and constants an evaluated body names are
                // the evaluator's too.
                for at in at..self.out.imported_templates.len() {
                    self.evaluable(at);
                }
            }
            if self.out.decoding.closure_templates.is_empty() {
                return Ok(());
            }
            while let Some(pending) = self.out.decoding.closure_templates.pop() {
                self.import_closure_template(pending)?;
            }
        }
    }

    /// Queues the bodies decoded template `at` may activate in the
    /// constant evaluator ([`super::consttemplate`]): the functions it
    /// names as values and the unevaluated constants it reads.
    fn evaluable(&mut self, at: usize) {
        use crate::bodies::Rvalue;
        let named: Vec<u32> = (self.out.imported_templates[at].values.iter())
            .filter_map(|v| match v.rvalue {
                Rvalue::Function(def) | Rvalue::Constant(def) => Some(def),
                _ => None,
            })
            .collect();
        for def in named {
            if self.k.imported.contains(def)
                && !self.out.template_of.contains_key(&def)
                && matches!(
                    self.body_of_import(def),
                    Some((_, crate::metadata::BodyRef::Template(_), true))
                )
            {
                self.out.decoding.bodies.push(def);
            }
        }
    }

    /// Whether imported `def` has a body the constant evaluator runs
    /// that no demand decoded.
    pub(super) fn demandable(&self, def: u32) -> bool {
        !self.out.template_of.contains_key(&def)
            && matches!(
                self.body_of_import(def),
                Some((_, crate::metadata::BodyRef::Template(_), true))
            )
    }

    /// Whether imported `def` has a body the constant evaluator runs,
    /// decoded or not.
    pub(super) fn has_template(&self, def: u32) -> bool {
        self.out.template_of.contains_key(&def) || self.demandable(def)
    }

    /// Lazily declares and settles a source-core lang trait (`unsize`,
    /// `coerce_unsized`, `dispatch_from_dyn`, `legacy_receiver`) on first use
    /// instead of eagerly importing its impls and `Self` types for every
    /// client crate. Must be called outside any active `types.mark()` rollback
    /// scope.
    pub(super) fn demand_lang_trait(
        &mut self,
        lang: super::traits::Lang,
        spelling: &str,
    ) -> Option<u32> {
        if let Some(def) = self.out.traits.lang_trait(lang) {
            return Some(def);
        }
        let bit = 1u64 << (lang as u8);
        if !self.k.no_core
            || self.k.imported.is_empty()
            || (self.out.decoding.lang_demanded & bit) != 0
        {
            return None;
        }
        self.out.decoding.lang_demanded |= bit;
        let def = self
            .k
            .imported
            .source_role(crate::metadata::LANG_ROLE, spelling)?;
        self.demand_trait(def);
        self.out.traits.lang_trait(lang)
    }

    /// The source core's operator trait `lang` of
    /// [`super::opcall::SOURCE_LANGS`], declared on first need where the
    /// crate writes no such operator, as [`Cx::demand_lang_trait`]'s are.
    pub(super) fn demand_operator_trait(&mut self, lang: usize) -> Option<u32> {
        if let Some(&def) = self.out.traits.source_defs.get(&(lang as u32)) {
            return Some(def);
        }
        if !self.k.no_core {
            return None;
        }
        let spelling = super::opcall::SOURCE_LANGS[lang];
        let role = (self.k.imported).source_role(crate::metadata::LANG_ROLE, spelling)?;
        self.out.traits.source_defs.insert(lang as u32, role);
        self.demand_trait(role);
        Some(role)
    }

    /// Declares and settles trait `def` of the source core, with its impls.
    fn demand_trait(&mut self, def: u32) {
        let from_impls = self.out.traits.impls.len();
        let from_fields = self.out.records.fields.len();
        self.out.decoding.named.insert(def, ());
        if self.declare_import(def).is_err() || self.settle_imports().is_err() {
            crate::metadata::refuse(crate::metadata::wire::Malformed(BAD_IMPORT));
        }
        let copies = [super::traits::Lang::Copy, super::traits::Lang::Clone]
            .map(|l| self.out.traits.lang_trait(l));
        let mut copied = false;
        for at in from_impls..self.out.traits.impls.len() {
            let td = self.out.traits.impls[at].tref.def;
            copied |= copies.contains(&Some(td));
            self.index_library_impl(at as u32);
        }
        if self.k.source_layout {
            let role = (self.k.imported).source_role(crate::metadata::LANG_ROLE, "drop");
            self.register_source_drops_of(role.unwrap_or(NONE), from_impls);
        }
        if copied {
            self.source_copy_impls();
        }
        if self.out.records.fields.len() > from_fields {
            self.settle_tails();
        }
        self.auto_frontiers = Default::default();
        self.proofs = Default::default();
    }

    /// Decodes the body of imported `def` that a constant evaluation
    /// stopped at while the crate is typed ([`Cx::demandable`]): one its
    /// path selects (an impl's member or constant), or one no name of the
    /// crate reaches. The impls its declarations state join the index.
    pub(super) fn demand_const_body(&mut self, def: u32) -> TResult<()> {
        let from = self.out.traits.impls.len();
        self.import_body(def)?;
        self.evaluable(self.out.imported_templates.len() - 1);
        self.settle_imports()?;
        use super::traits::Lang;
        let copies = [Lang::Copy, Lang::Clone].map(|lang| self.out.traits.lang_trait(lang));
        let mut copied = false;
        for at in from..self.out.traits.impls.len() {
            copied |= copies.contains(&Some(self.out.traits.impls[at].tref.def));
            self.index_library_impl(at as u32);
        }
        if copied {
            self.source_copy_impls();
        }
        Ok(())
    }

    /// Decodes imported `def`'s body template, once, into
    /// [`super::Typed::imported_templates`]; whether it has one.
    pub(super) fn import_body(&mut self, def: u32) -> TResult<bool> {
        if self.out.template_of.contains_key(&def) {
            return Ok(true);
        }
        let Some((c, crate::metadata::BodyRef::Template(at), _)) = self.body_of_import(def) else {
            return Ok(false);
        };
        self.declare_import(def)?;
        let bytes = (self.k.imported.artifact(c).template(at)).map_err(|_| bad_import())?;
        let mut r = crate::metadata::wire::Reader::new(&bytes, 0);
        let mut d = TemplateMap { cx: self, c };
        let mut template =
            crate::metadata::template::read(&mut r, def, &mut d).map_err(|_| bad_import())?;
        template.origin.0 = c;
        let at = self.out.imported_templates.len() as u32;
        self.out.template_of.insert(def, at);
        self.out.imported_templates.push(template);
        Ok(true)
    }
}

impl Decoding {
    /// Whether nothing waits to be stated.
    fn idle(&self) -> bool {
        self.members.is_empty()
            && self.callees.is_empty()
            && self.bodies.is_empty()
            && self.closure_templates.is_empty()
            && self.pending.is_empty()
            && self.outlives.is_empty()
            && self.bounds.is_empty()
            && self.defaults.is_empty()
            && self.ctors.is_empty()
            && self.objects.is_empty()
            && self.stated_traits.is_empty()
            && self.stated_heads.is_empty()
    }
}

/// A template's references in the client: crate `c`'s records.
pub(super) struct TemplateMap<'c, 'a> {
    pub(super) cx: &'c mut Cx<'a>,
    pub(super) c: u32,
}

impl TemplateMap<'_, '_> {
    /// The definition of crate `c`'s reference `(krate, ordinal)`, checked
    /// against the target's declarations.
    fn target(&self, krate: u32, ordinal: u32) -> crate::metadata::wire::WResult<u32> {
        let imported = &self.cx.k.imported;
        let artifact = imported.artifact(self.c);
        let bad = crate::metadata::wire::Malformed(BAD_IMPORT);
        let target = match krate {
            0 => self.c,
            k => *artifact.deps.get(k as usize - 1).ok_or(bad)?,
        };
        if ordinal >= imported.artifact(target).decl_count() {
            return Err(bad);
        }
        Ok(imported.def_of(target, ordinal))
    }
}

impl crate::metadata::template::Decode for TemplateMap<'_, '_> {
    fn ty(&mut self, index: u32) -> crate::metadata::wire::WResult<TyId> {
        self.cx
            .import_type(self.c, index)
            .map_err(|_| crate::metadata::wire::Malformed(BAD_IMPORT))
    }

    fn def(&mut self, krate: u32, ordinal: u32) -> crate::metadata::wire::WResult<u32> {
        self.target(krate, ordinal)
    }

    fn variant(
        &mut self,
        krate: u32,
        ordinal: u32,
        at: u32,
    ) -> crate::metadata::wire::WResult<u32> {
        let def = self.target(krate, ordinal)?;
        let bad = crate::metadata::wire::Malformed(BAD_IMPORT);
        if !matches!(
            self.cx.k.imported.kind(def),
            Some(DeclKind::Struct | DeclKind::Enum)
        ) {
            return Err(bad);
        }
        self.cx.reserve_nominal(def);
        let adt = self.cx.out.records.adts[self.cx.out.records.of_def[&def] as usize];
        if at >= adt.count {
            return Err(bad);
        }
        Ok(adt.first + at)
    }

    fn site_files(&self) -> u32 {
        self.cx.k.imported.artifact(self.c).site_files().len() as u32
    }

    fn text(&mut self, bytes: &[u8]) -> u32 {
        self.cx.out.patterns.push_text(bytes)
    }

    fn constant(&mut self, krate: u32, ordinal: u32) -> crate::metadata::wire::WResult<u32> {
        let def = self.target(krate, ordinal)?;
        if !matches!(self.cx.k.imported.decl(def), Some((_, Decl::Const { .. }))) {
            return Err(crate::metadata::wire::Malformed(BAD_IMPORT));
        }
        self.cx
            .declare_import(def)
            .map_err(|_| crate::metadata::wire::Malformed(BAD_IMPORT))?;
        Ok(def)
    }

    fn list(&mut self, items: &[TyId]) -> List {
        self.cx.out.types.intern_list(items)
    }

    fn asm(&mut self, record: crate::types::asm::AsmRecord) -> u32 {
        self.cx.out.asms.push(record);
        self.cx.out.asms.len() as u32 - 1
    }

    fn static_item(&mut self, krate: u32, ordinal: u32) -> crate::metadata::wire::WResult<u32> {
        let def = self.target(krate, ordinal)?;
        if !matches!(self.cx.k.imported.decl(def), Some((_, Decl::Static { .. }))) {
            return Err(crate::metadata::wire::Malformed(BAD_IMPORT));
        }
        self.cx
            .declare_import(def)
            .map_err(|_| crate::metadata::wire::Malformed(BAD_IMPORT))?;
        Ok(def)
    }

    fn const_param(&mut self, krate: u32, ordinal: u32) -> crate::metadata::wire::WResult<u32> {
        let def = self.target(krate, ordinal)?;
        match self
            .cx
            .out
            .param_terms
            .get(&def)
            .map(|&t| self.cx.out.types.kind(t))
        {
            Some(TyKind::ConstParam { .. }) => Ok(def),
            _ => Err(crate::metadata::wire::Malformed(BAD_IMPORT)),
        }
    }
}
