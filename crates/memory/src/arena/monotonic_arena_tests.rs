use super::{MonotonicArenaStorage, with_co_arena};
use crate::arena_link::Link;

struct Target {
    value: u32,
}

struct Holder {
    tag: u32,
    link: Link<Target>,
}

#[test]
fn co_arena_mutual_links_pass_miri() {
    with_co_arena::<Holder, Vec<u8>, _>(|arena, pool| {
        let file0 = pool
            .try_push_leaking_on_oom(|| Ok::<_, crate::BadAlloc>(b"hello world".to_vec()))
            .unwrap();
        let target = arena.alloc_node(Target { value: 55 }).unwrap();
        let holder = arena
            .alloc_node(Holder {
                tag: file0.data()[0] as u32,
                link: Link::null(),
            })
            .unwrap();
        holder.set_link(|h| &h.link, Some(target));
        file0.set_guard(Some(holder.as_ref()));
        // Grow pool across many reallocations while holding slices & guards.
        for i in 0..40u8 {
            let _ = pool
                .try_push_leaking_on_oom(|| Ok::<_, crate::BadAlloc>(vec![i; 8]))
                .unwrap();
        }
        let slice_from_file: &[u8] = &file0.data()[..5];
        let arena_pair = arena
            .alloc_node((slice_from_file, holder.as_ref()))
            .unwrap();
        assert_eq!(arena_pair.0, b"hello");
        assert_eq!(file0.guard().unwrap().link.get().unwrap().value, 55);
    });
}

#[test]
fn monotonic_links_and_erased_slices_work_under_miri() {
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let t1 = arena.alloc_node(Target { value: 42 }).unwrap();
    let t2 = arena.alloc_node(Target { value: 99 }).unwrap();
    let h = arena
        .alloc_node(Holder {
            tag: 7,
            link: Link::null(),
        })
        .unwrap();
    assert!(h.link.get().is_none());
    h.set_link(|x| &x.link, Some(t1));
    let borrowed_t1 = h.link.get().unwrap();
    assert_eq!(borrowed_t1.value, 42);
    // Overwriting the link keeps the previously borrowed target valid.
    h.set_link(|x| &x.link, Some(t2));
    assert_eq!(borrowed_t1.value, 42);
    assert_eq!(h.link.get().unwrap().value, 99);
    h.link.clear();
    assert!(h.link.get().is_none());
    assert_eq!(h.tag, 7);

    let slice = arena
        .copy_erased_slice(&[t1.as_ref(), t2.as_ref()])
        .unwrap();
    assert_eq!(slice.len(), 2);
    assert_eq!(slice[0].get().value, 42);
    assert_eq!(slice[1].get().value, 99);
}

#[test]
fn set_link_rejects_external_link() {
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let t = arena.alloc_node(Target { value: 1 }).unwrap();
    let h = arena
        .alloc_node(Holder {
            tag: 0,
            link: Link::null(),
        })
        .unwrap();
    let leaked_raw = Box::into_raw(Box::new(Link::<Target>::null()));
    // SAFETY: uniquely allocated box, reclaimed immediately after catch_unwind.
    let outside: &'static Link<Target> = unsafe { &*leaked_raw };
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        h.set_link(|_| outside, Some(t));
    }))
    .is_err();
    // SAFETY: `outside` is no longer referenced; reclaim the test allocation.
    unsafe { drop(Box::from_raw(leaked_raw)) };
    assert!(panicked);
}

#[test]
fn copy_link_works_and_rejects_external_links_under_miri() {
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let t1 = arena.alloc_node(Target { value: 42 }).unwrap();
    let h1 = arena
        .alloc_node(Holder {
            tag: 1,
            link: Link::null(),
        })
        .unwrap();
    let h2 = arena
        .alloc_node(Holder {
            tag: 2,
            link: Link::null(),
        })
        .unwrap();
    h1.set_link(|x| &x.link, Some(t1));
    h1.copy_link(|x| &x.link, h2, |x| &x.link);
    assert_eq!(h2.link.get().unwrap().value, 42);
    h1.link.clear();
    h1.copy_link(|x| &x.link, h2, |x| &x.link);
    assert!(h2.link.get().is_none());

    let leaked_raw = Box::into_raw(Box::new(Link::<Target>::null()));
    // SAFETY: uniquely allocated box, reclaimed immediately after catch_unwind.
    let outside: &'static Link<Target> = unsafe { &*leaked_raw };
    let src_panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        h1.copy_link(|_| outside, h2, |x| &x.link);
    }))
    .is_err();
    let dst_panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        h1.copy_link(|x| &x.link, h2, |_| outside);
    }))
    .is_err();
    // SAFETY: `outside` is no longer referenced; reclaim the test allocation.
    unsafe { drop(Box::from_raw(leaked_raw)) };
    assert!(src_panicked);
    assert!(dst_panicked);
}

#[test]
fn arena_slice_map_passes_miri() {
    use super::{ArenaSliceMap, SliceKeyHash};

    #[derive(Default)]
    struct KeyHash;
    impl SliceKeyHash<u64, u64> for KeyHash {
        fn hash(&self, tag: &u64, elements: &[u64]) -> u64 {
            tag ^ elements.len() as u64
        }
    }
    let mut map: ArenaSliceMap<u64, u64, u32, KeyHash> = ArenaSliceMap::new();
    let lookup_args = [10u64, 20, 30];
    map.insert(7, &lookup_args, &55).unwrap();
    assert_eq!(map.size(), 1);
    assert_eq!(map.get(7, &lookup_args), Some(55));
    assert_eq!(map.get(7, &lookup_args[..2]), None);
    assert_eq!(map.get(8, &lookup_args), None);
    // Colliding hashes (same tag ^ len) still compare tag and elements.
    map.insert(7, &[1, 2, 4], &66).unwrap();
    assert_eq!(map.get(7, &[1, 2, 4]), Some(66));
    assert_eq!(map.get(7, &[10, 20, 30]), Some(55));
}

