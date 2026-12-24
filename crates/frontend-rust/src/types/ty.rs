//! Canonical types: one interned record per structure.
//!
//! A [`TyId`] names one canonical type. Structures are hash-consed, so two
//! spellings of one type share an ID and equality of canonical types is
//! equality of IDs. Child type lists (tuple elements, function parameters)
//! are themselves interned in one shared arena. The fixed prefix is
//! `never`, `()` and the nineteen primitives in [`crate::names::PRIMITIVES`]
//! order, so a primitive's ID is its primitive index plus two.

pub use super::conv::Conv;
use crate::literal::{FloatTy, IntTy};
use crate::names::FxMap;

mod erase;
mod listing;
mod table;

pub(super) use listing::Given;
pub(super) use table::Items;
pub use table::Kept;
use table::{Done, IdTable, kind_hash, list_hash};

/// What an opaque declaration's application, over its arguments, stands for.
type Reveal<'a> = &'a dyn Fn(&mut Types, u32, TyId, &[TyId]) -> Option<TyId>;

/// A substitution's parts done, by type and depth, and whether it opens
/// its binder ([`Types::open_binder`]).
#[derive(Default)]
struct Memo {
    done: Done,
    open: bool,
    /// Lists in order ([`Types::subst_in_order`]).
    forward: bool,
    /// Under arguments without bound regions, whatever the depth
    /// ([`Types::subst_given`]).
    flat: bool,
}

/// A canonical type ID.
pub type TyId = u32;

pub const NEVER: TyId = 0;
pub const UNIT: TyId = 1;
pub const BOOL: TyId = 2;
pub const CHAR: TyId = 3;
pub const STR: TyId = 4;
pub const I32: TyId = 7;
pub const U8: TyId = 11;
pub const U32: TyId = 13;
pub const USIZE: TyId = 16;
pub const F32: TyId = 17;
pub const F64: TyId = 18;
pub const F16: TyId = 19;
pub const F128: TyId = 20;
/// The integer types.
pub const INTEGERS: std::ops::RangeInclusive<TyId> = 5..=USIZE;

/// The canonical type of a primitive index.
#[inline]
pub fn prim(index: u32) -> TyId {
    index + 2
}

#[inline]
pub fn int_ty(ty: IntTy) -> TyId {
    match ty {
        IntTy::I8 => 5,
        IntTy::I16 => 6,
        IntTy::I32 => 7,
        IntTy::I64 => 8,
        IntTy::I128 => 9,
        IntTy::Isize => 10,
        IntTy::U8 => 11,
        IntTy::U16 => 12,
        IntTy::U32 => 13,
        IntTy::U64 => 14,
        IntTy::U128 => 15,
        IntTy::Usize => 16,
    }
}

#[inline]
pub fn float_ty(ty: FloatTy) -> TyId {
    match ty {
        FloatTy::F32 => 17,
        FloatTy::F64 => 18,
        FloatTy::F16 => 19,
        FloatTy::F128 => 20,
    }
}

/// Whether a const parameter of type `ty` is a scalar: an integer,
/// `bool` or `char` (not a constant evaluation aggregate).
#[inline]
pub fn is_scalar_param(ty: TyId) -> bool {
    ty == BOOL || ty == CHAR || as_int(ty).is_some()
}

/// The integer type a canonical type is, if any.
#[inline]
pub fn as_int(ty: TyId) -> Option<IntTy> {
    match ty {
        5 => Some(IntTy::I8),
        6 => Some(IntTy::I16),
        7 => Some(IntTy::I32),
        8 => Some(IntTy::I64),
        9 => Some(IntTy::I128),
        10 => Some(IntTy::Isize),
        11 => Some(IntTy::U8),
        12 => Some(IntTy::U16),
        13 => Some(IntTy::U32),
        14 => Some(IntTy::U64),
        15 => Some(IntTy::U128),
        16 => Some(IntTy::Usize),
        _ => None,
    }
}

#[inline]
pub fn as_float(ty: TyId) -> Option<FloatTy> {
    match ty {
        17 => Some(FloatTy::F32),
        18 => Some(FloatTy::F64),
        19 => Some(FloatTy::F16),
        20 => Some(FloatTy::F128),
        _ => None,
    }
}

/// Whether float bits `bits` of type `ty` have an all-ones exponent (an
/// infinity or NaN: a literal out of the type's range).
pub(super) fn float_is_infinite(bits: u128, ty: FloatTy) -> bool {
    let (exp_bits, mant_bits) = match ty {
        FloatTy::F16 => (5, 10),
        FloatTy::F32 => (8, 23),
        FloatTy::F64 => (11, 52),
        FloatTy::F128 => (15, 112),
    };
    let exp_mask = ((1u128 << exp_bits) - 1) << mant_bits;
    bits & exp_mask == exp_mask
}

/// Generic identities for type records: each parameter's owner and its
/// index among the owner's generics (an aggregate's or impl's lifetimes
/// first), and each generic aggregate's lifetime count and parameter
/// terms, which its reserved identity prints.
#[derive(Clone, Default)]
pub struct ParamNames {
    pub params: FxMap<u32, (u32, u32)>,
    pub adts: FxMap<u32, (u32, Vec<TyId>)>,
    /// A generic function's or constructor's own item type, which prints
    /// without its identity arguments (the semantic view).
    pub fns: FxMap<u32, TyId>,
    /// Functions whose written signature names a projection: their item
    /// type over it (the plain types view).
    pub written_fns: FxMap<u32, TyId>,
    /// Each `async` body's future number ([`super::generated`]).
    pub futures: FxMap<u32, u32>,
    /// The printed identity of each type when a view omits some (empty:
    /// every type prints as itself).
    pub ids: Vec<u32>,
    /// The published builtin auto traits by [`crate::names::library::AUTO_TRAITS`]
    /// index: a view prints their bounds by name and omits their `Self`.
    pub autos: [u32; 5],
}

impl ParamNames {
    /// The printed identity of `ty`.
    pub fn id(&self, ty: TyId) -> u32 {
        self.ids.get(ty as usize).copied().unwrap_or(ty)
    }

    /// The owner and record index of parameter `def` (its own
    /// definition and index when unnamed).
    pub fn param(&self, def: u32, index: u32) -> (u32, u32) {
        self.params.get(&def).copied().unwrap_or((def, index))
    }

    /// Whether `ty` is generic aggregate `def` over its own lifetimes and
    /// parameters, which a view prints as its reserved identity.
    pub fn is_identity(&self, types: &Types, ty: TyId) -> bool {
        let TyKind::Adt { def, args, targs } = types.kind(ty) else {
            return false;
        };
        let Some((lifetimes, params)) = self.adts.get(&def) else {
            return false;
        };
        let regions = types.list(args);
        regions.len() as u32 == *lifetimes
            && regions
                .iter()
                .enumerate()
                .all(|(i, &r)| r == Region::bound(0, i as u32).raw())
            && types.list(targs) == params.as_slice()
    }
}

/// A region: `'static`, a bound region `DEPTH:INDEX` of an enclosing
/// function binder, or a pending inference region. Packed in one word:
/// the top two bits are the tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Region(u32);

impl Region {
    pub const STATIC: Region = Region(0);
    /// The region of a dot call's autoref outside the semantic view: no
    /// recorded variable, but not `'static` (makes it fresh, so a
    /// by-value `Self` that is the borrow does not demand `'static`).
    pub const AUTOREF: Region = Region(2 << 30 | 0x3fff_ffff);

    pub fn bound(depth: u32, index: u32) -> Region {
        debug_assert!(depth < 1 << 14 && index < 1 << 16);
        Region(1 << 30 | depth << 16 | index)
    }

    pub fn var(id: u32) -> Region {
        debug_assert!(id < 1 << 30);
        Region(2 << 30 | id)
    }

    /// `(depth, index)` of a bound region.
    pub fn as_bound(self) -> Option<(u32, u32)> {
        (self.0 >> 30 == 1).then_some(((self.0 >> 16) & 0x3fff, self.0 & 0xffff))
    }

    pub fn as_var(self) -> Option<u32> {
        (self.0 >> 30 == 2).then_some(self.0 & 0x3fff_ffff)
    }

    /// The body view's numeric region identity: a pending region's own
    /// identity, a bound region with the top bit set over its depth and
    /// index, and `'static` as zero.
    pub fn raw(self) -> u32 {
        match self.as_bound() {
            Some((depth, index)) => 1 << 31 | depth << 16 | index,
            None => self.as_var().unwrap_or(0),
        }
    }

    /// The region of a [`Region::raw`] identity.
    pub fn from_raw(raw: u32) -> Region {
        if raw & 1 << 31 != 0 {
            Region::bound((raw >> 16) & 0x3fff, raw & 0xffff)
        } else if raw == 0 {
            Region::STATIC
        } else {
            Region::var(raw)
        }
    }

    #[inline(always)]
    pub(super) fn bits(self) -> u32 {
        self.0
    }

    pub fn write(self, out: &mut impl std::fmt::Write) -> std::fmt::Result {
        if let Some((depth, index)) = self.as_bound() {
            write!(out, "bound:{depth}:{index}")
        } else if let Some(id) = self.as_var() {
            write!(out, "region:{id}")
        } else {
            out.write_str("static")
        }
    }
}

/// An interned type list: the offset of its length word in the list arena.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct List(pub u32);

impl List {
    pub const EMPTY: List = List(0);
}

/// One canonical type structure: 16 bytes (unit test `kinds_are_compact`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TyKind {
    Never,
    Tuple(List),
    /// A primitive index in [`crate::names::PRIMITIVES`] order.
    Prim(u8),
    Array {
        elem: TyId,
        /// The length, split so the record keeps 4-byte alignment.
        len_lo: u32,
        len_hi: u32,
    },
    Slice(TyId),
    Pointer {
        mutable: bool,
        pointee: TyId,
    },
    Reference {
        mutable: bool,
        region: Region,
        referent: TyId,
    },
    /// A function pointer or signature; `c_abi` is its calling convention
    /// ([`Conv`]: Rust's, `extern "C"`, or C's with a variadic tail).
    Function {
        binders: u16,
        is_unsafe: bool,
        c_abi: Conv,
        params: List,
        result: TyId,
    },
    /// A function item; `args` are its early-bound lifetime arguments as
    /// [`Region::raw`] words (the region types; empty in the typer's)
    /// and `targs` its type and const arguments in declaration order: a
    /// function item's identity includes them even when its signature
    /// erases them.
    FnItem {
        def: u32,
        sig: TyId,
        args: List,
        targs: List,
    },
    /// A nominal struct or enum, named by its definition, with its
    /// lifetime arguments as [`Region::raw`] words and its type and const
    /// arguments. Its identity is reserved before its fields are
    /// elaborated ([`super::adt`]).
    Adt {
        def: u32,
        args: List,
        targs: List,
    },
    /// A type parameter: its definition and its ordinal among its
    /// owner's type and const parameters.
    Param {
        def: u32,
        index: u32,
    },
    /// A const parameter as a const term: its definition, ordinal and
    /// value type.
    ConstParam {
        def: u32,
        index: u32,
        ty: TyId,
    },
    /// A const value term: its scalar type and its bits in the value
    /// arena ([`Types::value`]).
    ConstValue {
        ty: TyId,
        value: u32,
    },
    /// An array whose length is a const term that is not a value.
    ArrayN {
        elem: TyId,
        len: TyId,
    },
    /// An associated type projection `<Self as Trait<..>>::Item`: the trait's
    /// associated type definition `def`, the trait application's region
    /// arguments as [`Region::raw`] words and its type and const arguments
    /// with `Self` first. A normalizable one is replaced by its
    /// implementation's definition ([`super::Typed::normalize`]); one over a
    /// parameter's assumption stays, equal only to itself.
    Projection {
        def: u32,
        /// The trait declaring `def`.
        owner: u32,
        args: List,
        targs: List,
    },
    /// A return-position `impl Trait` (the opaque type): opaque
    /// declaration `id` ([`super::Typed::opaques`]) applied to its
    /// captured lifetimes as [`Region::raw`] words and its captured type
    /// and const parameters' arguments. Its uses see only its declared
    /// bounds; concrete phases reveal its hidden type
    /// ([`super::Typed::reveal`]).
    Opaque {
        id: u32,
        args: List,
        targs: List,
    },
    /// A closure's anonymous type: closure `id`
    /// ([`super::Typed::closures`]) applied to its enclosing generic
    /// context, as an opaque type is: `args` its captured lifetimes as
    /// [`Region::raw`] words (the region types; empty in the typer's)
    /// and `targs` the enclosing item's type and const arguments.
    Closure {
        id: u32,
        args: List,
        targs: List,
    },
    /// A trait object `dyn for<..> Principal<..> + Autos + 'r`. `shape` is
    /// its interned identity words ([`Types::dyn_shape`]): the principal
    /// trait ([`crate::names::NONE`] for a marker-only object), the
    /// binder's region count, the equated associated type declarations and
    /// the auto traits, each sorted. `args` are the principal's lifetime
    /// arguments as [`Region::raw`] words and `targs` its type and const
    /// arguments without `Self`, then each equality's value in `shape`'s
    /// order; both lie under the object's binder (one level, as a function
    /// pointer's parts). `region` is the object lifetime bound, outside
    /// the binder.
    Dynamic {
        shape: List,
        args: List,
        targs: List,
        region: Region,
    },
    /// An extern type `unsafe extern { type V; }`, named by its
    /// definition: unsized without metadata (pointers to it are thin),
    /// with no value size or alignment.
    Foreign {
        def: u32,
    },
    /// A pattern type `base is pat` (`core::pat::pattern_type!`): `base`
    /// restricted to the values pattern `pat` accepts ([`PatternKind`]).
    /// It is a type of its own with its base's layout.
    Pattern {
        base: TyId,
        pat: u32,
    },
}

/// [`TyKind::Pattern`]'s pattern `!null` (`NonNull`'s field). A range
/// pattern is its [`Types::range_pattern`] index, from 1.
pub const NOT_NULL: u32 = 0;

/// The identity words of a [`TyKind::Dynamic`] ([`Types::dyn_shape`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DynShape<'a> {
    /// The principal trait, or [`crate::names::NONE`].
    pub principal: u32,
    /// The region count of the object's `for<..>` binder.
    pub binders: u32,
    /// The equated associated type declarations, sorted.
    pub assoc: &'a [u32],
    /// The auto traits, sorted and distinct.
    pub autos: &'a [u32],
}

impl TyKind {
    pub fn array(elem: TyId, len: u64) -> TyKind {
        TyKind::Array {
            elem,
            len_lo: len as u32,
            len_hi: (len >> 32) as u32,
        }
    }
}

