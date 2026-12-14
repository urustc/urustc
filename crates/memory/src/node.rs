//! Handles to the nodes of a syntax tree, and the members that link them.
//!
//! A C++ node is allocated as its full record (`BinaryExpr`) and handed
//! around as a pointer to its base (`Expr`); code tests the base's kind and
//! `static_cast`s back. A Rust `&Expr` cannot stand in for that pointer: it
//! covers the base's bytes only, so a pointer derived from it may not read
//! the rest of the record. [`Node`] is the pointer itself, with the
//! provenance of the whole allocated record and a lifetime, so that a
//! kind-tested downcast from it is defined and safe code can neither keep it
//! past the tree nor make one up.
//!
//! # Linked nodes
//!
//! The invariant every type here carries, registered as "linked nodes". A
//! *linked node* is a record R of a syntax tree for which all of this holds:
//!
//! 1. R was allocated as the record type its kind names: for every
//!    `D: DerivedNode` whose `matches` accepts R's base, R is a `D` or embeds
//!    a `D` first. (A bare base record that merely carries a kind, as the
//!    analyzer's stack-local probe expressions do, is not a linked node.)
//! 2. R stays allocated, in place and initialised as far as safe code can
//!    read it, and no byte of R outside a `Cell`, a `Link` or a `Slot` is
//!    written, for as long as safe code can reach it.
//! 3. Every [`Child`], [`OptChild`] and node-reading `Link` in R holds what
//!    its type says: a linked node (or null where the type allows null), kept
//!    by a pointer whose provenance covers that node's whole record.
//! 4. Every raw pointer member of R, and the union arm that its kind or tag
//!    selects, is as its maker wrote it; it is null where the C++ tests it,
//!    and otherwise points to a linked node, to an identifier of the unit's
//!    table, or into the arena that holds the node (an array there holds
//!    what this clause says of its elements), for as long as the node is
//!    reachable; a token spelling's text points to the token's bytes, which
//!    outlive the tree. The same holds for the records R reaches through a
//!    list member (a `ListLink`'s elements, an `OptChildList`'s nodes).
//!
//! The parser, the syntax cloner and the analyzer's node builders make linked
//! nodes; they are unsafe code and promise the four points when they store
//! a link or mint a handle. Each says so at its contract: the parser's node
//! construction at `ParserState::make` and `make_kind`, the cloner at
//! `SyntaxCloner`, the analyzer's builders at `Analyzer::implicit_node`, and
//! the stack-local views at the zeroed `Initializer` (which has no raw member
//! or union) and at the two zeroed `Name` views handed to `RenderName`
//! (`AstDumper::decltype_qualified_name`, `Analyzer::declared_name`'s label),
//! whose components are a linked name's. Safe code cannot break them:
//! it has no way to write a plain member of a node (a handle lends `&T` only),
//! no way to store into a `Child` or `OptChild` (they have no safe
//! constructor but the null `OptChild`, are not `Copy` and have no setter;
//! a draft copy, [`DraftCopy`], duplicates one only from a record that
//! outlives the copy, inside this crate), and no way to obtain a handle
//! except from a link of a node it already holds.
//!
//! Clause 4 covers a record reached from a [`Node`], a `ListLink` or an
//! `OptChildList`, none of which safe code can make up. It does not cover a
//! record passed by plain reference: safe code can build one with any raw
//! member, so a function that reads a raw member or a union arm of such a
//! parameter is `unsafe fn`, and its caller states where the record came from.
use super::CppDefault;
use super::ast_node::{Atom, AtomRef, Width};
use super::derived::family_sealed;
pub use super::derived::{ExactTagMatch, FamilySlot, KindTag, PrefixOf, TagMatch};
use super::zeroed::Zeroed;
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ops::Deref;
use std::ptr::NonNull;

/// A node record that embeds its base first and is recovered from the base
/// by a kind test (the C++ `static_cast` after a test of `kind`).
///
/// # Safety
/// When `LAYOUT_STATED` holds (the default), `Self` is `#[repr(C)]` with a
/// `Self::Base` as its first member, at offset zero. When it does not (a
/// record that states its layout in safe code, [`AstNode`](super::ast_node::AstNode)),
/// every `Self` that heads a linked node has its `Self::Base` at offset zero,
/// and a `Self` record whose [`base_at_zero`](Self::base_at_zero) holds has
/// a `Self::Base` there. For the base of a linked node, `matches` holds only
/// when that node was allocated as a `Self` or as a record that embeds a
/// `Self` first. It reads nothing but the base.
///
/// A `Self` whose layout is stated, with a [`Child`] member right after the
/// base (at the base's size rounded up to the child's alignment) and no room
/// for another sized member (`size_of::<Self>()` is that offset plus the
/// child's size), has no member but the base and that child, none
/// zero-sized either: the leaf builds such a record from those two parts
/// alone
/// ([`alloc_derived_with_child`](super::arena_h::DiscardArena::alloc_derived_with_child),
/// [`copy_node_with_child`](super::arena_h::DiscardArena::copy_node_with_child)).
pub unsafe trait DerivedNode: Sized {
    type Base;

    /// Whether the layout is a fact of the type. A record whose layout is
    /// checked on each record (`false`) is not built from parts by the leaf.
    const LAYOUT_STATED: bool = true;

    fn matches(base: &Self::Base) -> bool;

    /// Whether this record has its `Self::Base` at offset zero: checked
    /// before a draft's base is read for publication. Always true for a
    /// record whose layout is stated.
    #[inline(always)]
    fn base_at_zero(&self) -> bool {
        true
    }

    /// True when an allocation of `Self` (not a larger subtype embedding
    /// `Self` first) is valid for this record's tag/flags. Only intermediate
    /// bases (e.g. `SimpleDecl`, `TemplateDecl`, `LiteralExpr`, `BitIntLiteralExpr`,
    /// `SelectionExpr`) override this to reject tags belonging to larger subtypes.
    #[inline(always)]
    fn exact_matches(&self) -> bool {
        true
    }
}

/// A linked node, viewed as the `T` that heads its record, for `'a`.
///
/// The pointer is the one the node's maker stored: it may read the whole
/// allocated record, not only the `T`. `'a` is a time during which the node
/// is a linked node; a handle read from a link takes the lifetime of the
/// borrow it was read through, so it cannot outlive the handle or reference
/// that led to it.
///
/// It is one pointer wide and `Option<Node<T>>` is too (None is null), so a
/// handle or an optional handle passes in a register as the C++ pointer does.
#[repr(transparent)]
pub struct Node<'a, T> {
    ptr: NonNull<T>,
    _tree: PhantomData<&'a T>,
}

impl<T> Clone for Node<'_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Node<'_, T> {}

impl<T> PartialEq for Node<'_, T> {
    /// Identity, as C++ compares node pointers.
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.ptr == other.ptr
    }
}
impl<T> Eq for Node<'_, T> {}

impl<T> std::fmt::Debug for Node<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Node({:p})", self.ptr)
    }
}

impl<'a, T> Node<'a, T> {
    /// A handle to the node `ptr` addresses.
    ///
    /// # Safety
    /// `ptr` is nonnull and addresses the `T` that heads a linked node (see
    /// the module text), with provenance over the node's whole record, and
    /// the node stays a linked node for `'a`. In particular the pointer is
    /// not derived from a reference to a base of the record, the record is
    /// not a bare base carrying a larger record's kind, nothing writes a
    /// plain member of it during `'a`, and its raw pointer members and
    /// selected union arm hold what clause 4 says.
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *const T) -> Self {
        Self {
            // SAFETY: from_ptr's contract: the caller passes a nonnull pointer
            // to a linked node.
            ptr: unsafe { NonNull::new_unchecked(ptr.cast_mut()) },
            _tree: PhantomData,
        }
    }

    /// A handle to the node `ptr` addresses, or None for null: the form for a
    /// pointer the C++ tests.
    ///
    /// # Safety
    /// `ptr` is null or meets the conditions of [`Node::from_ptr`].
    #[inline(always)]
    pub const unsafe fn from_nullable(ptr: *const T) -> Option<Self> {
        match NonNull::new(ptr.cast_mut()) {
            Some(ptr) => Some(Self {
                ptr,
                _tree: PhantomData,
            }),
            None => None,
        }
    }

    /// The node's identity, as the C++ pointer: for an address key, a raw
    /// callee, or a store into a link (which is unsafe at the link).
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut T {
        self.ptr.as_ptr()
    }

    /// The node's `T` for the whole of `'a`. Field access through the handle
    /// itself (`node.kind`) borrows the handle variable instead, which is
    /// enough inside one function; use this when a child read from the node
    /// must outlive that variable.
    #[inline(always)]
    pub const fn get(self) -> &'a T {
        // SAFETY: the type's invariant: a live T, unchanged outside its
        // cells for 'a.
        unsafe { self.ptr.as_ref() }
    }

    /// Whether the node is a `D` (the C++ kind test alone).
    #[inline(always)]
    pub fn is<D: DerivedNode<Base = T>>(self) -> bool {
        D::matches(self.get())
    }

    /// The node as the derived record `D`, when its base says it is one (the
    /// C++ kind test and `static_cast`).
    #[inline(always)]
    pub fn downcast<D: DerivedNode<Base = T>>(self) -> Option<Node<'a, D>> {
        if D::matches(self.get()) {
            // SAFETY: the type's invariant and DerivedNode's contract: this
            // is a linked node whose base matches, so its record is (or
            // embeds first) a D, and the pointer may read all of it.
            Some(Node {
                ptr: self.ptr.cast::<D>(),
                _tree: PhantomData,
            })
        } else {
            None
        }
    }

    /// The node as the derived record `D`, which it is known to be: the form
    /// for an arm of a `match` on the kind, or after an `if` on it, where the
    /// test repeats the one just made on the same member and folds away.
    /// Panics on another kind (in C++ the cast would be undefined).
    #[inline(always)]
    pub fn cast<D: DerivedNode<Base = T>>(self) -> Node<'a, D> {
        match self.downcast::<D>() {
            Some(node) => node,
            None => wrong_kind(),
        }
    }

    /// The node as the derived record `D`, untested: for a hot function in
    /// which the C++ casts on a fact the kind test would only repeat.
    ///
    /// # Safety
    /// `D::matches` holds for this node, so the record it names is a `D`.
    #[inline(always)]
    pub unsafe fn downcast_unchecked<D: DerivedNode<Base = T>>(self) -> Node<'a, D> {
        debug_assert!(D::matches(self.get()), "downcast to another node kind");
        Node {
            ptr: self.ptr.cast::<D>(),
            _tree: PhantomData,
        }
    }
}

#[cold]
#[inline(never)]
fn wrong_kind() -> ! {
    panic!("syntax node cast to a record of another kind")
}

impl<'a, D: DerivedNode> Node<'a, D> {
    /// The node as its base (the C++ implicit conversion). The pointer keeps
    /// its provenance, so the base handle downcasts again.
    #[inline(always)]
    pub const fn upcast(self) -> Node<'a, D::Base> {
        Node {
            ptr: self.ptr.cast::<D::Base>(),
            _tree: PhantomData,
        }
    }
}

impl<T> Deref for Node<'_, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        // SAFETY: the type's invariant: a live T, unchanged outside its
        // cells for 'a, which outlives this borrow.
        unsafe { self.ptr.as_ref() }
    }
}

/// A node's pointer member to a child that is always there: the C++ code
/// dereferences it without a test.
///
/// The member keeps the pointer's size and layout. It is set when the node
/// is built and never afterwards, so it is a plain pointer, not a `Cell`: a
/// record of such members stays `Freeze`. It is not `Copy`: a copy outside
/// the tree would outlive it.
#[repr(transparent)]
pub struct Child<T>(*mut T);

impl<T> Child<T> {
    /// A link to `target`.
    ///
    /// # Safety
    /// By the time safe code can read the record this link is placed in, and
    /// for as long as it can, `target` is a nonnull linked node (see the
    /// module text) with provenance over its whole record. Until then the
    /// link may hold anything, null included.
    #[inline(always)]
    pub const unsafe fn new(target: *const T) -> Self {
        Self(target.cast_mut())
    }

    /// The child.
    #[inline(always)]
    pub fn get(&self) -> Node<'_, T> {
        debug_assert!(!self.0.is_null(), "required child link is null");
        // SAFETY: new's contract: a nonnull linked node for as long as the
        // holder can be read, which covers this borrow of the holder.
        unsafe { Node::from_ptr(self.0) }
    }

    /// The child's identity, as the C++ pointer.
    #[inline(always)]
    pub const fn ptr(&self) -> *mut T {
        self.0
    }
}

/// A node's pointer member to a child that may be absent: the C++ code tests
/// it, or reads it only where another member says it is there.
///
/// As [`Child`], but null is a value: `get` returns an `Option`, which costs
/// nothing until it is tested, and a zeroed record holds a null link.
#[repr(transparent)]
pub struct OptChild<T>(*mut T);

impl<T> OptChild<T> {
    /// A null link.
    #[inline(always)]
    pub const fn null() -> Self {
        Self(std::ptr::null_mut())
    }

    /// A link to `target`.
    ///
    /// # Safety
    /// By the time safe code can read the record this link is placed in, and
    /// for as long as it can, `target` is null or a linked node (see the
    /// module text) with provenance over its whole record.
    #[inline(always)]
    pub const unsafe fn new(target: *const T) -> Self {
        Self(target.cast_mut())
    }

    /// The child, or None for a null link.
    #[inline(always)]
    pub fn get(&self) -> Option<Node<'_, T>> {
        // SAFETY: new's contract: null or a linked node for as long as the
        // holder can be read, which covers this borrow of the holder.
        unsafe { Node::from_nullable(self.0) }
    }

    /// The child's identity (null for a null link), as the C++ pointer.
    #[inline(always)]
    pub const fn ptr(&self) -> *mut T {
        self.0
    }

    #[inline(always)]
    pub const fn is_null(&self) -> bool {
        self.0.is_null()
    }
}

impl<T> Zeroed for OptChild<T> {
    const ZEROED: Self = Self::null();
}

// C++ default-initialization leaves a pointer member indeterminate.
impl<T> CppDefault for Child<T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl<T> CppDefault for OptChild<T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl<T> CppDefault for Option<Node<'_, T>> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(size_of::<Node<'static, u8>>() == size_of::<*mut u8>());
const _: () = assert!(size_of::<Option<Node<'static, u8>>>() == size_of::<*mut u8>());
const _: () = assert!(size_of::<Child<u8>>() == size_of::<*mut u8>());
const _: () = assert!(size_of::<OptChild<u8>>() == size_of::<*mut u8>());

// Added by lane syntax-forms: a node under construction.
/// A node record under construction: storage its maker has just allocated
/// and filled with a whole, initialised `T`, which nothing else addresses
/// until construction ends. It derefs mutably, so the maker reads and writes
/// the record's members as plain fields; [`Fresh::cast`] or
/// [`Fresh::into_ptr`] ends construction and hands back the pointer that a
/// link then stores (an unsafe store, whose contract makes the record a
/// linked node: the handle promises nothing about the record's kind or
/// links).
///
/// The syntax cloner makes one by copying a linked node
/// (`SyntaxCloner::copy`): the copy is initialised as far as safe code can
/// read it, because the source is. A record the parser allocates is not (C++
/// default-initialisation leaves members indeterminate), so the parser keeps
/// raw pointers to the nodes it builds.
///
/// One pointer wide; not `Copy` or `Clone`, so the handle is the only way in.
#[repr(transparent)]
pub struct Fresh<'f, T> {
    ptr: NonNull<T>,
    _owner: PhantomData<&'f mut T>,
}

impl<'f, T> Fresh<'f, T> {
    /// A handle to the record under construction at `ptr`.
    ///
    /// # Safety
    /// `ptr` addresses a `T` that is initialised as far as safe code can read
    /// it, in storage that stays allocated and in place for `'f`. Until the
    /// handle is ended or dropped, nothing reads or writes the record except
    /// through this handle and the pointers it hands out, and no reference to
    /// it from elsewhere is live.
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut T) -> Self {
        Self {
            // SAFETY: the caller supplies the nonnull address of an initialized,
            // exclusively reachable T in stable storage for the lifetime 'f.
            ptr: unsafe { NonNull::new_unchecked(ptr) },
            _owner: PhantomData,
        }
    }

    /// The record's address while construction goes on: for an identity (a
    /// key, a comparison) or for a raw access in place, which is unsafe with
    /// its own contract and must not overlap a use of the handle.
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut T {
        self.ptr.as_ptr()
    }

    /// Ends construction: the record's pointer, for the link that will hold
    /// it.
    #[inline(always)]
    pub const fn into_ptr(self) -> *mut T {
        self.ptr.as_ptr()
    }

    /// Ends construction: the record's pointer as another record type (the
    /// C++ implicit conversion to a base at a return or a store).
    #[inline(always)]
    pub const fn cast<U>(self) -> *mut U {
        self.ptr.as_ptr().cast::<U>()
    }
}

impl<T> Deref for Fresh<'_, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        // SAFETY: the type's invariant (from_ptr): an initialised T that
        // only this handle reaches, allocated for 'f, which outlives self.
        unsafe { self.ptr.as_ref() }
    }
}

impl<T> std::ops::DerefMut for Fresh<'_, T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: as deref; the handle is borrowed exclusively, and nothing
        // else reaches the record while it is under construction.
        unsafe { self.ptr.as_mut() }
    }
}

const _: () = assert!(size_of::<Fresh<'static, u8>>() == size_of::<*mut u8>());

/// The kind and location members of a syntax record that heads with them,
/// as the record's crate declares them: for a family's root, the byte
/// offsets of its own members (`offset_of!`); a [`DerivedNode`] declares its
/// base's. Implementing this is safe: [`NodeHead`] checks the offsets lie
/// inside the record, aligned and disjoint, and nothing in this crate
/// relies on more.
pub trait HeadMembers: CppDefault {
    type Kind: Copy;
    const KIND: usize;
    const LOCATION: usize;
}

impl<D: DerivedNode + CppDefault> HeadMembers for D
where
    D::Base: HeadMembers,
{
    type Kind = <D::Base as HeadMembers>::Kind;
    const KIND: usize = <D::Base as HeadMembers>::KIND;
    const LOCATION: usize = <D::Base as HeadMembers>::LOCATION;
}

mod head_sealed {
    /// Implemented only by the blanket impl of [`super::NodeHead`].
    pub trait Sealed {}
}

/// A syntax record's kind and location members ([`HeadMembers`]), at
/// offsets checked at compile time to lie inside every `Self`, aligned for
/// `Self::Kind` and `u32` (in a `Self` aligned for both) and disjoint. That
/// the members there are the record's kind and location is its crate's
/// declaration. Sealed: implemented for every [`HeadMembers`] record.
pub trait NodeHead: head_sealed::Sealed + CppDefault {
    type Kind: Copy;
    const KIND: usize;
    const LOCATION: usize;
}

const fn head_member_at<T, M>(at: usize) -> usize {
    assert!(
        at <= size_of::<T>() && size_of::<M>() <= size_of::<T>() - at,
        "a head member lies inside its record"
    );
    assert!(
        align_of::<M>() <= align_of::<T>() && at.is_multiple_of(align_of::<M>()),
        "a head member is aligned in its record"
    );
    at
}

impl<T: HeadMembers> head_sealed::Sealed for T {}

impl<T: HeadMembers> NodeHead for T {
    type Kind = T::Kind;
    const KIND: usize = head_member_at::<T, T::Kind>(T::KIND);
    const LOCATION: usize = {
        let location = head_member_at::<T, u32>(T::LOCATION);
        let kind = head_member_at::<T, T::Kind>(T::KIND);
        assert!(
            location + size_of::<u32>() <= kind || kind + size_of::<T::Kind>() <= location,
            "a record's kind and location are disjoint"
        );
        location
    };
}

/// An optional pointer to a table-owned identifier (`*const I`) stored inside
/// a linked AST node.
///
/// Exact 1-pointer layout (`size_of == size_of::<*const I>()`). Not `Copy` so
/// safe code cannot copy a handle out past the identifier table's lifetime or
/// forge a non-null pointer.
///
/// Invariant in `I` (the zero-sized `fn(I) -> I` marker): `set_ident` stores
/// through a shared projection to this field, so a covariant `I` would let
/// the projection name the field at a supertype and store an identifier the
/// declared type reads back too long.
///
/// ```
/// use urc_memory::node::{DraftVal, OptIdent};
/// struct Rec<'a> {
///     name: OptIdent<&'a str>,
/// }
/// let s = String::from("x");
/// let r: &str = &s;
/// let mut d = DraftVal::new(Rec { name: OptIdent::null() });
/// d.set_ident(|rec| &rec.name, Some(&r));
/// assert_eq!(*d.name.get().unwrap(), "x");
/// ```
///
/// A field of `&'static str` no longer takes a shorter one (S-N2a):
///
/// ```compile_fail,E0597
/// use urc_memory::node::{DraftVal, OptIdent};
/// struct Rec {
///     name: OptIdent<&'static str>,
/// }
/// let leaked: &'static str;
/// {
///     let s = String::from("a short-lived heap string");
///     let r: &str = &s;
///     let mut d = DraftVal::new(Rec { name: OptIdent::null() });
///     d.set_ident(|rec| &rec.name, Some(&r));
///     leaked = *d.name.get().unwrap();
/// }
/// println!("{leaked}");
/// ```
///
/// Nor is a higher-ranked function pointer field filled at its supertype:
///
/// ```compile_fail,E0308
/// use urc_memory::node::{DraftVal, OptIdent};
/// type Launder = for<'x> fn(&'x str) -> &'static str;
/// struct Rec {
///     name: OptIdent<Launder>,
/// }
/// fn id(s: &'static str) -> &'static str {
///     s
/// }
/// let narrow: fn(&'static str) -> &'static str = id;
/// let mut d = DraftVal::new(Rec { name: OptIdent::null() });
/// d.set_ident(|r| -> &OptIdent<fn(&'static str) -> &'static str> { &r.name }, Some(&narrow));
/// ```
#[repr(transparent)]
pub struct OptIdent<I>(*const I, PhantomData<fn(I) -> I>);

impl<I> OptIdent<I> {
    #[inline(always)]
    pub const fn null() -> Self {
        Self(std::ptr::null(), PhantomData)
    }

    /// Wrap a raw nullable identifier pointer from the unit's table.
    ///
    /// # Safety
    /// By the time safe code can read the record holding this link, and for as
    /// long as it can, `ptr` is null or addresses an immutable `I` in storage
    /// that outlives the record.
    #[inline(always)]
    pub const unsafe fn new(ptr: *const I) -> Self {
        Self(ptr, PhantomData)
    }

    #[inline(always)]
    pub fn get(&self) -> Option<&I> {
        // SAFETY: `new`'s contract guarantees `self.0` is null or points to a
        // live immutable `I` outliving this borrow of the enclosing record.
        unsafe { self.0.as_ref() }
    }

    #[inline(always)]
    pub const fn ptr(&self) -> *const I {
        self.0
    }

    #[inline(always)]
    pub const fn is_null(&self) -> bool {
        self.0.is_null()
    }
}

impl<I> Zeroed for OptIdent<I> {
    const ZEROED: Self = Self::null();
}

impl<I> CppDefault for OptIdent<I> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(size_of::<OptIdent<u8>>() == size_of::<*const u8>());

/// [`OptIdent`] for a member written after its record is linked (C++
/// `FunctionBody::reserved_call`, stored when the function body's parse
/// ends, after the body record was published for the deferred-body queue):
/// the same layout and read API, the pointer in a `Cell`, so a store beside
/// live shared references to the record is not an aliasing violation.
///
/// Safe code stores only through a [`LateRecord`] token
/// ([`LateRecord::fill_ident`]), which the record's publication makes at the
/// record's own brand. Invariant in `I` (the `Cell`), for the reason
/// [`OptIdent`] is: a projection to the member names it at exactly its
/// declared type. `ptr` and `is_null` are not `const` (a `Cell` is read at
/// run time).
///
/// Not lengthened:
///
/// ```compile_fail
/// use urc_memory::node::OptIdentCell;
/// fn longer<'s, 'l: 's>(c: &OptIdentCell<&'s str>) -> &OptIdentCell<&'l str> {
///     c
/// }
/// ```
///
/// Nor shortened:
///
/// ```compile_fail
/// use urc_memory::node::OptIdentCell;
/// fn shorter<'s, 'l: 's>(c: &OptIdentCell<&'l str>) -> &OptIdentCell<&'s str> {
///     c
/// }
/// ```
#[repr(transparent)]
pub struct OptIdentCell<I>(std::cell::Cell<*const I>);

impl<I> OptIdentCell<I> {
    #[inline(always)]
    pub const fn null() -> Self {
        Self(std::cell::Cell::new(std::ptr::null()))
    }

    /// The identifier, or None for a null link.
    #[inline(always)]
    pub fn get(&self) -> Option<&I> {
        // SAFETY: every store (set, LateRecord::fill_ident, a member-wise
        // copy of a cell that held one) holds null or an immutable `I` in
        // storage that outlives every read of the enclosing record, which
        // outlives `&self`.
        unsafe { self.0.get().as_ref() }
    }

    /// The identifier's identity (null for a null link), as the C++ pointer.
    #[inline(always)]
    pub fn ptr(&self) -> *const I {
        self.0.get()
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.get().is_null()
    }

    /// Stores `ptr` (null clears the member).
    ///
    /// # Safety
    /// [`OptIdent::new`]'s contract for `ptr`, for every read of the
    /// enclosing record from now on: null or an immutable `I` in storage that
    /// outlives the record.
    #[inline(always)]
    pub unsafe fn set(&self, ptr: *const I) {
        self.0.set(ptr);
    }
}

impl<I> Zeroed for OptIdentCell<I> {
    const ZEROED: Self = Self::null();
}

impl<I> CppDefault for OptIdentCell<I> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(size_of::<OptIdentCell<u8>>() == size_of::<*const u8>());

/// A token spelling (`text: *const u8, length: u32`) stored inside a linked
/// AST record (exact 16-byte layout of C++ `TokenSpelling`).
///
/// Not `Copy` so safe code cannot smuggle the spelling pointer past the source
/// buffer / arena lifetime or forge a non-empty pointer.
#[repr(C)]
pub struct SpellingLink {
    text: *const u8,
    length: u32,
}

impl SpellingLink {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            text: std::ptr::null(),
            length: 0,
        }
    }

    /// Wrap a raw token spelling range.
    ///
    /// # Safety
    /// If `length != 0`, `text` points to `length` initialized immutable bytes
    /// in one allocation that outlives every safe read of the enclosing record.
    #[inline(always)]
    pub const unsafe fn from_raw(text: *const u8, length: u32) -> Self {
        Self { text, length }
    }

    #[inline(always)]
    pub fn bytes(&self) -> &[u8] {
        if self.length == 0 {
            &[]
        } else {
            // SAFETY: `from_raw`'s contract guarantees `self.text` addresses
            // `self.length` readable immutable bytes outliving `&self`.
            unsafe { std::slice::from_raw_parts(self.text, self.length as usize) }
        }
    }

    #[inline(always)]
    pub const fn text(&self) -> *const u8 {
        self.text
    }

    #[inline(always)]
    pub const fn length(&self) -> u32 {
        self.length
    }

    #[inline(always)]
    pub const fn is_null(&self) -> bool {
        self.text.is_null()
    }
}