use super::{Arena, ArenaRef, ExtTag};
use std::cell::Cell;
fn check_extended_node(raw_arena: &mut Arena) {
    // 1. ExtTag + ArenaRef::alloc_extended + ArenaNode::extended_extra
    #[repr(C)]
    struct ScopeBase {
        kind: ExtTag<ScopeBase, u64, 2>,
        id: u32,
        visit: Cell<u32>,
    }
    {
        let aref = ArenaRef::from_mut(raw_arena);
        let plain = aref
            .alloc_arena_node(ScopeBase {
                kind: ExtTag::new_base(0),
                id: 1,
                visit: Cell::new(0),
            })
            .unwrap();
        assert!(plain.extended_extra::<u64, 2>(|s| &s.kind).is_none());
        let ext = aref
            .alloc_extended::<ScopeBase, u64, 2>(
                || ScopeBase {
                    kind: ExtTag::new_base(0),
                    id: 2,
                    visit: Cell::new(7),
                },
                |s| &s.kind,
                999u64,
            )
            .unwrap();
        assert_eq!(ext.kind.raw(), 2);
        assert_eq!(ext.visit.get(), 7);
        assert_eq!(
            ext.extended_extra::<u64, 2>(|s| &s.kind).copied(),
            Some(999)
        );
    }
}
#[test]
fn ext_tag_and_discard_arena_pass_miri() {
    use super::DiscardArena;
    use crate::arena_slice::{ArenaSlice, ListLink, OptChildList, OptRefList};
    use crate::ast_node::{Atom, AtomRef};
    use crate::node::HeadArms;
    use crate::node::{
        ChildPrefix, DerivedNode, DraftVal, IndexOrMember, Node, OptChild, OptIdent, OptRef,
        RefNode, TaggedHead, TaggedPtr,
    };
    use crate::zeroed::Zeroed;

    let mut raw_arena = Arena::new();
    check_extended_node(&mut raw_arena);

    // 2. DiscardArena + DraftNode + DraftVal + DraftSlice + discard_scope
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
    struct DerivedRec {
        base: Base,
        child: OptChild<Base>,
        leaf: OptRef<LeafRec>,
        list: ListLink<u32>,
        children: OptChildList<Base>,
        refs: OptRefList<LeafRec>,
        prefix: ChildPrefix<Base, u8, 4>,
    }
    impl crate::CppDefault for DerivedRec {
        fn cpp_default() -> std::mem::MaybeUninit<Self> {
            std::mem::MaybeUninit::uninit()
        }
    }
    impl Zeroed for DerivedRec {
        const ZEROED: Self = Self {
            base: Base {
                kind: 0,
                location: 0,
            },
            child: OptChild::null(),
            leaf: OptRef::null(),
            list: ListLink::none(),
            children: OptChildList::none(),
            refs: OptRefList::none(),
            prefix: ChildPrefix::empty(),
        };
    }
    impl crate::node::DraftCopy for DerivedRec {
        fn copy_plain(src: &Self) -> Self {
            Self {
                base: src.base,
                ..Self::ZEROED
            }
        }
        fn copy_links(links: &mut crate::node::LinkCopy<'_, Self>) {
            links.link(|r| &r.child);
            links.link(|r| &r.leaf);
            links.link(|r| &r.list);
            links.link(|r| &r.children);
            links.link(|r| &r.refs);
            links.link(|r| &r.prefix);
        }
    }
    // SAFETY: repr(C) with Base at offset 0; kind 1 selects DerivedRec.
    unsafe impl DerivedNode for DerivedRec {
        type Base = Base;
        fn matches(base: &Base) -> bool {
            base.kind == 1
        }
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Head {
        kind: u8,
    }
    // if kind == 1 { 1 } else { 0 }
    impl TaggedHead for Head {
        const ARMS: HeadArms = HeadArms::NONE
            .atom(Atom::byte_equals(std::mem::offset_of!(Head, kind), 1))
            .case(1, &[0])
            .case(0, &[]);
        fn arm_atom(&self, _: usize) -> Option<AtomRef<'_>> {
            Some(AtomRef::Byte(&self.kind))
        }
    }
    #[repr(C)]
    struct LeafRec {
        id: OptIdent<u32>,
        tag: TaggedPtr<Head, u32, LeafRec, Base>,
        desig: IndexOrMember<u32, Base>,
    }
    impl Zeroed for LeafRec {
        const ZEROED: Self = Self {
            id: OptIdent::null(),
            tag: TaggedPtr::new_empty(Head { kind: 0 }),
            desig: IndexOrMember::empty(),
        };
    }

    let ident = 55u32;
    let mut da = DiscardArena::from_mut(&mut raw_arena);
    let mut leaf_draft = da.alloc_zeroed::<LeafRec>().unwrap();
    leaf_draft.set_ident(|l| &l.id, Some(&ident));
    leaf_draft.set_tagged_a(|l| &l.tag, Some(&ident));
    leaf_draft.set_index_member_member(|l| &l.desig, Some(&ident));
    let leaf = leaf_draft.publish_ref();
    assert_eq!(leaf.id.get().copied(), Some(55));
    assert_eq!(leaf.tag.get_a().copied(), Some(55));
    assert_eq!(leaf.desig.member().copied(), Some(55));

    let mut bare_draft = da
        .alloc_draft(DraftVal::from_copy(Base {
            kind: 0,
            location: 12,
        }))
        .unwrap();
    bare_draft.set(|b| &b.location, 13);
    let bare: Node<'_, Base> = bare_draft.publish_bare();

    let nums = da.copy_copy_slice(&[1u32, 2, 3]).unwrap();
    let child_slice = da.alloc_copied_slice::<u32>(&[]).unwrap();
    assert!(child_slice.is_empty());
    let _ = child_slice.publish();
    let c_slice = da.copy_opt_child_slice(&[Some(bare), None]).unwrap();
    let r_slice = da.copy_opt_ref_slice(&[Some(leaf)]).unwrap();

    let mut drv = da.alloc_zeroed::<DerivedRec>().unwrap();
    drv.sub_mut(|d| &d.base).set(|b| &b.kind, 1);
    drv.set_child(|d| &d.child, Some(bare));
    drv.set_ref(|d| &d.leaf, Some(leaf));
    drv.set_list(|d| &d.list, nums);
    drv.set_opt_child_list(|d| &d.children, c_slice);
    drv.set_opt_ref_list(|d| &d.refs, r_slice);
    drv.push_prefix_reading(|d| &d.prefix, bare, 9);
    let drv_node = drv.publish_derived();
    let up: Node<'_, Base> = drv_node.upcast();
    let back = up.downcast::<DerivedRec>().unwrap();
    assert_eq!(back.child.get().unwrap().location, 13);
    assert_eq!(back.leaf.get().unwrap().id.get().copied(), Some(55));
    assert_eq!(back.list.as_slice(), &[1, 2, 3]);
    assert_eq!(back.prefix.count(), 1);
    assert_eq!(back.prefix.reading(0).location, 13);
    assert_eq!(back.prefix.category(0), 9);

    // Clone inside discard_scope, verify rewind on Ok and retention on Err.
    let before_ok = da.bytes_reserved();
    let seen = da
        .discard_scope::<u32, ()>(|tmp| {
            let mut cloned = tmp.copy_node(back).unwrap();
            cloned.set_prefix_reading(|d| &d.prefix, 0, bare);
            let published = cloned.publish_derived();
            Ok(published.leaf.get().unwrap().id.get().copied().unwrap())
        })
        .unwrap();
    assert_eq!(seen, 55);
    assert_eq!(da.bytes_reserved(), before_ok);
    // Existing `back` remains valid after discard_scope rewind!
    assert_eq!(back.list.as_slice(), &[1, 2, 3]);

    // Exercise RefNode::from_ref + ArenaSlice::from_list_link
    let local_ref = RefNode::from_ref(leaf.get());
    assert_eq!(local_ref.id.get().copied(), Some(55));
    let borrowed_nums: ArenaSlice<'_, u32> = ArenaSlice::from_list_link(&back.list);
    assert_eq!(borrowed_nums.as_slice(), &[1, 2, 3]);

    // Exercise alloc_derived_with_child + DraftVal::set_link_node
    #[repr(C)]
    struct ParenWrap {
        base: Base,
        inner: crate::node::Child<Base>,
    }
    impl Zeroed for Base {
        const ZEROED: Self = Self {
            kind: 0,
            location: 0,
        };
    }
    // SAFETY: repr(C) with Base at offset 0; kind 2 selects ParenWrap.
    unsafe impl DerivedNode for ParenWrap {
        type Base = Base;
        fn matches(base: &Base) -> bool {
            base.kind == 2
        }
    }
    let mut pw = da
        .alloc_derived_with_child::<ParenWrap, _>(|p| &p.inner, bare)
        .unwrap();
    pw.sub_mut(|p| &p.base).set(|b| &b.kind, 2);
    let pw_node = pw.publish_derived();
    assert_eq!(pw_node.inner.get().location, 13);

    #[repr(C)]
    struct LinkRec {
        callee: crate::arena_link::Link<Base>,
    }
    impl Zeroed for LinkRec {
        const ZEROED: Self = Self {
            callee: crate::arena_link::Link::null(),
        };
    }
    let mut lr = da.alloc_zeroed::<LinkRec>().unwrap();
    lr.set_link_node(|r| &r.callee, Some(bare));
    let lr_ref = lr.publish_ref();
    assert_eq!(lr_ref.callee.get().unwrap().location, 13);
}