/// A type's [`Types::is_sized`] bit in [`Types::flags`].
const SIZED: u8 = 1;
/// A type's [`Types::is_well_formed`] bit in [`Types::flags`].
const WELL_FORMED: u8 = 2;
/// A type's [`Types::has_params`] bit: it names a type or const
/// parameter.
const PARAMS: u8 = 4;
/// A type's region bit: erasing its regions changes it, so
/// [`Types::erase_regions`] stops at a type without one.
const REGIONS: u8 = 8;
/// A type's projection bit: it holds a [`TyKind::Projection`], which a
/// normalization may replace ([`Types::has_projections`]).
const PROJECTIONS: u8 = 16;
/// A type's opaque bit: it holds a [`TyKind::Opaque`], which a reveal
/// replaces ([`Types::has_opaques`]).
const OPAQUES: u8 = 32;
/// A type's trait result bit: it holds an opaque application of a trait
/// method's result, which a use whose `Self` selects an impl normalizes
/// to that impl's implementation ([`Types::has_trait_results`]).
const TRAIT_RESULTS: u8 = 64;
/// A type's closure bit: it holds a [`TyKind::Closure`], whose body's
/// analysis decides its traits and results ([`Types::is_settled`]).
const CLOSURES: u8 = 128;

/// The arguments of one substitution ([`Types::subst`]): the item's
/// region parameters (`bound(depth, i)` at the root's level) when
/// `regions` is given, and its type and const parameters by ordinal.
#[derive(Clone, Copy, Debug)]
pub struct Subst<'s> {
    pub regions: Option<&'s [Region]>,
    pub types: &'s [TyId],
}

/// The last field of an unsized aggregate ([`Types::mark_unsized`]).
#[derive(Clone, Copy, Debug)]
pub enum LastField {
    /// The type parameter at this position, directly or as another
    /// aggregate's.
    Param(u32),
    /// Another type, over the aggregate's parameters.
    Fixed(TyId),
}

/// The extent of a [`Types`] table ([`Types::mark`]).
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    kinds: usize,
    lists: usize,
    values: usize,
    reveals: usize,
    earlier: usize,
    envs: usize,
    erased: usize,
    settled: usize,
}

impl Mark {
    /// The number of types interned at the mark: a rollback to it keeps
    /// every type id below.
    pub fn types(self) -> usize {
        self.kinds
    }
}

/// A closure's shape: what its anonymous type means, stated as its
/// enclosing body's typing completes ([`super::closure`]).
#[derive(Clone, Copy, Debug)]
pub struct ClosureShape {
    /// Its signature, a function pointer type over the enclosing
    /// generics (its binder holds the inputs' quantified lifetimes).
    pub sig: TyId,
    /// The environment's field types in capture order, over the
    /// enclosing generics.
    pub fields: List,
    /// The enclosing generics' identity arguments (the closure type's
    /// `targs` inside its own body).
    pub identity: List,
    /// `Fn` 0, `FnMut` 1, `FnOnce` 2.
    pub kind: u8,
    /// The closure's type over its identity arguments.
    pub ty: TyId,
    /// Its body's signature: the environment receiver (`&Self` for
    /// `Fn`, `&mut Self` for `FnMut`, `Self` for `FnOnce`), then the
    /// inputs.
    pub call: TyId,
    /// Whether its environment is `Copy` given Copy fields (no mutable
    /// borrow captured).
    pub copy_fields: bool,
    /// The generated body it is: an async body, a `gen` block or a
    /// `#[coroutine]` closure, which no call reaches.
    pub generated: Option<super::generated::Generated>,
    /// A `gen` block's or coroutine's yielded type over the enclosing
    /// generics ([`NONE`](crate::names::NONE) for an async body).
    pub yields: TyId,
    /// The futures its calls give, an async closure's.
    pub futures: Option<super::asyncclosure::Futures>,
    /// The async closure whose calls give it, a future
    /// ([`super::asyncclosure`]), or [`NONE`](crate::names::NONE).
    pub maker: u32,
    /// The types its suspensions hold, over the enclosing generics: a
    /// generated body's once its BodyIR is planned ([`super::witness`]).
    pub witnesses: Option<List>,
}

impl ClosureShape {
    /// Whether its values are `Copy` when its fields are: a stated
    /// environment's, but a generated body's never.
    pub fn copies(&self) -> bool {
        self.copy_fields && self.generated.is_none()
    }

    /// Whether no expression makes it: an async closure's future, whose
    /// body is the closure's.
    pub fn is_call_future(&self) -> bool {
        self.maker != crate::names::NONE
    }
}

/// The canonical type table.
pub struct Types {
    kinds: Vec<TyKind>,
    /// Per type, its [`SIZED`] and [`WELL_FORMED`] bits, derived from its
    /// children's bits when it is interned. Children are interned first, so
    /// each query is one load however deep or shared the structure is.
    flags: Vec<u8>,
    lists: Vec<u32>,
    /// The library's first callable trait (`Fn`; `FnMut` and `FnOnce`
    /// follow at steps of 3), or `NONE` ([`Types::object_level`]).
    pub fn_traits: u32,
    /// The types by kind and the lists by items: their ids alone.
    map: IdTable,
    list_map: IdTable,
    /// Per aggregate definition, its interned instances with region
    /// arguments (they share the erased identity's sized bit).
    instances: FxMap<u32, Vec<TyId>>,
    /// The bits of the const value terms, interned.
    values: Vec<[u32; 4]>,
    value_map: FxMap<u128, u32>,
    /// The type parameters relaxed by `?Sized`.
    unsized_params: FxMap<u32, ()>,
    /// The type parameters a written `Sized` bound sizes again despite
    /// their `?Sized` (`X: ?Sized + Sized`; object typing diagnostics).
    resized_params: FxMap<u32, ()>,
    /// Whether the program names an object type ([`Types::dynamic`]).
    pub objects: bool,
    /// The unsized aggregate definitions ([`Types::mark_unsized`]) as a
    /// bit set: each generic aggregate interned asks.
    unsized_adts: Vec<u64>,
    /// Per unsized aggregate definition whose last field is one of its
    /// type parameters (directly or as another such aggregate's), that
    /// parameter's position: an instance is sized when its argument there
    /// is (`W<[u8; 2]>` of `struct W<T: ?Sized>(T)`).
    tail_params: FxMap<u32, u32>,
    /// Every other unsized aggregate definition's last field: the
    /// metadata of a pointer to one is that field's (`OsStr`'s bytes), or
    /// none over an extern type.
    fixed_tails: FxMap<u32, TyId>,
    /// The least type [`Types::mark_unsized`] cleared since the last
    /// [`Types::refresh_sizes`]: the types interned after it may hold its
    /// stale sized bit ([`u32::MAX`]: none).
    stale_sizes: TyId,
    /// Per generic associated type declaration (the family), its own
    /// lifetime and type/const parameter counts: a projection's argument
    /// lists end with them, after the trait application's.
    families: FxMap<u32, (u32, u32)>,
    /// The region arguments marking a declared function item type in the
    /// semantic view, dropped by substitution; empty otherwise.
    pub item_marker: List,
    /// An opaque declaration of a member's result: its owner's type and
    /// const parameter count and whether the owner is a trait (whose
    /// `Self` prints last). Its application prints its own parameters
    /// first (the view).
    pub opaque_order: FxMap<u32, (u32, bool)>,
    /// The least extent a rollback truncated the table to since
    /// [`Types::take_rolled`] last asked: the declaration proofs' auto
    /// trait cache forgets the ids at or above it.
    rolled: usize,
    /// The same extent for the semantic view's contract memo
    /// ([`Types::take_rolled_contracts`]).
    rolled_contracts: usize,
    /// The least extent the lists were truncated to since
    /// [`Types::take_rolled_lists`] last asked.
    rolled_lists: usize,
    /// How many rollbacks the table has seen ([`Types::rollbacks`]).
    rollbacks: u32,
    /// Types the semantic view does not list where they were interned
    /// ([`Types::hide`]): each prints where a later interning first
    /// meets it, or never.
    /// Whether interning hides a new type and leaves a hidden one it
    /// meets so ([`Types::hide`]): the semantic view lists what a
    /// parameter environment implies only where something else names it.
    pub(super) quiet: bool,
    hidden: FxMap<TyId, ()>,
    /// The erased types instantiation keeps ([`Types::keep_erased`]).
    erased: erase::Erased,
    /// The answers about settled applications.
    pub(super) settled: super::settled::Settled,
    /// The hidden types a substitution never reveals ([`Types::seal`]).
    sealed: FxMap<TyId, ()>,
    /// Each hidden type an interning met, with the table's extent then.
    reveals: Vec<(u32, TyId)>,
    /// Types the semantic view lists earlier than they were interned:
    /// each before the type interned at the extent it holds
    /// ([`Types::list_earlier`]), in recording order.
    earlier: Vec<(u32, TyId)>,
    /// The types of `earlier`.
    listed_earlier: FxMap<TyId, ()>,
    /// Per closure id ([`TyKind::Closure`]), its shape.
    pub closures: Vec<ClosureShape>,
    /// A closure application's environment field types under other
    /// arguments than its identity, stated where it is substituted.
    closure_envs: FxMap<(u32, List), List>,
    /// The applications of each closure whose environments were asked for
    /// before capture analysis stated its fields ([`Types::state_fields`]).
    early_envs: FxMap<u32, Vec<List>>,
    /// The types the plain types view lists: those interned before the
    /// closures' call signatures, which serve only their bodies
    /// ([`Types::unlist_rest`]).
    listed: u32,
    /// The aggregate const values (`adt_const_params`): each its variant
    /// (`NONE` for a tuple or array) and its fields' value bits, an
    /// aggregate field's being its index here. A value term of an
    /// aggregate type holds its index as its bits. Never rolled back: a
    /// memoized argument's term is interned again from its bits.
    aggregates: Vec<(u32, Box<[u128]>)>,
    aggregate_map: FxMap<(u32, Box<[u128]>), u32>,
    /// The range patterns of [`TyKind::Pattern`], each its inclusive
    /// ranges' bounds in the base's bits; index 0 is [`NOT_NULL`].
    /// Never rolled back, as [`Types::aggregates`].
    patterns: Vec<Box<[(u128, u128)]>>,
    pattern_map: FxMap<Box<[(u128, u128)]>, u32>,
}

impl Types {
    /// The function item a callee of type `t` calls, itself or behind the
    /// one reference a call derefs without a callable trait (`(&g)(5)`);
    /// any other type (or none) as it is.
    pub fn called_item(&self, t: TyId) -> TyId {
        if t == crate::names::NONE {
            return t;
        }
        match self.kind(t) {
            TyKind::Reference { referent, .. }
                if matches!(self.kind(referent), TyKind::FnItem { .. }) =>
            {
                referent
            }
            _ => t,
        }
    }

    /// Closure `id`'s environment field types under its application's
    /// type arguments `targs`, stated for later immutable readers
    /// ([`Types::closure_env`]).
    pub fn closure_fields(&mut self, id: u32, targs: List) -> List {
        let Some(&shape) = self.closures.get(id as usize) else {
            return List::EMPTY;
        };
        if targs == shape.identity {
            return shape.fields;
        }
        if let Some(&done) = self.closure_envs.get(&(id, targs)) {
            return done;
        }
        let list = self.over(shape.fields, targs);
        self.closure_envs.insert((id, targs), list);
        if !shape.copy_fields {
            self.early_envs.entry(id).or_default().push(targs);
        }
        list
    }

    /// States the environment fields of closure `id`, and with them those
    /// of its applications met before.
    pub fn state_fields(&mut self, id: u32, fields: List) {
        let shape = &mut self.closures[id as usize];
        shape.fields = fields;
        shape.copy_fields = true;
        for targs in self.early_envs.remove(&id).unwrap_or_default() {
            // (A rollback may have dropped one.)
            if self.closure_envs.contains_key(&(id, targs)) {
                let list = self.over(fields, targs);
                self.closure_envs.insert((id, targs), list);
            }
        }
    }

    /// The types closure `id`'s suspensions hold under its application's
    /// type arguments `targs`, once stated.
    pub fn closure_witnesses(&mut self, id: u32, targs: List) -> Option<List> {
        let shape = self.closures[id as usize];
        let held = shape.witnesses?;
        Some(match targs == shape.identity {
            true => held,
            false => self.over(held, targs),
        })
    }

    /// The types `items` of a closure's shape under type arguments `targs`.
    fn over(&mut self, items: List, targs: List) -> List {
        let args = self.list(targs).to_vec();
        let subst = Subst {
            regions: None,
            types: &args,
        };
        let items = self.list(items).to_vec();
        let items: Vec<TyId> = (items.into_iter()).map(|t| self.subst(t, subst)).collect();
        self.intern_list(&items)
    }

    /// The closure a callee of type `ty` is, behind references.
    pub fn closure_callee(&self, mut ty: TyId) -> Option<u32> {
        loop {
            match self.kind(ty) {
                TyKind::Closure { id, .. } => return Some(id),
                TyKind::Reference { referent, .. } => ty = referent,
                _ => return None,
            }
        }
    }

    /// States closure `id`'s environment under `targs` as `fields` (a
    /// rewritten form of [`Types::closure_fields`]'), unless it is the
    /// identity's.
    pub fn state_closure_env(&mut self, id: u32, targs: List, fields: List) {
        if self
            .closures
            .get(id as usize)
            .is_some_and(|s| s.identity != targs)
        {
            self.closure_envs.insert((id, targs), fields);
        }
    }

    /// The stated environments ([`Types::state_closure_env`]) in key
    /// order.
    pub fn stated_closure_envs(&self) -> Vec<((u32, List), List)> {
        let mut out: Vec<((u32, List), List)> =
            self.closure_envs.iter().map(|(&k, &v)| (k, v)).collect();
        out.sort_unstable_by_key(|&((id, targs), _)| (id, targs.0));
        out
    }

    /// Closure `id`'s environment field types under `targs`, if stated.
    pub fn closure_env(&self, id: u32, targs: List) -> Option<&[TyId]> {
        let shape = self.closures.get(id as usize)?;
        if targs == shape.identity {
            return Some(self.list(shape.fields));
        }
        self.closure_envs.get(&(id, targs)).map(|&l| self.list(l))
    }

    /// The field types of tuple `t` or of closure `t`'s environment, none
    /// of another type.
    pub fn product(&self, t: TyId) -> &[TyId] {
        match self.kind(t) {
            TyKind::Tuple(list) => self.list(list),
            TyKind::Closure { id, targs, .. } => self.closure_env(id, targs).unwrap_or(&[]),
            _ => &[],
        }
    }

    /// The table with `never`, `()` and the primitives.
    pub fn new() -> Types {
        let mut types = Types {
            kinds: Vec::new(),
            flags: Vec::new(),
            lists: vec![0],
            fn_traits: crate::names::NONE,
            map: IdTable::default(),
            list_map: IdTable::default(),
            instances: FxMap::default(),
            values: Vec::new(),
            value_map: FxMap::default(),
            unsized_params: Default::default(),
            resized_params: Default::default(),
            objects: false,
            unsized_adts: Vec::new(),
            tail_params: Default::default(),
            fixed_tails: Default::default(),
            stale_sizes: TyId::MAX,
            families: Default::default(),
            item_marker: List::EMPTY,
            opaque_order: FxMap::default(),
            rolled: usize::MAX,
            rolled_contracts: usize::MAX,
            rolled_lists: usize::MAX,
            rollbacks: 0,
            quiet: false,
            hidden: FxMap::default(),
            erased: Default::default(),
            settled: Default::default(),
            sealed: FxMap::default(),
            reveals: Vec::new(),
            earlier: Vec::new(),
            listed_earlier: FxMap::default(),
            closures: Vec::new(),
            closure_envs: FxMap::default(),
            early_envs: FxMap::default(),
            listed: u32::MAX,
            aggregates: Vec::new(),
            aggregate_map: FxMap::default(),
            patterns: vec![Box::default()],
            pattern_map: FxMap::default(),
        };
        types.intern(TyKind::Never);
        types.intern(TyKind::Tuple(List::EMPTY));
        for index in 0..crate::names::PRIMITIVES.len() {
            types.intern(TyKind::Prim(index as u8));
        }
        types
    }

