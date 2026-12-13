//! Syntax node records that state their base and kinds in safe code.
//!
//! A syntax node record belongs to one family (`Expr`, `Stmt` or `Decl` in
//! the compiler). It embeds a base first, and so on down to the family's
//! root, whose first member is the node's [`KindTag`]. A record states with
//! [`AstNode`] its base, a projection to it, and the tags at which a record
//! is one ([`AstMatch`], [`AstExact`]); the record is then a
//! [`DerivedNode`] of its base, so `Node::downcast`, `Node::cast`,
//! `Node::upcast` and `DraftNode::publish_derived` take it.
//!
//! Records of one kind can be told apart by members of a record they all
//! extend (the literal records by flags of `LiteralExpr`, the selection
//! records by `SelectionExpr`'s form): that record is a *variant base*. It
//! states the members it is told apart by ([`AstNode::VARIANTS`],
//! [`AstNode::atom`]) and which value of them is which variant
//! ([`Variants::case`]), and the record of each variant ([`VariantSlot`]).
//!
//! None of what a record states is trusted where it is stated:
//!
//! - A tag joins a match only with a compile-time proof from the family's
//!   [`FamilySlot`] impls that the record allocated for it is the matching
//!   record, or declares it as its base; a variant joins one only with a
//!   proof from the base's [`VariantSlot`] impls that its record is the
//!   matching record. Coherence gives each tag, and each variant of a base,
//!   one record. An exact set is a tag whose record is the record itself,
//!   or a path from a tag's record up through variants to it
//!   ([`ExactPath`]), and covers every variant base the record extends.
//! - The layout is checked on each record. A draft is published as a node
//!   only after the chain of projections from the record down to its kind
//!   tag is checked to stay at the record's address, so every base in the
//!   chain sits at offset zero of the record that declares it, and after
//!   its tag, and the variant of each variant base it extends, are checked
//!   against its exact set. A variant base's members are read only through
//!   its projection, at the places it states inside itself; at publication
//!   their values must fall in exactly one of its cases.
//!
//! A published record is lent by shared reference only. Through a shared
//! reference safe code changes memory only inside a cell, and a cell that
//! hands out a reference to its contents with the cell's own lifetime (a
//! leaked `RefCell` borrow, a set `OnceCell`, a leaked lock guard) keeps
//! them unchanged from then on; a tag holds no cell. So the chain, the tag
//! and the members checked at publication are the ones every later test
//! reads, and a later test of one case alone is decided by them. A
//! projection is user code and may lend a member at its place on one call
//! and off it on another: a member it does not lend at its place leaves its
//! case unknown, and an unknown case is neither held nor excluded, so no
//! call hides from publication a case that a later test finds.
//!
//! For a record whose projections are member accesses, as every compiler
//! record writes them, the checks are constants and fold away: a kind test
//! is the load and compare written by hand (`base.floating &&
//! !base.imaginary` for the case that names those two flags).

use super::CppDefault;
use super::derived::{FamilySlot, KindTag, tag_set_contains};
use super::initialized_fields::write_uninit_field_at;
use super::node::{Child, DerivedNode};
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ptr;

/// Invariant carrier: a match proven for one family or record type is never
/// accepted as another's (for a record with a lifetime, as the same record
/// at another lifetime).
type Invariant<T> = PhantomData<fn(T) -> T>;

/// A syntax node record that embeds [`AstNode::Base`] first.
///
/// For a family's root (`Expr`, `Stmt`, `Decl`) the base is the root's
/// [`KindTag`]; for any other record it is the record it extends. A record
/// whose base is another record is a [`DerivedNode`] of it.
///
/// Implementing this is safe: nothing here is relied on before it is checked
/// (see the module text). A wrong statement makes publication panic and
/// kind tests fail; it cannot make a node read as a record it is not.
pub trait AstNode: Sized {
    /// [`Root`] for a family's root, [`Extends`] for a record that extends
    /// another (and so is a [`DerivedNode`] of it).
    type Level: AstLevel;

    /// The member at offset zero: the record this one extends, or the root's
    /// kind tag.
    type Base: AstBase;

    /// The base member. A record is published only when this returns the
    /// member at the record's own address.
    fn base(&self) -> &Self::Base;

    /// The tags at which a record that embeds `Self::Base` is (or embeds
    /// first) a `Self`, or the one variant of `Self::Base` at which it is:
    /// the kind test of a downcast from the base.
    const MATCH: AstMatch<FamilyOf<Self>, Self> = AstMatch::NONE;

    /// The tags at which a record is exactly a `Self`: the test publication
    /// makes before a draft of `Self` becomes a node.
    const EXACT: AstExact<FamilyOf<Self>, Self> = AstExact::NONE;

    /// For a variant base: the members it tells its records apart by, and
    /// the cases of their values.
    const VARIANTS: Option<Variants> = None;

    /// For a variant base: member `index` of [`Self::VARIANTS`], which is
    /// read only when this returns the member at the place stated there.
    #[inline(always)]
    fn atom(&self, index: usize) -> Option<AtomRef<'_>> {
        let _ = index;
        None
    }
}

/// The family whose kind tag heads `T`.
pub type FamilyOf<T> = <<T as AstNode>::Base as AstBase>::Family;

mod sealed {
    /// Implemented here only: for a kind tag, and for every [`super::AstNode`].
    pub trait BaseSealed {}
    /// Implemented here only: for [`super::Root`] and [`super::Extends`].
    pub trait LevelSealed {}
}

/// Where a record stands in its family: [`Root`] or [`Extends`]. The level
/// decides only whether the record is a [`DerivedNode`]; a record that
/// states the wrong one is not a node the leaf can test or recover, and is
/// no less checked.
pub trait AstLevel: sealed::LevelSealed {}

/// The level of a family's root record, whose base is the family's
/// [`KindTag`].
pub enum Root {}

/// The level of a record that extends another record: a [`DerivedNode`] of
/// its base.
pub enum Extends {}

impl sealed::LevelSealed for Root {}
impl AstLevel for Root {}
impl sealed::LevelSealed for Extends {}
impl AstLevel for Extends {}

