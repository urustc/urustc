use super::{Arena, DiscardArena};
use crate::arena_slice::ListLink;
use crate::ast_node::{Atom, AtomRef};
use crate::node::{
    Child, CopyLink, DerivedNode, DraftCopy, DraftVal, LinkCopy, Node, OptChild, OptRef, RefNode,
    TaggedHead, TaggedPtr,
};
use crate::node::{HeadArm, HeadArms};
use std::cell::{Cell, OnceCell};
use std::mem::ManuallyDrop;

#[repr(C)]
#[derive(Clone, Copy)]
struct Base {
    kind: u8,
    location: u32,
}
impl crate::CppDefault for Base {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}
struct BaseFam;
impl crate::derived::FamilySlot<0> for BaseFam {
    type Record = Base;
}
// Kind 0 is a bare leaf: the root's own exact tag.
impl crate::ast_node::AstNode for Base {
    type Level = crate::ast_node::Root;
    type Base = crate::derived::KindTag<BaseFam>;
    fn base(&self) -> &crate::derived::KindTag<BaseFam> {
        crate::derived::KindTag::from_ref(&self.kind)
    }
    const EXACT: crate::ast_node::AstExact<BaseFam, Self> =
        crate::ast_node::AstExact::NONE.kind::<0>();
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Head {
    kind: u8,
}
// if kind == 1 { 0 } else { 255 }
impl TaggedHead for Head {
    const ARMS: HeadArms = HeadArms::NONE
        .atom(Atom::byte_equals(std::mem::offset_of!(Head, kind), 1))
        .case(0, &[0]);
    fn arm_atom(&self, _: usize) -> Option<AtomRef<'_>> {
        Some(AtomRef::Byte(&self.kind))
    }
}

#[repr(C)]
struct Inner {
    flag: bool,
    target: OptRef<u64>,
    tag: TaggedPtr<Head, u64>,
}
impl DraftCopy for Inner {
    fn copy_plain(src: &Self) -> Self {
        Self {
            flag: src.flag,
            target: OptRef::null(),
            tag: TaggedPtr::new_empty(*src.tag.head()),
        }
    }
    fn copy_links(links: &mut LinkCopy<'_, Self>) {
        links.link(|i| &i.target);
        links.link(|i| &i.tag);
    }
}

#[repr(C)]
struct Rec {
    base: Base,
    counter: Cell<u32>,
    child: OptChild<Base>,
    list: ListLink<u32>,
    inner: Inner,
}
// SAFETY: repr(C) with Base at offset 0; kind 1 selects Rec.
unsafe impl DerivedNode for Rec {
    type Base = Base;
    fn matches(base: &Base) -> bool {
        base.kind == 1
    }
}
impl DraftCopy for Rec {
    fn copy_plain(src: &Self) -> Self {
        Self {
            base: src.base,
            counter: Cell::new(src.counter.get()),
            child: OptChild::null(),
            list: ListLink::none(),
            inner: Inner::copy_plain(&src.inner),
        }
    }
    fn copy_links(links: &mut LinkCopy<'_, Self>) {
        links.link(|r| &r.child);
        links.link(|r| &r.list);
        links.record(|r| &r.inner);
    }
}

fn assert_same(a: &Rec, b: &Rec) {
    assert_eq!(a.base.kind, b.base.kind);
    assert_eq!(a.base.location, b.base.location);
    assert_eq!(a.counter.get(), b.counter.get());
    assert_eq!(
        a.child.get().map(|n| n.as_ptr()),
        b.child.get().map(|n| n.as_ptr())
    );
    assert_eq!(a.list.as_slice(), b.list.as_slice());
    assert_eq!(a.inner.flag, b.inner.flag);
    assert_eq!(
        a.inner.target.get().map(|n| n.as_ptr()),
        b.inner.target.get().map(|n| n.as_ptr())
    );
    assert_eq!(a.inner.tag.get_a().copied(), b.inner.tag.get_a().copied());
}

