use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
struct TestHead {
    kind: u8,
    alt: u8,
    loc: u32,
}

// match kind { 0 => 0, 1 => 1, 2 if alt != 0 => 2, 2 => 0, _ => 255 }
impl TaggedHead for TestHead {
    const ARMS: HeadArms = HeadArms::NONE
        .atom(Atom::byte_equals(std::mem::offset_of!(TestHead, kind), 0))
        .atom(Atom::byte_equals(std::mem::offset_of!(TestHead, kind), 1))
        .atom(Atom::byte_equals(std::mem::offset_of!(TestHead, kind), 2))
        .atom(Atom::byte_above(std::mem::offset_of!(TestHead, alt), 0))
        .case(0, &[0])
        .case(1, &[1])
        .case(2, &[2, 3])
        .case(0, &[2]);
    #[inline(always)]
    fn arm_atom(&self, index: usize) -> Option<AtomRef<'_>> {
        match index {
            0..=2 => Some(AtomRef::Byte(&self.kind)),
            3 => Some(AtomRef::Byte(&self.alt)),
            _ => None,
        }
    }
}

#[test]
fn ast_link_primitives_pass_miri() {
    let ident = 42u32;
    // SAFETY: `ident` lives through this test.
    let oi = unsafe { OptIdent::new(&ident) };
    assert_eq!(oi.get().copied(), Some(42));
    assert!(OptIdent::<u32>::null().get().is_none());

    let text = b"hello";
    // SAFETY: `text` is a live immutable slice.
    let sp = unsafe { SpellingLink::from_raw(text.as_ptr(), text.len() as u32) };
    assert_eq!(sp.bytes(), b"hello");
    assert_eq!(SpellingLink::empty().bytes(), b"");

    let mut idx_node = 10u64;
    let mut end_node = 20u64;
    // SAFETY: stack locals live for this test.
    let dm = unsafe { IndexOrMember::<u32, u64>::new_member(&ident) };
    assert_eq!(dm.member().copied(), Some(42));
    assert!(dm.index().is_none());
    assert!(dm.range_end().is_none());
    // SAFETY: stack locals live for this test.
    let di = unsafe { IndexOrMember::<u32, u64>::new_index(&mut idx_node, &mut end_node) };
    assert!(di.member().is_none());
    assert_eq!(*di.index().unwrap(), 10);
    assert_eq!(*di.range_end().unwrap(), 20);

    let mut tp = TaggedPtr::<TestHead, u32, u64, u16>::new_empty(TestHead {
        kind: 2,
        alt: 0,
        loc: 9,
    });
    assert_eq!(tp.loc, 9);
    // SAFETY: `ident` lives for this test and arm 0 matches `(kind=2, alt=0)`.
    unsafe { tp.set_a(&ident) };
    assert_eq!(tp.get_a().copied(), Some(42));
    assert!(tp.get_n2().is_none());
    // Changing `alt` changes active arm from 0 to 2 and clears payload!
    tp.update_head(|h| h.alt = 1);
    assert!(tp.get_a().is_none());
    assert!(tp.get_n2().is_none());
    let mut alt_node = 77u16;
    // SAFETY: `alt_node` lives for this test and arm 2 matches `(kind=2, alt=1)`.
    unsafe { tp.set_n2(&mut alt_node) };
    assert_eq!(*tp.get_n2().unwrap(), 77);
}

struct TestRec {
    tp: TaggedPtr<TestHead, u32, u64, u16>,
}

#[test]
fn declared_arms_select_in_case_order() {
    let arm = |kind, alt| TestHead { kind, alt, loc: 0 }.arm();
    assert_eq!(
        [
            arm(0, 0),
            arm(1, 0),
            arm(2, 0),
            arm(2, 1),
            arm(3, 0),
            arm(3, 1)
        ],
        [0, 1, 0, 2, NO_ARM, NO_ARM]
    );
}

#[test]
fn update_head_keeps_no_payload_after_a_panic() {
    let ident = 42u32;
    let mut d = DraftVal::new(TestRec {
        tp: TaggedPtr::new_empty(TestHead {
            kind: 0,
            alt: 0,
            loc: 0,
        }),
    });
    d.set_tagged_a(|r| &r.tp, Some(&ident));
    d.update_tagged_head(|r| &r.tp, |h| h.loc = 5);
    assert_eq!(d.tp.get_a().copied(), Some(42));
    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        d.update_tagged_head(
            |r| &r.tp,
            |h| {
                h.kind = 2;
                h.alt = 1;
                panic!("after the head changed");
            },
        )
    }));
    assert!(unwound.is_err());
    assert_eq!(d.tp.head().arm(), 2);
    assert!(d.tp.get_n2().is_none());
    assert!(d.tp.get_a().is_none());
}

