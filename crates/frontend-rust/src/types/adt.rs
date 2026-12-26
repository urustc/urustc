//! Nominal aggregates: struct and enum declarations.
//!
//! An identity is reserved for every sourced struct and enum before any
//! signature is elaborated, so a field may name a declaration that is not
//! complete yet (`next: *const Self`). Each declaration is completed at its
//! definition's position in the signature pass: representation and derive
//! hints, then its variants and their fields in source order, stored in
//! flat crate-wide arenas. Constructors (tuple and unit structs and
//! variants) get their item type at their own definitions. Discriminants
//! are evaluated once the bodies are checked ([`super::discr`]) and layouts
//! after that ([`super::layout`]), so no layout sees a partial declaration.

use super::elab::{Lower, Mode};
use super::features::Feature;
use super::ty::{self, TyId, TyKind, Types};
use super::{Cx, TResult, TypeError, UNSUPPORTED, repr};
use crate::attr::{AttrInput, AttrKind};
use crate::configuration::Platform;
use crate::lexer::{Punct, TokenKind};
use crate::literal::IntTy;
use crate::names::intern::Interner;
use crate::names::{DEF_OPEN, DefKind, FxMap, NONE, Ns, PUBLIC, node_key, walk};
use crate::short::Short;
use crate::syntax::{ItemKind, Kind, ListId, NodeId, Shape, Vis};
use crate::tree::NodeKind;

/// `derive(Clone)`.
pub const CLONE: u8 = 1;
/// `derive(Copy)`.
pub const COPY: u8 = 2;
/// `derive(PartialEq)`.
pub const PARTIAL_EQ: u8 = 4;
/// `derive(Eq)`.
pub const EQ: u8 = 8;
/// `derive(PartialOrd)` (beside [`super::generics::SIZED_BOUND`] in a
/// bound set).
pub const PARTIAL_ORD: u8 = 32;
/// `derive(Ord)`.
pub const ORD: u8 = 64;
/// The library comparison traits' bits.
pub const CMP_TRAITS: u8 = PARTIAL_EQ | EQ | PARTIAL_ORD | ORD;
/// Beside an aggregate's derives: they hold whatever its type arguments
/// (the library's `impl<'a, T> Clone for slice::Iter<'a, T>`).
pub const FREE_ARGS: u8 = 128;
/// The built-in trait bounds an impl's or a use's arguments must meet
/// structurally ([`Adts::implements`]): Copy, Clone and the comparison
/// traits.
pub const IMPL_BUILTINS: u8 = COPY | CLONE | CMP_TRAITS;

const EMPTY_REPR: &str = "empty enum cannot have an explicit representation";
const TRANSPARENT_ENUM: &str = "transparent enum requires exactly one variant";
const PACKED_CONFLICT: &str = "conflicting packed representation hints";
const PACKED_ALIGN: &str = "packed and align representations conflict";
const DUPLICATE_FIELD: &str = "duplicate aggregate field";
const DATA_DISCRIMINANT: &str =
    "explicit discriminants on data variants require an integer representation";
const COPY_CLONE: &str = "Copy requires a Clone implementation";
const COPY_FIELD: &str = "derived Copy requires every field to implement Copy";
const CLONE_FIELD: &str = "derived Clone requires every field to implement Clone";
const PACKED_CLONE: &str = "derived Clone on a packed struct requires Copy fields";
const EQ_ALONE: &str = "Eq requires a PartialEq implementation";
const PARTIAL_EQ_FIELD: &str = "derived PartialEq requires every field to implement PartialEq";
const PACKED_PARTIAL_EQ: &str = "derived PartialEq on a packed struct requires Copy fields";
const EQ_FIELD: &str = "derived Eq requires every field to implement Eq";
const DUPLICATE_DERIVE: &str = "conflicting derived trait implementations";
pub(super) const COURSE_DERIVE: &str = "a course crate derives only Copy, Clone, PartialEq and Eq";
const GENERIC: &str = "generic aggregates are outside the layout profile";
const TRANSPARENT_UNION: &str = "transparent union representation requires transparent_unions";
const EMPTY_UNION: &str = "union requires at least one field";
const UNION_CLONE: &str = "derived Clone for a union requires Copy";
const UNION_EQUALITY: &str = "equality traits cannot be derived for a union";
const UNION_FIELD: &str =
    "union fields require Copy, references, ManuallyDrop, or allowed tuples and arrays";

const PASS_INDIRECTLY: &str = "rustc_pass_indirectly_in_non_rustic_abis";

/// Representation hints, folded as rustc's `ReprOptions` folds them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Repr {
    pub c: bool,
    pub rust: bool,
    pub transparent: bool,
    /// `repr(simd)`: a vector of its one array field's lanes.
    pub simd: bool,
    /// `#[rustc_pass_indirectly_in_non_rustic_abis]`: a C function takes
    /// the address of a copy (x86-64's `va_list`, an array C decays).
    pub indirect: bool,
    /// The smallest packed alignment, or 0.
    pub packed: u32,
    /// The largest explicit minimum alignment, or 0.
    pub align: u32,
    /// The last integer hint (two are a `conflicting_repr_hints` lint).
    pub int: Option<IntTy>,
}

impl Repr {
    /// Whether the layout is the compiler's to choose, over an explicit
    /// alignment at most.
    pub fn is_default(&self) -> bool {
        !self.c && !self.transparent && !self.simd && self.packed == 0 && self.int.is_none()
    }
}

/// An item's folded `repr` attributes.
struct ReprAttrs {
    repr: Repr,
    /// Some `repr` attribute is written, even `repr()`.
    written: bool,
    /// Two packed hints disagree.
    packed_conflict: bool,
    /// A valid `#[rustc_simd_monomorphize_lane_limit]`.
    lane_limit: Option<u64>,
}

/// One struct or enum.
#[derive(Clone, Copy, Debug)]
pub struct Adt {
    pub ty: TyId,
    pub is_enum: bool,
    /// A union: one record variant whose fields share offset zero.
    pub is_union: bool,
    /// Variants `first..first + count`.
    pub first: u32,
    pub count: u32,
    pub repr: Repr,
    /// [`CLONE`] and [`COPY`].
    pub derives: u8,
    pub file: u32,
    /// The item syntax.
    pub node: u32,
    /// The module that declares it: the access of its private fields.
    pub module: u32,
    /// Whether values may be cast to integers ([`Adts::is_castable`]).
    pub castable: bool,
    /// `#[non_exhaustive]`: an enum other crates cannot match
    /// exhaustively, whose variant a pattern tests even when it is the
    /// only one.
    pub non_exhaustive: bool,
    /// The custom destructor: its `Drop::drop` method, or [`NONE`].
    pub drop: u32,
}

impl Adt {
    /// Whether this is another crate's `#[non_exhaustive]` enum, for code of
    /// `module`: it may get variants, so it is never empty, and only a
    /// pattern that takes any value completes a match of it.
    pub fn may_grow(&self, k: &crate::names::Crate, module: u32) -> bool {
        let krate = |module: u32| k.modules.get(module as usize).map(|m| m.krate);
        self.is_enum
            && self.non_exhaustive
            && (self.node == NONE || krate(self.module) != krate(module))
    }
}

/// One variant; a struct has exactly one.
#[derive(Clone, Copy, Debug)]
pub struct Variant {
    pub adt: u32,
    /// The value constructor definition, or [`NONE`] for a record.
    pub ctor: u32,
    pub shape: Shape,
    /// Fields `first..first + count`.
    pub first: u32,
    pub count: u32,
    /// The variant syntax (a struct's item).
    pub node: u32,
    /// The explicit discriminant expression, or [`NONE`].
    pub discr_node: u32,
    /// Another crate's `#[non_exhaustive]` struct or variant, which may get
    /// more fields: no literal makes one here, and a pattern of it ends in
    /// `..`.
    pub open: bool,
}

/// One field: 8 bytes; a record field's name is in [`Adts::field_named`].
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub ty: TyId,
    /// [`PUBLIC`] or the module the field is restricted to.
    pub access: u32,
}

/// The aggregate declarations of a crate.
pub struct Adts {
    pub adts: Vec<Adt>,
    pub variants: Vec<Variant>,
    pub fields: Vec<Field>,
    /// Per variant, its discriminant bits in the enum's discriminant type
    /// ([`super::discr`]); zero for a struct.
    pub discrs: Vec<u128>,
    /// A struct or enum definition's aggregate.
    pub of_def: FxMap<u32, u32>,
    /// The variant of a struct definition, a variant's type or value
    /// definition and a struct constructor.
    pub variant_of: FxMap<u32, u32>,
    names: Interner,
    /// `(variant, name)` to a record field.
    by_name: FxMap<u64, u32>,
    /// Record fields a procedural macro named with def-site spans: their
    /// expansion's context ([`super::Cx::hides_field`]).
    pub(super) def_site_fields: FxMap<u32, u32>,
    /// Each field's interned name, or [`NONE`] for a tuple field.
    pub(super) field_names: Vec<u32>,
    /// The built-in bounds of each bounded type parameter.
    pub param_bounds: FxMap<u32, u8>,
    /// A concrete instantiated aggregate type to its instance record
    /// ([`super::instances`]).
    pub inst_of: FxMap<TyId, u32>,
    /// `(definition, erased arguments)` to instance record.
    pub(super) inst_key: FxMap<(u32, super::ty::List), u32>,
    /// `(instance record, template record)` in record order.
    pub(super) template_of: Vec<(u32, u32)>,
    /// The types the instance passes have scanned.
    pub(super) scanned: usize,
    /// The types given instance records, in order: one laid out before
    /// its record existed is laid out again ([`super::layout::extend`]).
    pub recorded: Vec<TyId>,
    /// The bounds every type parameter is assumed to have: a derive's
    /// trait while its field obligations are checked (rustc's derive
    /// bounds each parameter by the derived trait).
    assumed: std::cell::Cell<u8>,
    /// Each trait or impl member's built-in bounds on its owner's type
    /// parameters from its own bounds and where-clauses (`fn get(&self)
    /// -> T where T: Copy`): assumed only in that member's body, not by
    /// its siblings.
    pub member_bounds: FxMap<u32, Vec<(u32, u8)>>,
    /// The member whose body is being checked when it has
    /// [`Adts::member_bounds`], else [`NONE`].
    body: std::cell::Cell<u32>,
    /// The function whose signature or body is being checked, [`NONE`]
    /// where no function's own clauses hold, and none where the checks
    /// do not say: a member's composite assumptions then hold too
    /// ([`super::assume::Assumption::member`]).
    pub(super) member: std::cell::Cell<Option<u32>>,
    /// The members with composite assumptions of their own.
    pub(super) scoped_members: FxMap<u32, ()>,
    /// Per template record with a generic Drop impl, the impl's argument
    /// order: per impl parameter, the target ordinal it names.
    pub drop_args: FxMap<u32, Vec<u32>>,
    /// Per record whose Drop impl marks type parameters `#[may_dangle]`,
    /// their target ordinals: its destruction does not require those
    /// arguments' regions.
    pub blind: FxMap<u32, Box<[u32]>>,
    /// Per struct record with a `#[rustc_simd_monomorphize_lane_limit]`,
    /// its instances' largest lane count.
    pub lane_limits: FxMap<u32, u64>,
    /// Built-in trait assumptions of composite subjects, by their erased
    /// subject's structural key ([`super::assume::erased_key`]).
    pub assumptions: FxMap<u64, Vec<super::assume::Assumption>>,
    /// The largest structural size (nodes [`super::assume::erased_key`]
    /// visits) of an assumption's subject: a larger type matches none,
    /// so a key walk stops there.
    pub assumption_nodes: u32,
    /// The roots of the assumptions' subjects, a bit each
    /// ([`super::assume::root_bit`]): a type with another root matches
    /// none.
    pub assumption_roots: u64,
    /// An associated type declaration's built-in result bounds
    /// ([`COPY`], [`CLONE`], `SIZED_BOUND`): what its rigid projections
    /// implement.
    pub assoc_bits: FxMap<u32, u8>,
    /// An associated type declaration's built-in capabilities implied
    /// through the supertraits of its user-trait result bounds (`type
    /// Int: Int` with `trait Int: Copy`): its rigid projections also
    /// implement these, though an impl's definition is checked against
    /// the trait bound itself.
    pub assoc_supers: FxMap<u32, u8>,
    /// Each opaque declaration's built-in Copy/Clone bits.
    pub opaque_bits: Vec<u8>,
    /// Per function, its composite subjects' built-in trait bounds.
    pub fn_bounds: FxMap<u32, Vec<(TyId, u8)>>,
    /// Per function, its quantified built-in where-clauses' subjects
    /// (canonical: the binder's regions `bound(0, _)`) and bounds, owed
    /// at its uses for any region.
    pub quantified_bounds: FxMap<u32, Vec<(TyId, u8)>>,
    /// The impls whose composite built-in where-clauses are recorded
    /// ([`super::Cx::impl_assumptions`]: when an early evaluation
    /// readies the impl, else with the functions' bounds).
    pub impl_wheres_done: FxMap<u32, ()>,
    /// Per aggregate (record index) a source core's `Copy`/`Clone` impls
    /// cover, the type argument positions that owe the built-in bits in
    /// turn (bit `i` for argument `i`), when not all do
    /// ([`Adts::owed_args`]; [`super::Cx::source_copy_impls`]).
    pub owed_masks: FxMap<u32, u64>,
    /// Per aggregate (record index) whose source `Copy`/`Clone` impls are
    /// not each over its own distinct parameters (alloc's `impl<T: Clone,
    /// A> Clone for Box<[T], A>`, `impl<'a, K, V, T> Copy for
    /// NodeRef<Immut<'a>, K, V, T>`), every such impl as a template
    /// ([`Adts::template_owes`]): a position mask cannot state them.
    pub builtin_templates: FxMap<u32, Vec<BuiltinTemplate>>,
    /// How many impls were examined for a source `Copy` under other
    /// conditions than built-in bounds, the aggregates such an impl
    /// covers, and whether each application a body has meets them
    /// ([`super::copycond`]).
    pub copy_impls: usize,
    pub copy_classified: usize,
    pub copy_bounds_synced: bool,
    pub conditional_copies: FxMap<u32, ()>,
    pub conditional_clones: FxMap<u32, ()>,
    pub copy_verdicts: FxMap<TyId, bool>,
    /// The aggregates whose `Copy` impl holds under conditions on their
    /// lifetimes only ([`super::Typed::copy_needs`]).
    pub lifetime_copies: FxMap<u32, ()>,
    /// The body value types known to hold no such aggregate, a bit each,
    /// while `conditional_copies` and `lifetime_copies` stay as they were.
    pub copy_free: Vec<u64>,
    /// Sealed conditional-impl classification once trait impls are indexed,
    /// keyed by impl index ([`super::Typed::settled_member`]).
    pub(super) conditional_impls: FxMap<u32, bool>,
    /// Per struct definition queried, its unsizable tail parameter
    /// ([`Adts::tail_param`]).
    tails: std::cell::RefCell<FxMap<u32, Option<u32>>>,
    /// Per struct definition queried, how it unsizes
    /// ([`Adts::unsizing`]).
    pub(super) unsizings: std::cell::RefCell<FxMap<u32, Option<super::unsize::Unsizing>>>,
    /// Per struct definition queried, whether its fields reach an
    /// explicitly aligned struct ([`Adts::reaches_aligned`]).
    aligned_inside: std::cell::RefCell<FxMap<u32, bool>>,
    /// The `ManuallyDrop` struct, which never destroys its value: the
    /// library's, or a source core's `#[lang = "manually_drop"]` one
    /// ([`crate::names::Crate::manually_drop_def`]), else [`NONE`].
    pub manually_drop: u32,
    /// A source core's `#[lang = "unsafe_cell"]` struct, whose values
    /// are interior-mutable storage (a static of core's atomics is
    /// writable), else [`NONE`].
    pub unsafe_cell: u32,
    /// A source core's `#[lang = "phantom_data"]` struct, which stands
    /// for a value of its argument in an auto trait's proof (rustc's
    /// `constituent_types`: `Vec<Rc<u8>>` is not `Send` through its
    /// `Unique`'s), else [`NONE`].
    pub phantom_data: u32,
    /// A source core's `#[lang = "dyn_metadata"]` struct, the metadata
    /// of a pointer to an object ([`super::pointee`]), else [`NONE`].
    pub dyn_metadata: u32,
}