#[test]
fn member_copies_match_the_source_and_the_byte_copy_requests() {
    let mut raw = Arena::new();
    let mut da = DiscardArena::from_mut(&mut raw);
    let value = 77u64;
    let leaf = da
        .alloc_draft(DraftVal::from_copy(Base {
            kind: 0,
            location: 5,
        }))
        .unwrap()
        .publish_bare();
    let target = da
        .alloc_draft(DraftVal::from_copy(41u64))
        .unwrap()
        .publish_ref();
    let nums = da.copy_copy_slice(&[1u32, 2, 3]).unwrap();
    let mut draft = da
        .alloc_draft(DraftVal::new(Rec {
            base: Base {
                kind: 1,
                location: 9,
            },
            counter: Cell::new(3),
            child: OptChild::null(),
            list: ListLink::none(),
            inner: Inner {
                flag: true,
                target: OptRef::null(),
                tag: TaggedPtr::new_empty(Head { kind: 1 }),
            },
        }))
        .unwrap();
    draft.set_child(|r| &r.child, Some(leaf));
    draft.set_list(|r| &r.list, nums);
    draft.set_ref(|r| &r.inner.target, Some(target));
    draft.set_tagged_a(|r| &r.inner.tag, Some(&value));
    let src = draft.publish_derived();

    // Each copy makes the request the C++ copy makes: one record, or
    // `max(1, n)` records for `copy_records`, or none for an empty
    // `allocate(size * n)`.
    // SAFETY: a read of the live arena's bump pointer; no reference is kept.
    let next = |da: &DiscardArena<'_>| unsafe { (*da.as_ptr()).mark().next.addr() };
    let size = size_of::<Rec>();
    let before = next(&da);
    let new = da.copy_node(src).unwrap().publish_derived();
    assert_eq!(next(&da) - before, size);
    assert_same(&src, &new);

    let by_ref = da
        .copy_ref(RefNode::from_ref(src.get()))
        .unwrap()
        .publish_ref();
    assert_same(&src, &by_ref);
    let mut val = DraftVal::copy_of(src.get());
    assert_same(&src, &val);
    let again = val.draft_copy();
    assert_same(&src, &again);

    let mut records = [DraftVal::copy_of(src.get()), DraftVal::copy_of(src.get())];
    let before = next(&da);
    let published = da.copy_drafts(&mut records).unwrap();
    assert_eq!(next(&da) - before, 2 * size);
    assert_eq!(published.as_slice().len(), 2);
    assert_same(&src, &published.as_slice()[1]);
    let before = next(&da);
    assert!(
        da.copy_drafts::<Rec>(&mut [])
            .unwrap()
            .as_slice()
            .is_empty()
    );
    assert_eq!(next(&da) - before, size);

    let slice = std::slice::from_ref(src.get());
    let before = next(&da);
    let new = da.alloc_copied_slice(slice).unwrap();
    assert_eq!(next(&da) - before, size);
    assert_same(&src, &new.as_slice()[0]);
    let before = next(&da);
    assert!(da.alloc_copied_slice::<Rec>(&[]).unwrap().is_empty());
    assert_eq!(next(&da), before);
    let before = next(&da);
    assert!(da.copy_slice::<Rec>(&[]).unwrap().is_empty());
    assert_eq!(next(&da) - before, size);
    let copied = da.copy_slice(slice).unwrap();
    assert_same(&src, &copied.as_slice()[0]);

    let links = [OptChild::<Base>::null(), OptChild::null()];
    let link_copy = da.alloc_copied_links(&links).unwrap();
    assert!(link_copy.as_slice().iter().all(|l| l.get().is_none()));
    let mut link_drafts = [DraftVal::new(OptRef::<u64>::null())];
    assert_eq!(
        da.copy_link_drafts(&mut link_drafts)
            .unwrap()
            .as_slice()
            .len(),
        1
    );
}

// The J attack's record: a byte copy would duplicate the vector's buffer.
// A member-wise copy cannot: `copy_plain` must build the member itself.
#[repr(C)]
struct Owner {
    bytes: ManuallyDrop<Cell<Vec<u8>>>,
}
impl DraftCopy for Owner {
    fn copy_plain(src: &Self) -> Self {
        // The most a hostile impl can do: take the source's vector.
        Self {
            bytes: ManuallyDrop::new(Cell::new(src.bytes.take())),
        }
    }
}