/// A head whose projection lends its kind from elsewhere.
struct StrayHead {
    kind: u8,
}
static STRAY_KIND: u8 = 0;
impl TaggedHead for StrayHead {
    const ARMS: HeadArms = HeadArms::NONE
        .atom(Atom::byte_equals(std::mem::offset_of!(StrayHead, kind), 0))
        .case(0, &[0]);
    fn arm_atom(&self, _: usize) -> Option<AtomRef<'_>> {
        Some(AtomRef::Byte(if self.kind == 0 {
            &STRAY_KIND
        } else {
            &self.kind
        }))
    }
}

#[test]
#[should_panic(expected = "a tagged head's member must be lent at its stated place")]
fn a_member_lent_off_its_place_panics() {
    let tp = TaggedPtr::<StrayHead, u32>::new_empty(StrayHead { kind: 0 });
    let _ = tp.get_a();
}

use crate::arena_h::MonotonicArenaStorage;
use crate::arena_link::{IdentityLink, Link, ValueLink};
use crate::arena_slice::{
    ArenaSlice, ListLink, LocatedChildList, OptChildList, OptChildListCell, PackedCellSlice,
    PairedOptChildListCell, StableSliceCell, opt_child_slice_as_nodes,
};
use crate::derived::Derived;

impl crate::arena_link::LinkTarget for BaseAst {
    type Reach = crate::arena_link::reach::Whole;
}
#[repr(C)]
struct BaseAst {
    kind: u8,
    loc: u32,
}
impl Zeroed for BaseAst {
    const ZEROED: Self = Self { kind: 0, loc: 0 };
}

#[repr(C)]
struct DerivedAst {
    base: BaseAst,
    payload: u64,
}
impl Zeroed for DerivedAst {
    const ZEROED: Self = Self {
        base: BaseAst::ZEROED,
        payload: 0,
    };
}
// SAFETY: `DerivedAst` is `#[repr(C)]` with `BaseAst` at offset 0 and
// `matches` reads only `base.kind`.
unsafe impl DerivedNode for DerivedAst {
    type Base = BaseAst;
    fn matches(base: &BaseAst) -> bool {
        base.kind == 11
    }
}

impl crate::arena_link::LinkTarget for BaseGraph {
    type Reach = crate::arena_link::reach::Whole;
}
#[repr(C)]
struct BaseGraph {
    kind: u8,
}
#[repr(C)]
struct DerivedGraph {
    base: BaseGraph,
    secret: u64,
}
// SAFETY: `DerivedGraph` is `#[repr(C)]` with `BaseGraph` at offset 0.
unsafe impl Derived for DerivedGraph {
    type Base = BaseGraph;
    fn matches(base: &BaseGraph) -> bool {
        base.kind == 22
    }
}

#[repr(C)]
struct AstHolder {
    base: BaseAst,
    link_node: Link<BaseAst>,
    located: LocatedChildList<BaseAst>,
    stable: StableSliceCell<u32>,
    opt_cell: OptChildListCell<BaseAst>,
    paired: PairedOptChildListCell<BaseAst, u16>,
}
impl Zeroed for AstHolder {
    const ZEROED: Self = Self {
        base: BaseAst::ZEROED,
        link_node: Link::null(),
        located: LocatedChildList::none(),
        stable: StableSliceCell::none(),
        opt_cell: OptChildListCell::none(),
        paired: PairedOptChildListCell::empty(),
    };
}
// SAFETY: `AstHolder` is `#[repr(C)]` with `BaseAst` at offset 0.
unsafe impl DerivedNode for AstHolder {
    type Base = BaseAst;
    fn matches(base: &BaseAst) -> bool {
        base.kind == 12
    }
}

#[repr(C)]
struct RefHolder {
    link_ref: Link<u64>,
    link_node: Link<BaseAst>,
    ident_link: IdentityLink<u64>,
}
impl Zeroed for RefHolder {
    const ZEROED: Self = Self {
        link_ref: Link::null(),
        link_node: Link::null(),
        ident_link: IdentityLink::null(),
    };
}

#[repr(C)]
struct ViewRecord {
    tag: u32,
    link_r: Link<u64>,
    link_g: Link<BaseGraph>,
    link_n: Link<BaseAst>,
    id_link: IdentityLink<u64>,
    val_r: ValueLink<u64>,
    val_g: ValueLink<BaseGraph>,
    opt_c: OptChild<BaseAst>,
    opt_list: OptChildList<BaseAst>,
    opt_cell: OptChildListCell<BaseAst>,
    opt_r: OptRef<RefHolder>,
    opt_i: OptIdent<u64>,
    list: ListLink<u32>,
    packed: PackedCellSlice<u32, u32>,
}
impl Zeroed for ViewRecord {
    const ZEROED: Self = Self {
        tag: 0,
        link_r: Link::null(),
        link_g: Link::null(),
        link_n: Link::null(),
        id_link: IdentityLink::null(),
        val_r: ValueLink::null(),
        val_g: ValueLink::null(),
        opt_c: OptChild::null(),
        opt_list: OptChildList::none(),
        opt_cell: OptChildListCell::none(),
        opt_r: OptRef::null(),
        opt_i: OptIdent::null(),
        list: ListLink::none(),
        packed: PackedCellSlice::empty(0),
    };
}

