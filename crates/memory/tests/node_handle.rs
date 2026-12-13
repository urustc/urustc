//! compat::node: handles and child links over records shaped like the AST's
//! (a base embedded first, a kind in the base, children kept as pointers to
//! the base). Run under Miri with Stacked Borrows and with Tree Borrows.
use std::cell::Cell;
use urc_memory::arena_h::Arena;
use urc_memory::arena_link::Link;
use urc_memory::arena_slice::Slice;
use urc_memory::node::{Child, DerivedNode, Node, OptChild};

const LEAF: u8 = 0;
const PAIR: u8 = 1;
const TEXT: u8 = 2;
const MANY: u8 = 3;

impl urc_memory::arena_link::LinkTarget for Base {
    type Reach = urc_memory::arena_link::reach::Whole;
}

#[repr(C)]
struct Base {
    kind: u8,
    seen: Cell<u32>,
    note: Link<Base>,
}

#[repr(C)]
struct Leaf {
    base_: Base,
    value: u64,
    wide: bool,
}

// A second level, as StringLiteralExpr over LiteralExpr over Expr.
#[repr(C)]
struct WideLeaf {
    base_: Leaf,
    high: [u64; 4],
}

#[repr(C)]
struct Pair {
    base_: Base,
    left: Child<Base>,
    right: OptChild<Base>,
    rewritten: Link<Base>,
}

#[repr(C)]
struct Text {
    base_: Base,
    bytes: [u8; 24],
}

// A node with child lists, as CallExpr and BracedInitList have: the AST's
// array handle over an arena array of links.
#[repr(C)]
struct Many {
    base_: Base,
    items: Slice<Child<Base>>,
    spare: Slice<OptChild<Base>>,
}

// SAFETY: repr(C) with Base first; MANY is set only in a Many.
unsafe impl DerivedNode for Many {
    type Base = Base;
    fn matches(base: &Base) -> bool {
        base.kind == MANY
    }
}

// SAFETY: repr(C) with Base first; the builders below give a Base the LEAF
// kind only in a record made as a Leaf or a WideLeaf.
unsafe impl DerivedNode for Leaf {
    type Base = Base;
    fn matches(base: &Base) -> bool {
        base.kind == LEAF
    }
}
// SAFETY: repr(C) with Leaf first; wide is set only in a WideLeaf.
unsafe impl DerivedNode for WideLeaf {
    type Base = Leaf;
    fn matches(base: &Leaf) -> bool {
        base.wide
    }
}
// SAFETY: repr(C) with Base first; PAIR is set only in a Pair.
unsafe impl DerivedNode for Pair {
    type Base = Base;
    fn matches(base: &Base) -> bool {
        base.kind == PAIR
    }
}
// SAFETY: repr(C) with Base first; TEXT is set only in a Text.
unsafe impl DerivedNode for Text {
    type Base = Base;
    fn matches(base: &Base) -> bool {
        base.kind == TEXT
    }
}

fn base(kind: u8) -> Base {
    Base {
        kind,
        seen: Cell::new(0),
        note: Link::null(),
    }
}

/// One record in the arena, returned as the pointer the arena handed out
/// (cast to the record's base, as the parser's `node.cast()` does).
///
/// # Safety
/// The arena outlives every use of the result.
unsafe fn make<T>(arena: *mut Arena, value: T) -> *mut Base {
    // SAFETY: the caller keeps the arena live; the storage is fresh, sized
    // and aligned for T.
    unsafe {
        let node = (*arena)
            .allocate(size_of::<T>(), align_of::<T>())
            .unwrap()
            .cast::<T>();
        node.write(value);
        node.cast::<Base>()
    }
}

/// leaf(value), with a WideLeaf when `high` is given.
///
/// # Safety
/// As make: the arena outlives every use of the result.
unsafe fn leaf(arena: *mut Arena, value: u64, high: Option<u64>) -> *mut Base {
    let plain = Leaf {
        base_: base(LEAF),
        value,
        wide: high.is_some(),
    };
    // SAFETY: as make: the caller keeps the arena live past every use of the
    // result.
    unsafe {
        match high {
            Some(high) => make(
                arena,
                WideLeaf {
                    base_: plain,
                    high: [high; 4],
                },
            ),
            None => make(arena, plain),
        }
    }
}

/// pair(left, right).
///
/// # Safety
/// As make; left is a linked node of the same arena, right is one or null.
unsafe fn pair(arena: *mut Arena, left: *mut Base, right: *mut Base) -> *mut Base {
    // SAFETY: the caller's nodes outlive the pair, in the same arena.
    unsafe {
        make(
            arena,
            Pair {
                base_: base(PAIR),
                left: Child::new(left),
                right: OptChild::new(right),
                rewritten: Link::null(),
            },
        )
    }
}