impl Zeroed for SpellingLink {
    const ZEROED: Self = Self::empty();
}

impl CppDefault for SpellingLink {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(
    size_of::<SpellingLink>() == 2 * size_of::<usize>()
        && align_of::<SpellingLink>() == size_of::<usize>()
);

/// Sealed C designator pair (`target` union + `index`), keeping the exact
/// 16-byte layout (`target: *const (), index: *mut E`).
///
/// When `index` is null, `target` holds `Option<&I>` (a member identifier).
/// When `index` is non-null, `target` holds `Option<Node<E>>` (`range_end`).
///
/// Invariant in `I` and `E`: `set_index_member_member` stores through a
/// shared projection to this field, so a covariant `I` would let the
/// projection name the field at a supertype and store a member the declared
/// type reads back too long.
///
/// ```compile_fail,E0597
/// use urc_memory::node::{DraftVal, IndexOrMember};
/// struct Rec {
///     im: IndexOrMember<&'static u64, u32>,
/// }
/// let mut d = DraftVal::new(Rec { im: IndexOrMember::empty() });
/// let leaked: &'static u64;
/// {
///     let b = Box::new(0x1e1_u64);
///     let r: &u64 = &b;
///     d.set_index_member_member(|rec| &rec.im, Some(&r));
///     leaked = *d.im.member().unwrap();
/// }
/// println!("{leaked}");
/// ```
#[repr(C)]
pub struct IndexOrMember<I, E> {
    target: *const (),
    index: *mut E,
    _marker: PhantomData<(*mut I, *mut E)>,
}

impl<I, E> IndexOrMember<I, E> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            target: std::ptr::null(),
            index: std::ptr::null_mut(),
            _marker: PhantomData,
        }
    }

    /// Construct a member designator (`index == null`, `target == member`).
    ///
    /// # Safety
    /// `member` is null or addresses an immutable `I` outliving every safe
    /// read of the enclosing record.
    #[inline(always)]
    pub const unsafe fn new_member(member: *const I) -> Self {
        Self {
            target: member.cast(),
            index: std::ptr::null_mut(),
            _marker: PhantomData,
        }
    }

    /// Construct an index (or GNU range) designator (`index != null`,
    /// `target == range_end`).
    ///
    /// # Safety
    /// `index` is a non-null linked `E` node and `range_end` is null or a
    /// linked `E` node, both outliving every safe read of the enclosing record.
    #[inline(always)]
    pub unsafe fn new_index(index: *mut E, range_end: *mut E) -> Self {
        debug_assert!(!index.is_null(), "indexed C designator requires index");
        Self {
            target: range_end.cast(),
            index,
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    pub fn is_indexed(&self) -> bool {
        !self.index.is_null()
    }

    #[inline(always)]
    pub fn index(&self) -> Option<Node<'_, E>> {
        // SAFETY: `new_index` guarantees a non-null `index` is a linked `E`.
        unsafe { Node::from_nullable(self.index) }
    }

    #[inline(always)]
    pub fn index_ptr(&self) -> *mut E {
        self.index
    }

    #[inline(always)]
    pub fn member(&self) -> Option<&I> {
        if !self.index.is_null() {
            return None;
        }
        // SAFETY: when `index` is null, only `empty` or `new_member` can have
        // initialized `target`, guaranteeing null or a live immutable `I`.
        unsafe { self.target.cast::<I>().as_ref() }
    }

    #[inline(always)]
    pub fn member_ptr(&self) -> *const I {
        if self.index.is_null() {
            self.target.cast()
        } else {
            std::ptr::null()
        }
    }

    #[inline(always)]
    pub fn range_end(&self) -> Option<Node<'_, E>> {
        if self.index.is_null() {
            return None;
        }
        // SAFETY: when `index` is non-null, only `new_index` can have
        // initialized `target`, guaranteeing null or a linked `E`.
        unsafe { Node::from_nullable(self.target.cast::<E>()) }
    }

    #[inline(always)]
    pub fn range_end_ptr(&self) -> *mut E {
        if self.index.is_null() {
            std::ptr::null_mut()
        } else {
            self.target.cast_mut().cast()
        }
    }
}

impl<I, E> Zeroed for IndexOrMember<I, E> {
    const ZEROED: Self = Self::empty();
}

impl<I, E> CppDefault for IndexOrMember<I, E> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(size_of::<IndexOrMember<u8, u16>>() == 2 * size_of::<usize>());

/// The most members a tagged head's arm reads ([`HeadArms::atom`]).
pub const MAX_HEAD_ATOMS: usize = 16;
/// The most cases a tagged head states ([`HeadArms::case`]).
pub const MAX_ARM_CASES: usize = 16;
/// The arm of a head in none of its cases: no pointer payload.
pub const NO_ARM: u8 = 255;

#[derive(Clone, Copy)]
struct ArmCase {
    arm: u8,
    holds: u16,
}

/// Which pointer arm a tagged head selects, stated as data
/// ([`TaggedHead::ARMS`]).
///
/// The members the arm reads, numbered from 0 in the order added, are each a
/// `bool`, `u8` or `u32` at a stated offset inside the head, with the test
/// that makes it pass ([`Atom`]). The cases, in the order added, each name an
/// arm and the members that must pass for it. The arm of a head is the arm of
/// the first case whose members all pass, reading them in their order up to
/// the first that fails; a head in no case selects no payload ([`NO_ARM`]).
/// So `match kind { K0 => 0, K1 if flag => 2, K1 => 0, _ => 255 }` is the
/// members `kind == K0`, `kind == K1` and `flag`, and the cases
/// `0 when [0]`, `2 when [1, 2]`, `0 when [1]`.
///
/// Every member must lie inside the head (asserted when a [`TaggedPtr`] of
/// the head is used), and a case may name only members added before it, and
/// arm 0 to 4 (asserted here).
#[derive(Clone, Copy)]
pub struct HeadArms {
    atoms: [Atom; MAX_HEAD_ATOMS],
    atom_count: usize,
    cases: [ArmCase; MAX_ARM_CASES],
    case_count: usize,
}

impl HeadArms {
    /// No member and no case: the head never selects a payload.
    pub const NONE: Self = Self {
        atoms: [Atom::flag(0); MAX_HEAD_ATOMS],
        atom_count: 0,
        cases: [ArmCase {
            arm: NO_ARM,
            holds: 0,
        }; MAX_ARM_CASES],
        case_count: 0,
    };

    /// Adds the next member the arm reads.
    pub const fn atom(mut self, atom: Atom) -> Self {
        assert!(
            self.atom_count < MAX_HEAD_ATOMS,
            "a tagged head's arm reads at most MAX_HEAD_ATOMS members"
        );
        self.atoms[self.atom_count] = atom;
        self.atom_count += 1;
        self
    }

    /// Adds the next case: arm `arm` (0 to 4) when every member numbered in
    /// `holds` passes its test (`&[]`: always).
    pub const fn case(mut self, arm: u8, holds: &[usize]) -> Self {
        assert!(arm <= 4, "a tagged head selects arm 0 to 4");
        assert!(
            self.case_count < MAX_ARM_CASES,
            "a tagged head states at most MAX_ARM_CASES cases"
        );
        let mut mask = 0u16;
        let mut index = 0;
        while index < holds.len() {
            assert!(
                holds[index] < self.atom_count,
                "a case names members added before it"
            );
            mask |= 1 << holds[index];
            index += 1;
        }
        self.cases[self.case_count] = ArmCase { arm, holds: mask };
        self.case_count += 1;
        self
    }

    const fn inside(&self, size: usize) -> bool {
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

/// The prefix head of a [`TaggedPtr`] record: it states which pointer arm it
/// selects, as data ([`ARMS`](Self::ARMS)), and lends the members that data
/// names ([`arm_atom`](Self::arm_atom)). The leaf computes the arm
/// (`0` => `&A`, `1` => `Node<N1>`, `2` => `Node<N2>`, `3` => `Node<N3>`,
/// `4` => `Node<N4>`, [`NO_ARM`] => no pointer payload) from those members
/// alone, so no head's code decides it.
///
/// ```
/// use urc_memory::ast_node::{Atom, AtomRef};
/// use urc_memory::node::{HeadArms, TaggedHead};
/// use std::mem::offset_of;
/// struct Head {
///     kind: u8,
///     flag: bool,
/// }
/// impl TaggedHead for Head {
///     // match kind { 1 => 0, 2 if flag => 1, _ => 255 }
///     const ARMS: HeadArms = HeadArms::NONE
///         .atom(Atom::byte_equals(offset_of!(Head, kind), 1))
///         .atom(Atom::byte_equals(offset_of!(Head, kind), 2))
///         .atom(Atom::flag(offset_of!(Head, flag)))
///         .case(0, &[0])
///         .case(1, &[1, 2]);
///     fn arm_atom(&self, index: usize) -> Option<AtomRef<'_>> {
///         match index {
///             0 | 1 => Some(AtomRef::Byte(&self.kind)),
///             2 => Some(AtomRef::Flag(&self.flag)),
///             _ => None,
///         }
///     }
/// }
/// ```
///
/// A cell is no member: its contents are lent by no shared reference.
///
/// ```compile_fail,E0308
/// use urc_memory::ast_node::{Atom, AtomRef};
/// use urc_memory::node::{HeadArms, TaggedHead};
/// use std::cell::Cell;
/// use std::mem::offset_of;
/// struct Head {
///     flag: Cell<bool>,
/// }
/// impl TaggedHead for Head {
///     const ARMS: HeadArms = HeadArms::NONE
///         .atom(Atom::flag(offset_of!(Head, flag)))
///         .case(0, &[0]);
///     fn arm_atom(&self, _: usize) -> Option<AtomRef<'_>> {
///         Some(AtomRef::Flag(&self.flag))
///     }
/// }
/// ```
///
/// A case names only members added before it, and an arm from 0 to 4:
///
/// ```compile_fail,E0080
/// use urc_memory::node::HeadArms;
/// const ARMS: HeadArms = HeadArms::NONE.case(0, &[0]);
/// ```
///
/// ```compile_fail,E0080
/// use urc_memory::node::HeadArms;
/// const ARMS: HeadArms = HeadArms::NONE.case(5, &[]);
/// ```
///
/// What the arm relies on. A member is read only through `arm_atom`, and only
/// when the reference it lends is at the member's stated place inside the
/// head; a member lent anywhere else panics (no value is made up for it), so
/// the arm is a function of the head's bytes at those places. Those are
/// plain `bool`, `u8` and `u32` places lent by shared reference: safe code
/// lends no such reference into a cell's contents, except one that keeps
/// them unchanged from then on (a set `OnceCell`, a leaked `RefCell` borrow or
/// lock guard; a member not yet lent panics), and none into a pointer itself
/// (a link, a list, a slice, a tagged pointer's payload). So the bytes change
/// only by a write to the head: through [`TaggedPtr::update_head`], which
/// clears the payload when the arm changes, as a whole head copied with its
/// payload (a [`CopyLink`] tagged pointer), by [`LinkCopy::tagged`], which
/// checks the copied head's arm first, or by a projection writer below.
///
/// Requirement on a declaration, which the leaf does not enforce: no member
/// may lie inside a link member of the head (a [`CopyLink`]): not the head of
/// a tagged pointer with a `Copy` head nested in it (reached through that
/// pointer's `Deref`), not a packed slice's `aux`. A later [`DraftCopy`] step
/// that copies such a link member rewrites the member over the payload
/// [`LinkCopy::tagged`] or a whole-pointer copy already placed, so the arm
/// changes over a payload of another arm. This is the projection writer
/// reaching into a head of finding S-N5 (open), which also covers setters of
/// plain data through a projection that reaches into a head
/// (`DraftVal::set` on a head field, `DraftVal::set_sub_kind`,
/// `DraftVal::sub_mut`, `DraftVal::update_tagged_head` on a tagged pointer
/// nested in the head): they write there without the head's check. See
/// "TaggedHead declared arm (AST contracts lane)" in the leaf review
/// findings.
pub trait TaggedHead: Sized {
    /// The members the arm reads and the cases that select each arm.
    const ARMS: HeadArms;

    /// Member `index` of [`ARMS`](Self::ARMS), lent at its place: for a
    /// member at `offset_of!(Self, kind)`, `&self.kind`. Members are read
    /// only while a case needs them. The default lends none, for a head that
    /// declares no member.
    #[inline(always)]
    fn arm_atom(&self, index: usize) -> Option<AtomRef<'_>> {
        let _ = index;
        None
    }
}

const fn checked_arms<H: TaggedHead>() -> HeadArms {
    let arms = H::ARMS;
    assert!(
        arms.inside(size_of::<H>()),
        "a tagged head's member lies inside the head"
    );
    arms
}

#[cold]
#[inline(never)]
fn head_atom_off_its_place() -> ! {
    panic!("a tagged head's member must be lent at its stated place")
}

// Forcing both levels of the unrolled case and member tests inline
// expands 16 * 16 copies into each unoptimized parser call site. Their
// temporaries can overflow the stack even on a simple declaration.
/// Whether member `index` of head `h` passes its test.
#[cfg_attr(not(debug_assertions), inline(always))]
fn head_atom_holds<H: TaggedHead>(h: &H, index: usize) -> bool {
    let atom = const { checked_arms::<H>() }.atoms[index];
    let place = std::ptr::from_ref(h).cast::<u8>().wrapping_add(atom.at);
    match h.arm_atom(index) {
        Some(AtomRef::Flag(member))
            if atom.width == Width::Flag && std::ptr::addr_eq(member, place) =>
        {
            atom.holds(*member as u32)
        }
        Some(AtomRef::Byte(member))
            if atom.width == Width::Byte && std::ptr::addr_eq(member, place) =>
        {
            atom.holds(*member as u32)
        }
        Some(AtomRef::Word(member))
            if atom.width == Width::Word && std::ptr::addr_eq(member, place) =>
        {
            atom.holds(*member)
        }
        _ => head_atom_off_its_place(),
    }
}

/// Whether head `h`'s members named by `case` all pass, read in their order
/// up to the first that fails.
#[cfg_attr(not(debug_assertions), inline(always))]
fn arm_case_holds<H: TaggedHead>(h: &H, case: ArmCase) -> bool {
    macro_rules! atoms {
        ($($i:literal)*) => {
            true $(&& (case.holds & (1 << $i) == 0 || head_atom_holds(h, $i)))*
        };
    }
    const {
        assert!(MAX_HEAD_ATOMS == 16);
    }
    atoms!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
}

/// The arm head `h` selects: that of the first of its cases that holds.
#[inline(always)]
fn head_arm<H: TaggedHead>(h: &H) -> u8 {
    let arms = const { checked_arms::<H>() };
    macro_rules! cases {
        ($($i:literal)*) => {$(
            if $i < arms.case_count && arm_case_holds(h, arms.cases[$i]) {
                return arms.cases[$i].arm;
            }
        )*};
    }
    const {
        assert!(MAX_ARM_CASES == 16);
    }
    cases!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15);
    NO_ARM
}

/// The arm a tagged head selects, computed from its declaration
/// ([`TaggedHead`]).
pub trait HeadArm {
    fn arm(&self) -> u8;
}

impl<H: TaggedHead> HeadArm for H {
    #[inline(always)]
    fn arm(&self) -> u8 {
        head_arm(self)
    }
}

type TaggedTypes<H, A, N1, N2, N3, N4> =
    PhantomData<(fn(H) -> H, *mut A, *mut N1, *mut N2, *mut N3, *mut N4)>;
/// A C++ tagged pointer-union record pairing its prefix head `H` with a single
/// 1-word nullable pointer whose active type is sealed by `H`'s discriminant.
///
/// Implements `Deref<Target = H>` (read-only) so callers read prefix fields
/// (`kind`, `location`, flags) directly without being able to desynchronize
/// the tag from the stored pointer.
///
/// Invariant in `H` and in every arm: `set_tagged_a` and the node setters
/// store through a shared projection to this field, and `update_tagged_head`
/// lends the projected head as `&mut H`, so a covariant parameter would let
/// the projection name the field at a supertype and store a value the
/// declared type reads back too long.
///
/// ```
/// use urc_memory::ast_node::{Atom, AtomRef};
/// use urc_memory::node::{DraftVal, HeadArms, TaggedHead, TaggedPtr};
/// use std::mem::offset_of;
/// struct Head<'a> {
///     kind: u8,
///     r: &'a u64,
/// }
/// impl TaggedHead for Head<'_> {
///     const ARMS: HeadArms = HeadArms::NONE
///         .atom(Atom::byte_equals(offset_of!(Self, kind), 0))
///         .case(0, &[0]);
///     fn arm_atom(&self, _: usize) -> Option<AtomRef<'_>> {
///         Some(AtomRef::Byte(&self.kind))
///     }
/// }
/// struct Rec<'a> {
///     tp: TaggedPtr<Head<'a>, &'a u64>,
/// }
/// let (x, y) = (1u64, 2u64);
/// let r: &u64 = &y;
/// let mut d = DraftVal::new(Rec { tp: TaggedPtr::new_empty(Head { kind: 0, r: &x }) });
/// d.set_tagged_a(|rec| &rec.tp, Some(&r));
/// d.update_tagged_head(|rec| &rec.tp, |h| h.r = &y);
/// assert_eq!((**d.tp.get_a().unwrap(), *d.tp.head().r), (2, 2));
/// ```
///
/// A `'static` arm no longer takes a shorter target (S-N2d):
///
/// ```compile_fail,E0597
/// use urc_memory::ast_node::{Atom, AtomRef};
/// use urc_memory::node::{DraftVal, HeadArms, TaggedHead, TaggedPtr};
/// use std::mem::offset_of;
/// struct Head(u8);
/// impl TaggedHead for Head {
///     const ARMS: HeadArms = HeadArms::NONE
///         .atom(Atom::byte_equals(offset_of!(Head, 0), 0))
///         .case(0, &[0]);
///     fn arm_atom(&self, _: usize) -> Option<AtomRef<'_>> {
///         Some(AtomRef::Byte(&self.0))
///     }
/// }
/// struct Rec {
///     tp: TaggedPtr<Head, &'static u64, u8>,
/// }
/// let mut d = DraftVal::new(Rec { tp: TaggedPtr::new_empty(Head(0)) });
/// let leaked: &'static u64;
/// {
///     let boxed = Box::new(0xabcd_u64);
///     let inner: &u64 = &boxed;
///     d.set_tagged_a(|rec| &rec.tp, Some(&inner));
///     leaked = *d.tp.get_a().unwrap();
/// }
/// println!("{leaked}");
/// ```
///
/// Nor does a `'static` head take a shorter reference through
/// `update_tagged_head`:
///
/// ```compile_fail,E0597
/// use urc_memory::ast_node::{Atom, AtomRef};
/// use urc_memory::node::{DraftVal, HeadArms, TaggedHead, TaggedPtr};
/// use std::mem::offset_of;
/// struct Head<'a> {
///     kind: u8,
///     r: &'a u64,
/// }
/// impl TaggedHead for Head<'_> {
///     const ARMS: HeadArms = HeadArms::NONE
///         .atom(Atom::byte_equals(offset_of!(Self, kind), 0))
///         .case(0, &[0]);
///     fn arm_atom(&self, _: usize) -> Option<AtomRef<'_>> {
///         Some(AtomRef::Byte(&self.kind))
///     }
/// }
/// struct Rec {
///     tp: TaggedPtr<Head<'static>, u8>,
/// }
/// static ZERO: u64 = 0;
/// let mut d = DraftVal::new(Rec { tp: TaggedPtr::new_empty(Head { kind: 0, r: &ZERO }) });
/// let leaked: &'static u64;
/// {
///     let b = Box::new(0x4ead_u64);
///     let r: &u64 = &b;
///     d.update_tagged_head(|rec| &rec.tp, |h| h.r = r);
///     leaked = d.tp.head().r;
/// }
/// println!("{leaked}");
/// ```
#[repr(C)]
pub struct TaggedPtr<H: TaggedHead, A, N1 = (), N2 = (), N3 = (), N4 = ()> {
    head: H,
    ptr: *const (),
    _arms: TaggedTypes<H, A, N1, N2, N3, N4>,
}

impl<H: TaggedHead, A, N1, N2, N3, N4> TaggedPtr<H, A, N1, N2, N3, N4> {
    #[inline(always)]
    pub const fn new_empty(head: H) -> Self {
        Self {
            head,
            ptr: std::ptr::null(),
            _arms: PhantomData,
        }
    }

    #[inline(always)]
    pub fn head(&self) -> &H {
        &self.head
    }

    /// Mutate prefix fields safely: if the active arm changes, clear the
    /// pointer payload to null so tag and payload can never disagree. The
    /// payload is set aside while `f` and the head's members (user code)
    /// run, so a panic in either leaves no payload under the changed head.
    #[inline(always)]
    pub fn update_head(&mut self, f: impl FnOnce(&mut H)) {
        let before = self.head.arm();
        let ptr = std::mem::replace(&mut self.ptr, std::ptr::null());
        f(&mut self.head);
        if self.head.arm() == before {
            self.ptr = ptr;
        }
    }

    #[inline(always)]
    pub fn clear_payload(&mut self) {
        self.ptr = std::ptr::null();
    }

    /// Store an arm-0 immutable reference target (`*const A`).
    ///
    /// # Safety
    /// `ptr` is null, or `self.head.arm() == 0` and `ptr` addresses an
    /// immutable `A` outliving every safe read of this record.
    #[inline(always)]
    pub unsafe fn set_a(&mut self, ptr: *const A) {
        debug_assert!(ptr.is_null() || self.head.arm() == 0);
        self.ptr = ptr.cast();
    }

    /// Store an arm-1 linked node target (`*mut N1`).
    ///
    /// # Safety
    /// `ptr` is null, or `self.head.arm() == 1` and `ptr` is a linked `N1`
    /// node outliving every safe read.
    #[inline(always)]
    pub unsafe fn set_n1(&mut self, ptr: *mut N1) {
        debug_assert!(ptr.is_null() || self.head.arm() == 1);
        self.ptr = ptr.cast();
    }

    /// Store an arm-2 linked node target (`*mut N2`).
    ///
    /// # Safety
    /// `ptr` is null, or `self.head.arm() == 2` and `ptr` is a linked `N2`
    /// node outliving every safe read.
    #[inline(always)]
    pub unsafe fn set_n2(&mut self, ptr: *mut N2) {
        debug_assert!(ptr.is_null() || self.head.arm() == 2);
        self.ptr = ptr.cast();
    }

    /// Store an arm-3 linked node target (`*mut N3`).
    ///
    /// # Safety
    /// `ptr` is null, or `self.head.arm() == 3` and `ptr` is a linked `N3`
    /// node outliving every safe read.
    #[inline(always)]
    pub unsafe fn set_n3(&mut self, ptr: *mut N3) {
        debug_assert!(ptr.is_null() || self.head.arm() == 3);
        self.ptr = ptr.cast();
    }

    /// Store an arm-4 linked node target (`*mut N4`).
    ///
    /// # Safety
    /// `ptr` is null, or `self.head.arm() == 4` and `ptr` is a linked `N4`
    /// node outliving every safe read.
    #[inline(always)]
    pub unsafe fn set_n4(&mut self, ptr: *mut N4) {
        debug_assert!(ptr.is_null() || self.head.arm() == 4);
        self.ptr = ptr.cast();
    }

    #[inline(always)]
    pub fn get_a(&self) -> Option<&A> {
        if self.head.arm() != 0 {
            return None;
        }
        // SAFETY: arm 0 was certified by `set_a` (or is null).
        unsafe { self.ptr.cast::<A>().as_ref() }
    }

