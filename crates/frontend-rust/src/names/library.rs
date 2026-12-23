//! The small external metadata of `core` and `std`.
//!
//! Nothing is allocated until a program needs it. The base gives the
//! extern prelude `core` (and `std` unless the crate is `no_std`), both
//! naming one root module, with `ops::Drop`. Trait modules are loaded on
//! demand: `marker::{Copy, Sized}` and `clone::Clone`. The language items
//! that desugarings name are headers loaded on first use: a `for` loop
//! needs `iter`, `option`, `slice` and `ptr`; an equality operator needs
//! `cmp::PartialEq`, an ordering operator the rest of `cmp`, and a
//! compound assignment its `ops` trait (`AddAssign`). Definitions keep their identity through aliases, reexports and
//! globs because they are created once. A library member a body names is
//! published at its first use in the resolution walk: the slice `len`
//! (an inherent owner of `[T]`, then `len`; PA26's slice length, which
//! the reference numbers as the next two definitions where it first
//! meets a member named `len`). The standard prelude's `Option`, `Some`
//! and `None` load the `option` header (and the base) at their first
//! demand, as an import of `core::option::Option` does; `Result`, `Ok`
//! and `Err` load the `result` header so. The prelude's callable traits
//! `Fn`, `FnMut` and `FnOnce` publish together in `ops` at the first
//! demand of one of their names (PA24's `core::ops::function`, whose
//! module has no definition): each trait, its `Self` and `Args`, then
//! `FnOnce`'s `Output` (pa21 `callable-bound-item`: ten definitions after
//! the base). A type-relative path whose member is named `MAX` asks for
//! the primitive constants (PA26's `u8::MAX`, the inherent `impl u8 {
//! const MAX }` of each integer and `char`): they are published
//! after the resolution walk, so their definitions number after every
//! sourced one (the reference's numbering does not move with them). The
//! `primitive` module (`core::primitive::u32`) reexports the primitive
//! types; the reference gives it no definition number before the crate's
//! items, so it loads at its first member lookup, not with an import's
//! collection.
//!
//! The `cmp` items publish in their declarations' dependency order (the
//! reference's; PA24 `ord-cmp`): `Eq` after `PartialEq`, `PartialOrd`
//! after `PartialEq`, `Ordering` and `option`, `Ord` after `Eq` and
//! `PartialOrd`; `Ordering`'s derives follow it, and an item whose
//! dependency is still being published waits to the end of the demand.
//! A prelude name in the type namespace demands its trait even where a
//! local item shadows it; a whole-module import, glob or group demands
//! every item. `Ord::cmp` is a typed member only once a path names it.

use super::intern::NameId;
use super::{Binding, Crate, DEF_TUPLE, DEF_UNIT, DefKind, NONE, Ns, Origin, PUBLIC, ScopeKind};

#[derive(Clone, Copy, Debug)]
pub struct Library {
    pub loaded: bool,
    /// The scope of the root module `core` and `std` share.
    pub core_root: u32,
    pub ops: u32,
    pub marker: u32,
    pub clone: u32,
    pub option: u32,
    pub result: u32,
    pub iter: u32,
    /// The `Iterator` trait (`IntoIterator` and the two impls' items
    /// follow it: `Library::iter_defs`).
    pub iterator: u32,
    pub slice: u32,
    pub ptr: u32,
    /// `ptr::read`, published with `IterMut` (its `next` reads through it).
    pub ptr_read: u32,
    /// The `ptr` module's functions by [`PTR_FNS`] index, each followed
    /// by its `T` (PA28), published together at the module's first
    /// demand ([`NONE`] before).
    pub ptr_fns: [u32; 9],
    /// `atomic::AtomicU32` (PA28): its constructor `new` follows it, and
    /// its methods ([`ATOMIC_METHODS`] order) start at `atomic_methods`.
    pub atomic_u32: u32,
    pub atomic_methods: u32,
    /// The `atomic` segment `(file, node)` of the first import that
    /// published `AtomicU32` (PA41: the types view's methods' rows name
    /// its use tree), or `(NONE, NONE)`.
    pub atomic_site: (u32, u32),
    pub cmp: u32,
    /// The published `cmp` items, one [`CMP_ITEMS`] bit each, and those
    /// being published ([`Crate::demand_cmp`]).
    pub cmp_items: u8,
    pub cmp_active: u8,
    /// The `Ordering` enum: its variants' value and type definitions
    /// (`Less`, `Equal`, `Greater`) follow it.
    pub ordering_enum: u32,
    /// Whether a path names `Ordering` or a variant, or a typed `cmp`
    /// method returns it.
    pub ordering_used: bool,
    /// Each published `cmp` item by its [`CMP_ITEMS`] position
    /// ([`NONE`] before).
    pub cmp_defs: [u32; 5],
    /// The comparison traits a path or a method name names, one
    /// [`CMP_ITEMS`] bit each (PA26): only these are typed traits from
    /// the start; an overloaded comparison types its trait at its first
    /// use (the reference's types view).
    pub cmp_named: u8,
    /// The `Ord` trait: its `Self`, then `cmp`, `min`, `max` and `clamp`
    /// follow it.
    pub ord_trait: u32,
    /// The compound assignment operators the crate names, one bit per
    /// [`ASSIGN_TRAITS`] index.
    pub assign_named: u16,
    /// Each published compound assignment trait ([`NONE`] before): its
    /// `Self`, `Rhs` and method are the definitions one to three after
    /// it.
    pub assign_traits: [u32; 10],
    /// The compound assignment traits an import or path names, one bit
    /// per [`ASSIGN_TRAITS`] index: only these are typed traits (one an
    /// operator alone publishes after resolution has no typed records,
    /// as the reference's types view shows none, PA9 `control/case-029`).
    pub assign_looked: u16,
    /// Each published operator trait of [`OP_TRAITS`] ([`NONE`] before):
    /// `Self`, then `Rhs` if it has one, then `Output` if it has one,
    /// then its method follow it.
    pub op_traits: [u32; 14],
    /// The `Option` enum: its parameter `T`, then each variant's value
    /// and type definitions (`None`, then `Some`) follow it.
    pub option_enum: u32,
    /// The `Result` enum: `T` and `E`, then `Ok` and `Err` (each a value
    /// then a type definition) follow it.
    pub result_enum: u32,
    /// Whether a path names `Option` or a variant: only then does the
    /// typer state its records (a comparison operator's header load
    /// types nothing).
    pub option_used: bool,
    /// Whether a path names `Result` or a variant.
    pub result_used: bool,
    /// The published slice `len`, its inherent owner (`impl<T> [T]`, a
    /// `Self` definition) and the owner's type parameter `T`.
    pub slice_len: u32,
    pub slice_len_owner: u32,
    pub slice_len_param: u32,
    /// The first of the raw pointers' published `add` owners (`impl<T>
    /// *const T`, then `impl<T> *mut T`: each its `Self`, `add` and `T`).
    pub ptr_add: u32,
    /// The `Fn` trait; `FnMut` and `FnOnce` are the definitions three and
    /// six after it, `FnOnce`'s `Output` nine after it.
    pub fn_traits: u32,
    /// The `primitive` module's scope.
    pub primitive: u32,
    /// Whether a type-relative path names a member `MAX` or `MIN`.
    pub max_named: bool,
    /// Each primitive's published `MAX` constant, by its index in
    /// [`super::PRIMITIVES`] ([`NONE`] for `bool` and `str`, or before
    /// publication).
    pub primitive_max: [u32; 19],
    /// Each primitive's published `MIN` constant, as `primitive_max`.
    pub primitive_min: [u32; 19],
    /// The `panic` module's scope (PA23).
    pub panic: u32,
    /// The `sync` module's and its `atomic` module's scopes, and
    /// `atomic::Ordering` (its five variants' value and type definitions
    /// follow it).
    pub sync: u32,
    pub atomic: u32,
    pub atomic_ordering: u32,
    /// Whether a path names `atomic::Ordering` or a variant.
    pub atomic_used: bool,
    /// The `option_env` builtin macro at the core root (PA26).
    pub option_env: u32,
    /// The `mem` module's scope, its `ManuallyDrop` struct (its `T` and
    /// constructor `new` follow it), and whether a path names them.
    pub mem: u32,
    pub manually_drop: u32,
    pub manually_drop_new: u32,
    pub manually_drop_used: bool,
    /// `ops::Range` (its `T` follows it), the `Self` of the first of its
    /// twelve `Iterator` impls ([`RANGE_INTS`] order: `Self`, `Item`,
    /// `next` each), whether the typer declares it (a path or a range
    /// expression names it), and whether a half-open range expression
    /// demands it after the walk (PA26).
    pub range: u32,
    pub range_impls: u32,
    pub range_used: bool,
    pub range_demanded: bool,
    /// Whether a `for` loop demands the iteration language items after
    /// the walk.
    pub for_demanded: bool,
    /// The slice iterators `slice::Iter` and `slice::IterMut` (`'a`, `T`
    /// follow each) and the `Self` of each of their impls (PA26): the
    /// `IntoIterator` impls for `&'a [T]` and `&'a [T; N]`, `Iterator`
    /// for the iterator, then the inherent `impl<T> [T]` (`iter`), first
    /// for `Iter` then `IterMut` ([`Crate::ensure_for_loop`]).
    pub slice_iter: u32,
    pub slice_iter_mut: u32,
    pub slice_impls: [u32; 8],
    /// The `Clone` trait, its member scope's `Self` (its `clone` follows)
    /// and the `Self` of `impl<'a, T> Clone for slice::Iter<'a, T>`
    /// (`'a`, `T`, `clone` follow), each published on demand (PA26), and
    /// whether a member named `clone` demands them after the walk.
    pub clone_trait: u32,
    pub clone_self: u32,
    pub clone_impl: u32,
    pub clone_demanded: bool,
    /// The builtin auto traits in [`AUTO_TRAITS`] order, each published
    /// at its first demand ([`NONE`] before).
    pub autos: [u32; 5],
    /// The first definition the names view omits: the builtin auto
    /// traits a published one's library rules name without any source
    /// naming them (`&T: Send` needs `T: Sync`), created after the
    /// resolution walk ([`NONE`]: none).
    pub hidden: u32,
}