impl Adts {
    /// Whether aggregate `def`'s type argument `at` owes the built-in
    /// bits the aggregate has ([`Adt::derives`]): none under
    /// [`FREE_ARGS`], those a source impl bounds ([`Adts::owed_masks`]:
    /// core's `impl<T, P> Clone for Split<'_, T, P> where P: Clone`),
    /// else every one (a derive's rule).
    /// The arguments aggregate `ty` (record `adt`) owes for built-in
    /// bits `flag` through each of its impl templates whose header
    /// matches it, each with the bits its parameter is bounded by
    /// ([`Adts::builtin_templates`]): one whose arguments meet them gives
    /// the bits (`Box<[T], A>` through `Box<[T], A>`'s impl, not through
    /// `Box<T, A>`'s, whose `[T]` is no `Clone`).
    pub fn template_owes(
        &self,
        types: &Types,
        adt: u32,
        ty: TyId,
        flag: u8,
    ) -> Vec<Vec<(TyId, u8)>> {
        let mut out = Vec::new();
        for t in self
            .builtin_templates
            .get(&adt)
            .map_or(&[][..], Vec::as_slice)
        {
            if t.flag & flag != flag {
                continue;
            }
            let mut binds: Short<(u32, TyId), 8> = Short::new((0, 0));
            if match_template(types, t.subject, ty, &mut binds) {
                out.push(
                    binds
                        .iter()
                        .filter_map(|&(def, arg)| {
                            t.needs
                                .iter()
                                .find(|n| n.0 == def && n.1 != 0)
                                .map(|n| (arg, n.1))
                        })
                        .collect(),
                );
            }
        }
        out
    }

    /// Streams template matching for aggregate `ty` (record `adt`) without
    /// allocating nested vectors. With `exact_only`, only templates whose
    /// parameter bits completely capture the impl's requirements are
    /// accepted; composite/conditional impls are left to the full prover.
    pub(super) fn any_template_holds(
        &self,
        types: &Types,
        adt: u32,
        ty: TyId,
        flag: u8,
        exact_only: bool,
        mut check: impl FnMut(TyId, u8) -> bool,
    ) -> bool {
        let Some(list) = self.builtin_templates.get(&adt) else {
            return false;
        };
        for t in list {
            if t.flag & flag != flag || (exact_only && !t.exact) {
                continue;
            }
            let mut binds: Short<(u32, TyId), 8> = Short::new((0, 0));
            if match_template(types, t.subject, ty, &mut binds)
                && binds.iter().all(|&(def, arg)| {
                    t.needs
                        .iter()
                        .find(|n| n.0 == def)
                        .is_none_or(|&(_, need)| need == 0 || check(arg, need))
                })
            {
                return true;
            }
        }
        false
    }

    /// Whether `ty` mentions an aggregate whose `Copy`/`Clone` impl for
    /// `flag` cannot be decided by static parameter bits alone (conditional,
    /// lifetime-constrained, or non-exact template).
    pub(super) fn has_inexact_copy_clone(&self, types: &Types, ty: TyId, flag: u8) -> bool {
        let mut stack: Short<TyId, 8> = Short::of(&[ty], ty);
        while let Some(t) = stack.pop() {
            match types.kind(t) {
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::Tuple(list) => stack.extend(types.list(list).iter().copied()),
                TyKind::Adt { def, targs, .. } => {
                    if flag & COPY != 0
                        && (self.conditional_copies.contains_key(&def)
                            || self.lifetime_copies.contains_key(&def))
                    {
                        return true;
                    }
                    if flag & CLONE != 0 && self.conditional_clones.contains_key(&def) {
                        return true;
                    }
                    if let Some(&adt) = self.of_def.get(&def)
                        && let Some(list) = self.builtin_templates.get(&adt)
                        && list.iter().any(|tpl| tpl.flag & flag != 0 && !tpl.exact)
                    {
                        return true;
                    }
                    stack.extend(types.list(targs).iter().copied());
                }
                _ => {}
            }
        }
        false
    }

    pub fn owed_args(&self, def: u32, at: usize) -> bool {
        let Some(&adt) = self.of_def.get(&def) else {
            return true;
        };
        if self.adts[adt as usize].derives & FREE_ARGS != 0 {
            return false;
        }
        match self.owed_masks.get(&adt) {
            Some(&mask) if at < 64 => mask >> at & 1 != 0,
            _ => true,
        }
    }

    pub fn new(k: &crate::names::Crate) -> Adts {
        Adts {
            manually_drop: k.manually_drop_def(),
            unsafe_cell: k.lang_struct("unsafe_cell").unwrap_or(NONE),
            phantom_data: k.lang_struct("phantom_data").unwrap_or(NONE),
            dyn_metadata: k.lang_struct("dyn_metadata").unwrap_or(NONE),
            adts: Vec::new(),
            variants: Vec::new(),
            fields: Vec::new(),
            discrs: Vec::new(),
            of_def: FxMap::default(),
            variant_of: FxMap::default(),
            names: Interner::new(),
            by_name: FxMap::default(),
            def_site_fields: FxMap::default(),
            field_names: Vec::new(),
            param_bounds: FxMap::default(),
            inst_of: FxMap::default(),
            inst_key: FxMap::default(),
            template_of: Vec::new(),
            scanned: 0,
            recorded: Vec::new(),
            assumed: std::cell::Cell::new(0),
            member_bounds: FxMap::default(),
            body: std::cell::Cell::new(NONE),
            member: std::cell::Cell::new(None),
            scoped_members: FxMap::default(),
            drop_args: FxMap::default(),
            blind: FxMap::default(),
            lane_limits: FxMap::default(),
            assumptions: FxMap::default(),
            assumption_nodes: 0,
            assumption_roots: 0,
            assoc_bits: FxMap::default(),
            assoc_supers: FxMap::default(),
            opaque_bits: Vec::new(),
            fn_bounds: FxMap::default(),
            quantified_bounds: FxMap::default(),
            impl_wheres_done: FxMap::default(),
            owed_masks: FxMap::default(),
            builtin_templates: FxMap::default(),
            conditional_copies: FxMap::default(),
            conditional_clones: FxMap::default(),
            copy_verdicts: FxMap::default(),
            lifetime_copies: FxMap::default(),
            copy_free: Vec::new(),
            copy_impls: 0,
            copy_classified: 0,
            copy_bounds_synced: false,
            conditional_impls: FxMap::default(),
            tails: Default::default(),
            unsizings: Default::default(),
            aligned_inside: Default::default(),
        }
    }

    /// Whether struct `def`'s fields reach a `repr(align)` struct through
    /// fields whose declared type is a struct, followed at their
    /// definitions (rustc's `check_packed_inner`, E0588: array, tuple,
    /// enum, reference and parameter fields are not followed, so `[A;
    /// 2]` or `W<A>` inside a packed struct is permitted, while `A4 {
    /// t: [u8] }` reaches its alignment whatever its size). Memoized per
    /// definition; an iterative post-order, a by-value cycle (rejected
    /// by layouts) contributing nothing.
    pub fn reaches_aligned(&self, types: &Types, def: u32) -> bool {
        if let Some(&known) = self.aligned_inside.borrow().get(&def) {
            return known;
        }
        let structs = |d: u32| -> Vec<u32> {
            let Some(&adt) = self.of_def.get(&d) else {
                return Vec::new();
            };
            let a = self.adts[adt as usize];
            if a.is_enum {
                return Vec::new();
            }
            (self.variant_fields(a.first).iter())
                .filter_map(|f| match types.kind(f.ty) {
                    TyKind::Adt { def: inner, .. } => {
                        let &at = self.of_def.get(&inner)?;
                        (!self.adts[at as usize].is_enum).then_some(inner)
                    }
                    _ => None,
                })
                .collect()
        };
        // `(definition, its struct fields, next field, reached)`.
        let mut stack: Vec<(u32, Vec<u32>, usize, bool)> = vec![(def, structs(def), 0, false)];
        let mut open: FxMap<u32, ()> = FxMap::default();
        open.insert(def, ());
        while let Some(top) = stack.last_mut() {
            if let Some(&inner) = top.1.get(top.2) {
                top.2 += 1;
                let aligned = self.adts[self.of_def[&inner] as usize].repr.align != 0;
                let known = self.aligned_inside.borrow().get(&inner).copied();
                match known {
                    _ if aligned => top.3 = true,
                    Some(reached) => top.3 |= reached,
                    None if open.insert(inner, ()).is_none() => {
                        stack.push((inner, structs(inner), 0, false))
                    }
                    None => {}
                }
                continue;
            }
            let (d, _, _, reached) = stack.pop().expect("an open definition");
            self.aligned_inside.borrow_mut().insert(d, reached);
            if let Some(parent) = stack.last_mut() {
                parent.3 |= reached;
            }
        }
        self.aligned_inside
            .borrow()
            .get(&def)
            .copied()
            .unwrap_or(false)
    }

    /// A record field's name (absolute field index).
    pub fn field_name(&self, field: u32) -> Option<&str> {
        match self.field_names.get(field as usize) {
            Some(&name) if name != NONE => Some(self.names.get(crate::names::intern::NameId(name))),
            _ => None,
        }
    }

    /// The aggregate a canonical type names.
    pub fn of_ty(&self, types: &Types, ty: TyId) -> Option<u32> {
        match types.kind(ty) {
            TyKind::Adt { targs, .. }
                if targs != ty::List::EMPTY && self.inst_of.contains_key(&ty) =>
            {
                self.inst_of.get(&ty).copied()
            }
            TyKind::Adt { def, .. } => self.of_def.get(&def).copied(),
            _ => None,
        }
    }

    /// Whether `ty` is an instance without its record yet: its layout is
    /// its template's until one is created.
    pub fn awaits_record(&self, types: &Types, ty: TyId) -> bool {
        matches!(types.kind(ty), TyKind::Adt { targs, .. } if targs != ty::List::EMPTY)
            && !types.has_params(ty)
            && !self.inst_of.contains_key(&ty)
    }