    #[inline(always)]
    pub fn get_n1(&self) -> Option<Node<'_, N1>> {
        if self.head.arm() != 1 {
            return None;
        }
        // SAFETY: arm 1 was certified by `set_n1` (or is null).
        unsafe { Node::from_nullable(self.ptr.cast::<N1>()) }
    }

    #[inline(always)]
    pub fn get_n2(&self) -> Option<Node<'_, N2>> {
        if self.head.arm() != 2 {
            return None;
        }
        // SAFETY: arm 2 was certified by `set_n2` (or is null).
        unsafe { Node::from_nullable(self.ptr.cast::<N2>()) }
    }

    #[inline(always)]
    pub fn get_n3(&self) -> Option<Node<'_, N3>> {
        if self.head.arm() != 3 {
            return None;
        }
        // SAFETY: arm 3 was certified by `set_n3` (or is null).
        unsafe { Node::from_nullable(self.ptr.cast::<N3>()) }
    }

    #[inline(always)]
    pub fn get_n4(&self) -> Option<Node<'_, N4>> {
        if self.head.arm() != 4 {
            return None;
        }
        // SAFETY: arm 4 was certified by `set_n4` (or is null).
        unsafe { Node::from_nullable(self.ptr.cast::<N4>()) }
    }

    #[inline(always)]
    pub fn get_r1(&self) -> Option<RefNode<'_, N1>> {
        if self.head.arm() != 1 {
            return None;
        }
        // SAFETY: arm 1 was certified by `set_n1` (or is null).
        unsafe { RefNode::from_nullable(self.ptr.cast::<N1>()) }
    }

    #[inline(always)]
    pub fn get_r2(&self) -> Option<RefNode<'_, N2>> {
        if self.head.arm() != 2 {
            return None;
        }
        // SAFETY: arm 2 was certified by `set_n2` (or is null).
        unsafe { RefNode::from_nullable(self.ptr.cast::<N2>()) }
    }

    #[inline(always)]
    pub fn get_r3(&self) -> Option<RefNode<'_, N3>> {
        if self.head.arm() != 3 {
            return None;
        }
        // SAFETY: arm 3 was certified by `set_n3` (or is null).
        unsafe { RefNode::from_nullable(self.ptr.cast::<N3>()) }
    }

    #[inline(always)]
    pub fn get_r4(&self) -> Option<RefNode<'_, N4>> {
        if self.head.arm() != 4 {
            return None;
        }
        // SAFETY: arm 4 was certified by `set_n4` (or is null).
        unsafe { RefNode::from_nullable(self.ptr.cast::<N4>()) }
    }

    #[inline(always)]
    pub fn ptr_a(&self) -> *const A {
        if self.head.arm() == 0 {
            self.ptr.cast()
        } else {
            std::ptr::null()
        }
    }

    #[inline(always)]
    pub fn ptr_n1(&self) -> *mut N1 {
        if self.head.arm() == 1 {
            self.ptr.cast_mut().cast()
        } else {
            std::ptr::null_mut()
        }
    }

    #[inline(always)]
    pub fn ptr_n2(&self) -> *mut N2 {
        if self.head.arm() == 2 {
            self.ptr.cast_mut().cast()
        } else {
            std::ptr::null_mut()
        }
    }

    #[inline(always)]
    pub fn ptr_n3(&self) -> *mut N3 {
        if self.head.arm() == 3 {
            self.ptr.cast_mut().cast()
        } else {
            std::ptr::null_mut()
        }
    }

    #[inline(always)]
    pub fn ptr_n4(&self) -> *mut N4 {
        if self.head.arm() == 4 {
            self.ptr.cast_mut().cast()
        } else {
            std::ptr::null_mut()
        }
    }
}

impl<H: TaggedHead, A, N1, N2, N3, N4> Deref for TaggedPtr<H, A, N1, N2, N3, N4> {
    type Target = H;
    #[inline(always)]
    fn deref(&self) -> &H {
        &self.head
    }
}

impl<H: TaggedHead + Zeroed, A, N1, N2, N3, N4> Zeroed for TaggedPtr<H, A, N1, N2, N3, N4> {
    const ZEROED: Self = Self::new_empty(H::ZEROED);
}

impl<H: TaggedHead + CppDefault, A, N1, N2, N3, N4> CppDefault for TaggedPtr<H, A, N1, N2, N3, N4> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const TAGGED_ARM_NONE: u8 = 0;
const TAGGED_ARM_A: u8 = 1;
const TAGGED_ARM_N1: u8 = 2;
const TAGGED_ARM_N2: u8 = 3;
const TAGGED_ARM_N3: u8 = 4;
const TAGGED_ARM_N4: u8 = 5;

/// Zero-`unsafe impl` tagged pointer-union record pairing a split header
/// (`head1`, private 1-byte `arm`, `head2`) with a 1-word nullable pointer.
///
/// The private `arm` byte sits inside the existing padding between `head1` and
/// `head2` (or between `head1` and `ptr` when `H2 = ()`), keeping exact C++
/// sizes (`DeclSpecifier == 16B`, `NameComponent == 40B`) with zero `unsafe impl`.
///
/// Invariant in `A` and the node arms, as [`TaggedPtr`] (`set_split_a`
/// stores through a shared projection). The heads are plain public fields.
///
/// ```compile_fail,E0597
/// use urc_memory::node::{DraftVal, TaggedPtrSplit};
/// struct Rec {
///     tp: TaggedPtrSplit<u8, u8, &'static u64, u8>,
/// }
/// let mut d = DraftVal::new(Rec { tp: TaggedPtrSplit::new_empty(0, 0) });
/// let leaked: &'static u64;
/// {
///     let b = Box::new(0x5b1_u64);
///     let r: &u64 = &b;
///     d.set_split_a(|rec| &rec.tp, Some(&r));
///     leaked = *d.tp.get_a().unwrap();
/// }
/// println!("{leaked}");
/// ```
#[repr(C)]
pub struct TaggedPtrSplit<H1, H2, A, N1 = (), N2 = (), N3 = (), N4 = ()> {
    pub head1: H1,
    arm: u8,
    pub head2: H2,
    ptr: *const (),
    _arms: PhantomData<(*mut A, *mut N1, *mut N2, *mut N3, *mut N4)>,
}

impl<H1, H2, A, N1, N2, N3, N4> TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4> {
    #[inline(always)]
    pub const fn new_empty(head1: H1, head2: H2) -> Self {
        Self {
            head1,
            arm: TAGGED_ARM_NONE,
            head2,
            ptr: std::ptr::null(),
            _arms: PhantomData,
        }
    }

    #[inline(always)]
    pub fn clear_payload(&mut self) {
        self.arm = TAGGED_ARM_NONE;
        self.ptr = std::ptr::null();
    }

    #[inline(always)]
    pub const fn is_empty_payload(&self) -> bool {
        self.arm == TAGGED_ARM_NONE || self.ptr.is_null()
    }

    #[inline(always)]
    pub fn get_a(&self) -> Option<&A> {
        if self.arm != TAGGED_ARM_A {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_A` is set only together with a live
        // immutable `A` pointer outliving every safe read of this record.
        unsafe { self.ptr.cast::<A>().as_ref() }
    }

    #[inline(always)]
    pub fn get_n1(&self) -> Option<Node<'_, N1>> {
        if self.arm != TAGGED_ARM_N1 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N1` certifies a linked `N1` node.
        unsafe { Node::from_nullable(self.ptr.cast::<N1>()) }
    }

    #[inline(always)]
    pub fn get_n2(&self) -> Option<Node<'_, N2>> {
        if self.arm != TAGGED_ARM_N2 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N2` certifies a linked `N2` node.
        unsafe { Node::from_nullable(self.ptr.cast::<N2>()) }
    }

    #[inline(always)]
    pub fn get_n3(&self) -> Option<Node<'_, N3>> {
        if self.arm != TAGGED_ARM_N3 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N3` certifies a linked `N3` node.
        unsafe { Node::from_nullable(self.ptr.cast::<N3>()) }
    }

    #[inline(always)]
    pub fn get_n4(&self) -> Option<Node<'_, N4>> {
        if self.arm != TAGGED_ARM_N4 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N4` certifies a linked `N4` node.
        unsafe { Node::from_nullable(self.ptr.cast::<N4>()) }
    }

    #[inline(always)]
    pub fn get_r1(&self) -> Option<RefNode<'_, N1>> {
        if self.arm != TAGGED_ARM_N1 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N1` certifies a live `N1` record.
        unsafe { RefNode::from_nullable(self.ptr.cast::<N1>()) }
    }

    #[inline(always)]
    pub fn get_r2(&self) -> Option<RefNode<'_, N2>> {
        if self.arm != TAGGED_ARM_N2 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N2` certifies a live `N2` record.
        unsafe { RefNode::from_nullable(self.ptr.cast::<N2>()) }
    }

    #[inline(always)]
    pub fn get_r3(&self) -> Option<RefNode<'_, N3>> {
        if self.arm != TAGGED_ARM_N3 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N3` certifies a live `N3` record.
        unsafe { RefNode::from_nullable(self.ptr.cast::<N3>()) }
    }

    #[inline(always)]
    pub fn get_r4(&self) -> Option<RefNode<'_, N4>> {
        if self.arm != TAGGED_ARM_N4 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N4` certifies a live `N4` record.
        unsafe { RefNode::from_nullable(self.ptr.cast::<N4>()) }
    }

    #[inline(always)]
    pub fn ptr_a(&self) -> *const A {
        if self.arm == TAGGED_ARM_A {
            self.ptr.cast()
        } else {
            std::ptr::null()
        }
    }

    #[inline(always)]
    pub fn ptr_n1(&self) -> *mut N1 {
        if self.arm == TAGGED_ARM_N1 {
            self.ptr.cast_mut().cast()
        } else {
            std::ptr::null_mut()
        }
    }

    #[inline(always)]
    pub fn ptr_n2(&self) -> *mut N2 {
        if self.arm == TAGGED_ARM_N2 {
            self.ptr.cast_mut().cast()
        } else {
            std::ptr::null_mut()
        }
    }

    #[inline(always)]
    pub fn ptr_n3(&self) -> *mut N3 {
        if self.arm == TAGGED_ARM_N3 {
            self.ptr.cast_mut().cast()
        } else {
            std::ptr::null_mut()
        }
    }

    #[inline(always)]
    pub fn ptr_n4(&self) -> *mut N4 {
        if self.arm == TAGGED_ARM_N4 {
            self.ptr.cast_mut().cast()
        } else {
            std::ptr::null_mut()
        }
    }

    #[inline(always)]
    fn set_arm_raw(&mut self, arm: u8, ptr: *const ()) {
        if ptr.is_null() {
            self.arm = TAGGED_ARM_NONE;
            self.ptr = std::ptr::null();
        } else {
            self.arm = arm;
            self.ptr = ptr;
        }
    }
}

impl<H1, H2, A, N1, N2, N3, N4> Deref for TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4> {
    type Target = H1;
    #[inline(always)]
    fn deref(&self) -> &H1 {
        &self.head1
    }
}

impl<H1: Zeroed, H2: Zeroed, A, N1, N2, N3, N4> Zeroed
    for TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>
{
    const ZEROED: Self = Self::new_empty(H1::ZEROED, H2::ZEROED);
}

impl<H1: CppDefault, H2: CppDefault, A, N1, N2, N3, N4> CppDefault
    for TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>
{
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

/// Zero-`unsafe impl` tagged pointer-union record placing the private 1-byte
/// `arm` in the trailing padding after `(head, ptr, tail)` (exact 32B layout
/// for `Attribute`'s 40B record including `next: OptRef<Attribute>`).
///
/// Invariant in `A` and the node arms, as [`TaggedPtr`] (`set_tail_a`
/// stores through a shared projection). `head` and `tail` are plain public
/// fields.
///
/// ```compile_fail,E0597
/// use urc_memory::node::{DraftVal, TaggedPtrTail};
/// struct Rec {
///     tp: TaggedPtrTail<u8, u32, &'static u64, u8>,
/// }
/// let mut d = DraftVal::new(Rec { tp: TaggedPtrTail::new_empty(0, 0) });
/// let leaked: &'static u64;
/// {
///     let b = Box::new(0x7a11_u64);
///     let r: &u64 = &b;
///     d.set_tail_a(|rec| &rec.tp, Some(&r));
///     leaked = *d.tp.get_a().unwrap();
/// }
/// println!("{leaked}");
/// ```
#[repr(C)]
pub struct TaggedPtrTail<H, Tail, A, N1 = (), N2 = (), N3 = (), N4 = ()> {
    pub head: H,
    ptr: *const (),
    pub tail: Tail,
    arm: u8,
    _arms: PhantomData<(*mut A, *mut N1, *mut N2, *mut N3, *mut N4)>,
}

impl<H, Tail, A, N1, N2, N3, N4> TaggedPtrTail<H, Tail, A, N1, N2, N3, N4> {
    #[inline(always)]
    pub const fn new_empty(head: H, tail: Tail) -> Self {
        Self {
            head,
            ptr: std::ptr::null(),
            tail,
            arm: TAGGED_ARM_NONE,
            _arms: PhantomData,
        }
    }

    #[inline(always)]
    pub fn clear_payload(&mut self) {
        self.arm = TAGGED_ARM_NONE;
        self.ptr = std::ptr::null();
    }

    #[inline(always)]
    pub const fn is_empty_payload(&self) -> bool {
        self.arm == TAGGED_ARM_NONE || self.ptr.is_null()
    }

    #[inline(always)]
    pub fn get_a(&self) -> Option<&A> {
        if self.arm != TAGGED_ARM_A {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_A` certifies a live immutable `A`.
        unsafe { self.ptr.cast::<A>().as_ref() }
    }

    #[inline(always)]
    pub fn get_n1(&self) -> Option<Node<'_, N1>> {
        if self.arm != TAGGED_ARM_N1 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N1` certifies a linked `N1` node.
        unsafe { Node::from_nullable(self.ptr.cast::<N1>()) }
    }

    #[inline(always)]
    pub fn get_n2(&self) -> Option<Node<'_, N2>> {
        if self.arm != TAGGED_ARM_N2 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N2` certifies a linked `N2` node.
        unsafe { Node::from_nullable(self.ptr.cast::<N2>()) }
    }

    #[inline(always)]
    pub fn get_n3(&self) -> Option<Node<'_, N3>> {
        if self.arm != TAGGED_ARM_N3 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N3` certifies a linked `N3` node.
        unsafe { Node::from_nullable(self.ptr.cast::<N3>()) }
    }

    #[inline(always)]
    pub fn get_n4(&self) -> Option<Node<'_, N4>> {
        if self.arm != TAGGED_ARM_N4 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N4` certifies a linked `N4` node.
        unsafe { Node::from_nullable(self.ptr.cast::<N4>()) }
    }

    #[inline(always)]
    pub fn get_r1(&self) -> Option<RefNode<'_, N1>> {
        if self.arm != TAGGED_ARM_N1 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N1` certifies a live `N1` record.
        unsafe { RefNode::from_nullable(self.ptr.cast::<N1>()) }
    }

    #[inline(always)]
    pub fn get_r2(&self) -> Option<RefNode<'_, N2>> {
        if self.arm != TAGGED_ARM_N2 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N2` certifies a live `N2` record.
        unsafe { RefNode::from_nullable(self.ptr.cast::<N2>()) }
    }

    #[inline(always)]
    pub fn get_r3(&self) -> Option<RefNode<'_, N3>> {
        if self.arm != TAGGED_ARM_N3 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N3` certifies a live `N3` record.
        unsafe { RefNode::from_nullable(self.ptr.cast::<N3>()) }
    }

    #[inline(always)]
    pub fn get_r4(&self) -> Option<RefNode<'_, N4>> {
        if self.arm != TAGGED_ARM_N4 {
            return None;
        }
        // SAFETY: `self.arm == TAGGED_ARM_N4` certifies a live `N4` record.
        unsafe { RefNode::from_nullable(self.ptr.cast::<N4>()) }
    }

    #[inline(always)]
    pub fn ptr_a(&self) -> *const A {
        if self.arm == TAGGED_ARM_A {
            self.ptr.cast()
        } else {
            std::ptr::null()
        }
    }

    #[inline(always)]
    pub fn ptr_n1(&self) -> *mut N1 {
        if self.arm == TAGGED_ARM_N1 {
            self.ptr.cast_mut().cast()
        } else {
            std::ptr::null_mut()
        }
    }

    #[inline(always)]
    pub fn ptr_n2(&self) -> *mut N2 {
        if self.arm == TAGGED_ARM_N2 {
            self.ptr.cast_mut().cast()
        } else {
            std::ptr::null_mut()
        }
    }

    #[inline(always)]
    pub fn ptr_n3(&self) -> *mut N3 {
        if self.arm == TAGGED_ARM_N3 {
            self.ptr.cast_mut().cast()
        } else {
            std::ptr::null_mut()
        }
    }

    #[inline(always)]
    pub fn ptr_n4(&self) -> *mut N4 {
        if self.arm == TAGGED_ARM_N4 {
            self.ptr.cast_mut().cast()
        } else {
            std::ptr::null_mut()
        }
    }

    #[inline(always)]
    fn set_arm_raw(&mut self, arm: u8, ptr: *const ()) {
        if ptr.is_null() {
            self.arm = TAGGED_ARM_NONE;
            self.ptr = std::ptr::null();
        } else {
            self.arm = arm;
            self.ptr = ptr;
        }
    }
}

impl<H, Tail, A, N1, N2, N3, N4> Deref for TaggedPtrTail<H, Tail, A, N1, N2, N3, N4> {
    type Target = H;
    #[inline(always)]
    fn deref(&self) -> &H {
        &self.head
    }
}

impl<H: Zeroed, Tail: Zeroed, A, N1, N2, N3, N4> Zeroed
    for TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>
{
    const ZEROED: Self = Self::new_empty(H::ZEROED, Tail::ZEROED);
}

impl<H: CppDefault, Tail: CppDefault, A, N1, N2, N3, N4> CppDefault
    for TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>
{
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = {
    assert!(
        size_of::<TaggedPtrSplit<[u8; 3], u32, u8, u8, u8, u8, u8>>() == crate::host_layout(12, 16)
    );
    assert!(align_of::<TaggedPtrSplit<[u8; 3], u32, u8, u8, u8, u8, u8>>() == size_of::<usize>());
    assert!(
        size_of::<TaggedPtrSplit<([u8; 8], u32), (), u8, u8, u8>>() == crate::host_layout(20, 24)
    );
    assert!(
        size_of::<TaggedPtrTail<([u8; 8], *mut u8), u32, u8, u8>>() == crate::host_layout(24, 32)
    );
    assert!(align_of::<TaggedPtrTail<([u8; 8], *mut u8), u32, u8, u8>>() == size_of::<usize>());
};

// --- Zero-`unsafe impl` AST derived hierarchy ---

// Keep record construction private to this module, including within this crate.
#[derive(Clone, Copy)]
struct RecordSeal;

/// Root base record for a located syntax-tree hierarchy (`Decl`, `Stmt`, `Expr`).
///
/// Exact C++ layout:
/// - `LocatedBase<DeclF, u8, ()>` == 8 B, align 4 (`Decl`)
/// - `LocatedBase<StmtF, [u8; 3], ()>` == 8 B, align 4 (`Stmt`)
/// - `LocatedBase<ExprF, [u8; 3], *const ()>` == 16 B, align 8 (`Expr`)
#[repr(C)]
pub struct LocatedBase<F, Flags, Facts = ()> {
    pub kind: KindTag<F>,
    pub flags: Flags,
    pub location: u32,
    pub facts: Facts,
    _sealed: RecordSeal,
}

impl<F, Flags: Clone, Facts: Clone> Clone for LocatedBase<F, Flags, Facts> {
    #[inline(always)]
    fn clone(&self) -> Self {
        Self {
            kind: self.kind,
            flags: self.flags.clone(),
            location: self.location,
            facts: self.facts.clone(),
            _sealed: RecordSeal,
        }
    }
}
impl<F, Flags: Copy, Facts: Copy> Copy for LocatedBase<F, Flags, Facts> {}

impl<F, Flags, Facts> LocatedBase<F, Flags, Facts> {
    #[inline(always)]
    pub(crate) const fn new_sealed(
        kind: KindTag<F>,
        flags: Flags,
        location: u32,
        facts: Facts,
    ) -> Self {
        Self {
            kind,
            flags,
            location,
            facts,
            _sealed: RecordSeal,
        }
    }

    /// Construct a standalone stack-local probe base (never publishable as a
    /// `Node` unless its tag is in `FamilyBareLeaves::BARE_TAGS`).
    #[inline(always)]
    pub const fn probe(kind: KindTag<F>, flags: Flags, location: u32, facts: Facts) -> Self {
        Self::new_sealed(kind, flags, location, facts)
    }
}

/// Construct a bare leaf [`LocatedBase`] for a tag whose `FamilySlot::Record`
/// is the base itself (`DeclKind::Empty`, `StmtKind::Break`, `StmtKind::Continue`).
#[inline(always)]
pub const fn bare_located<F, const TAG: u8, Flags, Facts>(
    flags: Flags,
    location: u32,
    facts: Facts,
) -> LocatedBase<F, Flags, Facts>
where
    F: FamilySlot<TAG, Record = LocatedBase<F, Flags, Facts>>,
{
    LocatedBase::new_sealed(KindTag::from_raw(TAG), flags, location, facts)
}

impl<F, Flags, Facts> Deref for LocatedBase<F, Flags, Facts> {
    type Target = Flags;

    #[inline(always)]
    fn deref(&self) -> &Flags {
        &self.flags
    }
}

impl<F, Flags: Zeroed, Facts: Zeroed> Zeroed for LocatedBase<F, Flags, Facts> {
    const ZEROED: Self = Self {
        kind: KindTag::from_raw(0),
        flags: Flags::ZEROED,
        location: 0,
        facts: Facts::ZEROED,
        _sealed: RecordSeal,
    };
}

impl<F, Flags: CppDefault, Facts: CppDefault> CppDefault for LocatedBase<F, Flags, Facts> {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::<Self>::uninit();
        let ptr = storage.as_mut_ptr();
        // SAFETY: `ptr` addresses fresh uninitialized aligned `Self` storage;
        // raw field projections write `MaybeUninit` without reading uninit bytes.
        unsafe {
            std::ptr::addr_of_mut!((*ptr).flags)
                .cast::<MaybeUninit<Flags>>()
                .write(Flags::cpp_default());
            std::ptr::addr_of_mut!((*ptr).facts)
                .cast::<MaybeUninit<Facts>>()
                .write(Facts::cpp_default());
        }
        storage
    }
}

/// Intermediate AST record adding a nested sub-family discriminant
/// `KindTag<SubF>` between `lead` and `tail` (exact 40B layout for both
/// `SelectionExpr` and `LiteralExpr`).
#[repr(C)]
pub struct AstSubBase<B, SubF, Lead, Tail> {
    pub base_: B,
    pub lead: Lead,
    sub_kind: KindTag<SubF>,
    pub tail: Tail,
    _sealed: RecordSeal,
}

impl<B, SubF, Lead, Tail> AstSubBase<B, SubF, Lead, Tail> {
    #[inline(always)]
    pub(crate) const fn new_sealed(
        base_: B,
        lead: Lead,
        sub_kind: KindTag<SubF>,
        tail: Tail,
    ) -> Self {
        Self {
            base_,
            lead,
            sub_kind,
            tail,
            _sealed: RecordSeal,
        }
    }

    #[inline(always)]
    pub const fn sub_kind(&self) -> KindTag<SubF> {
        self.sub_kind
    }
}

impl<B, SubF, Lead, Tail> Deref for AstSubBase<B, SubF, Lead, Tail> {
    type Target = Lead;

    #[inline(always)]
    fn deref(&self) -> &Lead {
        &self.lead
    }
}

impl<B: Zeroed, SubF, Lead: Zeroed, Tail: Zeroed> Zeroed for AstSubBase<B, SubF, Lead, Tail> {
    const ZEROED: Self = Self {
        base_: B::ZEROED,
        lead: Lead::ZEROED,
        sub_kind: KindTag::from_raw(0),
        tail: Tail::ZEROED,
        _sealed: RecordSeal,
    };
}

impl<B: CppDefault, SubF, Lead: CppDefault, Tail: CppDefault> CppDefault
    for AstSubBase<B, SubF, Lead, Tail>
{
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::<Self>::uninit();
        let ptr = storage.as_mut_ptr();
        // SAFETY: `ptr` addresses fresh uninitialized aligned `Self` storage;
        // raw field projections write `MaybeUninit` without reading uninit bytes.
        unsafe {
            std::ptr::addr_of_mut!((*ptr).base_)
                .cast::<MaybeUninit<B>>()
                .write(B::cpp_default());
            std::ptr::addr_of_mut!((*ptr).lead)
                .cast::<MaybeUninit<Lead>>()
                .write(Lead::cpp_default());
            std::ptr::addr_of_mut!((*ptr).tail)
                .cast::<MaybeUninit<Tail>>()
                .write(Tail::cpp_default());
        }
        storage
    }
}

/// Concrete derived AST record embedding `base_: B` at byte offset 0 followed
/// by `extra: E`. Derefs read-only to `E`.
#[repr(C)]
pub struct AstRecord<B, E> {
    pub base_: B,
    pub extra: E,
    _sealed: RecordSeal,
}

impl<B, E> AstRecord<B, E> {
    #[inline(always)]
    pub(crate) const fn new_sealed(base_: B, extra: E) -> Self {
        Self {
            base_,
            extra,
            _sealed: RecordSeal,
        }
    }
}

impl<B, E> Deref for AstRecord<B, E> {
    type Target = E;

    #[inline(always)]
    fn deref(&self) -> &E {
        &self.extra
    }
}

impl<B: Zeroed, E: Zeroed> Zeroed for AstRecord<B, E> {
    const ZEROED: Self = Self {
        base_: B::ZEROED,
        extra: E::ZEROED,
        _sealed: RecordSeal,
    };
}

impl<B: CppDefault, E: CppDefault> CppDefault for AstRecord<B, E> {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::<Self>::uninit();
        let ptr = storage.as_mut_ptr();
        // SAFETY: `ptr` addresses fresh uninitialized aligned `Self` storage;
        // raw field projections write `MaybeUninit` without reading uninit bytes.
        unsafe {
            std::ptr::addr_of_mut!((*ptr).base_)
                .cast::<MaybeUninit<B>>()
                .write(B::cpp_default());
            std::ptr::addr_of_mut!((*ptr).extra)
                .cast::<MaybeUninit<E>>()
                .write(E::cpp_default());
        }
        storage
    }
}