    pub fn len(&self) -> usize {
        self.kinds.len()
    }

    /// The count of types the plain types view lists.
    pub fn listed(&self) -> u32 {
        self.listed.min(self.kinds.len() as u32)
    }

    /// Lists none of the types interned from here on.
    pub fn unlist_rest(&mut self) {
        self.listed = self.kinds.len() as u32;
    }

    /// The table's extent, to [`Types::rollback`] scratch interning to.
    pub fn mark(&self) -> Mark {
        Mark {
            kinds: self.kinds.len(),
            lists: self.lists.len(),
            values: self.values.len(),
            reveals: self.reveals.len(),
            earlier: self.earlier.len(),
            envs: self.closure_envs.len(),
            erased: self.erased.mark(),
            settled: self.settled.mark(),
        }
    }

    /// The least extent rolled back to since the last call, if any.
    pub fn take_rolled(&mut self) -> Option<TyId> {
        let rolled = std::mem::replace(&mut self.rolled, usize::MAX);
        (rolled != usize::MAX).then_some(rolled as TyId)
    }

    /// The least extent rolled back to since this asked last, if any (the
    /// contract memo's own watermark: [`Types::take_rolled`] belongs to
    /// the declaration proofs).
    pub fn take_rolled_contracts(&mut self) -> Option<usize> {
        let rolled = std::mem::replace(&mut self.rolled_contracts, usize::MAX);
        (rolled != usize::MAX).then_some(rolled)
    }

    /// The least extent of the lists rolled back to since the last call: a
    /// memo of lists keeps those that end below it, whose types are older
    /// still ([`super::paramenv::EnvCache`]).
    pub fn take_rolled_lists(&mut self) -> Option<u32> {
        let rolled = std::mem::replace(&mut self.rolled_lists, usize::MAX);
        (rolled != usize::MAX).then_some(rolled as u32)
    }

    /// How many rollbacks the table has seen: a memo of interned ids
    /// taken at one count is valid while it stays the same.
    pub fn rollbacks(&self) -> u32 {
        self.rollbacks
    }

    /// [`Self::rollback`] to `mark` when anything was interned since
    /// (a scratch check that interned nothing keeps the memos the
    /// rollback generation guards).
    pub fn rollback_grown(&mut self, mark: Mark) {
        if self.grown(mark) {
            self.rollback(mark);
        }
    }

    /// Whether a type, list or value was interned since `mark`.
    pub fn grown(&self, mark: Mark) -> bool {
        self.kinds.len() > mark.kinds
            || self.lists.len() > mark.lists
            || self.values.len() > mark.values
    }

    /// Forgets every type, list and value interned since `mark` (a
    /// declaration proof's scratch structure, which no record keeps).
    pub fn rollback(&mut self, mark: Mark) {
        if self.kinds.len() == mark.kinds
            && self.lists.len() == mark.lists
            && self.values.len() == mark.values
            && self.reveals.len() == mark.reveals
            && self.earlier.len() == mark.earlier
            && self.closure_envs.len() == mark.envs
            && self.erased.mark() == mark.erased
        {
            return;
        }
        let len = self.kinds.len();
        self.rollbacks = self.rollbacks.wrapping_add(1);
        self.rolled = self.rolled.min(mark.kinds);
        self.rolled_contracts = self.rolled_contracts.min(mark.kinds);
        self.rolled_lists = self.rolled_lists.min(mark.lists);
        // Newest first: an aggregate's instance list is ascending, so its
        // rolled-back instances are its last ones (in ascending order, a
        // scratch `Y<u8>` before `Y<<u8 as P>::Out>` stayed listed, and
        // `mark_unsized(Y)` later cleared the sizedness of the unrelated
        // type that reused its id).
        for id in (mark.kinds..self.kinds.len()).rev() {
            let kind = self.kinds[id];
            self.map.remove(kind_hash(&kind), id as u32);
            if let TyKind::Adt { def, .. } = kind
                && let Some(all) = self.instances.get_mut(&def)
                && all.last() == Some(&(id as TyId))
            {
                all.pop();
            }
        }
        self.kinds.truncate(mark.kinds);
        self.flags.truncate(mark.kinds);
        self.erased.rollback(mark.erased, mark.kinds);
        (self.settled).rollback(mark.settled, mark.kinds, mark.lists);
        let mut at = mark.lists;
        while at < self.lists.len() {
            let len = self.lists[at] as usize;
            let hash = list_hash(&self.lists[at + 1..at + 1 + len]);
            self.list_map.remove(hash, at as u32);
            at += 1 + len;
        }
        self.lists.truncate(mark.lists);
        for value in mark.values..self.values.len() {
            let bits = self.value(value as u32);
            self.value_map.remove(&bits);
        }
        self.values.truncate(mark.values);
        // An environment stated since the mark ([`Types::closure_fields`])
        // may name lists that are gone.
        if self.closure_envs.len() > mark.envs {
            let gone = |l: List| l.0 as usize >= mark.lists;
            (self.closure_envs).retain(|&(_, targs), fields| !gone(targs) && !gone(*fields));
        }
        // Only the types interned since the mark are forgotten: the work
        // is proportional to them, not to every hidden or earlier-listed
        // type (a proof key per goal hides one).
        if !self.hidden.is_empty() || !self.reveals.is_empty() {
            for (_, id) in self.reveals.drain(mark.reveals.min(self.reveals.len())..) {
                self.hidden.insert(id, ());
            }
            if !self.hidden.is_empty() {
                for id in mark.kinds..len {
                    self.hidden.remove(&(id as TyId));
                }
            }
        }
        if !self.sealed.is_empty() {
            for id in mark.kinds..len {
                self.sealed.remove(&(id as TyId));
            }
        }
        // An entry recorded before the mark names a type below it.
        if self.earlier.len() > mark.earlier {
            let tail: Vec<(u32, TyId)> = self.earlier.drain(mark.earlier..).collect();
            let kept = tail
                .into_iter()
                .filter(|&(_, id)| (id as usize) < mark.kinds);
            self.earlier.extend(kept);
        }
        if !self.listed_earlier.is_empty() {
            for id in mark.kinds..len {
                self.listed_earlier.remove(&(id as TyId));
            }
        }
    }

    pub fn kind(&self, ty: TyId) -> TyKind {
        self.kinds[ty as usize]
    }

    pub fn intern(&mut self, kind: TyKind) -> TyId {
        let hash = kind_hash(&kind);
        let kinds = &self.kinds;
        if let Some(id) = self.map.find(hash, |id| kinds[id as usize] == kind) {
            if !self.hidden.is_empty() && !self.quiet && self.hidden.remove(&id).is_some() {
                self.reveals.push((self.kinds.len() as u32, id));
            }
            return id;
        }
        let id = self.kinds.len() as TyId;
        let flags = self.derive_flags(kind) & !(REGIONS | OPAQUES | TRAIT_RESULTS)
            | self.region_flag(kind)
            | self.projection_flag(kind)
            | self.opaque_flag(kind);
        self.kinds.push(kind);
        self.flags.push(flags);
        self.map.insert(hash, id);
        if self.quiet {
            self.hidden.insert(id, ());
        }
        if let TyKind::Adt { def, args, targs } = kind
            && (args != List::EMPTY || targs != List::EMPTY)
        {
            self.instances.entry(def).or_default().push(id);
        }
        id
    }

    /// Whether type parameter `def` is relaxed by `?Sized`.
    pub fn is_unsized_param(&self, def: u32) -> bool {
        self.unsized_params.contains_key(&def)
    }

    /// Records that type parameter `def` writes `?Sized` and a `Sized`
    /// bound too.
    pub fn note_resized(&mut self, def: u32) {
        self.resized_params.insert(def, ());
    }

    /// Whether type parameter `def` writes `?Sized` and a `Sized` bound
    /// ([`Types::note_resized`]): it is sized by that written bound only.
    pub fn is_resized_param(&self, def: u32) -> bool {
        self.resized_params.contains_key(&def)
    }

    /// The type parameter `def` at `index`; `sized` is false for a
    /// `?Sized` parameter. The first interning decides its flags.
    pub fn param(&mut self, def: u32, index: u32, sized: bool) -> TyId {
        if !sized {
            self.unsized_params.insert(def, ());
        }
        let ty = self.intern(TyKind::Param { def, index });
        // An aggregate's parameters are interned at its reservation,
        // before their bounds are known.
        if !sized {
            self.flags[ty as usize] &= !SIZED;
        }
        ty
    }

    /// Clears the sized bit of concrete aggregate instance `ty` whose
    /// completed storage tail is unsized though its reserved identity
    /// reads sized (a projected last field, unsizing's
    /// [`super::tails::settle_instance_sizes`]).
    pub fn clear_sized(&mut self, ty: TyId) {
        self.flags[ty as usize] &= !SIZED;
    }

    /// The const value term of `bits` with scalar type `ty`.
    pub fn const_value(&mut self, ty: TyId, bits: u128) -> TyId {
        let next = self.values.len() as u32;
        let value = *self.value_map.entry(bits).or_insert(next);
        if value == next {
            self.values
                .push([0, 1, 2, 3].map(|word| (bits >> (32 * word)) as u32));
        }
        self.intern(TyKind::ConstValue { ty, value })
    }

    /// The value term of aggregate type `ty` with `variant` (`NONE` for a
    /// tuple or array) and field value bits `fields`.
    pub fn const_aggregate(&mut self, ty: TyId, variant: u32, fields: Box<[u128]>) -> TyId {
        let next = self.aggregates.len() as u32;
        let index = *self
            .aggregate_map
            .entry((variant, fields.clone()))
            .or_insert(next);
        if index == next {
            self.aggregates.push((variant, fields));
        }
        self.const_value(ty, u128::from(index))
    }

    /// The [`TyKind::Pattern`] pattern of inclusive ranges `ranges`
    /// (bounds in the base's bits, at most two ranges), interned.
    pub fn range_pattern(&mut self, ranges: &[(u128, u128)]) -> u32 {
        if let Some(&pat) = self.pattern_map.get(ranges) {
            return pat;
        }
        let pat = self.patterns.len() as u32;
        self.patterns.push(ranges.into());
        self.pattern_map.insert(ranges.into(), pat);
        pat
    }

    /// Range pattern `pat`'s inclusive ranges (none for [`NOT_NULL`]).
    pub fn pattern_ranges(&self, pat: u32) -> &[(u128, u128)] {
        &self.patterns[pat as usize]
    }

    /// Whether `bits` is in one of range pattern `pat`'s ranges, which may
    /// wrap around.
    pub fn pattern_has(&self, pat: u32, bits: u128) -> bool {
        (self.pattern_ranges(pat).iter()).any(|&(lo, hi)| match lo <= hi {
            true => (lo..=hi).contains(&bits),
            false => bits >= lo || bits <= hi,
        })
    }

    /// Pattern `pat` of table `from` in this table.
    pub fn pattern_from(&mut self, from: &Types, pat: u32) -> u32 {
        match pat {
            NOT_NULL => NOT_NULL,
            _ => self.range_pattern(from.pattern_ranges(pat)),
        }
    }

    /// Interned aggregate `index`'s variant ([`NONE`] for a tuple or
    /// array) and field bits.
    pub fn aggregate(&self, index: u32) -> (u32, &[u128]) {
        let (variant, fields) = &self.aggregates[index as usize];
        (*variant, fields)
    }

    /// The bits of a const value term's arena entry.
    pub fn value(&self, value: u32) -> u128 {
        self.values[value as usize]
            .iter()
            .rev()
            .fold(0, |bits, &word| (bits << 32) | u128::from(word))
    }

    /// The `usize` value term of a known array length.
    pub fn as_value_term(&mut self, len: u64) -> TyId {
        self.const_value(USIZE, u128::from(len))
    }

    /// The value of a const term, when it is one.
    pub fn as_value(&self, ty: TyId) -> Option<(TyId, u128)> {
        match self.kind(ty) {
            TyKind::ConstValue { ty, value } => Some((ty, self.value(value))),
            _ => None,
        }
    }

    /// An array of `elem` whose length is the const term `len`: a sized
    /// array when the term is a value.
    pub fn array_of(&mut self, elem: TyId, len: TyId) -> TyId {
        match self.as_value(len) {
            Some((_, bits)) => self.intern(TyKind::array(elem, bits as u64)),
            None => self.intern(TyKind::ArrayN { elem, len }),
        }
    }

    /// The identity words of trait object shape `shape`.
    /// How many lifetimes object type `ty`'s own binder declares (0 for
    /// another type).
    pub fn dyn_binders(&self, ty: TyId) -> u32 {
        match self.kind(ty) {
            TyKind::Dynamic { shape, .. } => self.dyn_shape(shape).binders,
            _ => 0,
        }
    }

    /// Whether object type `ty` declares lifetimes of its own or writes
    /// equalities (whose owners may be quantified supertraits).
    pub fn dyn_quantifies(&self, ty: TyId) -> bool {
        match self.kind(ty) {
            TyKind::Dynamic { shape, .. } => {
                let s = self.dyn_shape(shape);
                s.binders > 0 || !s.assoc.is_empty()
            }
            _ => false,
        }
    }