    /// The type-argument position of struct `def`'s unsizable tail
    /// (rustc's struct `Unsize`, `factory-slice-context`): the `?Sized`
    /// parameter its last field is ([`Types::tail_param`]) when no other
    /// field names it, so `S<.., [T; N], ..>` unsizes to `S<.., [T], ..>`.
    /// Memoized per definition: a coercion queries it at each same-struct
    /// reborrow.
    pub fn tail_param(&self, types: &Types, def: u32) -> Option<u32> {
        if let Some(&known) = self.tails.borrow().get(&def) {
            return known;
        }
        // A cycle of tails (an infinitely sized struct its owner rejects)
        // does not unsize.
        self.tails.borrow_mut().insert(def, None);
        let found = self.find_tail_param(types, def);
        self.tails.borrow_mut().insert(def, found);
        found
    }

    /// The last field reaches the tail parameter through structs that
    /// unsize by theirs, and passes no tuple: stable Rust has no tuple
    /// unsizing, so `struct W<T: ?Sized> { a: u8, t: (u8, T) }` takes
    /// its sizedness from `T` ([`Types::tail_param`]) but never unsizes.
    fn find_tail_param(&self, types: &Types, def: u32) -> Option<u32> {
        let index = types.tail_param(def)?;
        let a = self.adts[*self.of_def.get(&def)? as usize];
        let (last, rest) = self.variant_fields(a.first).split_last()?;
        let mut t = last.ty;
        loop {
            match types.kind(t) {
                TyKind::Param { index: at, .. } if at == index => break,
                TyKind::Adt {
                    def: inner, targs, ..
                } => {
                    let at = self.tail_param(types, inner)?;
                    t = *types.list(targs).get(at as usize)?;
                }
                _ => return None,
            }
        }
        let named = rest.iter().any(|f| mentions_param(types, f.ty, index));
        (!named).then_some(index)
    }

    /// The declaration record of an aggregate type, never an instance's:
    /// the numbering of type checking's field and variant facts.
    pub fn template_of_ty(&self, types: &Types, ty: TyId) -> Option<u32> {
        match types.kind(ty) {
            TyKind::Adt { def, .. } => self.of_def.get(&def).copied(),
            _ => None,
        }
    }

    /// Variant `variant`'s index among its enum's variants.
    pub fn variant_index(&self, variant: u32) -> u32 {
        variant - self.adts[self.variants[variant as usize].adt as usize].first
    }

    pub fn variant_fields(&self, variant: u32) -> &[Field] {
        let v = &self.variants[variant as usize];
        &self.fields[v.first as usize..(v.first + v.count) as usize]
    }

    /// Appends record field `name` of a declared library aggregate's
    /// `variant` (after its earlier ones).
    pub(super) fn push_named_field(&mut self, variant: u32, name: &str, field: Field) {
        let name = self.names.intern_ident(name).0;
        let at = self.fields.len() as u32;
        self.by_name
            .insert(u64::from(variant) << 32 | u64::from(name), at);
        self.fields.push(field);
        self.field_names.push(name);
        let v = &mut self.variants[variant as usize];
        if v.count == 0 {
            v.first = at;
        }
        v.count += 1;
    }

    /// The record field of `variant` spelled `text`, as an absolute field
    /// index.
    pub fn field_named(&mut self, variant: u32, text: &str) -> Option<u32> {
        let name = self.names.intern_ident(text).0;
        self.by_name
            .get(&(u64::from(variant) << 32 | u64::from(name)))
            .copied()
    }

    /// The type of an enum's discriminants: its integer representation or
    /// `isize`.
    pub fn discr_ty(&self, adt: u32) -> IntTy {
        self.adts[adt as usize].repr.int.unwrap_or(IntTy::Isize)
    }

    /// The range enum `adt`'s discriminants lie in; `None` past `i128`.
    pub fn discr_range(&self, adt: u32, on: Platform) -> Option<(i128, i128)> {
        let a = &self.adts[adt as usize];
        let int = self.discr_ty(adt);
        let mut range: Option<(i128, i128)> = None;
        for v in a.first..a.first + a.count {
            let d = super::compactlayout::discriminant(self.discrs[v as usize], int, on)?;
            range = Some(range.map_or((d, d), |(lo, hi)| (lo.min(d), hi.max(d))));
        }
        range
    }

    /// The source enums' explicit discriminants as bodies: each is an
    /// anonymous constant of its enum's discriminant type, typed by
    /// [`super::body::check_discriminants`].
    pub fn discriminant_bodies(&self, types: &Types) -> Vec<super::anon::AnonBody> {
        let mut out = Vec::new();
        for (at, a) in self.adts.iter().enumerate() {
            if !a.is_enum || a.file == NONE {
                continue;
            }
            let TyKind::Adt { def, .. } = types.kind(a.ty) else {
                continue;
            };
            if self.of_def.get(&def) != Some(&(at as u32)) {
                continue;
            }
            let ty = ty::int_ty(self.discr_ty(at as u32));
            for v in &self.variants[a.first as usize..(a.first + a.count) as usize] {
                if v.discr_node != NONE {
                    let (file, node) = (a.file, v.discr_node);
                    out.push(super::anon::AnonBody {
                        def,
                        file,
                        node,
                        ty,
                    });
                }
            }
        }
        out
    }

    /// Whether the enum's values may be cast to integers: no variant has
    /// fields and no non-unit variant has an explicit discriminant
    /// (rustc's `is_payloadfree`).
    /// Decided once per declaration ([`Adt::castable`]).
    pub fn is_castable(&self, adt: u32) -> bool {
        self.adts[adt as usize].castable
    }

    pub(super) fn payload_free(&self, adt: u32) -> bool {
        let a = &self.adts[adt as usize];
        a.is_enum
            && (a.first..a.first + a.count).all(|v| {
                let v = &self.variants[v as usize];
                v.count == 0 && (v.shape == Shape::Unit || v.discr_node == NONE)
            })
    }

    /// Whether a body found aggregate application `ty` not to meet its
    /// `Copy` impl's conditions ([`super::copycond`]).
    pub fn denies_copy(&self, ty: TyId) -> bool {
        !self.copy_verdicts.is_empty() && self.copy_verdicts.get(&ty) == Some(&false)
    }

    /// Whether values of `ty` are Copy: scalars, shared references, raw and
    /// function pointers, items, and tuples, arrays and aggregates of Copy
    /// values (an aggregate by its `derive(Copy)`).
    pub fn is_copy(&self, types: &Types, ty: TyId) -> bool {
        self.implements(types, ty, COPY)
    }

    /// What a rigid projection of associated type declaration `def`
    /// implements: its built-in result bounds and those implied by its
    /// user-trait result bounds' supertraits.
    pub fn projection_bits(&self, def: u32) -> u8 {
        self.assoc_bits.get(&def).copied().unwrap_or(0)
            | self.assoc_supers.get(&def).copied().unwrap_or(0)
    }

    /// The built-in [`CLONE`] and [`COPY`] bounds declared on a type
    /// parameter.
    pub fn param_bound(&self, def: u32) -> u8 {
        let mut bound = self.param_bounds.get(&def).copied().unwrap_or(0) | self.assumed.get();
        let body = self.body.get();
        if body != NONE
            && let Some(extra) = self.member_bounds.get(&body)
        {
            for &(pdef, flag) in extra {
                if pdef == def {
                    bound |= flag;
                }
            }
        }
        bound
    }

    /// Enters the body of `def` ([`NONE`]: no body) for the bounds it
    /// assumes.
    pub fn enter_body(&self, def: u32) {
        let bounded = def != NONE
            && (self.member_bounds.contains_key(&def) || self.scoped_members.contains_key(&def));
        self.body.set(if bounded { def } else { NONE });
        self.member.set((def != NONE).then_some(def));
    }

    /// Enters the body of `def` for one question asked while another may
    /// be entered: what [`Adts::reenter`] goes back to.
    pub fn enter_within(&self, def: u32) -> (u32, Option<u32>) {
        let outer = (self.body.get(), self.member.get());
        self.enter_body(def);
        outer
    }

    /// [`Adts::enter_shared`] for one question asked while a body may be
    /// entered.
    pub fn enter_within_shared(&self) -> (u32, Option<u32>) {
        let outer = (self.body.get(), self.member.get());
        self.enter_shared();
        outer
    }

    /// Goes back to the body `outer` entered before
    /// [`Adts::enter_within`].
    pub fn reenter(&self, outer: (u32, Option<u32>)) {
        self.body.set(outer.0);
        self.member.set(outer.1);
    }

    /// Enters facts shared by every body, which no member's own clauses
    /// decide; [`Adts::enter_body`] leaves them.
    pub fn enter_shared(&self) {
        self.body.set(NONE);
        self.member.set(Some(NONE));
    }

    /// Whether the entered body assumes member bounds.
    pub fn in_bounded_body(&self) -> bool {
        self.body.get() != NONE
    }

    /// Whether `ty` implements `PartialEq` (with `eq`, `Eq`): scalars and
    /// text (no float is `Eq`), pointers, and tuples, arrays, slices and
    /// references of such types, and aggregates deriving it.
    pub fn is_equality(&self, types: &Types, ty: TyId, eq: bool) -> bool {
        let flag = if eq { EQ } else { PARTIAL_EQ };
        let mut stack = vec![ty];
        while let Some(ty) = stack.pop() {
            match types.kind(ty) {
                TyKind::Never | TyKind::Pointer { .. } | TyKind::Function { .. } => {}
                // A pattern type implements no comparison.
                TyKind::FnItem { .. }
                | TyKind::Opaque { .. }
                | TyKind::Closure { .. }
                | TyKind::Dynamic { .. }
                | TyKind::Pattern { .. }
                | TyKind::Foreign { .. } => return false,
                TyKind::Prim(_) => {
                    if eq && ty::as_float(ty).is_some() {
                        return false;
                    }
                }
                TyKind::Reference { referent, .. } => stack.push(referent),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    stack.push(elem)
                }
                TyKind::Tuple(list) => stack.extend_from_slice(types.list(list)),
                TyKind::Adt { def, targs, .. } => {
                    let derived = self
                        .of_def
                        .get(&def)
                        .is_some_and(|&a| self.adts[a as usize].derives & flag != 0);
                    if !derived {
                        return false;
                    }
                    stack.extend_from_slice(types.list(targs));
                }
                TyKind::Param { def, .. } => {
                    if self.param_bound(def) & flag == 0 {
                        return false;
                    }
                }
                TyKind::ConstParam { .. } | TyKind::ConstValue { .. } => {}
                // A rigid projection meets no builtin bound without an
                // assumption (the associated bounds).
                TyKind::Projection { .. } => return false,
            }
        }
        true
    }

    /// Whether values of `ty` are Clone; Copy values are.
    fn is_clone(&self, types: &Types, ty: TyId) -> bool {
        let mut stack = vec![ty];
        while let Some(ty) = stack.pop() {
            match types.kind(ty) {
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
                TyKind::Tuple(list) => stack.extend_from_slice(types.list(list)),
                TyKind::Adt { def, targs, .. } => {
                    let derives = self
                        .of_def
                        .get(&def)
                        .map_or(0, |&a| self.adts[a as usize].derives);
                    if derives & CLONE == 0 {
                        return false;
                    }
                    let owed = types
                        .list(targs)
                        .iter()
                        .enumerate()
                        .filter(|&(at, _)| self.owed_args(def, at));
                    stack.extend(owed.map(|(_, &t)| t));
                }
                TyKind::Param { def, .. } if self.param_bound(def) & (CLONE | COPY) != 0 => {}
                _ => {
                    if !self.is_copy(types, ty) {
                        return false;
                    }
                }
            }
        }
        true
    }
}

/// How many aggregates a const parameter type's reservation may chain
/// through ([`Cx::reserve_params`]).
const RESERVE_DEPTH: u32 = 64;