/// The integer types of the library's `impl Iterator for Range<int>`
/// impls, in definition order (the reference's: no `Step` trait, one
/// concrete impl per integer type).
pub const RANGE_INTS: [crate::literal::IntTy; 12] = {
    use crate::literal::IntTy::*;
    [
        U8, U16, U32, U64, U128, Usize, I8, I16, I32, I64, I128, Isize,
    ]
};

/// The builtin auto traits (PA23): `Send`, `Sync` and `Unpin` in
/// `marker`, `UnwindSafe` and `RefUnwindSafe` in `panic`.
pub const AUTO_TRAITS: [&str; 5] = ["Send", "Sync", "Unpin", "UnwindSafe", "RefUnwindSafe"];
pub const AUTO_SEND: usize = 0;
pub const AUTO_SYNC: usize = 1;
pub const AUTO_UNPIN: usize = 2;
pub const AUTO_UNWIND_SAFE: usize = 3;
pub const AUTO_REF_UNWIND_SAFE: usize = 4;

/// The `ptr` module's functions in the reference's definition order
/// (PA28): each `unsafe fn NAME<T>`.
pub const PTR_FNS: [&str; 9] = [
    "read_volatile",
    "write_volatile",
    "read",
    "write",
    "read_unaligned",
    "write_unaligned",
    "copy_nonoverlapping",
    "copy",
    "write_bytes",
];
pub const PTR_READ_VOLATILE: usize = 0;
pub const PTR_WRITE_VOLATILE: usize = 1;
pub const PTR_READ: usize = 2;
pub const PTR_WRITE: usize = 3;
pub const PTR_READ_UNALIGNED: usize = 4;
pub const PTR_WRITE_UNALIGNED: usize = 5;
pub const PTR_COPY_NONOVERLAPPING: usize = 6;
pub const PTR_COPY: usize = 7;
pub const PTR_WRITE_BYTES: usize = 8;

/// `AtomicU32`'s methods in the reference's definition order (PA28).
pub const ATOMIC_METHODS: [&str; 13] = [
    "load",
    "store",
    "swap",
    "fetch_add",
    "compare_exchange",
    "compare_exchange_weak",
    "fetch_sub",
    "fetch_and",
    "fetch_or",
    "fetch_xor",
    "fetch_nand",
    "fetch_min",
    "fetch_max",
];

/// The `cmp` items published on demand ([`Crate::demand_cmp`]), each a
/// bit of [`Library::cmp_items`].
pub const CMP_PARTIAL_EQ: u8 = 1;
pub const CMP_EQ: u8 = 2;
pub const CMP_ORDERING: u8 = 4;
pub const CMP_PARTIAL_ORD: u8 = 8;
pub const CMP_ORD: u8 = 16;
const CMP_ITEMS: [(&[u8], u8); 5] = [
    (b"PartialEq", CMP_PARTIAL_EQ),
    (b"Eq", CMP_EQ),
    (b"Ordering", CMP_ORDERING),
    (b"PartialOrd", CMP_PARTIAL_ORD),
    (b"Ord", CMP_ORD),
];

/// The compound assignment traits of `ops` and their methods, in the
/// reference's publication order (after resolution, whatever order the
/// crate names them in).
pub const ASSIGN_TRAITS: [(&str, &str); 10] = [
    ("AddAssign", "add_assign"),
    ("SubAssign", "sub_assign"),
    ("MulAssign", "mul_assign"),
    ("DivAssign", "div_assign"),
    ("RemAssign", "rem_assign"),
    ("BitAndAssign", "bitand_assign"),
    ("BitOrAssign", "bitor_assign"),
    ("BitXorAssign", "bitxor_assign"),
    ("ShlAssign", "shl_assign"),
    ("ShrAssign", "shr_assign"),
];

/// The operator traits of `ops` other than the compound assignments
/// (PA26), each published at its first lookup (an import or path naming
/// it): its name, whether a `Rhs` parameter follows `Self`, whether an
/// `Output` alias precedes its method, and the method. The reference
/// publishes `Index` before `IndexMut`, its supertrait, and calls
/// `IndexMut`'s parameter `Rhs` too (probes `/tmp/l151/p/b2.rs`,
/// `b3.rs`); a glob of `ops` publishes none.
pub const OP_TRAITS: [(&str, bool, bool, &str); 14] = [
    ("Add", true, true, "add"),
    ("Sub", true, true, "sub"),
    ("Mul", true, true, "mul"),
    ("Div", true, true, "div"),
    ("Rem", true, true, "rem"),
    ("BitAnd", true, true, "bitand"),
    ("BitOr", true, true, "bitor"),
    ("BitXor", true, true, "bitxor"),
    ("Shl", true, true, "shl"),
    ("Shr", true, true, "shr"),
    ("Neg", false, true, "neg"),
    ("Not", false, true, "not"),
    ("Index", true, true, "index"),
    ("IndexMut", true, false, "index_mut"),
];
pub const OP_NEG: usize = 10;
pub const OP_NOT: usize = 11;
pub const OP_INDEX: usize = 12;
pub const OP_INDEX_MUT: usize = 13;

/// The [`OP_TRAITS`] index of binary operator `op`.
pub fn op_index(op: crate::syntax::BinOp) -> Option<usize> {
    use crate::syntax::BinOp::*;
    Some(match op {
        Add => 0,
        Sub => 1,
        Mul => 2,
        Div => 3,
        Rem => 4,
        BitAnd => 5,
        BitOr => 6,
        BitXor => 7,
        Shl => 8,
        Shr => 9,
        _ => return None,
    })
}

/// A published library trait's shape (PA26): its definitions, which PA6
/// numbers consecutively from the trait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibTrait {
    pub def: u32,
    /// Its `Self` parameter's definition.
    pub self_def: u32,
    /// Its `Rhs` parameter's definition, or [`NONE`].
    pub rhs: u32,
    /// Its `Output` alias, or [`NONE`].
    pub output: u32,
    pub method: u32,
    pub kind: LibTraitKind,
}

/// What a published library trait is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibTraitKind {
    /// An [`OP_TRAITS`] index.
    Op(usize),
    /// An [`ASSIGN_TRAITS`] index.
    Assign(usize),
    /// A comparison trait: its [`CMP_ITEMS`] bit (`PartialEq`, `Eq`,
    /// `PartialOrd` or `Ord`).
    Cmp(u8),
    /// An iteration trait: [`ITER_ITERATOR`] or [`ITER_INTO`].
    Iter(u8),
    /// `Clone`, once its member is published.
    Clone,
}

/// `Iterator`'s [`LibTraitKind::Iter`] index.
pub const ITER_ITERATOR: u8 = 0;
/// `IntoIterator`'s [`LibTraitKind::Iter`] index.
pub const ITER_INTO: u8 = 1;

/// The methods of the comparison traits in definition order (PA26), by
/// [`CMP_ITEMS`] bit; the first of `PartialEq`, `PartialOrd` and `Ord`
/// is required, the others provided.
pub fn cmp_methods(bit: u8) -> &'static [&'static str] {
    match bit {
        CMP_PARTIAL_EQ => &["eq", "ne"],
        CMP_PARTIAL_ORD => &["partial_cmp", "lt", "le", "gt", "ge"],
        CMP_ORD => &["cmp", "min", "max", "clamp"],
        _ => &[],
    }
}

/// The [`ASSIGN_TRAITS`] index of compound assignment operator `op`.
pub fn assign_index(op: crate::syntax::BinOp) -> Option<usize> {
    use crate::syntax::BinOp::*;
    Some(match op {
        AddAssign => 0,
        SubAssign => 1,
        MulAssign => 2,
        DivAssign => 3,
        RemAssign => 4,
        BitAndAssign => 5,
        BitOrAssign => 6,
        BitXorAssign => 7,
        ShlAssign => 8,
        ShrAssign => 9,
        _ => return None,
    })
}

impl Default for Library {
    fn default() -> Library {
        Library {
            loaded: false,
            core_root: NONE,
            ops: NONE,
            marker: NONE,
            clone: NONE,
            option: NONE,
            result: NONE,
            iter: NONE,
            iterator: NONE,
            slice: NONE,
            ptr: NONE,
            ptr_read: NONE,
            ptr_fns: [NONE; 9],
            atomic_u32: NONE,
            atomic_methods: NONE,
            atomic_site: (NONE, NONE),
            cmp: NONE,
            cmp_items: 0,
            cmp_active: 0,
            ordering_enum: NONE,
            ordering_used: false,
            cmp_defs: [NONE; 5],
            cmp_named: 0,
            ord_trait: NONE,
            assign_named: 0,
            assign_traits: [NONE; 10],
            op_traits: [NONE; 14],
            assign_looked: 0,
            option_enum: NONE,
            result_enum: NONE,
            option_used: false,
            result_used: false,
            slice_len: NONE,
            slice_len_owner: NONE,
            slice_len_param: NONE,
            ptr_add: NONE,
            fn_traits: NONE,
            primitive: NONE,
            max_named: false,
            primitive_max: [NONE; 19],
            primitive_min: [NONE; 19],
            panic: NONE,
            sync: NONE,
            atomic: NONE,
            atomic_ordering: NONE,
            atomic_used: false,
            option_env: NONE,
            mem: NONE,
            manually_drop: NONE,
            manually_drop_new: NONE,
            manually_drop_used: false,
            range: NONE,
            range_impls: NONE,
            range_used: false,
            range_demanded: false,
            for_demanded: false,
            slice_iter: NONE,
            slice_iter_mut: NONE,
            slice_impls: [NONE; 8],
            clone_trait: NONE,
            clone_self: NONE,
            clone_impl: NONE,
            clone_demanded: false,
            autos: [NONE; 5],
            hidden: NONE,
        }
    }
}