    pub fn dyn_shape(&self, shape: List) -> DynShape<'_> {
        let words = self.list(shape);
        let count = words[2] as usize;
        DynShape {
            principal: words[0],
            binders: words[1],
            assoc: &words[3..3 + count],
            autos: &words[3 + count..],
        }
    }

    /// The binder levels a trait object's arguments sit under, by its
    /// shape words: a callable principal's signature is lowered at the
    /// object's own level (no binder of its own, closure typing's
    /// [`super::callobj`]), another object's arguments one level in. (An
    /// item lifetime in `&dyn Fn() -> &'c u8` is the body's `'c`:
    /// `quantified-dispatch/outer-wrong`.)
    pub fn object_level(&self, words: &[u32]) -> u32 {
        let first = self.fn_traits;
        let principal = words.first().copied().unwrap_or(crate::names::NONE);
        let callable = first != crate::names::NONE
            && principal >= first
            && matches!(principal - first, 0 | 3 | 6);
        u32::from(!(callable && words.get(1) == Some(&0)))
    }

    /// The interned shape of a trait object: `assoc` and `autos` sorted
    /// and distinct.
    pub fn intern_dyn_shape(
        &mut self,
        principal: u32,
        binders: u32,
        assoc: &[u32],
        autos: &[u32],
    ) -> List {
        let mut words = Vec::with_capacity(3 + assoc.len() + autos.len());
        words.extend_from_slice(&[principal, binders, assoc.len() as u32]);
        words.extend_from_slice(assoc);
        words.extend_from_slice(autos);
        self.intern_list(&words)
    }

    /// Whether object shapes `s` and `t` agree up to their binders' region
    /// counts, which region erasure clears ([`Self::erased_shape`]: a
    /// closure over `&dyn Fn(&str) -> usize` meets its erased
    /// `FnOnce<(&dyn Fn(&str) -> usize,)>` application).
    pub fn same_erased_shape(&self, s: List, t: List) -> bool {
        if s == t || self.keeps_binders() {
            return s == t;
        }
        let (x, y) = (self.list(s), self.list(t));
        x.len() == y.len() && x[0] == y[0] && x[2..] == y[2..]
    }

    /// The trait object `dyn Principal<args, targs> + autos + 'region`
    /// over `shape`.
    pub fn dynamic(
        &mut self,
        shape: List,
        args: &[Region],
        targs: &[TyId],
        region: Region,
    ) -> TyId {
        self.objects = true;
        let raws: Vec<u32> = args.iter().map(|r| r.raw()).collect();
        let args = self.intern_list(&raws);
        let targs = self.intern_list(targs);
        self.intern(TyKind::Dynamic {
            shape,
            args,
            targs,
            region,
        })
    }

    /// The [`REGIONS`] bit of a new structure.
    fn region_flag(&self, kind: TyKind) -> u8 {
        let bit = |ty: TyId| self.flags[ty as usize] & REGIONS;
        let list = |l: List| self.list(l).iter().fold(0, |acc, &t| acc | bit(t));
        let own = |b: bool| if b { REGIONS } else { 0 };
        match kind {
            TyKind::Never
            | TyKind::Foreign { .. }
            | TyKind::Prim(_)
            | TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. } => 0,
            TyKind::Tuple(items) => list(items),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                bit(elem)
            }
            TyKind::Pointer { pointee, .. } | TyKind::Pattern { base: pointee, .. } => bit(pointee),
            TyKind::Reference {
                region, referent, ..
            } => own(region != Region::STATIC) | bit(referent),
            TyKind::Function {
                binders,
                params,
                result,
                ..
            } => own(binders != 0) | list(params) | bit(result),
            TyKind::FnItem {
                sig, args, targs, ..
            } => own(args != List::EMPTY) | bit(sig) | list(targs),
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. }
            | TyKind::Closure { args, targs, .. } => own(args != List::EMPTY) | list(targs),
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let binders = self.list(shape).get(1).copied().unwrap_or(0);
                own(region != Region::STATIC || args != List::EMPTY || binders != 0) | list(targs)
            }
        }
    }

    /// The [`PROJECTIONS`] bit of a new structure.
    fn projection_flag(&self, kind: TyKind) -> u8 {
        let bit = |ty: TyId| self.flags[ty as usize] & PROJECTIONS;
        let list = |l: List| self.list(l).iter().fold(0, |acc, &t| acc | bit(t));
        match kind {
            TyKind::Never
            | TyKind::Foreign { .. }
            | TyKind::Prim(_)
            | TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. } => 0,
            TyKind::Projection { .. } => PROJECTIONS,
            TyKind::Tuple(items) => list(items),
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => bit(elem),
            TyKind::ArrayN { elem, len } => bit(elem) | bit(len),
            TyKind::Pointer { pointee: inner, .. }
            | TyKind::Reference {
                referent: inner, ..
            } => bit(inner),
            TyKind::Function { params, result, .. } => list(params) | bit(result),
            TyKind::FnItem { sig, targs, .. } => bit(sig) | list(targs),
            TyKind::Adt { targs, .. }
            | TyKind::Opaque { targs, .. }
            | TyKind::Closure { targs, .. }
            | TyKind::Dynamic { targs, .. } => list(targs),
        }
    }

    /// The [`OPAQUES`], [`TRAIT_RESULTS`] and [`CLOSURES`] bits of a new
    /// structure.
    fn opaque_flag(&self, kind: TyKind) -> u8 {
        let bit = |ty: TyId| self.flags[ty as usize] & (OPAQUES | TRAIT_RESULTS | CLOSURES);
        let list = |l: List| self.list(l).iter().fold(0, |acc, &t| acc | bit(t));
        match kind {
            TyKind::Opaque { id, targs, .. } => {
                OPAQUES
                    | list(targs)
                    | if self.is_trait_result(id) {
                        TRAIT_RESULTS
                    } else {
                        0
                    }
            }
            TyKind::Tuple(items) => list(items),
            TyKind::Array { elem, .. } | TyKind::Slice(elem) | TyKind::ArrayN { elem, .. } => {
                bit(elem)
            }
            TyKind::Pointer { pointee: inner, .. }
            | TyKind::Reference {
                referent: inner, ..
            }
            | TyKind::Pattern { base: inner, .. } => bit(inner),
            TyKind::Function { params, result, .. } => list(params) | bit(result),
            TyKind::FnItem { sig, targs, .. } => bit(sig) | list(targs),
            TyKind::Closure { targs, .. } => CLOSURES | list(targs),
            TyKind::Adt { targs, .. }
            | TyKind::Projection { targs, .. }
            | TyKind::Dynamic { targs, .. } => list(targs),
            _ => 0,
        }
    }

    /// Whether the type names only finished declarations and no region: no
    /// parameter, projection, opaque type or closure.
    pub fn is_plain(&self, ty: TyId) -> bool {
        const OPEN: u8 = PARAMS | REGIONS | PROJECTIONS | OPAQUES | TRAIT_RESULTS | CLOSURES;
        self.flags[ty as usize] & OPEN == 0
    }

    /// Whether what selection finds for the type is kept: it is plain, or
    /// as good as plain to an instance, for which a closure and the regions
    /// left in a type change no answer ([`Typed::form_instances`]).
    pub fn is_settled(&self, ty: TyId) -> bool {
        const OPEN: u8 = PARAMS | PROJECTIONS | OPAQUES | TRAIT_RESULTS;
        match self.settled.instances {
            true => self.flags[ty as usize] & OPEN == 0,
            false => self.is_plain(ty),
        }
    }

    /// Whether the type holds an opaque type.
    pub fn has_opaques(&self, ty: TyId) -> bool {
        self.flags[ty as usize] & OPAQUES != 0
    }

    /// Whether the type holds a trait method result's opaque application.
    pub fn has_trait_results(&self, ty: TyId) -> bool {
        self.flags[ty as usize] & TRAIT_RESULTS != 0
    }

    /// Whether opaque declaration `id` is a trait method's result (its
    /// [`Types::opaque_order`] owner is a trait).
    pub fn is_trait_result(&self, id: u32) -> bool {
        self.opaque_order.get(&id).is_some_and(|o| o.1)
    }

    /// `ty` with each opaque application replaced by `hidden(id)` (its
    /// declaration's hidden type over its owner's parameters) under the
    /// application's revealed type arguments, revealed in turn within
    /// `depth` nested reveals; an opaque without a hidden type
    /// ([`crate::names::NONE`]) stays (over its revealed arguments).
    pub fn reveal_with(&mut self, ty: TyId, hidden: &dyn Fn(u32) -> TyId, depth: u32) -> TyId {
        let f = |types: &mut Types, id: u32, _: TyId, items: &[TyId]| -> Option<TyId> {
            let h = hidden(id);
            (h != crate::names::NONE).then(|| {
                types.subst(
                    h,
                    Subst {
                        regions: None,
                        types: items,
                    },
                )
            })
        };
        self.map_opaques(ty, &f, depth)
    }

    /// `ty` with each opaque application (over its mapped arguments) that
    /// `f` maps (given its declaration, the application and its
    /// arguments) replaced by the mapped type, mapped in turn within
    /// `depth` nested replacements.
    pub fn map_opaques(&mut self, ty: TyId, f: Reveal<'_>, depth: u32) -> TyId {
        if !self.has_opaques(ty) {
            return ty;
        }
        let mut memo = FxMap::default();
        self.reveal_memo(ty, f, depth, &mut memo)
    }

    /// [`Self::map_opaques`] memoized per sub-term and remaining depth: a
    /// hidden type naming one opaque type twice (`(m(), m())`) reveals it
    /// once, so the work is linear in the distinct sub-terms.
    fn reveal_memo(
        &mut self,
        ty: TyId,
        f: Reveal<'_>,
        depth: u32,
        memo: &mut FxMap<(TyId, u32), TyId>,
    ) -> TyId {
        if !self.has_opaques(ty) {
            return ty;
        }
        if let Some(&done) = memo.get(&(ty, depth)) {
            return done;
        }
        let list = |this: &mut Self, l: List, memo: &mut FxMap<(TyId, u32), TyId>| -> List {
            let items: Vec<TyId> = this.list(l).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| this.reveal_memo(t, f, depth, memo))
                .collect();
            this.intern_list(&items)
        };
        let kind = match self.kind(ty) {
            TyKind::Opaque { id, args, targs } => {
                if depth == 0 {
                    return ty;
                }
                let targs = list(self, targs, memo);
                let app = self.intern(TyKind::Opaque { id, args, targs });
                let items: Vec<TyId> = self.list(targs).to_vec();
                let out = match f(self, id, app, &items) {
                    Some(t) => self.reveal_memo(t, f, depth - 1, memo),
                    None => app,
                };
                memo.insert((ty, depth), out);
                return out;
            }
            TyKind::Tuple(items) => TyKind::Tuple(list(self, items, memo)),
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.reveal_memo(elem, f, depth, memo),
                len_lo,
                len_hi,
            },
            TyKind::ArrayN { elem, len } => {
                let elem = self.reveal_memo(elem, f, depth, memo);
                let out = self.array_of(elem, len);
                memo.insert((ty, depth), out);
                return out;
            }
            TyKind::Slice(elem) => TyKind::Slice(self.reveal_memo(elem, f, depth, memo)),
            TyKind::Pattern { base, pat } => TyKind::Pattern {
                base: self.reveal_memo(base, f, depth, memo),
                pat,
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.reveal_memo(pointee, f, depth, memo),
            },
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => TyKind::Reference {
                mutable,
                region,
                referent: self.reveal_memo(referent, f, depth, memo),
            },
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params: list(self, params, memo),
                result: self.reveal_memo(result, f, depth, memo),
            },
            // A function item's signature reveals one level less: an item
            // naming its own opaque result (`fn f() -> impl Copy { f }`)
            // nests finitely.
            TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            } => TyKind::FnItem {
                def,
                sig: self.reveal_memo(sig, f, depth.saturating_sub(1), memo),
                args,
                targs: list(self, targs, memo),
            },
            TyKind::Adt { def, args, targs } => TyKind::Adt {
                def,
                args,
                targs: list(self, targs, memo),
            },
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => TyKind::Projection {
                def,
                owner,
                args,
                targs: list(self, targs, memo),
            },
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => TyKind::Dynamic {
                shape,
                args,
                targs: list(self, targs, memo),
                region,
            },
            // A closure application states its revealed environment.
            TyKind::Closure { id, args, targs } => {
                let targs = list(self, targs, memo);
                let fields = self.closure_fields(id, targs);
                let fields = list(self, fields, memo);
                self.state_closure_env(id, targs, fields);
                TyKind::Closure { id, args, targs }
            }
            _ => return ty,
        };
        let out = self.intern(kind);
        memo.insert((ty, depth), out);
        out
    }

    /// Whether the type holds a closure whose environment capture
    /// analysis has not stated yet: its Copy, Clone and auto traits are
    /// not known.
    pub fn unstated_closure(&self, ty: TyId) -> bool {
        let mut stack = vec![ty];
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        while let Some(t) = stack.pop() {
            if t == crate::names::NONE || seen.insert(t, ()).is_some() {
                continue;
            }
            match self.kind(t) {
                TyKind::Closure { id, .. } => {
                    if self
                        .closures
                        .get(id as usize)
                        .is_some_and(|c| !c.copy_fields)
                    {
                        return true;
                    }
                }
                TyKind::Tuple(items) => stack.extend_from_slice(self.list(items)),
                TyKind::Array { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::ArrayN { elem, .. }
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                } => stack.push(inner),
                TyKind::Adt { targs, .. } => stack.extend_from_slice(self.list(targs)),
                _ => {}
            }
        }
        false
    }

    /// Whether the type holds an associated type projection.
    pub fn has_projections(&self, ty: TyId) -> bool {
        self.flags[ty as usize] & PROJECTIONS != 0
    }

    /// Whether the type names a projection outside function pointers,
    /// reading an aggregate's arguments whole (the semantic view retains
    /// a source type's normal form when it names one or differs: `(fn(<T
    /// as A>::Out), T)` is not retained, `W<fn(<T as A>::Out)>` is).
    pub fn projected_outside_pointers(&self, ty: TyId) -> bool {
        let mut stack = vec![ty];
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        while let Some(t) = stack.pop() {
            if !self.has_projections(t) || seen.insert(t, ()).is_some() {
                continue;
            }
            match self.kind(t) {
                TyKind::Function { .. } => {}
                TyKind::Tuple(items) => stack.extend_from_slice(self.list(items)),
                TyKind::Array { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::ArrayN { elem, .. }
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                } => stack.push(inner),
                _ => return true,
            }
        }
        false
    }

    /// Whether every projection the type names is closed (names no
    /// parameter, or has a `Self` of a known head that impls select)
    /// and sits under tuples, arrays, slices, pointers, references,
    /// function pointers or nominal arguments: normalizing it changes
    /// those projections only (a callable bound's inputs `(B, <IR as
    /// It>::Item)` in an impl's member; `(Acc, <IntoIter<T, N> as
    /// Iterator>::Item)` in a `DoubleEndedIterator` impl's).
    pub fn closed_projections(&self, ty: TyId) -> bool {
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            if !self.has_projections(t) {
                continue;
            }
            match self.kind(t) {
                TyKind::Projection { targs, .. } if self.has_params(t) => {
                    let headed = self.list(targs).first().is_some_and(|&s| {
                        !self.has_projections(s)
                            && matches!(
                                self.kind(s),
                                TyKind::Adt { .. }
                                    | TyKind::Tuple(_)
                                    | TyKind::Array { .. }
                                    | TyKind::Slice(_)
                                    | TyKind::Reference { .. }
                                    | TyKind::Pointer { .. }
                            )
                    });
                    if !headed {
                        return false;
                    }
                }
                TyKind::Projection { .. } => {}
                TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                    stack.extend_from_slice(self.list(items))
                }
                TyKind::Array { elem, .. } | TyKind::Slice(elem) | TyKind::ArrayN { elem, .. } => {
                    stack.push(elem)
                }
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                } => stack.push(inner),
                TyKind::Function { params, result, .. } => {
                    stack.extend_from_slice(self.list(params));
                    stack.push(result);
                }
                _ => return false,
            }
        }
        true
    }

    /// Whether the type names a type or const parameter.
    pub fn has_params(&self, ty: TyId) -> bool {
        self.flags[ty as usize] & PARAMS != 0
    }

    /// Whether an application over lifetimes `args` and types `targs` is
    /// global (rustc's `is_global`): it names no parameter and no lifetime
    /// but `'static`. Its where-clause does not shadow the impls.
    pub fn is_global(&self, args: List, targs: List) -> bool {
        let fixed = |&raw: &u32| Region::from_raw(raw) == Region::STATIC;
        self.list(args).iter().all(fixed)
            && !(self.list(targs).iter()).any(|&t| self.has_params(t) || self.has_regions(t))
    }

    /// Whether the type names any region, `'static` included: a
    /// reference or a lifetime argument, outside function pointers.
    pub fn names_lifetime(&self, ty: TyId) -> bool {
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            match self.kind(t) {
                TyKind::Reference { .. } | TyKind::Dynamic { .. } => return true,
                TyKind::Adt { args, .. } if args != List::EMPTY => return true,
                TyKind::Adt { targs, .. } => stack.extend_from_slice(self.list(targs)),
                TyKind::Tuple(items) => stack.extend_from_slice(self.list(items)),
                TyKind::Array { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::ArrayN { elem, .. }
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::Pointer { pointee, .. } => stack.push(pointee),
                _ => {}
            }
        }
        false
    }

    /// Whether `ty`, `depth` function binders deep, names a region other
    /// than `'static` that none of its own function binders binds.
    pub fn names_free_region(&self, ty: TyId, depth: u32) -> bool {
        if !self.has_regions(ty) {
            return false;
        }
        let free = |r: Region| r != Region::STATIC && r.as_bound().is_none_or(|(d, _)| d >= depth);
        let raws = |l: List| self.list(l).iter().any(|&raw| free(Region::from_raw(raw)));
        let any = |l: List, depth: u32| {
            self.list(l)
                .iter()
                .any(|&t| self.names_free_region(t, depth))
        };
        match self.kind(ty) {
            TyKind::Reference {
                region, referent, ..
            } => free(region) || self.names_free_region(referent, depth),
            TyKind::Function { params, result, .. } => {
                any(params, depth + 1) || self.names_free_region(result, depth + 1)
            }
            // A declared item's marker is no region.
            TyKind::FnItem {
                sig, args, targs, ..
            } => {
                (args != self.item_marker && raws(args))
                    || self.names_free_region(sig, depth)
                    || any(targs, depth)
            }
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. }
            | TyKind::Closure { args, targs, .. } => raws(args) || any(targs, depth),
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let under = depth + self.object_level(self.list(shape));
                let inner =
                    |r: Region| r != Region::STATIC && r.as_bound().is_none_or(|(d, _)| d >= under);
                free(region)
                    || self
                        .list(args)
                        .iter()
                        .any(|&raw| inner(Region::from_raw(raw)))
                    || any(targs, under)
            }
            TyKind::Tuple(items) => any(items, depth),
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pointer { pointee: elem, .. }
            | TyKind::Pattern { base: elem, .. } => self.names_free_region(elem, depth),
            _ => false,
        }
    }

    /// Whether the type names any region, `'static` or bound included.
    pub fn mentions_region(&self, ty: TyId) -> bool {
        let any = |l: List| self.list(l).iter().any(|&t| self.mentions_region(t));
        match self.kind(ty) {
            TyKind::Reference { .. } | TyKind::Dynamic { .. } => true,
            TyKind::Function { params, result, .. } => any(params) || self.mentions_region(result),
            TyKind::FnItem {
                sig, args, targs, ..
            } => {
                (args != self.item_marker && args != List::EMPTY)
                    || self.mentions_region(sig)
                    || any(targs)
            }
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. }
            | TyKind::Closure { args, targs, .. } => args != List::EMPTY || any(targs),
            TyKind::Tuple(items) => any(items),
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pointer { pointee: elem, .. }
            | TyKind::Pattern { base: elem, .. } => self.mentions_region(elem),
            _ => false,
        }
    }

    /// Whether the type names a region other than `'static`.
    pub fn has_regions(&self, ty: TyId) -> bool {
        self.flags[ty as usize] & REGIONS != 0
    }

    /// The [`SIZED`] and [`WELL_FORMED`] bits of a new structure. Rust
    /// demands at a use that array and slice elements and all tuple
    /// elements but the last are sized, recursively; a function pointer
    /// may describe unsized parameters and results.
    fn derive_flags(&self, kind: TyKind) -> u8 {
        let sized = |ty: TyId| self.flags[ty as usize] & SIZED != 0;
        let formed = |ty: TyId| self.flags[ty as usize] & WELL_FORMED != 0;
        let element = |elem: TyId| sized(elem) && formed(elem);
        let params = |ty: TyId| self.flags[ty as usize] & PARAMS;
        let list_params = |list: List| {
            self.list(list)
                .iter()
                .fold(0, |acc, &item| acc | params(item))
        };
        let (is_sized, is_formed) = match kind {
            // An aggregate with arguments shares its erased identity's
            // sized and well-formed bits.
            TyKind::Adt { def, args, targs } if args != List::EMPTY || targs != List::EMPTY => {
                let is_unsized = self
                    .unsized_adts
                    .get((def as usize) >> 6)
                    .is_some_and(|&w| (w & (1u64 << (def & 63))) != 0);
                let mut bits = if !is_unsized || self.tail_sized(def, targs) {
                    SIZED | WELL_FORMED
                } else {
                    WELL_FORMED
                };
                if !self.list(targs).iter().all(|&t| formed(t)) {
                    bits &= !WELL_FORMED;
                }
                return bits | list_params(targs);
            }
            TyKind::FnItem { targs, .. } => {
                return SIZED | WELL_FORMED | list_params(targs);
            }
            // An associated type is implicitly `Sized` (the profile
            // declares no relaxed associated types). An opaque type is
            // `Sized` too (no `?Sized` bound applies).
            TyKind::Projection { targs, .. }
            | TyKind::Opaque { targs, .. }
            | TyKind::Closure { targs, .. } => {
                let formed = self.list(targs).iter().all(|&t| formed(t));
                return SIZED | if formed { WELL_FORMED } else { 0 } | list_params(targs);
            }
            // A trait object is unsized.
            TyKind::Dynamic { targs, .. } => {
                let formed = self.list(targs).iter().all(|&t| formed(t));
                return if formed { WELL_FORMED } else { 0 } | list_params(targs);
            }
            TyKind::Param { def, .. } => {
                let sized = if self.unsized_params.contains_key(&def) {
                    0
                } else {
                    SIZED
                };
                return sized | WELL_FORMED | PARAMS;
            }
            TyKind::ConstParam { .. } => return SIZED | WELL_FORMED | PARAMS,
            TyKind::ConstValue { .. } => return SIZED | WELL_FORMED,
            TyKind::ArrayN { elem, .. } => {
                let formed = if element(elem) { WELL_FORMED } else { 0 };
                return SIZED | formed | PARAMS;
            }
            TyKind::Never | TyKind::Adt { .. } => (true, true),
            // An extern type is unsized.
            TyKind::Foreign { .. } => (false, true),
            TyKind::Prim(index) => (prim(u32::from(index)) != STR, true),
            TyKind::Slice(elem) => (false, element(elem)),
            TyKind::Array { elem, .. } => (true, element(elem)),
            TyKind::Tuple(list) => {
                let items = self.list(list);
                let (last, init) = match items.split_last() {
                    Some((&last, init)) => (Some(last), init),
                    None => (None, items),
                };
                (
                    last.is_none_or(sized),
                    init.iter().all(|&item| element(item)) && last.is_none_or(formed),
                )
            }
            TyKind::Pointer { pointee: inner, .. }
            | TyKind::Reference {
                referent: inner, ..
            } => (true, formed(inner)),
            TyKind::Function { params, result, .. } => (
                true,
                self.list(params).iter().all(|&p| formed(p)) && formed(result),
            ),
            // A pattern type is its base's values.
            TyKind::Pattern { base, .. } => (sized(base), formed(base)),
        };
        let mut flags = match kind {
            TyKind::Tuple(list) => list_params(list),
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => params(elem),
            TyKind::Pointer { pointee: inner, .. }
            | TyKind::Reference {
                referent: inner, ..
            } => params(inner),
            TyKind::Function {
                params: list,
                result,
                ..
            } => list_params(list) | params(result),
            _ => 0,
        };
        if is_sized {
            flags |= SIZED;
        }
        if is_formed {
            flags |= WELL_FORMED;
        }
        flags
    }

    pub fn list(&self, list: List) -> &[u32] {
        let at = list.0 as usize;
        let len = self.lists[at] as usize;
        &self.lists[at + 1..at + 1 + len]
    }

    pub fn intern_list(&mut self, items: &[u32]) -> List {
        if items.is_empty() {
            return List::EMPTY;
        }
        let hash = list_hash(items);
        if let Some(list) = self.list_of(hash, items) {
            return list;
        }
        let list = List(self.lists.len() as u32);
        self.lists.push(items.len() as u32);
        self.lists.extend_from_slice(items);
        self.list_map.insert(hash, list.0);
        list
    }

    /// The interned list of `items`, whose hash is `hash`, if any.
    fn list_of(&self, hash: u64, items: &[u32]) -> Option<List> {
        let lists = &self.lists;
        let same = |at: u32| {
            let at = at as usize;
            lists[at] as usize == items.len() && lists[at + 1..at + 1 + items.len()] == *items
        };
        self.list_map.find(hash, same).map(List)
    }

    /// The interned list of `items`, if any (no interning).
    pub(super) fn find_list(&self, items: &[u32]) -> Option<List> {
        match items {
            [] => Some(List::EMPTY),
            items => self.list_of(list_hash(items), items),
        }
    }

    pub fn tuple(&mut self, items: &[TyId]) -> TyId {
        let list = self.intern_list(items);
        self.intern(TyKind::Tuple(list))
    }

    /// The tuple of `items` as a key: an existing one is not revealed
    /// ([`Types::hide`]) and a new one is hidden (a proof's key, which
    /// the plain types view never lists).
    pub fn key_tuple(&mut self, items: &[TyId]) -> TyId {
        let kind = TyKind::Tuple(self.intern_list(items));
        if let Some(id) = self.find(kind) {
            return id;
        }
        let id = self.intern(kind);
        self.hidden.insert(id, ());
        id
    }

    pub fn function(
        &mut self,
        binders: u32,
        params: &[TyId],
        result: TyId,
        is_unsafe: bool,
    ) -> TyId {
        self.function_abi(binders, params, result, is_unsafe, Conv::Rust)
    }

    /// [`Types::function`] with the calling convention.
    pub fn function_abi(
        &mut self,
        binders: u32,
        params: &[TyId],
        result: TyId,
        is_unsafe: bool,
        c_abi: Conv,
    ) -> TyId {
        let params = self.intern_list(params);
        self.intern(TyKind::Function {
            binders: binders as u16,
            is_unsafe,
            c_abi,
            params,
            result,
        })
    }

    /// Clears the sized bit of a completed nominal type whose last field
    /// is unsized; `tail` is the type parameter that field is, which
    /// keeps an instance sized when its argument there is, or else the
    /// field's type. A reserved identity starts sized and well-formed.
    pub fn mark_unsized(&mut self, ty: TyId, tail: LastField) {
        self.flags[ty as usize] &= !SIZED;
        self.stale_sizes = self.stale_sizes.min(ty);
        let TyKind::Adt { def, .. } = self.kind(ty) else {
            return;
        };
        let word = (def as usize) >> 6;
        if word >= self.unsized_adts.len() {
            self.unsized_adts.resize(word + 1, 0);
        }
        self.unsized_adts[word] |= 1u64 << (def & 63);
        match tail {
            LastField::Param(index) => {
                self.tail_params.insert(def, index);
            }
            LastField::Fixed(last) => {
                self.fixed_tails.insert(def, last);
            }
        }
        // Its instances interned so far.
        let instances = self.instances.remove(&def).unwrap_or_default();
        for &at in &instances {
            if let TyKind::Adt { targs, .. } = self.kind(at)
                && !self.tail_sized(def, targs)
            {
                self.flags[at as usize] &= !SIZED;
            }
        }
        self.instances.insert(def, instances);
    }

    /// Derives again the sized and well-formed bits of the types interned
    /// after an aggregate [`Types::mark_unsized`] cleared once every field
    /// is elaborated (`fn f(_: [S; 1])` interned `[S; 1]` before `struct S
    /// { tail: str }` was known unsized). Children precede their types, so
    /// one pass in table order suffices; reserved aggregate identities and
    /// parameters keep the bits they were given.
    pub fn refresh_sizes(&mut self) {
        let from = std::mem::replace(&mut self.stale_sizes, TyId::MAX);
        if from == TyId::MAX {
            return;
        }
        for id in from as usize + 1..self.kinds.len() {
            let kind = self.kinds[id];
            let keep = match kind {
                TyKind::Adt { args, targs, .. } => args == List::EMPTY && targs == List::EMPTY,
                TyKind::Param { .. } => true,
                _ => false,
            };
            if !keep {
                let bits = self.derive_flags(kind) & (SIZED | WELL_FORMED);
                self.flags[id] = self.flags[id] & !(SIZED | WELL_FORMED) | bits;
            }
        }
    }

    /// Records generic associated type `def`'s own lifetime and
    /// type/const parameter counts.
    pub fn set_family(&mut self, def: u32, regions: u32, params: u32) {
        self.families.insert(def, (regions, params));
    }

    /// Associated type `def`'s own lifetime and type/const parameter
    /// counts (`(0, 0)` unless it is a family).
    pub fn family_counts(&self, def: u32) -> (usize, usize) {
        self.families
            .get(&def)
            .map_or((0, 0), |&(r, p)| (r as usize, p as usize))
    }

    /// Projection `(def, args, targs)`'s split: the trait application's
    /// region and type argument counts, before the family's own.
    pub fn family_split(&self, def: u32, args: List, targs: List) -> (usize, usize) {
        let (r, p) = self.family_counts(def);
        (
            self.list(args).len().saturating_sub(r),
            self.list(targs).len().saturating_sub(p),
        )
    }

    /// The position of the type parameter that unsized aggregate `def`'s
    /// last field is ([`Types::mark_unsized`]).
    pub fn tail_param(&self, def: u32) -> Option<u32> {
        self.tail_params.get(&def).copied()
    }

    /// Whether arguments `targs` of aggregate `def` are sized at its
    /// unsized tail parameter.
    fn tail_sized(&self, def: u32, targs: List) -> bool {
        let Some(&at) = self.tail_params.get(&def) else {
            return false;
        };
        self.list(targs)
            .get(at as usize)
            .is_some_and(|&t| self.flags[t as usize] & SIZED != 0)
    }

    /// `ty` with the parameters its root's level binds (`bound(depth,
    /// i)` below `depth` function binders) replaced by `args[i]`, each
    /// shifted under those binders; a missing argument is `'static`.
    pub fn substitute(&mut self, ty: TyId, args: &[Region]) -> TyId {
        self.subst(
            ty,
            Subst {
                regions: Some(args),
                types: &[],
            },
        )
    }

    /// `ty` with its item's parameters replaced by `s`: region
    /// parameters when `s.regions` is given (a missing argument is
    /// `'static`) and type and const parameters by ordinal, each argument
    /// shifted under the function binders it is inserted below. A
    /// parameter without an argument stays.
    #[inline]
    pub fn subst(&mut self, ty: TyId, s: Subst<'_>) -> TyId {
        if !self.has_params(ty) && (s.regions.is_none() || !self.has_regions(ty)) {
            return ty;
        }
        match self.kind(ty) {
            TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } => {
                return s.types.get(index as usize).copied().unwrap_or(ty);
            }
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => {
                if let Some(next_ref) = self.subst_leaf(referent, s) {
                    let next_reg = Self::subst_region(region, s, 0, false);
                    return if next_reg == region && next_ref == referent {
                        ty
                    } else {
                        self.intern(TyKind::Reference {
                            mutable,
                            region: next_reg,
                            referent: next_ref,
                        })
                    };
                }
            }
            TyKind::Pointer { mutable, pointee } => {
                if let Some(next_pt) = self.subst_leaf(pointee, s) {
                    return if next_pt == pointee {
                        ty
                    } else {
                        self.intern(TyKind::Pointer {
                            mutable,
                            pointee: next_pt,
                        })
                    };
                }
            }
            TyKind::Slice(elem) => {
                if let Some(next_elem) = self.subst_leaf(elem, s) {
                    return if next_elem == elem {
                        ty
                    } else {
                        self.intern(TyKind::Slice(next_elem))
                    };
                }
            }
            _ => {}
        }
        self.subst_slow(ty, s, 0, false, false)
    }

    /// Fast leaf substitution without constructing a [`Memo`]: handles
    /// unchanged types and bare type/const parameters at depth 0.
    #[inline(always)]
    fn subst_leaf(&self, ty: TyId, s: Subst<'_>) -> Option<TyId> {
        if !self.has_params(ty) && (s.regions.is_none() || !self.has_regions(ty)) {
            return Some(ty);
        }
        match self.kind(ty) {
            TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } => {
                Some(s.types.get(index as usize).copied().unwrap_or(ty))
            }
            _ => None,
        }
    }

    /// [`Types::subst`] interning each list's items first first: the
    /// reference instantiates a use's predicates in order
    /// (`callable-tuple-siblings`: `(for<'a> fn(&'a u8) -> <u8 as
    /// A<'a>>::Out, for<'b> fn(&'b u16) -> ..)` at `f::<u8>`).
    #[inline]
    pub fn subst_in_order(&mut self, ty: TyId, s: Subst<'_>) -> TyId {
        if !self.has_params(ty) && (s.regions.is_none() || !self.has_regions(ty)) {
            return ty;
        }
        if let TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } = self.kind(ty) {
            return s.types.get(index as usize).copied().unwrap_or(ty);
        }
        self.subst_slow(ty, s, 0, false, true)
    }

    /// [`Types::subst`] of a part `depth` function binders below the
    /// substitution's binder.
    #[inline]
    pub fn subst_below(&mut self, ty: TyId, s: Subst<'_>, depth: u32) -> TyId {
        if !self.has_params(ty) && (s.regions.is_none() || !self.has_regions(ty)) {
            return ty;
        }
        if let TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } = self.kind(ty) {
            return match s.types.get(index as usize) {
                Some(&arg) if depth > 0 => self.shift(arg, depth),
                Some(&arg) => arg,
                None => ty,
            };
        }
        self.subst_slow(ty, s, depth, false, false)
    }

    /// `ty`, met inside a function binder, with that binder's regions
    /// (`bound(0, i)` at its root) replaced by `args[i]` and the regions
    /// of binders outside it moved out of it, in one pass: only the opened
    /// parts are interned ([`Types::subst_below`] then [`Types::unshift`]
    /// interns the substituted part first: a fn pointer's input `&'x <T as
    /// A<'a>>::Out` opens to `&'4 <T as A<'a>>::Out`).
    #[inline]
    pub fn open_binder(&mut self, ty: TyId, args: &[Region]) -> TyId {
        if !self.has_regions(ty) {
            return ty;
        }
        let s = Subst {
            regions: Some(args),
            types: &[],
        };
        self.subst_slow(ty, s, 0, true, false)
    }

    fn subst_slow(
        &mut self,
        ty: TyId,
        s: Subst<'_>,
        depth: u32,
        open: bool,
        forward: bool,
    ) -> TyId {
        // Shared structure is substituted once per call (a doubling
        // `(T, T)` chain is linear).
        let mut memo = Memo {
            done: Done::default(),
            open,
            forward,
            flat: false,
        };
        self.subst_at(ty, s, depth, &mut memo)
    }

    #[inline]
    fn subst_region(r: Region, s: Subst<'_>, depth: u32, open: bool) -> Region {
        match (r.as_bound(), s.regions) {
            (Some((d, index)), Some(args)) if d == depth => {
                let arg = args.get(index as usize).copied().unwrap_or(Region::STATIC);
                match arg.as_bound() {
                    Some((d, index)) => Region::bound(d + depth, index),
                    None => arg,
                }
            }
            // An opened binder's outer regions, one binder less deep.
            (Some((d, index)), _) if open && d > depth => Region::bound(d - 1, index),
            _ => r,
        }
    }

    fn subst_region_list(&mut self, list: List, s: Subst<'_>, depth: u32, open: bool) -> List {
        if list == List::EMPTY || (s.regions.is_none() && !open) {
            return list;
        }
        let mut items = Items::of(self.list(list));
        let mut changed = false;
        for slot in items.as_mut_slice() {
            let old = *slot;
            let new = Self::subst_region(Region::from_raw(old), s, depth, open).raw();
            if new != old {
                *slot = new;
                changed = true;
            }
        }
        if !changed {
            return list;
        }
        self.intern_list(items.as_slice())
    }

    fn subst_list(&mut self, list: List, s: Subst<'_>, depth: u32, memo: &mut Memo) -> List {
        if list == List::EMPTY {
            return list;
        }
        // Last item first, as the reference interns a substituted list
        // (`method-distinct`: `(<u8 as Q>::Out<u8>, <u8 as
        // Q>::Out<u16>)` interns `Out<u16>` first; tuples and
        // fn-pointer inputs alike).
        let mut items = Items::of(self.list(list));
        let len = items.as_slice().len();
        let mut changed = false;
        for step in 0..len {
            let at = match memo.forward {
                true => step,
                false => len - 1 - step,
            };
            let item = items.as_slice()[at];
            let next = self.subst_at(item, s, depth, memo);
            if next != item {
                items.as_mut_slice()[at] = next;
                changed = true;
            }
        }
        if !changed {
            return list;
        }
        self.intern_list(items.as_slice())
    }

    fn subst_at(&mut self, ty: TyId, s: Subst<'_>, depth: u32, memo: &mut Memo) -> TyId {
        if !self.has_params(ty)
            && (s.regions.is_none() || !self.has_regions(ty))
            && !(memo.flat && self.has_projections(ty))
        {
            return ty;
        }
        if let TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } = self.kind(ty) {
            return match s.types.get(index as usize) {
                Some(&arg) if depth > 0 => self.shift(arg, depth),
                Some(&arg) => arg,
                None => ty,
            };
        }
        if let Some(done) = memo.done.get((ty, depth)) {
            return done;
        }
        let out = self.subst_kind(ty, s, depth, memo);
        memo.done.insert((ty, depth), out);
        out
    }

    fn subst_kind(&mut self, ty: TyId, s: Subst<'_>, depth: u32, memo: &mut Memo) -> TyId {
        let kind = match self.kind(ty) {
            TyKind::Never
            | TyKind::Foreign { .. }
            | TyKind::Prim(_)
            | TyKind::ConstValue { .. } => return ty,
            TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } => {
                return match s.types.get(index as usize) {
                    Some(&arg) if depth > 0 => self.shift(arg, depth),
                    Some(&arg) => arg,
                    None => ty,
                };
            }
            TyKind::Tuple(items) => TyKind::Tuple(self.subst_list(items, s, depth, memo)),
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.subst_at(elem, s, depth, memo),
                len_lo,
                len_hi,
            },
            TyKind::ArrayN { elem, len } => {
                let elem = self.subst_at(elem, s, depth, memo);
                let len = self.subst_at(len, s, depth, memo);
                return self.array_of(elem, len);
            }
            TyKind::Slice(elem) => TyKind::Slice(self.subst_at(elem, s, depth, memo)),
            TyKind::Pattern { base, pat } => TyKind::Pattern {
                base: self.subst_at(base, s, depth, memo),
                pat,
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.subst_at(pointee, s, depth, memo),
            },
            TyKind::Reference {
                mutable,
                region: r,
                referent,
            } => TyKind::Reference {
                mutable,
                region: Self::subst_region(r, s, depth, memo.open),
                referent: self.subst_at(referent, s, depth, memo),
            },
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params: self.subst_list(params, s, depth + u32::from(!memo.flat), memo),
                result: self.subst_at(result, s, depth + u32::from(!memo.flat), memo),
            },
            // A declared item without type arguments that the
            // substitution leaves is still itself (the reference's use of
            // `fn yes(_: &u8) -> bool` under `opaque<'1, yes>`,
            // `callable-bound-item`).
            TyKind::FnItem {
                sig, args, targs, ..
            } if args == self.item_marker
                && args != List::EMPTY
                && targs == List::EMPTY
                && self.subst_at(sig, s, depth, memo) == sig =>
            {
                return ty;
            }
            TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            } => TyKind::FnItem {
                def,
                sig: self.subst_at(sig, s, depth, memo),
                args: if args == self.item_marker && args != List::EMPTY {
                    List::EMPTY
                } else {
                    args
                },
                targs: self.subst_list(targs, s, depth, memo),
            },
            TyKind::Adt {
                def,
                args: list,
                targs,
            } => TyKind::Adt {
                def,
                args: self.subst_region_list(list, s, depth, memo.open),
                targs: self.subst_list(targs, s, depth, memo),
            },
            TyKind::Projection {
                def,
                owner,
                args: list,
                targs,
            } => TyKind::Projection {
                def,
                owner,
                args: self.subst_region_list(list, s, depth, memo.open),
                targs: self.subst_list(targs, s, depth, memo),
            },
            TyKind::Opaque {
                id,
                args: list,
                targs,
            } => TyKind::Opaque {
                id,
                args: self.subst_region_list(list, s, depth, memo.open),
                targs: self.subst_list(targs, s, depth, memo),
            },
            TyKind::Closure {
                id,
                args: list,
                targs,
            } => {
                let args = self.subst_region_list(list, s, depth, memo.open);
                let targs = self.subst_list(targs, s, depth, memo);
                let _ = self.closure_fields(id, targs);
                TyKind::Closure { id, args, targs }
            }
            TyKind::Dynamic {
                shape,
                args: list,
                targs,
                region,
            } => {
                let inner = match memo.flat {
                    true => depth,
                    false => depth + self.object_level(self.list(shape)),
                };
                TyKind::Dynamic {
                    shape,
                    args: self.subst_region_list(list, s, inner, memo.open),
                    targs: self.subst_list(targs, s, inner, memo),
                    region: Self::subst_region(region, s, depth, memo.open),
                }
            }
        };
        if self.kind(ty) == kind
            && (self.hidden.is_empty()
                || (!self.sealed.is_empty() && self.sealed.contains_key(&ty)))
        {
            return ty;
        }
        self.intern(kind)
    }

    /// `ty` with its free bound regions (those naming binders outside
    /// it) moved `amount` binders out: the argument of a substitution
    /// inserted below function binders.
    pub fn shift(&mut self, ty: TyId, amount: u32) -> TyId {
        self.shift_at(ty, amount as i64, 0)
    }

    /// `ty`, met `amount` function binders deep, seen from outside them:
    /// its free bound regions moved `amount` binders in. It must name no
    /// region those binders bind ([`Types::binds_within`]).
    pub fn unshift(&mut self, ty: TyId, amount: u32) -> TyId {
        self.shift_at(ty, -(amount as i64), 0)
    }

    /// Whether `ty` names a region of one of the `amount` function
    /// binders just outside it.
    pub fn binds_within(&self, ty: TyId, amount: u32) -> bool {
        let within = |r: Region, cutoff: u32| {
            r.as_bound()
                .is_some_and(|(d, _)| d >= cutoff && d < cutoff + amount)
        };
        let raws = |list: List, cutoff: u32| {
            self.list(list)
                .iter()
                .any(|&raw| within(Region::from_raw(raw), cutoff))
        };
        let mut stack = vec![(ty, 0)];
        while let Some((t, cutoff)) = stack.pop() {
            match self.kind(t) {
                TyKind::Reference {
                    region, referent, ..
                } => {
                    if within(region, cutoff) {
                        return true;
                    }
                    stack.push((referent, cutoff));
                }
                TyKind::Adt { args, targs, .. } | TyKind::Projection { args, targs, .. } => {
                    if raws(args, cutoff) {
                        return true;
                    }
                    stack.extend(self.list(targs).iter().map(|&x| (x, cutoff)));
                }
                TyKind::Function { params, result, .. } => {
                    stack.extend(self.list(params).iter().map(|&x| (x, cutoff + 1)));
                    stack.push((result, cutoff + 1));
                }
                TyKind::Tuple(items) => stack.extend(self.list(items).iter().map(|&x| (x, cutoff))),
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => stack.push((elem, cutoff)),
                TyKind::Pointer { pointee, .. } => stack.push((pointee, cutoff)),
                TyKind::FnItem { targs, .. } => {
                    stack.extend(self.list(targs).iter().map(|&x| (x, cutoff)))
                }
                TyKind::Dynamic {
                    shape,
                    args,
                    targs,
                    region,
                } => {
                    let inner = cutoff + self.object_level(self.list(shape));
                    if within(region, cutoff) || raws(args, inner) {
                        return true;
                    }
                    stack.extend(self.list(targs).iter().map(|&x| (x, inner)));
                }
                _ => {}
            }
        }
        false
    }

    fn shift_at(&mut self, ty: TyId, amount: i64, cutoff: u32) -> TyId {
        let region = |r: Region| match r.as_bound() {
            Some((d, index)) if d >= cutoff => Region::bound((d as i64 + amount) as u32, index),
            _ => r,
        };
        let list = |this: &mut Self, list: List, cutoff: u32| -> List {
            if list == List::EMPTY {
                return list;
            }
            let mut items = Items::of(this.list(list));
            for at in 0..items.as_slice().len() {
                let t = items.as_slice()[at];
                items.as_mut_slice()[at] = this.shift_at(t, amount, cutoff);
            }
            this.intern_list(items.as_slice())
        };
        let kind = match self.kind(ty) {
            TyKind::Never
            | TyKind::Foreign { .. }
            | TyKind::Prim(_)
            | TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. } => return ty,
            TyKind::Tuple(items) => TyKind::Tuple(list(self, items, cutoff)),
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.shift_at(elem, amount, cutoff),
                len_lo,
                len_hi,
            },
            TyKind::ArrayN { elem, len } => TyKind::ArrayN {
                elem: self.shift_at(elem, amount, cutoff),
                len,
            },
            TyKind::Slice(elem) => TyKind::Slice(self.shift_at(elem, amount, cutoff)),
            TyKind::Pattern { base, pat } => TyKind::Pattern {
                base: self.shift_at(base, amount, cutoff),
                pat,
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.shift_at(pointee, amount, cutoff),
            },
            TyKind::Reference {
                mutable,
                region: r,
                referent,
            } => TyKind::Reference {
                mutable,
                region: region(r),
                referent: self.shift_at(referent, amount, cutoff),
            },
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params: list(self, params, cutoff + 1),
                result: self.shift_at(result, amount, cutoff + 1),
            },
            TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            } => TyKind::FnItem {
                def,
                sig,
                args,
                targs: list(self, targs, cutoff),
            },
            TyKind::Adt { def, args, targs } => {
                let raws: Vec<u32> = self
                    .list(args)
                    .iter()
                    .map(|&raw| region(Region::from_raw(raw)).raw())
                    .collect();
                TyKind::Adt {
                    def,
                    args: self.intern_list(&raws),
                    targs: list(self, targs, cutoff),
                }
            }
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                let raws: Vec<u32> = self
                    .list(args)
                    .iter()
                    .map(|&raw| region(Region::from_raw(raw)).raw())
                    .collect();
                TyKind::Projection {
                    def,
                    owner,
                    args: self.intern_list(&raws),
                    targs: list(self, targs, cutoff),
                }
            }
            TyKind::Opaque { id, args, targs } => {
                let raws: Vec<u32> = self
                    .list(args)
                    .iter()
                    .map(|&raw| region(Region::from_raw(raw)).raw())
                    .collect();
                TyKind::Opaque {
                    id,
                    args: self.intern_list(&raws),
                    targs: list(self, targs, cutoff),
                }
            }
            TyKind::Closure { id, args, targs } => {
                let raws: Vec<u32> = self
                    .list(args)
                    .iter()
                    .map(|&raw| region(Region::from_raw(raw)).raw())
                    .collect();
                TyKind::Closure {
                    id,
                    args: self.intern_list(&raws),
                    targs: list(self, targs, cutoff),
                }
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region: r,
            } => {
                let under = cutoff + self.object_level(self.list(shape));
                let inner = |r: Region| match r.as_bound() {
                    Some((d, index)) if d >= under => {
                        Region::bound((d as i64 + amount) as u32, index)
                    }
                    _ => r,
                };
                let raws: Vec<u32> = self
                    .list(args)
                    .iter()
                    .map(|&raw| inner(Region::from_raw(raw)).raw())
                    .collect();
                TyKind::Dynamic {
                    shape,
                    args: self.intern_list(&raws),
                    targs: list(self, targs, under),
                    region: region(r),
                }
            }
        };
        self.intern(kind)
    }

    /// `ty` with each region variable `from[i]` replaced by `to[i]` (the
    /// semantic view's universal aliases and their lifetimes).
    pub fn map_vars(&mut self, ty: TyId, from: &[Region], to: &[Region]) -> TyId {
        self.map_vars_at::<false>(ty, from, to, 0)
    }

    /// [`Types::map_vars`] of `ty`'s free regions only: under a function
    /// binder a region that binder binds stays, an outer one is matched
    /// as its binder sees it (`forwarding/method-nested`: `'a` to `'1`
    /// in `for<'b> fn(&'b u8, &'a u8)` keeps `'b`, which is `bound(0,
    /// 0)` there as `'a` is outside).
    pub fn map_free(&mut self, ty: TyId, from: &[Region], to: &[Region]) -> TyId {
        self.map_vars_at::<true>(ty, from, to, 0)
    }

    /// [`Types::map_vars`] of a part `depth` function binders below the
    /// replacements' binder: a bound replacement moves under them
    /// (`callable-result-introduces-binder`: `'4` back to `'a` in
    /// `for<'b> fn(&'b u8) -> (&'4 u8, &'b u8)` is `^1:0`).
    fn map_vars_at<const FREE: bool>(
        &mut self,
        ty: TyId,
        from: &[Region],
        to: &[Region],
        depth: u32,
    ) -> TyId {
        if self.flags[ty as usize] & REGIONS == 0 {
            return ty;
        }
        let region = |r: Region| {
            let key = match (FREE, r.as_bound()) {
                (true, Some((d, i))) if d >= depth => Region::bound(d - depth, i),
                (true, Some(_)) => return r,
                _ => r,
            };
            from.iter()
                .position(|&f| f == key)
                .map_or(r, |at| match to[at].as_bound() {
                    Some((d, k)) => Region::bound(d + depth, k),
                    None => to[at],
                })
        };
        let list = |types: &mut Types, items: List| {
            let items: Vec<TyId> = types.list(items).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| types.map_vars_at::<FREE>(t, from, to, depth))
                .collect();
            types.intern_list(&items)
        };
        let regions = |types: &mut Types, args: List| {
            let raws: Vec<u32> = types
                .list(args)
                .iter()
                .map(|&r| region(Region::from_raw(r)).raw())
                .collect();
            types.intern_list(&raws)
        };
        let kind = match self.kind(ty) {
            TyKind::Tuple(items) => TyKind::Tuple(list(self, items)),
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.map_vars_at::<FREE>(elem, from, to, depth),
                len_lo,
                len_hi,
            },
            TyKind::ArrayN { elem, len } => TyKind::ArrayN {
                elem: self.map_vars_at::<FREE>(elem, from, to, depth),
                len,
            },
            TyKind::Slice(elem) => TyKind::Slice(self.map_vars_at::<FREE>(elem, from, to, depth)),
            TyKind::Pattern { base, pat } => TyKind::Pattern {
                base: self.map_vars_at::<FREE>(base, from, to, depth),
                pat,
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.map_vars_at::<FREE>(pointee, from, to, depth),
            },
            TyKind::Reference {
                mutable,
                region: r,
                referent,
            } => TyKind::Reference {
                mutable,
                region: region(r),
                referent: self.map_vars_at::<FREE>(referent, from, to, depth),
            },
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let inner =
                    |types: &mut Types, t: TyId| types.map_vars_at::<FREE>(t, from, to, depth + 1);
                let items: Vec<TyId> = self.list(params).to_vec();
                let items: Vec<TyId> = items.into_iter().map(|t| inner(self, t)).collect();
                TyKind::Function {
                    binders,
                    is_unsafe,
                    c_abi,
                    params: self.intern_list(&items),
                    result: inner(self, result),
                }
            }
            TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            } => TyKind::FnItem {
                def,
                sig: self.map_vars_at::<FREE>(sig, from, to, depth),
                args: regions(self, args),
                targs: list(self, targs),
            },
            TyKind::Adt { def, args, targs } => TyKind::Adt {
                def,
                args: regions(self, args),
                targs: list(self, targs),
            },
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => TyKind::Projection {
                def,
                owner,
                args: regions(self, args),
                targs: list(self, targs),
            },
            TyKind::Opaque { id, args, targs } => TyKind::Opaque {
                id,
                args: regions(self, args),
                targs: list(self, targs),
            },
            TyKind::Closure { id, args, targs } => TyKind::Closure {
                id,
                args: regions(self, args),
                targs: list(self, targs),
            },
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region: r,
            } => {
                let under = depth + self.object_level(self.list(shape));
                let inner =
                    |types: &mut Types, t: TyId| types.map_vars_at::<FREE>(t, from, to, under);
                let items: Vec<TyId> = self.list(targs).to_vec();
                let items: Vec<TyId> = items.into_iter().map(|t| inner(self, t)).collect();
                let raws: Vec<u32> = self
                    .list(args)
                    .iter()
                    .map(|&raw| {
                        let r = Region::from_raw(raw);
                        let key = match (FREE, r.as_bound()) {
                            (true, Some((d, i))) if d >= under => Region::bound(d - under, i),
                            (true, Some(_)) => return raw,
                            _ => r,
                        };
                        from.iter().position(|&f| f == key).map_or(raw, |at| {
                            match to[at].as_bound() {
                                Some((d, k)) => Region::bound(d + under, k).raw(),
                                None => to[at].raw(),
                            }
                        })
                    })
                    .collect();
                TyKind::Dynamic {
                    shape,
                    args: self.intern_list(&raws),
                    targs: self.intern_list(&items),
                    region: region(r),
                }
            }
            _ => return ty,
        };
        self.intern(kind)
    }

    /// `ty` with every region `'static` and its function types without
    /// binders (aggregates keep their region arguments as `'static`):
    /// an impl target's selection key (`impl-selection-callable-alpha`).
    pub fn static_regions(&mut self, ty: TyId) -> TyId {
        if self.flags[ty as usize] & REGIONS == 0 {
            return ty;
        }
        let kind = match self.kind(ty) {
            TyKind::Tuple(items) => {
                let items = self.static_items(items);
                return self.tuple(&items);
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.static_regions(elem),
                len_lo,
                len_hi,
            },
            TyKind::ArrayN { elem, len } => TyKind::ArrayN {
                elem: self.static_regions(elem),
                len,
            },
            TyKind::Slice(elem) => TyKind::Slice(self.static_regions(elem)),
            TyKind::Pattern { base, pat } => TyKind::Pattern {
                base: self.static_regions(base),
                pat,
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.static_regions(pointee),
            },
            TyKind::Reference {
                mutable, referent, ..
            } => TyKind::Reference {
                mutable,
                region: Region::STATIC,
                referent: self.static_regions(referent),
            },
            TyKind::Function {
                is_unsafe,
                c_abi,
                params,
                result,
                ..
            } => {
                let params = self.static_items(params);
                let result = self.static_regions(result);
                return self.function_abi(0, &params, result, is_unsafe, c_abi);
            }
            TyKind::Adt { def, args, targs } => {
                let statics: Vec<u32> = vec![Region::STATIC.raw(); self.list(args).len()];
                let items = self.static_items(targs);
                TyKind::Adt {
                    def,
                    args: self.intern_list(&statics),
                    targs: self.intern_list(&items),
                }
            }
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                let statics: Vec<u32> = vec![Region::STATIC.raw(); self.list(args).len()];
                let items: Vec<TyId> = self.list(targs).to_vec();
                let items: Vec<TyId> = items.into_iter().map(|t| self.static_regions(t)).collect();
                TyKind::Projection {
                    def,
                    owner,
                    args: self.intern_list(&statics),
                    targs: self.intern_list(&items),
                }
            }
            TyKind::Opaque { id, args, targs } => {
                let statics: Vec<u32> = vec![Region::STATIC.raw(); self.list(args).len()];
                let items: Vec<TyId> = self.list(targs).to_vec();
                let items: Vec<TyId> = items.into_iter().map(|t| self.static_regions(t)).collect();
                TyKind::Opaque {
                    id,
                    args: self.intern_list(&statics),
                    targs: self.intern_list(&items),
                }
            }
            TyKind::Closure { id, targs, .. } => {
                let items: Vec<TyId> = self.list(targs).to_vec();
                let items: Vec<TyId> = items.into_iter().map(|t| self.static_regions(t)).collect();
                let targs = self.intern_list(&items);
                let _ = self.closure_fields(id, targs);
                TyKind::Closure {
                    id,
                    args: List::EMPTY,
                    targs,
                }
            }
            TyKind::Dynamic {
                shape, args, targs, ..
            } => {
                let statics: Vec<u32> = vec![Region::STATIC.raw(); self.list(args).len()];
                let items = self.static_items(targs);
                let shape = self.erased_shape(shape);
                TyKind::Dynamic {
                    shape,
                    args: self.intern_list(&statics),
                    targs: self.intern_list(&items),
                    region: Region::STATIC,
                }
            }
            _ => return ty,
        };
        self.intern(kind)
    }

    /// The items of `list` under [`Types::static_regions`], the last one
    /// first (the reference folds a list from its end:
    /// `callable-tuple-siblings`; tuples, fn pointer inputs and
    /// aggregate arguments).
    fn static_items(&mut self, list: List) -> Vec<TyId> {
        let items: Vec<TyId> = self.list(list).to_vec();
        let mut items: Vec<TyId> = items
            .into_iter()
            .rev()
            .map(|t| self.static_regions(t))
            .collect();
        items.reverse();
        items
    }

    /// The interned type of `kind`, if any (no interning).
    pub fn find(&self, kind: TyKind) -> Option<TyId> {
        let kinds = &self.kinds;
        self.map
            .find(kind_hash(&kind), |id| kinds[id as usize] == kind)
    }

    /// Whether values of the type have a statically known size.
    pub fn is_sized(&self, ty: TyId) -> bool {
        self.flags[ty as usize] & SIZED != 0
    }

    /// Whether a pointer to `ty` is thin: `ty` is sized, an extern type
    /// (no metadata) or ends in one.
    pub fn is_thin(&self, mut ty: TyId) -> bool {
        loop {
            if self.is_sized(ty) {
                return true;
            }
            match self.kind(ty) {
                TyKind::Foreign { .. } => return true,
                TyKind::Tuple(list) => match self.list(list).last() {
                    Some(&last) => ty = last,
                    None => return true,
                },
                TyKind::Adt { def, targs, .. } => match self
                    .tail_params
                    .get(&def)
                    .and_then(|&i| self.list(targs).get(i as usize))
                    .or_else(|| self.fixed_tails.get(&def))
                {
                    Some(&tail) => ty = tail,
                    None => return false,
                },
                _ => return false,
            }
        }
    }

    /// The type unsized aggregate `ty`'s last field has, if it is none of
    /// its parameters: over its declaration's.
    pub fn fixed_tail(&self, def: u32) -> Option<TyId> {
        self.fixed_tails.get(&def).copied()
    }

    /// Whether the type satisfies the structural obligations Rust demands
    /// at a use ([`Types::derive_flags`]).
    pub fn is_well_formed(&self, ty: TyId) -> bool {
        self.flags[ty as usize] & WELL_FORMED != 0
    }

    /// Whether `ty` is sized once the parameters in `sized` are: a tuple
    /// is sized by its last element.
    pub fn sized_given(&self, mut ty: TyId, sized: &[u32]) -> bool {
        loop {
            if self.is_sized(ty) {
                return true;
            }
            match self.kind(ty) {
                TyKind::Param { def, .. } => return sized.contains(&def),
                TyKind::Tuple(list) => match self.list(list).last() {
                    Some(&last) => ty = last,
                    None => return true,
                },
                TyKind::Pattern { base, .. } => ty = base,
                // An aggregate whose tail is a parameter: its argument
                // there (`MaybeDangling<P>` under `where P: Sized`).
                TyKind::Adt { def, targs, .. } => match self
                    .tail_params
                    .get(&def)
                    .and_then(|&i| self.list(targs).get(i as usize))
                {
                    Some(&arg) => ty = arg,
                    None => return false,
                },
                _ => return false,
            }
        }
    }

    /// Whether `ty` is well formed where `is_sized` tells the sized types
    /// (an owner's `where Self: Copy` sizes `Self`): the positions
    /// [`Types::derive_flags`] requires sized, checked again along the
    /// ill-formed parts only (a worklist, no recursion).
    pub fn well_formed_where(&self, ty: TyId, is_sized: impl Fn(TyId) -> bool) -> bool {
        let mut work = vec![ty];
        while let Some(t) = work.pop() {
            if self.is_well_formed(t) {
                continue;
            }
            match self.kind(t) {
                TyKind::Adt { targs, .. }
                | TyKind::Projection { targs, .. }
                | TyKind::Opaque { targs, .. }
                | TyKind::Closure { targs, .. }
                | TyKind::Dynamic { targs, .. } => work.extend_from_slice(self.list(targs)),
                TyKind::Slice(elem) | TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => {
                    if !is_sized(elem) {
                        return false;
                    }
                    work.push(elem);
                }
                TyKind::Tuple(list) => {
                    let items = self.list(list);
                    if let Some((&last, init)) = items.split_last() {
                        if !init.iter().all(|&item| is_sized(item)) {
                            return false;
                        }
                        work.extend_from_slice(init);
                        work.push(last);
                    }
                }
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                }
                | TyKind::Pattern { base: inner, .. } => {
                    work.push(inner);
                }
                TyKind::Function { params, result, .. } => {
                    work.extend_from_slice(self.list(params));
                    work.push(result);
                }
                _ => return false,
            }
        }
        true
    }

    /// [`Types::well_formed_where`] the parameters in `sized` are sized.
    pub fn well_formed_given(&self, ty: TyId, sized: &[u32]) -> bool {
        self.well_formed_where(ty, |t| self.sized_given(t, sized))
    }

    /// One generic argument of a record: `region:R`, `type:ID`,
    /// `const:TYPE:0xBITS` or `const-parameter:OWNER:INDEX`.
    pub fn write_argument(&self, arg: TyId, names: &ParamNames, out: &mut String) {
        use std::fmt::Write;
        let _ = match self.kind(arg) {
            TyKind::ConstValue { ty, value } => {
                write!(out, "const:{}:0x{:032x}", names.id(ty), self.value(value))
            }
            TyKind::ConstParam { def, index, .. } => {
                let (owner, index) = names.param(def, index);
                write!(out, "const-parameter:{owner}:{index}")
            }
            _ => write!(out, "type:{}", names.id(arg)),
        };
    }

    /// The generic arguments of an aggregate or function item: with type
    /// or const arguments, ` arguments=[...]` holding the regions first;
    /// else ` regions=[...]` (`identity` lists an aggregate's own
    /// parameters).
    fn write_arguments(
        &self,
        regions: &[Region],
        targs: &[TyId],
        names: &ParamNames,
        out: &mut String,
    ) {
        if targs.is_empty() {
            if !regions.is_empty() {
                out.push_str(" regions=[");
                for (i, r) in regions.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    let _ = r.write(out);
                }
                out.push(']');
            }
            return;
        }
        out.push_str(" arguments=[");
        for (i, r) in regions.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("region:");
            let _ = r.write(out);
        }
        for (i, &t) in targs.iter().enumerate() {
            if i + regions.len() > 0 {
                out.push(',');
            }
            self.write_argument(t, names, out);
        }
        out.push(']');
    }

    /// Writes the `type ID ...` record of `ty`; `names` names generic
    /// parameters by owner and prints a generic aggregate's reserved
    /// identity with its own parameters.
    /// Writes `regions` then `types` as comma-separated arguments.
    pub(super) fn write_mixed(
        &self,
        regions: &[Region],
        types: &[TyId],
        names: &ParamNames,
        out: &mut String,
    ) {
        for (i, r) in regions.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("region:");
            let _ = r.write(out);
        }
        for (i, &t) in types.iter().enumerate() {
            if i + regions.len() > 0 {
                out.push(',');
            }
            self.write_argument(t, names, out);
        }
    }

    /// The argument items `ty`'s row prints
    /// ([`crate::constants::argids`]): an aggregate's (a reserved
    /// identity's own parameters) and a projection's trait arguments
    /// after `Self`; `None` for other types.
    pub fn row_arguments(&self, ty: TyId, names: &ParamNames) -> Option<(Vec<Region>, Vec<TyId>)> {
        match self.kind(ty) {
            TyKind::Adt { def, args, targs } => {
                if args == List::EMPTY
                    && targs == List::EMPTY
                    && let Some((lifetimes, params)) = names.adts.get(&def)
                {
                    let regions = (0..*lifetimes).map(|i| Region::bound(0, i)).collect();
                    return Some((regions, params.clone()));
                }
                let regions = self.list(args).iter().map(|&r| Region::from_raw(r));
                Some((regions.collect(), self.list(targs).to_vec()))
            }
            TyKind::Projection {
                def, args, targs, ..
            } => {
                let (rs, ts) = self.family_split(def, args, targs);
                let regions = self.list(args)[..rs].iter().map(|&r| Region::from_raw(r));
                let rest = self.list(targs).get(1..ts.max(1)).unwrap_or(&[]);
                Some((regions.collect(), rest.to_vec()))
            }
            _ => None,
        }
    }

    pub fn write_record(&self, ty: TyId, names: &ParamNames, out: &mut String) {
        use std::fmt::Write;
        let _ = write!(out, "type {} ", names.id(ty));
        let id = |ty: TyId| names.id(ty);
        let list = |out: &mut String, items: &[u32]| {
            out.push('[');
            for (i, &item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}", names.id(item));
            }
            out.push(']');
        };
        match self.kind(ty) {
            TyKind::Never => out.push_str("never"),
            TyKind::Tuple(items) => {
                out.push_str("tuple ");
                list(out, self.list(items));
            }
            TyKind::Prim(index) => {
                let _ = write!(
                    out,
                    "primitive {}",
                    crate::names::PRIMITIVES[index as usize]
                );
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                let _ = write!(out, "array element={} length={len}", id(elem));
            }
            TyKind::Slice(elem) => {
                let _ = write!(out, "slice element={}", id(elem));
            }
            TyKind::Pattern { base, .. } => {
                let _ = write!(out, "pattern base={} not-null", id(base));
            }
            TyKind::Pointer { mutable, pointee } => {
                let _ = write!(out, "pointer mutable={mutable} pointee={}", id(pointee));
            }
            TyKind::Foreign { def } => {
                let _ = write!(out, "foreign def={def}");
            }
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => {
                let _ = write!(out, "reference mutable={mutable} region=");
                let _ = region.write(out);
                let _ = write!(out, " referent={}", id(referent));
            }
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let _ = write!(out, "function binders={binders} parameters=");
                list(out, self.list(params));
                let _ = write!(out, " result={} unsafe={is_unsafe}", id(result));
                if c_abi != Conv::Rust {
                    let _ = write!(
                        out,
                        " abi={} variadic={}",
                        c_abi.name(),
                        c_abi.is_variadic()
                    );
                }
            }
            TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            } => {
                let _ = write!(out, "function-item def={def} signature={}", id(sig));
                // A declared item (its written or normalized signature)
                // carries the item marker.
                let declared = self.item_marker != List::EMPTY && args == self.item_marker;
                let identity = declared
                    || names.fns.get(&def) == Some(&ty)
                    || names.written_fns.get(&def) == Some(&ty);
                let regions = args != List::EMPTY && args != self.item_marker;
                if (targs != List::EMPTY || regions) && !identity {
                    let regions: Vec<Region> = self
                        .list(args)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect();
                    self.write_arguments(&regions, self.list(targs), names, out);
                }
            }
            TyKind::Adt { def, args, targs } => {
                let _ = write!(out, "aggregate def={def}");
                let identity = (args == List::EMPTY && targs == List::EMPTY)
                    .then(|| names.adts.get(&def))
                    .flatten();
                match identity {
                    Some((lifetimes, params)) => {
                        let regions: Vec<Region> =
                            (0..*lifetimes).map(|i| Region::bound(0, i)).collect();
                        self.write_arguments(&regions, params, names, out);
                    }
                    None => {
                        let regions: Vec<Region> = self
                            .list(args)
                            .iter()
                            .map(|&r| Region::from_raw(r))
                            .collect();
                        self.write_arguments(&regions, self.list(targs), names, out);
                    }
                }
            }
            // The reference's form: `Self`, then the trait's other
            // arguments, then the family's own arguments.
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                let items = self.list(targs);
                let self_id = items.first().map_or(0, |&t| id(t));
                let _ = write!(out, "projection def={def} self={self_id} trait={owner}");
                let regions: Vec<Region> = self
                    .list(args)
                    .iter()
                    .map(|&r| Region::from_raw(r))
                    .collect();
                let (rs, ts) = self.family_split(def, args, targs);
                let rest = items.get(1..ts.max(1)).unwrap_or(&[]);
                out.push_str(" arguments=[");
                self.write_mixed(&regions[..rs], rest, names, out);
                out.push_str("] family arguments=[");
                self.write_mixed(
                    &regions[rs..],
                    items.get(ts.max(1)..).unwrap_or(&[]),
                    names,
                    out,
                );
                out.push(']');
            }
            // A closure's record names its signature and environment
            // (the tuple of its captures' fields) over the enclosing
            // generics (`ffi-unwind/boundary`).
            TyKind::Closure {
                id: closure, targs, ..
            } => {
                let none = crate::names::NONE;
                let shape = self.closures.get(closure as usize);
                if shape.is_some_and(|s| s.generated.is_some()) {
                    self.write_generated(closure, targs, names, out);
                    out.push('\n');
                    return;
                }
                let sig = shape.map_or(none, |s| s.sig);
                let fields = shape.map_or(List::EMPTY, |s| s.fields);
                let env = self.find(TyKind::Tuple(fields)).unwrap_or(none);
                let _ = write!(
                    out,
                    "closure id={closure} signature={} environment={} arguments=[",
                    id(sig),
                    id(env)
                );
                self.write_mixed(&[], self.list(targs), names, out);
                out.push(']');
            }
            // Bound checking's form: the captured lifetimes, then the
            // types.
            TyKind::Opaque { id, args, targs } => {
                let _ = write!(out, "opaque id={id} arguments=[");
                let regions: Vec<Region> = self
                    .list(args)
                    .iter()
                    .map(|&r| Region::from_raw(r))
                    .collect();
                for (i, r) in regions.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str("region:");
                    let _ = r.write(out);
                }
                let items = self.list(targs);
                let order: Vec<TyId> = match self.opaque_order.get(&id) {
                    Some(&(parent, rotate)) if parent as usize <= items.len() => {
                        let (theirs, own) = items.split_at(parent as usize);
                        let mut v = own.to_vec();
                        match (rotate, theirs.split_first()) {
                            (true, Some((&first, rest))) => {
                                v.extend_from_slice(rest);
                                v.push(first);
                            }
                            _ => v.extend_from_slice(theirs),
                        }
                        v
                    }
                    _ => items.to_vec(),
                };
                for (i, &t) in order.iter().enumerate() {
                    if i + regions.len() > 0 {
                        out.push(',');
                    }
                    self.write_argument(t, names, out);
                }
                out.push(']');
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let shape = self.dyn_shape(shape);
                // The principal's own arguments, regions and types (the
                // view: the arguments before the bindings' values).
                let types = self.list(targs).len();
                let own = self.list(args).len() + types - shape.assoc.len().min(types);
                let _ = write!(
                    out,
                    "dynamic principal={} trait-arguments={own} auto=",
                    shape.principal as i64
                );
                list(out, shape.autos);
                out.push_str(" bindings=");
                list(out, shape.assoc);
                let _ = write!(out, " binders={} region=", shape.binders);
                let _ = region.write(out);
                out.push_str(" arguments=[");
                let regions: Vec<Region> = self
                    .list(args)
                    .iter()
                    .map(|&r| Region::from_raw(r))
                    .collect();
                self.write_mixed(&regions, self.list(targs), names, out);
                out.push(']');
            }
            TyKind::Param { def, index } => {
                let (owner, index) = names.param(def, index);
                let _ = write!(out, "parameter def={owner} index={index}");
            }
            TyKind::ConstParam { def, index, ty } => {
                let _ = write!(
                    out,
                    "const-parameter def={def} index={index} type={}",
                    id(ty)
                );
            }
            TyKind::ConstValue { ty, value } => {
                let _ = write!(
                    out,
                    "const-value type={} bits={}",
                    id(ty),
                    self.value(value)
                );
            }
            TyKind::ArrayN { elem, len } => match self.kind(len) {
                TyKind::ConstParam { def, index, .. } => {
                    let (owner, index) = names.param(def, index);
                    let _ = write!(
                        out,
                        "array element={} length=parameter:{owner}:{index}",
                        id(elem)
                    );
                }
                _ => {
                    let _ = write!(out, "array element={} length-term={}", id(elem), id(len));
                }
            },
        }
        out.push('\n');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_are_compact() {
        assert_eq!(std::mem::size_of::<TyKind>(), 20);
    }

    #[test]
    fn prefix_and_sharing() {
        let mut types = Types::new();
        assert_eq!(types.len(), 21);
        assert_eq!(int_ty(IntTy::U8), U8);
        assert_eq!(int_ty(IntTy::I32), I32);
        assert_eq!(float_ty(FloatTy::F64), F64);
        assert_eq!(float_ty(FloatTy::F128), 20);
        assert_eq!(as_int(16), Some(IntTy::Usize));
        let a = types.tuple(&[U8, BOOL]);
        let b = types.tuple(&[U8, BOOL]);
        assert_eq!(a, b);
        assert_eq!(types.tuple(&[]), UNIT);
        let f = types.function(0, &[a], UNIT, false);
        assert_eq!(types.function(0, &[a], UNIT, false), f);
        assert_ne!(types.function(1, &[a], UNIT, false), f);
    }

    #[test]
    fn sized_and_well_formed() {
        let mut types = Types::new();
        let slice = types.intern(TyKind::Slice(STR));
        assert!(!types.is_well_formed(slice));
        let tail = types.tuple(&[U8, STR]);
        assert!(types.is_well_formed(tail) && !types.is_sized(tail));
        let head = types.tuple(&[STR, U8]);
        assert!(!types.is_well_formed(head));
        let f = types.function(0, &[STR], STR, false);
        assert!(types.is_well_formed(f) && types.is_sized(f));
    }

    /// Shared and deep structures (alias chains build both) cost one
    /// derivation per interned type: no re-walk, no host recursion.
    #[test]
    fn flags_of_shared_and_deep_structures() {
        let mut types = Types::new();
        let mut shared = types.tuple(&[U8, U8]);
        for _ in 0..64 {
            shared = types.function(0, &[shared, shared], shared, false);
        }
        assert!(types.is_well_formed(shared) && types.is_sized(shared));
        let mut tail = STR;
        for _ in 0..200_000 {
            tail = types.tuple(&[U8, tail]);
        }
        assert!(types.is_well_formed(tail) && !types.is_sized(tail));
        let array = types.intern(TyKind::array(tail, 1));
        assert!(!types.is_well_formed(array) && types.is_sized(array));
    }

    #[test]
    fn regions_pack() {
        assert_eq!(Region::bound(1, 2).as_bound(), Some((1, 2)));
        assert_eq!(Region::var(7).as_var(), Some(7));
        assert_eq!(Region::STATIC.as_bound(), None);
        assert_eq!(Region::bound(0, 0).raw(), 2147483648);
        assert_eq!(Region::var(7).raw(), 7);
        let mut text = String::new();
        Region::bound(0, 3).write(&mut text).unwrap();
        assert_eq!(text, "bound:0:3");
    }
}