impl Cx<'_> {
    /// A `no_core` crate's `impl Copy` of aggregate (rustc's E0204
    /// `visit_implementation_of_copy`, after the impl's own predicates
    /// and supertrait): each field of each variant, under the impl's
    /// arguments, bounds and assumptions, implements the actual `Copy`
    /// ([`super::adt::Adts::source_copy`]: a primitive, shared reference
    /// or raw pointer through its source impl). The error is at the
    /// impl, as the reference's (the reference also rejects arrays,
    /// which rustc's builtin rule makes `Copy` over a `Copy` element).
    pub(super) fn check_source_copy(
        &mut self,
        at: u32,
        covered: &super::assume::SourceCopy,
    ) -> TResult<()> {
        const FIELDS: &str =
            "source Copy implementation requires every field to implement actual Copy";
        let traits = &self.out.traits;
        let copy = covered.copy;
        let imp = &traits.impls[at as usize];
        if imp.tref.def != copy || traits.negatives(copy, None).any(|n| n == at) {
            return Ok(());
        }
        let owner = imp.self_def;
        let types = &self.out.types;
        let Some(&subject) = types.list(imp.tref.targs).first() else {
            return Ok(());
        };
        let TyKind::Adt { def, args, targs } = types.kind(subject) else {
            return Ok(());
        };
        let Some(&a) = self.out.records.of_def.get(&def) else {
            return Ok(());
        };
        let a = self.out.records.adts[a as usize];
        let regions: Vec<ty::Region> = types
            .list(args)
            .iter()
            .map(|&raw| ty::Region::from_raw(raw))
            .collect();
        let targs: Vec<TyId> = types.list(targs).to_vec();
        let fields: Vec<TyId> = (a.first..a.first + a.count)
            .flat_map(|v| self.out.records.variant_fields(v).iter().map(|f| f.ty))
            .collect();
        let mut env: Option<Vec<super::traits::TraitRef>> = None;
        let (file, node, _) = self.item_of(owner);
        for field in fields {
            let field = self.out.types.subst(
                field,
                ty::Subst {
                    regions: Some(&regions),
                    types: &targs,
                },
            );
            // A projection field is checked at its normal form, as rustc
            // normalizes the instantiated field (std's `BorrowedFd`: `fd:
            // NotAllOnes<RawFd>`, `<i32 as NotAllOnesHelper>::Type`).
            let fast_field = self.normalize_assuming(field, &[]);
            if self
                .out
                .records
                .source_copy(&self.out.types, fast_field, covered)
            {
                continue;
            }
            if !self.semantics {
                let env = env.get_or_insert_with(|| self.assumptions(owner));
                if self.prove_source_copy_field(env, copy, subject, field, file, node)? {
                    continue;
                }
            }
            return Err(self.error(file, node, FIELDS));
        }
        Ok(())
    }

    /// What a `no_core` crate's `Copy` impls cover beside aggregates
    /// ([`Cx::check_source_copy`]), once; `None` without its `Copy`.
    pub(super) fn source_copy_cover(&self) -> Option<super::assume::SourceCopy> {
        let traits = &self.out.traits;
        let copy = traits
            .lang_trait(super::traits::Lang::Copy)
            .filter(|_| self.k.no_core)?;
        let types = &self.out.types;
        let mut covered = super::assume::SourceCopy {
            copy,
            ..Default::default()
        };
        for i in traits.impls.iter().filter(|i| i.tref.def == copy) {
            let Some(&t) = types.list(i.tref.targs).first() else {
                continue;
            };
            match types.kind(t) {
                TyKind::Prim(_) => covered.prims.push(t),
                TyKind::Reference { mutable: false, .. } => covered.shared = true,
                TyKind::Pointer { mutable, .. } => covered.pointers[usize::from(mutable)] = true,
                _ => {}
            }
        }
        Some(covered)
    }

    /// A source core's `impl Copy` and `impl Clone` of an aggregate give it
    /// the built-in bits a derive would (`const-trait-transport`: `impl
    /// Copy for Fixed {}` copies `Fixed`), for its type arguments that meet
    /// them in turn, or whatever its type arguments when no such impl
    /// bounds its parameters by them ([`FREE_ARGS`]: `impl<T: PointeeSized>
    /// Copy for NonNull<T>`). Only the positions of parameters an impl
    /// bounds by them owe them ([`Adts::owed_masks`]: core's `impl<T, P>
    /// Clone for Split<'_, T, P> where P: Clone + FnMut(&T) -> bool` clones
    /// `Split<'_, T, P>` for any `T`, as the reference); its other
    /// where-clauses are its selection's ([`Body::select_goal`]).
    pub fn source_copy_impls(&mut self) {
        let len = self.out.traits.impls.len();
        self.apply_copy_impls(0..len);
        self.out.records.copy_classified = self.out.records.copy_classified.max(len);
    }

    /// Incremental [`Self::source_copy_impls`] for `Copy`/`Clone` impls newly
    /// added at `from..` after `traits.all_indexed` (when `by_head` already
    /// holds all earlier impls of each affected aggregate).
    pub(super) fn source_copy_impls_from(&mut self, from: usize) {
        if from == 0 || !self.out.traits.all_indexed {
            return self.source_copy_impls();
        }
        use super::traits::Lang;
        let len = self.out.traits.impls.len();
        let traits = &self.out.traits;
        let langs = [Lang::Copy, Lang::Clone].map(|lang| traits.lang_trait(lang));
        let mut of: Vec<u32> = Vec::new();
        for i in &traits.impls[from..] {
            if !langs.contains(&Some(i.tref.def)) {
                continue;
            }
            let subject = self.out.types.list(i.tref.targs).first();
            let key = subject.and_then(|&t| super::traits::head_key(&self.out.types, t));
            let Some(key) = key else { continue };
            for lang in langs.into_iter().flatten() {
                of.extend_from_slice(traits.by_head.get(&(lang, key)).map_or(&[], |v| v));
            }
        }
        of.sort_unstable();
        of.dedup();
        self.apply_copy_impls(of.into_iter().map(|at| at as usize));
        self.out.records.copy_classified = self.out.records.copy_classified.max(len);
    }

    /// [`Self::source_copy_impls`] once typing is over, when the impls
    /// from `from` on were stated and indexed since: it derives the bits
    /// of the aggregates those impls are of, each from all its impls. The
    /// first time all are derived again: typing recorded the crate's own
    /// composite where-clauses after it derived them.
    pub(super) fn late_copy_impls(&mut self, from: usize) {
        use super::traits::Lang;
        if !std::mem::replace(&mut self.out.decoding.copies_closed, true) {
            return self.source_copy_impls();
        }
        let traits = &self.out.traits;
        let langs = [Lang::Copy, Lang::Clone].map(|lang| traits.lang_trait(lang));
        let mut of: Vec<u32> = Vec::new();
        for i in &traits.impls[from..] {
            if !langs.contains(&Some(i.tref.def)) {
                continue;
            }
            let subject = self.out.types.list(i.tref.targs).first();
            let key = subject.and_then(|&t| super::traits::head_key(&self.out.types, t));
            let Some(key) = key else { continue };
            for lang in langs.into_iter().flatten() {
                of.extend_from_slice(traits.by_head.get(&(lang, key)).map_or(&[], |v| v));
            }
        }
        of.sort_unstable();
        of.dedup();
        self.apply_copy_impls(of.into_iter().map(|at| at as usize));
    }

    /// Gives the aggregates of the Copy and Clone impls among `impls`,
    /// which holds all such impls of each, their built-in bits, classifying
    /// each header once in O(arity) and building [`BuiltinTemplate`]s only
    /// for aggregates that cannot be represented by one shared mask.
    fn apply_copy_impls(&mut self, impls: impl Iterator<Item = usize>) {
        use super::traits::Lang;
        let copy = self.out.traits.lang_trait(Lang::Copy);
        let clone = self.out.traits.lang_trait(Lang::Clone);
        if copy.is_none() && clone.is_none() {
            return;
        }
        struct AdtCopySummary {
            bits: u8,
            mask: u64,
            first_mask: Option<u64>,
            need_templates: bool,
            indices: Short<(u32, bool), 4>,
        }
        let mut by_adt: FxMap<u32, AdtCopySummary> = FxMap::default();
        let mut seen_params: Vec<u32> = Vec::new();
        let known_cond = (
            self.out.records.conditional_copies.len(),
            self.out.records.lifetime_copies.len(),
        );
        for idx in impls {
            let (self_def, tref_def, tref_targs, subject) = {
                let i = &self.out.traits.impls[idx];
                if Some(i.tref.def) != copy && Some(i.tref.def) != clone {
                    continue;
                }
                let Some(&subject) = self.out.types.list(i.tref.targs).first() else {
                    continue;
                };
                (i.self_def, i.tref.def, i.tref.targs, subject)
            };
            let TyKind::Adt { def, .. } = self.out.types.kind(subject) else {
                continue;
            };
            let Some(&at) = self.out.records.of_def.get(&def) else {
                continue;
            };
            let is_copy = Some(tref_def) == copy;
            let flag = if is_copy { COPY | CLONE } else { CLONE };
            let info =
                self.classify_copy_impl(self_def, tref_targs, subject, flag, &mut seen_params);
            if is_copy {
                if info.conditional {
                    self.out.records.conditional_copies.insert(def, ());
                }
                if info.lifetimes {
                    self.out.records.lifetime_copies.insert(def, ());
                }
            } else if info.conditional {
                self.out.records.conditional_clones.insert(def, ());
            }
            let entry = by_adt.entry(at).or_insert_with(|| AdtCopySummary {
                bits: 0,
                mask: 0,
                first_mask: None,
                need_templates: false,
                indices: Short::new((0, false)),
            });
            entry.bits |= flag;
            entry.mask |= info.mask;
            if let Some(prev) = entry.first_mask {
                if prev != info.mask {
                    entry.need_templates = true;
                }
            } else {
                entry.first_mask = Some(info.mask);
            }
            entry.need_templates |=
                info.irregular || info.composite || info.weak_copy_param || !info.exact;
            entry.indices.push((idx as u32, info.exact));
        }
        if known_cond
            != (
                self.out.records.conditional_copies.len(),
                self.out.records.lifetime_copies.len(),
            )
        {
            self.out.records.copy_free.clear();
        }
        for (at, summary) in by_adt {
            let (flag, mask, need_templates, indices) = (
                summary.bits,
                summary.mask,
                summary.need_templates,
                summary.indices,
            );
            if need_templates {
                let mut templates = Vec::with_capacity(indices.len());
                for &(idx, exact) in indices.iter() {
                    let (self_def, tref_def, subject) = {
                        let i = &self.out.traits.impls[idx as usize];
                        (i.self_def, i.tref.def, self.out.types.list(i.tref.targs)[0])
                    };
                    let f = if Some(tref_def) == copy {
                        COPY | CLONE
                    } else {
                        CLONE
                    };
                    templates.push(self.build_copy_template(idx, self_def, subject, f, exact));
                }
                self.out.records.builtin_templates.insert(at, templates);
            }
            let adt = &mut self.out.records.adts[at as usize];
            adt.derives |= flag;
            // The comparison bits keep a derive's rule (every argument).
            if adt.derives & CMP_TRAITS != 0 {
                continue;
            }
            if mask == 0 {
                adt.derives |= FREE_ARGS;
            } else if mask != u64::MAX {
                self.out.records.owed_masks.insert(at, mask);
            }
        }
    }

    /// Classifies one `Copy` or `Clone` impl header in O(arity) using a
    /// parameter-index bitset (and `seen_scratch` only beyond 64 params).
    pub(super) fn classify_copy_impl(
        &mut self,
        self_def: u32,
        tref_targs: super::ty::List,
        subject: TyId,
        flag: u8,
        seen_scratch: &mut Vec<u32>,
    ) -> CopyImplInfo {
        use super::traits::Lang;
        let types = &self.out.types;
        let TyKind::Adt { targs, .. } = types.kind(subject) else {
            return CopyImplInfo::default();
        };
        let params = self.out.params_of(self_def);
        let targs = types.list(targs);
        let projected = types.has_projections(subject);
        let has_fn_bounds = self
            .out
            .records
            .fn_bounds
            .get(&self_def)
            .is_some_and(|b| !b.is_empty())
            || self
                .out
                .records
                .quantified_bounds
                .get(&self_def)
                .is_some_and(|b| !b.is_empty());
        let has_callable = self.callables.contains_key(&self_def)
            || self.out.impl_callables.contains_key(&self_def);
        let mut composite = has_fn_bounds;
        let mut other_pred = has_callable;
        for p in self.out.traits.preds_of(self_def) {
            if self.out.traits.is_equality(p.tref.def) {
                other_pred = true;
                continue;
            }
            match self.out.traits.lang_of(p.tref.def) {
                Some(Lang::Copy | Lang::Clone) => {
                    let is_own_param = types.list(p.tref.targs).first().is_some_and(|&t| {
                        matches!(
                            types.kind(t),
                            TyKind::Param { def, index }
                                if params.get(index as usize).is_some_and(|pd| pd.def == def)
                                    || params.iter().any(|pd| pd.def == def)
                        )
                    });
                    if !is_own_param {
                        composite = true;
                    }
                }
                Some(Lang::Sized) => {
                    let is_param = types
                        .list(p.tref.targs)
                        .first()
                        .is_some_and(|&t| matches!(types.kind(t), TyKind::Param { .. }));
                    if !is_param {
                        other_pred = true;
                    }
                }
                Some(Lang::Unsized | Lang::Destruct | Lang::Pointee | Lang::DiscriminantKind) => {}
                _ => other_pred = true,
            }
        }
        // Detect non-param arguments and duplicate parameters in O(arity).
        let mut seen_bits = 0u64;
        seen_scratch.clear();
        let mut repeated_bits = 0u64;
        let mut any_repeat = false;
        let mut irregular = false;
        for &a in targs {
            let own_pos = match types.kind(a) {
                TyKind::Param { def, index }
                    if params.get(index as usize).is_some_and(|p| p.def == def) =>
                {
                    Some(index as usize)
                }
                TyKind::Param { def, .. } => params.iter().position(|p| p.def == def),
                _ => None,
            };
            match own_pos {
                Some(p) if p < 64 => {
                    let bit = 1u64 << p;
                    if seen_bits & bit != 0 {
                        repeated_bits |= bit;
                        any_repeat = true;
                        irregular = true;
                    } else {
                        seen_bits |= bit;
                    }
                }
                Some(p) => {
                    let p = p as u32;
                    if seen_scratch.contains(&p) {
                        any_repeat = true;
                        irregular = true;
                    } else {
                        seen_scratch.push(p);
                    }
                }
                None => irregular = true,
            }
        }
        let mut mask = if targs.len() > 64 { u64::MAX } else { 0 };
        let mut weak_copy_param = false;
        for (pos, &a) in targs.iter().enumerate().take(64) {
            let own = match types.kind(a) {
                TyKind::Param { def, index } => {
                    let pos_idx = if params.get(index as usize).is_some_and(|p| p.def == def) {
                        Some(index as usize)
                    } else {
                        params.iter().position(|p| p.def == def)
                    };
                    pos_idx.map(|p| (def, p))
                }
                _ => None,
            };
            let owed = match (types.kind(a), own) {
                (TyKind::Param { .. }, Some((def, p))) if !composite => {
                    let unique = if p < 64 {
                        repeated_bits & (1u64 << p) == 0
                    } else {
                        !any_repeat
                    };
                    if unique {
                        let b = self
                            .out
                            .records
                            .param_bounds
                            .get(&def)
                            .copied()
                            .unwrap_or(0)
                            & (COPY | CLONE);
                        if flag & COPY != 0 && b == CLONE {
                            weak_copy_param = true;
                        }
                        b != 0
                    } else {
                        true
                    }
                }
                (TyKind::Projection { .. }, _) => composite,
                _ => true,
            };
            if owed {
                mask |= 1 << pos;
            }
        }
        let conditional = composite || other_pred || projected;
        let lifetimes = if flag & COPY != 0 || !conditional {
            self.impl_at_lifetimes(self_def, tref_targs)
        } else {
            false
        };
        CopyImplInfo {
            mask,
            irregular,
            composite,
            weak_copy_param,
            conditional,
            lifetimes,
            exact: !(conditional || lifetimes),
        }
    }

    /// Builds a compact [`BuiltinTemplate`] for impl `idx`, storing only
    /// parameters with non-zero Copy/Clone bounds.
    pub(super) fn build_copy_template(
        &self,
        idx: u32,
        self_def: u32,
        subject: TyId,
        flag: u8,
        exact: bool,
    ) -> BuiltinTemplate {
        let needs: Box<[(u32, u8)]> = self
            .out
            .params_of(self_def)
            .iter()
            .filter_map(|p| {
                let b = self
                    .out
                    .records
                    .param_bounds
                    .get(&p.def)
                    .copied()
                    .unwrap_or(0)
                    & (COPY | CLONE);
                (b != 0).then_some((p.def, b))
            })
            .collect();
        BuiltinTemplate {
            flag,
            imp: idx,
            exact,
            subject,
            needs,
        }
    }

    /// Whether the constants view of a source crate is listed: its types
    /// are numbered as the reference's library compilation makes them.
    pub(super) fn lists_source_constants(&self) -> bool {
        self.constants_view && self.k.source_layout
    }

    /// The sourced structs and enums in definition order; the constants
    /// view of a source crate lists those without type or const
    /// parameters first.
    pub fn nominal_order(&self) -> Vec<u32> {
        let nominal = |&def: &u32| {
            let d = &self.k.defs[def as usize];
            d.file != NONE && matches!(d.kind, DefKind::Struct | DefKind::Enum)
        };
        let mut order: Vec<u32> = self.k.own_defs().filter(nominal).collect();
        if self.lists_source_constants() {
            order.sort_by_key(|&def| self.has_type_params(def));
        }
        order
    }

    /// Reserves the identity of every aggregate of `order`, in order.
    pub fn reserve_adts(&mut self, order: &[u32]) {
        let k = self.k;
        for &def in order {
            let d = k.defs[def as usize];
            let (file, node, item) = self.item_of(def);
            let (is_enum, is_union) = match item.kind {
                ItemKind::Struct { .. } => (false, false),
                ItemKind::Enum { .. } => (true, false),
                ItemKind::Union { .. } => (false, true),
                _ => continue,
            };
            self.reserve_params(file, &item, 0);
            let ty = self.out.types.intern(TyKind::Adt {
                def,
                args: super::ty::List::EMPTY,
                targs: super::ty::List::EMPTY,
            });
            self.out.def_ty[def as usize] = ty;
            let index = self.out.records.adts.len() as u32;
            self.out.records.of_def.insert(def, index);
            self.out.records.adts.push(Adt {
                ty,
                is_enum,
                is_union,
                first: 0,
                count: 0,
                repr: Repr::default(),
                derives: 0,
                file,
                node: node.index(),
                module: k.scopes[d.scope as usize].module,
                castable: false,
                non_exhaustive: d.flags & DEF_OPEN != 0,
                drop: NONE,
            });
        }
        // Item attributes: aggregates' representation, traits' language
        // items.
        for (file, source) in k.files.iter().enumerate() {
            for (at, node) in source.ast.nodes().iter().enumerate() {
                if let Kind::Attributed { owned, .. } = node.kind
                    && matches!(source.ast.node(owned).kind, Kind::Item(_))
                {
                    self.wrappers.insert(
                        node_key(file as u32, owned.index()),
                        NodeId::from_index(at as u32),
                    );
                }
            }
        }
    }

    /// Whether aggregate `def` declares a type or const parameter.
    fn has_type_params(&self, def: u32) -> bool {
        let (file, _, item) = self.item_of(def);
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        ast.list(item.generics).iter().any(|&raw| {
            let param = walk::active(ast, &source.configured, NodeId::from_index(raw));
            param.is_some_and(|node| match ast.node(node).kind {
                Kind::Generic(id) => {
                    !matches!(ast.generic(id).kind, crate::syntax::GenericKind::Lifetime)
                }
                _ => false,
            })
        })
    }

    /// Interns a generic aggregate's type parameters before its reserved
    /// identity, which the type records print with them.
    ///
    /// A const parameter whose type names a sourced aggregate interns
    /// that aggregate's identity first (the reference: `struct A<T,
    /// const V: Flags, U>` interns `T`, `Flags`, `U`, then `A`);
    /// interning again in definition order finds it. `depth` bounds
    /// such chains.
    fn reserve_params(&mut self, file: u32, item: &crate::syntax::Item, depth: u32) {
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        let mut index = 0;
        for &raw in ast.list(item.generics) {
            let Some(node) = walk::active(ast, &source.configured, NodeId::from_index(raw)) else {
                continue;
            };
            let Kind::Generic(id) = ast.node(node).kind else {
                continue;
            };
            match ast.generic(id).kind {
                crate::syntax::GenericKind::Lifetime => continue,
                crate::syntax::GenericKind::Type => {
                    if let Some(&def) = self.def_at.get(&node_key(file, node.index())) {
                        self.out.types.intern(TyKind::Param { def, index });
                    }
                }
                crate::syntax::GenericKind::Const => {
                    if let Some(ty) = ast.generic(id).ty
                        && depth < RESERVE_DEPTH
                        && let Some(named) = self.reference(file, ty, Ns::Type)
                    {
                        let d = self.k.defs[named as usize];
                        if d.file != NONE
                            && matches!(d.kind, DefKind::Struct | DefKind::Enum)
                            && self.out.def_ty[named as usize] == NONE
                        {
                            let (nfile, _, nitem) = self.item_of(named);
                            self.reserve_params(nfile, &nitem, depth + 1);
                            self.out.types.intern(TyKind::Adt {
                                def: named,
                                args: super::ty::List::EMPTY,
                                targs: super::ty::List::EMPTY,
                            });
                        }
                    }
                }
            }
            index += 1;
        }
    }

    /// Completes a struct or enum: its hints, variants and fields.
    pub fn adt_declaration(&mut self, def: u32) -> TResult<()> {
        let Some(&at) = self.out.records.of_def.get(&def) else {
            return Err(self.def_error(def, UNSUPPORTED));
        };
        let (file, node, item) = self.item_of(def);
        self.adt_generics(def, file, node, &item)?;
        let owner = match item.kind {
            ItemKind::Enum { .. } => repr::Owner::Enum,
            _ => repr::Owner::Struct,
        };
        let (attrs, derives) = self.adt_attrs(file, node, owner)?;
        let repr = attrs.repr;
        if let Some(limit) = attrs.lane_limit {
            self.out.records.lane_limits.insert(at, limit);
        }
        if attrs.packed_conflict {
            return Err(self.error(file, node, PACKED_CONFLICT));
        }
        if repr.packed != 0 && repr.align != 0 {
            return Err(self.error(file, node, PACKED_ALIGN));
        }
        if repr.simd && !matches!(item.kind, ItemKind::Struct { .. }) {
            return Err(self.error(file, node, repr::SIMD_STRUCT));
        }
        let first = self.out.records.variants.len() as u32;
        let mut lists = Vec::new();
        let ast = &self.k.files[file as usize].ast;
        let configured = &self.k.files[file as usize].configured;
        match item.kind {
            ItemKind::Struct { shape, fields } => {
                let ctor = self.ctor_def(def, node.index());
                lists.push(fields);
                self.push_variant(at, def, ctor, shape, node.index(), NONE);
            }
            // A union is one record variant. rustc's E0784 and the
            // `transparent_unions` gate are checked at the item; the
            // reference honors the feature in a source core alone
            // (`MaybeUninit`; a plain crate declaring it is still
            // denied).
            ItemKind::Union { fields } => {
                if repr.transparent
                    && !(self.source_core() && self.feature(file, Feature::TransparentUnions))
                {
                    return Err(self.error(file, node, TRANSPARENT_UNION));
                }
                if !ast
                    .list(fields)
                    .iter()
                    .any(|&raw| walk::active(ast, configured, NodeId::from_index(raw)).is_some())
                {
                    return Err(self.error(file, node, EMPTY_UNION));
                }
                lists.push(fields);
                self.push_variant(at, def, NONE, Shape::Record, node.index(), NONE);
            }
            ItemKind::Enum { variants } => {
                let nodes: Vec<NodeId> = ast
                    .list(variants)
                    .iter()
                    .filter_map(|&raw| walk::active(ast, configured, NodeId::from_index(raw)))
                    .collect();
                // rustc's E0084: any repr attribute, even `repr()`.
                if nodes.is_empty() && attrs.written {
                    return Err(self.error(file, node, EMPTY_REPR));
                }
                if repr.transparent && nodes.len() != 1 {
                    return Err(self.error(file, node, TRANSPARENT_ENUM));
                }
                for vnode in nodes {
                    let Kind::Variant(vid) = ast.node(vnode).kind else {
                        return Err(self.error(file, vnode, UNSUPPORTED));
                    };
                    let v = *ast.variant(vid);
                    let Some(&vdef) = self.def_at.get(&node_key(file, vnode.index())) else {
                        return Err(self.error(file, vnode, UNSUPPORTED));
                    };
                    let ctor = self.ctor_def(vdef, vnode.index());
                    let discr = v.discriminant.map_or(NONE, NodeId::index);
                    lists.push(v.fields);
                    self.push_variant(at, vdef, ctor, v.shape, vnode.index(), discr);
                }
            }
            _ => unreachable!("reserved aggregates are structs, unions and enums"),
        }
        let count = self.out.records.variants.len() as u32 - first;
        let adt = &mut self.out.records.adts[at as usize];
        adt.first = first;
        adt.count = count;
        adt.repr = repr;
        adt.derives = derives;
        if adt.is_enum && repr.int.is_none() && self.data_discriminants(at) {
            return Err(self.error(file, node, DATA_DISCRIMINANT));
        }
        self.pending_fields.insert(def, (at, lists));
        Ok(())
    }

    /// Checks an aggregate's lifetime parameters, recorded with its others
    /// ([`Cx::declare_params`]), and records its explicit predicates.
    fn adt_generics(
        &mut self,
        def: u32,
        file: u32,
        node: NodeId,
        item: &crate::syntax::Item,
    ) -> TResult<()> {
        if item.generics == ListId::EMPTY && item.where_clause == ListId::EMPTY {
            return Ok(());
        }
        let _ = (node, GENERIC);
        let declared: Vec<(u32, u32)> = self
            .lifetime_params(file, item.generics)?
            .iter()
            .zip(0..)
            .map(|(&(d, _), index)| (d, index))
            .collect();
        let mut nodes = Vec::new();
        let predicates = {
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(declared);
            let predicates = self.item_predicates(&mut lower, item)?;
            // Composite built-in bounds are the aggregate's assumptions and
            // every use's obligations. The semantic view lowers path
            // subjects (`<U as C>::Out: Copy`) after its bounds' types with
            // the other bounds; bodies use them after that.
            if self.semantics && self.path_wheres(file, item)? {
                self.late_wheres.insert(def, ());
            } else {
                self.function_assumptions(def, &mut lower, item, &predicates, &[])?;
            }
            predicates
        };
        self.record_lowered(file, &nodes);
        if !predicates.is_empty() {
            let out = &mut self.out;
            let first = out.predicates.len() as u32;
            out.predicates.extend(predicates);
            let range = (first, out.predicates.len() as u32);
            out.generics.entry(def).or_default().predicates = range;
        }
        Ok(())
    }

    /// Whether an item's built-in where-clauses name a projection in
    /// their subject (`<U as C>::Out: Copy`, `T::Out: Copy`, `(T::Out,):
    /// Copy`): a qualified path or a type-relative one (not a module
    /// path such as `m::Id<T>`).
    fn path_wheres(&self, file: u32, item: &crate::syntax::Item) -> TResult<bool> {
        let ast = &self.k.files[file as usize].ast;
        let projection = |n: NodeId| match ast.node(n).kind {
            Kind::Qualified { .. } => true,
            Kind::Path { .. } => {
                let key = crate::names::node_key(file, n.index());
                self.param_paths.contains_key(&key)
                    || self.self_paths.contains_key(&key)
                    || self.type_paths.contains_key(&key)
            }
            _ => false,
        };
        let mut stack = Vec::new();
        for (subject, _, _) in self.builtin_wheres(file, item)? {
            stack.push(subject);
            while let Some(n) = stack.pop() {
                if projection(n) {
                    return Ok(true);
                }
                crate::names::walk::children(ast, n, &mut stack);
            }
        }
        Ok(false)
    }

    /// The built-in where-clauses [`Cx::adt_generics`] left to the
    /// semantic view's bound collection ([`Cx::late_wheres`]).
    pub(super) fn late_adt_wheres(&mut self, def: u32) -> TResult<()> {
        if self.late_wheres.remove(&def).is_none() {
            return Ok(());
        }
        let (file, _, item) = self.item_of(def);
        let declared: Vec<(u32, u32)> = self
            .lifetime_params(file, item.generics)?
            .iter()
            .zip(0..)
            .map(|(&(d, _), index)| (d, index))
            .collect();
        let mut nodes = Vec::new();
        {
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(declared);
            let predicates = self.item_predicates(&mut lower, &item)?;
            self.function_assumptions(def, &mut lower, &item, &predicates, &[])?;
        }
        self.record_lowered(file, &nodes);
        // Field uses that needed these assumptions are checked now.
        for (owner, file, node, u) in self.late_field_uses.remove(&def).unwrap_or_default() {
            self.field_obligation(owner, file, NodeId::from_index(node), &u)?;
        }
        Ok(())
    }

    /// The declaration frame of an aggregate's lifetime parameters.
    fn adt_frame(&self, adt: u32) -> Vec<(u32, u32)> {
        let TyKind::Adt { def, .. } = self.out.types.kind(self.out.records.adts[adt as usize].ty)
        else {
            unreachable!("an aggregate type");
        };
        let (params, _) = self.out.generics_of(def);
        params
            .iter()
            .zip(0..)
            .map(|(p, index)| (p.def, index))
            .collect()
    }

    /// Elaborates an aggregate's field types, after every other item
    /// type and just before its constructors' (fixture
    /// `text/accept-struct`).
    pub fn adt_fields(&mut self, def: u32) -> TResult<()> {
        let Some((at, lists)) = self.pending_fields.remove(&def) else {
            return Ok(());
        };
        // A field type that reads a value holding the aggregate (its
        // storage, or a field read) re-enters it: a field cycle
        // ([`Cx::ready_fields`]).
        let open = self.ready.open_fields(def, true);
        let first = self.out.records.adts[at as usize].first;
        let (fields, uses, sizes) = (
            self.out.records.fields.len(),
            self.field_uses.len(),
            self.field_sizes.len(),
        );
        let pending = self.pending_fields.len();
        let done = (first..)
            .zip(&lists)
            .try_for_each(|(v, &list)| self.variant_fields(at, v, list));
        if open {
            self.ready.open_fields(def, false);
        }
        // Another aggregate elaborated on demand meanwhile keeps its
        // records past ours: nothing is undone (this one's partial
        // variants are rewritten when it lowers again).
        if done.is_err() && self.pending_fields.len() < pending {
            self.pending_fields.insert(def, (at, lists));
            return done;
        }
        if let Err(e) = done {
            // A failed elaboration stays pending, its partial fields
            // undone: the semantic view's dry runs ignore errors
            // ([`Cx::intern_fields_reversed`]), and one that re-entered
            // this aggregate's elaboration must not leave it elaborated
            // without fields (a field cycle accepted); the checked
            // elaboration lowers it again and reports the error.
            self.out.records.fields.truncate(fields);
            self.out.records.field_names.truncate(fields);
            self.out
                .records
                .by_name
                .retain(|_, index| (*index as usize) < fields);
            self.field_uses.truncate(uses);
            self.field_sizes.truncate(sizes);
            self.pending_fields.insert(def, (at, lists));
            return Err(e);
        }
        self.out.records.adts[at as usize].castable = self.out.records.payload_free(at);
        match self.out.records.adts[at as usize].repr.simd {
            true => self.simd_fields(at),
            false => Ok(()),
        }
    }

    /// A `repr(simd)` struct's field (rustc's `check_simd` with the
    /// reference's messages, at the item): exactly one, an array of 1 to
    /// [`repr::MAX_LANES`] lanes (a const-parameter length is checked by
    /// an instance's layout), each an integer, float, raw pointer or type
    /// parameter.
    fn simd_fields(&self, at: u32) -> TResult<()> {
        let a = self.out.records.adts[at as usize];
        let types = &self.out.types;
        let fields = self.out.records.variant_fields(a.first);
        let error = |message| Err(self.error(a.file, NodeId::from_index(a.node), message));
        let [field] = fields else {
            return error(repr::SIMD_FIELDS);
        };
        let (elem, len) = match types.kind(field.ty) {
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => (elem, Some(u64::from(len_lo) | u64::from(len_hi) << 32)),
            TyKind::ArrayN { elem, .. } => (elem, None),
            _ => return error(repr::SIMD_ARRAY),
        };
        if len.is_some_and(|len| len == 0 || len > repr::MAX_LANES) {
            return error(repr::SIMD_LANES);
        }
        let lane = super::ty::as_int(elem).is_some()
            || super::ty::as_float(elem).is_some()
            || matches!(
                types.kind(elem),
                TyKind::Pointer { .. } | TyKind::Param { .. }
            );
        match lane {
            true => Ok(()),
            false => error(repr::SIMD_LANE),
        }
    }

    /// The aggregates with a field whose normal form keeps a projection,
    /// or holding one that does ([`Cx::close_projected_fields`])
    /// (`struct W<'a, T: A<'a>> { v: T::Out }`; not one an impl decides,
    /// `<u8 as A>::Out` or `<[u8; N] as A>::Out` under `impl<const N:
    /// usize> A for [u8; N]`), for the regions of their struct
    /// expressions ([`super::body::Body::struct_regions`]). The normal
    /// forms are probed: their types are rolled back.
    pub(super) fn keeps_projected_fields(&mut self) -> FxMap<u32, ()> {
        let mut kept = FxMap::default();
        let mark = self.out.types.mark();
        let overflow = self.out.normalize_overflow;
        for at in 0..self.out.records.adts.len() {
            let TyKind::Adt { def, .. } = self.out.types.kind(self.out.records.adts[at].ty) else {
                continue;
            };
            let keeps = self.field_types(def).into_iter().any(|t| {
                self.out.types.has_projections(t) && {
                    let normal = self.out.normalize_with(t, None);
                    self.out.types.has_projections(normal)
                }
            });
            if keeps {
                kept.insert(def, ());
            }
        }
        self.out.normalize_overflow = overflow;
        self.out.types.rollback(mark);
        self.close_projected_fields(&mut kept);
        kept
    }

    /// The semantic and types views' field order: the reference
    /// elaborates every aggregate's fields before any constructor, each
    /// variant's fields last to first (variants in order). A dry run
    /// interns them so; the checked elaboration then finds them
    /// interned. It stops at the first field that does not lower, which
    /// the checked pass reports. The field types in declaration order,
    /// when all lower.
    pub fn intern_fields_reversed(&mut self, def: u32) -> Option<Vec<TyId>> {
        let (at, lists) = self.pending_fields.get(&def).cloned()?;
        let a = self.out.records.adts[at as usize];
        let k = self.k;
        let ast = &k.files[a.file as usize].ast;
        let configured = &k.files[a.file as usize].configured;
        let frame = self.adt_frame(at);
        let mut types = Vec::new();
        for list in lists {
            let mut fields = Vec::new();
            for &raw in ast.list(list) {
                if let Some(node) = walk::active(ast, configured, NodeId::from_index(raw))
                    && let Kind::FieldDef(id) = ast.node(node).kind
                {
                    fields.push(ast.field(id).ty);
                }
            }
            let start = types.len();
            for ty in fields.into_iter().rev() {
                let mut lowered = Vec::new();
                let mut lower = Lower::new(a.file, Mode::Alias, None, &mut lowered);
                if !frame.is_empty() {
                    lower.declare(frame.clone());
                }
                types.push(self.lower(&mut lower, ty).ok()?.as_canon()?);
            }
            types[start..].reverse();
        }
        Some(types)
    }

    /// The error of a definition at its syntax.
    fn def_error(&self, def: u32, message: &'static str) -> TypeError {
        let d = self.k.defs[def as usize];
        self.error(d.file, NodeId::from_index(d.node), message)
    }

    /// The value constructor sharing the syntax of `def`, the next
    /// definition (defines it right after the type).
    fn ctor_def(&self, def: u32, node: u32) -> u32 {
        let next = def + 1;
        match self.k.defs.get(next as usize) {
            Some(d)
                if d.ns == Ns::Value
                    && d.node == node
                    && matches!(d.kind, DefKind::Constructor | DefKind::Variant) =>
            {
                next
            }
            _ => NONE,
        }
    }

    pub(super) fn push_variant(
        &mut self,
        adt: u32,
        def: u32,
        ctor: u32,
        shape: Shape,
        node: u32,
        discr_node: u32,
    ) {
        let index = self.out.records.variants.len() as u32;
        let open = self.k.defs[def as usize].flags & DEF_OPEN != 0;
        self.out.records.variants.push(Variant {
            adt,
            ctor,
            shape,
            first: 0,
            count: 0,
            node,
            discr_node,
            open: open && self.k.imported.contains(def),
        });
        self.out.records.discrs.push(0);
        self.out.records.variant_of.insert(def, index);
        if ctor != NONE {
            self.out.records.variant_of.insert(ctor, index);
        }
    }

    /// rustc's E0732 rule without an integer representation: no data
    /// variant has an explicit discriminant, and unit discriminants only
    /// in an enum whose variants are all units.
    fn data_discriminants(&self, adt: u32) -> bool {
        let a = self.out.records.adts[adt as usize];
        let variants = &self.out.records.variants[a.first as usize..(a.first + a.count) as usize];
        let is_unit = |v: &Variant| v.shape == Shape::Unit;
        let has_data = variants.iter().any(|v| !is_unit(v));
        let unit_discr = variants.iter().any(|v| is_unit(v) && v.discr_node != NONE);
        let data_discr = variants.iter().any(|v| !is_unit(v) && v.discr_node != NONE);
        data_discr || (unit_discr && has_data)
    }

    fn variant_fields(&mut self, adt: u32, variant: u32, list: ListId) -> TResult<()> {
        let a = self.out.records.adts[adt as usize];
        let file = a.file;
        let k = self.k;
        let ast = &k.files[file as usize].ast;
        let configured = &k.files[file as usize].configured;
        let nodes: Vec<NodeId> = ast
            .list(list)
            .iter()
            .filter_map(|&raw| walk::active(ast, configured, NodeId::from_index(raw)))
            .collect();
        let last = nodes.len().saturating_sub(1);
        let frame = self.adt_frame(adt);
        // The variant's fields are appended together once lowered: a field
        // type's early evaluation may elaborate another aggregate's fields
        // on demand ([`Cx::ready_fields`], [`Cx::tail_unsized_ready`]),
        // which must not land inside this variant's range.
        let mut lowered_fields: Vec<(Field, u32, u32)> = Vec::with_capacity(nodes.len());
        let mut named: FxMap<u32, ()> = FxMap::default();
        let owner = match self.out.types.kind(a.ty) {
            TyKind::Adt { def, .. } => def,
            _ => NONE,
        };
        for (at, &field_node) in nodes.iter().enumerate() {
            let Kind::FieldDef(id) = ast.node(field_node).kind else {
                return Err(self.error(file, field_node, UNSUPPORTED));
            };
            let field = *ast.field(id);
            let mut lowered = Vec::new();
            let t = {
                let mut lower = Lower::new(file, Mode::Alias, None, &mut lowered);
                if !frame.is_empty() {
                    lower.declare(frame.clone());
                }
                lower.nominal = Some(Vec::new());
                let t = self.lower(&mut lower, field.ty)?;
                // Its aggregate uses meet their bounds once derives are
                // known (`check_field_uses`), reported at the field.
                for u in lower.nominal.take().unwrap_or_default() {
                    self.field_uses.push((owner, file, field_node.index(), u));
                }
                t
            };
            let ty = t.as_canon().expect("field types are canonical");
            // The semantic view retains a field's normal form, its impls
            // readied as a signature's are (`erased-nominal-region-
            // explicit`: `<u8 as Q<'a, 'b>>::Out` is `u8`). A field that
            // is a projection of a closed `Self` (no lifetimes or
            // parameters) normalizes under the aggregate's assumptions;
            // another waits for its uses
            // (`field-normalization/lifetime-only` keeps `<&'b u8 as
            // A<'a>>::Out`).
            let closed = match self.out.types.kind(ty) {
                TyKind::Projection { targs, .. } => {
                    self.out.types.list(targs).first().is_some_and(|&s| {
                        !self.out.types.has_regions(s) && !self.out.types.has_params(s)
                    })
                }
                _ => false,
            };
            let env = (self.semantics && closed && !self.ready.signature)
                .then(|| self.assumptions(owner));
            if let Some(env) = env {
                self.ready.signature = true;
                self.ready_projections(ty);
                self.record_nodes_in(file, &lowered, super::elab::Norms::Keeping(&env));
                self.ready.signature = false;
            } else {
                self.record_lowered(file, &lowered);
            }
            // Its size is checked once every aggregate's fields are
            // ([`Cx::check_field_uses`]): `struct U { s: S, x: u8 }`
            // before `struct S { tail: str }`.
            let tail = !a.is_enum && at == last;
            self.field_sizes.push(super::sizecheck::FieldSize {
                after: self.field_uses.len() as u32,
                owner,
                file,
                node: field_node.index(),
                ty,
                tail,
                packed: a.repr.packed != 0,
            });
            if tail && self.out.types.is_well_formed(ty) && !self.out.types.is_sized(ty) {
                let tail = tail_of(&self.out.types, ty);
                self.out.types.mark_unsized(a.ty, tail);
            }
            let name = match field.name.get() {
                Some(span) => {
                    let text = &k.files[file as usize].text[span.range()];
                    self.out.records.names.intern_ident(text).0
                }
                None => NONE,
            };
            if name != NONE && named.insert(name, ()).is_some() {
                let item = NodeId::from_index(a.node);
                return Err(self.error(file, item, DUPLICATE_FIELD));
            }
            let access = match self.out.types.kind(a.ty) {
                // A variant field has no visibility of its own: it inherits
                // the enum's (the Reference's "Enum variants in a `pub` enum
                // are also public by default"; rustc_resolve resolves an
                // inherited visibility inside an enum to the enum's).
                TyKind::Adt { def, .. } if a.is_enum => k.defs[def as usize].access,
                _ => self.field_access(file, field_node, a.module, field.vis),
            };
            let site = (field.name.get())
                .and_then(|span| self.expansion.procedural_def_site(file, span.lo))
                .map_or(NONE, |(_, context)| context);
            lowered_fields.push((Field { ty, access }, name, site));
            self.set_node_type(file, field_node, ty);
        }
        let first = self.out.records.fields.len() as u32;
        for (field, name, site) in lowered_fields {
            if name != NONE {
                let key = u64::from(variant) << 32 | u64::from(name);
                self.out
                    .records
                    .by_name
                    .insert(key, self.out.records.fields.len() as u32);
            }
            if site != NONE {
                (self.out.records.def_site_fields)
                    .insert(self.out.records.fields.len() as u32, site);
            }
            self.out.records.fields.push(field);
            self.out.records.field_names.push(name);
        }
        let v = &mut self.out.records.variants[variant as usize];
        v.first = first;
        v.count = self.out.records.fields.len() as u32 - first;
        Ok(())
    }

    /// The access of a struct field: private fields are restricted to the
    /// declaring module, restricted ones to the module name resolution
    /// resolved.
    fn field_access(&self, file: u32, field: NodeId, module: u32, vis: Vis) -> u32 {
        match vis.get() {
            None => module,
            Some(None) => PUBLIC,
            Some(Some(_)) => self.k.field_access[&crate::names::node_key(file, field.index())],
        }
    }

    /// The item type of a struct or variant constructor: the aggregate
    /// itself for a unit, a function item for a tuple.
    pub fn constructor_type(&mut self, def: u32) -> TResult<()> {
        let Some(&v) = self.out.records.variant_of.get(&def) else {
            return Ok(());
        };
        let variant = self.out.records.variants[v as usize];
        if variant.ctor != def {
            return Ok(());
        }
        let adt_ty = self.out.records.adts[variant.adt as usize].ty;
        let TyKind::Adt { def: adt_def, .. } = self.out.types.kind(adt_ty) else {
            unreachable!("an aggregate type");
        };
        // The constructor shares its aggregate's parameters.
        if let Some(&generics) = self.out.generics.get(&adt_def) {
            self.out.generics.insert(def, generics);
        }
        let count = self.out.generics_of(adt_def).0.len() as u32;
        // `ManuallyDrop::new` constructs its record as a tuple constructor
        // does.
        let shape = match variant.shape {
            Shape::Record if self.k.library_new(def) => Shape::Tuple,
            shape => shape,
        };
        let ty = match shape {
            Shape::Unit => self.identity_type(adt_def),
            Shape::Tuple => {
                let params: Vec<TyId> = self
                    .out
                    .records
                    .variant_fields(v)
                    .iter()
                    .map(|f| f.ty)
                    .collect();
                // The semantic view's constructor takes the fields' normal
                // forms (impls readied with the fields).
                let closed = |types: &super::ty::Types, t: TyId| match types.kind(t) {
                    TyKind::Projection { targs, .. } => types
                        .list(targs)
                        .first()
                        .is_some_and(|&s| !types.has_regions(s) && !types.has_params(s)),
                    _ => false,
                };
                let params: Vec<TyId> =
                    match self.semantics && params.iter().any(|&t| closed(&self.out.types, t)) {
                        true => {
                            let env = self.assumptions(adt_def);
                            params
                                .into_iter()
                                .map(|t| {
                                    if closed(&self.out.types, t) {
                                        self.normalize_keeping(t, &env)
                                    } else {
                                        t
                                    }
                                })
                                .collect()
                        }
                        false => params,
                    };
                let identity: Vec<u32> =
                    (0..count).map(|i| ty::Region::bound(0, i).raw()).collect();
                let args = self.out.types.intern_list(&identity);
                let targs = self.identity_targs(adt_def);
                let result = self.out.types.intern(TyKind::Adt {
                    def: adt_def,
                    args,
                    targs,
                });
                let sig = self.out.types.function(count, &params, result, false);
                self.intern_constructor_view(count, &params, result);
                let args = self.declared_item_args();
                self.out.types.intern(TyKind::FnItem {
                    def,
                    sig,
                    args,
                    targs,
                })
            }
            Shape::Record => return Ok(()),
        };
        self.out.def_ty[def as usize] = ty;
        Ok(())
    }

    /// The obligations of `derive(Clone, Copy)`, once every declaration is
    /// complete.
    pub(super) fn check_derives(&mut self, nodrop: super::nodrop::SourceNoDrop) -> TResult<()> {
        for at in 0..self.out.records.adts.len() {
            let a = &self.out.records.adts[at];
            if a.is_union && a.file != NONE {
                let ty = a.ty;
                let first = a.first;
                self.check_union_fields(ty, first, nodrop)?;
            }
            let a = &self.out.records.adts[at];
            // A library aggregate's derives hold by its declaration. A
            // `no_core` crate has no course derives: its bits are its
            // source impls', whose rules are rustc's (a written `impl
            // Clone` needs no Clone field, an `impl Copy` is
            // [`Cx::check_source_copy`]'s).
            if a.derives == 0 || a.file == NONE || self.k.no_core {
                continue;
            }
            let node = NodeId::from_index(a.node);
            if a.derives & COPY != 0 && a.derives & CLONE == 0 {
                return Err(self.error(a.file, node, COPY_CLONE));
            }
            // A union's derived Clone copies it (`*self`), and its fields
            // have no equality to compare (rustc's union derives).
            if a.is_union && a.derives & CMP_TRAITS != 0 {
                return Err(self.error(a.file, node, UNION_EQUALITY));
            }
            if a.is_union && a.derives & CLONE != 0 && a.derives & COPY == 0 {
                return Err(self.error(a.file, node, UNION_CLONE));
            }
            let fields = &self.out.records.fields[self.out.records.variants[a.first as usize..]
                .first()
                .map_or(0, |v| v.first)
                as usize..];
            let count: u32 = (a.first..a.first + a.count)
                .map(|v| self.out.records.variants[v as usize].count)
                .sum();
            let fields = &fields[..count as usize];
            self.out.records.assumed.set(a.derives);
            let checked = self.check_derive_fields(a, node, fields);
            self.out.records.assumed.set(0);
            checked?;
        }
        Ok(())
    }

    /// Checks the fields of union `ty`, its variant `first`, reporting the
    /// first other than a type that never needs destruction. One that is
    /// an associated type is judged by its normal form under the union's
    /// bounds (`union U<T: Tr<Out = u8>> { a: T::Out }`).
    fn check_union_fields(
        &mut self,
        ty: TyId,
        first: u32,
        nodrop: super::nodrop::SourceNoDrop,
    ) -> TResult<()> {
        let TyKind::Adt { def, .. } = self.out.types.kind(ty) else {
            return Ok(());
        };
        let (file, _, item) = self.item_of(def);
        let ItemKind::Union { fields: list } = item.kind else {
            return Ok(());
        };
        let source = &self.k.files[file as usize];
        let nodes = (source.ast.list(list).iter()).filter_map(|&raw| {
            walk::active(&source.ast, &source.configured, NodeId::from_index(raw))
        });
        for (at, node) in nodes.enumerate() {
            let Some(field) = self.out.records.variant_fields(first).get(at) else {
                break;
            };
            let field = field.ty;
            if self.union_field_error(field, nodrop).is_none() {
                continue;
            }
            let normal = self.normal_field(def, field);
            if let Some(message) = self.union_field_error(normal, nodrop) {
                if !self.awaits_environment(&[normal]) {
                    return Err(self.error(file, node, message));
                }
                self.deferred_unions.1 = nodrop;
                self.deferred_unions.0.push((def, file, node, normal));
            }
        }
        Ok(())
    }

    /// Judges the union fields left to their unions' environments (`union
    /// U<I> where I: Source, I::Item: Copy { a: I::Item }`).
    pub(super) fn judge_deferred_unions(&mut self) -> TResult<()> {
        let (fields, nodrop) = std::mem::take(&mut self.deferred_unions);
        for (def, file, node, ty) in fields {
            self.assume_environment(def);
            let ty = self.normal_field(def, ty);
            if let Some(message) = self.union_field_error(ty, nodrop) {
                return Err(self.error(file, node, message));
            }
        }
        Ok(())
    }

    /// Why a union cannot have a field of type `ty`, which must be sized
    /// and never need destruction.
    fn union_field_error(
        &self,
        ty: TyId,
        nodrop: super::nodrop::SourceNoDrop,
    ) -> Option<&'static str> {
        // Every union field is sized (the reference's message).
        if !self.out.types.is_sized(ty) {
            return Some(super::sizecheck::FIELD_SIZED);
        }
        match self.k.no_core {
            true => self.source_union_field_error(ty, nodrop),
            false => (!self.never_drops(ty)).then_some(UNION_FIELD),
        }
    }

    /// Whether `ty` is Copy, a reference, the library `ManuallyDrop`, or a
    /// tuple or array of such types (rustc's `check_union_fields` through
    /// `BikeshedGuaranteedNoDrop`).
    fn never_drops(&self, ty: TyId) -> bool {
        let types = &self.out.types;
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            match types.kind(t) {
                TyKind::Reference { .. } => {}
                TyKind::Tuple(list) => stack.extend_from_slice(types.list(list)),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
                TyKind::Adt { def, .. } if def == self.out.records.manually_drop => {}
                _ if self.out.records.is_copy(types, t) => {}
                _ => return false,
            }
        }
        true
    }

    /// The field obligations of an aggregate's derives.
    fn check_derive_fields(&self, a: &Adt, node: NodeId, fields: &[Field]) -> TResult<()> {
        let types = &self.out.types;
        {
            if a.derives & COPY != 0
                && !fields.iter().all(|f| self.out.records.is_copy(types, f.ty))
            {
                return Err(self.error(a.file, node, COPY_FIELD));
            }
            let clone = a.derives & CLONE != 0;
            if clone
                && !fields
                    .iter()
                    .all(|f| self.out.records.is_clone(types, f.ty))
            {
                return Err(self.error(a.file, node, CLONE_FIELD));
            }
            // A packed derived Clone copies each field out of its
            // unaligned place, so every field must be Copy (a zero-sized
            // one included).
            if clone
                && a.repr.packed != 0
                && !fields.iter().all(|f| self.out.records.is_copy(types, f.ty))
            {
                return Err(self.error(a.file, node, PACKED_CLONE));
            }
            self.check_equality(a, node, fields)?;
        }
        Ok(())
    }

    /// The obligations of the builtin `derive(PartialEq, Eq)` hooks over
    /// every variant's fields.
    fn check_equality(&self, a: &Adt, node: NodeId, fields: &[Field]) -> TResult<()> {
        let types = &self.out.types;
        let partial = a.derives & PARTIAL_EQ != 0;
        if a.derives & EQ != 0 && !partial {
            return Err(self.error(a.file, node, EQ_ALONE));
        }
        if !partial {
            return Ok(());
        }
        if !fields
            .iter()
            .all(|f| self.out.records.is_equality(types, f.ty, false))
        {
            return Err(self.error(a.file, node, PARTIAL_EQ_FIELD));
        }
        if a.repr.packed != 0 && !fields.iter().all(|f| self.out.records.is_copy(types, f.ty)) {
            return Err(self.error(a.file, node, PACKED_PARTIAL_EQ));
        }
        if a.derives & EQ != 0
            && !fields
                .iter()
                .all(|f| self.out.records.is_equality(types, f.ty, true))
        {
            return Err(self.error(a.file, node, EQ_FIELD));
        }
        Ok(())
    }

    /// The representation and derive hints of an aggregate item.
    fn adt_attrs(&self, file: u32, node: NodeId, owner: repr::Owner) -> TResult<(ReprAttrs, u8)> {
        let mut out = ReprAttrs {
            repr: Repr::default(),
            written: false,
            packed_conflict: false,
            lane_limit: None,
        };
        let Some(&wrapper) = self.wrappers.get(&node_key(file, node.index())) else {
            return Ok((out, 0));
        };
        let source = &self.k.files[file as usize];
        let attrs = self
            .expansion
            .effective_attrs(&source.ast, &source.text, file, wrapper)
            .unwrap_or_default();
        let forest = source.ast.attr_forest();
        let src = source.text.as_str();
        out.lane_limit =
            crate::lints::lanelimits::limit(self.expansion, file, (forest, src), &attrs);
        let mut hints = Vec::new();
        let mut derives = 0;
        for effect in attrs.iter() {
            let AttrKind::Normal(item) = effect.attr.kind else {
                continue;
            };
            if item.path.is_word(forest, src, PASS_INDIRECTLY) {
                out.repr.indirect = true;
            } else if item.path.is_word(forest, src, "repr") {
                let at = effect.attr.span.lo;
                out.written = true;
                let captured = |node: &_| self.expansion.captured_token(file, src, node);
                let written = (forest, src, &captured as repr::Captured<'_>);
                repr::parse(written, &item, owner, &mut hints).map_err(|e| match e.site {
                    repr::Site::Attribute => TypeError::new(file, at, e.message),
                    repr::Site::Owner => self.error(file, node, e.message),
                })?;
                if repr::conflict(&hints, false) == Some(repr::Conflict::Error) {
                    return Err(TypeError::new(file, at, repr::CONFLICT));
                }
            } else if let AttrInput::Group(group) = item.input
                && item.path.is_word(forest, src, "derive")
            {
                // A course crate has no library derive expansion: its
                // derive lists name only the four builtin traits, each
                // checked in list order.
                let course = !self.expansion.config.no_prelude;
                for (name, _) in list_items(forest, src, group) {
                    let flag = match name {
                        "Clone" => CLONE,
                        "Copy" => COPY,
                        "PartialEq" => PARTIAL_EQ,
                        "Eq" => EQ,
                        _ if course => {
                            return Err(TypeError::new(file, effect.attr.span.lo, COURSE_DERIVE));
                        }
                        "PartialOrd" => PARTIAL_ORD,
                        "Ord" => ORD,
                        _ => 0,
                    };
                    if derives & flag != 0 {
                        return Err(TypeError::new(file, effect.attr.span.lo, DUPLICATE_DERIVE));
                    }
                    derives |= flag;
                }
            }
        }
        // The conflicting_repr_hints lint is the attribute contracts'
        // ([`crate::lints::attrs`]); only the errors stop a declaration,
        // at the attribute that makes them (above).
        let r = &mut out.repr;
        for &hint in &hints {
            match hint {
                repr::Hint::C => r.c = true,
                repr::Hint::Rust => r.rust = true,
                repr::Hint::Transparent => r.transparent = true,
                repr::Hint::Packed(n) => r.packed = if r.packed == 0 { n } else { r.packed.min(n) },
                repr::Hint::Align(n) => r.align = r.align.max(n),
                repr::Hint::Int(int) => r.int = Some(int),
                repr::Hint::Simd => r.simd = true,
            }
        }
        // rustc's E0634: every packed hint must agree with the smallest.
        out.packed_conflict = hints
            .iter()
            .any(|&h| matches!(h, repr::Hint::Packed(n) if n != out.repr.packed));
        Ok((out, derives))
    }

    /// Records the type of every node of a lowered declaration type.
    fn record_lowered(&mut self, file: u32, nodes: &[(u32, super::infer::T)]) {
        self.record_nodes(file, nodes);
    }
}