// The structural `PrefixOf` facts for AST records (1, 2, and 3 levels, plus
// sub-bases): each is `#[repr(C)]` with its base first.
impl<B, E> family_sealed::PrefixSealed<AstRecord<B, E>> for B {}
impl<B, E1, E2> family_sealed::PrefixSealed<AstRecord<AstRecord<B, E1>, E2>> for B {}
impl<B, E1, E2, E3> family_sealed::PrefixSealed<AstRecord<AstRecord<AstRecord<B, E1>, E2>, E3>>
    for B
{
}
impl<B, SubF, Lead, Tail> family_sealed::PrefixSealed<AstSubBase<B, SubF, Lead, Tail>> for B {}
impl<B, SubF, Lead, Tail, E>
    family_sealed::PrefixSealed<AstRecord<AstSubBase<B, SubF, Lead, Tail>, E>> for B
{
}
impl<B, SubF, Lead, Tail, E1, E2>
    family_sealed::PrefixSealed<AstRecord<AstRecord<AstSubBase<B, SubF, Lead, Tail>, E1>, E2>>
    for B
{
}

/// Sealed trait for `LocatedBase` / `AstSubBase` / `AstRecord` heads that store
/// a `KindTag<F>` verified at publication time.
pub trait HasAstTag<F>: family_sealed::AstTagSealed {
    fn ast_tag(&self) -> KindTag<F>;
}

impl<F, Flags, Facts> family_sealed::AstTagSealed for LocatedBase<F, Flags, Facts> {}
impl<F, Flags, Facts> HasAstTag<F> for LocatedBase<F, Flags, Facts> {
    #[inline(always)]
    fn ast_tag(&self) -> KindTag<F> {
        self.kind
    }
}

impl<F, Flags, Facts, SubF, Lead, Tail> family_sealed::AstTagSealed
    for AstSubBase<LocatedBase<F, Flags, Facts>, SubF, Lead, Tail>
{
}
impl<F, Flags, Facts, SubF, Lead, Tail> HasAstTag<SubF>
    for AstSubBase<LocatedBase<F, Flags, Facts>, SubF, Lead, Tail>
{
    #[inline(always)]
    fn ast_tag(&self) -> KindTag<SubF> {
        self.sub_kind
    }
}

impl<B: family_sealed::AstTagSealed, E> family_sealed::AstTagSealed for AstRecord<B, E> {}
impl<F, B: HasAstTag<F>, E> HasAstTag<F> for AstRecord<B, E> {
    #[inline(always)]
    fn ast_tag(&self) -> KindTag<F> {
        self.base_.ast_tag()
    }
}

/// Safe trait declaring which tags of family `F` are valid standalone bare
/// allocations of a [`LocatedBase`] (e.g. `DeclKind::Empty`, `StmtKind::Break`
/// and `StmtKind::Continue`; `ExactTagMatch::EMPTY` for `Expr`).
pub trait FamilyBareLeaves<F>: Sized {
    const BARE_TAGS: ExactTagMatch<F, Self>;
}

impl<F, Flags, Facts> HeadMembers for LocatedBase<F, Flags, Facts>
where
    Self: CppDefault + FamilyBareLeaves<F>,
{
    type Kind = KindTag<F>;
    const KIND: usize = std::mem::offset_of!(Self, kind);
    const LOCATION: usize = std::mem::offset_of!(Self, location);
}

const _: () = {
    assert!(
        size_of::<LocatedBase<(), u8, ()>>() == 8 && align_of::<LocatedBase<(), u8, ()>>() == 4
    );
    assert!(
        size_of::<LocatedBase<(), [u8; 3], ()>>() == 8
            && align_of::<LocatedBase<(), [u8; 3], ()>>() == 4
    );
    assert!(
        size_of::<LocatedBase<(), [u8; 3], *const ()>>() == crate::host_layout(12, 16)
            && align_of::<LocatedBase<(), [u8; 3], *const ()>>() == size_of::<usize>()
    );
    assert!(
        size_of::<AstSubBase<LocatedBase<(), [u8; 3], *const ()>, (), [*mut u8; 2], ()>>()
            == crate::host_layout(24, 40)
    );
    assert!(
        size_of::<AstSubBase<LocatedBase<(), [u8; 3], *const ()>, (), SpellingLink, [bool; 5]>>()
            == crate::host_layout(28, 40)
    );
};

/// A non-polymorphic arena-linked AST record handle (`'a`), 1-pointer wide.
///
/// Unlike [`Node`], `RefNode` never supports downcasting to a larger subtype,
/// so any initialized `'a` record (such as `Name`, `TypeId`, `Declarator`,
/// `Attribute`, `ParameterClause`, `Initializer`, `ClassSpecifier`) can be
/// safely published as a `RefNode<'a, T>` without extra layout contracts.
#[repr(transparent)]
pub struct RefNode<'a, T> {
    ptr: NonNull<T>,
    _tree: PhantomData<&'a T>,
}

impl<T> Clone for RefNode<'_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for RefNode<'_, T> {}

impl<T> PartialEq for RefNode<'_, T> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.ptr == other.ptr
    }
}
impl<T> Eq for RefNode<'_, T> {}

impl<T> std::fmt::Debug for RefNode<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RefNode({:p})", self.ptr)
    }
}

impl<'a, T> RefNode<'a, T> {
    #[inline(always)]
    pub const fn from_ref(value: &'a T) -> Self {
        Self {
            ptr: NonNull::from_ref(value),
            _tree: PhantomData,
        }
    }

    /// Wrap a raw non-null pointer to a live non-polymorphic record for `'a`.
    ///
    /// # Safety
    /// `ptr` is non-null, aligned, and addresses a live immutable `T` (outside
    /// interior cells) for `'a`.
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *const T) -> Self {
        debug_assert!(!ptr.is_null(), "RefNode::from_ptr requires non-null");
        Self {
            // SAFETY: caller supplies non-null live `T`.
            ptr: unsafe { NonNull::new_unchecked(ptr.cast_mut()) },
            _tree: PhantomData,
        }
    }

    /// Wrap a nullable raw pointer to a live non-polymorphic record for `'a`.
    ///
    /// # Safety
    /// If non-null, `ptr` satisfies [`RefNode::from_ptr`].
    #[inline(always)]
    pub const unsafe fn from_nullable(ptr: *const T) -> Option<Self> {
        match NonNull::new(ptr.cast_mut()) {
            Some(ptr) => Some(Self {
                ptr,
                _tree: PhantomData,
            }),
            None => None,
        }
    }

    #[inline(always)]
    pub const fn get(self) -> &'a T {
        // SAFETY: `self.ptr` addresses a live immutable `T` for `'a`.
        unsafe { self.ptr.as_ref() }
    }

    #[inline(always)]
    pub const fn as_ptr(self) -> *mut T {
        self.ptr.as_ptr()
    }
}

impl<T> Deref for RefNode<'_, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        self.get()
    }
}

const _: () = assert!(size_of::<RefNode<'static, u8>>() == size_of::<*mut u8>());
const _: () = assert!(size_of::<Option<RefNode<'static, u8>>>() == size_of::<*mut u8>());

/// An optional pointer to a non-polymorphic AST record (`*mut T`), exact
/// 1-pointer layout, `!Copy`. Safe reads yield `Option<RefNode<'_, T>>`.
#[repr(transparent)]
pub struct OptRef<T>(*mut T);

impl<T> OptRef<T> {
    #[inline(always)]
    pub const fn null() -> Self {
        Self(std::ptr::null_mut())
    }

    /// Wrap a raw nullable record pointer.
    ///
    /// # Safety
    /// By the time safe code reads the enclosing record, and for as long as it
    /// can, `ptr` is null or addresses a live immutable `T` outliving that read.
    #[inline(always)]
    pub const unsafe fn new(ptr: *const T) -> Self {
        Self(ptr.cast_mut())
    }

    #[inline(always)]
    pub fn get(&self) -> Option<RefNode<'_, T>> {
        // SAFETY: `new`'s contract guarantees `self.0` is null or live for `&self`.
        unsafe { RefNode::from_nullable(self.0) }
    }

    #[inline(always)]
    pub fn node(&self) -> Option<RefNode<'_, T>> {
        self.get()
    }

    #[inline(always)]
    pub const fn ptr(&self) -> *mut T {
        self.0
    }

    #[inline(always)]
    pub const fn is_null(&self) -> bool {
        self.0.is_null()
    }
}

impl<T> Zeroed for OptRef<T> {
    const ZEROED: Self = Self::null();
}

impl<T> CppDefault for OptRef<T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(size_of::<OptRef<u8>>() == size_of::<*mut u8>());

/// [`OptRef`] for a member written after its record is linked (C++
/// `Attribute::next`, which appends write through a tail pointer): the same
/// layout and read API, the pointer in a `Cell`, so a store beside live
/// shared references to the record is not an aliasing violation.
///
/// Safe code stores only through a [`LateFill`] token, which the record's
/// publication makes at the record's own brand.
#[repr(transparent)]
pub struct OptRefCell<T>(std::cell::Cell<*mut T>);

impl<T> OptRefCell<T> {
    #[inline(always)]
    pub const fn null() -> Self {
        Self(std::cell::Cell::new(std::ptr::null_mut()))
    }

    /// Wrap a raw nullable record pointer.
    ///
    /// # Safety
    /// [`OptRef::new`]'s contract.
    #[inline(always)]
    pub const unsafe fn new(ptr: *const T) -> Self {
        Self(std::cell::Cell::new(ptr.cast_mut()))
    }

    #[inline(always)]
    pub fn get(&self) -> Option<RefNode<'_, T>> {
        // SAFETY: every store (new, set, LateFill::fill) holds a null or live
        // immutable `T` outliving every read of the enclosing record, which
        // outlives `&self`.
        unsafe { RefNode::from_nullable(self.0.get()) }
    }

    #[inline(always)]
    pub fn node(&self) -> Option<RefNode<'_, T>> {
        self.get()
    }

    #[inline(always)]
    pub fn ptr(&self) -> *mut T {
        self.0.get()
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.get().is_null()
    }

    /// The member's own address, as C++ `&record->next` (a tail pointer).
    /// Writing through it is [`OptRefCell::set`], with its contract.
    #[inline(always)]
    pub fn as_ptr(&self) -> *mut *mut T {
        self.0.as_ptr()
    }

    /// Stores `ptr` (null clears the member).
    ///
    /// # Safety
    /// [`OptRef::new`]'s contract for `ptr`, for every read of the enclosing
    /// record from now on: `ptr` is null or addresses a live immutable `T`
    /// that outlives the record.
    #[inline(always)]
    pub unsafe fn set(&self, ptr: *const T) {
        self.0.set(ptr.cast_mut());
    }
}

impl<T> Zeroed for OptRefCell<T> {
    const ZEROED: Self = Self::null();
}

impl<T> CppDefault for OptRefCell<T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(size_of::<OptRefCell<u8>>() == size_of::<*mut u8>());

/// [`OptChild`] for a member written after its record is linked (C++
/// `FunctionBody::body`, filled when a deferred body is parsed, and
/// `LambdaExpr::body`, filled when a region's lambdas are parsed at its
/// commit): the same layout and read API, the pointer in a `Cell`, so a store
/// beside live shared references to the record is not an aliasing violation.
///
/// Safe code stores only through a [`LateRecord`] token, which the record's
/// publication makes at the record's own brand. `ptr` and `is_null` are not
/// `const` (a `Cell` is read at run time).
#[repr(transparent)]
pub struct OptChildCell<T>(std::cell::Cell<*mut T>);

impl<T> OptChildCell<T> {
    #[inline(always)]
    pub const fn null() -> Self {
        Self(std::cell::Cell::new(std::ptr::null_mut()))
    }

    /// A link to `target`.
    ///
    /// # Safety
    /// [`OptChild::new`]'s contract.
    #[inline(always)]
    pub const unsafe fn new(target: *const T) -> Self {
        Self(std::cell::Cell::new(target.cast_mut()))
    }

    /// The child, or None for a null link.
    #[inline(always)]
    pub fn get(&self) -> Option<Node<'_, T>> {
        // SAFETY: every store (new, set, LateRecord::fill_child) holds null
        // or a linked node outliving every read of the enclosing record,
        // which outlives `&self`.
        unsafe { Node::from_nullable(self.0.get()) }
    }

    /// The child's identity (null for a null link), as the C++ pointer.
    #[inline(always)]
    pub fn ptr(&self) -> *mut T {
        self.0.get()
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.get().is_null()
    }

    /// Stores `target` (null clears the member).
    ///
    /// # Safety
    /// [`OptChild::new`]'s contract for `target`, for every read of the
    /// enclosing record from now on: null or a linked node that outlives the
    /// record.
    #[inline(always)]
    pub unsafe fn set(&self, target: *const T) {
        self.0.set(target.cast_mut());
    }
}

impl<T> Zeroed for OptChildCell<T> {
    const ZEROED: Self = Self::null();
}

impl<T> CppDefault for OptChildCell<T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(size_of::<OptChildCell<u8>>() == size_of::<*mut u8>());

/// The right to store into one [`OptRefCell`] member of a published record,
/// at the brand the record was published at (C++ a tail pointer
/// `&record->next`, written after the record is linked).
///
/// It is made only by [`DraftNode::publish_ref_late`], from the member of
/// the record being published. Its brand is invariant and it is neither
/// `Copy` nor `Clone`, so it cannot be used at a shorter brand: a target is a
/// `RefNode<'out, T>`, which outlives the record. A record that a region
/// allocated cannot gain a target the same region allocated after it was
/// published and later rewound away from under it, and a record of an
/// enclosing brand cannot gain a target of a region (the C++ appends a
/// region's attribute to an enclosing chain; such an append moves after the
/// region is kept, see `AttributeChain` in the parser).
///
/// A store does not free the old target, so a reference read from the
/// member before it stays valid.
///
/// A chain appended at one brand, a target from an enclosing brand stored
/// inside a region that is then rewound (it stays: the target outlives the
/// holder), and a token lifted with its kept region:
///
/// ```
/// # use urc_memory::arena_h::{Arena, Mark};
/// # use urc_memory::node::{LateFill, OptRefCell, RefNode};
/// # use urc_memory::stage::*;
/// # use urc_memory::zeroed::Zeroed;
/// # struct Item { value: u64, next: OptRefCell<Item> }
/// # impl Zeroed for Item {
/// #     const ZEROED: Self = Self { value: 0, next: OptRefCell::null() };
/// # }
/// # struct Host<'a> { core: StageCore<'a> }
/// # unsafe impl StageHost for Host<'_> {
/// #     type Checkpoint = Mark;
/// #     type RestoreError = ();
/// #     fn stage(&self) -> &StageCore<'_> { &self.core }
/// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
/// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
/// #         unsafe { self.core.rewind(mark) };
/// #         Ok(())
/// #     }
/// #     fn restore_failed(_: ()) -> ! { unreachable!() }
/// # }
/// # fn item<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> (RefNode<'s, Item>, LateFill<'s, Item>) {
/// #     let mut draft = p.arena().alloc_zeroed::<Item>().unwrap();
/// #     draft.set(|i| &i.value, value);
/// #     draft.publish_ref_late(|i| &i.next)
/// # }
/// fn chain(mut p: Spec<'_, '_, Host<'_>>) {
///     let (first, mut tail) = item(&p, 1);
///     let (second, second_tail) = item(&p, 2);
///     tail.fill(Some(second));
///     let _ = p.rb().speculate_with::<LiftRefNode<Item>, (), (), ()>(
///         second,
///         |q, second, _| {
///             let (_inner, mut inner_tail) = item(&q, 3);
///             inner_tail.fill(Some(second)); // outer target: allowed
///             Ok(Speculated::Rewound(()))
///         },
///         |_, _| Ok(()),
///     );
///     let kept = p.rb().speculate::<(LiftRefNode<Item>, LiftLateFill<Item>), (), ()>(
///         |q, _| Ok(Speculated::Kept(item(&q, 4))),
///         |_, _| Ok(()),
///     );
///     let Ok(Speculated::Kept((fourth, _fourth_tail))) = kept else { unreachable!() };
///     let mut second_tail = second_tail;
///     second_tail.fill(Some(fourth)); // lifted to the outer brand
///     assert_eq!(first.next.get().unwrap().next.get().unwrap().value, 4);
/// }
/// let mut arena = Arena::new();
/// let mut host = Host { core: StageCore::new(&mut arena) };
/// chain(Spec::root(&mut host));
/// ```
///
/// A token of an enclosing brand cannot take a region's node:
///
/// ```compile_fail,E0521
/// # use urc_memory::arena_h::{Arena, Mark};
/// # use urc_memory::node::{LateFill, OptRefCell, RefNode};
/// # use urc_memory::stage::*;
/// # use urc_memory::zeroed::Zeroed;
/// # struct Item { value: u64, next: OptRefCell<Item> }
/// # impl Zeroed for Item {
/// #     const ZEROED: Self = Self { value: 0, next: OptRefCell::null() };
/// # }
/// # struct Host<'a> { core: StageCore<'a> }
/// # unsafe impl StageHost for Host<'_> {
/// #     type Checkpoint = Mark;
/// #     type RestoreError = ();
/// #     fn stage(&self) -> &StageCore<'_> { &self.core }
/// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
/// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
/// #         unsafe { self.core.rewind(mark) };
/// #         Ok(())
/// #     }
/// #     fn restore_failed(_: ()) -> ! { unreachable!() }
/// # }
/// # fn item<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> (RefNode<'s, Item>, LateFill<'s, Item>) {
/// #     let mut draft = p.arena().alloc_zeroed::<Item>().unwrap();
/// #     draft.set(|i| &i.value, value);
/// #     draft.publish_ref_late(|i| &i.next)
/// # }
/// fn outward(mut p: Spec<'_, '_, Host<'_>>) {
///     let (_, mut tail) = item(&p, 1);
///     let _ = p.rb().speculate::<(), (), ()>(
///         |q, _| {
///             let (inner, _) = item(&q, 2);
///             tail.fill(Some(inner));
///             Ok(Speculated::Rewound(()))
///         },
///         |_, _| Ok(()),
///     );
/// }
/// ```
///
/// nor leave the region it was made in:
///
/// ```compile_fail,E0521
/// # use urc_memory::arena_h::{Arena, Mark};
/// # use urc_memory::node::{LateFill, OptRefCell, RefNode};
/// # use urc_memory::stage::*;
/// # use urc_memory::zeroed::Zeroed;
/// # struct Item { value: u64, next: OptRefCell<Item> }
/// # impl Zeroed for Item {
/// #     const ZEROED: Self = Self { value: 0, next: OptRefCell::null() };
/// # }
/// # struct Host<'a> { core: StageCore<'a> }
/// # unsafe impl StageHost for Host<'_> {
/// #     type Checkpoint = Mark;
/// #     type RestoreError = ();
/// #     fn stage(&self) -> &StageCore<'_> { &self.core }
/// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
/// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
/// #         unsafe { self.core.rewind(mark) };
/// #         Ok(())
/// #     }
/// #     fn restore_failed(_: ()) -> ! { unreachable!() }
/// # }
/// # fn item<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> (RefNode<'s, Item>, LateFill<'s, Item>) {
/// #     let mut draft = p.arena().alloc_zeroed::<Item>().unwrap();
/// #     draft.set(|i| &i.value, value);
/// #     draft.publish_ref_late(|i| &i.next)
/// # }
/// fn escape(mut p: Spec<'_, '_, Host<'_>>) {
///     let mut stash = None;
///     let _ = p.rb().speculate::<(), (), ()>(
///         |q, _| {
///             stash = Some(item(&q, 1).1);
///             Ok(Speculated::Rewound(()))
///         },
///         |_, _| Ok(()),
///     );
/// }
/// ```
///
/// and its brand cannot be shortened:
///
/// ```compile_fail
/// # use urc_memory::arena_h::{Arena, Mark};
/// # use urc_memory::node::{LateFill, OptRefCell, RefNode};
/// # use urc_memory::stage::*;
/// # use urc_memory::zeroed::Zeroed;
/// # struct Item { value: u64, next: OptRefCell<Item> }
/// # impl Zeroed for Item {
/// #     const ZEROED: Self = Self { value: 0, next: OptRefCell::null() };
/// # }
/// # struct Host<'a> { core: StageCore<'a> }
/// # unsafe impl StageHost for Host<'_> {
/// #     type Checkpoint = Mark;
/// #     type RestoreError = ();
/// #     fn stage(&self) -> &StageCore<'_> { &self.core }
/// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
/// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
/// #         unsafe { self.core.rewind(mark) };
/// #         Ok(())
/// #     }
/// #     fn restore_failed(_: ()) -> ! { unreachable!() }
/// # }
/// # fn item<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> (RefNode<'s, Item>, LateFill<'s, Item>) {
/// #     let mut draft = p.arena().alloc_zeroed::<Item>().unwrap();
/// #     draft.set(|i| &i.value, value);
/// #     draft.publish_ref_late(|i| &i.next)
/// # }
/// fn shorten<'o: 'i, 'i>(tail: LateFill<'o, Item>) -> LateFill<'i, Item> {
///     tail
/// }
/// ```
///
/// It is neither `Copy` nor `Clone`:
///
/// ```compile_fail,E0382
/// # use urc_memory::arena_h::{Arena, Mark};
/// # use urc_memory::node::{LateFill, OptRefCell, RefNode};
/// # use urc_memory::stage::*;
/// # use urc_memory::zeroed::Zeroed;
/// # struct Item { value: u64, next: OptRefCell<Item> }
/// # impl Zeroed for Item {
/// #     const ZEROED: Self = Self { value: 0, next: OptRefCell::null() };
/// # }
/// # struct Host<'a> { core: StageCore<'a> }
/// # unsafe impl StageHost for Host<'_> {
/// #     type Checkpoint = Mark;
/// #     type RestoreError = ();
/// #     fn stage(&self) -> &StageCore<'_> { &self.core }
/// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
/// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
/// #         unsafe { self.core.rewind(mark) };
/// #         Ok(())
/// #     }
/// #     fn restore_failed(_: ()) -> ! { unreachable!() }
/// # }
/// # fn item<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> (RefNode<'s, Item>, LateFill<'s, Item>) {
/// #     let mut draft = p.arena().alloc_zeroed::<Item>().unwrap();
/// #     draft.set(|i| &i.value, value);
/// #     draft.publish_ref_late(|i| &i.next)
/// # }
/// fn twice(p: Spec<'_, '_, Host<'_>>) {
///     let (_, tail) = item(&p, 1);
///     let mut a = tail;
///     let mut b = tail;
///     a.fill(None);
///     b.fill(None);
/// }
/// ```
///
/// nor `Send`:
///
/// ```compile_fail,E0277
/// # use urc_memory::arena_h::{Arena, Mark};
/// # use urc_memory::node::{LateFill, OptRefCell, RefNode};
/// # use urc_memory::stage::*;
/// # use urc_memory::zeroed::Zeroed;
/// # struct Item { value: u64, next: OptRefCell<Item> }
/// # impl Zeroed for Item {
/// #     const ZEROED: Self = Self { value: 0, next: OptRefCell::null() };
/// # }
/// # struct Host<'a> { core: StageCore<'a> }
/// # unsafe impl StageHost for Host<'_> {
/// #     type Checkpoint = Mark;
/// #     type RestoreError = ();
/// #     fn stage(&self) -> &StageCore<'_> { &self.core }
/// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
/// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
/// #         unsafe { self.core.rewind(mark) };
/// #         Ok(())
/// #     }
/// #     fn restore_failed(_: ()) -> ! { unreachable!() }
/// # }
/// # fn item<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> (RefNode<'s, Item>, LateFill<'s, Item>) {
/// #     let mut draft = p.arena().alloc_zeroed::<Item>().unwrap();
/// #     draft.set(|i| &i.value, value);
/// #     draft.publish_ref_late(|i| &i.next)
/// # }
/// fn send<T: Send>(_: T) {}
/// fn away(p: Spec<'_, '_, Host<'_>>) {
///     send(item(&p, 1).1);
/// }
/// ```
///
/// and a raw store needs `unsafe`:
///
/// ```compile_fail,E0133
/// # use urc_memory::arena_h::{Arena, Mark};
/// # use urc_memory::node::{LateFill, OptRefCell, RefNode};
/// # use urc_memory::stage::*;
/// # use urc_memory::zeroed::Zeroed;
/// # struct Item { value: u64, next: OptRefCell<Item> }
/// # impl Zeroed for Item {
/// #     const ZEROED: Self = Self { value: 0, next: OptRefCell::null() };
/// # }
/// # struct Host<'a> { core: StageCore<'a> }
/// # unsafe impl StageHost for Host<'_> {
/// #     type Checkpoint = Mark;
/// #     type RestoreError = ();
/// #     fn stage(&self) -> &StageCore<'_> { &self.core }
/// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
/// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
/// #         unsafe { self.core.rewind(mark) };
/// #         Ok(())
/// #     }
/// #     fn restore_failed(_: ()) -> ! { unreachable!() }
/// # }
/// # fn item<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> (RefNode<'s, Item>, LateFill<'s, Item>) {
/// #     let mut draft = p.arena().alloc_zeroed::<Item>().unwrap();
/// #     draft.set(|i| &i.value, value);
/// #     draft.publish_ref_late(|i| &i.next)
/// # }
/// fn raw(p: Spec<'_, '_, Host<'_>>) {
///     let (node, _) = item(&p, 1);
///     node.next.set(std::ptr::null());
/// }
/// ```
pub struct LateFill<'out, T> {
    cell: &'out OptRefCell<T>,
    _brand: PhantomData<fn(&'out ()) -> &'out ()>,
}

impl<'out, T> LateFill<'out, T> {
    /// Stores `target` (C++ `*tail = target`).
    #[inline(always)]
    pub fn fill(&mut self, target: Option<RefNode<'out, T>>) {
        let target = target.map_or(std::ptr::null_mut(), RefNode::as_ptr);
        // SAFETY: the member lies inside a record published at `'out`
        // (publish_ref_late checked the projection), which lives as long as
        // its storage; the target is a node of brand `'out`, which outlives
        // every read of that record at `'out` or shorter brands. The brand
        // is invariant, so the token cannot be shortened to a region's brand
        // to accept a target of that region.
        unsafe { self.cell.set(target) }
    }