/// many(items, spare): both arrays are copied into the arena.
///
/// # Safety
/// As make; items are linked nodes of the same arena, spare are such or null.
unsafe fn many(arena: *mut Arena, items: &[*mut Base], spare: &[*mut Base]) -> *mut Base {
    // SAFETY: fresh arrays of the arena, filled before the handle is made
    // and never written again; the caller's nodes outlive the record.
    unsafe {
        let first = (*arena)
            .allocate(size_of_val(items).max(1), align_of::<*mut Base>())
            .unwrap()
            .cast::<Child<Base>>();
        for (i, &item) in items.iter().enumerate() {
            first.add(i).write(Child::new(item));
        }
        let second = (*arena)
            .allocate(size_of_val(spare).max(1), align_of::<*mut Base>())
            .unwrap()
            .cast::<OptChild<Base>>();
        for (i, &item) in spare.iter().enumerate() {
            second.add(i).write(OptChild::new(item));
        }
        make(
            arena,
            Many {
                base_: base(MANY),
                items: Slice::from_raw_parts(first, items.len() as u32),
                spare: Slice::from_raw_parts(second, spare.len() as u32),
            },
        )
    }
}

/// The sum of the leaves under `node`, in safe code: kind tests, downcasts
/// and children only.
fn sum(node: Node<'_, Base>) -> u64 {
    node.seen.set(node.seen.get() + 1);
    if let Some(leaf) = node.downcast::<Leaf>() {
        let mut total = leaf.value;
        if let Some(wide) = leaf.downcast::<WideLeaf>() {
            total += wide.high[3];
        }
        return total;
    }
    if let Some(pair) = node.downcast::<Pair>() {
        let mut total = sum(pair.left.get());
        if let Some(right) = pair.right.get() {
            total += sum(right);
        }
        if let Some(extra) = pair.rewritten.node() {
            total += sum(extra);
        }
        return total;
    }
    if let Some(many) = node.downcast::<Many>() {
        let mut total = 0;
        for item in many.items.iter() {
            total += sum(item.get());
        }
        for item in many.spare.iter().rev() {
            if let Some(item) = item.get() {
                total += sum(item);
            }
        }
        return total;
    }
    0
}

/// The leftmost leaf, returned for the tree's lifetime: `get` lends the
/// record for 'a, so the child does not hang on the local handle.
fn leftmost<'a>(mut node: Node<'a, Base>) -> Node<'a, Base> {
    while let Some(pair) = node.downcast::<Pair>() {
        node = pair.get().left.get();
    }
    node
}

#[test]
fn handles_walk_and_downcast_whole_records() {
    let mut owner = Arena::new();
    let arena: *mut Arena = &raw mut owner;
    // SAFETY: owner stays in place and is neither rewound nor dropped before
    // the last use of the nodes. Every node is made as the record its kind
    // names, linked by the pointers the arena returned, and no plain member
    // is written once the first handle exists.
    let root = unsafe {
        let a = leaf(arena, 1, None);
        let b = leaf(arena, 2, Some(40));
        let c = leaf(arena, 4, None);
        let text = make(
            arena,
            Text {
                base_: base(TEXT),
                bytes: [7; 24],
            },
        );
        let inner = pair(arena, a, b);
        let lone = pair(arena, c, std::ptr::null_mut());
        let top = pair(arena, inner, lone);
        let outer = pair(arena, top, text);
        Node::from_ptr(outer.cast_const())
    };
    assert_eq!(sum(root), 1 + 2 + 40 + 4);
    assert_eq!(root.seen.get(), 1);

    let first = leftmost(root);
    assert_eq!(first.downcast::<Leaf>().unwrap().value, 1);
    assert!(first.is::<Leaf>() && !first.is::<Pair>() && !first.is::<Text>());

    // Up and down again: the base handle keeps the record's provenance.
    let outer = root.downcast::<Pair>().unwrap();
    let text = outer.right.get().unwrap().downcast::<Text>().unwrap();
    assert_eq!(text.bytes[23], 7);
    let again = text.upcast().downcast::<Text>().unwrap();
    assert_eq!(again, text);
    assert_eq!(again.bytes.iter().map(|&b| u32::from(b)).sum::<u32>(), 168);
    // A chain keeps a child past a temporary handle with `get`, which lends
    // the record for the tree's lifetime.
    let inner = outer
        .left
        .get()
        .downcast::<Pair>()
        .unwrap()
        .get()
        .left
        .get();
    let second = inner.downcast::<Pair>().unwrap().get().right.get().unwrap();
    let wide = second
        .downcast::<Leaf>()
        .unwrap()
        .downcast::<WideLeaf>()
        .unwrap();
    assert_eq!(wide.high, [40; 4]);
    assert_eq!(wide.upcast().upcast(), second);

    // A cell of a node changes while handles and references to it are held,
    // and a late link is stored: the walk then sees the new child.
    let held: &Base = root.get();
    let top = outer.left.get().downcast::<Pair>().unwrap();
    // SAFETY: text is a linked node of the same arena as top.
    unsafe { top.rewritten.set(text.upcast().as_ptr()) };
    held.seen.set(100);
    assert_eq!(root.seen.get(), 100);
    assert!(top.rewritten.node().unwrap().is::<Text>());
    assert_eq!(sum(root), 47);
    assert_eq!(top.rewritten.get().unwrap().seen.get(), 3);
}