#[test]
fn sema_foundation_primitives_pass_miri() {
    use super::{ArenaGrowBuf, KeySlice, MonotonicArenaStorage};
    use crate::arena_link::RequiredCellLink;
    use crate::byte_string::DistinctStaticBytes;
    use crate::derived::Derived;
    use crate::storage_slot::{Keyed, StorageSlot};

    let mut store = MonotonicArenaStorage::new();
    let arena = store.monotonic();

    #[repr(C)]
    struct SelfRec {
        id: u32,
        canon: RequiredCellLink<SelfRec>,
    }
    let a = arena.allocate_uninit().unwrap().write_draft_with_self(|s| {
        crate::node::DraftVal::new(SelfRec {
            id: 1,
            canon: s.as_required_cell_link(),
        })
    });
    assert_eq!(a.as_ref().canon.get().id, 1);
    let b = arena.allocate_uninit().unwrap().write_draft_with_self(|s| {
        crate::node::DraftVal::new(SelfRec {
            id: 2,
            canon: s.as_required_cell_link(),
        })
    });
    b.set_required_link_ref(|r| &r.canon, a.as_ref());
    assert_eq!(b.as_ref().canon.get().id, 1);

    #[repr(C)]
    struct BaseE {
        kind: u8,
    }
    #[repr(C)]
    struct SubE {
        base: BaseE,
        extra: u32,
    }
    // SAFETY: repr(C) with BaseE at offset 0; kind 7 marks SubE.
    unsafe impl Derived for SubE {
        type Base = BaseE;
        fn matches(base: &BaseE) -> bool {
            base.kind == 7
        }
    }
    let sub = arena
        .alloc_node(SubE {
            base: BaseE { kind: 7 },
            extra: 99,
        })
        .unwrap();
    let up = sub.upcast();
    assert!(up.is::<SubE>());
    assert_eq!(up.cast::<SubE>().as_ref().extra, 99);
    assert_eq!(up.as_graph_ref().cast::<SubE>().extra, 99);

    let mut buf = ArenaGrowBuf::<u32>::empty();
    buf.append_in(arena, &[1, 2, 3]).unwrap();
    buf.append_in(arena, &[4; 20]).unwrap();
    assert_eq!(buf.len(), 23);
    assert_eq!(buf.last(), Some(4));
    assert_eq!(buf.as_slice()[0].get(), 1);
    // A copy appends into the same spare capacity, under a live view.
    let view = buf.as_slice();
    let mut other = buf;
    buf.append_in(arena, &[5]).unwrap();
    let after = buf.as_slice();
    other.append_in(arena, &[6]).unwrap();
    assert_eq!(view[22].get(), 4);
    assert_eq!(after[23].get(), 6);
    assert_eq!(buf.last(), Some(6));

    let words: Vec<u32> = buf.as_slice().iter().map(std::cell::Cell::get).collect();
    let ks = KeySlice::from_slice(&words);
    assert_eq!(ks.len(), 24);
    assert_eq!(ks.as_slice()[2], 3);

    let cstr = arena.copy_cstr(b"hello").unwrap();
    assert_eq!(cstr.as_c_str().to_bytes(), b"hello");

    static SENTINEL: DistinctStaticBytes<4> = DistinctStaticBytes::new(*b"abc\0");
    assert!(!SENTINEL.as_ptr().is_null());

    let heap: StorageSlot<Vec<Keyed<u32, u32>>> = StorageSlot::new(Vec::new());
    heap.push_max_heap(10, 5).unwrap();
    heap.push_max_heap(20, 9).unwrap();
    heap.push_max_heap(30, 2).unwrap();
    assert_eq!(heap.top_key(), Some(9));
    assert_eq!(heap.pop_max_heap().unwrap().value, 20);
    assert_eq!(heap.pop_max_heap().unwrap().value, 10);
    assert_eq!(heap.pop_max_heap().unwrap().value, 30);
    assert!(heap.pop_max_heap().is_none());

    #[repr(C)]
    struct ChainNode {
        val: u32,
        next: crate::arena_link::SameArenaLink<ChainNode>,
    }
    let n1 = arena
        .alloc_node(ChainNode {
            val: 1,
            next: crate::arena_link::SameArenaLink::null(),
        })
        .unwrap();
    let n2 = arena
        .alloc_node(super::ExtendedRecord {
            base: ChainNode {
                val: 2,
                next: crate::arena_link::SameArenaLink::null(),
            },
            extra: 77u32,
        })
        .unwrap();
    let n2_base = n2.base_node();
    n1.set_same_link(|c| &c.next, Some(n2_base));
    assert_eq!(n1.get_same_link(|c| &c.next).unwrap().as_ref().val, 2);
    assert_eq!(n2.as_ref().extra, 77);

    // Exercise Train 115 primitives: PackedRefSlice, CStrLink, set_required_link_ref,
    // alloc_extended, and GraphRef::extended_extra under Miri.
    #[repr(C)]
    struct TypeLike {
        canon: crate::arena_link::RequiredCellLink<TypeLike>,
        label: crate::arena_link::CStrLink,
        params: crate::arena_slice::PackedRefSlice<TypeLike, u32, u64>,
        tag: super::ExtTag<TypeLike, std::cell::Cell<u64>, 1>,
        val: u32,
    }
    let ta = arena.allocate_uninit().unwrap().write_draft_with_self(|s| {
        crate::node::DraftVal::new(TypeLike {
            canon: s.as_required_cell_link(),
            label: crate::arena_link::CStrLink::null(),
            params: crate::arena_slice::PackedRefSlice::empty(7),
            tag: super::ExtTag::new_base(0),
            val: 11,
        })
    });
    let tb = arena.allocate_uninit().unwrap().write_draft_with_self(|s| {
        crate::node::DraftVal::new(TypeLike {
            canon: s.as_required_cell_link(),
            label: crate::arena_link::CStrLink::null(),
            params: crate::arena_slice::PackedRefSlice::empty(13),
            tag: super::ExtTag::new_base(0),
            val: 22,
        })
    });
    tb.set_required_link_ref(|t| &t.canon, ta.as_ref());
    assert_eq!(tb.as_ref().canon.get().val, 11);
    ta.set_cstr_link(|t| &t.label, Some(cstr));
    assert_eq!(ta.as_ref().label.as_bytes(), Some(b"hello".as_slice()));
    let slice = arena.copy_slice(&[ta.as_ref(), tb.as_ref()]).unwrap();
    tb.set_ref_slice(|t| &t.params, slice);
    assert_eq!(tb.as_ref().params.len(), 2);
    assert_eq!(tb.as_ref().params.aux, 13);
    assert_eq!(tb.as_ref().params.as_ref_slice()[0].val, 11);
    assert_eq!(tb.as_ref().params.as_ref_slice()[1].val, 22);
    let extra = arena.alloc_node(999u64).unwrap();
    ta.set_ref_extra(|t| &t.params, extra.as_ref());
    assert_eq!(ta.as_ref().params.len(), 0);
    assert!(ta.as_ref().params.has_extra());
    assert_eq!(ta.as_ref().params.as_extra(), Some(&999u64));
    assert!(ta.as_ref().params.as_ref_slice().is_empty());

    let ext = arena
        .alloc_extended(
            || TypeLike {
                // SAFETY: `ta` lives in the same monotonic arena.
                canon: unsafe { crate::arena_link::RequiredCellLink::new(ta.as_ptr()) },
                label: crate::arena_link::CStrLink::null(),
                params: crate::arena_slice::PackedRefSlice::empty(0),
                tag: super::ExtTag::new_base(0),
                val: 33,
            },
            |t| &t.tag,
            std::cell::Cell::new(0x1234_5678u64),
        )
        .unwrap();
    let gref = ext.as_graph_ref();
    assert_eq!(
        gref.extended_extra::<std::cell::Cell<u64>, 1>(|t| &t.tag)
            .map(std::cell::Cell::get),
        Some(0x1234_5678u64)
    );
    assert!(
        ta.as_graph_ref()
            .extended_extra::<std::cell::Cell<u64>, 1>(|t| &t.tag)
            .is_none()
    );
}