impl Library {
    /// Notes a resolved path's definition: a use of `Option`, `Result`
    /// or one of their variants (each enum's definitions are
    /// consecutive: itself, its parameters, two per variant).
    pub fn note_use(&mut self, def: u32) {
        let within = |first: u32, count: u32| first != NONE && def >= first && def < first + count;
        if within(self.option_enum, 6) {
            self.option_used = true;
        }
        if within(self.result_enum, 7) {
            self.result_used = true;
        }
        if within(self.ordering_enum, 7) {
            self.ordering_used = true;
        }
        if within(self.atomic_ordering, 11) {
            self.atomic_used = true;
        }
        if within(self.manually_drop, 3) {
            self.manually_drop_used = true;
        }
        if within(self.range, 2) {
            self.range_used = true;
        }
        if let Some(bit) = self.cmp_owner(def) {
            self.cmp_named |= bit;
        }
        // `Ord::cmp` returns an `Ordering`.
        if def != NONE && def == self.ord_cmp() {
            self.ordering_used = true;
        }
    }

    /// Notes the library enums the named comparison traits' signatures
    /// type (PA26): `PartialOrd::partial_cmp`'s `Option<Ordering>`,
    /// `Ord::cmp`'s `Ordering`. (An overloaded ordering operator's trait
    /// declares them at its first use, `Cx::ensure_cmp_typed`.)
    pub fn note_cmp_named(&mut self) {
        let mut named = self.cmp_named;
        if named & CMP_ORD != 0 {
            named |= CMP_EQ | CMP_PARTIAL_ORD;
        }
        if named & CMP_PARTIAL_ORD != 0 && self.cmp_items & CMP_PARTIAL_ORD != 0 {
            self.option_used = true;
            self.ordering_used = true;
        }
        if named & CMP_ORD != 0 && self.cmp_items & CMP_ORD != 0 {
            self.ordering_used = true;
        }
    }

    /// `Ord::cmp`'s definition ([`NONE`] unless published).
    pub fn ord_cmp(&self) -> u32 {
        match self.ord_trait {
            NONE => NONE,
            def => def + 2,
        }
    }

    /// The shape of published comparison trait `bit` ([`CMP_ITEMS`]):
    /// the trait, `Self`, `Rhs` (`PartialEq` and `PartialOrd`), then its
    /// methods ([`cmp_methods`]).
    pub fn cmp_trait(&self, bit: u8) -> Option<LibTrait> {
        let def = self.cmp_defs[bit.trailing_zeros() as usize];
        if def == NONE || bit == CMP_ORDERING {
            return None;
        }
        let rhs = matches!(bit, CMP_PARTIAL_EQ | CMP_PARTIAL_ORD);
        let first = def + 2 + u32::from(rhs);
        Some(LibTrait {
            def,
            self_def: def + 1,
            rhs: if rhs { def + 2 } else { NONE },
            output: NONE,
            method: if cmp_methods(bit).is_empty() {
                NONE
            } else {
                first
            },
            kind: LibTraitKind::Cmp(bit),
        })
    }

    /// The comparison trait bit of published comparison trait `def`.
    pub fn cmp_trait_bit(&self, def: u32) -> Option<u8> {
        if def == NONE || self.cmp == NONE {
            return None;
        }
        [CMP_PARTIAL_EQ, CMP_EQ, CMP_PARTIAL_ORD, CMP_ORD]
            .into_iter()
            .find(|&bit| self.cmp_defs[bit.trailing_zeros() as usize] == def)
    }

    /// The comparison trait bit and method index of comparison method
    /// `def` ([`cmp_methods`]).
    pub fn cmp_method(&self, def: u32) -> Option<(u8, usize)> {
        if def == NONE || self.cmp == NONE {
            return None;
        }
        for bit in [CMP_PARTIAL_EQ, CMP_PARTIAL_ORD, CMP_ORD] {
            let Some(t) = self.cmp_trait(bit) else {
                continue;
            };
            let count = cmp_methods(bit).len() as u32;
            if def >= t.method && def < t.method + count {
                return Some((bit, (def - t.method) as usize));
            }
        }
        None
    }

    /// The comparison trait bit a definition (the trait or a method)
    /// belongs to.
    fn cmp_owner(&self, def: u32) -> Option<u8> {
        self.cmp_trait_bit(def)
            .or_else(|| self.cmp_method(def).map(|m| m.0))
    }

    /// The method of the compound assignment trait at [`ASSIGN_TRAITS`]
    /// index `index` ([`NONE`] unless published).
    pub fn assign_method(&self, index: usize) -> u32 {
        match self.assign_traits[index] {
            NONE => NONE,
            def => def + 3,
        }
    }

    /// The [`ASSIGN_TRAITS`] index of compound assignment method `def`.
    pub fn assign_method_index(&self, def: u32) -> Option<usize> {
        (0..ASSIGN_TRAITS.len()).find(|&i| def != NONE && self.assign_method(i) == def)
    }

    /// The shape of published operator trait `index` of [`OP_TRAITS`].
    pub fn op_trait(&self, index: usize) -> Option<LibTrait> {
        let def = self.op_traits[index];
        if def == NONE {
            return None;
        }
        let (_, rhs, output, _) = OP_TRAITS[index];
        let params = 1 + u32::from(rhs);
        Some(LibTrait {
            def,
            self_def: def + 1,
            rhs: if rhs { def + 2 } else { NONE },
            output: if output { def + 1 + params } else { NONE },
            method: def + 1 + params + u32::from(output),
            kind: LibTraitKind::Op(index),
        })
    }

    /// The shape of published compound assignment trait `index` of
    /// [`ASSIGN_TRAITS`].
    pub fn assign_trait(&self, index: usize) -> Option<LibTrait> {
        let def = self.assign_traits[index];
        // Lazily: an unpublished trait's `NONE + 1` overflows (PA37's
        // overflow-checked stage 1 aborts on it).
        (def != NONE).then(|| LibTrait {
            def,
            self_def: def + 1,
            rhs: def + 2,
            output: NONE,
            method: def + 3,
            kind: LibTraitKind::Assign(index),
        })
    }

    /// The shape of published iteration trait `which` ([`ITER_ITERATOR`]
    /// or [`ITER_INTO`]): the trait, `Self`, `Item`, `IntoIterator`'s
    /// `IntoIter`, then the method (`next` or `into_iter`).
    pub fn iter_trait(&self, which: u8) -> Option<LibTrait> {
        if self.iterator == NONE {
            return None;
        }
        let def = self.iterator + 4 * u32::from(which);
        Some(LibTrait {
            def,
            self_def: def + 1,
            rhs: NONE,
            output: def + 2,
            method: def + 3 + u32::from(which),
            kind: LibTraitKind::Iter(which),
        })
    }

    /// The `Self` definition of the library's iteration impl `which`:
    /// [`ITER_INTO`]'s `impl<I: Iterator> IntoIterator for I` (`Self`,
    /// `I`, `Item`, `IntoIter`, `into_iter`) or [`ITER_ITERATOR`]'s
    /// `impl<'a, I: Iterator + ?Sized> Iterator for &'a mut I` (`Self`,
    /// `I`, `'a`, `Item`, `next`).
    pub fn iter_impl(&self, which: u8) -> u32 {
        match (self.iterator, which) {
            (NONE, _) => NONE,
            (base, ITER_INTO) => base + 9,
            (base, _) => base + 14,
        }
    }

    /// The iteration trait index of published iteration trait `def`.
    pub fn iter_trait_index(&self, def: u32) -> Option<u8> {
        let base = self.iterator;
        if base == NONE || def < base {
            return None;
        }
        match def - base {
            0 => Some(ITER_ITERATOR),
            4 => Some(ITER_INTO),
            _ => None,
        }
    }

    /// `Clone` as a library trait once its member is published:
    /// `trait Clone { fn clone(&self) -> Self; }`.
    pub fn clone_lib_trait(&self) -> Option<LibTrait> {
        (self.clone_self != NONE).then(|| LibTrait {
            def: self.clone_trait,
            self_def: self.clone_self,
            rhs: NONE,
            output: NONE,
            method: self.clone_self + 1,
            kind: LibTraitKind::Clone,
        })
    }

    /// Whether `def` is the library's `Clone` trait.
    pub fn is_clone_trait(&self, def: u32) -> bool {
        def != NONE && def == self.clone_trait
    }