#[test]
fn null_links_and_identities() {
    let mut owner = Arena::new();
    let arena: *mut Arena = &raw mut owner;
    // SAFETY: owner stays in place and is neither rewound nor dropped before
    // the last use of the nodes, and every node is made as the record its kind
    // names.
    let (node, raw) = unsafe {
        let only = leaf(arena, 9, None);
        let lone = pair(arena, only, std::ptr::null_mut());
        (Node::from_ptr(lone.cast_const()), lone)
    };
    let lone = node.downcast::<Pair>().unwrap();
    assert!(lone.right.is_null() && lone.right.get().is_none());
    assert!(lone.right.ptr().is_null());
    assert!(lone.rewritten.node().is_none());
    assert_eq!(node.as_ptr(), raw);
    assert_eq!(lone.left.ptr(), lone.left.get().as_ptr());
    assert!(node.downcast::<Leaf>().is_none());
    // SAFETY: from_nullable takes null or a linked node: null first, then the
    // node this test made.
    unsafe {
        assert!(Node::<Base>::from_nullable(std::ptr::null()).is_none());
        assert_eq!(Node::from_nullable(raw.cast_const()), Some(node));
        // The kind test above established that this is a Pair.
        assert_eq!(node.downcast_unchecked::<Pair>(), lone);
    }
    let zeroed: OptChild<Base> = urc_memory::zeroed::zeroed();
    assert!(zeroed.is_null());
    assert_eq!(
        size_of::<Option<Node<'_, Base>>>(),
        size_of::<*const Base>()
    );
    assert_eq!(
        size_of::<Pair>(),
        size_of::<Base>() + 3 * size_of::<*mut Base>()
    );
}

#[test]
fn child_lists_iterate_as_handles() {
    let mut owner = Arena::new();
    let arena: *mut Arena = &raw mut owner;
    // SAFETY: owner stays in place and is neither rewound nor dropped before
    // the last use of the nodes, and every node is made as the record its kind
    // names.
    let root = unsafe {
        let a = leaf(arena, 1, None);
        let b = leaf(arena, 2, Some(8));
        let c = pair(arena, a, b);
        let none = many(arena, &[], &[]);
        let list = many(arena, &[a, c, none], &[std::ptr::null_mut(), b]);
        Node::from_ptr(list.cast_const())
    };
    assert_eq!(sum(root), 1 + (1 + 2 + 8) + (2 + 8));
    let list = root.downcast::<Many>().unwrap();
    assert_eq!(list.items.len(), 3);
    // A child read from a list element lives as long as the tree when the
    // list is read through `get`.
    let first: Node<'_, Base> = {
        let items = &list.get().items;
        items.iter().next().unwrap().get()
    };
    assert_eq!(first.downcast::<Leaf>().unwrap().value, 1);
    assert!(list.spare.as_slice()[0].is_null());
    assert!(list.get().items.get(2).unwrap().get().is::<Many>());
}

/// The reason the handle exists. A reference to the base covers the base's
/// bytes only, so the C++ downcast through a pointer derived from it reads
/// outside what the reference may reach. Miri with Stacked Borrows rejects
/// this test ("attempting a read access ... but that tag does not exist in
/// the borrow stack"); with Tree Borrows it is accepted. The same walk
/// through a handle is `handles_walk_and_downcast_whole_records`, accepted
/// by both. Run alone: `cargo miri test --test node_handle -- --ignored`.
#[test]
#[ignore = "undefined under Stacked Borrows: shows why &Base cannot be downcast"]
fn base_reference_downcast_reads_outside_the_reference() {
    let mut owner = Arena::new();
    let arena: *mut Arena = &raw mut owner;
    // SAFETY: the arena outlives the node, which is a Leaf.
    let node: &Base = unsafe { &*leaf(arena, 5, None) };
    assert_eq!(node.kind, LEAF);
    let derived = std::ptr::from_ref(node).cast::<Leaf>();
    // SAFETY: none under Stacked Borrows: `derived` comes from `&Base` and
    // may read size_of::<Base>() bytes; `value` lies beyond them.
    let value = unsafe { (*derived).value };
    assert_eq!(value, 5);
}