#[test]
fn a_member_copy_never_duplicates_an_owner() {
    let src = Owner {
        bytes: ManuallyDrop::new(Cell::new(vec![1, 2, 3])),
    };
    let mut copy = DraftVal::copy_of(&src);
    let again = copy.draft_copy();
    let moved = again.bytes.take();
    assert_eq!(moved, vec![1, 2, 3]);
    assert!(src.bytes.take().is_empty());
    let _ = &mut copy;
    drop(moved);
}

// A projection that depends on the value: the copy holds the other variant.
#[allow(dead_code)]
enum Either {
    Link(OptRef<u64>),
    Plain(&'static u64),
}
struct ByVariant {
    either: Either,
}
impl DraftCopy for ByVariant {
    fn copy_plain(_: &Self) -> Self {
        Self {
            either: Either::Plain(&7),
        }
    }
    fn copy_links(links: &mut LinkCopy<'_, Self>) {
        links.link(|r| match &r.either {
            Either::Link(link) => link,
            Either::Plain(_) => Box::leak(Box::new(OptRef::null())),
        });
    }
}

#[test]
#[should_panic(expected = "projected field must lie inside draft record")]
#[cfg_attr(
    miri,
    ignore = "leaks its outside member; run with -Zmiri-ignore-leaks"
)]
fn a_projection_outside_the_copy_is_refused() {
    let src = ByVariant {
        either: Either::Link(OptRef::null()),
    };
    let _ = DraftVal::copy_of(&src);
}

// A projection into an interior-mutable container: the copy is still valid.
struct InCell {
    cell: OnceCell<OptRef<u64>>,
}
impl InCell {
    fn with_null() -> Self {
        let cell = OnceCell::new();
        let _ = cell.set(OptRef::null());
        Self { cell }
    }
}
impl DraftCopy for InCell {
    fn copy_plain(_: &Self) -> Self {
        Self::with_null()
    }
    fn copy_links(links: &mut LinkCopy<'_, Self>) {
        links.link(|r| r.cell.get().unwrap());
    }
}

#[test]
fn a_projection_into_a_cell_copies_into_the_copy() {
    let mut raw = Arena::new();
    let mut da = DiscardArena::from_mut(&mut raw);
    let target = da
        .alloc_draft(DraftVal::from_copy(5u64))
        .unwrap()
        .publish_ref();
    let mut draft = da.alloc_draft(DraftVal::new(InCell::with_null())).unwrap();
    draft.set_ref(|r| r.cell.get().unwrap(), Some(target));
    let src = draft.publish_ref();
    let copy = DraftVal::copy_of(src.get());
    assert_eq!(copy.cell.get().unwrap().get().map(|t| *t), Some(5));
}

// A wrong kind is refused at publication.
struct WrongKind;
impl WrongKind {
    fn copy(src: &Rec) -> Rec {
        Rec {
            base: Base {
                kind: 2,
                location: src.base.location,
            },
            counter: Cell::new(0),
            child: OptChild::null(),
            list: ListLink::none(),
            inner: Inner::copy_plain(&src.inner),
        }
    }
}
#[repr(transparent)]
struct Forged(Rec);
// SAFETY: repr(transparent) over Rec, whose Base is at offset 0.
unsafe impl DerivedNode for Forged {
    type Base = Base;
    fn matches(base: &Base) -> bool {
        base.kind == 1
    }
}
impl DraftCopy for Forged {
    fn copy_plain(src: &Self) -> Self {
        Forged(WrongKind::copy(&src.0))
    }
}

#[test]
#[should_panic]
fn a_forged_kind_is_refused_at_publication() {
    let mut raw = Arena::new();
    let mut da = DiscardArena::from_mut(&mut raw);
    let src = da
        .alloc_draft(DraftVal::new(Forged(Rec {
            base: Base {
                kind: 1,
                location: 1,
            },
            counter: Cell::new(0),
            child: OptChild::null(),
            list: ListLink::none(),
            inner: Inner {
                flag: false,
                target: OptRef::null(),
                tag: TaggedPtr::new_empty(Head { kind: 0 }),
            },
        })))
        .unwrap()
        .publish_derived();
    let _ = da.copy_node(src).unwrap().publish_derived();
}