fn make_derived<'id>(
    discard: &mut crate::arena_h::DiscardArena<'id>,
    loc: u32,
    payload: u64,
) -> Node<'id, BaseAst> {
    let mut d = discard.alloc_zeroed::<DerivedAst>().unwrap();
    d.set(|x| &x.base.kind, 11u8);
    d.set(|x| &x.base.loc, loc);
    d.set(|x| &x.payload, payload);
    d.publish_derived().upcast()
}

fn check_replaced_location<'id>(
    arena: crate::arena_h::MonotonicArena<'id>,
    discard: &mut crate::arena_h::DiscardArena<'id>,
    holder_node: Node<'id, AstHolder>,
    [n1, n2, n3]: [Node<'id, BaseAst>; 3],
) {
    let c_slice1 = discard.copy_child_slice(&[n1]).unwrap();
    arena.set_ast_located_child_list(holder_node, |h| &h.located, c_slice1);
    assert_eq!(holder_node.located.closing_location, 999);
    assert_eq!(holder_node.located.len(), 1);
    let mut iter_before = holder_node.located.iter();

    // Replace `located` while `iter_before` still holds a borrow of the first array.
    let c_slice2 = discard.copy_child_slice(&[n2, n3]).unwrap();
    arena.set_ast_located_child_list(holder_node, |h| &h.located, c_slice2);
    assert_eq!(
        iter_before
            .next()
            .unwrap()
            .downcast::<DerivedAst>()
            .unwrap()
            .payload,
        101
    );
    assert!(iter_before.next().is_none());
    let payloads: Vec<u64> = holder_node
        .located
        .iter()
        .map(|n| n.downcast::<DerivedAst>().unwrap().payload)
        .collect();
    assert_eq!(payloads, vec![202, 303]);
    assert_eq!(holder_node.located.closing_location, 999);
}
fn check_empty_prefix(arena: crate::arena_h::MonotonicArena<'_>) {
    // 2. Test `ArenaCellSlice::prefix` non-null empty sentinel.
    let cell_arr = arena.alloc_zeroed_cell_array::<u32>(3).unwrap();
    let empty_sentinel = cell_arr.prefix(0);
    assert!(!empty_sentinel.as_ptr().is_null());
    assert_eq!(empty_sentinel.len(), 0);
    assert!(empty_sentinel.as_slice().is_empty());
    let two_prefix = cell_arr.prefix(2);
    assert_eq!(two_prefix.len(), 2);
    assert_eq!(two_prefix.as_slice(), &[0, 0]);

    let sentinel_holder = arena
        .alloc_node(PackedCellSlice::<u32, u32>::empty(55))
        .unwrap();
    sentinel_holder.set_packed_cell_slice(|s| s, empty_sentinel);
    assert_eq!(sentinel_holder.as_opt_slice(), Some(&[][..]));
    assert!(!sentinel_holder.is_null());
}
fn check_derived_graph<'id>(
    arena: crate::arena_h::MonotonicArena<'id>,
    dg: crate::arena_h::ArenaNode<'id, DerivedGraph>,
) {
    // 4. A whole-reach link keeps the derived record's provenance through
    // the handle setters on `DraftVal`, `ArenaNode`, and `InArena`
    // (Miri SB+TB): `set_link_derived` took a plain `&D` and is gone.
    let dg_base = dg.as_graph_ref().upcast();
    let mut drv_draft = DraftVal::<ViewRecord>::zeroed();
    drv_draft.set_link_graph(|v| &v.link_g, Some(dg_base));
    assert_eq!(
        drv_draft
            .as_ref()
            .link_g
            .get_as::<DerivedGraph>()
            .unwrap()
            .secret,
        0x0bad_c0de
    );
    let drv_node = arena.alloc_draft(drv_draft).unwrap();
    drv_node.set_link_graph(|v| &v.link_g, None);
    assert!(drv_node.link_g.is_null());
    drv_node.set_link_graph(|v| &v.link_g, Some(dg_base));
    assert_eq!(
        drv_node
            .link_g
            .handle()
            .unwrap()
            .downcast::<DerivedGraph>()
            .unwrap()
            .secret,
        0x0bad_c0de
    );
    let in_arena_drv = arena.own_ref(drv_node.as_ref());
    in_arena_drv.set_link_graph(|v| &v.link_g, Some(dg_base));
    assert_eq!(
        in_arena_drv.link_g.get_as::<DerivedGraph>().unwrap().secret,
        0x0bad_c0de
    );
}
#[test]
fn stage0c_ast_setters_draft_view_and_slice_helpers_pass_miri() {
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let arena_ref = arena.as_arena_ref();
    let val64 = arena_ref.alloc(0x1234_5678_9abc_def0_u64).unwrap();
    let id64 = arena.alloc_node(0xfeed_face_u64).unwrap();
    let dg = arena
        .alloc_node(DerivedGraph {
            base: BaseGraph { kind: 22 },
            secret: 0x0bad_c0de,
        })
        .unwrap();
    let bg_handle = dg.as_graph_ref().upcast();

    let mut discard = arena.as_discard_arena();
    let n1 = make_derived(&mut discard, 1, 101);
    let n2 = make_derived(&mut discard, 2, 202);
    let n3 = make_derived(&mut discard, 3, 303);

    // 1. Test `LocatedChildList` interior mutation + `set_ast_*` setters.
    let mut holder_draft = discard.alloc_zeroed::<AstHolder>().unwrap();
    holder_draft.set(|h| &h.base.kind, 12u8);
    holder_draft.set(|h| &h.located.closing_location, 999u32);
    let holder_node = holder_draft.publish_derived();

    check_replaced_location(arena, &mut discard, holder_node, [n1, n2, n3]);

    // `set_ast_link_node` preserves derived provenance.
    arena.set_ast_link_node(holder_node, |h| &h.link_node, Some(n2));
    let linked = holder_node.link_node.node().unwrap();
    assert_eq!(linked.downcast::<DerivedAst>().unwrap().payload, 202);

    // `set_ast_stable_slice` (non-empty -> replaced -> empty).
    let nums1 = arena.copy_slice(&[10u32, 20, 30]).unwrap();
    let nums2 = arena.copy_slice(&[40u32, 50]).unwrap();
    arena.set_ast_stable_slice(holder_node, |h| &h.stable, nums1);
    let snap_nums = holder_node.stable.as_slice();
    arena.set_ast_stable_slice(holder_node, |h| &h.stable, nums2);
    assert_eq!(snap_nums, &[10, 20, 30]);
    assert_eq!(holder_node.stable.as_slice(), &[40, 50]);
    arena.set_ast_stable_slice(holder_node, |h| &h.stable, &[]);
    assert!(holder_node.stable.empty());
    assert!(holder_node.stable.begin().is_null());

    // `set_ast_opt_child_list_cell` + `as_nodes` + `opt_child_slice_as_nodes`.
    let opt_nodes_arena = arena.copy_slice(&[Some(n1), None, Some(n3)]).unwrap();
    let opt_arena_slice = ArenaSlice::from_opt_nodes(opt_nodes_arena);
    assert_eq!(opt_arena_slice.as_nodes().len(), 3);
    assert!(opt_arena_slice.as_nodes()[1].is_none());
    arena.set_ast_opt_child_list_cell(holder_node, |h| &h.opt_cell, opt_arena_slice);
    let cell_nodes = holder_node.opt_cell.as_nodes();
    assert_eq!(cell_nodes.len(), 3);
    assert_eq!(
        cell_nodes[0]
            .unwrap()
            .downcast::<DerivedAst>()
            .unwrap()
            .payload,
        101
    );
    assert!(cell_nodes[1].is_none());
    assert_eq!(
        cell_nodes[2]
            .unwrap()
            .downcast::<DerivedAst>()
            .unwrap()
            .payload,
        303
    );
    assert_eq!(
        opt_child_slice_as_nodes(holder_node.opt_cell.as_slice())[2]
            .unwrap()
            .downcast::<DerivedAst>()
            .unwrap()
            .payload,
        303
    );

    // `set_ast_paired` with `Some` and `None` designators.
    let desigs = ArenaSlice::from_slice(arena.copy_slice(&[7u16, 8, 9]).unwrap());
    arena.set_ast_paired(holder_node, |h| &h.paired, opt_arena_slice, Some(desigs));
    assert_eq!(holder_node.paired.elements_len(), 3);
    assert_eq!(
        holder_node.paired.designators_slice(),
        Some(&[7u16, 8, 9][..])
    );
    arena.set_ast_paired(holder_node, |h| &h.paired, opt_arena_slice, None);
    assert!(holder_node.paired.designators_slice().is_none());

    // `set_ast_ref_link`, `set_ast_ref_link_node`, `set_ast_ref_identity_link`.
    let ref_holder = discard.alloc_zeroed::<RefHolder>().unwrap().publish_ref();
    arena.set_ast_ref_link(ref_holder, |r| &r.link_ref, Some(val64));
    arena.set_ast_ref_link_node(ref_holder, |r| &r.link_node, Some(n3));
    arena.set_ast_ref_identity_link(ref_holder, |r| &r.ident_link, Some(id64.as_ref()));
    assert_eq!(ref_holder.link_ref.get().copied(), Some(*val64));
    assert_eq!(
        ref_holder
            .link_node
            .node()
            .unwrap()
            .downcast::<DerivedAst>()
            .unwrap()
            .payload,
        303
    );
    assert_eq!(ref_holder.ident_link.borrow().copied(), Some(0xfeed_face));

    check_empty_prefix(arena);

    // 3. Test `DraftVal` setters + `DraftView` (`as_view` outliving stack draft,
    // `from_ref`, all getters, and `ValueLink::handle`).
    let packed_vals = crate::arena_slice::ArenaCellSlice::from_copy_slice(
        arena.copy_slice(&[11u32, 22, 33]).unwrap(),
    );
    let (
        out_r,
        out_g,
        out_n,
        out_rn,
        out_id,
        out_vr,
        out_vg,
        out_oc,
        out_ol,
        out_ocl,
        out_or,
        out_oi,
        out_ls,
        out_ps,
    ) = {
        let mut draft = DraftVal::<ViewRecord>::zeroed();
        draft.set(|v| &v.tag, 777u32);
        draft.set_link_ref(|v| &v.link_r, Some(val64));
        draft.set_link_graph(|v| &v.link_g, Some(bg_handle));
        draft.set_link_node(|v| &v.link_n, Some(n1));
        draft.set_identity_link(|v| &v.id_link, Some(id64.as_ref()));
        draft.set_value_link_ref(|v| &v.val_r, Some(val64));
        draft.set_value_link_graph(|v| &v.val_g, Some(bg_handle));
        draft.set_opt_child(|v| &v.opt_c, Some(n2));
        draft.set_opt_child_nodes(|v| &v.opt_list, opt_nodes_arena);
        draft.set_opt_child_list_cell(|v| &v.opt_cell, opt_arena_slice);
        draft.set_opt_ref(|v| &v.opt_r, Some(ref_holder));
        draft.set_ident(|v| &v.opt_i, Some(id64.as_ref()));
        draft.set_list_slice(|v| &v.list, nums1);
        draft.set_packed_cell_slice(|v| &v.packed, packed_vals);

        // Check `as_ref` + `ValueLink::handle` + `OptChildList::as_nodes`.
        assert_eq!(draft.as_ref().tag, 777);
        assert_eq!(
            draft
                .as_ref()
                .val_g
                .handle()
                .unwrap()
                .downcast::<DerivedGraph>()
                .unwrap()
                .secret,
            0x0bad_c0de
        );
        assert_eq!(draft.as_ref().opt_list.as_nodes().len(), 3);

        let view = draft.as_view();
        assert_eq!(view.get().tag, 777);
        assert_eq!(view.tag, 777);
        // Exercise `DraftView::set_link_node` through `&DraftView` (replacing `n1` -> `n3` -> `n1`).
        view.set_link_node(|v| &v.link_n, Some(n3));
        assert_eq!(
            view.link_node(|v| &v.link_n)
                .unwrap()
                .downcast::<DerivedAst>()
                .unwrap()
                .payload,
            303
        );
        view.set_link_node(|v| &v.link_n, Some(n1));
        (
            view.link_ref(|v| &v.link_r),
            view.link_handle(|v| &v.link_g),
            view.link_node(|v| &v.link_n),
            view.link_ref_node(|v| &v.link_r),
            view.identity_ref(|v| &v.id_link),
            view.value_link_ref(|v| &v.val_r),
            view.value_link_handle(|v| &v.val_g),
            view.opt_child(|v| &v.opt_c),
            view.opt_child_nodes(|v| &v.opt_list),
            view.opt_child_cell_nodes(|v| &v.opt_cell),
            view.opt_ref(|v| &v.opt_r),
            view.opt_ident(|v| &v.opt_i),
            view.list_slice(|v| &v.list),
            view.packed_cell_slice(|v| &v.packed),
        )
    };
    // Stack `draft` is now dropped; every `'out` reference remains valid!
    assert_eq!(out_r.copied(), Some(*val64));
    assert_eq!(
        out_g.unwrap().downcast::<DerivedGraph>().unwrap().secret,
        0x0bad_c0de
    );
    assert_eq!(
        out_n.unwrap().downcast::<DerivedAst>().unwrap().payload,
        101
    );
    assert_eq!(*out_rn.unwrap(), *val64);
    assert_eq!(out_id.copied(), Some(0xfeed_face));
    assert_eq!(out_vr.copied(), Some(*val64));
    assert_eq!(
        out_vg.unwrap().downcast::<DerivedGraph>().unwrap().secret,
        0x0bad_c0de
    );
    assert_eq!(
        out_oc.unwrap().downcast::<DerivedAst>().unwrap().payload,
        202
    );
    assert_eq!(
        out_ol[2].unwrap().downcast::<DerivedAst>().unwrap().payload,
        303
    );
    assert_eq!(
        out_ocl[0]
            .unwrap()
            .downcast::<DerivedAst>()
            .unwrap()
            .payload,
        101
    );
    assert_eq!(out_or.unwrap().link_ref.get().copied(), Some(*val64));
    assert_eq!(out_oi.copied(), Some(0xfeed_face));
    assert_eq!(out_ls, &[10, 20, 30]);
    assert_eq!(out_ps, &[11, 22, 33]);

    // Also test `DraftView::from_ref` on an arena-stored record.
    let mut stored_draft = DraftVal::<ViewRecord>::zeroed();
    stored_draft.set_link_ref(|v| &v.link_r, Some(val64));
    stored_draft.set_opt_child_nodes(|v| &v.opt_list, opt_nodes_arena);
    let stored = arena.alloc_draft(stored_draft).unwrap();
    let ref_view = DraftView::from_ref(stored.as_ref());
    assert_eq!(ref_view.link_ref(|v| &v.link_r).copied(), Some(*val64));
    assert_eq!(ref_view.opt_child_nodes(|v| &v.opt_list).len(), 3);
    ref_view.set_link_node(|v| &v.link_n, Some(n2));
    assert_eq!(
        ref_view
            .link_node(|v| &v.link_n)
            .unwrap()
            .downcast::<DerivedAst>()
            .unwrap()
            .payload,
        202
    );

    check_derived_graph(arena, dg);
}