#[test]
fn train116_primitives_pass_miri() {
    use crate::CppDefault;
    use crate::arena_h::KeySlice;
    use crate::arena_link::{Link, TaggedWordCell};
    use crate::arena_slice::PackedCellSlice;
    use crate::flat_map_h::{FlatMap, FlatMapEquiv, FlatMapHash};
    use crate::map_slots::FnvU64SliceHash;
    use crate::node::Node;
    use crate::storage_slot::StorageSlot;
    use crate::zeroed::Zeroed;
    use std::cell::Cell;
    use std::mem::MaybeUninit;

    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();

    // 1. TaggedWordCell with self-referential arm, AST Node arm, word arm, and clear/overwrite.
    impl crate::arena_link::LinkTarget for FakeAst {
        type Reach = crate::arena_link::reach::Whole;
    }
    #[repr(C)]
    struct FakeAst {
        kind: u32,
    }
    type FactsCell = TaggedWordCell<
        Cell<u8>,
        Cell<u8>,
        Cell<u32>,
        FakeAst,
        u32,
        u64,
        u16,
        FactsLike,
        i32,
        i64,
        u8,
        i16,
    >;
    #[repr(C)]
    struct FactsLike {
        data: FactsCell,
    }
    assert_eq!(size_of::<FactsLike>(), 16);

    let f1 = arena
        .alloc_node(FactsLike {
            data: TaggedWordCell::ZEROED,
        })
        .unwrap();
    let f2 = arena
        .alloc_node(FactsLike {
            data: TaggedWordCell::ZEROED,
        })
        .unwrap();
    assert_eq!(f1.as_ref().data.word(), 0);
    assert!(f1.as_ref().data.node().is_none());
    assert!(f1.as_ref().data.p0().is_none());
    assert!(f1.as_ref().data.p3().is_none());

    f1.as_ref().data.set_word(0xDEAD_BEEF);
    assert_eq!(f1.as_ref().data.word(), 0xDEAD_BEEF);

    let ast_node = arena.alloc_node(FakeAst { kind: 42 }).unwrap();
    // SAFETY: `ast_node` lives for `'id` in the monotonic arena.
    let ast_handle = unsafe { Node::from_ptr(ast_node.as_ptr()) };
    f1.set_tagged_node(|f| &f.data, Some(ast_handle));
    assert_eq!(f1.as_ref().data.node().unwrap().kind, 42);

    let v0 = arena.alloc_node(11u32).unwrap();
    let v7 = arena.alloc_node(-7i16).unwrap();
    f1.set_tagged_p0(|f| &f.data, Some(v0.as_ref()));
    assert_eq!(f1.as_ref().data.p0(), Some(&11u32));
    f1.set_tagged_p3(|f| &f.data, Some(f2.as_ref()));
    assert!(std::ptr::eq(f1.as_ref().data.p3().unwrap(), f2.as_ref()));
    f1.set_tagged_p7(|f| &f.data, Some(v7.as_ref()));
    assert_eq!(f1.as_ref().data.p7(), Some(&-7i16));
    f1.set_tagged_p7(|f| &f.data, None);
    assert_eq!(f1.as_ref().data.word(), 0);
    assert!(f1.as_ref().data.p0().is_none());

    // 2. PackedCellSlice + ArenaCellSlice<Link<FakeAst>> + packed_cell_slice.
    #[repr(C)]
    struct FnLike {
        defaults: PackedCellSlice<Link<FakeAst>, Cell<u32>>,
    }
    assert_eq!(size_of::<FnLike>(), 16);
    let fn1 = arena
        .alloc_node(FnLike {
            defaults: PackedCellSlice::ZEROED,
        })
        .unwrap();
    let fn2 = arena
        .alloc_node(FnLike {
            defaults: PackedCellSlice::ZEROED,
        })
        .unwrap();
    assert!(fn1.as_ref().defaults.as_opt_slice().is_none());
    let slice = arena.alloc_zeroed_cell_slice::<Link<FakeAst>>(2).unwrap();
    slice.set_node(1, Some(ast_handle));
    fn1.set_packed_cell_slice(|f| &f.defaults, slice);
    fn1.as_ref().defaults.aux.set(9);
    assert_eq!(fn1.as_ref().defaults.aux.get(), 9);
    let view = fn1.as_ref().defaults.as_opt_slice().unwrap();
    assert!(view[0].node().is_none());
    assert_eq!(view[1].node().unwrap().kind, 42);
    // Mutate existing slot via packed_cell_slice + shallow copy to fn2.
    let mut_view = fn1.packed_cell_slice(|f| &f.defaults).unwrap();
    mut_view.set_node(0, Some(ast_handle));
    let elem_node = mut_view.node_at(1);
    assert_eq!(elem_node.as_ref().node().unwrap().kind, 42);
    let linked_val = arena.alloc_node(777u32).unwrap();
    let link_holder = arena.alloc_node(Link::<u32>::null()).unwrap();
    link_holder.set_link_ref(|l| l, Some(linked_val.as_ref()));
    assert_eq!(link_holder.as_ref().get(), Some(&777u32));
    link_holder.set_link_ref(|l| l, None);
    assert!(link_holder.as_ref().get().is_none());
    fn2.set_packed_cell_slice(
        |f| &f.defaults,
        fn1.packed_cell_slice(|f| &f.defaults).unwrap(),
    );
    assert_eq!(
        fn2.as_ref().defaults.as_opt_slice().unwrap()[0]
            .node()
            .unwrap()
            .kind,
        42
    );

    // 3. FlatMapEquiv + find_by + FnvU64SliceHash::find_u64_tail + StorageSlot<Vec<u64>>.
    #[derive(Clone, Copy)]
    struct SliceKey<'a>(KeySlice<'a, u32>);
    impl PartialEq for SliceKey<'_> {
        fn eq(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }
    impl FlatMapEquiv<[u32]> for SliceKey<'_> {
        fn equiv(&self, query: &[u32]) -> bool {
            self.0.as_slice() == query
        }
    }
    impl CppDefault for SliceKey<'_> {
        fn cpp_default() -> MaybeUninit<Self> {
            MaybeUninit::uninit()
        }
    }
    #[derive(Default)]
    struct SliceKeyHash;
    impl FlatMapHash<SliceKey<'_>> for SliceKeyHash {
        fn hash(&self, key: &SliceKey<'_>) -> u64 {
            self.hash(key.0.as_slice())
        }
    }
    impl FlatMapHash<[u32]> for SliceKeyHash {
        fn hash(&self, key: &[u32]) -> u64 {
            let mut h = key.len() as u64;
            for &x in key {
                h = (h ^ x as u64).wrapping_mul(31);
            }
            h
        }
    }
    let map: StorageSlot<FlatMap<SliceKey<'_>, u32, SliceKeyHash>> =
        StorageSlot::new(FlatMap::new());
    let stored = arena.copy_slice(&[1u32, 2, 3]).unwrap();
    map.insert(&SliceKey(KeySlice::from_slice(stored)), &77)
        .unwrap();
    let stack_probe = [1u32, 2, 3];
    assert_eq!(map.find_by(&stack_probe[..]), Some(77));
    assert_eq!(map.find_by(&[1u32, 2][..]), None);

    let words: StorageSlot<Vec<u64>> = StorageSlot::new(Vec::new());
    for w in [10u64, 20, 30, 20, 30] {
        words.push(w).unwrap();
    }
    assert!(words.halves_equal(1, 3));
    assert!(!words.halves_equal(0, 3));
    let copied = words.copy_tail_to_arena(3, arena).unwrap();
    assert_eq!(copied, &[20u64, 30]);
    assert_eq!(
        words.fnv_hash_tail(3),
        crate::map_slots::fnv_u64_slice_hash(&[20u64, 30])
    );
    let atom_map: StorageSlot<FlatMap<KeySlice<'_, u64>, u32, FnvU64SliceHash>> =
        StorageSlot::new(FlatMap::new());
    atom_map
        .insert(&KeySlice::from_slice(copied), &555)
        .unwrap();
    assert_eq!(atom_map.find_u64_tail(&words, 3), Some(555));
    assert_eq!(atom_map.find_u64_tail(&words, 0), None);

    // 4. MonotonicArena::as_discard_arena + nested discard_scope + locked-sentinel soundness.
    let mut discard = arena.as_discard_arena();
    let permanent = arena.alloc_node(123u64).unwrap();
    let bytes_before = arena.bytes_reserved();
    let got: u64 = discard
        .discard_scope(|scope| {
            let tmp = scope
                .arena
                .alloc_draft(crate::node::DraftVal::from_copy(456u64))?;
            let inner: u64 = scope.arena.discard_scope(|inner_scope| {
                let tmp2 = inner_scope
                    .arena
                    .alloc_draft(crate::node::DraftVal::from_copy(789u64))?;
                Ok::<u64, crate::BadAlloc>(*tmp2.publish_ref().get())
            })?;
            Ok::<u64, crate::BadAlloc>(*tmp.publish_ref().get() + inner)
        })
        .unwrap();
    assert_eq!(got, 456 + 789);
    assert_eq!(*permanent.as_ref(), 123);
    assert_eq!(arena.bytes_reserved(), bytes_before);
}

#[test]
#[should_panic(expected = "cannot allocate permanent arena object during active DiscardScope")]
fn monotonic_alloc_inside_discard_scope_panics_soundly() {
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let mut discard = arena.as_discard_arena();
    let _ = discard.discard_scope(|_scope| {
        let _ = arena.alloc_node(99u64);
        Ok::<(), crate::BadAlloc>(())
    });
}

#[test]
fn train117_erased_extended_and_ast_link_pass_miri() {
    use super::MonotonicArenaStorage;
    use crate::arena_link::Link;
    use crate::arena_slice::EitherSliceDraft;
    use crate::node::Node;

    // (`alloc_extended_erased` is gone: an `EraseInArena` draft is `Copy`,
    // and a base holding an extended tag must not be.)
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let nums = arena.copy_slice(&[7u32, 8, 9]).unwrap();

    // Exercise `try_alloc_erased_slice_with` for empty and non-empty + error propagation.
    let empty = arena
        .try_alloc_erased_slice_with::<EitherSliceDraft<'_, u32, u64>, crate::BadAlloc>(
            0,
            |_| unreachable!(),
        )
        .unwrap();
    assert!(empty.is_empty());
    #[derive(Debug, PartialEq, Eq)]
    enum TestErr {
        Alloc,
        Custom(u8),
    }
    impl From<crate::BadAlloc> for TestErr {
        fn from(_: crate::BadAlloc) -> Self {
            Self::Alloc
        }
    }
    let err_res =
        arena.try_alloc_erased_slice_with::<EitherSliceDraft<'_, u32, u64>, TestErr>(3, |i| {
            if i == 1 {
                Err(TestErr::Custom(42))
            } else {
                Ok(EitherSliceDraft::from_left(nums))
            }
        });
    assert_eq!(err_res.err(), Some(TestErr::Custom(42)));

    // Exercise `MonotonicArena::set_ast_link` + external link rejection.
    #[repr(C)]
    struct AstHolder {
        facts: Link<u32>,
    }
    let target = arena.alloc_node(1234u32).unwrap();
    let holder = arena
        .alloc_node(AstHolder {
            facts: Link::null(),
        })
        .unwrap();
    // SAFETY: `holder` lives in the monotonic `'id` arena.
    let ast_node = unsafe { Node::from_ptr(holder.as_ptr()) };
    arena.set_ast_link(ast_node, |h| &h.facts, Some(target.as_ref()));
    assert_eq!(ast_node.facts.get(), Some(&1234u32));
    arena.set_ast_link(ast_node, |h| &h.facts, None);
    assert!(ast_node.facts.get().is_none());

    let leaked_raw = Box::into_raw(Box::new(Link::<u32>::null()));
    // SAFETY: uniquely allocated box reclaimed right after catch_unwind.
    let outside: &'static Link<u32> = unsafe { &*leaked_raw };
    let rejected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        arena.set_ast_link(ast_node, |_| outside, Some(target.as_ref()));
    }))
    .is_err();
    // SAFETY: `outside` is no longer referenced; reclaim test allocation.
    unsafe { drop(Box::from_raw(leaked_raw)) };
    assert!(rejected);
}