    /// Every definition [`Self::lib_trait_of`] or [`Self::cmp_trait_bit`]
    /// may answer for: a pass over the published library traits reads
    /// these and no other sourceless definition.
    pub fn trait_defs(&self) -> Vec<u32> {
        let iter = [self.iterator, self.iterator.saturating_add(4)];
        let mut defs: Vec<u32> = (iter.into_iter().filter(|_| self.iterator != NONE))
            .chain([self.clone_trait])
            .chain(self.op_traits)
            .chain(self.assign_traits)
            .chain(self.cmp_defs)
            .filter(|&def| def != NONE)
            .collect();
        defs.sort_unstable();
        defs.dedup();
        defs
    }

    /// The shape of published library trait `def`, if it is one.
    pub fn lib_trait_of(&self, def: u32) -> Option<LibTrait> {
        if def == NONE {
            return None;
        }
        if def == self.clone_trait {
            return self.clone_lib_trait();
        }
        if let Some(which) = self.iter_trait_index(def) {
            return self.iter_trait(which);
        }
        if let Some(i) = self.op_traits.iter().position(|&d| d == def) {
            return self.op_trait(i);
        }
        let i = self.assign_traits.iter().position(|&d| d == def)?;
        if self.assign_looked & (1 << i) == 0 {
            return None;
        }
        self.assign_trait(i)
    }

    /// The [`OP_TRAITS`] index of the operator trait whose method is
    /// `def`.
    pub fn op_method_index(&self, def: u32) -> Option<usize> {
        (0..OP_TRAITS.len())
            .find(|&i| def != NONE && self.op_trait(i).is_some_and(|t| t.method == def))
    }

    /// The [`AUTO_TRAITS`] index of builtin auto trait `def`, if it is
    /// one.
    pub fn auto_index(&self, def: u32) -> Option<usize> {
        if def == NONE {
            return None;
        }
        self.autos.iter().position(|&d| d == def)
    }
}