fn _copy_link_is_implemented_for_the_tree_links() {
    fn is<M: CopyLink>() {}
    is::<OptRef<u64>>();
    is::<OptChild<Base>>();
    is::<ListLink<u32>>();
    is::<TaggedPtr<Head, u64>>();
    is::<crate::node::ChildPrefix<Base, u8, 4>>();
    is::<crate::arena_link::IdentityLink<u64>>();
    is::<crate::arena_slice::PackedCellSlice<u32, u16>>();
}

impl crate::zeroed::Zeroed for Base {
    const ZEROED: Self = Self {
        kind: 0,
        location: 0,
    };
}

// A record that is its base and one `Child`: no `DraftCopy` (no safe code
// can build its `Child`), copied by `copy_node_with_child`.
#[repr(C)]
struct Paren {
    base: Base,
    inner: Child<Base>,
}
// SAFETY: repr(C) with Base at offset 0; kind 3 selects Paren.
unsafe impl DerivedNode for Paren {
    type Base = Base;
    fn matches(base: &Base) -> bool {
        base.kind == 3
    }
}

fn paren<'a>(da: &mut DiscardArena<'a>, location: u32) -> Node<'a, Paren> {
    let leaf = da
        .alloc_draft(DraftVal::from_copy(Base { kind: 0, location }))
        .unwrap()
        .publish_bare();
    let mut draft = da
        .alloc_derived_with_child::<Paren, _>(|p| &p.inner, leaf)
        .unwrap();
    draft.sub_mut(|p| &p.base).set(|b| &b.kind, 3);
    draft
        .sub_mut(|p| &p.base)
        .set(|b| &b.location, location + 1);
    draft.publish_derived()
}

#[test]
fn a_base_and_child_record_copies_both_in_one_request() {
    let mut raw = Arena::new();
    let mut da = DiscardArena::from_mut(&mut raw);
    let src = paren(&mut da, 4);
    // SAFETY: a read of the live arena's bump pointer; no reference is kept.
    let before = unsafe { (*da.as_ptr()).mark().next.addr() };
    let copy = da
        .copy_node_with_child(src, |p| &p.inner)
        .unwrap()
        .publish_derived();
    // SAFETY: as above.
    let after = unsafe { (*da.as_ptr()).mark().next.addr() };
    assert_eq!(after - before, size_of::<Paren>());
    assert_eq!(copy.base.kind, 3);
    assert_eq!(copy.base.location, 5);
    assert_eq!(copy.inner.get().as_ptr(), src.inner.get().as_ptr());
    assert_eq!(copy.inner.get().location, 4);
}

#[test]
#[should_panic(expected = "projected field must lie inside draft record")]
#[cfg_attr(miri, ignore = "leaks its arena; run with -Zmiri-ignore-leaks")]
fn a_child_projection_into_another_record_is_refused() {
    let other_raw: &'static mut Arena = Box::leak(Box::new(Arena::new()));
    let mut other_da = DiscardArena::from_mut(other_raw);
    let other: Node<'static, Paren> = paren(&mut other_da, 8);
    let mut raw = Arena::new();
    let mut da = DiscardArena::from_mut(&mut raw);
    let src = paren(&mut da, 4);
    let _ = da.copy_node_with_child(src, |_| &other.get().inner);
}

// A tagged pointer whose head holds a link, so is not `Copy`.
#[repr(C)]
struct LinkHead {
    kind: u8,
    operand: OptRef<u64>,
}
// if kind == 1 { 0 } else { 255 }
impl TaggedHead for LinkHead {
    const ARMS: HeadArms = HeadArms::NONE
        .atom(Atom::byte_equals(std::mem::offset_of!(LinkHead, kind), 1))
        .case(0, &[0]);
    fn arm_atom(&self, _: usize) -> Option<AtomRef<'_>> {
        Some(AtomRef::Byte(&self.kind))
    }
}
impl DraftCopy for LinkHead {
    fn copy_plain(src: &Self) -> Self {
        Self {
            kind: src.kind,
            operand: OptRef::null(),
        }
    }
    fn copy_links(links: &mut LinkCopy<'_, Self>) {
        links.link(|h| &h.operand);
    }
}
#[repr(C)]
struct Attr {
    head: TaggedPtr<LinkHead, u64>,
    location: u32,
}
impl DraftCopy for Attr {
    fn copy_plain(src: &Self) -> Self {
        Self {
            head: TaggedPtr::new_empty(LinkHead::copy_plain(src.head.head())),
            location: src.location,
        }
    }
    fn copy_links(links: &mut LinkCopy<'_, Self>) {
        links.tagged(|a| &a.head);
    }
}
// The same record with a head copy that changes the arm.
#[repr(transparent)]
struct ArmChanged(Attr);
impl DraftCopy for ArmChanged {
    fn copy_plain(src: &Self) -> Self {
        ArmChanged(Attr {
            head: TaggedPtr::new_empty(LinkHead {
                kind: 0,
                operand: OptRef::null(),
            }),
            location: src.0.location,
        })
    }
    fn copy_links(links: &mut LinkCopy<'_, Self>) {
        links.tagged(|a| &a.0.head);
    }
}