/// The comma-separated items of an attribute group: each an identifier
/// and its optional parenthesized argument group.
fn list_items<'s>(
    forest: &crate::tree::Forest,
    src: &'s str,
    group: u32,
) -> Vec<(&'s str, Option<u32>)> {
    let mut items = Vec::new();
    let range = forest.children(group);
    let mut id = range.start;
    while id < range.end {
        let node = *forest.node(id);
        match node.kind {
            NodeKind::Token(TokenKind::Ident | TokenKind::RawIdent) => {
                let text = &src[node.span.range()];
                let next = node.after;
                let args = (next < range.end
                    && matches!(forest.node(next).kind, NodeKind::Group(_)))
                .then_some(next);
                items.push((text.strip_prefix("r#").unwrap_or(text), args));
                id = args.map_or(next, |g| forest.node(g).after);
            }
            NodeKind::Token(TokenKind::Punct(Punct::Comma)) => id = node.after,
            _ => {
                // A path or literal hint: recorded by its first token.
                items.push(("", None));
                id = node.after;
            }
        }
    }
    items
}

/// Whether type `ty` names type or const parameter `index` of its
/// definition, an array's length included.
pub(super) fn mentions_param(types: &Types, ty: TyId, index: u32) -> bool {
    let mut stack = Short::<TyId, 16>::new(NONE);
    stack.push(ty);
    while let Some(t) = stack.pop() {
        if !types.has_params(t) {
            continue;
        }
        match types.kind(t) {
            TyKind::Param { index: i, .. } | TyKind::ConstParam { index: i, .. } if i == index => {
                return true;
            }
            TyKind::Tuple(list) => stack.extend(types.list(list).iter().copied()),
            TyKind::Adt { targs, .. }
            | TyKind::FnItem { targs, .. }
            | TyKind::Projection { targs, .. }
            | TyKind::Opaque { targs, .. }
            | TyKind::Closure { targs, .. }
            | TyKind::Dynamic { targs, .. } => {
                stack.extend(types.list(targs).iter().copied());
            }
            TyKind::ArrayN { elem, len } => {
                stack.push(elem);
                stack.push(len);
            }
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => stack.push(elem),
            TyKind::Reference { referent: x, .. } | TyKind::Pointer { pointee: x, .. } => {
                stack.push(x);
            }
            TyKind::Function { params, result, .. } => {
                stack.extend(types.list(params).iter().copied());
                stack.push(result);
            }
            _ => {}
        }
    }
    false
}