#[test]
fn train117_in_arena_draft_and_slice_map_pass_miri() {
    use super::{ArenaSliceMap, ExtTag, MonotonicArenaStorage};
    use crate::arena_link::{IdentityLink, Link, TaggedWordCell};
    use crate::arena_slice::{EitherSlice, EitherSliceDraft, PackedCellSlice};
    use crate::node::DraftVal;
    use crate::storage_slot::StorageSlot;
    use crate::zeroed::Zeroed;
    use std::cell::Cell;

    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let mut other_storage = MonotonicArenaStorage::new();
    let other_arena = other_storage.monotonic();

    // 1. InArena + own_ref + TaggedWordCell::graph + snapshot/restore via DraftVal.
    #[repr(C)]
    struct ExtBase {
        tag: ExtTag<ExtBase, u64, 1>,
        val: u32,
    }
    impl Zeroed for ExtBase {
        const ZEROED: Self = Self {
            tag: ExtTag::new_base(0),
            val: 0,
        };
    }
    type SnapshotCell = TaggedWordCell<
        Cell<u8>,
        Cell<u8>,
        Cell<u32>,
        u8,
        u32,
        (),
        (),
        (),
        (),
        (),
        (),
        u64,
        ExtBase,
    >;
    #[repr(C)]
    struct SnapRec {
        link: Link<u32>,
        ident: IdentityLink<u64>,
        data: SnapshotCell,
        children: EitherSlice<u32, u64>,
        packed: PackedCellSlice<Link<u32>, u16>,
    }
    impl Zeroed for SnapRec {
        const ZEROED: Self = Self {
            link: Link::null(),
            ident: IdentityLink::null(),
            data: TaggedWordCell::ZEROED,
            children: EitherSlice::ZEROED,
            packed: PackedCellSlice::ZEROED,
        };
    }
    impl crate::node::DraftCopy for SnapRec {
        fn copy_plain(src: &Self) -> Self {
            Self {
                data: TaggedWordCell::empty(
                    Cell::new(src.data.head0.get()),
                    Cell::new(src.data.head1.get()),
                    Cell::new(src.data.tail.get()),
                ),
                packed: PackedCellSlice::empty(src.packed.aux),
                ..Self::ZEROED
            }
        }
        fn copy_links(links: &mut crate::node::LinkCopy<'_, Self>) {
            links.link(|r| &r.link);
            links.link(|r| &r.ident);
            links.link(|r| &r.data);
            links.link(|r| &r.children);
            links.link(|r| &r.packed);
        }
    }

    let n1 = arena.alloc_node(10u32).unwrap();
    let n2 = arena.alloc_node(20u32).unwrap();
    let id1 = arena.alloc_node(100u64).unwrap();
    let id2 = arena.alloc_node(200u64).unwrap();
    let ext = arena
        .alloc_extended_draft::<ExtBase, u64, 1>(
            || {
                let mut d = DraftVal::<ExtBase>::zeroed();
                d.set(|e| &e.val, 77);
                d
            },
            |e| &e.tag,
            DraftVal::from_copy(0xABCD_EF01u64),
        )
        .unwrap();

    let rec = arena.alloc_draft(DraftVal::<SnapRec>::zeroed()).unwrap();
    let rec_ref: &SnapRec = rec.as_ref();
    let owned = arena.own_ref(rec_ref);
    owned.set_link_ref(|r| &r.link, Some(n1.as_ref()));
    owned.set_identity_link(|r| &r.ident, Some(id1.as_ref()));
    owned.data.head0.set(3);
    owned.data.head1.set(5);
    owned.data.tail.set(0x99);
    owned.set_tagged_graph(|r| &r.data, Some(ext.as_graph_ref()));
    let left_slice = arena.copy_slice(&[1u32, 2, 3]).unwrap();
    owned.set_either_slice(|r| &r.children, EitherSliceDraft::from_left(left_slice));

    // Verify GraphRef provenance preserved through TaggedWordCell::graph().
    let gref = rec_ref.data.graph().unwrap();
    assert_eq!(gref.val, 77);
    assert_eq!(
        gref.extended_extra::<u64, 1>(|e| &e.tag).copied(),
        Some(0xABCD_EF01u64)
    );

    // Snapshot into StorageSlot<Vec<DraftVal>>, mutate, then restore cleanly.
    let slot: StorageSlot<Vec<DraftVal<'_, SnapRec>>> = StorageSlot::new(Vec::new());
    slot.push_non_drop(DraftVal::copy_of(rec_ref)).unwrap();

    owned.set_link_ref(|r| &r.link, Some(n2.as_ref()));
    owned.set_identity_link(|r| &r.ident, Some(id2.as_ref()));
    owned.data.head0.set(9);
    owned.set_tagged_p7(|r| &r.data, Some(id2.as_ref()));
    assert_eq!(rec_ref.link.get(), Some(&20u32));
    assert_eq!(rec_ref.data.p7(), Some(&200u64));
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = rec_ref.data.graph();
        }))
        .is_err()
    );

    slot.visit_draft_at(0, |saved| {
        owned.copy_link_from_draft(|r| &r.link, saved, |r| &r.link);
        owned.copy_identity_link_from_draft(|r| &r.ident, saved, |r| &r.ident);
        owned.copy_tagged_word_cell_from_draft(|r| &r.data, saved, |r| &r.data);
    });
    assert_eq!(rec_ref.link.get(), Some(&10u32));
    assert_eq!(rec_ref.ident.borrow(), Some(&100u64));
    assert_eq!(rec_ref.data.head0.get(), 3);
    assert_eq!(rec_ref.data.head1.get(), 5);
    assert_eq!(rec_ref.data.tail.get(), 0x99);
    assert_eq!(
        rec_ref
            .data
            .graph()
            .unwrap()
            .extended_extra::<u64, 1>(|e| &e.tag)
            .copied(),
        Some(0xABCD_EF01u64)
    );

    // own_ref rejects stack and foreign-arena references.
    let stack_rec = SnapRec::ZEROED;
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = arena.own_ref(&stack_rec);
        }))
        .is_err()
    );
    let foreign = other_arena
        .alloc_draft(DraftVal::<SnapRec>::zeroed())
        .unwrap();
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = arena.own_ref(foreign.as_ref());
        }))
        .is_err()
    );

    // 2. alloc_zeroed_draft_slice + in-place sort + publish_slice & publish_cell_slice.
    let mut ds = arena.alloc_zeroed_draft_slice::<Link<u32>>(2).unwrap();
    ds.as_mut_slice()[0].set_link_ref(|l| l, Some(n2.as_ref()));
    ds.as_mut_slice()[1].set_link_ref(|l| l, Some(n1.as_ref()));
    ds.as_mut_slice().sort_by_key(|d| *d.get().unwrap());
    let cell_slice = ds.publish_cell_slice();
    owned.set_packed_cell_slice(|r| &r.packed, cell_slice);
    assert_eq!(rec_ref.packed.as_slice()[0].get(), Some(&10u32));
    assert_eq!(rec_ref.packed.as_slice()[1].get(), Some(&20u32));

    let mut d1 = DraftVal::<Link<u32>>::zeroed();
    d1.set_link_ref(|l| l, Some(n1.as_ref()));
    let copied = arena.copy_link_drafts(&mut [d1]).unwrap();
    assert_eq!(copied[0].get(), Some(&10u32));

    // 3. ArenaSliceMap::get (non-empty and empty).
    #[derive(Default)]
    struct KH;
    impl super::SliceKeyHash<u64, u64> for KH {
        fn hash(&self, id: &u64, elements: &[u64]) -> u64 {
            id ^ elements.len() as u64
        }
    }
    let mut map: ArenaSliceMap<u64, u64, u32, KH> = ArenaSliceMap::new();
    map.insert(1, &[5u64, 6], &42).unwrap();
    map.insert(2, &[], &99).unwrap();
    assert_eq!(map.get(1, &[5u64, 6]), Some(42));
    assert_eq!(map.get(1, &[5u64, 7]), None);
    assert_eq!(map.get(2, &[]), Some(99));
}