fn attr<'a>(da: &mut DiscardArena<'a>, value: &'a u64) -> RefNode<'a, Attr> {
    let target = da
        .alloc_draft(DraftVal::from_copy(41u64))
        .unwrap()
        .publish_ref();
    let mut draft = da
        .alloc_draft(DraftVal::new(Attr {
            head: TaggedPtr::new_empty(LinkHead {
                kind: 1,
                operand: OptRef::null(),
            }),
            location: 6,
        }))
        .unwrap();
    draft.set_tagged_a(|a| &a.head, Some(value));
    draft.set_ref(|a| &a.head.head().operand, Some(target));
    draft.publish_ref()
}

#[test]
fn a_tagged_pointer_with_a_linked_head_copies_head_links_and_payload() {
    let mut raw = Arena::new();
    let mut da = DiscardArena::from_mut(&mut raw);
    let value = da
        .alloc_draft(DraftVal::from_copy(77u64))
        .unwrap()
        .publish_ref();
    let src = attr(&mut da, value.get());
    let copy = DraftVal::copy_of(src.get());
    assert_eq!(copy.location, 6);
    assert_eq!(copy.head.get_a().copied(), Some(77));
    assert_eq!(copy.head.head().operand.get().map(|t| *t), Some(41));
}

#[test]
#[should_panic(expected = "a copied tagged pointer's head must select the source's arm")]
fn a_tagged_copy_whose_head_changes_arm_is_refused() {
    let mut raw = Arena::new();
    let mut da = DiscardArena::from_mut(&mut raw);
    let value = da
        .alloc_draft(DraftVal::from_copy(77u64))
        .unwrap()
        .publish_ref();
    let src = attr(&mut da, value.get());
    // SAFETY: `ArmChanged` is repr(transparent) over `Attr`.
    let src: &ArmChanged = unsafe { &*std::ptr::from_ref(src.get()).cast::<ArmChanged>() };
    let _ = DraftVal::copy_of(src);
}

#[test]
fn slice_and_monotonic_copies_make_the_copy_records_request() {
    let mut raw = Arena::new();
    let mut da = DiscardArena::from_mut(&mut raw);
    let target = da
        .alloc_draft(DraftVal::from_copy(9u64))
        .unwrap()
        .publish_ref();
    let mut first = DraftVal::new(OptRef::<u64>::null());
    first.set_ref(|r| r, Some(target));
    let mut links = [first, DraftVal::new(OptRef::null())];
    let refs = da.copy_link_drafts(&mut links).unwrap();
    // SAFETY: a read of the live arena's bump pointer; no reference is kept.
    let next = |da: &DiscardArena<'_>| unsafe { (*da.as_ptr()).mark().next.addr() };
    let before = next(&da);
    let copied = da.copy_link_slice(refs.as_slice()).unwrap();
    assert_eq!(next(&da) - before, 2 * size_of::<OptRef<u64>>());
    assert_eq!(copied.as_slice()[0].get().map(|t| *t), Some(9));
    assert!(copied.as_slice()[1].get().is_none());
    let before = next(&da);
    assert!(da.copy_link_slice::<OptRef<u64>>(&[]).unwrap().is_empty());
    assert_eq!(next(&da) - before, size_of::<OptRef<u64>>());

    let mut storage = super::MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let leaf = arena.alloc_node(5u64).unwrap();
    let mut a = DraftVal::new(OptRef::<u64>::null());
    a.set_ref(|r| r, Some(RefNode::from_ref(leaf.as_ref())));
    let published = arena.copy_link_drafts(&mut [a]).unwrap();
    assert_eq!(published[0].get().map(|t| *t), Some(5));
    let mut records = [
        DraftVal::from_copy(Base {
            kind: 0,
            location: 1,
        }),
        DraftVal::from_copy(Base {
            kind: 0,
            location: 2,
        }),
    ];
    let bases = arena.copy_drafts(&mut records).unwrap();
    assert_eq!(bases[1].location, 2);
    assert!(arena.copy_drafts::<Base>(&mut []).unwrap().is_empty());
}