/// The aggregate definitions `ty` names anywhere (pushed to `out`).
pub(super) fn aggregates_named(types: &Types, ty: TyId, out: &mut Vec<u32>) {
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Adt { def, targs, .. } => {
                out.push(def);
                stack.extend_from_slice(types.list(targs));
            }
            TyKind::Tuple(list)
            | TyKind::Projection { targs: list, .. }
            | TyKind::Opaque { targs: list, .. } => {
                stack.extend_from_slice(types.list(list));
            }
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                stack.push(elem)
            }
            TyKind::Reference { referent: x, .. } | TyKind::Pointer { pointee: x, .. } => {
                stack.push(x)
            }
            _ => {}
        }
    }
}

/// Whether last field `ty` is unsized by the aggregate identities' bits
/// as settled so far: through tuples' last items and each unsized
/// aggregate's tail parameter (an instance's own bit was derived when it
/// was interned, before a later declaration cleared its identity's).
pub(super) fn last_unsized(types: &Types, adts: &Adts, ty: TyId) -> bool {
    let mut t = ty;
    for _ in 0..64 {
        match types.kind(t) {
            TyKind::Tuple(list) => match types.list(list).last() {
                Some(&last) => t = last,
                None => return false,
            },
            TyKind::Adt { def, targs, .. } => {
                let Some(&adt) = adts.of_def.get(&def) else {
                    return !types.is_sized(t);
                };
                let a = adts.adts[adt as usize];
                if a.is_enum || types.is_sized(a.ty) {
                    return false;
                }
                match types
                    .tail_param(def)
                    .and_then(|at| types.list(targs).get(at as usize))
                {
                    Some(&inner) => t = inner,
                    None => return true,
                }
            }
            _ => return !types.is_sized(t),
        }
    }
    false
}