    /// The member's target now, at the token's brand.
    #[inline(always)]
    pub fn get(&self) -> Option<RefNode<'out, T>> {
        self.cell.get()
    }

    /// The member's address (C++ `Attribute** tail`), for a raw function
    /// that the migration seam calls to append at it.
    #[inline(always)]
    pub fn as_raw_slot(&self) -> *mut *mut T {
        self.cell.as_ptr()
    }

    /// A token for the late member `cell` of a record that raw code
    /// appended (the migration seam: a raw function extended a chain, and
    /// the staged caller continues from its new last record).
    ///
    /// # Safety
    /// `cell` is a member of a record allocated at brand `'out` exactly,
    /// not at a longer one (it is freed no earlier than any node of `'out`
    /// that the token may store in it), and the record's readers read the
    /// member through the cell.
    #[inline(always)]
    pub unsafe fn from_cell(cell: &'out OptRefCell<T>) -> Self {
        LateFill {
            cell,
            _brand: PhantomData,
        }
    }

    /// The token at a longer brand, for `LiftLateFill`.
    ///
    /// # Safety
    /// The holder's storage lives for `'to` (its region was kept into
    /// `'to`).
    #[inline(always)]
    pub(crate) unsafe fn lift<'to>(self) -> LateFill<'to, T> {
        LateFill {
            // SAFETY: the caller's claim: the holder, and so its member,
            // lives for 'to.
            cell: unsafe { &*std::ptr::from_ref(self.cell) },
            _brand: PhantomData,
        }
    }
}

impl<T> std::fmt::Debug for LateFill<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LateFill({:p})", self.cell)
    }
}

type LateRecordBrand<'out, R> = PhantomData<(fn(&'out ()) -> &'out (), fn(R) -> R, *const ())>;
/// The right to store into the cell members ([`OptChildCell`],
/// [`OptRefCell`], [`OptIdentCell`],
/// [`ListLinkCell`](super::arena_slice::ListLinkCell)) of one record `R`
/// inside a published record, at the brand the record was published at:
/// [`LateFill`] for a record with several late members (C++ a deferred
/// `FunctionBody*`, inline in its declaration, whose `ctor_initializer`,
/// `body`, `try_block` and `reserved_call` are written when the body is
/// parsed; a queued `LambdaExpr*`, whose `body` is written at the commit; a C
/// identifier-list parameter, whose `specifiers` and `declarator` are written
/// when the definition's parameter declarations are read).
///
/// It is made only by [`DraftNode::publish_late`] /
/// [`DraftNode::publish_derived_late`], from a member of the record being
/// published (checked to lie in it; the whole record is a member too), or
/// lifted with a kept region (`LiftLateRecord`), or rebuilt by unsafe code
/// under [`LateRecord::from_raw`]'s contract. Its brand is invariant (and so
/// is `R`), it is neither `Copy` nor `Clone`, `Send` nor `Sync`, and it is
/// not carried into a region: a target is a node of brand `'out`, which
/// outlives every read of the record, and a region cannot fill a record of an
/// enclosing brand with its own nodes.
///
/// Each fill names the member by a projection from `&R` that must return one
/// of `R`'s cell members: a reference outside `R` stops the program, as the
/// draft setters do, and a member that is not a cell has the wrong type (the
/// fills take `&OptChildCell<U>` / `&OptRefCell<U>` / `&OptIdentCell<I>` /
/// `&ListLinkCell<U>` only). A store does not free the old target, so a
/// reference read from the member before it stays valid. The fills take
/// `&self` (each is one `Cell` store, and the token is not `Sync`), so a
/// token can be lent to the function that parses the body (C++
/// `parse_function_body(FunctionBody*)`).
///
/// ```
/// # use urc_memory::arena_h::{Arena, Mark};
/// # use urc_memory::node::{LateRecord, Node, OptChildCell, OptIdentCell, OptRefCell, RefNode};
/// # use urc_memory::stage::*;
/// # use urc_memory::zeroed::Zeroed;
/// # struct Leaf { value: u64 }
/// # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
/// # struct Body { first: OptChildCell<Leaf>, second: OptRefCell<Leaf>, name: OptIdentCell<Leaf> }
/// # struct Decl { tag: u64, body: Body }
/// # impl Zeroed for Decl {
/// #     const ZEROED: Self = Self {
/// #         tag: 0,
/// #         body: Body {
/// #             first: OptChildCell::null(),
/// #             second: OptRefCell::null(),
/// #             name: OptIdentCell::null(),
/// #         },
/// #     };
/// # }
/// # static NAME: Leaf = Leaf { value: 7 };
/// # struct Host<'a> { core: StageCore<'a> }
/// # unsafe impl StageHost for Host<'_> {
/// #     type Checkpoint = Mark;
/// #     type RestoreError = ();
/// #     fn stage(&self) -> &StageCore<'_> { &self.core }
/// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
/// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
/// #         unsafe { self.core.rewind(mark) };
/// #         Ok(())
/// #     }
/// #     fn restore_failed(_: ()) -> ! { unreachable!() }
/// # }
/// fn deferred(mut p: Spec<'_, '_, Host<'_>>) {
///     let (decl, body) = p.arena().alloc_zeroed::<Decl>().unwrap().publish_late(|d| &d.body);
///     let leaf = p.arena().alloc_zeroed::<Leaf>().unwrap().publish_ref();
///     // later, when the body is parsed
///     body.fill_ref(|b| &b.second, Some(leaf));
///     body.fill_ident(|b| &b.name, Some(&NAME));
///     assert!(decl.get().body.second.get().is_some());
///     assert!(decl.get().body.first.is_null());
///     assert_eq!(decl.get().body.name.get().map(|n| n.value), Some(7));
/// }
/// ```
///
/// A token of an enclosing brand cannot be filled with a region's node:
///
/// ```compile_fail,E0521
/// # use urc_memory::arena_h::{Arena, Mark};
/// # use urc_memory::node::{LateRecord, OptRefCell};
/// # use urc_memory::stage::*;
/// # use urc_memory::zeroed::Zeroed;
/// # struct Leaf { value: u64 }
/// # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
/// # struct Decl { next: OptRefCell<Leaf> }
/// # impl Zeroed for Decl { const ZEROED: Self = Self { next: OptRefCell::null() }; }
/// # struct Host<'a> { core: StageCore<'a> }
/// # unsafe impl StageHost for Host<'_> {
/// #     type Checkpoint = Mark;
/// #     type RestoreError = ();
/// #     fn stage(&self) -> &StageCore<'_> { &self.core }
/// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
/// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
/// #         unsafe { self.core.rewind(mark) };
/// #         Ok(())
/// #     }
/// #     fn restore_failed(_: ()) -> ! { unreachable!() }
/// # }
/// fn outward(mut p: Spec<'_, '_, Host<'_>>) {
///     let (_, body) = p.arena().alloc_zeroed::<Decl>().unwrap().publish_late(|d| d);
///     let _ = p.rb().speculate::<(), (), ()>(
///         |q, _| {
///             let leaf = q.arena().alloc_zeroed::<Leaf>().unwrap().publish_ref();
///             body.fill_ref(|d| &d.next, Some(leaf));
///             Ok(Speculated::Rewound(()))
///         },
///         |_, _| Ok(()),
///     );
/// }
/// ```
///
/// A token cannot fill a member that is not a cell (no fill takes it):
///
/// ```compile_fail,E0308
/// # use urc_memory::arena_h::{Arena, Mark};
/// # use urc_memory::node::{LateRecord, OptChild, OptRef, RefNode};
/// # struct Leaf { value: u64 }
/// # struct Decl { body: OptRef<Leaf> }
/// fn fill<'s>(body: &mut LateRecord<'s, Decl>, leaf: RefNode<'s, Leaf>) {
///     body.fill_ref(|d| &d.body, Some(leaf));
/// }
/// ```
///
/// Nor a plain identifier member:
///
/// ```compile_fail,E0308
/// # use urc_memory::node::{LateRecord, OptIdent};
/// # struct Ident { id: u32 }
/// # struct Decl { name: OptIdent<Ident> }
/// fn fill<'s>(body: &LateRecord<'s, Decl>, name: &'s Ident) {
///     body.fill_ident(|d| &d.name, Some(name));
/// }
/// ```
///
/// An identifier cell takes only an identifier that lives as long as the
/// token's brand:
///
/// ```compile_fail,E0597
/// # use urc_memory::node::{LateRecord, OptIdentCell};
/// # struct Ident { id: u32 }
/// # struct Decl { name: OptIdentCell<Ident> }
/// fn fill(body: &LateRecord<'_, Decl>) {
///     let short = Ident { id: 1 };
///     body.fill_ident(|d| &d.name, Some(&short));
/// }
/// ```
///
/// Nor a list member that is not a cell:
///
/// ```compile_fail,E0308
/// # use urc_memory::arena_slice::{ArenaSlice, ListLink};
/// # use urc_memory::node::LateRecord;
/// # struct Decl { specifiers: ListLink<u64> }
/// fn fill<'s>(body: &LateRecord<'s, Decl>, list: ArenaSlice<'s, u64>) {
///     body.fill_list(|d| &d.specifiers, list);
/// }
/// ```
///
/// A token of an enclosing brand cannot be filled with a region's array:
///
/// ```compile_fail,E0521
/// # use urc_memory::arena_h::{Arena, Mark};
/// # use urc_memory::arena_slice::ListLinkCell;
/// # use urc_memory::node::LateRecord;
/// # use urc_memory::stage::*;
/// # use urc_memory::zeroed::Zeroed;
/// # struct Decl { specifiers: ListLinkCell<u64> }
/// # impl Zeroed for Decl { const ZEROED: Self = Self { specifiers: ListLinkCell::none() }; }
/// # struct Host<'a> { core: StageCore<'a> }
/// # unsafe impl StageHost for Host<'_> {
/// #     type Checkpoint = Mark;
/// #     type RestoreError = ();
/// #     fn stage(&self) -> &StageCore<'_> { &self.core }
/// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
/// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
/// #         unsafe { self.core.rewind(mark) };
/// #         Ok(())
/// #     }
/// #     fn restore_failed(_: ()) -> ! { unreachable!() }
/// # }
/// fn outward(mut p: Spec<'_, '_, Host<'_>>) {
///     let (_, body) = p.arena().alloc_zeroed::<Decl>().unwrap().publish_late(|d| d);
///     let _ = p.rb().speculate::<(), (), ()>(
///         |mut q, _| {
///             let list = q.arena().copy_slice(&[1u64, 2]).unwrap();
///             body.fill_list(|d| &d.specifiers, list);
///             Ok(Speculated::Rewound(()))
///         },
///         |_, _| Ok(()),
///     );
/// }
/// ```
///
/// A token cannot be shortened to a region's brand:
///
/// ```compile_fail
/// # use urc_memory::node::LateRecord;
/// # struct Decl { tag: u64 }
/// fn shorten<'o: 'i, 'i>(body: LateRecord<'o, Decl>) -> LateRecord<'i, Decl> {
///     body
/// }
/// ```
///
/// Nor copied:
///
/// ```compile_fail,E0382
/// # use urc_memory::node::LateRecord;
/// # struct Decl { tag: u64 }
/// fn twice(body: LateRecord<'_, Decl>) -> [LateRecord<'_, Decl>; 2] {
///     [body, body]
/// }
/// ```
///
/// Nor sent to another thread:
///
/// ```compile_fail,E0277
/// # use urc_memory::node::LateRecord;
/// # struct Decl { tag: u64 }
/// fn send<T: Send>(_: T) {}
/// fn away(body: LateRecord<'static, Decl>) {
///     send(body);
/// }
/// ```
pub struct LateRecord<'out, R> {
    record: NonNull<R>,
    _brand: LateRecordBrand<'out, R>,
}

impl<'out, R: 'out> LateRecord<'out, R> {
    /// The token for `record`.
    ///
    /// # Safety
    /// `record` addresses an `R` that lies inside a record published at brand
    /// `'out` (or published in a region kept into `'out`): its storage lives
    /// at least as long as `'out`, every read of the record is at `'out` or a
    /// shorter brand, and the `R` is never accessed mutably except through
    /// its cells.
    #[inline(always)]
    pub unsafe fn from_raw(record: NonNull<R>) -> Self {
        Self {
            record,
            _brand: PhantomData,
        }
    }

    /// The record's address, as the C++ pointer (for a queue that stores it
    /// and rebuilds the token under [`LateRecord::from_raw`]'s contract).
    #[inline(always)]
    pub fn as_ptr(&self) -> *mut R {
        self.record.as_ptr()
    }

    /// The record, at the token's brand.
    #[inline(always)]
    pub fn record(&self) -> &'out R {
        // SAFETY: from_raw's contract (and the makers'): an `R` inside a
        // record published at 'out, shared and immutable outside its cells
        // for 'out.
        unsafe { self.record.as_ref() }
    }

    /// Stores `target` into the [`OptChildCell`] member `field` names (C++
    /// `body->body = compound`).
    #[inline(always)]
    pub fn fill_child<U>(
        &self,
        field: impl for<'h> FnOnce(&'h R) -> &'h OptChildCell<U>,
        target: Option<Node<'out, U>>,
    ) {
        let cell = self.member(field);
        let target = target.map_or(std::ptr::null_mut(), Node::as_ptr);
        // SAFETY: the cell is a member of the record (member checked the
        // projection), which lives as long as 'out and is read at 'out or
        // shorter brands; the target is a linked node of brand 'out, which
        // outlives every such read. The brand is invariant, so the token
        // cannot be shortened to a region's brand to accept that region's
        // node.
        unsafe { cell.set(target) }
    }

    /// Stores `target` into the [`OptRefCell`] member `field` names (C++
    /// `body->ctor_initializer = initializer`).
    #[inline(always)]
    pub fn fill_ref<U>(
        &self,
        field: impl for<'h> FnOnce(&'h R) -> &'h OptRefCell<U>,
        target: Option<RefNode<'out, U>>,
    ) {
        let cell = self.member(field);
        let target = target.map_or(std::ptr::null_mut(), RefNode::as_ptr);
        // SAFETY: as in fill_child, for a live immutable `U` of brand 'out.
        unsafe { cell.set(target) }
    }

    /// Stores `target` into the [`OptIdentCell`] member `field` names (C++
    /// `body->reserved_call = current`).
    #[inline(always)]
    pub fn fill_ident<I>(
        &self,
        field: impl for<'h> FnOnce(&'h R) -> &'h OptIdentCell<I>,
        target: Option<&'out I>,
    ) {
        let cell = self.member(field);
        let target = target.map_or(std::ptr::null(), std::ptr::from_ref);
        // SAFETY: as in fill_child: the cell is a member of the record, read
        // at 'out or shorter brands, and the target is an immutable `I` that
        // lives for 'out (the cell's `I` is the declared one: it is invariant).
        unsafe { cell.set(target) }
    }

    /// Stores `list` into the [`ListLinkCell`](super::arena_slice::ListLinkCell)
    /// member `field` names (C++ `parameter->specifiers = simple->specifiers`
    /// for a C identifier-list parameter).
    #[inline(always)]
    pub fn fill_list<U>(
        &self,
        field: impl for<'h> FnOnce(&'h R) -> &'h super::arena_slice::ListLinkCell<U>,
        list: super::arena_slice::ArenaSlice<'out, U>,
    ) {
        let cell = self.member(field);
        // SAFETY: ListLinkCell::set's contract. The cell is a member of the
        // record (member checked the projection), which lives as long as 'out
        // and is read at 'out or shorter brands; `list` is an array of brand
        // 'out with initialized elements, which outlives every such read, and
        // its elements are written only through their own cells. The array
        // the member held before is the draft's (brand 'out or longer) or an
        // earlier fill's (brand 'out), so it stays allocated, in place and
        // unchanged while the record can be read. The brand is invariant, so
        // the token cannot be shortened to a region's brand to accept that
        // region's array.
        unsafe { cell.set(list.as_raw_slice()) }
    }

    /// The token for the [`OptRefCell`] member `field` names, at the
    /// record's brand (C++ `&specifier->attributes`, the `Attribute**` a
    /// list is appended at through its end): for a function that appends
    /// through a [`LateFill`], as a chain's tail does.
    #[inline(always)]
    pub fn member_fill<U>(
        &self,
        field: impl for<'h> FnOnce(&'h R) -> &'h OptRefCell<U>,
    ) -> LateFill<'out, U> {
        let cell = self.member(field);
        // SAFETY: LateFill::from_cell's contract, from this token's. The cell
        // is a member of the record (member checked the projection), which
        // lies in a record published at 'out: its storage lives at least as
        // long as 'out, so it is freed no earlier than any node of 'out the
        // fill may store, and every read of it is at 'out or a shorter brand
        // (what allocation "at 'out exactly" gives the contract: no reader
        // at a longer brand), through the cell, as an `R` is accessed
        // mutably only through its cells.
        unsafe { LateFill::from_cell(cell) }
    }

    /// The member `field` names, checked to lie in the record.
    #[inline(always)]
    fn member<F>(&self, field: impl for<'h> FnOnce(&'h R) -> &'h F) -> &'out F {
        let record: &'out R = self.record();
        let offset = draft_field_offset(record, field);
        // SAFETY: `offset` names an `F` inside the record (draft_field_offset
        // checked the bounds of the projected reference, which is aligned and
        // typed), shared for 'out like the record.
        unsafe {
            &*std::ptr::from_ref(record)
                .cast::<u8>()
                .add(offset)
                .cast::<F>()
        }
    }

    /// The token at a longer brand, for `LiftLateRecord`.
    ///
    /// # Safety
    /// The holder's storage lives for `'to` (its region was kept into
    /// `'to`).
    #[inline(always)]
    pub(crate) unsafe fn lift<'to>(self) -> LateRecord<'to, R> {
        LateRecord {
            record: self.record,
            _brand: PhantomData,
        }
    }
}

impl<R> std::fmt::Debug for LateRecord<'_, R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LateRecord({:p})", self.record)
    }
}

/// Compact initialized prefix of up to `N` linked child pointers paired with
/// `N` copyable category tags and a `u8` count (exact C++ layout of
/// `AmbiguousStmt`'s `readings`, `categories`, `count`).
///
/// Invariant in `C` (the zero-sized `fn(C) -> C` marker, last in the
/// `repr(C)` record so the layout is unchanged): `push_prefix_reading`
/// stores the category through a shared projection to this field, so a
/// covariant `C` would let the projection name the field at a supertype and
/// store a category the declared type reads back too long.
///
/// ```compile_fail,E0597
/// use urc_memory::arena_h::MonotonicArenaStorage;
/// use urc_memory::node::{ChildPrefix, DraftVal, FamilySlot, LocatedBase};
/// struct Fam;
/// type Base = LocatedBase<Fam, u8, u64>;
/// impl FamilySlot<0> for Fam {
///     type Record = Base;
/// }
/// struct Rec {
///     prefix: ChildPrefix<Base, &'static str, 2>,
/// }
/// let mut storage = MonotonicArenaStorage::new();
/// let arena = storage.monotonic();
/// let node = arena.alloc_family_bare::<Fam, 0, u8, u64>(1, 2, 3).unwrap().publish();
/// let mut d = DraftVal::new(Rec { prefix: ChildPrefix::empty() });
/// let leaked: &'static str;
/// {
///     let s = String::from("short-lived category text");
///     d.push_prefix_reading(|r| &r.prefix, node, s.as_str());
///     leaked = d.prefix.category(0);
/// }
/// println!("{leaked}");
/// ```
#[repr(C)]
pub struct ChildPrefix<T, C: Copy, const N: usize> {
    readings: [MaybeUninit<*mut T>; N],
    categories: [MaybeUninit<C>; N],
    count: u8,
    _categories: PhantomData<fn(C) -> C>,
}

impl<T, C: Copy, const N: usize> ChildPrefix<T, C, N> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            readings: [const { MaybeUninit::uninit() }; N],
            categories: [const { MaybeUninit::uninit() }; N],
            count: 0,
            _categories: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn count(&self) -> u8 {
        self.count
    }

    #[inline(always)]
    pub fn reading(&self, index: usize) -> Node<'_, T> {
        if index >= self.count as usize {
            index_out_of_bounds();
        }
        // SAFETY: entries `0..self.count` were initialized with live linked `T`
        // nodes outliving `&self`.
        unsafe { Node::from_ptr(self.readings[index].assume_init()) }
    }

    #[inline(always)]
    pub fn reading_ptr(&self, index: usize) -> *mut T {
        if index >= self.count as usize {
            index_out_of_bounds();
        }
        // SAFETY: entries `0..self.count` are initialized pointers.
        unsafe { self.readings[index].assume_init() }
    }

    #[inline(always)]
    pub fn category(&self, index: usize) -> C {
        if index >= self.count as usize {
            index_out_of_bounds();
        }
        // SAFETY: entries `0..self.count` are initialized `C` values.
        unsafe { self.categories[index].assume_init() }
    }

    /// Replace an existing reading `index < self.count` with a raw linked `T`.
    ///
    /// # Safety
    /// `reading` is a non-null linked `T` outliving every safe read of `self`.
    #[inline(always)]
    pub unsafe fn set_reading_raw(&mut self, index: usize, reading: *mut T) {
        assert!(
            index < self.count as usize,
            "prefix reading index out of range"
        );
        debug_assert!(!reading.is_null());
        self.readings[index].write(reading);
    }

    /// Append a `(reading, category)` pair (panics if `count >= N`).
    ///
    /// # Safety
    /// `reading` is a non-null linked `T` outliving every safe read of `self`.
    #[inline(always)]
    pub unsafe fn push_raw(&mut self, reading: *mut T, category: C) {
        let index = self.count as usize;
        assert!(index < N, "prefix capacity exceeded");
        debug_assert!(!reading.is_null());
        self.readings[index].write(reading);
        self.categories[index].write(category);
        self.count = (index + 1) as u8;
    }
}

impl<T, C: Copy, const N: usize> CppDefault for ChildPrefix<T, C, N> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<T, C: Copy, const N: usize> Zeroed for ChildPrefix<T, C, N> {
    const ZEROED: Self = Self::empty();
}

const _: () = assert!(
    size_of::<ChildPrefix<u8, u8, 4>>() == crate::host_layout(24, 40)
        && align_of::<ChildPrefix<u8, u8, 4>>() == size_of::<usize>()
);

#[cold]
#[inline(never)]
fn field_outside_draft() -> ! {
    panic!("projected field must lie inside draft record")
}

#[inline(always)]
pub(crate) fn draft_field_offset<T, F>(
    holder: &T,
    field: impl for<'h> FnOnce(&'h T) -> &'h F,
) -> usize {
    const {
        assert!(
            size_of::<T>() >= size_of::<F>(),
            "draft record too small for projected field"
        );
    }
    let base = std::ptr::from_ref(holder).addr();
    let addr = std::ptr::from_ref(field(holder)).addr();
    let offset = addr.wrapping_sub(base);
    // `holder` is a valid non-wrapping object of size `size_of::<T>()` and
    // `&F` is non-null (`addr >= 1`), so `addr < base` implies
    // `addr.wrapping_sub(base) >= 1 + size_of::<T>() > size_of::<T>() - size_of::<F>()`.
    if offset > size_of::<T>() - size_of::<F>() {
        field_outside_draft();
    }
    offset
}

/// The offset of `member` inside `holder`; a member outside it is refused.
#[inline(always)]
pub(crate) fn member_offset<T, F>(holder: &T, member: &F) -> usize {
    const {
        assert!(
            size_of::<T>() >= size_of::<F>(),
            "record too small for projected member"
        );
    }
    let offset = std::ptr::from_ref(member)
        .addr()
        .wrapping_sub(std::ptr::from_ref(holder).addr());
    // As in `draft_field_offset`: a member below `holder` wraps above the bound.
    if offset > size_of::<T>() - size_of::<F>() {
        field_outside_draft();
    }
    offset
}

mod copy_link_sealed {
    pub trait Sealed {}
}