use crate::arena_link::LengthPrefixedU64Link;
use crate::zeroed::Zeroed;
#[repr(C)]
struct ParamLike {
    id: u32,
    key: LengthPrefixedU64Link,
    other: Link<ParamLike>,
}
impl Zeroed for ParamLike {
    const ZEROED: Self = Self {
        id: 0,
        key: LengthPrefixedU64Link::null(),
        other: Link::null(),
    };
}
fn check_storage_slots<'id>(
    arena: super::MonotonicArena<'id>,
    p1: super::ArenaNode<'id, ParamLike>,
    p3: super::ArenaNode<'id, ParamLike>,
) {
    use crate::storage_slot::{StorageSlot, VecPair};
    // 4. StorageSlot helpers (Vec<u64>, Vec<ArenaNode>, Vec<Vec<T>>, Vec<VecPair<T>>).
    let words: StorageSlot<Vec<u64>> = StorageSlot::new(Vec::new());
    words.reserve(8).unwrap();
    assert!(words.capacity() >= 8);
    words.assign_copy(&[1, 2, 4]).unwrap();
    words.bitor_at(1, 0x10);
    assert_eq!(words.at(1), 0x12);
    let prev = words.update_at(2, |v| {
        let old = *v;
        *v += 10;
        old
    });
    assert_eq!(prev, 4);
    assert_eq!(words.at(2), 14);
    assert_eq!(words.copy_to_arena(arena).unwrap(), &[1, 0x12, 14]);
    assert_eq!(words.copy_range_to_arena(0, 2, arena).unwrap(), &[1, 0x12]);

    let node_slot: StorageSlot<Vec<super::ArenaNode<'_, ParamLike>>> = StorageSlot::new(Vec::new());
    node_slot.push(p1).unwrap();
    node_slot.push(p3).unwrap();
    let node_refs = node_slot.copy_refs_to_arena(arena).unwrap();
    assert_eq!(node_refs.len(), 2);
    assert_eq!(node_refs[1].id, 7);

    let nested: StorageSlot<Vec<Vec<u32>>> = StorageSlot::new(Vec::new());
    nested.push_empty_vec().unwrap();
    nested.resize_empty_vecs(3).unwrap();
    assert_eq!(nested.len(), 3);
    assert!(nested.inner_is_empty(1));
    nested.inner_push(1, 10).unwrap();
    nested.inner_push(1, 20).unwrap();
    nested.inner_set_at(1, 0, 11);
    assert_eq!(nested.inner_len(1), 2);
    assert_eq!(nested.inner_at(1, 0), 11);
    nested.inner_resize(1, 4, 99).unwrap();
    assert_eq!(nested.inner_at(1, 3), 99);
    nested.inner_assign_copy(2, &[5, 6]).unwrap();
    nested.inner_insert_copy(2, &[7]).unwrap();
    let mut out = Vec::new();
    nested.inner_assign_to(2, &mut out).unwrap();
    nested.inner_insert_to(1, &mut out).unwrap();
    assert_eq!(out, vec![5, 6, 7, 11, 20, 99, 99]);
    assert_eq!(nested.inner_copy_to_arena(2, arena).unwrap(), &[5, 6, 7]);
    nested.inner_clear(1);
    assert!(nested.inner_is_empty(1));
    nested.clear_vecs();
    assert_eq!(nested.len(), 0);

    let pairs: StorageSlot<Vec<VecPair<u32>>> = StorageSlot::new(Vec::new());
    pairs.push_empty_pair().unwrap();
    assert!(pairs.first_is_empty(0) && pairs.second_is_empty(0));
    pairs.first_push(0, 1).unwrap();
    pairs.first_push(0, 2).unwrap();
    pairs.second_push(0, 3).unwrap();
    assert_eq!(pairs.first_len(0), 2);
    assert_eq!(pairs.first_at(0, 1), 2);
    assert_eq!(pairs.second_len(0), 1);
    assert_eq!(pairs.second_at(0, 0), 3);
    let mut combined = Vec::new();
    pairs.second_assign_to(0, &mut combined).unwrap();
    pairs.first_insert_to(0, &mut combined).unwrap();
    assert_eq!(combined, vec![3, 1, 2]);
    pairs.first_assign_to(0, &mut combined).unwrap();
    pairs.second_insert_to(0, &mut combined).unwrap();
    assert_eq!(combined, vec![1, 2, 3]);

    // Verify VecPair drops `first` before `second`.
    let drop_log = std::cell::RefCell::new(Vec::new());
    struct TrackDrop<'d>(&'d std::cell::RefCell<Vec<u8>>, u8);
    impl Drop for TrackDrop<'_> {
        fn drop(&mut self) {
            self.0.borrow_mut().push(self.1);
        }
    }
    {
        let mut vp = VecPair::new();
        vp.first.push(TrackDrop(&drop_log, 1));
        vp.second.push(TrackDrop(&drop_log, 2));
    }
    assert_eq!(&*drop_log.borrow(), &[1, 2]);
}