#[test]
#[should_panic(expected = "projected field must lie inside draft record")]
fn draft_view_rejects_external_field_projection() {
    #[repr(C)]
    struct Holder {
        inner: OptChild<u64>,
    }
    let holder = Holder {
        inner: OptChild::null(),
    };
    let view = DraftView::from_ref(&holder);
    // Deliberately project a static field outside `view` — must panic, never read.
    let _ = view.opt_child(|_| const { &OptChild::<u64>::null() });
}

// --- Safe AST hierarchy (`LocatedBase`/`AstSubBase`/`AstRecord`/`FamilyDraft`)
//     and `TaggedPtrSplit`/`TaggedPtrTail` tests ---

#[derive(PartialEq, Eq)]
struct TestExprFam;
#[derive(PartialEq, Eq)]
struct TestLitSubFam;
#[derive(PartialEq, Eq)]
struct TestSelSubFam;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct TestExprFlags([u8; 3]);
impl Zeroed for TestExprFlags {
    const ZEROED: Self = Self([0; 3]);
}
impl CppDefault for TestExprFlags {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const EXPR_BARE: u8 = 0;
const EXPR_SIMPLE: u8 = 1;
const EXPR_SUB_LEAF: u8 = 2;
const EXPR_LIT: u8 = 3;
const EXPR_SEL: u8 = 4;

const LIT_PLAIN: u8 = 0;
const LIT_STRING: u8 = 1;
const LIT_BITINT: u8 = 2;
const LIT_WIDE_BITINT: u8 = 3;

const SEL_GENERIC: u8 = 1;
const SEL_CHOOSE: u8 = 2;

type TestExpr = LocatedBase<TestExprFam, TestExprFlags, *const ()>;
type TestSimpleExpr = AstRecord<TestExpr, u64>;
type TestSubLeafExpr = AstRecord<TestSimpleExpr, u64>;
type TestLitExpr = AstSubBase<TestExpr, TestLitSubFam, SpellingLink, [bool; 5]>;
type TestStringLitExpr = AstRecord<TestLitExpr, u32>;
type TestBitIntLitExpr = AstRecord<TestLitExpr, u64>;
type TestWideBitIntLitExpr = AstRecord<TestBitIntLitExpr, u64>;
type TestSelExpr = AstSubBase<TestExpr, TestSelSubFam, [OptChild<TestExpr>; 2], ()>;
type TestGenericExpr = AstRecord<TestSelExpr, u32>;
type TestChooseExpr = AstRecord<TestSelExpr, u64>;

impl FamilyBareLeaves<TestExprFam> for TestExpr {
    const BARE_TAGS: ExactTagMatch<TestExprFam, Self> = ExactTagMatch::EMPTY.with::<EXPR_BARE>();
}
impl FamilySlot<EXPR_BARE> for TestExprFam {
    type Record = TestExpr;
}
impl FamilySlot<EXPR_SIMPLE> for TestExprFam {
    type Record = TestSimpleExpr;
}
impl FamilySlot<EXPR_SUB_LEAF> for TestExprFam {
    type Record = TestSubLeafExpr;
}
impl FamilySlot<EXPR_LIT> for TestExprFam {
    type Record = TestLitExpr;
}
impl FamilySlot<EXPR_SEL> for TestExprFam {
    type Record = TestSelExpr;
}

impl FamilySlot<LIT_PLAIN> for TestLitSubFam {
    type Record = TestLitExpr;
}
impl FamilySlot<LIT_STRING> for TestLitSubFam {
    type Record = TestStringLitExpr;
}
impl FamilySlot<LIT_BITINT> for TestLitSubFam {
    type Record = TestBitIntLitExpr;
}
impl FamilySlot<LIT_WIDE_BITINT> for TestLitSubFam {
    type Record = TestWideBitIntLitExpr;
}

impl FamilySlot<SEL_GENERIC> for TestSelSubFam {
    type Record = TestGenericExpr;
}
impl FamilySlot<SEL_CHOOSE> for TestSelSubFam {
    type Record = TestChooseExpr;
}

#[test]
fn safe_ast_hierarchy_family_draft_and_tagged_ptr_split_tail_pass_miri() {
    use crate::arena_h::MonotonicArenaStorage;

    assert_eq!(size_of::<TestExpr>(), 16);
    assert_eq!(size_of::<TestLitExpr>(), 40);
    assert_eq!(size_of::<TestSelExpr>(), 40);
    assert_eq!(size_of::<TestWideBitIntLitExpr>(), 56);

    let mut family_storage = MonotonicArenaStorage::new();
    let arena = family_storage.monotonic();

    // Bare leaf via `alloc_family_bare` + `bare_located` + `probe`.
    let bare = arena
        .alloc_family_bare::<TestExprFam, EXPR_BARE, TestExprFlags, *const ()>(
            TestExprFlags([1, 2, 3]),
            77,
            std::ptr::null(),
        )
        .unwrap();
    let bare_node = bare.publish();
    assert_eq!(bare_node.kind, KindTag::from_raw(EXPR_BARE));
    assert_eq!(bare_node.location, 77);
    assert_eq!(bare_node.flags, TestExprFlags([1, 2, 3]));
    let stack_bare = bare_located::<TestExprFam, EXPR_BARE, TestExprFlags, *const ()>(
        TestExprFlags([0; 3]),
        12,
        std::ptr::null(),
    );
    assert_eq!(stack_bare.kind, KindTag::from_raw(EXPR_BARE));
    let probe = TestExpr::probe(
        KindTag::from_raw(EXPR_SIMPLE),
        TestExprFlags([0; 3]),
        0,
        std::ptr::null(),
    );
    assert_eq!(probe.kind, KindTag::from_raw(EXPR_SIMPLE));

    // 2-level AstRecord (`TestExpr` -> `TestSimpleExpr` -> `TestSubLeafExpr`).
    let mut sub_draft = arena
        .alloc_family2::<TestExprFam, EXPR_SUB_LEAF, TestExprFlags, *const (), u64, u64>(
            TestExprFlags([9, 8, 7]),
            100,
            std::ptr::null(),
            111,
            222,
        )
        .unwrap();
    sub_draft.set(|r| &r.base_.extra, 1110);
    sub_draft.extra_mut().set(|e| e, 2220);
    let sub_node = sub_draft.publish();
    assert_eq!(sub_node.base_.extra, 1110);
    assert_eq!(sub_node.extra, 2220);
    assert_eq!(sub_node.base_.base_.location, 100);

    // 3-level sub-family (`TestExpr` -> `TestLitExpr` -> `TestBitIntLitExpr` -> `TestWideBitIntLitExpr`).
    let text = arena.copy_bytes_slice(b"123wb").unwrap();
    let mut wide = arena
            .alloc_sub_family2::<
                TestExprFam,
                EXPR_LIT,
                TestLitSubFam,
                LIT_WIDE_BITINT,
                TestExprFlags,
                *const (),
                SpellingLink,
                [bool; 5],
                u64,
                u64,
            >(
                TestExprFlags([0; 3]),
                200,
                std::ptr::null(),
                SpellingLink::empty(),
                [true, false, true, false, false],
                (128,
                0xDEAD_BEEF),
            )
            .unwrap();
    wide.set_spelling(|r| &r.base_.base_.lead, text);
    let wb = wide.publish();
    let lit = &wb.base_.base_;
    assert_eq!(lit.lead.bytes(), b"123wb");
    assert_eq!(lit.sub_kind(), KindTag::from_raw(LIT_WIDE_BITINT));
    assert_eq!(wb.base_.extra, 128);
    assert_eq!(wb.extra, 0xDEAD_BEEF);

    // Plain `TestLitExpr` via `alloc_sub_base` + `TestGenericExpr` via `alloc_sub_family`.
    let mut plain_lit = arena
            .alloc_sub_base::<
                TestExprFam,
                EXPR_LIT,
                TestLitSubFam,
                LIT_PLAIN,
                TestExprFlags,
                *const (),
                SpellingLink,
                [bool; 5],
            >(
                TestExprFlags([0; 3]),
                201,
                std::ptr::null(),
                SpellingLink::empty(),
                [false; 5],
            )
            .unwrap();
    plain_lit.lead_mut().set_spelling(|s| s, text);
    let plain_down = plain_lit.publish();
    assert_eq!(plain_down.lead.bytes(), b"123wb");
    assert_eq!(plain_down.sub_kind(), KindTag::from_raw(LIT_PLAIN));

    let mut generic = arena
            .alloc_sub_family::<
                TestExprFam,
                EXPR_SEL,
                TestSelSubFam,
                SEL_GENERIC,
                TestExprFlags,
                *const (),
                [OptChild<TestExpr>; 2],
                (),
                u32,
            >(
                TestExprFlags([0; 3]),
                300,
                std::ptr::null(),
                [OptChild::null(), OptChild::null()],
                (),
                55,
            )
            .unwrap();
    generic.set_child(|g| &g.base_.lead[0], Some(bare_node));
    let generic = generic.publish();
    let sel = &generic.base_;
    assert_eq!(sel.lead[0].get().unwrap().location, 77);
    assert_eq!(sel.sub_kind(), KindTag::from_raw(SEL_GENERIC));
    assert_eq!(generic.extra, 55);

    // `TaggedPtrSplit` (exact 16B & 40B) + `TaggedPtrTail` (exact 40B).
    #[repr(C)]
    struct DeclSpecLike {
        ptr: TaggedPtrSplit<[u8; 3], u32, u64, TestExpr, u32, u16, u8>,
    }
    impl Zeroed for DeclSpecLike {
        const ZEROED: Self = Self {
            ptr: TaggedPtrSplit::ZEROED,
        };
    }
    assert_eq!(size_of::<DeclSpecLike>(), 16);

    #[repr(C)]
    struct AttrHead {
        flags: [bool; 8],
        expr: OptChild<TestExpr>,
    }
    impl Zeroed for AttrHead {
        const ZEROED: Self = Self {
            flags: [false; 8],
            expr: OptChild::null(),
        };
    }

    #[repr(C)]
    struct AttrLike {
        ptr: TaggedPtrTail<AttrHead, u32, u64, u32>,
        next: OptRef<AttrLike>,
    }
    impl Zeroed for AttrLike {
        const ZEROED: Self = Self {
            ptr: TaggedPtrTail::ZEROED,
            next: OptRef::null(),
        };
    }
    assert_eq!(size_of::<AttrLike>(), 40);

    let mut mono_storage = MonotonicArenaStorage::new();
    let mono = mono_storage.monotonic();
    let id64 = mono.alloc_node(0x1122_3344u64).unwrap();
    let r32 = RefNode::from_ref(arena.alloc_node(9876u32).unwrap().as_ref());

    let mut ds = DraftVal::<DeclSpecLike>::zeroed();
    ds.set(|d| &d.ptr.head1, [1, 2, 3]);
    ds.set(|d| &d.ptr.head2, 444);
    assert!(ds.ptr.get_a().is_none());
    ds.set_split_a(|d| &d.ptr, Some(id64.as_ref()));
    assert_eq!(ds.ptr.get_a().copied(), Some(0x1122_3344));
    assert!(ds.ptr.get_n1().is_none());
    assert_eq!(ds.as_view().split_a(|d| &d.ptr).copied(), Some(0x1122_3344));

    ds.set_split_n1(|d| &d.ptr, Some(bare_node));
    assert!(ds.ptr.get_a().is_none());
    assert_eq!(ds.ptr.get_n1().unwrap().location, 77);
    assert_eq!(ds.as_view().split_n1(|d| &d.ptr).unwrap().location, 77);
    ds.clear_split_payload(|d| &d.ptr);
    assert!(ds.ptr.get_n1().is_none());

    let mut attr = DraftVal::<AttrLike>::zeroed();
    attr.set(|a| &a.ptr.tail, 777);
    attr.set_tail_a(|a| &a.ptr, Some(id64.as_ref()));
    assert_eq!(attr.ptr.get_a().copied(), Some(0x1122_3344));
    assert!(attr.ptr.get_r1().is_none());
    attr.set_tail_r1(|a| &a.ptr, Some(r32));
    assert!(attr.ptr.get_a().is_none());
    assert_eq!(*attr.ptr.get_r1().unwrap(), 9876);
    assert_eq!(*attr.as_view().tail_r1(|a| &a.ptr).unwrap(), 9876);
    attr.clear_tail_payload(|a| &a.ptr);
    assert!(attr.ptr.get_r1().is_none());
}

#[test]
#[should_panic(expected = "cannot overwrite sealed KindTag")]
fn family_draft_rejects_offset_zero_set() {
    use crate::arena_h::MonotonicArenaStorage;
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let mut d = arena
        .alloc_family::<TestExprFam, EXPR_SIMPLE, TestExprFlags, *const (), u64>(
            TestExprFlags([0; 3]),
            1,
            std::ptr::null(),
            5,
        )
        .unwrap();
    d.set(|r| &r.base_.kind, KindTag::from_raw(EXPR_SUB_LEAF));
}

#[test]
#[should_panic(expected = "cannot overwrite sealed KindTag")]
fn family_draft_rejects_offset_zero_sub_mut() {
    use crate::arena_h::MonotonicArenaStorage;
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let mut d = arena
            .alloc_sub_family::<
                TestExprFam,
                EXPR_LIT,
                TestLitSubFam,
                LIT_STRING,
                TestExprFlags,
                *const (),
                SpellingLink,
                [bool; 5],
                u32,
            >(
                TestExprFlags([0; 3]),
                1,
                std::ptr::null(),
                SpellingLink::empty(),
                [false; 5],
                7,
            )
            .unwrap();
    let _ = d.sub_mut(|r| &r.base_);
}