/// A link member that a [`DraftCopy`] copy takes from its source record.
///
/// Sealed: implemented only here, for the leaf's lifetime-erased link members
/// (`Child`, `OptChild`, `OptRef`, the late-filled `OptRefCell` and
/// `OptChildCell`, `OptIdent`, `SpellingLink`, `Link`,
/// `ValueLink`, `IdentityLink`, `CStrLink`, the list and slice links, a
/// `ChildPrefix`, a `TaggedPtr` whose head is `Copy`, a `PackedCellSlice` whose
/// `aux` is `Copy`, a `TaggedWordCell` of `Cell`s of `Copy` heads, an
/// `IndexOrMember`). Such a member is never handed to safe code by value,
/// because a free copy could outlive the tree it points into; only these copies
/// duplicate one, and they place the duplicate straight into a record of a
/// scope that the source outlives.
///
/// A late-filled cell ([`OptRefCell`], [`OptChildCell`],
/// [`ListLinkCell`](super::arena_slice::ListLinkCell)) is copied as the
/// value it holds at the copy, as C++ copies the pointer: a later store into
/// the source (through its [`LateFill`] or [`LateRecord`] token, which names
/// the source's member only) does not reach the copy, and the copy's own cell
/// is stored into only by unsafe code under the cell's `set` contract.
///
/// Not here: a `SameArenaLink` (its target must lie in its holder's arena),
/// an `ExtTag` (an extended tag claims an allocation the copy does not have),
/// and any member that owns something.
///
/// # Contract (for the implementations here)
/// - The type has no drop glue and owns nothing, and its bytes, duplicated
///   from a record that is live for `'src`, form a valid member of a record
///   that safe code can reach for no longer than `'out` (`'src: 'out`): every
///   target it names outlives the record it is copied into, as it outlived the
///   source, and nothing about it depends on where the holding record lies.
/// - Exact type: the type is invariant in every parameter (the table below),
///   so a `&M` that a projection returns is a member declared as exactly `M`
///   (or as a type with exactly `M`'s values), never a member of another type
///   viewed at a supertype.
/// - No partner: wherever safe code can reach an `M` by reference, its
///   container asks nothing of it but to be a valid `M`. A leaf type that ties
///   a member to another one exposes that member only as a type that is not a
///   `CopyLink`: a [`PairedOptChildListCell`](super::arena_slice::PairedOptChildListCell)'s
///   elements, whose designator array is as long as they are, are a
///   [`PairedElements`](super::arena_slice::PairedElements); and a
///   [`TaggedPtr`]'s head, reached by `Deref`, decides its arm from the plain
///   members it declares ([`TaggedHead`]), which may not lie inside a member
///   that holds a pointer (a link, a list, a slice, a tagged pointer of any
///   kind; every `CopyLink` is one), since [`LinkCopy::link`] and
///   [`LinkCopy::tagged`] may later write such a member inside the head
///   ([`TaggedHead`] states this requirement on declarations, which the leaf
///   does not enforce: finding S-N5, open).
///
/// # Variance
/// Each parameter, and what makes the type invariant in it (each one is pinned
/// by a compile-fail test in this module's doctests):
///
/// | Type | Parameters | Invariant through |
/// |---|---|---|
/// | `Child`, `OptChild`, `OptRef` | `T` | `*mut T` |
/// | `OptRefCell`, `OptChildCell` | `T` | `Cell<*mut T>` |
/// | `OptIdent` | `I` | `fn(I) -> I` marker |
/// | `SpellingLink`, `CStrLink` | none | |
/// | `Link` | `T`, `K` | `Cell<*mut T>`, `fn(K) -> K` marker |
/// | `ValueLink` | `T` | `fn(T) -> T` marker |
/// | `ValueLink` | `K` | a `CopyLink` only for `reach::ByTarget` and `reach::Narrow`, which no other type is a subtype of |
/// | `IdentityLink` | `T` | its `Link` |
/// | `ListLink`, `ChildList`, `OptChildList`, `OptRefList` | `T` / `E` | `Slice`'s `*mut` |
/// | `OptChildListCell`, `LocatedChildList` | `E` | `Cell` |
/// | `ListLinkCell` | `T` | `Cell` |
/// | `PairedOptChildListCell` | `E`, `D` | `Cell`s |
/// | `EitherSlice` | `A`, `B` | `*mut A`, `*mut B` markers |
/// | `CountedByteLink` | `A`, `B` | `fn(A) -> A`, `fn(B) -> B` markers |
/// | `IndexOrMember` | `I`, `E` | `*mut I`, `*mut E` markers |
/// | `PackedCellSlice` | `T`, `Aux` | `Cell<*const T>`, `fn(Aux) -> Aux` marker |
/// | `ChildPrefix` | `T`, `C` | `*mut T`, `fn(C) -> C` marker |
/// | `TaggedPtr` | `H`, `A`, `N1`..`N4` | `fn(H) -> H`, `*mut` arm markers |
/// | `TaggedWordCell` | heads, tail | a `CopyLink` only for `Cell` heads and tail |
/// | `TaggedWordCell` | `N0`, `P0`..`P7`, `G0` | `*mut` arm markers |
pub trait CopyLink: copy_link_sealed::Sealed {}

/// The compile-fail pins of [`CopyLink`]'s variance table. Every parameter
/// (`ValueLink`'s `T` once per kind) has two: "long to short" passes the type
/// at `'static` where a local borrow's lifetime is wanted, so it compiles
/// exactly when the type is covariant in that parameter, and "short to long"
/// passes it at a local borrow's lifetime where `'static` is wanted, so it
/// compiles exactly when the type is contravariant in it; an invariant type
/// fails both with E0597 (the local does not live long enough). One parameter
/// of each type also has a higher-ranked pair, `for<'a> fn(&'a ())` against
/// its subtype-related `fn(&'static ())` in both directions, which an
/// invariant type refuses with E0308.
///
/// Child T, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::Child;
/// fn same<'x>(_: &Child<&'x ()>, _: &'x ()) {}
/// fn pin(long: &Child<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// Child T, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::Child;
/// fn want(_: &Child<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x Child<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// OptChild T, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::OptChild;
/// fn same<'x>(_: &OptChild<&'x ()>, _: &'x ()) {}
/// fn pin(long: &OptChild<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// OptChild T, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::OptChild;
/// fn want(_: &OptChild<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x OptChild<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// OptRef T, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::OptRef;
/// fn same<'x>(_: &OptRef<&'x ()>, _: &'x ()) {}
/// fn pin(long: &OptRef<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// OptRef T, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::OptRef;
/// fn want(_: &OptRef<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x OptRef<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// OptRefCell T, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::OptRefCell;
/// fn same<'x>(_: &OptRefCell<&'x ()>, _: &'x ()) {}
/// fn pin(long: &OptRefCell<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// OptRefCell T, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::OptRefCell;
/// fn want(_: &OptRefCell<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x OptRefCell<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// OptChildCell T, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::OptChildCell;
/// fn same<'x>(_: &OptChildCell<&'x ()>, _: &'x ()) {}
/// fn pin(long: &OptChildCell<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// OptChildCell T, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::OptChildCell;
/// fn want(_: &OptChildCell<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x OptChildCell<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// OptIdent I, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::OptIdent;
/// fn same<'x>(_: &OptIdent<&'x ()>, _: &'x ()) {}
/// fn pin(long: &OptIdent<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// OptIdent I, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::OptIdent;
/// fn want(_: &OptIdent<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x OptIdent<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// Link T, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::Link;
/// fn same<'x>(_: &Link<&'x ()>, _: &'x ()) {}
/// fn pin(long: &Link<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// Link T, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::Link;
/// fn want(_: &Link<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x Link<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// Link K, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::Link;
/// fn same<'x>(_: &Link<u64, &'x ()>, _: &'x ()) {}
/// fn pin(long: &Link<u64, &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// Link K, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::Link;
/// fn want(_: &Link<u64, &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x Link<u64, &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// ValueLink T, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::ValueLink;
/// fn same<'x>(_: &ValueLink<&'x ()>, _: &'x ()) {}
/// fn pin(long: &ValueLink<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// ValueLink T, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::ValueLink;
/// fn want(_: &ValueLink<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x ValueLink<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// ValueLink<_, Narrow> T, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::{reach, ValueLink};
/// fn same<'x>(_: &ValueLink<&'x (), reach::Narrow>, _: &'x ()) {}
/// fn pin(long: &ValueLink<&'static (), reach::Narrow>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// ValueLink<_, Narrow> T, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::{reach, ValueLink};
/// fn want(_: &ValueLink<&'static (), reach::Narrow>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x ValueLink<&'x (), reach::Narrow>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// IdentityLink T, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::IdentityLink;
/// fn same<'x>(_: &IdentityLink<&'x ()>, _: &'x ()) {}
/// fn pin(long: &IdentityLink<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// IdentityLink T, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::IdentityLink;
/// fn want(_: &IdentityLink<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x IdentityLink<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// ListLink T, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::ListLink;
/// fn same<'x>(_: &ListLink<&'x ()>, _: &'x ()) {}
/// fn pin(long: &ListLink<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// ListLink T, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::ListLink;
/// fn want(_: &ListLink<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x ListLink<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// ListLinkCell T, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::ListLinkCell;
/// fn same<'x>(_: &ListLinkCell<&'x ()>, _: &'x ()) {}
/// fn pin(long: &ListLinkCell<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// ListLinkCell T, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::ListLinkCell;
/// fn want(_: &ListLinkCell<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x ListLinkCell<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// ChildList E, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::ChildList;
/// fn same<'x>(_: &ChildList<&'x ()>, _: &'x ()) {}
/// fn pin(long: &ChildList<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// ChildList E, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::ChildList;
/// fn want(_: &ChildList<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x ChildList<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// OptChildList E, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::OptChildList;
/// fn same<'x>(_: &OptChildList<&'x ()>, _: &'x ()) {}
/// fn pin(long: &OptChildList<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// OptChildList E, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::OptChildList;
/// fn want(_: &OptChildList<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x OptChildList<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// OptRefList E, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::OptRefList;
/// fn same<'x>(_: &OptRefList<&'x ()>, _: &'x ()) {}
/// fn pin(long: &OptRefList<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// OptRefList E, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::OptRefList;
/// fn want(_: &OptRefList<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x OptRefList<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// OptChildListCell E, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::OptChildListCell;
/// fn same<'x>(_: &OptChildListCell<&'x ()>, _: &'x ()) {}
/// fn pin(long: &OptChildListCell<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// OptChildListCell E, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::OptChildListCell;
/// fn want(_: &OptChildListCell<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x OptChildListCell<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// PairedOptChildListCell E, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::PairedOptChildListCell;
/// fn same<'x>(_: &PairedOptChildListCell<&'x (), u16>, _: &'x ()) {}
/// fn pin(long: &PairedOptChildListCell<&'static (), u16>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// PairedOptChildListCell E, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::PairedOptChildListCell;
/// fn want(_: &PairedOptChildListCell<&'static (), u16>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x PairedOptChildListCell<&'x (), u16>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// PairedOptChildListCell D, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::PairedOptChildListCell;
/// fn same<'x>(_: &PairedOptChildListCell<u64, &'x ()>, _: &'x ()) {}
/// fn pin(long: &PairedOptChildListCell<u64, &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// PairedOptChildListCell D, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::PairedOptChildListCell;
/// fn want(_: &PairedOptChildListCell<u64, &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x PairedOptChildListCell<u64, &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// LocatedChildList E, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::LocatedChildList;
/// fn same<'x>(_: &LocatedChildList<&'x ()>, _: &'x ()) {}
/// fn pin(long: &LocatedChildList<&'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// LocatedChildList E, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::LocatedChildList;
/// fn want(_: &LocatedChildList<&'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x LocatedChildList<&'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// EitherSlice A, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::EitherSlice;
/// fn same<'x>(_: &EitherSlice<&'x (), u8>, _: &'x ()) {}
/// fn pin(long: &EitherSlice<&'static (), u8>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// EitherSlice A, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::EitherSlice;
/// fn want(_: &EitherSlice<&'static (), u8>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x EitherSlice<&'x (), u8>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// EitherSlice B, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::EitherSlice;
/// fn same<'x>(_: &EitherSlice<u8, &'x ()>, _: &'x ()) {}
/// fn pin(long: &EitherSlice<u8, &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// EitherSlice B, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::EitherSlice;
/// fn want(_: &EitherSlice<u8, &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x EitherSlice<u8, &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// CountedByteLink A, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::CountedByteLink;
/// fn same<'x>(_: &CountedByteLink<&'x (), u8>, _: &'x ()) {}
/// fn pin(long: &CountedByteLink<&'static (), u8>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// CountedByteLink A, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::CountedByteLink;
/// fn want(_: &CountedByteLink<&'static (), u8>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x CountedByteLink<&'x (), u8>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// CountedByteLink B, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::CountedByteLink;
/// fn same<'x>(_: &CountedByteLink<u8, &'x ()>, _: &'x ()) {}
/// fn pin(long: &CountedByteLink<u8, &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// CountedByteLink B, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::CountedByteLink;
/// fn want(_: &CountedByteLink<u8, &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x CountedByteLink<u8, &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// IndexOrMember I, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::IndexOrMember;
/// fn same<'x>(_: &IndexOrMember<&'x (), u32>, _: &'x ()) {}
/// fn pin(long: &IndexOrMember<&'static (), u32>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// IndexOrMember I, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::IndexOrMember;
/// fn want(_: &IndexOrMember<&'static (), u32>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x IndexOrMember<&'x (), u32>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// IndexOrMember E, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::IndexOrMember;
/// fn same<'x>(_: &IndexOrMember<u32, &'x ()>, _: &'x ()) {}
/// fn pin(long: &IndexOrMember<u32, &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// IndexOrMember E, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::IndexOrMember;
/// fn want(_: &IndexOrMember<u32, &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x IndexOrMember<u32, &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// PackedCellSlice T, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::PackedCellSlice;
/// fn same<'x>(_: &PackedCellSlice<&'x (), u32>, _: &'x ()) {}
/// fn pin(long: &PackedCellSlice<&'static (), u32>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// PackedCellSlice T, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::PackedCellSlice;
/// fn want(_: &PackedCellSlice<&'static (), u32>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x PackedCellSlice<&'x (), u32>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// PackedCellSlice Aux, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::PackedCellSlice;
/// fn same<'x>(_: &PackedCellSlice<u32, &'x ()>, _: &'x ()) {}
/// fn pin(long: &PackedCellSlice<u32, &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// PackedCellSlice Aux, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::PackedCellSlice;
/// fn want(_: &PackedCellSlice<u32, &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x PackedCellSlice<u32, &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// ChildPrefix T, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::ChildPrefix;
/// fn same<'x>(_: &ChildPrefix<&'x (), u8, 2>, _: &'x ()) {}
/// fn pin(long: &ChildPrefix<&'static (), u8, 2>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// ChildPrefix T, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::ChildPrefix;
/// fn want(_: &ChildPrefix<&'static (), u8, 2>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x ChildPrefix<&'x (), u8, 2>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// ChildPrefix C, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::ChildPrefix;
/// fn same<'x>(_: &ChildPrefix<u64, &'x (), 2>, _: &'x ()) {}
/// fn pin(long: &ChildPrefix<u64, &'static (), 2>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// ChildPrefix C, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::ChildPrefix;
/// fn want(_: &ChildPrefix<u64, &'static (), 2>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x ChildPrefix<u64, &'x (), 2>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedPtr H, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn same<'x>(_: &TaggedPtr<Hd<'x>, u8>, _: &'x ()) {}
/// fn pin(long: &TaggedPtr<Hd<'static>, u8>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedPtr H, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn want(_: &TaggedPtr<Hd<'static>, u8>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedPtr<Hd<'x>, u8>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedPtr A, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn same<'x>(_: &TaggedPtr<Hd<'static>, &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedPtr<Hd<'static>, &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedPtr A, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn want(_: &TaggedPtr<Hd<'static>, &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedPtr<Hd<'static>, &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedPtr N1, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn same<'x>(_: &TaggedPtr<Hd<'static>, u8, &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedPtr<Hd<'static>, u8, &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedPtr N1, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn want(_: &TaggedPtr<Hd<'static>, u8, &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedPtr<Hd<'static>, u8, &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedPtr N2, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn same<'x>(_: &TaggedPtr<Hd<'static>, u8, u8, &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedPtr<Hd<'static>, u8, u8, &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedPtr N2, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn want(_: &TaggedPtr<Hd<'static>, u8, u8, &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedPtr<Hd<'static>, u8, u8, &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedPtr N3, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn same<'x>(_: &TaggedPtr<Hd<'static>, u8, u8, u8, &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedPtr<Hd<'static>, u8, u8, u8, &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedPtr N3, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn want(_: &TaggedPtr<Hd<'static>, u8, u8, u8, &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedPtr<Hd<'static>, u8, u8, u8, &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedPtr N4, long to short:
/// ```compile_fail,E0597
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn same<'x>(_: &TaggedPtr<Hd<'static>, u8, u8, u8, u8, &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedPtr<Hd<'static>, u8, u8, u8, u8, &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedPtr N4, short to long:
/// ```compile_fail,E0597
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn want(_: &TaggedPtr<Hd<'static>, u8, u8, u8, u8, &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedPtr<Hd<'static>, u8, u8, u8, u8, &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedWordCell H0, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn same<'x>(_: &TaggedWordCell<Cell<&'x ()>, Cell<u8>, Cell<u32>>, _: &'x ()) {}
/// fn pin(long: &TaggedWordCell<Cell<&'static ()>, Cell<u8>, Cell<u32>>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedWordCell H0, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn want(_: &TaggedWordCell<Cell<&'static ()>, Cell<u8>, Cell<u32>>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedWordCell<Cell<&'x ()>, Cell<u8>, Cell<u32>>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedWordCell H1, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn same<'x>(_: &TaggedWordCell<Cell<u8>, Cell<&'x ()>, Cell<u32>>, _: &'x ()) {}
/// fn pin(long: &TaggedWordCell<Cell<u8>, Cell<&'static ()>, Cell<u32>>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedWordCell H1, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn want(_: &TaggedWordCell<Cell<u8>, Cell<&'static ()>, Cell<u32>>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedWordCell<Cell<u8>, Cell<&'x ()>, Cell<u32>>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedWordCell Tail, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn same<'x>(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<&'x ()>>, _: &'x ()) {}
/// fn pin(long: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<&'static ()>>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedWordCell Tail, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn want(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<&'static ()>>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedWordCell<Cell<u8>, Cell<u8>, Cell<&'x ()>>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedWordCell N0, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn same<'x>(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedWordCell N0, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn want(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedWordCell P0, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn same<'x>(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedWordCell P0, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn want(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedWordCell P1, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn same<'x>(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedWordCell P1, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn want(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedWordCell P2, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn same<'x>(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedWordCell P2, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn want(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedWordCell P3, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn same<'x>(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedWordCell P3, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn want(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedWordCell P4, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn same<'x>(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedWordCell P4, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn want(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedWordCell P5, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn same<'x>(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedWordCell P5, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn want(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedWordCell P6, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn same<'x>(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), (), &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), (), &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedWordCell P6, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn want(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), (), &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), (), &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedWordCell P7, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn same<'x>(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), (), (), &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), (), (), &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedWordCell P7, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn want(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), (), (), &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), (), (), &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// TaggedWordCell G0, long to short:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn same<'x>(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), (), (), (), &'x ()>, _: &'x ()) {}
/// fn pin(long: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), (), (), (), &'static ()>) {
///     let local = ();
///     same(long, &local);
/// }
/// ```
/// TaggedWordCell G0, short to long:
/// ```compile_fail,E0597
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn want(_: &TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), (), (), (), &'static ()>) {}
/// fn pin(short: for<'x> fn(&'x ()) -> &'x TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), (), (), (), (), (), (), (), (), &'x ()>) {
///     let local = ();
///     want(short(&local));
/// }
/// ```
/// Child T, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::node::Child;
/// fn pin<'r>(v: &'r Child<for<'a> fn(&'a ())>) -> &'r Child<fn(&'static ())> {
///     v
/// }
/// ```
/// Child T, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::node::Child;
/// fn pin<'r>(v: &'r Child<fn(&'static ())>) -> &'r Child<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// OptChild T, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::node::OptChild;
/// fn pin<'r>(v: &'r OptChild<for<'a> fn(&'a ())>) -> &'r OptChild<fn(&'static ())> {
///     v
/// }
/// ```
/// OptChild T, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::node::OptChild;
/// fn pin<'r>(v: &'r OptChild<fn(&'static ())>) -> &'r OptChild<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// OptRef T, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::node::OptRef;
/// fn pin<'r>(v: &'r OptRef<for<'a> fn(&'a ())>) -> &'r OptRef<fn(&'static ())> {
///     v
/// }
/// ```
/// OptRef T, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::node::OptRef;
/// fn pin<'r>(v: &'r OptRef<fn(&'static ())>) -> &'r OptRef<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// OptRefCell T, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::node::OptRefCell;
/// fn pin<'r>(v: &'r OptRefCell<for<'a> fn(&'a ())>) -> &'r OptRefCell<fn(&'static ())> {
///     v
/// }
/// ```
/// OptRefCell T, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::node::OptRefCell;
/// fn pin<'r>(v: &'r OptRefCell<fn(&'static ())>) -> &'r OptRefCell<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// OptChildCell T, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::node::OptChildCell;
/// fn pin<'r>(v: &'r OptChildCell<for<'a> fn(&'a ())>) -> &'r OptChildCell<fn(&'static ())> {
///     v
/// }
/// ```
/// OptChildCell T, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::node::OptChildCell;
/// fn pin<'r>(v: &'r OptChildCell<fn(&'static ())>) -> &'r OptChildCell<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// OptIdent I, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::node::OptIdent;
/// fn pin<'r>(v: &'r OptIdent<for<'a> fn(&'a ())>) -> &'r OptIdent<fn(&'static ())> {
///     v
/// }
/// ```
/// OptIdent I, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::node::OptIdent;
/// fn pin<'r>(v: &'r OptIdent<fn(&'static ())>) -> &'r OptIdent<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// Link T, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_link::Link;
/// fn pin<'r>(v: &'r Link<for<'a> fn(&'a ())>) -> &'r Link<fn(&'static ())> {
///     v
/// }
/// ```
/// Link T, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_link::Link;
/// fn pin<'r>(v: &'r Link<fn(&'static ())>) -> &'r Link<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// ValueLink T, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_link::ValueLink;
/// fn pin<'r>(v: &'r ValueLink<for<'a> fn(&'a ())>) -> &'r ValueLink<fn(&'static ())> {
///     v
/// }
/// ```
/// ValueLink T, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_link::ValueLink;
/// fn pin<'r>(v: &'r ValueLink<fn(&'static ())>) -> &'r ValueLink<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// ValueLink<_, Narrow> T, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_link::{reach, ValueLink};
/// fn pin<'r>(v: &'r ValueLink<for<'a> fn(&'a ()), reach::Narrow>) -> &'r ValueLink<fn(&'static ()), reach::Narrow> {
///     v
/// }
/// ```
/// ValueLink<_, Narrow> T, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_link::{reach, ValueLink};
/// fn pin<'r>(v: &'r ValueLink<fn(&'static ()), reach::Narrow>) -> &'r ValueLink<for<'a> fn(&'a ()), reach::Narrow> {
///     v
/// }
/// ```
/// IdentityLink T, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_link::IdentityLink;
/// fn pin<'r>(v: &'r IdentityLink<for<'a> fn(&'a ())>) -> &'r IdentityLink<fn(&'static ())> {
///     v
/// }
/// ```
/// IdentityLink T, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_link::IdentityLink;
/// fn pin<'r>(v: &'r IdentityLink<fn(&'static ())>) -> &'r IdentityLink<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// ListLink T, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::ListLink;
/// fn pin<'r>(v: &'r ListLink<for<'a> fn(&'a ())>) -> &'r ListLink<fn(&'static ())> {
///     v
/// }
/// ```
/// ListLink T, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::ListLink;
/// fn pin<'r>(v: &'r ListLink<fn(&'static ())>) -> &'r ListLink<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// ListLinkCell T, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::ListLinkCell;
/// fn pin<'r>(v: &'r ListLinkCell<for<'a> fn(&'a ())>) -> &'r ListLinkCell<fn(&'static ())> {
///     v
/// }
/// ```
/// ListLinkCell T, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::ListLinkCell;
/// fn pin<'r>(v: &'r ListLinkCell<fn(&'static ())>) -> &'r ListLinkCell<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// ChildList E, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::ChildList;
/// fn pin<'r>(v: &'r ChildList<for<'a> fn(&'a ())>) -> &'r ChildList<fn(&'static ())> {
///     v
/// }
/// ```
/// ChildList E, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::ChildList;
/// fn pin<'r>(v: &'r ChildList<fn(&'static ())>) -> &'r ChildList<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// OptChildList E, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::OptChildList;
/// fn pin<'r>(v: &'r OptChildList<for<'a> fn(&'a ())>) -> &'r OptChildList<fn(&'static ())> {
///     v
/// }
/// ```
/// OptChildList E, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::OptChildList;
/// fn pin<'r>(v: &'r OptChildList<fn(&'static ())>) -> &'r OptChildList<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// OptRefList E, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::OptRefList;
/// fn pin<'r>(v: &'r OptRefList<for<'a> fn(&'a ())>) -> &'r OptRefList<fn(&'static ())> {
///     v
/// }
/// ```
/// OptRefList E, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::OptRefList;
/// fn pin<'r>(v: &'r OptRefList<fn(&'static ())>) -> &'r OptRefList<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// OptChildListCell E, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::OptChildListCell;
/// fn pin<'r>(v: &'r OptChildListCell<for<'a> fn(&'a ())>) -> &'r OptChildListCell<fn(&'static ())> {
///     v
/// }
/// ```
/// OptChildListCell E, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::OptChildListCell;
/// fn pin<'r>(v: &'r OptChildListCell<fn(&'static ())>) -> &'r OptChildListCell<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// PairedOptChildListCell E, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::PairedOptChildListCell;
/// fn pin<'r>(v: &'r PairedOptChildListCell<for<'a> fn(&'a ()), u16>) -> &'r PairedOptChildListCell<fn(&'static ()), u16> {
///     v
/// }
/// ```
/// PairedOptChildListCell E, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::PairedOptChildListCell;
/// fn pin<'r>(v: &'r PairedOptChildListCell<fn(&'static ()), u16>) -> &'r PairedOptChildListCell<for<'a> fn(&'a ()), u16> {
///     v
/// }
/// ```
/// LocatedChildList E, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::LocatedChildList;
/// fn pin<'r>(v: &'r LocatedChildList<for<'a> fn(&'a ())>) -> &'r LocatedChildList<fn(&'static ())> {
///     v
/// }
/// ```
/// LocatedChildList E, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::LocatedChildList;
/// fn pin<'r>(v: &'r LocatedChildList<fn(&'static ())>) -> &'r LocatedChildList<for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// EitherSlice A, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::EitherSlice;
/// fn pin<'r>(v: &'r EitherSlice<for<'a> fn(&'a ()), u8>) -> &'r EitherSlice<fn(&'static ()), u8> {
///     v
/// }
/// ```
/// EitherSlice A, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::EitherSlice;
/// fn pin<'r>(v: &'r EitherSlice<fn(&'static ()), u8>) -> &'r EitherSlice<for<'a> fn(&'a ()), u8> {
///     v
/// }
/// ```
/// CountedByteLink A, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::CountedByteLink;
/// fn pin<'r>(v: &'r CountedByteLink<for<'a> fn(&'a ()), u8>) -> &'r CountedByteLink<fn(&'static ()), u8> {
///     v
/// }
/// ```
/// CountedByteLink A, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::CountedByteLink;
/// fn pin<'r>(v: &'r CountedByteLink<fn(&'static ()), u8>) -> &'r CountedByteLink<for<'a> fn(&'a ()), u8> {
///     v
/// }
/// ```
/// IndexOrMember I, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::node::IndexOrMember;
/// fn pin<'r>(v: &'r IndexOrMember<for<'a> fn(&'a ()), u32>) -> &'r IndexOrMember<fn(&'static ()), u32> {
///     v
/// }
/// ```
/// IndexOrMember I, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::node::IndexOrMember;
/// fn pin<'r>(v: &'r IndexOrMember<fn(&'static ()), u32>) -> &'r IndexOrMember<for<'a> fn(&'a ()), u32> {
///     v
/// }
/// ```
/// PackedCellSlice T, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::PackedCellSlice;
/// fn pin<'r>(v: &'r PackedCellSlice<for<'a> fn(&'a ()), u32>) -> &'r PackedCellSlice<fn(&'static ()), u32> {
///     v
/// }
/// ```
/// PackedCellSlice T, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::PackedCellSlice;
/// fn pin<'r>(v: &'r PackedCellSlice<fn(&'static ()), u32>) -> &'r PackedCellSlice<for<'a> fn(&'a ()), u32> {
///     v
/// }
/// ```
/// ChildPrefix T, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::node::ChildPrefix;
/// fn pin<'r>(v: &'r ChildPrefix<for<'a> fn(&'a ()), u8, 2>) -> &'r ChildPrefix<fn(&'static ()), u8, 2> {
///     v
/// }
/// ```
/// ChildPrefix T, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::node::ChildPrefix;
/// fn pin<'r>(v: &'r ChildPrefix<fn(&'static ()), u8, 2>) -> &'r ChildPrefix<for<'a> fn(&'a ()), u8, 2> {
///     v
/// }
/// ```
/// TaggedPtr A, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn pin<'r>(v: &'r TaggedPtr<Hd<'static>, for<'a> fn(&'a ())>) -> &'r TaggedPtr<Hd<'static>, fn(&'static ())> {
///     v
/// }
/// ```
/// TaggedPtr A, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::node::{HeadArms, TaggedHead, TaggedPtr};
/// struct Hd<'x>(&'x ());
/// impl TaggedHead for Hd<'_> {
///     const ARMS: HeadArms = HeadArms::NONE;
/// }
/// fn pin<'r>(v: &'r TaggedPtr<Hd<'static>, fn(&'static ())>) -> &'r TaggedPtr<Hd<'static>, for<'a> fn(&'a ())> {
///     v
/// }
/// ```
/// TaggedWordCell N0, higher-ranked to `'static`:
/// ```compile_fail,E0308
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn pin<'r>(v: &'r TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, for<'a> fn(&'a ())>) -> &'r TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, fn(&'static ())> {
///     v
/// }
/// ```
/// TaggedWordCell N0, `'static` to higher-ranked:
/// ```compile_fail,E0308
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// fn pin<'r>(v: &'r TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, fn(&'static ())>) -> &'r TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, for<'a> fn(&'a ())> {
///     v
/// }
/// ```
///
/// And a value link of any other kind is not a `CopyLink`:
/// ```compile_fail,E0277
/// use urc_memory::arena_link::ValueLink;
/// use urc_memory::node::{DraftCopy, LinkCopy};
/// struct R { v: ValueLink<u64, &'static ()> }
/// impl DraftCopy for R {
///     fn copy_plain(src: &Self) -> Self { R { v: src.v } }
///     fn copy_links(links: &mut LinkCopy<'_, Self>) { links.link(|r| &r.v); }
/// }
/// ```
#[cfg(doctest)]
pub struct CopyLinkVariancePins;

/// A record that a draft copies member by member, in place of the byte copy
/// the C++ makes: [`DraftVal::copy_of`] and [`DraftVal::draft_copy`],
/// `DiscardArena::copy_node`/`copy_ref`/`copy_slice`/`alloc_copied_slice`/
/// `copy_drafts`, `MonotonicArena::copy_drafts`.
///
/// # How a copy is made
/// 1. [`copy_plain`](Self::copy_plain) builds a `Self` in safe code: every
///    plain member from `src`, every link member as its null value
///    (`OptChild::null()`, `Link::null()`, `ListLink::none()`,
///    `TaggedPtr::new_empty(head)`, …), every embedded record by its own
///    `copy_plain`.
/// 2. [`copy_links`](Self::copy_links) names each link member with
///    [`LinkCopy::link`], each embedded record that holds links with
///    [`LinkCopy::record`], and each tagged pointer whose head is not `Copy`
///    with [`LinkCopy::tagged`]. For each, the leaf calls the projection on
///    `src` and on the copy, refuses (panics on) a result that does not lie
///    inside the record it was called on, and overwrites the copy's member
///    with a duplicate of the source's.
/// 3. The leaf moves the copy into a draft, or into fresh arena storage, of a
///    scope `'out` that the source's `'src` outlives.
///
/// # Why every implementation is sound
/// Short of a step that writes into a tagged head after its check (below), a
/// wrong implementation can only produce a wrong copy (a member that differs
/// from `src`, a link left null or taken from another member of the same
/// type):
/// - The copy is a value safe code built (step 1) in which some members of a
///   [`CopyLink`] type were replaced by members of the same type duplicated
///   from a record that outlives the copy's scope (step 2). That keeps it a
///   valid `Self`, and `CopyLink`'s contract makes each duplicate valid where
///   it is placed.
/// - Safe code never holds a duplicated link: links are neither `Copy` nor
///   `Clone`, `copy_plain` gets `src` by reference (moving a link out of it is
///   E0507), and the duplicates exist only inside the leaf, between the read
///   from `src` and the write into the copy.
/// - A projection is any closure from `&S` to `&M`: a field path, an enum
///   variant's field, a `OnceCell`'s contents, or a reference to something
///   else entirely (a `static`, another record, the source when called on the
///   copy). A result outside the record is refused. A result inside is a
///   place of the record that holds a valid `M` and asks nothing more of it:
///   declared as exactly `M`, not viewed at a supertype (`CopyLink` types are
///   invariant in every parameter), and not one half of a pair the record's
///   type keeps in step (`CopyLink`'s no-partner clause). So the value read
///   from the source is a valid `M`, and overwriting the copy's place with it
///   keeps the record valid. A projection that answers differently on its two
///   calls, or a member named twice, only makes a wrong copy.
/// - A tagged pointer's payload is copied ([`LinkCopy::tagged`]) only after
///   its copied head is checked to select the source's arm. A later step may
///   still write into that head through `Deref` (a `link`, a `tagged` of a
///   tagged pointer nested in it, a projection's write to a cell). The arm
///   reads only the plain `bool`, `u8` and `u32` members [`TaggedHead`]
///   declares, which a link, a payload or a cell's contents never is. A
///   declaration must name no member nested in a link member of the head (the
///   head of a tagged pointer with a `Copy` head, a packed slice's `aux`),
///   which a later `link` of that member would rewrite over the copied
///   payload: [`TaggedHead`] states that requirement, which the leaf does not
///   enforce (finding S-N5, open).
/// - A place inside a [`DraftVal`] nested in the record is governed by that
///   draft's own scope, which may be longer than the copy's (a
///   `DraftVal<'static, _>` member); the copy may write a link of `'src` into
///   it. So a draft reached by shared reference vouches for its links only
///   for that borrow, which the record's own scope covers: what takes a
///   draft's links at its full scope ([`DraftVal::draft_copy`],
///   [`DraftVal::as_view`], `copy_drafts`, `copy_link_drafts`, the
///   `InArena::copy_*_from_draft` setters) takes the draft by value or by
///   unique reference, and a draft nested in a copy is never reachable that
///   way: `DraftVal` has no `DerefMut`, and the containers of copies lend
///   `&mut DraftVal` of the whole record only.
/// - A record with drop glue has no copy (a compile-time assertion); this
///   also excludes the entity records, whose sealed marker has a destructor.
///   A record that owns through a `ManuallyDrop` or a `Cell` cannot be
///   duplicated: its owning member is not a `CopyLink`, so `copy_plain` must
///   build it (or move the source's out through the `Cell`, which is a move).
/// - A copied record whose kind does not match its type is refused when the
///   draft is published (`DraftNode::publish_derived` re-checks the kind).
/// - An `ExtTag` is neither `Copy` nor a `CopyLink`: `copy_plain` can only
///   write `ExtTag::new_base`, which refuses the extended tag, so a copy is a
///   base record, never one that claims an extra block it was not given.
/// - A `Child` member cannot be built by safe code (no safe constructor, not
///   `Copy`, no null): a record holding one has no `DraftCopy`, since its
///   `copy_plain` could not return it. A record that is its base followed by
///   one `Child` is copied by `DiscardArena::copy_node_with_child` instead.
/// - A `SameArenaLink` is not a `CopyLink`: `copy_plain` writes it null, and
///   the caller sets it through a handle of the arena the copy is published
///   in (`DraftVal::set_same_link`).
/// - A `Copy` record is its own `DraftCopy` (the blanket implementation below),
///   copied by bytes: it owns nothing and holds no lifetime-erased link.
///
/// A copy runs the implementation, which is user code: a container that must
/// not lend an element while user code runs copies only `Copy` elements
/// (`StorageSlot::copy_at`, `RewindListFrame::copy_at`) or takes the element
/// out for the call (`StorageSlot::visit_draft_at`).
///
/// A record that owns something (here a vector a byte copy would duplicate)
/// has no copy unless it builds one:
/// ```compile_fail,E0277
/// use urc_memory::node::DraftVal;
/// use std::{cell::Cell, mem::ManuallyDrop};
/// struct Owner { bytes: ManuallyDrop<Cell<Vec<u8>>> }
/// let src = Owner { bytes: ManuallyDrop::new(Cell::new(vec![1])) };
/// let _ = DraftVal::copy_of(&src);
/// ```
/// An implementation cannot take a link out of its source:
/// ```compile_fail,E0507
/// use urc_memory::node::{DraftCopy, OptRef};
/// struct R { link: OptRef<u64> }
/// impl DraftCopy for R {
///     fn copy_plain(src: &Self) -> Self { Self { link: src.link } }
/// }
/// ```
/// nor a `Child`, which it cannot build either:
/// ```compile_fail,E0507
/// use urc_memory::node::{Child, DraftCopy};
/// struct Paren { kind: u8, inner: Child<u64> }
/// impl DraftCopy for Paren {
///     fn copy_plain(src: &Self) -> Self { Self { kind: src.kind, inner: src.inner } }
/// }
/// ```
/// ```compile_fail,E0133
/// use urc_memory::node::{Child, DraftCopy};
/// struct Paren { kind: u8, inner: Child<u64> }
/// impl DraftCopy for Paren {
///     fn copy_plain(src: &Self) -> Self {
///         Self { kind: src.kind, inner: Child::new(src.inner.ptr()) }
///     }
/// }
/// ```
/// nor have the leaf duplicate a member that is not a link:
/// ```compile_fail,E0277
/// use urc_memory::node::{DraftCopy, LinkCopy};
/// use std::{cell::Cell, mem::ManuallyDrop};
/// struct Owner { bytes: ManuallyDrop<Cell<Vec<u8>>> }
/// impl DraftCopy for Owner {
///     fn copy_plain(_: &Self) -> Self {
///         Self { bytes: ManuallyDrop::new(Cell::new(Vec::new())) }
///     }
///     fn copy_links(links: &mut LinkCopy<'_, Self>) { links.link(|o| &o.bytes); }
/// }
/// ```
/// nor a same-arena link:
/// ```compile_fail,E0277
/// use urc_memory::arena_link::SameArenaLink;
/// use urc_memory::node::{DraftCopy, LinkCopy};
/// struct R { next: SameArenaLink<R> }
/// impl DraftCopy for R {
///     fn copy_plain(_: &Self) -> Self { Self { next: SameArenaLink::null() } }
///     fn copy_links(links: &mut LinkCopy<'_, Self>) { links.link(|r| &r.next); }
/// }
/// ```
/// nor an extension tag, which it can only write as a base tag:
/// ```compile_fail,E0277
/// use urc_memory::arena_h::ExtTag;
/// use urc_memory::node::{DraftCopy, LinkCopy};
/// struct Base { tag: ExtTag<Base, u64, 1> }
/// impl DraftCopy for Base {
///     fn copy_plain(src: &Self) -> Self { Self { tag: ExtTag::new_base(0) } }
///     fn copy_links(links: &mut LinkCopy<'_, Self>) { links.link(|r| &r.tag); }
/// }
/// ```
/// nor a tagged pointer's owning head, or a packed slice's owning `aux`:
/// ```compile_fail,E0277
/// use urc_memory::arena_slice::PackedCellSlice;
/// use urc_memory::node::{DraftCopy, LinkCopy};
/// use std::{cell::Cell, mem::ManuallyDrop};
/// struct R { spans: PackedCellSlice<u32, ManuallyDrop<Cell<Vec<u8>>>> }
/// impl DraftCopy for R {
///     fn copy_plain(_: &Self) -> Self {
///         Self { spans: PackedCellSlice::empty(ManuallyDrop::new(Cell::new(Vec::new()))) }
///     }
///     fn copy_links(links: &mut LinkCopy<'_, Self>) { links.link(|r| &r.spans); }
/// }
/// ```
/// and only this crate names link members:
/// ```compile_fail,E0277
/// use urc_memory::node::CopyLink;
/// struct Mine(Vec<u8>);
/// impl CopyLink for Mine {}
/// ```
pub trait DraftCopy: Sized {
    /// The copy of `src`, with every link member null.
    fn copy_plain(src: &Self) -> Self;

    /// Name each link member to copy, with [`LinkCopy::link`], each embedded
    /// record that has link members, with [`LinkCopy::record`], and each
    /// tagged pointer whose head is not `Copy`, with [`LinkCopy::tagged`].
    #[inline(always)]
    fn copy_links(links: &mut LinkCopy<'_, Self>) {
        let _ = links;
    }
}

// A `Copy` record is its own copy: it owns nothing and holds no lifetime-erased
// link (those are not `Copy`), so its byte copy is the member-wise one.
impl<T: Copy> DraftCopy for T {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        *src
    }
}