#[test]
fn train118_primitives_pass_miri() {
    use super::{KeySlice, MonotonicArenaStorage, U64Prefixed, arena_nodes_as_refs};
    use crate::arena_link::{LengthPrefixedU64Link, Link};
    use crate::arena_slice::{
        ArenaSlice, NullableArenaArrayRecord, ParallelLinkGroup3, all_some_refs, refs_as_opt_refs,
    };
    use crate::node::DraftVal;
    use crate::zeroed::Zeroed;
    use std::cell::Cell;

    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();

    // 1. LengthPrefixedU64Link + U64Prefixed (empty, non-empty, copy, DraftVal, exact bytes).
    assert_eq!(size_of::<LengthPrefixedU64Link>(), 8);
    assert_eq!(size_of::<U64Prefixed<'_>>(), 8);
    assert_eq!(size_of::<Option<U64Prefixed<'_>>>(), 8);

    let empty_key = arena.alloc_u64_prefixed(&[]).unwrap();
    assert!(empty_key.is_empty());
    assert_eq!(empty_key.len(), 0);
    assert_eq!(empty_key.as_slice(), &[]);

    let words_key = arena.alloc_u64_prefixed(&[11, 22, 33]).unwrap();
    assert_eq!(words_key.len(), 3);
    assert_eq!(words_key.as_slice(), &[11, 22, 33]);

    let p1 = arena.alloc_zeroed_node::<ParamLike>().unwrap();
    let p2 = arena.alloc_zeroed_node::<ParamLike>().unwrap();
    p1.set_link(|p| &p.other, Some(p2));
    assert!(p1.key.is_null());
    assert!(p1.key.get().is_none());
    assert!(p1.key.prefixed().is_none());

    // DraftVal::set_u64_prefixed + as_ref_node + ArenaSlice::from_draft_slice/ref/suffix.
    let mut draft_p = DraftVal::<ParamLike>::zeroed();
    draft_p.set(|p| &p.id, 7);
    draft_p.set_u64_prefixed(|p| &p.key, Some(empty_key));
    assert_eq!(draft_p.as_ref_node().id, 7);
    assert_eq!(draft_p.key.get(), Some(&[][..]));
    let one_slice = ArenaSlice::from_draft_ref(&draft_p);
    assert_eq!(one_slice.len(), 1);
    assert_eq!(one_slice.as_slice()[0].id, 7);
    assert!(one_slice.suffix(1).unwrap().is_empty());
    assert!(one_slice.suffix(2).is_none());
    let p3 = arena.alloc_draft(draft_p).unwrap();
    assert_eq!(p3.key.get(), Some(&[][..]));
    let mut draft_w = DraftVal::<ParamLike>::zeroed();
    draft_w.set_u64_prefixed(|p| &p.key, Some(words_key));
    let p4 = arena.alloc_draft(draft_w).unwrap();
    assert_eq!(p4.key.get(), Some(&[11u64, 22, 33][..]));
    assert_eq!(p4.key.prefixed().unwrap().as_ptr(), words_key.as_ptr());
    p4.key.clear();
    assert!(p4.key.is_null());

    // 2. ParallelLinkGroup3 (exact 40B, init, try_init_with, count==0, error rollback,
    //    parallel_a/b/c mutations, copy_from, replace_parallel_primary, panic checks).
    #[repr(C)]
    struct HeadLike {
        group: ParallelLinkGroup3<ParamLike, Cell<u32>, Link<u32>, Link<u64>, Link<u16>>,
        aux_link: Link<u32>,
        next: Link<HeadLike>,
    }
    impl Zeroed for HeadLike {
        const ZEROED: Self = Self {
            group: ParallelLinkGroup3::empty(Cell::new(0)),
            aux_link: Link::null(),
            next: Link::null(),
        };
    }
    assert_eq!(
        size_of::<ParallelLinkGroup3<ParamLike, Cell<u32>, Link<u32>, Link<u64>, Link<u16>>>(),
        40
    );

    let a_val = arena.alloc_node(101u32).unwrap();
    let b_val = arena.alloc_node(202u64).unwrap();
    let c_val = arena.alloc_node(303u16).unwrap();

    let h1 = arena.alloc_zeroed_node::<HeadLike>().unwrap();
    let h2 = arena.alloc_zeroed_node::<HeadLike>().unwrap();
    h1.set_link(|h| &h.next, Some(h2));
    h1.set_link_ref(|h| &h.aux_link, Some(a_val.as_ref()));
    h2.copy_link_from(|h| &h.aux_link, h1.as_ref(), |h| &h.aux_link);
    assert_eq!(h2.aux_link.get(), Some(&101u32));
    assert_eq!(h2.aux_link.ref_node().unwrap().get(), &101u32);

    // Empty try_init_parallel_group3_with (count == 0): allocates 4 x 8B = 32B, non-null ptrs.
    let h_empty = arena.alloc_zeroed_node::<HeadLike>().unwrap();
    let mark_before = arena.as_arena_ref().bytes_reserved();
    h_empty
        .try_init_parallel_group3_with::<_, _, _, _, _, crate::BadAlloc>(
            arena,
            |h| &h.group,
            0,
            |_, _, _, _| unreachable!(),
        )
        .unwrap();
    let _ = mark_before;
    assert!(h_empty.group.is_empty());
    assert!(!h_empty.group.a_ptr().is_null());
    assert!(!h_empty.group.b_ptr().is_null());
    assert!(!h_empty.group.c_ptr().is_null());
    assert!(h_empty.group.slice_a().is_empty());
    assert!(h_empty.parallel_a(|h| &h.group).unwrap().is_empty());

    // Error mid-loop leaves ParallelLinkGroup3 empty/unpublished.
    #[derive(Debug, PartialEq, Eq)]
    enum FillErr {
        Alloc,
        FailAt(usize),
    }
    impl From<crate::BadAlloc> for FillErr {
        fn from(_: crate::BadAlloc) -> Self {
            Self::Alloc
        }
    }
    let err = h_empty.try_init_parallel_group3_with::<_, _, _, _, _, FillErr>(
        arena,
        |h| &h.group,
        2,
        |i, _, _, _| {
            if i == 1 {
                Err(FillErr::FailAt(1))
            } else {
                Ok(p1.as_ref())
            }
        },
    );
    assert_eq!(err, Err(FillErr::FailAt(1)));
    assert!(h_empty.group.is_empty());

    // Non-empty try_init_parallel_group3_with + copy_from + parallel_a/b/c + replace_primary.
    h1.try_init_parallel_group3_with::<_, _, _, _, _, crate::BadAlloc>(
        arena,
        |h| &h.group,
        2,
        |i, da, db, dc| {
            if i == 0 {
                da.set_ref_node(0, Some(crate::node::RefNode::from_ref(a_val.as_ref())));
                db.set_graph(0, Some(b_val.as_graph_ref()));
                dc.set_arena_node(0, Some(c_val));
                Ok(p1.as_ref())
            } else {
                Ok(p2.as_ref())
            }
        },
    )
    .unwrap();
    h1.group.aux().set(42);
    assert_eq!(h1.group.len(), 2);
    assert_eq!(h1.group.aux().get(), 42);
    assert_eq!(h1.group.slice_a()[0].get(), Some(&101u32));
    assert!(h1.group.slice_a()[1].is_null());
    assert_eq!(h1.group.slice_b()[0].get(), Some(&202u64));
    assert_eq!(h1.group.slice_c()[0].get(), Some(&303u16));

    // Copy parallel links into h2 using init_parallel_group3 + alloc_zeroed_cell_array + copy_from.
    let nodes_vec = [p2, p3];
    let refs_view = arena_nodes_as_refs(&nodes_vec);
    assert_eq!(refs_view[1].id, 7);
    // Mutate interior Cell on p2 AFTER arena_nodes_as_refs to verify Stacked/Tree Borrows soundness.
    p2.set_link(|p| &p.other, Some(p3));
    assert_eq!(refs_view[0].other.get().unwrap().id, 7);

    let copied_primary = arena.copy_node_ref_slice(&nodes_vec).unwrap();
    let da2 = arena.alloc_zeroed_cell_array::<Link<u32>>(2).unwrap();
    da2.copy_from(1, h1.group.slice_a(), 0);
    h2.init_parallel_group3(|h| &h.group, copied_primary, Some(da2), None, None);
    assert_eq!(h2.group.slice_a()[1].get(), Some(&101u32));
    assert!(h2.group.slice_b().is_empty());
    assert!(h2.parallel_b(|h| &h.group).is_none());
    h2.parallel_a(|h| &h.group)
        .unwrap()
        .set_ref(0, Some(a_val.as_ref()));
    assert_eq!(h2.group.slice_a()[0].get(), Some(&101u32));

    // replace_parallel_primary: same length succeeds, different length panics.
    let replacement = arena.copy_slice(&[p3.as_ref(), p1.as_ref()]).unwrap();
    h2.replace_parallel_primary(|h| &h.group, replacement);
    assert_eq!(h2.group.primary()[0].id, 7);
    let one_elem = arena.copy_slice(&[p1.as_ref()]).unwrap();
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            h2.replace_parallel_primary(|h| &h.group, one_elem);
        }))
        .is_err()
    );
    // init_parallel_group3 length mismatch panics.
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            h2.init_parallel_group3(|h| &h.group, one_elem, Some(da2), None, None);
        }))
        .is_err()
    );
    // External ParallelLinkGroup3 rejection.
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            h1.replace_parallel_primary(|h| &h.next.get().unwrap().group, replacement);
        }))
        .is_err()
    );

    // 3. alloc_slice_with / try_alloc_slice_with / NullableArenaArrayRecord / all_some_refs / KeySlice::from_ref_slice.
    let empty_opt_slice: &[Option<&u32>] = arena.alloc_slice_with(0, |_| unreachable!()).unwrap();
    assert!(empty_opt_slice.is_empty());
    let filled_opt_slice: &[Option<&u32>] = arena
        .try_alloc_slice_with::<_, crate::BadAlloc>(2, |i| {
            Ok(if i == 0 { Some(a_val.as_ref()) } else { None })
        })
        .unwrap();
    assert!(all_some_refs(filled_opt_slice).is_none());
    let all_some = [Some(a_val.as_ref()), Some(a_val.as_ref())];
    let unwrapped = all_some_refs(&all_some).unwrap();
    assert_eq!(unwrapped.len(), 2);
    assert_eq!(*unwrapped[0], 101);
    let rewrapped = refs_as_opt_refs(unwrapped);
    assert_eq!(rewrapped[1], Some(&101u32));
    let ks = KeySlice::from_ref_slice(arena.copy_slice(unwrapped).unwrap());
    assert_eq!(ks.as_slice()[0], Some(&101u32));

    #[repr(C)]
    struct VarFactsLike {
        args: NullableArenaArrayRecord<u32>,
    }
    impl Zeroed for VarFactsLike {
        const ZEROED: Self = Self {
            args: NullableArenaArrayRecord::ZEROED,
        };
    }
    let vf = arena.alloc_zeroed_node::<VarFactsLike>().unwrap();
    assert!(vf.args.records().is_none());
    vf.set_nullable_array(|v| &v.args, Some(empty_opt_slice));
    assert_eq!(vf.args.records().unwrap().len(), 0);
    assert!(!vf.args.as_ptr().is_null());
    vf.set_nullable_array(|v| &v.args, Some(filled_opt_slice));
    assert_eq!(vf.args.records().unwrap()[0], Some(&101u32));
    assert!(vf.args.records().unwrap()[1].is_none());
    vf.set_nullable_array(|v| &v.args, None);
    assert!(vf.args.records().is_none());

    check_storage_slots(arena, p1, p3);
}

#[test]
fn own_graph_in_arena_same_link_and_extended_draft_extra() {
    use super::{Arena, ExtTag, MonotonicArena};
    use crate::arena_link::{Link, SameArenaLink};
    use crate::node::DraftVal;
    use std::cell::Cell;

    impl crate::arena_link::LinkTarget for Target {
        type Reach = crate::arena_link::reach::Narrow;
    }
    #[repr(C)]
    struct Target {
        id: u32,
    }
    #[repr(C)]
    struct Holder {
        tag: ExtTag<Holder, Link<Target>, 1>,
        same: SameArenaLink<Target>,
        count: Cell<u32>,
    }

    let mut backing = Arena::new();
    let arena = MonotonicArena::from_mut(&mut backing);
    let t1 = arena.alloc_node(Target { id: 11 }).unwrap();
    let t2 = arena.alloc_node(Target { id: 22 }).unwrap();

    let mut extra = DraftVal::<Link<Target>>::zeroed();
    extra.set_link_ref(|l| l, Some(t1.as_ref()));
    let h1 = arena
        .alloc_extended_with_draft_extra(
            || Holder {
                tag: ExtTag::new_base(0),
                same: SameArenaLink::null(),
                count: Cell::new(1),
            },
            |h| &h.tag,
            extra,
        )
        .unwrap();
    let h2 = arena
        .alloc_node(Holder {
            tag: ExtTag::new_base(0),
            same: SameArenaLink::null(),
            count: Cell::new(2),
        })
        .unwrap();

    // Recover ArenaNode via own_graph and read ExtendedRecord extra slot.
    let h1_reowned = arena.own_graph(h1.as_graph_ref());
    let extra_slot = h1_reowned
        .as_graph_ref()
        .extended_extra::<Link<Target>, 1>(|h| &h.tag)
        .expect("extended extra");
    assert_eq!(extra_slot.get().unwrap().id, 11);

    // InArena same-link set/get/copy.
    let in_h1 = arena.own_ref(h1.as_ref());
    assert!(in_h1.get_same_link(|h| &h.same).is_none());
    in_h1.set_same_link(|h| &h.same, Some(t2));
    assert_eq!(in_h1.get_same_link(|h| &h.same).unwrap().id, 22);
    in_h1.copy_same_link(|h| &h.same, h2, |h| &h.same);
    assert_eq!(h2.get_same_link(|h| &h.same).unwrap().id, 22);
}