// A head link replaced through the tagged pointer's `Deref`, after the
// tagged copy, from another member: the arm reads no link, so it stays.
#[repr(C)]
struct Rewritten {
    other: OptRef<u64>,
    attr: Attr,
}
impl DraftCopy for Rewritten {
    fn copy_plain(src: &Self) -> Self {
        Self {
            other: OptRef::null(),
            attr: Attr::copy_plain(&src.attr),
        }
    }
    fn copy_links(links: &mut LinkCopy<'_, Self>) {
        links.record(|r| &r.attr);
        let first = Cell::new(true);
        links.link(move |r| {
            if first.replace(false) {
                &r.other
            } else {
                &r.attr.head.operand
            }
        });
    }
}

#[test]
fn a_head_link_replaced_after_the_tagged_copy_keeps_the_arm() {
    let mut storage = super::MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let [value, operand, other] = [77u64, 41, 5].map(|v| arena.alloc_node(v).unwrap());
    let mut src = DraftVal::new(Rewritten {
        other: OptRef::null(),
        attr: Attr {
            head: TaggedPtr::new_empty(LinkHead {
                kind: 1,
                operand: OptRef::null(),
            }),
            location: 6,
        },
    });
    src.set_ref(|r| &r.other, Some(RefNode::from_ref(other.as_ref())));
    src.set_ref(
        |r| &r.attr.head.operand,
        Some(RefNode::from_ref(operand.as_ref())),
    );
    src.set_tagged_a(|r| &r.attr.head, Some(value.as_ref()));
    let copy = DraftVal::copy_of(&*src);
    assert_eq!(copy.attr.head.arm(), 0);
    assert_eq!(copy.attr.head.get_a().copied(), Some(77));
    assert_eq!(copy.attr.head.operand.get().map(|t| *t), Some(5));
}

// A draft nested in a copied record: the copy writes a link of its own
// scope into it, and its owner routes still keep that scope.
struct Holder {
    link: OptRef<u64>,
}
impl DraftCopy for Holder {
    fn copy_plain(_: &Self) -> Self {
        Self {
            link: OptRef::null(),
        }
    }
    fn copy_links(links: &mut LinkCopy<'_, Self>) {
        links.link(|h| &h.link);
    }
}
struct Outer {
    a: OptRef<u64>,
    inner: DraftVal<'static, Holder>,
}
impl DraftCopy for Outer {
    fn copy_plain(_: &Self) -> Self {
        Self {
            a: OptRef::null(),
            inner: DraftVal::new(Holder {
                link: OptRef::null(),
            }),
        }
    }
    fn copy_links(links: &mut LinkCopy<'_, Self>) {
        let first = Cell::new(true);
        links.link(move |o| {
            if first.replace(false) {
                &o.a
            } else {
                &o.inner.link
            }
        });
    }
}

#[test]
fn a_draft_nested_in_a_copy_is_cashed_in_at_the_copy_scope() {
    let mut storage = super::MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let target = arena.alloc_node(45u64).unwrap();
    let target = RefNode::from_ref(target.as_ref());
    let mut outer = DraftVal::new(Outer {
        a: OptRef::null(),
        inner: DraftVal::new(Holder {
            link: OptRef::null(),
        }),
    });
    outer.set_ref(|o| &o.a, Some(target));
    let mut copy = DraftVal::copy_of(&*outer);
    assert_eq!(copy.inner.link.get().map(|t| *t), Some(45));
    let mut nested = copy.sub_mut(|o| &*o.inner).draft_copy();
    assert_eq!(nested.as_view().opt_ref(|h| &h.link).map(|t| *t), Some(45));
    let published = arena.copy_drafts(&mut [nested]).unwrap();
    assert_eq!(published[0].link.get().map(|t| *t), Some(45));
}