/// The link members of one [`DraftCopy`] copy: the source record and the
/// copy that [`DraftCopy::copy_plain`] built, which no reference reaches.
pub struct LinkCopy<'a, S> {
    src: &'a S,
    copy: *mut S,
}

impl<S> LinkCopy<'_, S> {
    /// Copy the link member that `member` projects from the source into the
    /// same member of the copy.
    ///
    /// `member` is called on the source and on the copy; each result must lie
    /// inside the record it was called on (checked, folded for a field path).
    #[inline(always)]
    pub fn link<M: CopyLink>(&mut self, member: impl for<'h> Fn(&'h S) -> &'h M) {
        const {
            assert!(
                !std::mem::needs_drop::<M>(),
                "link members have no drop glue"
            )
        };
        let source = member(self.src);
        let _ = member_offset(self.src, source);
        // SAFETY: `source` is a live `M` inside the source record (just
        // checked); `M: CopyLink`, so its duplicate is a valid member of a
        // record of the copy's scope. The duplicate stays in this frame
        // until it is written into the copy below.
        let value = unsafe { std::ptr::read(source) };
        // SAFETY: `copy` holds a valid `S` (`copy_plain`'s value, in which every
        // earlier write replaced an `M'` member by a valid `M'`), and no
        // reference into it outlives the projection.
        let copy = unsafe { &*self.copy };
        let offset = member_offset(copy, member(copy));
        // SAFETY: the projection returned an `&M` at `offset` inside the copy,
        // so a live `M` lies there; overwriting it with the valid `value`
        // keeps the copy valid, and `M` has no drop glue to skip. The pointer
        // is derived from `copy`, which covers the whole record.
        unsafe { self.copy.byte_add(offset).cast::<M>().write(value) }
    }

    /// Copy the tagged pointer that `member` projects when its head is not
    /// `Copy` (a `Copy` head makes the whole tagged pointer a [`CopyLink`]):
    /// `copy_plain` builds it as `TaggedPtr::new_empty(copy of the head)`; this
    /// copies the head's link members as `H` names them, then the payload,
    /// which the head's arm selects. A copied head whose arm differs from the
    /// source's (a wrong `DraftCopy` for `H` builds one) is refused.
    ///
    /// The check covers the arm as it is now. A later step may still write
    /// into this head through `Deref`: a [`link`](Self::link), a `tagged` of a
    /// tagged pointer nested in the head, a projection's write to a cell. A
    /// wrong `DraftCopy` (for `H` or for the record) therefore only makes a
    /// wrong copy when `H`'s declaration names no member inside a link member
    /// of the head ([`TaggedHead`]'s requirement, which the leaf does not
    /// enforce); a declared member inside a nested `Copy`-head tagged
    /// pointer's head could be changed over the payload copied here.
    #[inline(always)]
    pub fn tagged<H: TaggedHead + DraftCopy, A, N1, N2, N3, N4>(
        &mut self,
        member: impl for<'h> Fn(&'h S) -> &'h TaggedPtr<H, A, N1, N2, N3, N4>,
    ) {
        let source = member(self.src);
        let _ = member_offset(self.src, source);
        // SAFETY: as in `link`, `copy` holds a valid `S` that no reference reaches.
        let copy = unsafe { &*self.copy };
        let offset = member_offset(copy, member(copy));
        // SAFETY: a live tagged pointer lies at `offset` inside the copy (the
        // projection returned it); the pointer keeps `copy`'s provenance.
        let target = unsafe {
            self.copy
                .byte_add(offset)
                .cast::<TaggedPtr<H, A, N1, N2, N3, N4>>()
        };
        let mut head = LinkCopy {
            src: &source.head,
            // SAFETY: `target` addresses a live tagged pointer; no reference is made.
            copy: unsafe { &raw mut (*target).head },
        };
        H::copy_links(&mut head);
        // SAFETY: the tagged pointer at `target` is valid (only its head's
        // links were replaced by valid ones), and no reference into it is live.
        if unsafe { &*target }.head.arm() != source.head.arm() {
            tagged_arm_mismatch();
        }
        // SAFETY: the copy's head selects the arm the source's does, so the
        // source's payload (null or that arm's target, which outlives the copy)
        // is a valid payload of the copy; a raw pointer has no drop glue.
        unsafe { (&raw mut (*target).ptr).write(source.ptr) };
    }

    /// Copy the link members of the embedded record that `member` projects
    /// (a derived record's `base_`, a nested record member) as `R` names them.
    #[inline(always)]
    pub fn record<R: DraftCopy>(&mut self, member: impl for<'h> Fn(&'h S) -> &'h R) {
        let source = member(self.src);
        let _ = member_offset(self.src, source);
        // SAFETY: as in `link`, `copy` holds a valid `S` that no reference reaches.
        let copy = unsafe { &*self.copy };
        let offset = member_offset(copy, member(copy));
        let mut inner = LinkCopy {
            src: source,
            // SAFETY: a live `R` lies at `offset` inside the copy (the
            // projection returned it), and the pointer keeps `copy`'s
            // provenance over the whole record.
            copy: unsafe { self.copy.byte_add(offset).cast::<R>() },
        };
        R::copy_links(&mut inner);
    }
}

#[cold]
#[inline(never)]
fn tagged_arm_mismatch() -> ! {
    panic!("a copied tagged pointer's head must select the source's arm")
}

/// The member-wise copy of `src`. Only leaf code calls this, and it places
/// the result straight into a draft of a scope that `src` outlives.
#[inline(always)]
pub(crate) fn draft_copy_value<S: DraftCopy>(src: &S) -> S {
    const {
        assert!(
            !std::mem::needs_drop::<S>(),
            "draft records cannot have Drop"
        )
    };
    let mut copy = MaybeUninit::new(S::copy_plain(src));
    S::copy_links(&mut LinkCopy {
        src,
        copy: copy.as_mut_ptr(),
    });
    // SAFETY: `copy` was initialised by `copy_plain`, and `copy_links` only
    // replaced live `CopyLink` members of it by valid ones.
    unsafe { copy.assume_init() }
}

macro_rules! copy_link {
    ($([$($g:tt)*] $t:ty),* $(,)?) => {$(
        impl<$($g)*> copy_link_sealed::Sealed for $t {}
        impl<$($g)*> CopyLink for $t {}
    )*};
}

copy_link! {
    [T] Child<T>,
    [T] OptChild<T>,
    [T] OptRef<T>,
    // A late-filled cell is copied as the value it holds now (see the trait).
    [T] OptRefCell<T>,
    [T] OptChildCell<T>,
    [I] OptIdentCell<I>,
    [I] OptIdent<I>,
    [] SpellingLink,
    [T, K] super::arena_link::Link<T, K>,
    // Only the two kinds a value link has: `ValueLink` stays covariant in its
    // kind parameter, and these two concrete kinds have no other subtype, so a
    // projection still names a value link at exactly its declared type.
    [T] super::arena_link::ValueLink<T, super::arena_link::reach::ByTarget>,
    [T] super::arena_link::ValueLink<T, super::arena_link::reach::Narrow>,
    [] super::arena_link::CStrLink,
    [T] super::arena_slice::ListLink<T>,
    [E] super::arena_slice::ChildList<E>,
    [E] super::arena_slice::OptChildList<E>,
    [E] super::arena_slice::OptRefList<E>,
    [E] super::arena_slice::OptChildListCell<E>,
    // A late-filled list is copied as the list it holds now (see the trait).
    [T] super::arena_slice::ListLinkCell<T>,
    [E, D] super::arena_slice::PairedOptChildListCell<E, D>,
    [E] super::arena_slice::LocatedChildList<E>,
    [A, B] super::arena_slice::EitherSlice<A, B>,
    [A, B] super::arena_slice::CountedByteLink<A, B>,
    [T] super::arena_link::IdentityLink<T>,
    [I, E] IndexOrMember<I, E>,
}

// Not a `CopyLink`: `SameArenaLink`, whose target must lie in its holder's own
// arena (`ArenaNode::get_same_link` mints that arena's handle from it), which a
// copy placed in another arena would break. A copy leaves it null, and the
// caller sets it through a handle of the copy's arena.

// A packed slice is copied whole; its `aux` is a plain `Copy` value.
impl<T, Aux: Copy> copy_link_sealed::Sealed for super::arena_slice::PackedCellSlice<T, Aux> {}
impl<T, Aux: Copy> CopyLink for super::arena_slice::PackedCellSlice<T, Aux> {}

// A tagged word cell is copied whole: its heads and tail are cells of `Copy`
// values, and its tag selects the payload's arm in the copy as in the source.
impl<H0: Copy, H1: Copy, Tail: Copy, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0>
    copy_link_sealed::Sealed
    for super::arena_link::TaggedWordCell<
        std::cell::Cell<H0>,
        std::cell::Cell<H1>,
        std::cell::Cell<Tail>,
        N0,
        P0,
        P1,
        P2,
        P3,
        P4,
        P5,
        P6,
        P7,
        G0,
    >
{
}
impl<H0: Copy, H1: Copy, Tail: Copy, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0> CopyLink
    for super::arena_link::TaggedWordCell<
        std::cell::Cell<H0>,
        std::cell::Cell<H1>,
        std::cell::Cell<Tail>,
        N0,
        P0,
        P1,
        P2,
        P3,
        P4,
        P5,
        P6,
        P7,
        G0,
    >
{
}

// A reading prefix is copied whole: its count and the readings below it.
impl<T, C: Copy, const N: usize> copy_link_sealed::Sealed for ChildPrefix<T, C, N> {}
impl<T, C: Copy, const N: usize> CopyLink for ChildPrefix<T, C, N> {}

// A tagged pointer is copied whole, head and payload together, so the payload
// stays the arm its head selects; the head is `Copy`, so duplicating it is.
impl<H: TaggedHead + Copy, A, N1, N2, N3, N4> copy_link_sealed::Sealed
    for TaggedPtr<H, A, N1, N2, N3, N4>
{
}
impl<H: TaggedHead + Copy, A, N1, N2, N3, N4> CopyLink for TaggedPtr<H, A, N1, N2, N3, N4> {}

/// The [`LateRecord`] token for the member of `record` (just published at
/// `'out`) that `member` names, checked to lie in the record.
#[inline(always)]
fn late_member<'out, T, R: 'out>(
    record: &'out T,
    member: impl for<'h> FnOnce(&'h T) -> &'h R,
) -> LateRecord<'out, R> {
    let offset = draft_field_offset(record, member);
    // SAFETY: `offset` names an `R` inside the record (draft_field_offset
    // checked the bounds of the projected reference, which is aligned and
    // typed); the record was published at 'out by the caller, so it lives
    // for 'out, is read at 'out or shorter brands and is shared from now on
    // (LateRecord::from_raw's contract).
    unsafe { LateRecord::from_raw(NonNull::from(record).cast::<u8>().add(offset).cast::<R>()) }
}

/// An in-construction AST record value branded with invariant scope `'out`.
///
/// Exact layout of `T` (`#[repr(transparent)]`, `!Copy`, read-only `Deref<Target = T>`).
/// Safe setters take an immutable field-projection closure `for<'h> FnOnce(&'h T) -> &'h Field`,
/// preventing safe code from ever extracting lifetime-erased links out of `T` while
/// proving at compile time (folded away to zero instructions) that each target outlives `'out`.
///
/// `T` has no drop glue: every constructor ([`DraftVal::new`],
/// [`DraftVal::zeroed`], `ZEROED`, `cpp_default`, the bitwise clones) asserts
/// it at compile time, and `from_copy` takes `Copy`. (`Zeroed` and
/// `CppDefault` are safe traits, so a type with `Drop` can implement them.)
/// The brand keeps every *use* of the draft inside `'out`, but the drop
/// checker does not require `'out` to be live where a draft is only dropped,
/// and the lifetime-erased links and spellings in `T` do not carry it. With
/// no drop glue, dropping a draft runs no code, so nothing reads a link or a
/// spelling after `'out`, whichever setter placed it.
#[repr(transparent)]
pub struct DraftVal<'out, T> {
    val: T,
    _scope: PhantomData<fn(&'out ()) -> &'out ()>,
}