#[test]
fn draft_val_new_setters_and_single_write_with_self_pass_miri() {
    use super::{Arena, MonotonicArena};
    use crate::arena_link::{
        CStrLink, IdentityLink, Link, RequiredCellLink, SameArenaLink, ValueLink,
    };
    use crate::arena_slice::PackedRefSlice;
    use crate::node::DraftVal;
    use crate::zeroed::Zeroed;

    impl crate::arena_link::LinkTarget for Target {
        type Reach = crate::arena_link::reach::Narrow;
    }
    #[repr(C)]
    struct Target {
        id: u32,
    }

    #[repr(C)]
    struct DraftLinks {
        val_ref: ValueLink<Target>,
        val_graph: ValueLink<Target>,
        same: SameArenaLink<Target>,
        cstr: CStrLink,
    }
    impl Zeroed for DraftLinks {
        const ZEROED: Self = Self {
            val_ref: ValueLink::ZEROED,
            val_graph: ValueLink::ZEROED,
            same: SameArenaLink::ZEROED,
            cstr: CStrLink::ZEROED,
        };
    }
    impl crate::node::DraftCopy for DraftLinks {
        fn copy_plain(src: &Self) -> Self {
            Self {
                val_ref: src.val_ref,
                val_graph: src.val_graph,
                ..Self::ZEROED
            }
        }
        fn copy_links(links: &mut crate::node::LinkCopy<'_, Self>) {
            links.link(|r| &r.cstr);
        }
    }

    #[repr(C)]
    struct TypeLike {
        kind: u8,
        canonical: RequiredCellLink<TypeLike>,
        unqualified: RequiredCellLink<TypeLike>,
        element: IdentityLink<TypeLike>,
        owner: IdentityLink<TypeLike>,
        entity: Link<Target>,
        params: PackedRefSlice<TypeLike, u32, Target>,
    }

    let mut backing = Arena::new();
    let arena = MonotonicArena::from_mut(&mut backing);
    let t1 = arena.alloc_node(Target { id: 10 }).unwrap();
    let t2 = arena.alloc_node(Target { id: 20 }).unwrap();
    let name = arena.copy_cstr(b"alpha").unwrap();

    // 1. DraftVal: set_value_link_ref, set_value_link_graph, set_same_link, set_cstr_link
    let mut dl = DraftVal::<DraftLinks>::zeroed();
    assert!(dl.val_ref.is_null());
    assert!(dl.val_graph.is_null());
    dl.set_value_link_ref(|r| &r.val_ref, Some(t1.as_ref()));
    dl.set_value_link_graph(|r| &r.val_graph, Some(t2.as_graph_ref()));
    dl.set_same_link(|r| &r.same, Some(t1));
    dl.set_cstr_link(|r| &r.cstr, Some(name));
    let dl_node = arena.alloc_draft(dl).unwrap();
    assert_eq!(dl_node.val_ref.get().unwrap().id, 10);
    assert_eq!(dl_node.val_graph.get().unwrap().id, 20);
    assert_eq!(dl_node.get_same_link(|r| &r.same).unwrap().id, 10);
    assert_eq!(dl_node.cstr.as_bytes(), Some(&b"alpha"[..]));

    // Clear back to None on a fresh draft.
    let mut dl_clear = DraftVal::copy_of(dl_node.as_ref());
    dl_clear.set_value_link_ref(|r| &r.val_ref, None);
    dl_clear.set_value_link_graph(|r| &r.val_graph, None);
    dl_clear.set_same_link(|r| &r.same, None);
    dl_clear.set_cstr_link(|r| &r.cstr, None);
    assert!(dl_clear.val_ref.is_null());
    assert!(dl_clear.val_graph.is_null());
    assert!(dl_clear.same.is_null());
    assert!(dl_clear.cstr.is_null());

    // 2. MonotonicSlot::write_draft_with_self
    let elem_ty = arena
        .allocate_uninit()
        .unwrap()
        .write_draft_with_self(|self_slot| {
            DraftVal::new(TypeLike {
                kind: 1,
                canonical: self_slot.as_required_cell_link(),
                unqualified: self_slot.as_required_cell_link(),
                element: IdentityLink::null(),
                owner: IdentityLink::null(),
                entity: Link::null(),
                params: PackedRefSlice::empty(0x1234),
            })
        });
    assert!(std::ptr::eq(elem_ty.canonical.get(), elem_ty.as_ref()));
    assert_eq!(elem_ty.params.aux, 0x1234);

    // Simulate TypeTable::insert_storage: allocate slot first, copy params second, single write!
    let slot = arena.allocate_uninit::<TypeLike>().unwrap();
    let params_slice = arena.copy_slice(&[elem_ty.as_ref()]).unwrap();
    let fn_ty = slot.write_draft_with_self(|self_slot| {
        let mut d = DraftVal::new(TypeLike {
            kind: 2,
            canonical: self_slot.as_required_cell_link(),
            unqualified: self_slot.as_required_cell_link(),
            element: IdentityLink::null(),
            owner: IdentityLink::null(),
            entity: Link::null(),
            params: PackedRefSlice::empty(0xABCD),
        });
        d.set_identity_link(|t| &t.element, Some(elem_ty.as_ref()));
        d.set_identity_link(|t| &t.owner, Some(elem_ty.as_ref()));
        d.set_link_graph(|t| &t.entity, Some(t1.as_graph_ref()));
        d.set_ref_slice(|t| &t.params, params_slice);
        d
    });
    assert!(std::ptr::eq(fn_ty.canonical.get(), fn_ty.as_ref()));
    assert!(std::ptr::eq(fn_ty.unqualified.get(), fn_ty.as_ref()));
    assert!(std::ptr::eq(
        fn_ty.element.borrow().unwrap(),
        elem_ty.as_ref()
    ));
    assert!(std::ptr::eq(
        fn_ty.owner.borrow().unwrap(),
        elem_ty.as_ref()
    ));
    assert_eq!(fn_ty.entity.get().unwrap().id, 10);
    assert_eq!(fn_ty.params.aux, 0xABCD);
    assert_eq!(fn_ty.params.as_ref_slice().len(), 1);
    assert!(std::ptr::eq(
        fn_ty.params.as_ref_slice()[0],
        elem_ty.as_ref()
    ));

    // Extra payload mode via DraftVal::set_ref_extra preserving `aux`.
    let sub_ty = arena
        .allocate_uninit()
        .unwrap()
        .write_draft_with_self(|self_slot| {
            let mut d = DraftVal::new(TypeLike {
                kind: 3,
                canonical: self_slot.as_required_cell_link(),
                unqualified: self_slot.as_required_cell_link(),
                element: IdentityLink::null(),
                owner: IdentityLink::null(),
                entity: Link::null(),
                params: PackedRefSlice::empty(0xBEEF),
            });
            d.set_ref_extra(|t| &t.params, t2.as_ref());
            d
        });
    assert_eq!(sub_ty.params.aux, 0xBEEF);
    assert_eq!(sub_ty.params.as_extra().unwrap().id, 20);

    // Out-of-record projection must panic cleanly.
    let outside: &'static ValueLink<Target> = &const { ValueLink::null() };
    let bad_proj = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut d = DraftVal::<DraftLinks>::zeroed();
        d.set_value_link_ref(|_| outside, Some(t1.as_ref()));
    }))
    .is_err();
    assert!(bad_proj);
}

#[test]
fn train120_hashed_spelling_and_discard_family_pass_miri() {
    use super::MonotonicArenaStorage;
    use crate::arena_slots::HashedSpelling;
    use crate::derived::FamilySlot;
    use crate::node::{AstRecord, DraftVal, LocatedBase};
    use crate::zeroed::Zeroed;

    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();

    // 2. MonotonicArena::copy_hashed_spelling + DraftVal::set_hashed_spelling + MonotonicSlot::write_draft
    #[repr(C)]
    struct IdentLike {
        spelling: HashedSpelling,
        id: u32,
        keyword: u8,
    }
    impl Zeroed for IdentLike {
        const ZEROED: Self = Self {
            spelling: HashedSpelling::EMPTY,
            id: 0,
            keyword: 0,
        };
    }
    let slot = arena.allocate_uninit::<IdentLike>().unwrap();
    let spelling = arena
        .copy_hashed_spelling(b"constexpr", 0x1234_5678)
        .unwrap();
    let mut id_draft = DraftVal::<IdentLike>::zeroed();
    id_draft.set_hashed_spelling(|i| &i.spelling, spelling);
    id_draft.set(|i| &i.id, 42);
    id_draft.set(|i| &i.keyword, 7);
    let ident = slot.write_draft(id_draft);
    assert_eq!(ident.spelling.bytes(), b"constexpr");
    assert_eq!(ident.spelling.hash(), 0x1234_5678);
    assert_eq!(ident.id, 42);
    assert_eq!(ident.keyword, 7);

    // 3. DiscardArena::alloc_family_zeroed inside discard_scope
    struct DiscFam;
    type DiscBase = LocatedBase<DiscFam, u8, ()>;
    type DiscLeaf = AstRecord<DiscBase, u64>;
    impl FamilySlot<1> for DiscFam {
        type Record = DiscLeaf;
    }

    let mut discard = arena.as_discard_arena();
    let mut perm_draft = discard
        .alloc_family_zeroed::<DiscFam, 1, u8, (), u64>(55)
        .unwrap();
    perm_draft.set(|d| &d.extra, 9001);
    let perm_node = perm_draft.publish();
    assert_eq!(perm_node.extra, 9001);
    assert_eq!(perm_node.base_.location, 55);
}