/// The type parameter an unsized last field `ty` is, directly, as a
/// tuple's last item or as another aggregate's tail parameter: instances
/// with a sized argument there are sized ([`Types::mark_unsized`]).
pub(super) fn tail_of(types: &Types, ty: TyId) -> super::ty::LastField {
    let mut t = ty;
    for _ in 0..64 {
        let inner = match types.kind(t) {
            TyKind::Param { index, .. } => return super::ty::LastField::Param(index),
            TyKind::Tuple(list) => types.list(list).last(),
            TyKind::Adt { def, targs, .. } => {
                (types.tail_param(def)).and_then(|at| types.list(targs).get(at as usize))
            }
            _ => None,
        };
        match inner {
            Some(&inner) => t = inner,
            None => break,
        }
    }
    super::ty::LastField::Fixed(ty)
}

/// Classification of one `Copy` or `Clone` impl header.
#[derive(Clone, Copy, Default)]
pub(super) struct CopyImplInfo {
    pub mask: u64,
    pub irregular: bool,
    pub composite: bool,
    pub weak_copy_param: bool,
    pub conditional: bool,
    pub lifetimes: bool,
    pub exact: bool,
}

/// A source `Copy` or `Clone` impl of an aggregate as a template: its
/// bits, impl index, whether `needs` alone completely captures all of the
/// impl's obligations, its header's `Self` over its parameters, and each
/// bounded parameter's built-in bits.
#[derive(Clone, Debug)]
pub struct BuiltinTemplate {
    pub flag: u8,
    pub imp: u32,
    pub exact: bool,
    pub subject: TyId,
    pub needs: Box<[(u32, u8)]>,
}