/// A generic parameter of a header declaration.
#[derive(Clone, Copy)]
enum Param {
    Type(&'static str),
    Lifetime(&'static str),
}

use Param::{Lifetime as L, Type as T};

const SELF: Param = Param::Type("Self");

/// An associated item of a header declaration.
#[derive(Clone, Copy)]
enum Member {
    Alias(&'static str),
    Fn(&'static str),
}

use Member::{Alias, Fn};

/// A library module that can be loaded on demand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibModule {
    Ops,
    Marker,
    Clone,
    Option,
    Result,
    /// The callable traits (in `ops`).
    Function,
    /// The comparison traits, each published at its own demand.
    Cmp,
    /// `Iterator` and `IntoIterator`.
    Iter,
}

impl Crate {
    pub fn ensure_extern_prelude(&mut self) -> u32 {
        if self.extern_prelude == NONE {
            self.extern_prelude = self.new_scope(0, NONE, ScopeKind::Library, true);
        }
        self.extern_prelude
    }

    fn lib_def(&mut self, kind: DefKind, name: &str, scope: u32, members: u32) -> u32 {
        let name = self.names.intern(name);
        let def = self.new_def(Ns::Type, kind, name, scope, PUBLIC, None, members);
        self.bind_direct(scope, def, false);
        def
    }

    /// Loads the extern prelude crates and `ops::Drop`.
    pub fn ensure_base(&mut self) {
        if self.library.loaded {
            return;
        }
        self.library.loaded = true;
        let prelude = self.ensure_extern_prelude();
        let root = self.new_scope(0, NONE, ScopeKind::Library, true);
        self.library.core_root = root;
        let ops = self.new_scope(0, NONE, ScopeKind::Library, true);
        self.library.ops = ops;
        self.lib_def(DefKind::BuiltinTrait, "Drop", ops, NONE);
        self.lib_def(DefKind::Module, "ops", root, ops);
        // A `no_core` crate's extern prelude has no library crate: a
        // member publication there must not shadow its own `extern crate
        // self as core` (PA31 `derived-sizing`'s `::core::clone::Clone`).
        if self.no_core {
            return;
        }
        self.lib_def(DefKind::Module, "core", prelude, root);
        if !self.no_std {
            self.lib_def(DefKind::Module, "std", prelude, root);
        }
    }

    /// Loads one library module and returns its scope.
    pub fn ensure_lib_module(&mut self, module: LibModule) -> u32 {
        self.ensure_base();
        match module {
            LibModule::Ops => self.library.ops,
            LibModule::Marker => {
                if self.library.marker == NONE {
                    let scope = self.new_scope(0, NONE, ScopeKind::Library, true);
                    self.library.marker = scope;
                    self.lib_def(DefKind::BuiltinTrait, "Copy", scope, NONE);
                    self.lib_def(DefKind::BuiltinTrait, "Sized", scope, NONE);
                    let root = self.library.core_root;
                    self.lib_def(DefKind::Module, "marker", root, scope);
                }
                self.library.marker
            }
            LibModule::Clone => {
                if self.library.clone == NONE {
                    let scope = self.new_scope(0, NONE, ScopeKind::Library, true);
                    self.library.clone = scope;
                    self.library.clone_trait =
                        self.lib_def(DefKind::BuiltinTrait, "Clone", scope, NONE);
                    let root = self.library.core_root;
                    self.lib_def(DefKind::Module, "clone", root, scope);
                }
                self.library.clone
            }
            LibModule::Option => {
                self.ensure_option();
                self.library.option
            }
            LibModule::Result => {
                self.ensure_result();
                self.library.result
            }
            LibModule::Function => {
                self.ensure_fn_traits();
                self.library.ops
            }
            LibModule::Cmp => self.ensure_cmp_module(false),
            LibModule::Iter => self.ensure_iter(),
        }
    }

    fn lib_item(&mut self, ns: Ns, kind: DefKind, name: &str, scope: u32, members: u32) -> u32 {
        let name = self.names.intern(name);
        let def = self.new_def(ns, kind, name, scope, PUBLIC, None, members);
        self.bind_direct(scope, def, false);
        def
    }

    fn lib_params(&mut self, scope: u32, params: &[Param]) {
        for &param in params {
            match param {
                Param::Type(name) => self.lib_item(Ns::Type, DefKind::Generic, name, scope, NONE),
                Param::Lifetime(name) => {
                    self.lib_item(Ns::Type, DefKind::Lifetime, name, scope, NONE)
                }
            };
        }
    }

    fn lib_members(&mut self, scope: u32, members: &[Member]) {
        for &member in members {
            match member {
                Member::Alias(name) => self.lib_item(Ns::Type, DefKind::Alias, name, scope, NONE),
                Member::Fn(name) => self.lib_item(Ns::Value, DefKind::Function, name, scope, NONE),
            };
        }
    }

    /// A header module: its definition precedes its contents.
    fn lib_header(&mut self, name: &str) -> u32 {
        self.ensure_base();
        let scope = self.new_scope(0, NONE, ScopeKind::Library, true);
        let root = self.library.core_root;
        self.lib_item(Ns::Type, DefKind::Module, name, root, scope);
        scope
    }

    /// A trait with a member scope and a generics scope.
    fn lib_trait(&mut self, module: u32, name: &str, params: &[Param], members: &[Member]) -> u32 {
        let scope = self.new_scope(0, NONE, ScopeKind::Library, true);
        let def = self.lib_item(Ns::Type, DefKind::BuiltinTrait, name, module, scope);
        let generics = self.new_scope(0, NONE, ScopeKind::Library, true);
        self.lib_params(generics, params);
        self.lib_members(scope, members);
        def
    }

    /// The callable traits `Fn`, `FnMut` and `FnOnce` in `ops`.
    pub fn ensure_fn_traits(&mut self) {
        if self.library.fn_traits != NONE {
            return;
        }
        self.ensure_base();
        let ops = self.library.ops;
        let args = [SELF, T("Args")];
        self.library.fn_traits = self.lib_trait(ops, "Fn", &args, &[]);
        self.lib_trait(ops, "FnMut", &args, &[]);
        self.lib_trait(ops, "FnOnce", &args, &[Alias("Output")]);
    }

    /// Whether `def` is a published comparison trait (`PartialEq`, `Eq`,
    /// `PartialOrd` or `Ord`): its members resolve as a trait's.
    pub fn is_cmp_trait(&self, def: u32) -> bool {
        let d = &self.defs[def as usize];
        d.kind == DefKind::BuiltinTrait
            && d.file == NONE
            && d.scope == self.library.cmp
            && d.members != NONE
    }

    /// Whether `def` is a published operator trait of `ops`, not a
    /// callable one.
    fn is_op_trait(&self, def: u32) -> bool {
        let d = &self.defs[def as usize];
        d.kind == DefKind::BuiltinTrait
            && d.file == NONE
            && d.scope == self.library.ops
            && self.callable_kind(def).is_none()
    }

    /// Whether `def` is a published library trait whose members resolve
    /// as a trait's: a comparison, operator or iteration trait (the
    /// reference's `Ord::cmp`, `Add::add`, `Iterator::next`).
    pub fn has_trait_members(&self, def: u32) -> bool {
        self.is_cmp_trait(def)
            || self.is_op_trait(def)
            || self.library.iter_trait_index(def).is_some()
            || self.library.is_clone_trait(def) && self.library.clone_self != NONE
    }

    /// The callable kind of library trait `def`: `Fn` (0), `FnMut` (1)
    /// or `FnOnce` (2).
    pub fn callable_kind(&self, def: u32) -> Option<u8> {
        let first = self.library.fn_traits;
        if first == NONE || def < first {
            return None;
        }
        match def - first {
            0 => Some(0),
            3 => Some(1),
            6 => Some(2),
            _ => None,
        }
    }

    /// An enum whose variants each have a value and a type definition;
    /// a variant's flags mark a unit or tuple constructor.
    fn lib_enum(
        &mut self,
        module: u32,
        name: &str,
        params: &[Param],
        variants: &[(&str, u8)],
    ) -> u32 {
        let scope = self.new_scope(0, NONE, ScopeKind::Library, true);
        let def = self.lib_item(Ns::Type, DefKind::Enum, name, module, scope);
        let generics = self.new_scope(0, NONE, ScopeKind::Library, true);
        self.lib_params(generics, params);
        for &(variant, flags) in variants {
            let value = self.lib_item(Ns::Value, DefKind::Variant, variant, scope, NONE);
            self.defs[value as usize].flags = flags;
            self.lib_item(Ns::Type, DefKind::Variant, variant, scope, NONE);
        }
        def
    }

    fn lib_struct(&mut self, module: u32, name: &str, params: &[Param]) {
        let scope = self.new_scope(0, NONE, ScopeKind::Library, true);
        self.lib_item(Ns::Type, DefKind::Struct, name, module, scope);
        let generics = self.new_scope(0, NONE, ScopeKind::Library, true);
        self.lib_params(generics, params);
    }

    /// An impl whose `Self`, generics and items share one scope, or whose
    /// items have their own scope when `split`.
    fn lib_impl(&mut self, params: &[Param], members: &[Member], split: bool) {
        let scope = self.new_scope(0, NONE, ScopeKind::Library, true);
        self.lib_item(Ns::Type, DefKind::SelfType, "Self", scope, NONE);
        self.lib_params(scope, params);
        let items = if split {
            self.new_scope(0, NONE, ScopeKind::Library, true)
        } else {
            scope
        };
        self.lib_members(items, members);
    }

    pub fn ensure_option(&mut self) {
        if self.library.option != NONE {
            return;
        }
        let option = self.lib_header("option");
        self.library.option = option;
        let variants = [("None", DEF_UNIT), ("Some", DEF_TUPLE)];
        self.library.option_enum = self.lib_enum(option, "Option", &[T("T")], &variants);
    }

    pub fn ensure_result(&mut self) {
        if self.library.result != NONE {
            return;
        }
        let result = self.lib_header("result");
        self.library.result = result;
        let variants = [("Ok", DEF_TUPLE), ("Err", DEF_TUPLE)];
        self.library.result_enum = self.lib_enum(result, "Result", &[T("T"), T("E")], &variants);
    }

    fn ensure_ptr(&mut self) {
        if self.library.ptr != NONE {
            return;
        }
        let ptr = self.lib_header("ptr");
        self.library.ptr = ptr;
        self.library.ptr_read = self.lib_item(Ns::Value, DefKind::Function, "read", ptr, NONE);
        self.library.ptr_fns[PTR_READ] = self.library.ptr_read;
        let generics = self.new_scope(0, NONE, ScopeKind::Library, true);
        self.lib_params(generics, &[T("T")]);
    }

    /// The `ptr` module with its functions (PA28), all published at the
    /// module's first demand, an import's or a path's (the reference's
    /// names view: the header, then each function and its `T` in
    /// [`PTR_FNS`] order). A `read` a `for` loop published earlier
    /// keeps its definition.
    pub fn ensure_ptr_module(&mut self) -> u32 {
        if self.library.ptr == NONE || self.library.ptr_fns.contains(&NONE) {
            if self.library.ptr == NONE {
                self.library.ptr = self.lib_header("ptr");
            }
            let ptr = self.library.ptr;
            for (k, name) in PTR_FNS.iter().enumerate() {
                if self.library.ptr_fns[k] != NONE {
                    continue;
                }
                self.library.ptr_fns[k] =
                    self.lib_item(Ns::Value, DefKind::Function, name, ptr, NONE);
                let generics = self.new_scope(0, NONE, ScopeKind::Library, true);
                self.lib_params(generics, &[T("T")]);
            }
            self.library.ptr_read = self.library.ptr_fns[PTR_READ];
        }
        self.library.ptr
    }

    /// The `iter` module: `Iterator` (`Self`, `Item`, `next`),
    /// `IntoIterator` (`Self`, `Item`, `IntoIter`, `into_iter`), the
    /// blanket `impl<I: Iterator> IntoIterator for I` and `impl<'a, I:
    /// Iterator> Iterator for &'a mut I`, published whole at the first
    /// demand (a path, an import, a prelude name or a `for` loop). The
    /// traits follow `Option` (`next`'s signature names it).
    pub fn ensure_iter(&mut self) -> u32 {
        if self.library.iter == NONE {
            self.ensure_option();
            let iter = self.lib_header("iter");
            self.library.iter = iter;
            // `next`'s signature names `Option`.
            self.library.option_used = true;
            let into = [Alias("Item"), Alias("IntoIter"), Fn("into_iter")];
            self.library.iterator =
                self.lib_trait(iter, "Iterator", &[SELF], &[Alias("Item"), Fn("next")]);
            self.lib_trait(iter, "IntoIterator", &[SELF], &into);
            self.lib_impl(&[T("I")], &into, true);
            self.lib_impl(&[T("I"), L("a")], &[Alias("Item"), Fn("next")], true);
        }
        self.library.iter
    }

    /// The `slice` module's header alone (`use core::slice;`).
    pub fn ensure_slice_header(&mut self) -> u32 {
        if self.library.slice == NONE {
            self.library.slice = self.lib_header("slice");
        }
        self.library.slice
    }

    /// `slice::Iter<'a, T>` after the header: at a path or import naming
    /// a slice iterator (the reference's names view, probes
    /// `student.tests/pa26/l153/slice`), the rest after the walk.
    fn ensure_slice_iter(&mut self) {
        let slice = self.ensure_slice_header();
        if self.library.slice_iter == NONE {
            self.library.slice_iter = self.defs.len() as u32;
            self.lib_struct(slice, "Iter", &[L("a"), T("T")]);
        }
    }

    /// `slice::IterMut<'a, T>` after the header alone: a path naming it
    /// publishes `Iter` later, with the impls (PA26 loop 160 fixture
    /// `named-iter-mut`: the reference's `IterMut` at def 45, `Iter` at
    /// 84).
    fn ensure_slice_iter_mut(&mut self) {
        let slice = self.ensure_slice_header();
        if self.library.slice_iter_mut == NONE {
            self.library.slice_iter_mut = self.defs.len() as u32;
            self.lib_struct(slice, "IterMut", &[L("a"), T("T")]);
        }
    }

    /// A slice member a path or import names: `Iter` or `IterMut`
    /// publishes the slice iterators (the rest after the walk). The
    /// reference publishes a named `IterMut` after the walk, before the
    /// impls; urustc binds it at the path (only def numbers differ).
    fn ensure_slice_member(&mut self, name: NameId) {
        match self.names.bytes(name) {
            b"Iter" => self.ensure_slice_iter(),
            b"IterMut" => self.ensure_slice_iter_mut(),
            _ => return,
        }
        self.library.for_demanded = true;
    }

    /// The language items of a `for` loop (or a slice iterator's name):
    /// the `iter` traits, then `slice::Iter` with its four impls,
    /// `IterMut`, `ptr` and `IterMut`'s four.
    pub fn ensure_for_loop(&mut self) {
        self.ensure_iter();
        self.ensure_slice_iter();
        if self.library.slice_impls[0] != NONE {
            return;
        }
        let into = [Alias("Item"), Alias("IntoIter"), Fn("into_iter")];
        let next = [Alias("Item"), Fn("next")];
        for k in 0..8 {
            if k == 4 {
                self.ensure_slice_iter_mut();
                self.ensure_ptr();
            }
            self.library.slice_impls[k] = self.defs.len() as u32;
            match k % 4 {
                0 => self.lib_impl(&[T("T"), L("a")], &into, false),
                1 => self.lib_impl(&[T("T"), L("a"), T("N")], &into, false),
                2 => self.lib_impl(&[T("T"), L("a")], &next, false),
                _ => self.lib_impl(
                    &[T("T")],
                    &[Fn(if k == 3 { "iter" } else { "iter_mut" })],
                    false,
                ),
            }
        }
    }

    /// `Clone`'s member scope: its `Self` and `fn clone`, after the trait
    /// and its module (the reference's names view: at a path through the
    /// trait, `Clone::clone`, or after the walk for any other member
    /// named `clone`).
    pub fn ensure_clone_members(&mut self) {
        let clone_trait = self.library.clone_trait;
        if clone_trait == NONE {
            self.ensure_lib_module(LibModule::Clone);
            return self.ensure_clone_members();
        }
        if self.library.clone_self != NONE {
            return;
        }
        let scope = self.new_scope(0, NONE, ScopeKind::Library, true);
        self.defs[clone_trait as usize].members = scope;
        let generics = self.new_scope(0, NONE, ScopeKind::Library, true);
        self.library.clone_self = self.defs.len() as u32;
        self.lib_params(generics, &[SELF]);
        self.lib_members(scope, &[Fn("clone")]);
    }

    /// After the walk (and a `for` loop's items): `Clone`'s members when
    /// demanded, then, with the slice iterators published, `impl<'a, T>
    /// Clone for slice::Iter<'a, T>` (`Self`, `'a`, `T`, `clone`).
    pub fn ensure_clone_items(&mut self) {
        self.ensure_clone_members();
        if self.library.slice_impls[0] == NONE || self.library.clone_impl != NONE {
            return;
        }
        self.library.clone_impl = self.defs.len() as u32;
        self.lib_impl(&[L("a"), T("T")], &[Fn("clone")], false);
    }

    /// `ops::Range<T>` (its member and generics scopes, `T`): published at
    /// a path naming it, or after the walk for a range expression (the
    /// reference's names view: after the operator items and a `for`
    /// loop's).
    pub fn ensure_range_struct(&mut self) -> u32 {
        if self.library.range == NONE {
            self.ensure_base();
            let ops = self.library.ops;
            let members = self.new_scope(0, NONE, ScopeKind::Library, true);
            self.library.range = self.lib_item(Ns::Type, DefKind::Struct, "Range", ops, members);
            let generics = self.new_scope(0, NONE, ScopeKind::Library, true);
            self.lib_params(generics, &[T("T")]);
        }
        self.library.range
    }

    /// The library's twelve `impl Iterator for Range<int>` (`Self`,
    /// `Item`, `next` each, in [`RANGE_INTS`] order), after the `iter`
    /// items they implement: once `Range` is published, after the walk.
    pub fn ensure_range_impls(&mut self) {
        if self.library.range == NONE || self.library.range_impls != NONE {
            return;
        }
        self.ensure_iter();
        let first = self.defs.len() as u32;
        for _ in RANGE_INTS {
            self.lib_impl(&[], &[Alias("Item"), Fn("next")], false);
        }
        self.library.range_impls = first;
    }

    /// The `cmp` module: its header at the first demand, and every item
    /// with `full` (an import of the module itself, a glob or a group
    /// under it: the reference's declaration order, `Ord`'s).
    pub fn ensure_cmp_module(&mut self, full: bool) -> u32 {
        if self.library.cmp == NONE {
            self.library.cmp = self.lib_header("cmp");
        }
        if full {
            self.demand_cmp(CMP_ORD);
        }
        self.library.cmp
    }

    /// Publishes `cmp` item `item` at its demand (an import or path
    /// naming it, a prelude name, an operator's language item) after
    /// what it names: a trait's supertraits and signature types first
    /// (`PartialOrd` needs `PartialEq`, `Ordering` and `Option`; `Ord`
    /// needs `Eq` and `PartialOrd`), `Ordering` itself first and then
    /// the traits it derives. A trait whose requirement is still being
    /// published waits for the demand to end. The reference's orders
    /// (probes `student.tests/pa24/l146/cmp-names`): `use
    /// std::cmp::Ordering` publishes `Ordering`, `PartialEq`, `Eq`,
    /// `Option`, `PartialOrd`, `Ord`; `<` publishes `PartialEq`,
    /// `Ordering`, `Eq`, `Option`, `PartialOrd`, `Ord`; `T: Ord`
    /// publishes `PartialEq`, `Eq`, `Ordering`, `Option`, `PartialOrd`,
    /// `Ord`; `T: Eq` publishes `PartialEq` and `Eq` alone.
    pub fn demand_cmp(&mut self, item: u8) {
        self.ensure_cmp_module(false);
        self.publish_cmp(item);
        if self.library.cmp_items & CMP_ORDERING != 0 {
            for item in [CMP_PARTIAL_EQ, CMP_EQ, CMP_PARTIAL_ORD, CMP_ORD] {
                self.publish_cmp(item);
            }
        }
    }

    /// [`Crate::demand_cmp`]'s step: whether `item` is published (now or
    /// before) rather than waiting on an item in progress.
    fn publish_cmp(&mut self, item: u8) -> bool {
        if self.library.cmp_items & item != 0 {
            return true;
        }
        if self.library.cmp_active & item != 0 {
            return false;
        }
        self.library.cmp_active |= item;
        let ready = match item {
            CMP_EQ => self.publish_cmp(CMP_PARTIAL_EQ),
            CMP_PARTIAL_ORD => {
                self.publish_cmp(CMP_PARTIAL_EQ);
                self.publish_cmp(CMP_ORDERING);
                self.ensure_option();
                true
            }
            CMP_ORD => self.publish_cmp(CMP_EQ) & self.publish_cmp(CMP_PARTIAL_ORD),
            _ => true,
        };
        self.library.cmp_active &= !item;
        if !ready {
            return false;
        }
        self.library.cmp_items |= item;
        let cmp = self.library.cmp;
        let rhs = [SELF, T("Rhs")];
        match item {
            CMP_PARTIAL_EQ => {
                self.library.cmp_defs[0] =
                    self.lib_trait(cmp, "PartialEq", &rhs, &[Fn("eq"), Fn("ne")]);
            }
            CMP_EQ => {
                self.library.cmp_defs[1] = self.lib_trait(cmp, "Eq", &[SELF], &[]);
            }
            CMP_ORDERING => {
                let units = [
                    ("Less", DEF_UNIT),
                    ("Equal", DEF_UNIT),
                    ("Greater", DEF_UNIT),
                ];
                self.library.ordering_enum = self.lib_enum(cmp, "Ordering", &[], &units);
                self.library.cmp_defs[2] = self.library.ordering_enum;
                for item in [CMP_PARTIAL_EQ, CMP_EQ, CMP_PARTIAL_ORD, CMP_ORD] {
                    self.publish_cmp(item);
                }
            }
            CMP_PARTIAL_ORD => {
                let partial = [Fn("partial_cmp"), Fn("lt"), Fn("le"), Fn("gt"), Fn("ge")];
                self.library.cmp_defs[3] = self.lib_trait(cmp, "PartialOrd", &rhs, &partial);
            }
            _ => {
                let ord = [Fn("cmp"), Fn("min"), Fn("max"), Fn("clamp")];
                self.library.ord_trait = self.lib_trait(cmp, "Ord", &[SELF], &ord);
                self.library.cmp_defs[4] = self.library.ord_trait;
            }
        }
        true
    }

    /// The language item of the equality operators: `PartialEq` alone
    /// (`==` and `!=` publish nothing else; probes `/tmp/l144/p/eq.rs`,
    /// `c3.rs`).
    pub fn ensure_partial_eq(&mut self) {
        self.demand_cmp(CMP_PARTIAL_EQ);
    }

    /// The language items of the comparison operators: `PartialOrd` and
    /// what it names.
    pub fn ensure_cmp(&mut self) {
        self.demand_cmp(CMP_PARTIAL_ORD);
    }

    /// Publishes the compound assignment traits the crate names, in
    /// [`ASSIGN_TRAITS`] order, each in `ops` with `Self`, `Rhs` and its
    /// method (the reference's numbering: after the `cmp` items, probes
    /// `/tmp/l144/p/ord*.rs`).
    pub fn ensure_assign_traits(&mut self) {
        let named = self.library.assign_named;
        for i in 0..ASSIGN_TRAITS.len() {
            if named & (1 << i) != 0 {
                self.ensure_assign_trait(i);
            }
        }
    }

    /// Publishes compound assignment trait `index` of [`ASSIGN_TRAITS`]
    /// in `ops` (an import naming it publishes it there, probe
    /// `/tmp/l151/p/b5.rs`).
    pub fn ensure_assign_trait(&mut self, index: usize) -> u32 {
        if self.library.assign_traits[index] == NONE {
            self.ensure_base();
            let ops = self.library.ops;
            let (name, method) = ASSIGN_TRAITS[index];
            self.library.assign_traits[index] =
                self.lib_trait(ops, name, &[SELF, T("Rhs")], &[Fn(method)]);
        }
        self.library.assign_traits[index]
    }

    /// Publishes operator trait `index` of [`OP_TRAITS`] in `ops`, after
    /// its supertrait (`Index` for `IndexMut`).
    pub fn ensure_op_trait(&mut self, index: usize) -> u32 {
        if self.library.op_traits[index] != NONE {
            return self.library.op_traits[index];
        }
        if index == OP_INDEX_MUT {
            self.ensure_op_trait(OP_INDEX);
        }
        self.ensure_base();
        let ops = self.library.ops;
        let (name, rhs, output, method) = OP_TRAITS[index];
        let params: &[Param] = if rhs { &[SELF, T("Rhs")] } else { &[SELF] };
        let members: &[Member] = if output {
            &[Alias("Output"), Fn(method)]
        } else {
            &[Fn(method)]
        };
        self.library.op_traits[index] = self.lib_trait(ops, name, params, members);
        self.library.op_traits[index]
    }

    /// Publishes the slice `len` at the first member so named, whatever
    /// it selects: the owner `impl<T> [T]` (its `Self` definition), `len`
    /// in the owner's scope, then the owner's `T` (bound nowhere: no
    /// member path reaches it). No header module or base is loaded; the
    /// typer states them only when a method probe reaches a slice
    /// (`/tmp/l131/A/probes/q1.rs`: a user struct's `len` still numbers
    /// three definitions).
    pub fn ensure_slice_len(&mut self) {
        if self.library.slice_len != NONE {
            return;
        }
        let scope = self.new_scope(0, NONE, ScopeKind::Library, true);
        self.library.slice_len_owner =
            self.lib_item(Ns::Type, DefKind::SelfType, "Self", scope, scope);
        self.library.slice_len = self.lib_item(Ns::Value, DefKind::Function, "len", scope, NONE);
        let name = self.names.intern("T");
        self.library.slice_len_param =
            self.new_def(Ns::Type, DefKind::Generic, name, scope, PUBLIC, None, NONE);
    }

    /// Publishes the raw pointers' `add` at the first member so named,
    /// whatever it selects, as the slice `len` is: the owners `impl<T>
    /// *const T` and `impl<T> *mut T`, each in its own scope with its
    /// `Self`, `add` and `T` (the reference's names view, probes
    /// `/tmp/l151/p/c1.rs`, `c2.rs`: before the walk resolves the
    /// member's qualified trait).
    pub fn ensure_ptr_add(&mut self) {
        if self.library.ptr_add != NONE {
            return;
        }
        for _ in 0..2 {
            let scope = self.new_scope(0, NONE, ScopeKind::Library, true);
            let owner = self.lib_item(Ns::Type, DefKind::SelfType, "Self", scope, scope);
            if self.library.ptr_add == NONE {
                self.library.ptr_add = owner;
            }
            self.lib_item(Ns::Value, DefKind::Function, "add", scope, NONE);
            self.lib_item(Ns::Type, DefKind::Generic, "T", scope, NONE);
        }
    }

    /// Publishes each primitive's `MAX` constants, then their `MIN`
    /// constants, once the resolution walk is done (one library scope
    /// holds them; nothing binds them, the typer selects them by the
    /// prefix type). Every primitive but `bool` and `str` has a `MAX`;
    /// only `char` and the floats have a `MIN` (the reference's library:
    /// `u8::MIN` is "missing value resolution", loop 215). Their
    /// definitions are consecutive and their numbers unobservable (a use
    /// is its value).
    pub fn ensure_primitive_consts(&mut self) {
        if self.library.primitive_max.iter().any(|&d| d != NONE) {
            return;
        }
        let scope = self.new_scope(0, NONE, ScopeKind::Library, true);
        for min in [false, true] {
            let name = self.names.intern(if min { "MIN" } else { "MAX" });
            for (i, primitive) in super::PRIMITIVES.iter().enumerate() {
                let integer = !matches!(*primitive, "char" | "f32" | "f64" | "f16" | "f128");
                if matches!(*primitive, "bool" | "str") || min && integer {
                    continue;
                }
                let def = self.new_def(Ns::Value, DefKind::Const, name, scope, PUBLIC, None, NONE);
                match min {
                    false => self.library.primitive_max[i] = def,
                    true => self.library.primitive_min[i] = def,
                }
            }
        }
    }

    /// The `primitive` module: a binding of each primitive type (none
    /// before the primitives are defined, PA8's expansion).
    fn ensure_primitive_module(&mut self) -> Option<u32> {
        if self.library.primitive != NONE {
            return Some(self.library.primitive);
        }
        if self.primitives[0] == NONE {
            return None;
        }
        let scope = self.lib_header("primitive");
        self.library.primitive = scope;
        for i in 0..self.primitives.len() {
            let def = self.primitives[i];
            self.bind_direct(scope, def, false);
        }
        Some(scope)
    }

    /// The published `MAX` (or, `min`, `MIN`) constant of the primitive
    /// with index `index`.
    pub fn primitive_max(&self, index: usize, min: bool) -> Option<u32> {
        let table = match min {
            false => &self.library.primitive_max,
            true => &self.library.primitive_min,
        };
        let def = *table.get(index)?;
        (def != NONE).then_some(def)
    }

    /// The primitive index of published `MAX` or `MIN` constant `def`
    /// and whether it is a `MIN`, if it is one (they are consecutive,
    /// `char`'s `MAX` first, then the `MIN`s from `char`'s to `f128`'s).
    pub fn primitive_const_index(&self, def: u32) -> Option<(usize, bool)> {
        let lib = &self.library;
        let (first, last) = (lib.primitive_max[1], lib.primitive_min[18]);
        if first == NONE || def < first || def > last {
            return None;
        }
        let max = lib.primitive_max.iter().position(|&d| d == def);
        max.map(|i| (i, false)).or_else(|| {
            lib.primitive_min
                .iter()
                .position(|&d| d == def)
                .map(|i| (i, true))
        })
    }

    /// The `panic` module (its definition first); `full` publishes its
    /// auto traits too, as an import naming the module itself does (a
    /// glob, a group's prefix or the module: the reference's `use
    /// core::panic as p;` numbers `UnwindSafe` and `RefUnwindSafe` right
    /// after the module, while `use core::panic::UnwindSafe;` publishes
    /// that one alone).
    pub fn ensure_panic(&mut self, full: bool) -> u32 {
        if self.library.panic == NONE {
            self.library.panic = self.lib_header("panic");
        }
        if full {
            self.ensure_auto(AUTO_UNWIND_SAFE);
            self.ensure_auto(AUTO_REF_UNWIND_SAFE);
        }
        self.library.panic
    }

    /// The `sync` module: its header alone (PA26 publishes only
    /// `atomic::Ordering` under it).
    pub fn ensure_sync(&mut self) -> u32 {
        if self.library.sync == NONE {
            self.library.sync = self.lib_header("sync");
        }
        self.library.sync
    }

    /// Whether `def` is the library's `sync` module.
    pub fn is_sync_module(&self, def: u32) -> bool {
        if self.library.sync == NONE {
            return false;
        }
        self.defs
            .get(def as usize)
            .is_some_and(|d| d.kind == DefKind::Module && d.members == self.library.sync)
    }

    /// The `sync::atomic` module: its definition in `sync`, after
    /// `sync`'s (the reference's names view: `sync`, `atomic`, then the
    /// member a path names).
    pub fn ensure_atomic(&mut self) -> u32 {
        if self.library.atomic == NONE {
            let sync = self.ensure_sync();
            let scope = self.new_scope(0, NONE, ScopeKind::Library, true);
            self.library.atomic = scope;
            self.lib_item(Ns::Type, DefKind::Module, "atomic", sync, scope);
        }
        self.library.atomic
    }

    /// Publishes `atomic::Ordering`, the memory orderings `Relaxed`,
    /// `Release`, `Acquire`, `AcqRel` and `SeqCst` (an enum distinct from
    /// `cmp::Ordering`), at its first demand.
    pub fn ensure_atomic_ordering(&mut self) -> u32 {
        if self.library.atomic_ordering == NONE {
            let atomic = self.ensure_atomic();
            let names = ["Relaxed", "Release", "Acquire", "AcqRel", "SeqCst"];
            let units = names.map(|name| (name, DEF_UNIT));
            self.library.atomic_ordering = self.lib_enum(atomic, "Ordering", &[], &units);
        }
        self.library.atomic_ordering
    }

    /// Publishes `atomic::AtomicU32` (PA28) at its first demand: the
    /// struct, its constructor `new` in its member scope, then what its
    /// methods' signatures name (`Ordering`, the `result` module's
    /// `Result`), then the methods in [`ATOMIC_METHODS`] order (the
    /// reference's names view). An import naming the `atomic` module
    /// itself publishes it too.
    pub fn ensure_atomic_u32(&mut self) -> u32 {
        if self.library.atomic_u32 == NONE {
            let atomic = self.ensure_atomic();
            let members = self.new_scope(0, NONE, ScopeKind::Library, true);
            let def = self.lib_item(Ns::Type, DefKind::Struct, "AtomicU32", atomic, members);
            self.library.atomic_u32 = def;
            self.new_scope(0, NONE, ScopeKind::Library, true);
            self.lib_item(Ns::Value, DefKind::Constructor, "new", members, NONE);
            self.ensure_atomic_ordering();
            self.ensure_result();
            // The methods' signatures name both enums.
            self.library.atomic_used = true;
            self.library.result_used = true;
            self.library.atomic_methods = self.defs.len() as u32;
            for name in ATOMIC_METHODS {
                self.lib_item(Ns::Value, DefKind::Function, name, members, NONE);
            }
        }
        self.library.atomic_u32
    }

    /// The [`ATOMIC_METHODS`] index of published method `def`.
    pub fn atomic_method_index(&self, def: u32) -> Option<usize> {
        let first = self.library.atomic_methods;
        (first != NONE && def >= first && def < first + ATOMIC_METHODS.len() as u32)
            .then(|| (def - first) as usize)
    }

    /// Whether published library function `def` may be called in a
    /// constant context: the slice `len` and the `ptr` functions but the
    /// volatile pair (PA28).
    pub fn library_const_fn(&self, def: u32) -> bool {
        def != NONE
            && (def == self.library.slice_len
                || self
                    .ptr_fn_index(def)
                    .is_some_and(|k| k > PTR_WRITE_VOLATILE))
    }

    /// Whether `def` is a runtime-only intrinsic (PA28): a volatile `ptr`
    /// function or an atomic method, whose call no constant evaluation
    /// may reach, even in a branch it skips.
    pub fn runtime_only_intrinsic(&self, def: u32) -> bool {
        self.ptr_fn_index(def)
            .is_some_and(|k| k <= PTR_WRITE_VOLATILE)
            || self.atomic_method_index(def).is_some()
    }

    /// Whether `def` is a PA28 intrinsic function (a `ptr` function or an
    /// atomic method).
    pub fn is_intrinsic_fn(&self, def: u32) -> bool {
        self.ptr_fn_index(def).is_some() || self.atomic_method_index(def).is_some()
    }

    /// Whether `def` is a library record's constructor function
    /// (`ManuallyDrop::new`, PA26; `AtomicU32::new`, PA28): typed as a
    /// tuple constructor, and a call where a region walk asks.
    pub fn library_new(&self, def: u32) -> bool {
        def != NONE && (def == self.library.manually_drop_new || self.atomic_new(def))
    }

    /// The tag of atomic `Ordering` variant `def` (its value definition:
    /// `Relaxed` 0 to `SeqCst` 4, [`Crate::ensure_atomic_ordering`]'s
    /// definitions follow the enum's, a value and a type each).
    pub fn atomic_ordering_tag(&self, def: u32) -> Option<u8> {
        let first = self.library.atomic_ordering;
        if first == NONE || def <= first || def > first + 10 || (def - first).is_multiple_of(2) {
            return None;
        }
        Some(((def - first - 1) / 2) as u8)
    }

    /// Whether `def` is `AtomicU32::new`, whose calls name a constructor
    /// instance as a generic item's do (PA28: the reference numbers it
    /// after the non-generic bodies, `@rg.N.i1` in a lone `main`).
    pub fn atomic_new(&self, def: u32) -> bool {
        self.library.atomic_u32 != NONE && def == self.library.atomic_u32 + 1
    }

    /// The [`PTR_FNS`] index of published function `def`.
    pub fn ptr_fn_index(&self, def: u32) -> Option<usize> {
        if def == NONE {
            return None;
        }
        self.library.ptr_fns.iter().position(|&d| d == def)
    }

    /// Publishes the `mem` module with `ManuallyDrop<T>` (its definition,
    /// `T`, then the constructor `new` in the struct's member scope: the
    /// reference's names view), all at the module's first demand (`use
    /// core::mem as m;` numbers all four).
    pub fn ensure_mem(&mut self) -> u32 {
        if self.library.mem == NONE {
            let mem = self.lib_header("mem");
            self.library.mem = mem;
            let members = self.new_scope(0, NONE, ScopeKind::Library, true);
            self.library.manually_drop =
                self.lib_item(Ns::Type, DefKind::Struct, "ManuallyDrop", mem, members);
            let generics = self.new_scope(0, NONE, ScopeKind::Library, true);
            self.lib_params(generics, &[T("T")]);
            self.library.manually_drop_new =
                self.lib_item(Ns::Value, DefKind::Constructor, "new", members, NONE);
        }
        self.library.mem
    }

    /// Publishes the core root's `option_env` builtin macro after the
    /// `option` module it constructs `Option<&'static str>` from (the
    /// reference's `use core::option_env;` numbers one definition past
    /// `use core::option::Option;`), at its first demand: a path or
    /// import naming it, or the prelude name's first invocation.
    pub fn ensure_option_env(&mut self) -> u32 {
        if self.library.option_env == NONE {
            self.ensure_option();
            let root = self.library.core_root;
            self.library.option_env =
                self.lib_item(Ns::Macro, DefKind::BuiltinMacro, "option_env", root, NONE);
        }
        self.library.option_env
    }

    /// Publishes builtin auto trait `index` of [`AUTO_TRAITS`] in its
    /// module at its first demand.
    pub fn ensure_auto(&mut self, index: usize) -> u32 {
        if self.library.autos[index] != NONE {
            return self.library.autos[index];
        }
        let scope = match index < AUTO_UNWIND_SAFE {
            true => self.ensure_lib_module(LibModule::Marker),
            false => self.ensure_panic(false),
        };
        let def = self.lib_def(DefKind::BuiltinTrait, AUTO_TRAITS[index], scope, NONE);
        self.library.autos[index] = def;
        def
    }

    /// Creates, after the resolution walk, the builtin auto traits the
    /// library rules of a published one name (`Sync` for `Send`'s shared
    /// references, `RefUnwindSafe` for `UnwindSafe`'s): unbound and
    /// omitted from the names view, as no source names them.
    pub fn ensure_auto_companions(&mut self) {
        for (has, needs) in [
            (AUTO_SEND, AUTO_SYNC),
            (AUTO_UNWIND_SAFE, AUTO_REF_UNWIND_SAFE),
        ] {
            if self.library.autos[has] == NONE || self.library.autos[needs] != NONE {
                continue;
            }
            let scope = match needs {
                AUTO_SYNC => self.library.marker,
                _ => self.library.panic,
            };
            let name = self.names.intern(AUTO_TRAITS[needs]);
            let def = self.new_def(
                Ns::Type,
                DefKind::BuiltinTrait,
                name,
                scope,
                PUBLIC,
                None,
                NONE,
            );
            if self.library.hidden == NONE {
                self.library.hidden = def;
            }
            self.library.autos[needs] = def;
        }
    }

    /// Publishes a builtin auto trait named `name` that library module
    /// scope `scope` holds, at a member lookup.
    pub fn ensure_library_member(&mut self, scope: u32, name: NameId) {
        if scope != NONE && scope == self.library.ops {
            let bytes = self.names.bytes(name);
            if let Some(i) = OP_TRAITS.iter().position(|t| t.0.as_bytes() == bytes) {
                self.ensure_op_trait(i);
            } else if let Some(i) = ASSIGN_TRAITS.iter().position(|t| t.0.as_bytes() == bytes) {
                self.ensure_assign_trait(i);
                self.library.assign_looked |= 1 << i;
            } else if matches!(bytes, b"Fn" | b"FnMut" | b"FnOnce") {
                // The callable traits, all three at once (as the prelude
                // names publish them).
                self.ensure_fn_traits();
            } else if bytes == b"Range" {
                self.ensure_range_struct();
            }
            return;
        }
        if scope != NONE && (scope == self.library.sync || scope == self.library.atomic) {
            match (scope == self.library.sync, self.names.bytes(name)) {
                (true, b"atomic") => {
                    self.ensure_atomic();
                }
                (false, b"Ordering") => {
                    self.ensure_atomic_ordering();
                }
                (false, b"AtomicU32") => {
                    self.ensure_atomic_u32();
                }
                _ => {}
            }
            return;
        }
        if scope != NONE && scope == self.library.slice {
            self.ensure_slice_member(name);
            return;
        }
        if scope != NONE && scope == self.library.cmp {
            let bytes = self.names.bytes(name);
            if let Some(&(_, item)) = CMP_ITEMS.iter().find(|c| c.0 == bytes) {
                self.demand_cmp(item);
            }
            return;
        }
        if scope == NONE || (scope != self.library.marker && scope != self.library.panic) {
            return;
        }
        let bytes = self.names.bytes(name);
        let Some(index) = AUTO_TRAITS.iter().position(|a| a.as_bytes() == bytes) else {
            return;
        };
        if (index < AUTO_UNWIND_SAFE) == (scope == self.library.marker) {
            self.ensure_auto(index);
        }
    }

    /// Loads the library module a root member name denotes, if any.
    pub fn library_module(&mut self, name: NameId) -> Option<u32> {
        let module = match self.name(name) {
            "primitive" => return self.ensure_primitive_module(),
            "ops" => LibModule::Ops,
            "marker" => LibModule::Marker,
            "clone" => LibModule::Clone,
            "option" => {
                self.ensure_option();
                return Some(self.library.option);
            }
            "result" => {
                self.ensure_result();
                return Some(self.library.result);
            }
            "cmp" => return Some(self.ensure_cmp_module(false)),
            "panic" => return Some(self.ensure_panic(false)),
            "sync" => return Some(self.ensure_sync()),
            "mem" => return Some(self.ensure_mem()),
            "iter" => return Some(self.ensure_iter()),
            "slice" => return Some(self.ensure_slice_header()),
            "ptr" => return Some(self.ensure_ptr_module()),
            _ => return None,
        };
        Some(self.ensure_lib_module(module))
    }

    /// The library module of a standard prelude name (every type
    /// namespace lookup asks: bytes, not checked text).
    pub fn prelude_module(&self, name: NameId) -> Option<LibModule> {
        match self.names.bytes(name) {
            b"Drop" => Some(LibModule::Ops),
            b"Copy" | b"Sized" | b"Send" | b"Sync" | b"Unpin" => Some(LibModule::Marker),
            b"Clone" => Some(LibModule::Clone),
            b"Option" | b"Some" | b"None" => Some(LibModule::Option),
            b"Result" | b"Ok" | b"Err" => Some(LibModule::Result),
            b"Fn" | b"FnMut" | b"FnOnce" => Some(LibModule::Function),
            b"PartialEq" | b"Eq" | b"PartialOrd" | b"Ord" => Some(LibModule::Cmp),
            b"Iterator" | b"IntoIterator" => Some(LibModule::Iter),
            _ => None,
        }
    }

    /// Loads the type-namespace definition of a standard prelude name.
    pub fn prelude_def(&mut self, name: NameId) -> Option<u32> {
        self.prelude_def_in(Ns::Type, name)
    }

    /// Loads the definition of a standard prelude name in `ns`: the
    /// prelude reexports `Option`'s and `Result`'s variants in both
    /// namespaces.
    pub fn prelude_def_in(&mut self, ns: Ns, name: NameId) -> Option<u32> {
        let module = self.prelude_module(name)?;
        if matches!(module, LibModule::Cmp | LibModule::Iter) && ns != Ns::Type {
            return None;
        }
        let scope = self.ensure_lib_module(module);
        if matches!(module, LibModule::Marker | LibModule::Cmp) && ns == Ns::Type {
            self.ensure_library_member(scope, name);
        }
        if let Some(binding) = self.binding(scope, ns, name) {
            return Some(binding.def);
        }
        let owner = match module {
            LibModule::Option => self.library.option_enum,
            LibModule::Result => self.library.result_enum,
            _ => return None,
        };
        let members = self.defs[owner as usize].members;
        self.binding(members, ns, name).map(|b| b.def)
    }

    /// Binds an extern prelude name (`extern crate self as NAME`).
    #[allow(dead_code)]
    pub fn bind_extern_prelude(&mut self, name: NameId, def: u32) {
        let scope = self.ensure_extern_prelude();
        self.bind(Binding {
            scope,
            name,
            def,
            access: PUBLIC,
            import: NONE,
            ns: Ns::Type,
            origin: Origin::Direct,
            ambiguous: false,
            member: false,
        });
    }
}