impl<T> Deref for DraftVal<'_, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        &self.val
    }
}

impl<T: Zeroed> Zeroed for DraftVal<'_, T> {
    const ZEROED: Self = {
        assert!(
            !std::mem::needs_drop::<T>(),
            "draft records cannot have Drop"
        );
        Self {
            val: T::ZEROED,
            _scope: PhantomData,
        }
    };
}

impl<T: CppDefault> CppDefault for DraftVal<'_, T> {
    fn cpp_default() -> MaybeUninit<Self> {
        const {
            assert!(
                !std::mem::needs_drop::<T>(),
                "draft records cannot have Drop"
            )
        };
        // SAFETY: `DraftVal<'out, T>` is `#[repr(transparent)]` over `T`.
        let inner = T::cpp_default();
        let mut out = MaybeUninit::<Self>::uninit();
        // SAFETY: same size/align/representation; copies initialized fields and preserves uninit.
        unsafe {
            std::ptr::copy_nonoverlapping(
                inner.as_ptr().cast::<u8>(),
                out.as_mut_ptr().cast::<u8>(),
                size_of::<T>(),
            );
        }
        out
    }
}

#[inline(always)]
fn project_view_field<'v, T, F>(
    holder: &'v T,
    field: impl for<'h> FnOnce(&'h T) -> &'h F,
) -> &'v F {
    const {
        assert!(
            size_of::<T>() >= size_of::<F>(),
            "view record too small for projected field"
        );
    }
    let slot = field(holder);
    let base = std::ptr::from_ref(holder).addr();
    let addr = std::ptr::from_ref(slot).addr();
    if addr.wrapping_sub(base) > size_of::<T>() - size_of::<F>() {
        field_outside_draft();
    }
    slot
}

/// Read-only view of an `'out`-lived record `T` (either a stationary `'out`
/// record via [`DraftView::from_ref`] or a stack-local [`DraftVal<'out, T>`]
/// via [`DraftVal::as_view`]) whose embedded links and slices point to targets
/// outliving `'out`, even when `&DraftView<'out, T>` is borrowed locally.
#[repr(transparent)]
pub struct DraftView<'out, T> {
    value: T,
    _brand: PhantomData<fn(&'out ()) -> &'out ()>,
}

impl<T> Deref for DraftView<'_, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        &self.value
    }
}

/// Unique arena-allocated [`DraftVal`] awaiting publication into `'out`.
pub struct DraftNode<'out, T> {
    ptr: NonNull<DraftVal<'out, T>>,
    _scope: PhantomData<fn(&'out ()) -> &'out ()>,
}

impl<'out, T> DraftNode<'out, T> {
    /// # Safety
    /// `ptr` addresses unique, initialized, non-Drop arena storage living for `'out`.
    #[inline(always)]
    pub(crate) unsafe fn from_ptr(ptr: NonNull<T>) -> Self {
        Self {
            ptr: ptr.cast::<DraftVal<'out, T>>(),
            _scope: PhantomData,
        }
    }

    #[inline(always)]
    pub(crate) fn raw_ptr(&self) -> NonNull<T> {
        self.ptr.cast::<T>()
    }

    /// Publish as a non-polymorphic [`RefNode<'out, T>`] (always sound for any `T`).
    #[inline(always)]
    pub fn publish_ref(self) -> RefNode<'out, T> {
        // SAFETY: `self.ptr` is unique initialized `'out` arena storage; consuming
        // `self` ends all exclusive access.
        unsafe { RefNode::from_ptr(self.ptr.as_ptr().cast::<T>()) }
    }

    /// Publish as a [`RefNode<'out, T>`] with the token for one of its
    /// [`OptRefCell`] members (C++ the record linked, and its `next` member
    /// kept as the chain's tail pointer).
    ///
    /// The projection must name a member of the record: a reference outside
    /// it (a leaked cell, a cell of another record that the record links)
    /// stops the program, as the draft setters do.
    #[inline(always)]
    pub fn publish_ref_late<U>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptRefCell<U>,
    ) -> (RefNode<'out, T>, LateFill<'out, U>) {
        let node = self.publish_ref();
        let record: &'out T = node.get();
        let offset = draft_field_offset(record, field);
        // SAFETY: `offset` names an `OptRefCell<U>` member inside the record
        // (draft_field_offset checked the bounds of the projected reference,
        // which is aligned and typed); the record is immutable `'out`
        // storage outside its cells, so a shared reference to the member is
        // valid for `'out`.
        let cell: &'out OptRefCell<U> = unsafe {
            &*std::ptr::from_ref(record)
                .cast::<u8>()
                .add(offset)
                .cast::<OptRefCell<U>>()
        };
        (
            node,
            LateFill {
                cell,
                _brand: PhantomData,
            },
        )
    }

    /// Publish as a [`RefNode<'out, T>`] with the [`LateRecord`] token for
    /// the member `member` names (the whole record with `|r| r`), whose cell
    /// members are written after the record is linked.
    ///
    /// The projection must name a member of the record: a reference outside
    /// it stops the program, as the draft setters do.
    #[inline(always)]
    pub fn publish_late<R: 'out>(
        self,
        member: impl for<'h> FnOnce(&'h T) -> &'h R,
    ) -> (RefNode<'out, T>, LateRecord<'out, R>) {
        let node = self.publish_ref();
        let late = late_member(node.get(), member);
        (node, late)
    }

    /// [`DraftNode::publish_derived`] with the [`LateRecord`] token for the
    /// member `member` names, as [`DraftNode::publish_late`].
    #[inline(always)]
    pub fn publish_derived_late<R: 'out>(
        self,
        member: impl for<'h> FnOnce(&'h T) -> &'h R,
    ) -> (Node<'out, T>, LateRecord<'out, R>)
    where
        T: DerivedNode,
    {
        let node = self.publish_derived();
        let late = late_member(node.get(), member);
        (node, late)
    }

    /// Publish as a polymorphic derived [`Node<'out, T>`], verifying `T::matches`
    /// on its offset-0 `Base` and `T::exact_matches` on `T`.
    #[inline(always)]
    pub fn publish_derived(self) -> Node<'out, T>
    where
        T: DerivedNode,
    {
        let raw = self.ptr.as_ptr().cast::<T>();
        // SAFETY: `raw` is a complete initialized `T`; `T: DerivedNode` puts
        // `T::Base` at offset 0 of a `T` whose `base_at_zero` holds.
        let valid = unsafe {
            let full = &*raw;
            full.base_at_zero() && {
                let base = &*raw.cast::<T::Base>();
                T::matches(base) && full.exact_matches()
            }
        };
        if !valid {
            wrong_kind();
        }
        // SAFETY: `raw` is a complete `size_of::<T>()` `'out` arena allocation
        // matching `T::matches` and `T::exact_matches`; consuming `self` ends
        // all mutable access.
        unsafe { Node::from_ptr(raw) }
    }

    /// Publish a bare family root (`Expr`, `Stmt`, `Decl`) whose tag is one
    /// of the root's own exact tags ([`AstNode::EXACT`](super::ast_node::AstNode::EXACT)).
    #[inline(always)]
    pub fn publish_bare(self) -> Node<'out, T>
    where
        T: super::ast_node::AstNode<Level = super::ast_node::Root>,
    {
        let raw = self.ptr.as_ptr().cast::<T>();
        // SAFETY: `raw` is initialized `'out` storage.
        let valid = unsafe { super::ast_node::bare_exact(&*raw) };
        if !valid {
            wrong_kind();
        }
        // SAFETY: `raw` is a complete `'out` arena allocation whose tag, read
        // at the root's own address, is one whose record (`FamilySlot`) is the
        // root itself, so no derived `AstNode` record matches it, and the root
        // is and extends no variant base (`bare_exact` asserts its exact set
        // covers every one); consuming `self` ends all mutable access.
        unsafe { Node::from_ptr(raw) }
    }

    /// Publish this single arena-allocated record as a 1-element [`ArenaSlice<'out, T>`].
    #[inline(always)]
    pub fn into_single_slice(self) -> super::arena_slice::ArenaSlice<'out, T> {
        let raw = self.ptr.as_ptr().cast::<T>();
        // SAFETY: `raw` is 1 initialized immutable `'out` arena element; consuming
        // `self` ends all exclusive access.
        unsafe { super::arena_slice::ArenaSlice::from_raw_parts(raw, 1) }
    }
}

impl<'out, T> Deref for DraftNode<'out, T> {
    type Target = DraftVal<'out, T>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        // SAFETY: unique live `'out` arena allocation.
        unsafe { self.ptr.as_ref() }
    }
}

impl<'out, T> std::ops::DerefMut for DraftNode<'out, T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: unique live `'out` arena allocation.
        unsafe { self.ptr.as_mut() }
    }
}

#[cold]
#[inline(never)]
fn sealed_kind_overwrite() -> ! {
    panic!("cannot overwrite sealed KindTag at offset 0 of FamilyDraft")
}

/// Unique arena-allocated family AST record (`LocatedBase`, `AstSubBase`, or
/// `AstRecord`) whose `KindTag` (and `sub_kind`, if any) was stamped by
/// `cppgm-memory` at allocation time and cannot be overwritten through safe
/// code. [`FamilyDraft::publish`] mints [`Node<'out, T>`] with **zero runtime
/// tag checks**.
pub struct FamilyDraft<'out, T> {
    ptr: NonNull<T>,
    _scope: PhantomData<fn(&'out ()) -> &'out ()>,
}

impl<'out, T> Deref for FamilyDraft<'out, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        // SAFETY: unique initialized `'out` arena allocation.
        unsafe { self.ptr.as_ref() }
    }
}

impl<T> AsRef<T> for FamilyDraft<'_, T> {
    #[inline(always)]
    fn as_ref(&self) -> &T {
        self
    }
}
impl<'out, T> FamilyDraft<'out, T> {
    /// # Safety
    /// `ptr` addresses a unique, completely initialized, non-Drop `'out` arena
    /// allocation of `T` whose embedded `KindTag` (and `sub_kind`, if any)
    /// matches `T`'s exact `FamilySlot` contract.
    #[inline(always)]
    pub(crate) unsafe fn from_ptr(ptr: NonNull<T>) -> Self {
        Self {
            ptr,
            _scope: PhantomData,
        }
    }

    #[inline(always)]
    pub fn as_view(&self) -> &DraftView<'out, T> {
        // SAFETY: `DraftView<'out, T>` is `#[repr(transparent)]` over `T`, and
        // every link/slice written through `FamilyDraft<'out, T>` outlives `'out`.
        unsafe { &*self.ptr.as_ptr().cast::<DraftView<'out, T>>() }
    }

    /// Consume this unique draft and publish it as [`Node<'out, T>`] with zero
    /// runtime checks (tags were sealed at allocation and never overwritten).
    #[inline(always)]
    pub fn publish(self) -> Node<'out, T> {
        // SAFETY: `from_ptr`'s contract guarantees `self.ptr` is a complete
        // `'out` allocation matching `T`'s exact tags; no method on
        // `FamilyDraft` permits mutating byte 0 (`kind`) or private `sub_kind`,
        // and consuming `self` ends all exclusive access.
        unsafe { Node::from_ptr(self.ptr.as_ptr()) }
    }

    #[inline(always)]
    pub fn publish_ref(self) -> RefNode<'out, T> {
        // SAFETY: consuming `self` ends all exclusive access.
        unsafe { RefNode::from_ptr(self.ptr.as_ptr()) }
    }

    #[inline(always)]
    pub fn into_single_slice(self) -> super::arena_slice::ArenaSlice<'out, T> {
        // SAFETY: consuming `self` ends all exclusive access; 1 initialized `'out` element.
        unsafe { super::arena_slice::ArenaSlice::from_raw_parts(self.ptr.as_ptr(), 1) }
    }

    /// Write a `Copy` field strictly after byte 0 (preventing overwrite of the
    /// offset-0 `KindTag`, constant-folded away for all valid fields).
    #[inline(always)]
    pub fn set<F: Copy>(&mut self, field: impl for<'h> FnOnce(&'h T) -> &'h F, value: F) {
        let ptr = self.ptr.as_ptr();
        // SAFETY: `ptr` is uniquely owned by `&mut self`; offset 0 is forbidden
        // so `KindTag` can never be modified, and private `sub_kind` cannot be
        // projected.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            if offset == 0 && size_of::<F>() != 0 {
                sealed_kind_overwrite();
            }
            ptr.cast::<u8>().add(offset).cast::<F>().write(value);
        }
    }

    /// Project a mutable [`DraftVal`] view of an embedded sub-record strictly
    /// after byte 0 (preventing mutation of `KindTag` or `AstSubBase::sub_kind`).
    /// `Sub: Unpin` excludes entity records, as at [`DraftVal::sub_mut`].
    #[inline(always)]
    pub fn sub_mut<Sub: Unpin>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h Sub,
    ) -> &mut DraftVal<'out, Sub> {
        let ptr = self.ptr.as_ptr();
        // SAFETY: `ptr` is uniquely owned by `&mut self`; `offset > 0` excludes
        // `base_` (offset 0) and any embedded `KindTag`/`sub_kind`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            if offset == 0 && size_of::<Sub>() != 0 {
                sealed_kind_overwrite();
            }
            &mut *ptr.cast::<u8>().add(offset).cast::<DraftVal<'out, Sub>>()
        }
    }

    #[inline(always)]
    fn draft_val_mut(&mut self) -> &mut DraftVal<'out, T> {
        // SAFETY: internal helper for typed link/child/list setters whose field
        // types can never alias `KindTag` or `sub_kind`.
        unsafe { &mut *self.ptr.as_ptr().cast::<DraftVal<'out, T>>() }
    }

    #[inline(always)]
    pub fn set_child<'t: 'out, C>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptChild<C>,
        target: Option<Node<'t, C>>,
    ) {
        self.draft_val_mut().set_child(field, target);
    }

    #[inline(always)]
    pub fn set_opt_child<'t: 'out, C>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptChild<C>,
        target: Option<Node<'t, C>>,
    ) {
        self.draft_val_mut().set_opt_child(field, target);
    }

    #[inline(always)]
    pub fn set_child_req<'t: 'out, C>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h Child<C>,
        target: Node<'t, C>,
    ) {
        self.draft_val_mut().set_child_req(field, target);
    }

    #[inline(always)]
    pub fn set_ref<'t: 'out, R>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptRef<R>,
        target: Option<RefNode<'t, R>>,
    ) {
        self.draft_val_mut().set_ref(field, target);
    }

    #[inline(always)]
    pub fn set_opt_ref<'t: 'out, R>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptRef<R>,
        target: Option<RefNode<'t, R>>,
    ) {
        self.draft_val_mut().set_opt_ref(field, target);
    }

    #[inline(always)]
    pub fn set_ref_cell<'t: 'out, R>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptRefCell<R>,
        target: Option<RefNode<'t, R>>,
    ) {
        self.draft_val_mut().set_ref_cell(field, target);
    }

    #[inline(always)]
    pub fn set_ident<'t: 'out, I>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptIdent<I>,
        target: Option<&'t I>,
    ) {
        self.draft_val_mut().set_ident(field, target);
    }

    #[inline(always)]
    pub fn set_spelling<'t: 'out>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h SpellingLink,
        bytes: &'t [u8],
    ) {
        self.draft_val_mut().set_spelling(field, bytes);
    }

    #[inline(always)]
    pub fn set_list<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_slice::ListLink<E>,
        slice: super::arena_slice::ArenaSlice<'t, E>,
    ) {
        self.draft_val_mut().set_list(field, slice);
    }

    #[inline(always)]
    pub fn set_list_cell<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_slice::ListLinkCell<E>,
        slice: super::arena_slice::ArenaSlice<'t, E>,
    ) {
        self.draft_val_mut().set_list_cell(field, slice);
    }

    #[inline(always)]
    pub fn set_list_slice<'t: 'out, U>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_slice::ListLink<U>,
        target: &'t [U],
    ) {
        self.draft_val_mut().set_list_slice(field, target);
    }

    #[inline(always)]
    pub fn set_opt_child_list<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_slice::OptChildList<E>,
        slice: super::arena_slice::ArenaSlice<'t, OptChild<E>>,
    ) {
        self.draft_val_mut().set_opt_child_list(field, slice);
    }

    #[inline(always)]
    pub fn set_opt_child_nodes<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_slice::OptChildList<E>,
        target: &'t [Option<Node<'t, E>>],
    ) {
        self.draft_val_mut().set_opt_child_nodes(field, target);
    }

    #[inline(always)]
    pub fn set_opt_child_list_cell<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_slice::OptChildListCell<E>,
        slice: super::arena_slice::ArenaSlice<'t, OptChild<E>>,
    ) {
        self.draft_val_mut().set_opt_child_list_cell(field, slice);
    }

    #[inline(always)]
    pub fn set_opt_ref_list<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_slice::OptRefList<E>,
        slice: super::arena_slice::ArenaSlice<'t, OptRef<E>>,
    ) {
        self.draft_val_mut().set_opt_ref_list(field, slice);
    }

    #[inline(always)]
    pub fn set_child_list<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_slice::ChildList<E>,
        slice: super::arena_slice::ArenaSlice<'t, Child<E>>,
    ) {
        self.draft_val_mut().set_child_list(field, slice);
    }

    #[inline(always)]
    pub fn set_located_child_list<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_slice::LocatedChildList<E>,
        slice: super::arena_slice::ArenaSlice<'t, Child<E>>,
    ) {
        self.draft_val_mut().set_located_child_list(field, slice);
    }

    #[inline(always)]
    pub fn set_paired<'t: 'out, E, D>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_slice::PairedOptChildListCell<E, D>,
        elements: super::arena_slice::ArenaSlice<'t, OptChild<E>>,
        designators: Option<super::arena_slice::ArenaSlice<'t, D>>,
    ) {
        self.draft_val_mut()
            .set_paired(field, elements, designators);
    }

    #[inline(always)]
    pub fn set_link_node<'t: 'out, C, K>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_link::Link<C, K>,
        target: Option<Node<'t, C>>,
    ) {
        self.draft_val_mut().set_link_node(field, target);
    }

    #[inline(always)]
    pub fn set_link_ref<'t: 'out, U, K>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_link::Link<U, K>,
        target: Option<&'t U>,
    ) where
        K: super::arena_link::reach::NarrowSlot<U>,
    {
        self.draft_val_mut().set_link_ref(field, target);
    }

    #[inline(always)]
    pub fn set_link_ref_node<'t: 'out, U, K>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_link::Link<U, K>,
        target: Option<RefNode<'t, U>>,
    ) where
        K: super::arena_link::reach::NarrowSlot<U>,
    {
        self.draft_val_mut().set_link_ref_node(field, target);
    }

    #[inline(always)]
    pub fn set_index_member_member<'t: 'out, I, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h IndexOrMember<I, E>,
        member: Option<&'t I>,
    ) {
        self.draft_val_mut().set_index_member_member(field, member);
    }

    #[inline(always)]
    pub fn set_index_member_index<'t: 'out, I, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h IndexOrMember<I, E>,
        index: Node<'t, E>,
        range_end: Option<Node<'t, E>>,
    ) {
        self.draft_val_mut()
            .set_index_member_index(field, index, range_end);
    }

    #[inline(always)]
    pub fn set_prefix_reading<'t: 'out, E, C: Copy, const N: usize>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h ChildPrefix<E, C, N>,
        index: usize,
        reading: Node<'t, E>,
    ) {
        self.draft_val_mut()
            .set_prefix_reading(field, index, reading);
    }

    #[inline(always)]
    pub fn push_prefix_reading<'t: 'out, E, C: Copy, const N: usize>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h ChildPrefix<E, C, N>,
        reading: Node<'t, E>,
        category: C,
    ) {
        self.draft_val_mut()
            .push_prefix_reading(field, reading, category);
    }

    #[inline(always)]
    pub fn clear_split_payload<H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
    ) {
        self.draft_val_mut().clear_split_payload(field);
    }

    #[inline(always)]
    pub fn set_split_a<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<&'t A>,
    ) {
        self.draft_val_mut().set_split_a(field, target);
    }

    #[inline(always)]
    pub fn set_split_n1<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<Node<'t, N1>>,
    ) {
        self.draft_val_mut().set_split_n1(field, target);
    }

    #[inline(always)]
    pub fn set_split_n2<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<Node<'t, N2>>,
    ) {
        self.draft_val_mut().set_split_n2(field, target);
    }

    #[inline(always)]
    pub fn set_split_r1<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<RefNode<'t, N1>>,
    ) {
        self.draft_val_mut().set_split_r1(field, target);
    }

    #[inline(always)]
    pub fn set_split_r3<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<RefNode<'t, N3>>,
    ) {
        self.draft_val_mut().set_split_r3(field, target);
    }

    #[inline(always)]
    pub fn set_split_r4<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<RefNode<'t, N4>>,
    ) {
        self.draft_val_mut().set_split_r4(field, target);
    }

    #[inline(always)]
    pub fn clear_tail_payload<H, Tail, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>,
    ) {
        self.draft_val_mut().clear_tail_payload(field);
    }

    #[inline(always)]
    pub fn set_tail_a<'t: 'out, H, Tail, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>,
        target: Option<&'t A>,
    ) {
        self.draft_val_mut().set_tail_a(field, target);
    }

    #[inline(always)]
    pub fn set_tail_r1<'t: 'out, H, Tail, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>,
        target: Option<RefNode<'t, N1>>,
    ) {
        self.draft_val_mut().set_tail_r1(field, target);
    }
}

impl<'out, F, Flags, Facts> FamilyDraft<'out, LocatedBase<F, Flags, Facts>> {
    #[inline(always)]
    pub fn flags_mut(&mut self) -> &mut Flags {
        // SAFETY: unique access to `flags` at offset >= 1 (disjoint from `kind`).
        unsafe { &mut (*self.ptr.as_ptr()).flags }
    }

    #[inline(always)]
    pub fn set_location(&mut self, location: u32) {
        // SAFETY: unique access to `location` (disjoint from `kind`).
        unsafe { (*self.ptr.as_ptr()).location = location };
    }

    #[inline(always)]
    pub fn facts_mut(&mut self) -> &mut DraftVal<'out, Facts> {
        // SAFETY: unique access to `facts` (disjoint from `kind`); `DraftVal` is
        // `#[repr(transparent)]` over `Facts`.
        unsafe { &mut *std::ptr::addr_of_mut!((*self.ptr.as_ptr()).facts).cast() }
    }
}

impl<'out, B, E> FamilyDraft<'out, AstRecord<B, E>> {
    #[inline(always)]
    pub fn extra_mut(&mut self) -> &mut DraftVal<'out, E> {
        // SAFETY: unique access to `extra` (disjoint from `base_` and its tags);
        // `DraftVal` is `#[repr(transparent)]` over `E`.
        unsafe { &mut *std::ptr::addr_of_mut!((*self.ptr.as_ptr()).extra).cast() }
    }
}

impl<'out, B, SubF, Lead, Tail> FamilyDraft<'out, AstSubBase<B, SubF, Lead, Tail>> {
    #[inline(always)]
    pub fn lead_mut(&mut self) -> &mut DraftVal<'out, Lead> {
        // SAFETY: unique access to `lead` (disjoint from `base_` and `sub_kind`).
        unsafe { &mut *std::ptr::addr_of_mut!((*self.ptr.as_ptr()).lead).cast() }
    }

    #[inline(always)]
    pub fn tail_mut(&mut self) -> &mut DraftVal<'out, Tail> {
        // SAFETY: unique access to `tail` (disjoint from `base_` and `sub_kind`).
        unsafe { &mut *std::ptr::addr_of_mut!((*self.ptr.as_ptr()).tail).cast() }
    }
}

/// Shared cold panic stub for required `Option`/`Result` unwraps without per-call
/// `#[track_caller]` location metadata or unique message strings.
#[cold]
#[inline(never)]
pub fn unexpected_none() -> ! {
    panic!("required value absent")
}

/// Compact `.expect(...)` replacement for invariants that cannot fail in valid
/// execution (corresponding to C++ non-null dereferences). Collapses all cold
/// panic pads inside a function to a single 5-byte call to `unexpected_none`.
pub trait Must<T> {
    fn must(self) -> T;
}

impl<T> Must<T> for Option<T> {
    #[inline(always)]
    fn must(self) -> T {
        match self {
            Some(value) => value,
            None => unexpected_none(),
        }
    }
}

impl<T, E> Must<T> for Result<T, E> {
    #[inline(always)]
    fn must(self) -> T {
        match self {
            Ok(value) => value,
            Err(_) => unexpected_none(),
        }
    }
}

/// Shared cold panic stub for out-of-bounds indexing without per-call
/// `#[track_caller]` location metadata.
#[cold]
#[inline(never)]
pub fn index_out_of_bounds() -> ! {
    panic!("index out of bounds")
}

/// Shared cold panic stub for slice lengths exceeding `u32::MAX` (or packed
/// slice tag limits) without per-call `#[track_caller]` location metadata or
/// unique message strings.
#[cold]
#[inline(never)]
pub fn slice_len_overflow() -> ! {
    panic!("slice length exceeds u32")
}

/// Convert `len` to `u32`, calling the compact cold [`slice_len_overflow`] stub
/// on overflow instead of emitting a per-call `.expect(...)` pad.
#[inline(always)]
pub fn expect_u32_len(len: usize) -> u32 {
    match u32::try_from(len) {
        Ok(value) => value,
        Err(_) => slice_len_overflow(),
    }
}

mod draft;

mod view;

#[cfg(test)]
mod ast_link_tests;