/// Matches template `tpl` (over impl parameters) against `ty` up to
/// regions, binding each parameter (by definition) in `binds`. An
/// associated type of the template matches any type: whether it is that
/// one is the impl's selection's to prove ([`super::copycond`] proves the
/// copies of an aggregate with such an impl).
fn match_template(types: &Types, tpl: TyId, ty: TyId, binds: &mut Short<(u32, TyId), 8>) -> bool {
    match (types.kind(tpl), types.kind(ty)) {
        (TyKind::Param { def, .. } | TyKind::ConstParam { def, .. }, _) => {
            match binds.iter().find(|b| b.0 == def) {
                Some(&(_, prev)) => super::assoc::same_erased(types, prev, ty),
                None => {
                    binds.push((def, ty));
                    true
                }
            }
        }
        (
            TyKind::Adt {
                def: a, targs: x, ..
            },
            TyKind::Adt {
                def: b, targs: y, ..
            },
        ) => {
            let (x, y) = (types.list(x), types.list(y));
            a == b
                && x.len() == y.len()
                && x.iter()
                    .zip(y)
                    .all(|(&p, &q)| match_template(types, p, q, binds))
        }
        (TyKind::Tuple(x), TyKind::Tuple(y)) => {
            let (x, y) = (types.list(x), types.list(y));
            x.len() == y.len()
                && x.iter()
                    .zip(y)
                    .all(|(&p, &q)| match_template(types, p, q, binds))
        }
        (
            TyKind::Reference {
                mutable: m,
                referent: x,
                ..
            },
            TyKind::Reference {
                mutable: n,
                referent: y,
                ..
            },
        )
        | (
            TyKind::Pointer {
                mutable: m,
                pointee: x,
            },
            TyKind::Pointer {
                mutable: n,
                pointee: y,
            },
        ) => m == n && match_template(types, x, y, binds),
        (TyKind::Slice(x), TyKind::Slice(y)) => match_template(types, x, y, binds),
        (
            TyKind::Array {
                elem: x,
                len_lo: a,
                len_hi: b,
            },
            TyKind::Array {
                elem: y,
                len_lo: c,
                len_hi: d,
            },
        ) => (a, b) == (c, d) && match_template(types, x, y, binds),
        // A const-generic length meets any (core's `impl<T: Clone, const
        // N: usize> Clone for PolymorphicIter<[MaybeUninit<T>; N]>`).
        (TyKind::ArrayN { elem: x, len }, TyKind::Array { elem: y, .. }) => {
            matches!(types.kind(len), TyKind::ConstParam { .. })
                && match_template(types, x, y, binds)
        }
        (TyKind::Projection { .. }, _) => true,
        (TyKind::ArrayN { elem: x, len: a }, TyKind::ArrayN { elem: y, len: b }) => {
            match_template(types, a, b, binds) && match_template(types, x, y, binds)
        }
        // An object's arguments (`impl<T> Clone for Box<dyn Tr<T>>`) and a
        // function pointer's types, as [`super::traits::match_deferring`]
        // pairs them.
        (
            TyKind::Dynamic {
                shape: s, targs: x, ..
            },
            TyKind::Dynamic {
                shape: t, targs: y, ..
            },
        ) if s == t && (types.keeps_binders() || types.dyn_shape(s).binders == 0) => {
            let (x, y) = (types.list(x), types.list(y));
            x.len() == y.len()
                && (x.iter().zip(y)).all(|(&p, &q)| match_template(types, p, q, binds))
        }
        (
            TyKind::Function {
                binders: h,
                is_unsafe: u,
                c_abi: c,
                params: x,
                result: r,
            },
            TyKind::Function {
                binders: k,
                is_unsafe: v,
                c_abi: d,
                params: y,
                result: q,
            },
        ) if (u, c) == (v, d) && (h == k || !types.keeps_binders()) => {
            let (x, y) = (types.list(x), types.list(y));
            x.len() == y.len()
                && (x.iter().zip(y)).all(|(&p, &q)| match_template(types, p, q, binds))
                && match_template(types, r, q, binds)
        }
        _ => super::assoc::same_erased(types, tpl, ty),
    }
}