/// A member a variant base or a tagged head is told apart by, as its
/// projection lends it ([`AstNode::atom`], [`TaggedHead::arm_atom`]).
///
/// [`TaggedHead::arm_atom`]: super::node::TaggedHead::arm_atom
pub enum AtomRef<'a> {
    Flag(&'a bool),
    Byte(&'a u8),
    Word(&'a u32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Width {
    Flag,
    Byte,
    Word,
}

impl Width {
    pub(crate) const fn size(self) -> usize {
        match self {
            Width::Flag | Width::Byte => 1,
            Width::Word => 4,
        }
    }
}

#[derive(Clone, Copy)]
enum Test {
    Equals(u32),
    Above(u32),
}

/// One member a variant base tells its records apart by, or a tagged head
/// its arms: where it is in the base or head, and the test that makes it a
/// set bit of a case.
#[derive(Clone, Copy)]
pub struct Atom {
    pub(crate) at: usize,
    pub(crate) width: Width,
    test: Test,
}

impl Atom {
    /// A `bool` member at offset `at`, set when true.
    pub const fn flag(at: usize) -> Self {
        Self {
            at,
            width: Width::Flag,
            test: Test::Equals(1),
        }
    }

    /// A `u8` member at offset `at`, set when it equals `value`.
    pub const fn byte_equals(at: usize, value: u8) -> Self {
        Self {
            at,
            width: Width::Byte,
            test: Test::Equals(value as u32),
        }
    }

    /// A `u8` member at offset `at`, set when it exceeds `limit`.
    pub const fn byte_above(at: usize, limit: u8) -> Self {
        Self {
            at,
            width: Width::Byte,
            test: Test::Above(limit as u32),
        }
    }

    /// A `u32` member at offset `at`, set when it exceeds `limit`.
    pub const fn word_above(at: usize, limit: u32) -> Self {
        Self {
            at,
            width: Width::Word,
            test: Test::Above(limit),
        }
    }

    #[inline(always)]
    pub(crate) const fn holds(self, value: u32) -> bool {
        match self.test {
            Test::Equals(expected) => value == expected,
            Test::Above(limit) => value > limit,
        }
    }
}

/// The most members a variant base tells its records apart by.
pub const MAX_ATOMS: usize = 4;
/// The most cases a variant base states.
pub const MAX_CASES: usize = 8;
/// The most variant bases a record extends.
const MAX_LEVELS: usize = 4;
const NO_VARIANT: u8 = u8::MAX;

/// One case of a variant base ([`Variants::case`]).
#[derive(Clone, Copy)]
pub struct Case {
    variant: u8,
    mask: u8,
    value: u8,
}

const NO_CASE: Case = Case {
    variant: NO_VARIANT,
    mask: 0,
    value: 0,
};

/// A variant base's members ([`Atom`], bit `i` for the `i`th) and its cases:
/// variant `v` is the record whose members' bits under `mask` are `value`.
/// Cases may overlap; a record is published only when its members fall in
/// exactly one case, so a test of one case reads only the members its mask
/// names (the C++ test of a flag).
#[derive(Clone, Copy)]
pub struct Variants {
    atoms: [Atom; MAX_ATOMS],
    atom_count: usize,
    cases: [Case; MAX_CASES],
    case_count: usize,
}

impl Variants {
    pub const NONE: Self = Self {
        atoms: [Atom::flag(0); MAX_ATOMS],
        atom_count: 0,
        cases: [NO_CASE; MAX_CASES],
        case_count: 0,
    };

    /// Adjoin the next member, bit `1 << n` for the `n`th.
    pub const fn atom(mut self, atom: Atom) -> Self {
        assert!(self.atom_count < MAX_ATOMS, "too many variant members");
        self.atoms[self.atom_count] = atom;
        self.atom_count += 1;
        self
    }

    /// Adjoin variant `variant` (`0..32`): the members' bits under `mask`
    /// are `value`.
    pub const fn case(mut self, variant: u8, mask: u8, value: u8) -> Self {
        assert!(variant < 32, "a variant is < 32");
        assert!(self.case_count < MAX_CASES, "too many variant cases");
        assert!(mask != 0, "a case tests a member");
        assert!(
            (mask as u32) < 1u32 << self.atom_count,
            "a case tests stated members"
        );
        assert!(value & !mask == 0, "a case's value lies under its mask");
        assert!(!self.declares(variant), "a variant has one case");
        self.cases[self.case_count] = Case {
            variant,
            mask,
            value,
        };
        self.case_count += 1;
        self
    }

    const fn declares(self, variant: u8) -> bool {
        let mut index = 0;
        while index < self.case_count {
            if self.cases[index].variant == variant {
                return true;
            }
            index += 1;
        }
        false
    }

    const fn case_of(self, variant: u8) -> Case {
        let mut index = 0;
        while index < self.case_count {
            if self.cases[index].variant == variant {
                return self.cases[index];
            }
            index += 1;
        }
        panic!("the variant base states no case for this variant")
    }

    const fn inside(self, size: usize) -> bool {
        let mut index = 0;
        while index < self.atom_count {
            let atom = self.atoms[index];
            if atom.at > size || atom.width.size() > size - atom.at {
                return false;
            }
            index += 1;
        }
        true
    }
}

/// Maps variant `V` of the variant base `Self` to its record: the record
/// that extends `Self` directly, or `Self` itself for its own plain variant.
/// Coherence gives each `(Self, V)` at most one record.
pub trait VariantSlot<const V: u8> {
    type Record: Sized;
}

/// `B`'s variants; none for a record that is no variant base.
const fn variants_of<B: AstNode>() -> Variants {
    let variants = match B::VARIANTS {
        Some(variants) => variants,
        None => Variants::NONE,
    };
    assert!(
        variants.inside(size_of::<B>()),
        "a variant member lies inside its base"
    );
    variants
}

/// Member `index` of variant base `b`, tested; `None` when the projection
/// leaves the member's stated place.
#[inline(always)]
fn read_atom<B: AstNode>(b: &B, index: usize) -> Option<bool> {
    let atom = const { variants_of::<B>() }.atoms[index];
    let place = ptr::from_ref(b).cast::<u8>().wrapping_add(atom.at);
    match b.atom(index) {
        Some(AtomRef::Flag(member)) if atom.width == Width::Flag && ptr::addr_eq(member, place) => {
            Some(atom.holds(*member as u32))
        }
        Some(AtomRef::Byte(member)) if atom.width == Width::Byte && ptr::addr_eq(member, place) => {
            Some(atom.holds(*member as u32))
        }
        Some(AtomRef::Word(member)) if atom.width == Width::Word && ptr::addr_eq(member, place) => {
            Some(atom.holds(*member))
        }
        _ => None,
    }
}

/// Whether bit `index` of variant base `b`'s members agrees with `case`;
/// `None` when the projection leaves the member's stated place.
#[inline(always)]
fn atom_agrees<B: AstNode>(b: &B, case: Case, index: usize) -> Option<bool> {
    if case.mask & (1 << index) == 0 {
        return Some(true);
    }
    read_atom(b, index).map(|bit| bit == (case.value & (1 << index) != 0))
}

/// Whether variant base `b`'s members fall in `case`, reading only the
/// members under its mask, in their order, up to the first that disagrees;
/// `None` when a member read leaves its stated place first. An unknown case
/// neither holds nor is excluded: the projection is user code and may lend a
/// member at its place on one call and off it on another, so a member it
/// did not lend must not count as one that disagrees.
#[inline(always)]
fn case_holds<B: AstNode>(b: &B, case: Case) -> Option<bool> {
    const {
        assert!(MAX_ATOMS == 4);
    }
    match atom_agrees(b, case, 0) {
        Some(true) => {}
        unknown_or_out => return unknown_or_out,
    }
    match atom_agrees(b, case, 1) {
        Some(true) => {}
        unknown_or_out => return unknown_or_out,
    }
    match atom_agrees(b, case, 2) {
        Some(true) => {}
        unknown_or_out => return unknown_or_out,
    }
    atom_agrees(b, case, 3)
}

/// Whether variant base `b`'s members are known to fall in `case`.
#[inline(always)]
fn in_case<B: AstNode>(b: &B, case: Case) -> bool {
    case_holds(b, case) == Some(true)
}

/// Whether variant base `b`'s members are known to fall in no case but
/// `variant`'s among its `index`th.
#[inline(always)]
fn outside_case<B: AstNode>(b: &B, variant: u8, index: usize) -> bool {
    let variants = const { variants_of::<B>() };
    if index >= variants.case_count || variants.cases[index].variant == variant {
        return true;
    }
    case_holds(b, variants.cases[index]) == Some(false)
}

/// Whether variant base `b`'s members fall in `case`, one of its own, and
/// in no other of its cases.
#[inline(always)]
fn exactly_case<B: AstNode>(b: &B, case: Case) -> bool {
    const {
        assert!(MAX_ATOMS == 4 && MAX_CASES == 8);
    }
    let variant = case.variant;
    in_case(b, case)
        && outside_case(b, variant, 0)
        && outside_case(b, variant, 1)
        && outside_case(b, variant, 2)
        && outside_case(b, variant, 3)
        && outside_case(b, variant, 4)
        && outside_case(b, variant, 5)
        && outside_case(b, variant, 6)
        && outside_case(b, variant, 7)
}

/// A base of a syntax node record: a family root's [`KindTag`], or another
/// [`AstNode`] record. Sealed: no other type heads a record.
pub trait AstBase: sealed::BaseSealed + Sized {
    /// The family whose kind tag heads the base.
    type Family;

    /// How many variant bases the base is or extends.
    const VARIANT_BASES: u32;

    /// The kind tag at the base's own address, reached through the declared
    /// projections; `None` when one of them leaves that address.
    fn head_tag(&self) -> Option<&KindTag<Self::Family>>;

    /// Whether the base is a variant base whose members fall in `case`, one
    /// of its own.
    fn in_variant(&self, case: Case) -> bool;

    /// Whether the variant base the base is or extends with `depth` variant
    /// bases below it, reached through the declared projections, has its
    /// members in `case`, one of its own, and in no other of its cases.
    fn variant_is(&self, depth: u32, case: Case) -> bool;
}

impl<F> sealed::BaseSealed for KindTag<F> {}

impl<F> AstBase for KindTag<F> {
    type Family = F;

    const VARIANT_BASES: u32 = 0;

    #[inline(always)]
    fn head_tag(&self) -> Option<&KindTag<F>> {
        Some(self)
    }

    #[inline(always)]
    fn in_variant(&self, _case: Case) -> bool {
        false
    }

    #[inline(always)]
    fn variant_is(&self, _depth: u32, _case: Case) -> bool {
        false
    }
}

impl<T: AstNode> sealed::BaseSealed for T {}

impl<T: AstNode> AstBase for T {
    type Family = FamilyOf<T>;

    const VARIANT_BASES: u32 = T::VARIANTS.is_some() as u32 + <T::Base as AstBase>::VARIANT_BASES;

    #[inline(always)]
    fn head_tag(&self) -> Option<&KindTag<FamilyOf<T>>> {
        let base = self.base();
        if ptr::addr_eq(base, self) {
            base.head_tag()
        } else {
            None
        }
    }

    #[inline(always)]
    fn in_variant(&self, case: Case) -> bool {
        if const { T::VARIANTS.is_some() } {
            in_case(self, case)
        } else {
            false
        }
    }

    #[inline(always)]
    fn variant_is(&self, depth: u32, case: Case) -> bool {
        if const { T::VARIANTS.is_some() } && depth == const { <T::Base as AstBase>::VARIANT_BASES }
        {
            return exactly_case(self, case);
        }
        let base = self.base();
        ptr::addr_eq(base, self) && base.variant_is(depth, case)
    }
}

/// The tags (`0..128`) of family `F` at which a record that embeds
/// `D::Base` is a `D`, each adjoined with a compile-time proof that the
/// record allocated for it is a `D` or declares a `D` as its base; or the
/// one variant of `D::Base` whose record is `D`.
///
/// Invariant in `F` and `D`.
///
/// A tag whose record is another type is refused:
/// ```compile_fail,E0271
/// use urc_memory::ast_node::AstMatch;
/// use urc_memory::derived::FamilySlot;
/// struct Fam;
/// struct A;
/// struct B;
/// impl FamilySlot<1> for Fam { type Record = A; }
/// const M: AstMatch<Fam, B> = AstMatch::NONE.kind::<1>();
/// ```
/// So is a record whose base is another type:
/// ```compile_fail,E0271
/// use urc_memory::ast_node::{AstMatch, AstNode};
/// use urc_memory::derived::{FamilySlot, KindTag};
/// struct Fam;
/// #[repr(C)] struct Root { kind: KindTag<Fam> }
/// #[repr(C)] struct Other { kind: KindTag<Fam> }
/// #[repr(C)] struct Rec { base_: Other }
/// impl AstNode for Root {
///     type Level = urc_memory::ast_node::Root;
///     type Base = KindTag<Fam>;
///     fn base(&self) -> &KindTag<Fam> { &self.kind }
/// }
/// impl AstNode for Other {
///     type Level = urc_memory::ast_node::Root;
///     type Base = KindTag<Fam>;
///     fn base(&self) -> &KindTag<Fam> { &self.kind }
/// }
/// impl AstNode for Rec {
///     type Level = urc_memory::ast_node::Extends;
///     type Base = Other;
///     fn base(&self) -> &Other { &self.base_ }
/// }
/// impl FamilySlot<1> for Fam { type Record = Rec; }
/// const M: AstMatch<Fam, Root> = AstMatch::NONE.kind_with_base::<1>();
/// ```
/// And a match for a record at one lifetime is not one at another:
/// ```compile_fail
/// use urc_memory::ast_node::AstMatch;
/// struct Fam;
/// struct Rec<'a>(&'a u8);
/// fn widen<'a>(m: AstMatch<Fam, Rec<'static>>) -> AstMatch<Fam, Rec<'a>> { m }
/// ```
pub struct AstMatch<F, D> {
    kinds: u128,
    case: Case,
    _family: Invariant<(F, D)>,
}

impl<F, D> Clone for AstMatch<F, D> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<F, D> Copy for AstMatch<F, D> {}

impl<F, D> AstMatch<F, D> {
    pub const NONE: Self = Self {
        kinds: 0,
        case: NO_CASE,
        _family: PhantomData,
    };

    const fn with_kind(self, tag: u8) -> Self {
        assert!(tag < 128, "FamilySlot tag must be < 128");
        assert!(
            self.case.variant == NO_VARIANT,
            "a match is tags or one variant"
        );
        Self {
            kinds: self.kinds | 1u128 << tag,
            case: NO_CASE,
            _family: PhantomData,
        }
    }

    /// Adjoin `TAG`, whose record is a `D`.
    #[inline(always)]
    pub const fn kind<const TAG: u8>(self) -> Self
    where
        F: FamilySlot<TAG, Record = D>,
    {
        self.with_kind(TAG)
    }

    /// Adjoin `TAG`, whose record declares a `D` as its base.
    #[inline(always)]
    pub const fn kind_with_base<const TAG: u8>(self) -> Self
    where
        F: FamilySlot<TAG>,
        <F as FamilySlot<TAG>>::Record: AstNode<Base = D>,
    {
        self.with_kind(TAG)
    }

    /// Match variant `V` of `D`'s base, whose record is `D`.
    #[inline(always)]
    pub const fn variant<const V: u8>(self) -> Self
    where
        D: AstNode,
        D::Base: AstNode + VariantSlot<V, Record = D>,
    {
        assert!(
            self.kinds == 0 && self.case.variant == NO_VARIANT,
            "a match is tags or one variant"
        );
        let variants = variants_of::<D::Base>();
        assert!(
            variants.declares(V),
            "the variant base states a case for the variant"
        );
        Self {
            kinds: 0,
            case: variants.case_of(V),
            _family: PhantomData,
        }
    }

    /// Whether a record tagged `tag` is a `D` by its tag alone.
    #[inline(always)]
    pub const fn contains(self, tag: KindTag<F>) -> bool {
        tag_set_contains(self.kinds, tag.raw())
    }

    /// The tag of a match that is one tag.
    const fn one_kind(self) -> Option<u8> {
        one_tag(self.kinds)
    }

    /// The tags of a match that is two tags.
    const fn two_kinds(self) -> Option<(u8, u8)> {
        two_tags(self.kinds)
    }
}

/// The tag of a set that is one tag.
const fn one_tag(kinds: u128) -> Option<u8> {
    if kinds.count_ones() == 1 {
        Some(kinds.trailing_zeros() as u8)
    } else {
        None
    }
}

/// The tags of a set that is two tags.
const fn two_tags(kinds: u128) -> Option<(u8, u8)> {
    if kinds.count_ones() == 2 {
        Some((
            kinds.trailing_zeros() as u8,
            (127 - kinds.leading_zeros()) as u8,
        ))
    } else {
        None
    }
}

/// When a record is exactly a `T`: at tags (`0..128`) of family `F` whose
/// record is `T` ([`AstExact::kind`]), or at one tag and one variant of each
/// variant base on a path from the tag's record up to `T`
/// ([`ExactPath`]). Each is adjoined with a compile-time proof.
///
/// Invariant in `F` and `T`.
///
/// ```compile_fail,E0271
/// use urc_memory::ast_node::AstExact;
/// use urc_memory::derived::FamilySlot;
/// struct Fam;
/// struct A;
/// struct B;
/// impl FamilySlot<1> for Fam { type Record = A; }
/// const E: AstExact<Fam, B> = AstExact::NONE.kind::<1>();
/// ```
pub struct AstExact<F, T> {
    kinds: u128,
    levels: [Case; MAX_LEVELS],
    level_count: u32,
    _family: Invariant<(F, T)>,
}

impl<F, T> Clone for AstExact<F, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<F, T> Copy for AstExact<F, T> {}

impl<F, T> AstExact<F, T> {
    pub const NONE: Self = Self {
        kinds: 0,
        levels: [NO_CASE; MAX_LEVELS],
        level_count: 0,
        _family: PhantomData,
    };

    /// Adjoin `TAG`, whose record is `T`.
    #[inline(always)]
    pub const fn kind<const TAG: u8>(self) -> Self
    where
        F: FamilySlot<TAG, Record = T>,
    {
        assert!(TAG < 128, "FamilySlot tag must be < 128");
        assert!(self.level_count == 0, "an exact set is tags or one path");
        Self {
            kinds: self.kinds | 1u128 << TAG,
            levels: self.levels,
            level_count: 0,
            _family: PhantomData,
        }
    }
}

/// A path from a tag's record `X0` (`FamilySlot<TAG>`) up through the
/// variant bases it and the records above it are: at each step the record
/// of one variant of the variant base `X` reached so far, which extends `X`.
/// It ends at a record that is no variant base ([`ExactPath::exact`]) or
/// at a variant base's own plain variant ([`ExactPath::plain`]), and must
/// cover every variant base on the way: a tag whose record extends a
/// variant base is refused.
///
/// Invariant in `F` and `X`.
pub struct ExactPath<F, X> {
    kind: u8,
    levels: [Case; MAX_LEVELS],
    level_count: u32,
    _family: Invariant<(F, X)>,
}

impl<F, X> ExactPath<F, X> {
    /// Start at `TAG`, whose record is `X`.
    #[inline(always)]
    pub const fn tag<const TAG: u8>() -> Self
    where
        F: FamilySlot<TAG, Record = X>,
    {
        assert!(TAG < 128, "FamilySlot tag must be < 128");
        Self {
            kind: TAG,
            levels: [NO_CASE; MAX_LEVELS],
            level_count: 0,
            _family: PhantomData,
        }
    }

    const fn step(mut self, variant: u8) -> ([Case; MAX_LEVELS], u32)
    where
        X: AstNode,
    {
        let variants = variants_of::<X>();
        assert!(
            variants.declares(variant),
            "the variant base states a case for the variant"
        );
        let depth = <X::Base as AstBase>::VARIANT_BASES;
        assert!(
            depth == self.level_count,
            "a path covers every variant base below it"
        );
        assert!((depth as usize) < MAX_LEVELS, "too many variant bases");
        self.levels[depth as usize] = variants.case_of(variant);
        (self.levels, depth + 1)
    }

    /// Step to the record of `X`'s variant `V`, which extends `X`.
    #[inline(always)]
    pub const fn variant<const V: u8>(self) -> ExactPath<F, <X as VariantSlot<V>>::Record>
    where
        X: AstNode + VariantSlot<V>,
        <X as VariantSlot<V>>::Record: AstNode<Base = X>,
    {
        let kind = self.kind;
        let (levels, level_count) = self.step(V);
        ExactPath {
            kind,
            levels,
            level_count,
            _family: PhantomData,
        }
    }

    /// End at `X` itself, a variant base, as its variant `V`.
    #[inline(always)]
    pub const fn plain<const V: u8>(self) -> AstExact<F, X>
    where
        X: AstNode + VariantSlot<V, Record = X>,
    {
        let kind = self.kind;
        let (levels, level_count) = self.step(V);
        AstExact {
            kinds: 1u128 << kind,
            levels,
            level_count,
            _family: PhantomData,
        }
    }

    /// End at `X`, which is no variant base.
    #[inline(always)]
    pub const fn exact(self) -> AstExact<F, X>
    where
        X: AstNode,
    {
        assert!(
            X::VARIANTS.is_none(),
            "a variant base ends at its plain variant"
        );
        assert!(
            self.level_count == <X as AstBase>::VARIANT_BASES,
            "a path covers every variant base below it"
        );
        AstExact {
            kinds: 1u128 << self.kind,
            levels: self.levels,
            level_count: self.level_count,
            _family: PhantomData,
        }
    }
}

/// What a record states about its tags, for the tests below: an
/// [`AstNode`]'s, or a [`WithChild`]'s. `Chain` is the record whose chain
/// is tested: the record itself, or a [`WithChild`]'s base.
trait Claims: Sized {
    type Family;
    type Base: AstBase<Family = Self::Family>;
    type Chain: AstBase<Family = Self::Family>;
    const MATCH: AstMatch<Self::Family, Self>;
    const EXACT: AstExact<Self::Family, Self>;
}

impl<T: AstNode> Claims for T {
    type Family = FamilyOf<T>;
    type Base = T::Base;
    type Chain = T;
    const MATCH: AstMatch<FamilyOf<T>, T> = T::MATCH;
    const EXACT: AstExact<FamilyOf<T>, T> = T::EXACT;
}

impl<B: AstNode, C> Claims for WithChild<B, C>
where
    Self: WithChildKinds<FamilyOf<B>>,
{
    type Family = FamilyOf<B>;
    type Base = B;
    type Chain = B;
    const MATCH: AstMatch<FamilyOf<B>, Self> = <Self as WithChildKinds<FamilyOf<B>>>::MATCH;
    const EXACT: AstExact<FamilyOf<B>, Self> = <Self as WithChildKinds<FamilyOf<B>>>::EXACT;
}

/// `T`'s match test on `base`, written so that a record's test is the one
/// straight-line compare a hand-written test has: the shape of the constant
/// set is chosen at compile time (a test that branches on the set first
/// optimizes differently in its callers).
#[inline(always)]
fn match_test<T: Claims>(base: &T::Base) -> bool {
    if const { T::MATCH.case.variant != NO_VARIANT } {
        return base.in_variant(const { T::MATCH.case });
    }
    let Some(tag) = base.head_tag() else {
        return false;
    };
    let kind = tag.raw();
    if const { T::MATCH.one_kind().is_some() } {
        kind == const {
            match T::MATCH.one_kind() {
                Some(kind) => kind,
                None => 0,
            }
        }
    } else if const { T::MATCH.two_kinds().is_some() } {
        let (first, second) = const {
            match T::MATCH.two_kinds() {
                Some(kinds) => kinds,
                None => (0, 0),
            }
        };
        kind == first || kind == second
    } else {
        tag_set_contains(const { T::MATCH.kinds }, kind)
    }
}

/// Whether `record`'s variant base with `depth` variant bases below it is
/// in the case `T`'s exact set names for it.
#[inline(always)]
fn level_holds<T: Claims>(record: &T::Chain, depth: u32) -> bool {
    if depth >= const { T::EXACT.level_count } {
        return true;
    }
    record.variant_is(depth, const { T::EXACT.levels }[depth as usize])
}

/// `T`'s exact test on the chain `record` heads (`T` itself, or its base
/// for a [`WithChild`]).
#[inline(always)]
fn exact_test<T: Claims>(record: &T::Chain) -> bool {
    const {
        assert!(MAX_LEVELS == 4);
        assert!(
            T::EXACT.level_count == <T::Chain as AstBase>::VARIANT_BASES,
            "an exact set covers every variant base the record is or extends"
        );
    }
    let Some(tag) = record.head_tag() else {
        return false;
    };
    // Shaped as `match_test`, so that publication's exact test of a record
    // whose exact tags are its match tags is the compare its match made.
    let kind = tag.raw();
    let tagged = if const { one_tag(T::EXACT.kinds).is_some() } {
        kind == const {
            match one_tag(T::EXACT.kinds) {
                Some(kind) => kind,
                None => 0,
            }
        }
    } else if const { two_tags(T::EXACT.kinds).is_some() } {
        let (first, second) = const {
            match two_tags(T::EXACT.kinds) {
                Some(kinds) => kinds,
                None => (0, 0),
            }
        };
        kind == first || kind == second
    } else {
        tag_set_contains(const { T::EXACT.kinds }, kind)
    };
    tagged
        && level_holds::<T>(record, 0)
        && level_holds::<T>(record, 1)
        && level_holds::<T>(record, 2)
        && level_holds::<T>(record, 3)
}

/// Whether a bare family root is under one of its own exact tags, read at
/// its own address ([`DraftNode::publish_bare`](super::node::DraftNode::publish_bare)).
#[inline(always)]
pub(crate) fn bare_exact<T: AstNode<Level = Root>>(root: &T) -> bool {
    exact_test::<T>(root)
}

// SAFETY: DerivedNode's contract for a record whose layout is checked on
// each record (`LAYOUT_STATED` is false):
// 1. A linked `T` has its `T::Base` at offset zero: `DraftNode::publish_derived`
//    publishes a draft only after `base_at_zero` (`T::base` returns the
//    member at the record's address) and `matches` on that base, which
//    reaches the kind tag through `head_tag`, so every base below sits at
//    offset zero too; and every other linked `T` is a node published as a
//    record that embeds `T` in that checked chain (2.). After publication
//    the chain cannot change (module text).
// 2. `matches` holds only for a tag in `T::MATCH`, read at the base's own
//    address, or for the one variant of `T::Base` in it, read through the
//    base's projection at its stated places. Each tag was adjoined with a
//    proof that the record allocated for it is a `T` or declares `T` as its
//    base, the variant with a proof that its record is `T`. A record is
//    published only when its tag is in its `EXACT` and, for each variant
//    base its chain holds (`exact_test` asserts the exact set names them
//    all), the base's members fall in exactly the case its `EXACT` names,
//    whose record (`VariantSlot`) is the next record of its chain. A member
//    the projection lends off its stated place leaves its case unknown,
//    which neither holds nor excludes the case (`case_holds`), so a member
//    lent at its place on one call and off it on another cannot hide a case
//    from publication that a later test finds. One record per tag and per
//    variant of a base, and members that do not change after publication,
//    give: a matching base heads a record that is, or embeds first, a `T`.
// 3. `matches` reads nothing but the base.
unsafe impl<T> DerivedNode for T
where
    T: AstNode<Level = Extends>,
{
    type Base = T::Base;

    const LAYOUT_STATED: bool = false;

    #[inline(always)]
    fn matches(base: &T::Base) -> bool {
        match_test::<T>(base)
    }

    #[inline(always)]
    fn exact_matches(&self) -> bool {
        exact_test::<T>(self)
    }

    #[inline(always)]
    fn base_at_zero(&self) -> bool {
        ptr::addr_eq(self.base(), self)
    }
}

/// A record that is its base and one child and nothing else (`ParenExpr` is
/// `WithChild<Expr, Expr>`): its layout is a fact of the type, so the leaf
/// builds one from the two parts
/// ([`alloc_derived_with_child`](super::arena_h::DiscardArena::alloc_derived_with_child),
/// [`copy_node_with_child`](super::arena_h::DiscardArena::copy_node_with_child)).
/// The tags at which it is one are stated with [`WithChildKinds`].
#[repr(C)]
pub struct WithChild<B, C> {
    pub base_: B,
    pub inner: Child<C>,
}

/// The tags at which a [`WithChild`] record is one. The family is the
/// trait's parameter so that a crate can state this for its own family.
pub trait WithChildKinds<F>: Sized {
    /// As [`AstNode::MATCH`].
    const MATCH: AstMatch<F, Self>;
    /// As [`AstNode::EXACT`]; such a record's base extends no variant base.
    const EXACT: AstExact<F, Self>;
}

// C++ default-initialization leaves a pointer member indeterminate.
impl<B: CppDefault, C> CppDefault for WithChild<B, C> {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::<Self>::uninit();
        // `base_` is the first member of a `#[repr(C)]` record: offset zero.
        write_uninit_field_at::<Self, B, 0>(
            &mut storage,
            |record: &Self| &record.base_,
            B::cpp_default(),
        );
        storage
    }
}

// SAFETY: DerivedNode's contract for a record whose layout is stated:
// 1. `WithChild<B, C>` is `#[repr(C)]` with `base_: B` first, at offset zero,
//    and its only other member is the `Child<C>`.
// 2. `matches` holds only for a tag in the record's `MATCH`, read through
//    `B`'s checked chain at the base's own address. Each tag was adjoined
//    with a proof that the record allocated for it is this record (or
//    declares it as its base), and a record is published only under a tag
//    of its `EXACT` (`exact_matches`, which proves it is that tag's own;
//    `exact_test` asserts `B` extends no variant base).
// 3. `matches` reads nothing but the base.
unsafe impl<B, C> DerivedNode for WithChild<B, C>
where
    B: AstNode,
    Self: WithChildKinds<FamilyOf<B>>,
{
    type Base = B;

    #[inline(always)]
    fn matches(base: &B) -> bool {
        match_test::<Self>(base)
    }

    #[inline(always)]
    fn exact_matches(&self) -> bool {
        exact_test::<Self>(&self.base_)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena_h::{Arena, DiscardArena};
    use crate::node::{DraftVal, Node};
    use crate::zeroed::Zeroed;
    use std::cell::Cell;

    #[derive(PartialEq, Eq)]
    struct Fam;

    const BARE: u8 = 0;
    const PLAIN: u8 = 1;
    const PAIR_A: u8 = 2;
    const PAIR_B: u8 = 3;
    const OUTER: u8 = 4;
    const INNER: u8 = 5;
    const LIAR: u8 = 6;
    const STRAY: u8 = 7;

    #[repr(C)]
    struct Root {
        kind: KindTag<Fam>,
        location: u32,
    }
    impl Zeroed for Root {
        const ZEROED: Self = Self {
            kind: KindTag::from_raw(0),
            location: 0,
        };
    }
    impl AstNode for Root {
        type Level = super::Root;
        type Base = KindTag<Fam>;
        fn base(&self) -> &KindTag<Fam> {
            &self.kind
        }
        const EXACT: AstExact<Fam, Self> = AstExact::NONE.kind::<BARE>();
    }

    /// One record for one tag.
    #[repr(C)]
    struct Plain {
        base_: Root,
        value: u64,
    }
    /// One record for two tags.
    #[repr(C)]
    struct Pair {
        base_: Root,
        value: u32,
    }
    /// An intermediate base: exact for `OUTER`, the base of `INNER`'s record.
    #[repr(C)]
    struct Outer {
        base_: Root,
        value: u32,
    }
    #[repr(C)]
    struct Inner {
        base_: Outer,
        extra: u64,
    }
    /// States a base that is not its first member.
    #[repr(C)]
    struct Liar {
        value: u64,
        base_: Root,
    }
    /// States a base outside the record.
    #[repr(C)]
    struct Stray {
        base_: Root,
    }
    static STRAY_BASE: Root = Root {
        kind: KindTag::from_raw(STRAY),
        location: 0,
    };

    macro_rules! zeroed {
        ($($record:ident { $($field:ident: $value:expr),* })*) => {$(
            impl Zeroed for $record {
                const ZEROED: Self = Self { $($field: $value),* };
            }
        )*};
    }
    zeroed! {
        Plain { base_: Root::ZEROED, value: 0 }
        Pair { base_: Root::ZEROED, value: 0 }
        Outer { base_: Root::ZEROED, value: 0 }
        Inner { base_: Outer::ZEROED, extra: 0 }
        Liar { value: 0, base_: Root::ZEROED }
        Stray { base_: Root::ZEROED }
    }

    impl FamilySlot<BARE> for Fam {
        type Record = Root;
    }
    impl FamilySlot<PLAIN> for Fam {
        type Record = Plain;
    }
    impl FamilySlot<PAIR_A> for Fam {
        type Record = Pair;
    }
    impl FamilySlot<PAIR_B> for Fam {
        type Record = Pair;
    }
    impl FamilySlot<OUTER> for Fam {
        type Record = Outer;
    }
    impl FamilySlot<INNER> for Fam {
        type Record = Inner;
    }
    impl FamilySlot<LIAR> for Fam {
        type Record = Liar;
    }
    impl FamilySlot<STRAY> for Fam {
        type Record = Stray;
    }

    impl AstNode for Plain {
        type Level = Extends;
        type Base = Root;
        fn base(&self) -> &Root {
            &self.base_
        }
        const MATCH: AstMatch<Fam, Self> = AstMatch::NONE.kind::<PLAIN>();
        const EXACT: AstExact<Fam, Self> = AstExact::NONE.kind::<PLAIN>();
    }
    impl AstNode for Pair {
        type Level = Extends;
        type Base = Root;
        fn base(&self) -> &Root {
            &self.base_
        }
        const MATCH: AstMatch<Fam, Self> = AstMatch::NONE.kind::<PAIR_A>().kind::<PAIR_B>();
        const EXACT: AstExact<Fam, Self> = AstExact::NONE.kind::<PAIR_A>().kind::<PAIR_B>();
    }
    impl AstNode for Outer {
        type Level = Extends;
        type Base = Root;
        fn base(&self) -> &Root {
            &self.base_
        }
        const MATCH: AstMatch<Fam, Self> = AstMatch::NONE.kind::<OUTER>().kind_with_base::<INNER>();
        const EXACT: AstExact<Fam, Self> = AstExact::NONE.kind::<OUTER>();
    }
    impl AstNode for Inner {
        type Level = Extends;
        type Base = Outer;
        fn base(&self) -> &Outer {
            &self.base_
        }
        const MATCH: AstMatch<Fam, Self> = AstMatch::NONE.kind::<INNER>();
        const EXACT: AstExact<Fam, Self> = AstExact::NONE.kind::<INNER>();
    }
    impl AstNode for Liar {
        type Level = Extends;
        type Base = Root;
        fn base(&self) -> &Root {
            &self.base_
        }
        const MATCH: AstMatch<Fam, Self> = AstMatch::NONE.kind::<LIAR>();
        const EXACT: AstExact<Fam, Self> = AstExact::NONE.kind::<LIAR>();
    }
    impl AstNode for Stray {
        type Level = Extends;
        type Base = Root;
        fn base(&self) -> &Root {
            &STRAY_BASE
        }
        const MATCH: AstMatch<Fam, Self> = AstMatch::NONE.kind::<STRAY>();
        const EXACT: AstExact<Fam, Self> = AstExact::NONE.kind::<STRAY>();
    }

    fn root_kind(root: &mut DraftVal<'_, Root>, kind: u8) {
        root.set(|r| &r.kind, KindTag::from_raw(kind));
    }

    #[test]
    fn records_publish_downcast_and_upcast() {
        let mut backing = Arena::new();
        let mut arena = DiscardArena::from_mut(&mut backing);

        let mut d = arena.alloc_zeroed::<Plain>().unwrap();
        d.set(|r| &r.value, 7);
        root_kind(d.sub_mut(|r| &r.base_), PLAIN);
        let plain = d.publish_derived();
        let pairs = [(PAIR_A, 1), (PAIR_B, 2)].map(|(kind, value)| {
            let mut d = arena.alloc_zeroed::<Pair>().unwrap();
            d.set(|r| &r.value, value);
            root_kind(d.sub_mut(|r| &r.base_), kind);
            d.publish_derived()
        });
        let mut d = arena.alloc_zeroed::<Outer>().unwrap();
        d.set(|r| &r.value, 3);
        root_kind(d.sub_mut(|r| &r.base_), OUTER);
        let outer = d.publish_derived();
        let mut d = arena.alloc_zeroed::<Inner>().unwrap();
        d.set(|r| &r.extra, 4);
        let base = d.sub_mut(|r| &r.base_);
        base.set(|r| &r.value, 5);
        root_kind(base.sub_mut(|r| &r.base_), INNER);
        let inner = d.publish_derived();

        let roots: [Node<'_, Root>; 5] = [
            plain.upcast(),
            pairs[0].upcast(),
            pairs[1].upcast(),
            outer.upcast(),
            inner.upcast().upcast(),
        ];
        assert_eq!(roots[0].downcast::<Plain>().map(|n| n.value), Some(7));
        assert!(roots[0].downcast::<Pair>().is_none());
        assert_eq!(roots[1].downcast::<Pair>().map(|n| n.value), Some(1));
        assert_eq!(roots[2].downcast::<Pair>().map(|n| n.value), Some(2));
        assert!(roots[2].downcast::<Outer>().is_none());
        assert_eq!(roots[3].downcast::<Outer>().map(|n| n.value), Some(3));
        assert!(roots[3].cast::<Outer>().downcast::<Inner>().is_none());
        let as_outer = roots[4].cast::<Outer>();
        assert_eq!(as_outer.value, 5);
        assert_eq!(as_outer.downcast::<Inner>().map(|n| n.extra), Some(4));
        assert!(roots[4].downcast::<Plain>().is_none());
    }

    #[test]
    #[should_panic(expected = "syntax node cast to a record of another kind")]
    fn publication_refuses_a_tag_of_a_larger_record() {
        let mut backing = Arena::new();
        let mut arena = DiscardArena::from_mut(&mut backing);
        // `INNER` matches `Outer` but is not one of its exact tags.
        let mut d = arena.alloc_zeroed::<Outer>().unwrap();
        root_kind(d.sub_mut(|r| &r.base_), INNER);
        let _ = d.publish_derived();
    }

    #[test]
    #[should_panic(expected = "syntax node cast to a record of another kind")]
    fn publication_refuses_another_records_tag() {
        let mut backing = Arena::new();
        let mut arena = DiscardArena::from_mut(&mut backing);
        let mut d = arena.alloc_zeroed::<Pair>().unwrap();
        root_kind(d.sub_mut(|r| &r.base_), PLAIN);
        let _ = d.publish_derived();
    }

    #[test]
    #[should_panic(expected = "syntax node cast to a record of another kind")]
    fn publication_refuses_a_base_past_offset_zero() {
        let mut backing = Arena::new();
        let mut arena = DiscardArena::from_mut(&mut backing);
        let mut d = arena.alloc_zeroed::<Liar>().unwrap();
        root_kind(d.sub_mut(|r| &r.base_), LIAR);
        let _ = d.publish_derived();
    }

    #[test]
    #[should_panic(expected = "syntax node cast to a record of another kind")]
    fn publication_refuses_a_base_outside_the_record() {
        let mut backing = Arena::new();
        let mut arena = DiscardArena::from_mut(&mut backing);
        let mut d = arena.alloc_zeroed::<Stray>().unwrap();
        root_kind(d.sub_mut(|r| &r.base_), STRAY);
        let _ = d.publish_derived();
    }

    #[test]
    fn kind_tests_read_only_the_record_itself() {
        // A base reached by plain reference reads its own tag; a record
        // whose projection leaves it matches nothing.
        let liar = Liar {
            value: 0,
            base_: Root {
                kind: KindTag::from_raw(LIAR),
                location: 0,
            },
        };
        assert!(!liar.exact_matches());
        assert!(!liar.base_at_zero());
        let stray = Stray {
            base_: Root {
                kind: KindTag::from_raw(STRAY),
                location: 0,
            },
        };
        assert!(!stray.exact_matches());
        let inner = Inner {
            base_: Outer {
                base_: Root {
                    kind: KindTag::from_raw(INNER),
                    location: 0,
                },
                value: 0,
            },
            extra: 0,
        };
        assert!(inner.exact_matches());
        assert!(Inner::matches(&inner.base_));
        assert!(Outer::matches(&inner.base_.base_));
        assert!(!inner.base_.exact_matches());
    }

    const VAR: u8 = 8;
    const WRAP: u8 = 9;
    const VARIANT_PLAIN: u8 = 0;
    const VARIANT_A: u8 = 1;
    const VARIANT_B: u8 = 2;
    const FLAG_A: u8 = 1 << 0;
    const FLAG_B: u8 = 1 << 1;

    /// A variant base: flags `a` and `b` tell its records apart. With
    /// `shift` set its projection lends `a` for `b`, off `b`'s place.
    #[repr(C)]
    struct Var {
        base_: Root,
        a: bool,
        b: bool,
        shift: bool,
    }
    #[repr(C)]
    struct VarA {
        base_: Var,
        extra: u32,
    }
    #[repr(C)]
    struct VarB {
        base_: Var,
        extra: u64,
    }
    zeroed! {
        Var { base_: Root::ZEROED, a: false, b: false, shift: false }
        VarA { base_: Var::ZEROED, extra: 0 }
        VarB { base_: Var::ZEROED, extra: 0 }
    }
    impl FamilySlot<VAR> for Fam {
        type Record = Var;
    }
    impl VariantSlot<VARIANT_PLAIN> for Var {
        type Record = Var;
    }
    impl VariantSlot<VARIANT_A> for Var {
        type Record = VarA;
    }
    impl VariantSlot<VARIANT_B> for Var {
        type Record = VarB;
    }
    impl AstNode for Var {
        type Level = Extends;
        type Base = Root;
        fn base(&self) -> &Root {
            &self.base_
        }
        const MATCH: AstMatch<Fam, Self> = AstMatch::NONE.kind::<VAR>();
        const EXACT: AstExact<Fam, Self> = ExactPath::tag::<VAR>().plain::<VARIANT_PLAIN>();
        const VARIANTS: Option<Variants> = Some(
            Variants::NONE
                .atom(Atom::flag(std::mem::offset_of!(Var, a)))
                .atom(Atom::flag(std::mem::offset_of!(Var, b)))
                .case(VARIANT_PLAIN, FLAG_A | FLAG_B, 0)
                .case(VARIANT_A, FLAG_A, FLAG_A)
                .case(VARIANT_B, FLAG_B, FLAG_B),
        );
        fn atom(&self, index: usize) -> Option<AtomRef<'_>> {
            match index {
                0 => Some(AtomRef::Flag(&self.a)),
                1 => Some(AtomRef::Flag(if self.shift || LAPSE.with(Cell::get) {
                    &self.a
                } else {
                    &self.b
                })),
                _ => None,
            }
        }
    }
    impl AstNode for VarA {
        type Level = Extends;
        type Base = Var;
        fn base(&self) -> &Var {
            &self.base_
        }
        const MATCH: AstMatch<Fam, Self> = AstMatch::NONE.variant::<VARIANT_A>();
        const EXACT: AstExact<Fam, Self> = ExactPath::tag::<VAR>().variant::<VARIANT_A>().exact();
    }
    impl AstNode for VarB {
        type Level = Extends;
        type Base = Var;
        fn base(&self) -> &Var {
            &self.base_
        }
        const MATCH: AstMatch<Fam, Self> = AstMatch::NONE.variant::<VARIANT_B>();
        const EXACT: AstExact<Fam, Self> = ExactPath::tag::<VAR>().variant::<VARIANT_B>().exact();
    }

    thread_local! {
        /// While set, `Var`'s projection lends `a` for `b`, whatever `shift`
        /// says: a projection that leaves a member's place on some calls only.
        static LAPSE: Cell<bool> = const { Cell::new(false) };
    }

    /// Sets [`LAPSE`] until dropped.
    struct Lapse;
    impl Lapse {
        fn begin() -> Self {
            LAPSE.with(|l| l.set(true));
            Lapse
        }
    }
    impl Drop for Lapse {
        fn drop(&mut self) {
            LAPSE.with(|l| l.set(false));
        }
    }

    fn set_var(base: &mut DraftVal<'_, Var>, a: bool, b: bool) {
        base.set(|r| &r.a, a);
        base.set(|r| &r.b, b);
        root_kind(base.sub_mut(|r| &r.base_), VAR);
    }

    #[test]
    fn variant_records_publish_and_downcast_by_their_members() {
        let mut backing = Arena::new();
        let mut arena = DiscardArena::from_mut(&mut backing);
        let mut d = arena.alloc_zeroed::<Var>().unwrap();
        set_var(&mut d, false, false);
        let plain = d.publish_derived();
        let mut d = arena.alloc_zeroed::<VarA>().unwrap();
        set_var(d.sub_mut(|r| &r.base_), true, false);
        d.set(|r| &r.extra, 11);
        let a = d.publish_derived();
        let mut d = arena.alloc_zeroed::<VarB>().unwrap();
        set_var(d.sub_mut(|r| &r.base_), false, true);
        d.set(|r| &r.extra, 12);
        let b = d.publish_derived();

        let roots: [Node<'_, Root>; 3] = [plain.upcast(), a.upcast().upcast(), b.upcast().upcast()];
        let vars = roots.map(|root| root.downcast::<Var>().unwrap());
        assert!(vars[0].downcast::<VarA>().is_none());
        assert!(vars[0].downcast::<VarB>().is_none());
        assert_eq!(vars[1].downcast::<VarA>().map(|n| n.extra), Some(11));
        assert!(vars[1].downcast::<VarB>().is_none());
        assert_eq!(vars[2].downcast::<VarB>().map(|n| n.extra), Some(12));
        assert!(vars[2].downcast::<VarA>().is_none());
    }

    #[test]
    #[should_panic(expected = "syntax node cast to a record of another kind")]
    fn publication_refuses_members_of_another_variant() {
        let mut backing = Arena::new();
        let mut arena = DiscardArena::from_mut(&mut backing);
        let mut d = arena.alloc_zeroed::<VarA>().unwrap();
        set_var(d.sub_mut(|r| &r.base_), false, true);
        let _ = d.publish_derived();
    }

    #[test]
    #[should_panic(expected = "syntax node cast to a record of another kind")]
    fn publication_refuses_members_in_two_cases() {
        // `a` and `b` both set fall in A's case and in B's: no record.
        let mut backing = Arena::new();
        let mut arena = DiscardArena::from_mut(&mut backing);
        let mut d = arena.alloc_zeroed::<VarA>().unwrap();
        set_var(d.sub_mut(|r| &r.base_), true, true);
        let _ = d.publish_derived();
    }

    #[test]
    #[should_panic(expected = "syntax node cast to a record of another kind")]
    fn publication_refuses_a_member_lent_off_its_place() {
        let mut backing = Arena::new();
        let mut arena = DiscardArena::from_mut(&mut backing);
        let mut d = arena.alloc_zeroed::<Var>().unwrap();
        set_var(&mut d, false, false);
        d.set(|r| &r.shift, true);
        let _ = d.publish_derived();
    }

    #[test]
    fn a_member_lent_off_its_place_hides_no_case() {
        // `a` and `b` both set fall in A's case and in B's. With `b` lent off
        // its place while A is published, B's case is unknown, not excluded:
        // A is refused, so B's test, reading `b` at its place later, never
        // finds a `VarA` it would take for a `VarB`.
        let mut backing = Arena::new();
        let mut arena = DiscardArena::from_mut(&mut backing);
        let mut d = arena.alloc_zeroed::<VarA>().unwrap();
        set_var(d.sub_mut(|r| &r.base_), true, true);
        let refused = {
            let _lapse = Lapse::begin();
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = d.publish_derived();
            }))
        };
        assert!(refused.is_err());
        let var = Var {
            base_: Root {
                kind: KindTag::from_raw(VAR),
                location: 0,
            },
            a: true,
            b: true,
            shift: false,
        };
        assert!(VarB::matches(&var));
        let _lapse = Lapse::begin();
        assert!(!VarB::matches(&var));
        assert!(!var.exact_matches());
    }

    #[test]
    fn variant_tests_read_members_at_their_places_only() {
        let mut var = Var {
            base_: Root {
                kind: KindTag::from_raw(VAR),
                location: 0,
            },
            a: false,
            b: true,
            shift: false,
        };
        assert!(VarB::matches(&var));
        assert!(!var.exact_matches());
        var.b = false;
        assert!(var.exact_matches());
        var.shift = true;
        // `b` read off its place: no case holds, so neither does A's test
        // through `a`'s own place nor the plain case.
        assert!(!var.exact_matches());
        assert!(!VarB::matches(&var));
    }

    type Wrap = WithChild<Root, Root>;
    impl FamilySlot<WRAP> for Fam {
        type Record = Wrap;
    }
    impl WithChildKinds<Fam> for Wrap {
        const MATCH: AstMatch<Fam, Self> = AstMatch::NONE.kind::<WRAP>();
        const EXACT: AstExact<Fam, Self> = AstExact::NONE.kind::<WRAP>();
    }

    #[test]
    fn with_child_records_allocate_publish_and_downcast() {
        let mut backing = Arena::new();
        let mut arena = DiscardArena::from_mut(&mut backing);
        let mut d = arena.alloc_zeroed::<Plain>().unwrap();
        root_kind(d.sub_mut(|r| &r.base_), PLAIN);
        d.sub_mut(|r| &r.base_).set(|r| &r.location, 21);
        let child: Node<'_, Root> = d.publish_derived().upcast();
        let mut d = arena
            .alloc_derived_with_child::<Wrap, _>(|w| &w.inner, child)
            .unwrap();
        root_kind(d.sub_mut(|w| &w.base_), WRAP);
        let wrap: Node<'_, Root> = d.publish_derived().upcast();
        let wrap = wrap.downcast::<Wrap>().unwrap();
        assert_eq!(wrap.inner.get().location, 21);
        assert!(child.downcast::<Wrap>().is_none());
    }

    #[test]
    fn with_child_records_reserve_before_their_child() {
        // The C++ makes the record, then its child: the reservation comes
        // first in the arena, and one never completed stays abandoned.
        let mut backing = Arena::new();
        let mut arena = DiscardArena::from_mut(&mut backing);
        {
            let _abandoned = arena.reserve_derived_with_child::<Wrap, Root>().unwrap();
        }
        let reserved = arena.reserve_derived_with_child::<Wrap, Root>().unwrap();
        let mut d = arena.alloc_zeroed::<Plain>().unwrap();
        root_kind(d.sub_mut(|r| &r.base_), PLAIN);
        d.sub_mut(|r| &r.base_).set(|r| &r.location, 34);
        let child: Node<'_, Root> = d.publish_derived().upcast();
        let mut d = reserved.complete(|w| &w.inner, child);
        root_kind(d.sub_mut(|w| &w.base_), WRAP);
        let wrap = d.publish_derived();
        assert!(wrap.as_ptr().cast::<u8>() < child.as_ptr().cast::<u8>());
        assert_eq!(wrap.inner.get().location, 34);
    }
}
