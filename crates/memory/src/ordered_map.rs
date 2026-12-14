// SPDX-License-Identifier: Apache-2.0
//! An ordered map on a red-black search tree, with the node layout, node
//! request timing, iteration order and destruction order of the pinned C++
//! library's `std::map` / `std::set`.
//!
//! Balancing follows the textbook procedures of Cormen, Leiserson, Rivest and
//! Stein, *Introduction to Algorithms*, 3rd edition: RB-INSERT-FIXUP, and
//! RB-DELETE with TRANSPLANT (a node with two children is replaced by relinking
//! its successor) and RB-DELETE-FIXUP. Absent children count as black, and the
//! parent of an absent `x` is tracked explicitly.
//!
//! Tree invariant (T), relied on by every unsafe block in this file:
//! * `root` is null or a live header whose parent is null;
//! * each non-null `left` or `right` link of a live header is a live header
//!   whose `parent` is that header, and the links form a red-black tree ordered
//!   by key;
//! * every header is the first field of a `Node` allocated through `Owned`, is
//!   owned by exactly one map, and is reached only through that map;
//! * `max` is null exactly when `root` is, and otherwise is the rightmost
//!   node; `count` is the number of nodes.
//!
//! Tree code reads and writes header fields through raw places and forms no
//! reference to a header or a whole node, so raw value pointers that callers
//! keep (`cursor_value_mut`) stay valid across other insertions and erasures.
//! Keys are borrowed for comparisons; values are borrowed only when handed to
//! the caller.

use super::{BadAlloc, owned::Owned};
use std::borrow::Borrow;
use std::cmp::Ordering;
use std::marker::PhantomData;
use std::ptr::{NonNull, null_mut};

/// The links of a node: the colour flag (padded to 8 bytes), then the parent,
/// left and right links.
#[repr(C)]
struct Header {
    red: bool,
    parent: *mut Header,
    left: *mut Header,
    right: *mut Header,
}

const _: () = assert!(std::mem::size_of::<Header>() == 4 * size_of::<usize>());

/// A tree node: the header, then the key and the value at their natural
/// alignments, like a C struct. A node pointer and its header pointer have the
/// same address and provenance.
#[repr(C)]
struct Node<K, V> {
    header: Header,
    key: K,
    value: V,
}

const _: () = assert!(std::mem::size_of::<Node<[u64; 4], u32>>() == crate::host_layout(56, 72));
const _: () = assert!(std::mem::align_of::<Node<u8, u8>>() == size_of::<usize>());

// ---------------------------------------------------------------------------
// Header-only tree procedures. Each requires (T) for the tree it is given,
// except where its own safety section relaxes it.

/// Whether `node` is red; an absent node is black.
///
/// # Safety
/// `node` is null or a live header.
unsafe fn is_red(node: *mut Header) -> bool {
    // SAFETY: the caller passes null (not dereferenced) or a live header.
    !node.is_null() && unsafe { (*node).red }
}

/// The leftmost node of the subtree at `node`.
///
/// # Safety
/// `node` is a live header of a tree satisfying (T).
unsafe fn minimum(mut node: *mut Header) -> *mut Header {
    // SAFETY: node is live, and every non-null link of a live header is live
    // (T).
    unsafe {
        while !(*node).left.is_null() {
            node = (*node).left;
        }
    }
    node
}

/// The rightmost node of the subtree at `node`.
///
/// # Safety
/// `node` is a live header of a tree satisfying (T).
unsafe fn maximum(mut node: *mut Header) -> *mut Header {
    // SAFETY: node is live, and every non-null right link of a live header is
    // live (T).
    unsafe {
        while !(*node).right.is_null() {
            node = (*node).right;
        }
    }
    node
}

/// The in-order successor of `node`, or null after the maximum.
///
/// # Safety
/// `node` is a live header of a tree satisfying (T).
unsafe fn successor(node: *mut Header) -> *mut Header {
    // SAFETY: node is live, and every non-null link reached is live (T).
    unsafe {
        if !(*node).right.is_null() {
            return minimum((*node).right);
        }
        let mut child = node;
        let mut parent = (*node).parent;
        while !parent.is_null() && child == (*parent).right {
            child = parent;
            parent = (*parent).parent;
        }
        parent
    }
}

/// The in-order predecessor of `node`, or null before the minimum.
///
/// # Safety
/// `node` is a live header of a tree satisfying (T).
unsafe fn predecessor(node: *mut Header) -> *mut Header {
    // SAFETY: node is live, and every non-null link reached is live (T).
    unsafe {
        if !(*node).left.is_null() {
            return maximum((*node).left);
        }
        let mut child = node;
        let mut parent = (*node).parent;
        while !parent.is_null() && child == (*parent).left {
            child = parent;
            parent = (*parent).parent;
        }
        parent
    }
}

/// LEFT-ROTATE: `x`'s right child takes its place.
///
/// # Safety
/// `x` is a live header of the tree rooted at `*root`, whose links satisfy
/// (T) (colours aside), and `x`'s right child is not null.
unsafe fn rotate_left(root: &mut *mut Header, x: *mut Header) {
    // SAFETY: x and its right child y are live (caller); every other pointer
    // dereferenced is a non-null link of a live header (T).
    unsafe {
        let y = (*x).right;
        (*x).right = (*y).left;
        if !(*y).left.is_null() {
            (*(*y).left).parent = x;
        }
        let parent = (*x).parent;
        (*y).parent = parent;
        if parent.is_null() {
            *root = y;
        } else if x == (*parent).left {
            (*parent).left = y;
        } else {
            (*parent).right = y;
        }
        (*y).left = x;
        (*x).parent = y;
    }
}

/// RIGHT-ROTATE: `x`'s left child takes its place.
///
/// # Safety
/// As for `rotate_left`, with `x`'s left child not null.
unsafe fn rotate_right(root: &mut *mut Header, x: *mut Header) {
    // SAFETY: as in rotate_left, mirrored.
    unsafe {
        let y = (*x).left;
        (*x).left = (*y).right;
        if !(*y).right.is_null() {
            (*(*y).right).parent = x;
        }
        let parent = (*x).parent;
        (*y).parent = parent;
        if parent.is_null() {
            *root = y;
        } else if x == (*parent).right {
            (*parent).right = y;
        } else {
            (*parent).left = y;
        }
        (*y).right = x;
        (*x).parent = y;
    }
}

/// RB-INSERT-FIXUP for the red leaf `z`, ending with a black root.
///
/// # Safety
/// `z` has just been linked as a red leaf of the tree rooted at `*root`,
/// which satisfies (T) apart from a possible red-red violation at `z`.
unsafe fn insert_fixup(root: &mut *mut Header, mut z: *mut Header) {
    // SAFETY: z is live (caller). A red parent is never the root, so its
    // parent (z's grandparent) exists; every other pointer dereferenced is a
    // non-null link of a live header, and rotations get the child they need.
    unsafe {
        while z != *root && (*(*z).parent).red {
            let parent = (*z).parent;
            let grandparent = (*parent).parent;
            if parent == (*grandparent).left {
                let uncle = (*grandparent).right;
                if is_red(uncle) {
                    (*parent).red = false;
                    (*uncle).red = false;
                    (*grandparent).red = true;
                    z = grandparent;
                } else {
                    if z == (*parent).right {
                        z = parent;
                        rotate_left(root, z);
                    }
                    let parent = (*z).parent;
                    let grandparent = (*parent).parent;
                    (*parent).red = false;
                    (*grandparent).red = true;
                    rotate_right(root, grandparent);
                }
            } else {
                let uncle = (*grandparent).left;
                if is_red(uncle) {
                    (*parent).red = false;
                    (*uncle).red = false;
                    (*grandparent).red = true;
                    z = grandparent;
                } else {
                    if z == (*parent).left {
                        z = parent;
                        rotate_right(root, z);
                    }
                    let parent = (*z).parent;
                    let grandparent = (*parent).parent;
                    (*parent).red = false;
                    (*grandparent).red = true;
                    rotate_left(root, grandparent);
                }
            }
        }
        (**root).red = false;
    }
}

/// TRANSPLANT: `v` (possibly absent) takes `u`'s place under `u`'s parent.
///
/// # Safety
/// `u` is a live header of the tree rooted at `*root`; `v` is null or a live
/// header.
unsafe fn transplant(root: &mut *mut Header, u: *mut Header, v: *mut Header) {
    // SAFETY: u and v are live or null as stated; u's parent, if any, is a
    // live header (T).
    unsafe {
        let parent = (*u).parent;
        if parent.is_null() {
            *root = v;
        } else if u == (*parent).left {
            (*parent).left = v;
        } else {
            (*parent).right = v;
        }
        if !v.is_null() {
            (*v).parent = parent;
        }
    }
}

/// RB-DELETE: unlinks `z` and rebalances. `z`'s own links are left stale.
///
/// # Safety
/// `z` is a live header of the tree rooted at `*root`, which satisfies (T).
unsafe fn unlink(root: &mut *mut Header, z: *mut Header) {
    // SAFETY: z is live (caller); a node with two children has a live right
    // subtree whose minimum is live; every link dereferenced is non-null and
    // live (T).
    unsafe {
        let mut removed_red = (*z).red;
        let x;
        let x_parent;
        if (*z).left.is_null() {
            x = (*z).right;
            x_parent = (*z).parent;
            transplant(root, z, x);
        } else if (*z).right.is_null() {
            x = (*z).left;
            x_parent = (*z).parent;
            transplant(root, z, x);
        } else {
            let y = minimum((*z).right);
            removed_red = (*y).red;
            x = (*y).right;
            if (*y).parent == z {
                x_parent = y;
            } else {
                x_parent = (*y).parent;
                transplant(root, y, x);
                (*y).right = (*z).right;
                (*(*y).right).parent = y;
            }
            transplant(root, z, y);
            (*y).left = (*z).left;
            (*(*y).left).parent = y;
            (*y).red = (*z).red;
        }
        if !removed_red {
            delete_fixup(root, x, x_parent);
        }
    }
}

/// RB-DELETE-FIXUP for the doubly black position `x` (possibly absent) under
/// `parent`.
///
/// # Safety
/// The tree rooted at `*root` satisfies (T) except for one missing black on
/// the path through `x`; `x` is null or a live header, and `parent` is `x`'s
/// parent (null only when `x` is the root).
unsafe fn delete_fixup(root: &mut *mut Header, mut x: *mut Header, mut parent: *mut Header) {
    // SAFETY: while x is not the root, parent is live. The sibling w of a
    // doubly black position has black height at least 1, so it exists; after
    // case 1 the new sibling is a child of the old red one, which exists for
    // the same reason. Case 3 runs only with a red (present) close nephew, and
    // case 4 only with a red (present) far nephew. Rotations get the child
    // they need.
    unsafe {
        while x != *root && !is_red(x) {
            if x == (*parent).left {
                let mut w = (*parent).right;
                if is_red(w) {
                    (*w).red = false;
                    (*parent).red = true;
                    rotate_left(root, parent);
                    w = (*parent).right;
                }
                if !is_red((*w).left) && !is_red((*w).right) {
                    (*w).red = true;
                    x = parent;
                    parent = (*x).parent;
                } else {
                    if !is_red((*w).right) {
                        (*(*w).left).red = false;
                        (*w).red = true;
                        rotate_right(root, w);
                        w = (*parent).right;
                    }
                    (*w).red = (*parent).red;
                    (*parent).red = false;
                    (*(*w).right).red = false;
                    rotate_left(root, parent);
                    x = *root;
                }
            } else {
                let mut w = (*parent).left;
                if is_red(w) {
                    (*w).red = false;
                    (*parent).red = true;
                    rotate_right(root, parent);
                    w = (*parent).left;
                }
                if !is_red((*w).right) && !is_red((*w).left) {
                    (*w).red = true;
                    x = parent;
                    parent = (*x).parent;
                } else {
                    if !is_red((*w).left) {
                        (*(*w).right).red = false;
                        (*w).red = true;
                        rotate_left(root, w);
                        w = (*parent).left;
                    }
                    (*w).red = (*parent).red;
                    (*parent).red = false;
                    (*(*w).left).red = false;
                    rotate_right(root, parent);
                    x = *root;
                }
            }
        }
        if !x.is_null() {
            (*x).red = false;
        }
    }
}

// ---------------------------------------------------------------------------

/// A node of a map that is borrowed shared for `'a`. Handles are made only
/// from the map's root or maximum, from links of other handles, or from a
/// cursor the caller vouches for, so by (T) each names a live node whose
/// links, key and value stay unchanged while `'a` lasts.
struct NodeRef<'a, K, V> {
    header: NonNull<Header>,
    _map: PhantomData<&'a OrderedMap<K, V>>,
}

impl<K, V> Clone for NodeRef<'_, K, V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K, V> Copy for NodeRef<'_, K, V> {}

impl<'a, K, V> NodeRef<'a, K, V> {
    /// # Safety
    /// `header` is null or a live node of a map that stays borrowed shared
    /// for `'a`.
    unsafe fn new(header: *mut Header) -> Option<Self> {
        NonNull::new(header).map(|header| Self {
            header,
            _map: PhantomData,
        })
    }

    fn as_ptr(self) -> *mut Header {
        self.header.as_ptr()
    }

    fn left(self) -> Option<Self> {
        // SAFETY: the node is live and its map borrowed for 'a, so its left
        // link is null or another live node of that map (T).
        unsafe { Self::new((*self.as_ptr()).left) }
    }

    fn right(self) -> Option<Self> {
        // SAFETY: the node is live and its map borrowed for 'a, so its right
        // link is null or another live node of that map (T).
        unsafe { Self::new((*self.as_ptr()).right) }
    }

    fn successor(self) -> Option<Self> {
        // SAFETY: the node is live in a tree satisfying (T), whose in-order
        // successor is null or another live node of the same map.
        unsafe { Self::new(successor(self.as_ptr())) }
    }

    fn predecessor(self) -> Option<Self> {
        // SAFETY: the shared map keeps this node and all live tree links
        // valid. The predecessor is either absent or belongs to that map.
        unsafe { Self::new(predecessor(self.as_ptr())) }
    }

    fn maximum(mut self) -> Self {
        while let Some(right) = self.right() {
            self = right;
        }
        self
    }

    fn key(self) -> &'a K {
        // SAFETY: the node is live for 'a, and keys are never mutated or
        // borrowed mutably.
        unsafe { &(*self.as_ptr().cast::<Node<K, V>>()).key }
    }

    fn value(self) -> &'a V {
        // SAFETY: the node is live for 'a, and the shared borrow of its map
        // excludes every safe mutable access to the value (raw value pointers
        // carry their own exclusion contract, see cursor_value_mut).
        unsafe { &(*self.as_ptr().cast::<Node<K, V>>()).value }
    }
}

/// An entry identity, or end (null). It stays valid while its node lives.
pub struct MapCursor<K, V> {
    node: *mut Header,
    _types: PhantomData<(K, V)>,
}

impl<K, V> MapCursor<K, V> {
    fn at(node: *mut Header) -> Self {
        Self {
            node,
            _types: PhantomData,
        }
    }

    fn of(node: Option<NodeRef<'_, K, V>>) -> Self {
        Self::at(node.map_or(null_mut(), NodeRef::as_ptr))
    }

    pub fn is_end(&self) -> bool {
        self.node.is_null()
    }
}

impl<K, V> Copy for MapCursor<K, V> {}

impl<K, V> Clone for MapCursor<K, V> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Root, maximum and count: 24 bytes, with no minimum pointer.
pub struct OrderedMap<K, V> {
    root: *mut Header,
    max: *mut Header,
    count: usize,
    _owns: PhantomData<(K, V)>,
}

const _: () = assert!(std::mem::size_of::<OrderedMap<u64, u64>>() == 3 * size_of::<usize>());

/// Where a key is, or where it would be linked: `parent` is null for an empty
/// tree, and `left` names the parent's child link.
enum Search {
    Found(*mut Header),
    Vacant { parent: *mut Header, left: bool },
}

impl<K, V> OrderedMap<K, V> {
    fn node(header: *mut Header) -> *mut Node<K, V> {
        header.cast()
    }

    fn root_ref(&self) -> Option<NodeRef<'_, K, V>> {
        // SAFETY: the root is null or a live node of this map (T), which stays
        // borrowed for the handle's lifetime.
        unsafe { NodeRef::new(self.root) }
    }

    fn max_ref(&self) -> Option<NodeRef<'_, K, V>> {
        // SAFETY: the maximum is null or a live node of this map (T), which
        // stays borrowed for the handle's lifetime.
        unsafe { NodeRef::new(self.max) }
    }

    /// The first node, reached by walking left from the root.
    fn first(&self) -> Option<NodeRef<'_, K, V>> {
        let mut node = self.root_ref()?;
        while let Some(left) = node.left() {
            node = left;
        }
        Some(node)
    }

    /// Requests node storage, then builds the entry inside it.
    fn build_node<E: From<BadAlloc>>(
        make_entry: impl FnOnce() -> Result<(K, V), E>,
    ) -> Result<Owned<Node<K, V>>, E> {
        Owned::try_new_with(|| {
            let (key, value) = make_entry()?;
            Ok(Node {
                header: Header {
                    red: true,
                    parent: null_mut(),
                    left: null_mut(),
                    right: null_mut(),
                },
                key,
                value,
            })
        })
    }

    /// Links `node` at a vacant position, rebalances and counts it.
    ///
    /// # Safety
    /// `parent` and `left` come from a search of this map with no mutation
    /// since: `parent` is null for an empty map, and otherwise the named child
    /// link of `parent` is null.
    unsafe fn attach(
        &mut self,
        node: Owned<Node<K, V>>,
        parent: *mut Header,
        left: bool,
    ) -> *mut Node<K, V> {
        let node = node.into_raw();
        let header = node.cast::<Header>();
        // SAFETY: header is the fresh node, owned by this map from here on;
        // parent is null or a live node with the named link empty (caller), so
        // linking keeps (T) apart from colours, which insert_fixup restores.
        unsafe {
            (*header).parent = parent;
            if parent.is_null() {
                self.root = header;
                self.max = header;
            } else if left {
                (*parent).left = header;
            } else {
                (*parent).right = header;
                if parent == self.max {
                    self.max = header;
                }
            }
            insert_fixup(&mut self.root, header);
        }
        self.count += 1;
        node
    }

    /// Unlinks `node`, then drops its key and value and releases it.
    ///
    /// # Safety
    /// `node` is a live node of this map, and no reference into it is used
    /// afterwards.
    unsafe fn erase_node(&mut self, node: *mut Header) {
        // SAFETY: node is live (caller) and (T) holds. The maximum has no right
        // child, so its successor as maximum is the maximum of its left subtree
        // or else its parent. After unlinking, node is owned by nobody else and
        // is destroyed once.
        unsafe {
            if node == self.max {
                self.max = if (*node).left.is_null() {
                    (*node).parent
                } else {
                    maximum((*node).left)
                };
            }
            unlink(&mut self.root, node);
            self.count -= 1;
            drop(Owned::from_raw(Self::node(node)));
        }
    }

    /// Destroys a detached subtree in descending key order: for each subtree,
    /// its right subtree, then its node, then its left subtree.
    ///
    /// # Safety
    /// `node` is null or the root of a subtree whose nodes are reachable from
    /// nowhere else, and whose links satisfy (T).
    unsafe fn destroy(mut node: *mut Header) {
        while !node.is_null() {
            // SAFETY: node is live and exclusively owned (caller); its links
            // are read before it is destroyed, once.
            unsafe {
                Self::destroy((*node).right);
                let left = (*node).left;
                drop(Owned::from_raw(Self::node(node)));
                node = left;
            }
        }
    }

    /// Allocates the copy of `source` under `parent`, with `source`'s colour.
    ///
    /// # Safety
    /// `source` is a live node of a map that stays unmodified during the call.
    unsafe fn clone_node<E: From<BadAlloc>>(
        source: *mut Header,
        parent: *mut Header,
        copy_entry: &mut impl FnMut(&K, &V) -> Result<(K, V), E>,
    ) -> Result<*mut Header, E> {
        let node = Owned::try_new_with(|| {
            // SAFETY: source is live (caller); its key and value are borrowed
            // only for the copy, after which its colour is read.
            let (key, value, red) = unsafe {
                let entry = Self::node(source);
                let (key, value) = copy_entry(&(*entry).key, &(*entry).value)?;
                (key, value, (*source).red)
            };
            Ok::<_, E>(Node {
                header: Header {
                    red,
                    parent,
                    left: null_mut(),
                    right: null_mut(),
                },
                key,
                value,
            })
        })?;
        Ok(node.into_raw().cast())
    }

    /// Copies the subtree at `source` under `parent`: the node, then its right
    /// subtree, then each node of its left spine followed by that node's right
    /// subtree. On failure the partial copy of this subtree is destroyed.
    ///
    /// # Safety
    /// As for `clone_node`; `parent` is null or a node of the copy under
    /// construction.
    unsafe fn copy_subtree<E: From<BadAlloc>>(
        source: *mut Header,
        parent: *mut Header,
        copy_entry: &mut impl FnMut(&K, &V) -> Result<(K, V), E>,
    ) -> Result<*mut Header, E> {
        // SAFETY: source is live (caller) and top is its fresh copy. On a
        // failure top roots a partial copy that nothing else reaches, whose
        // links are null or fully linked copied nodes.
        unsafe {
            let top = Self::clone_node(source, parent, copy_entry)?;
            match Self::copy_below(source, top, copy_entry) {
                Ok(()) => Ok(top),
                Err(error) => {
                    Self::destroy(top);
                    Err(error)
                }
            }
        }
    }

    /// Fills in the copy `top` of `source`: its right subtree and its left
    /// spine, each spine node with its right subtree.
    ///
    /// # Safety
    /// `source` is a live node of a map unmodified during the call; `top` is
    /// its fresh copy, with empty child links.
    unsafe fn copy_below<E: From<BadAlloc>>(
        source: *mut Header,
        top: *mut Header,
        copy_entry: &mut impl FnMut(&K, &V) -> Result<(K, V), E>,
    ) -> Result<(), E> {
        // SAFETY: every source pointer dereferenced is a non-null link of a
        // live source node (T); every copy pointer is a fresh node of the copy
        // whose links are written exactly once, after its child copy succeeds.
        unsafe {
            if !(*source).right.is_null() {
                (*top).right = Self::copy_subtree((*source).right, top, copy_entry)?;
            }
            let mut parent = top;
            let mut next = (*source).left;
            while !next.is_null() {
                let copy = Self::clone_node(next, parent, copy_entry)?;
                (*parent).left = copy;
                if !(*next).right.is_null() {
                    (*copy).right = Self::copy_subtree((*next).right, copy, copy_entry)?;
                }
                parent = copy;
                next = (*next).left;
            }
        }
        Ok(())
    }
}

impl<K: Ord, V> Default for OrderedMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord, V> OrderedMap<K, V> {
    pub fn new() -> Self {
        Self {
            root: null_mut(),
            max: null_mut(),
            count: 0,
            _owns: PhantomData,
        }
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn clear(&mut self) {
        let root = std::mem::replace(&mut self.root, null_mut());
        self.max = null_mut();
        self.count = 0;
        // SAFETY: the old tree is detached from the map and owned only here.
        unsafe { Self::destroy(root) };
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_null()
    }

    // -- searches -----------------------------------------------------------

    /// Lower-bound descent: the first node whose key is not below `query`.
    fn lower_bound_node<Q: Ord + ?Sized>(&self, query: &Q) -> Option<NodeRef<'_, K, V>>
    where
        K: Borrow<Q>,
    {
        let mut node = self.root_ref();
        let mut bound = None;
        while let Some(current) = node {
            if current.key().borrow() < query {
                node = current.right();
            } else {
                bound = node;
                node = current.left();
            }
        }
        bound
    }

    /// The node whose key is equivalent to `query`: the lower bound, when the
    /// query is not below it.
    fn find_node<Q: Ord + ?Sized>(&self, query: &Q) -> Option<NodeRef<'_, K, V>>
    where
        K: Borrow<Q>,
    {
        self.lower_bound_node(query)
            .filter(|bound| !(query < bound.key().borrow()))
    }

    /// Insertion descent that stops at an equivalent key.
    fn insertion_search<Q: Ord + ?Sized>(&self, query: &Q) -> Search
    where
        K: Borrow<Q>,
    {
        let mut node = self.root_ref();
        let mut parent = null_mut();
        let mut left = true;
        while let Some(current) = node {
            let key = current.key().borrow();
            parent = current.as_ptr();
            if query < key {
                left = true;
                node = current.left();
            } else if key < query {
                left = false;
                node = current.right();
            } else {
                return Search::Found(current.as_ptr());
            }
        }
        Search::Vacant { parent, left }
    }

    /// Unique descent: `query < key` goes left, otherwise right, down to an
    /// empty link. The candidate is the last node where the descent went right
    /// (the in-order predecessor of the empty link); the key is present when
    /// that candidate is not below `query`.
    fn unique_search<Q: Ord + ?Sized>(&self, query: &Q) -> Search
    where
        K: Borrow<Q>,
    {
        let mut node = self.root_ref();
        let mut parent = null_mut();
        let mut left = true;
        let mut candidate = None;
        while let Some(current) = node {
            parent = current.as_ptr();
            left = query < current.key().borrow();
            if left {
                node = current.left();
            } else {
                candidate = node;
                node = current.right();
            }
        }
        match candidate {
            Some(candidate) if !(candidate.key().borrow() < query) => {
                Search::Found(candidate.as_ptr())
            }
            _ => Search::Vacant { parent, left },
        }
    }

    /// End hint: a key above the maximum goes to the maximum's right child
    /// without a search; otherwise the insertion descent decides.
    fn end_hint_search<Q: Ord + ?Sized>(&self, query: &Q) -> Search
    where
        K: Borrow<Q>,
    {
        if let Some(max) = self.max_ref()
            && max.key().borrow() < query
        {
            return Search::Vacant {
                parent: max.as_ptr(),
                left: false,
            };
        }
        self.insertion_search(query)
    }

    /// The empty link just before `bound`, the lower bound of an absent key:
    /// `bound`'s left link when that is empty, otherwise the right link of
    /// `bound`'s predecessor (the maximum when there is no bound).
    fn vacancy_before(&self, bound: Option<NodeRef<'_, K, V>>) -> (*mut Header, bool) {
        match bound {
            None => match self.max_ref() {
                None => (null_mut(), true),
                Some(max) => (max.as_ptr(), false),
            },
            Some(bound) => match bound.left() {
                None => (bound.as_ptr(), true),
                Some(left) => (left.maximum().as_ptr(), false),
            },
        }
    }

    // -- insertion ----------------------------------------------------------

    pub fn subscript_default(&mut self, key: K) -> Result<&mut V, BadAlloc>
    where
        K: Copy,
        V: Default,
    {
        self.subscript_copy(&key, || Ok(key))
    }

    pub fn subscript_copy<Q: Ord + ?Sized, E: From<BadAlloc>>(
        &mut self,
        key: &Q,
        make_key: impl FnOnce() -> Result<K, E>,
    ) -> Result<&mut V, E>
    where
        K: Borrow<Q>,
        V: Default,
    {
        let bound = self.lower_bound_node(key);
        if let Some(found) = bound
            && !(key < found.key().borrow())
        {
            let found = Self::node(found.as_ptr());
            // SAFETY: found is a live node of this map, borrowed mutably with it.
            return Ok(unsafe { &mut (*found).value });
        }
        let (parent, left) = self.vacancy_before(bound);
        let node = Self::build_node(|| Ok::<_, E>((make_key()?, V::default())))?;
        // SAFETY: the position was found just above, and building the node
        // could not touch this map; the linked node is then a live node of
        // this map, borrowed mutably with it.
        Ok(unsafe { &mut (*self.attach(node, parent, left)).value })
    }

    pub fn copy_with<E: From<BadAlloc>>(
        &self,
        mut copy_entry: impl FnMut(&K, &V) -> Result<(K, V), E>,
    ) -> Result<Self, E> {
        let mut copy = Self::new();
        if self.root.is_null() {
            return Ok(copy);
        }
        // SAFETY: root is a live node of this map, which the shared borrow
        // keeps unmodified; the result is a complete tree with the source's
        // shape (T), whose maximum is found by walking right.
        unsafe {
            let root = Self::copy_subtree(self.root, null_mut(), &mut copy_entry)?;
            copy.root = root;
            copy.max = maximum(root);
        }
        copy.count = self.count;
        Ok(copy)
    }

    pub fn find(&self, key: &K) -> Option<V>
    where
        V: Copy,
    {
        self.find_node(key).map(|node| *node.value())
    }

    pub fn find_ref(&self, key: &K) -> Option<&V> {
        self.find_node(key).map(NodeRef::value)
    }

    pub fn find_ref_by(&self, order: impl Fn(&K) -> std::cmp::Ordering) -> Option<&V> {
        let mut node = self.root_ref();
        let mut bound = None;
        while let Some(current) = node {
            if order(current.key()) == Ordering::Less {
                node = current.right();
            } else {
                bound = node;
                node = current.left();
            }
        }
        bound
            .filter(|bound| order(bound.key()) != Ordering::Greater)
            .map(NodeRef::value)
    }

    /// Node first, then the early-stopping descent on `query`: links the node
    /// when the key is absent and destroys it otherwise. Returns the stored
    /// entry and whether the node was linked.
    fn emplace_node<Q: Ord + ?Sized>(
        &mut self,
        node: Owned<Node<K, V>>,
        query: &Q,
    ) -> (*mut Node<K, V>, bool)
    where
        K: Borrow<Q>,
    {
        match self.insertion_search(query) {
            Search::Found(found) => {
                drop(node);
                (Self::node(found), false)
            }
            Search::Vacant { parent, left } => {
                // SAFETY: parent and left come from insertion_search on this
                // map with no mutation since, as attach requires.
                (unsafe { self.attach(node, parent, left) }, true)
            }
        }
    }

    pub fn emplace_with<E: From<BadAlloc>>(
        &mut self,
        key: K,
        make_value: impl FnOnce() -> Result<V, E>,
    ) -> Result<bool, E>
    where
        K: Copy,
    {
        let node = Self::build_node(|| Ok::<_, E>((key, make_value()?)))?;
        Ok(self.emplace_node(node, &key).1)
    }

    pub fn emplace_copy<Q: Ord + ?Sized, E: From<BadAlloc>>(
        &mut self,
        key: &Q,
        make_entry: impl FnOnce() -> Result<(K, V), E>,
    ) -> Result<bool, E>
    where
        K: Borrow<Q>,
    {
        let node = Self::build_node(make_entry)?;
        Ok(self.emplace_node(node, key).1)
    }

    pub fn emplace_copy_entry<Q: Ord + ?Sized, E: From<BadAlloc>>(
        &mut self,
        key: &Q,
        make_entry: impl FnOnce() -> Result<(K, V), E>,
    ) -> Result<(&mut V, bool), E>
    where
        K: Borrow<Q>,
    {
        let node = Self::build_node(make_entry)?;
        let (stored, inserted) = self.emplace_node(node, key);
        // SAFETY: stored is a live node of this map, borrowed mutably with it.
        Ok((unsafe { &mut (*stored).value }, inserted))
    }

    pub fn insert(&mut self, key: K, value: V, overwrite: bool) -> Result<(), BadAlloc>
    where
        K: Copy,
    {
        self.insert_with(key, || Ok::<V, BadAlloc>(value), overwrite)
    }

    pub fn insert_with<E: From<BadAlloc>>(
        &mut self,
        key: K,
        make_value: impl FnOnce() -> Result<V, E>,
        overwrite: bool,
    ) -> Result<(), E>
    where
        K: Copy,
    {
        if !overwrite {
            return self.emplace_with(key, make_value).map(|_| ());
        }
        match self.insertion_search(&key) {
            Search::Found(found) => {
                let value = make_value()?;
                let found = Self::node(found);
                // SAFETY: found is a live node of this map, borrowed mutably
                // with it; the old value is dropped after the new one is built.
                drop(std::mem::replace(unsafe { &mut (*found).value }, value));
            }
            Search::Vacant { parent, left } => {
                let node = Self::build_node(|| Ok::<_, E>((key, make_value()?)))?;
                // SAFETY: parent and left come from insertion_search on this
                // map with no mutation since, as attach requires.
                unsafe { self.attach(node, parent, left) };
            }
        }
        Ok(())
    }

    /// Requests and links a node at a vacant position, or does nothing when
    /// the key was found. Returns whether a node was linked.
    fn insert_at<E: From<BadAlloc>>(
        &mut self,
        search: Search,
        make_entry: impl FnOnce() -> Result<(K, V), E>,
    ) -> Result<bool, E> {
        match search {
            Search::Found(_) => Ok(false),
            Search::Vacant { parent, left } => {
                let node = Self::build_node(make_entry)?;
                // SAFETY: the caller searched this map just before, and
                // building the node could not touch it.
                unsafe { self.attach(node, parent, left) };
                Ok(true)
            }
        }
    }

    pub fn insert_end_with<E: From<BadAlloc>>(
        &mut self,
        key: K,
        make_value: impl FnOnce() -> Result<V, E>,
    ) -> Result<(), E>
    where
        K: Copy,
    {
        let search = self.end_hint_search(&key);
        self.insert_at(search, || Ok((key, make_value()?)))
            .map(|_| ())
    }

    pub fn insert_unique_copy<E: From<BadAlloc>>(
        &mut self,
        key: &K,
        make_key: impl FnOnce() -> Result<K, E>,
    ) -> Result<(), E>
    where
        V: Default,
    {
        let search = self.unique_search(key);
        self.insert_at(search, || Ok((make_key()?, V::default())))
            .map(|_| ())
    }

    pub fn insert_set_copy<Q: Ord + ?Sized, E: From<BadAlloc>>(
        &mut self,
        key: &Q,
        make_key: impl FnOnce() -> Result<K, E>,
        end_hint: bool,
    ) -> Result<bool, E>
    where
        K: Borrow<Q>,
        V: Default,
    {
        let search = if end_hint {
            self.end_hint_search(key)
        } else {
            self.unique_search(key)
        };
        self.insert_at(search, || Ok((make_key()?, V::default())))
    }

    /// Node first with the moved key and value, then the descent on the
    /// node's own key.
    fn emplace_owned_node(
        &mut self,
        key: K,
        value: V,
    ) -> Result<(*mut Node<K, V>, bool), BadAlloc> {
        let node = Self::build_node(|| Ok::<_, BadAlloc>((key, value)))?;
        let search = self.insertion_search(&node.get().key);
        Ok(match search {
            Search::Found(found) => {
                drop(node);
                (Self::node(found), false)
            }
            Search::Vacant { parent, left } => {
                // SAFETY: the position was found just above, for this node's key.
                (unsafe { self.attach(node, parent, left) }, true)
            }
        })
    }

    pub fn emplace_owned(&mut self, key: K, value: V) -> Result<(), BadAlloc> {
        self.emplace_owned_node(key, value).map(|_| ())
    }

    pub fn emplace_owned_entry(&mut self, key: K, value: V) -> Result<(&V, bool), BadAlloc> {
        let (stored, inserted) = self.emplace_owned_node(key, value)?;
        // SAFETY: stored is a live node of this map, borrowed with it.
        Ok((unsafe { &(*stored).value }, inserted))
    }

    pub fn insert_unique_owned(&mut self, key: K, value: V) -> Result<(), BadAlloc> {
        let search = self.unique_search(&key);
        self.insert_at(search, || Ok((key, value))).map(|_| ())
    }

    pub fn emplace_cursor(&mut self, key: K, value: V) -> Result<MapCursor<K, V>, BadAlloc>
    where
        K: Copy,
    {
        let node = Self::build_node(|| Ok::<_, BadAlloc>((key, value)))?;
        let (stored, _) = self.emplace_node(node, &key);
        Ok(MapCursor::at(stored.cast()))
    }

    /// Look up a value, or build and emplace it after a miss. This has the
    /// same allocation and lookup order as find_cursor followed by emplace.
    pub fn try_get_or_emplace_mut(
        &mut self,
        key: K,
        make: impl FnOnce() -> Result<V, BadAlloc>,
    ) -> Result<&mut V, BadAlloc>
    where
        K: Copy,
    {
        let found = self.find_cursor(&key);
        let position = if found.is_end() {
            self.emplace_cursor(key, make()?)?
        } else {
            found
        };
        // SAFETY: both successful alternatives name a live non-end node of
        // this map. The returned exclusive borrow excludes all map access
        // until it ends, and the builder had no loan of the map.
        Ok(unsafe { &mut *self.cursor_value_mut(position) })
    }

    /// Walk from lower_bound, keeping Some(true) and erasing Some(false).
    /// None stops before the current entry. No loan of a value survives
    /// either advance, and erasure finds its successor before dropping it.
    pub fn retain_prefix_from(&mut self, first: &K, mut keep: impl FnMut(K, &V) -> Option<bool>)
    where
        K: Copy,
    {
        let mut position = self.lower_bound_cursor(first);
        // SAFETY: the initial cursor comes from this map, and each iteration
        // uses its own returned successor. The callback borrows only the
        // current value, and its borrow ends before deciding how to advance.
        unsafe {
            while let Some((key, value)) = self.cursor_entry(position) {
                match keep(key, value) {
                    None => break,
                    Some(true) => position = self.next_cursor(position),
                    Some(false) => position = self.erase_cursor(position),
                }
            }
        }
    }

    // -- iteration ----------------------------------------------------------

    pub fn try_for_each_key<E>(&self, mut visit: impl FnMut(&K) -> Result<(), E>) -> Result<(), E> {
        let mut node = self.first();
        while let Some(current) = node {
            visit(current.key())?;
            node = current.successor();
        }
        Ok(())
    }

    pub fn try_for_each_entry<E>(
        &self,
        mut visit: impl FnMut(&K, &V) -> Result<(), E>,
    ) -> Result<(), E> {
        let mut node = self.first();
        while let Some(current) = node {
            visit(current.key(), current.value())?;
            node = current.successor();
        }
        Ok(())
    }

    pub fn for_each_value_mut(&mut self, mut visit: impl FnMut(&mut V)) {
        let mut node = self.first().map_or(null_mut(), NodeRef::as_ptr);
        while !node.is_null() {
            // SAFETY: node is a live node of this map; the visitor gets the
            // only reference to its value and cannot reach the map's links.
            unsafe {
                visit(&mut (*Self::node(node)).value);
                node = successor(node);
            }
        }
    }

    pub fn pop_first_key(&mut self) -> Option<K>
    where
        K: Copy,
    {
        let first = self.first()?;
        let key = *first.key();
        let first = first.as_ptr();
        // SAFETY: first is a live node of this map, and nothing refers into it.
        unsafe { self.erase_node(first) };
        Some(key)
    }

    // -- lookup and cursors -------------------------------------------------

    pub fn find_mut<Q: Ord + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        let node = Self::node(self.find_node(key)?.as_ptr());
        // SAFETY: node is a live node of this map, borrowed mutably with it.
        Some(unsafe { &mut (*node).value })
    }

    pub fn find_cursor<Q: Ord + ?Sized>(&self, key: &Q) -> MapCursor<K, V>
    where
        K: Borrow<Q>,
    {
        MapCursor::of(self.find_node(key))
    }

    /// # Safety
    /// cursor is a live entry of this map that is not end. The caller keeps
    /// the returned value pointer free of conflicting access and does not
    /// use it after that entry is erased.
    pub unsafe fn cursor_value_mut(&mut self, cursor: MapCursor<K, V>) -> *mut V {
        // SAFETY: the cursor names a live node (caller); the address is taken
        // without forming a reference.
        unsafe { &raw mut (*Self::node(cursor.node)).value }
    }

    pub fn lower_bound_cursor<Q: Ord + ?Sized>(&self, key: &Q) -> MapCursor<K, V>
    where
        K: Borrow<Q>,
    {
        MapCursor::of(self.lower_bound_node(key))
    }

    pub fn lower_bound_key(&self, key: &K) -> Option<K>
    where
        K: Copy,
    {
        self.lower_bound_node(key).map(|node| *node.key())
    }

    pub fn erase_key<Q: Ord + ?Sized>(&mut self, key: &Q)
    where
        K: Borrow<Q>,
    {
        if let Some(node) = self.find_node(key) {
            let node = node.as_ptr();
            // SAFETY: node is a live node of this map, and nothing refers into
            // it.
            unsafe { self.erase_node(node) };
        }
    }

    fn upper_bound_node(&self, key: &K) -> Option<NodeRef<'_, K, V>> {
        let mut node = self.root_ref();
        let mut bound = None;
        while let Some(current) = node {
            if key < current.key() {
                bound = node;
                node = current.left();
            } else {
                node = current.right();
            }
        }
        bound
    }

    pub fn upper_bound_cursor(&self, key: &K) -> MapCursor<K, V> {
        MapCursor::of(self.upper_bound_node(key))
    }

    /// The greatest entry whose key is not above `key`, or `None` when every
    /// entry is strictly greater or the map is empty (equivalent to
    /// `previous_cursor(upper_bound_cursor(key))`).
    pub fn floor_entry(&self, key: &K) -> Option<(K, &V)>
    where
        K: Copy,
    {
        let node = match self.upper_bound_node(key) {
            Some(after) => after.predecessor()?,
            None => self.max_ref()?,
        };
        Some((*node.key(), node.value()))
    }

    /// # Safety
    /// cursor is end or a live entry of this map.
    pub unsafe fn previous_cursor(&self, cursor: MapCursor<K, V>) -> MapCursor<K, V> {
        if cursor.is_end() {
            return MapCursor::at(self.max);
        }
        // SAFETY: the cursor names a live node of this map (caller).
        MapCursor::at(unsafe { predecessor(cursor.node) })
    }

    /// # Safety
    /// cursor is end or a live entry of this map, and its value is not being
    /// mutated while the returned borrow is in use.
    pub unsafe fn cursor_entry(&self, cursor: MapCursor<K, V>) -> Option<(K, &V)>
    where
        K: Copy,
    {
        // SAFETY: the cursor is end or names a live node of this map whose
        // value is not being mutated (caller).
        let node = unsafe { NodeRef::new(cursor.node) }?;
        Some((*node.key(), node.value()))
    }

    /// # Safety
    /// cursor is a live entry of this map that is not end.
    pub unsafe fn next_cursor(&self, cursor: MapCursor<K, V>) -> MapCursor<K, V> {
        // SAFETY: the cursor names a live node of this map (caller).
        MapCursor::at(unsafe { successor(cursor.node) })
    }

    /// # Safety
    /// cursor is a live entry of this map that is not end, and no reference
    /// into that entry is used after the call.
    pub unsafe fn erase_cursor(&mut self, cursor: MapCursor<K, V>) -> MapCursor<K, V> {
        // SAFETY: the cursor names a live node of this map with no reference
        // into it used afterwards (caller); its successor is found first.
        unsafe {
            let next = successor(cursor.node);
            self.erase_node(cursor.node);
            MapCursor::at(next)
        }
    }
}

impl<K, V> Drop for OrderedMap<K, V> {
    /// Destroys and releases the nodes in descending key order.
    fn drop(&mut self) {
        // SAFETY: the map owns its whole tree, which nothing reaches after
        // drop.
        unsafe { Self::destroy(self.root) }
    }
}

/// A live position in an immutably borrowed map. Unlike a raw MapCursor,
/// this loan cannot survive map edits or cross into a different map.
pub struct MapReadCursor<'a, K, V> {
    node: Option<NodeRef<'a, K, V>>,
    map: &'a OrderedMap<K, V>,
}

impl<K: Ord + Copy, V> MapReadCursor<'_, K, V> {
    #[inline(always)]
    pub fn entry(&self) -> Option<(K, &V)> {
        let node = self.node?;
        Some((*node.key(), node.value()))
    }

    #[inline(always)]
    pub fn next(&self) -> Self {
        Self {
            node: self.node.expect("advance a live map position").successor(),
            map: self.map,
        }
    }

    #[inline(always)]
    pub fn previous(&self) -> Self {
        Self {
            node: match self.node {
                Some(node) => node.predecessor(),
                None => self.map.max_ref(),
            },
            map: self.map,
        }
    }
}

impl<K: Ord + Copy, V> OrderedMap<K, V> {
    #[inline(always)]
    pub fn lower_bound_view(&self, key: &K) -> MapReadCursor<'_, K, V> {
        MapReadCursor {
            node: self.lower_bound_node(key),
            map: self,
        }
    }

    #[inline(always)]
    pub fn upper_bound_view(&self, key: &K) -> MapReadCursor<'_, K, V> {
        MapReadCursor {
            node: self.upper_bound_node(key),
            map: self,
        }
    }
}

/// An editable interval between two live boundary nodes. The only erasures
/// before finish concern interior nodes. Readers borrow this owner, so an
/// entry view cannot span even an interior erase.
pub struct MapInterval<'a, K, V> {
    map: &'a mut OrderedMap<K, V>,
    begin: MapCursor<K, V>,
    end: MapCursor<K, V>,
}

impl<K: Ord + Copy, V: Copy> OrderedMap<K, V> {
    /// Split at each boundary, preserving the predecessor's value on an
    /// inserted boundary. Unlike a detached cursor, the interval retains the
    /// exclusive map loan and owns both live positions for its whole use.
    pub fn interval_after_splits(
        &mut self,
        first: K,
        limit: K,
    ) -> Result<MapInterval<'_, K, V>, BadAlloc> {
        assert!(first < limit, "nonempty map interval");
        let begin = self.split_at_predecessor(first)?;
        let end = self.split_at_predecessor(limit)?;
        assert!(begin.node != end.node, "distinct map interval boundaries");
        Ok(MapInterval {
            map: self,
            begin,
            end,
        })
    }

    fn split_at_predecessor(&mut self, key: K) -> Result<MapCursor<K, V>, BadAlloc> {
        let after = self.lower_bound_node(&key).expect("upper interval bound");
        if *after.key() == key {
            Ok(MapCursor::of(Some(after)))
        } else {
            let before = after.predecessor().expect("lower interval bound");
            let value = *before.value();
            self.emplace_cursor(key, value)
        }
    }
}

impl<K: Ord + Copy, V: Copy> MapInterval<'_, K, V> {
    pub fn begin(&self) -> MapReadCursor<'_, K, V> {
        // SAFETY: this private position remains live while the interval is
        // borrowed shared. The result uses the same borrow and map.
        let node = unsafe { NodeRef::new(self.begin.node) };
        MapReadCursor {
            node,
            map: self.map,
        }
    }

    pub fn erase_between(&mut self) {
        // SAFETY: begin and end stay live, and erase_cursor returns the next
        // live position or end. The map loan excludes any retained references.
        unsafe {
            let mut current = self.map.next_cursor(self.begin);
            while current.node != self.end.node {
                assert!(!current.is_end(), "reachable interval limit");
                current = self.map.erase_cursor(current);
            }
        }
    }

    pub fn set_begin(&mut self, value: V) {
        // SAFETY: begin is live and the exclusive loan excludes all readers.
        unsafe { *self.map.cursor_value_mut(self.begin) = value };
    }

    /// Remove equal adjoining boundaries, retaining any outer sentinel.
    /// This consumes the interval because its endpoint nodes can be erased.
    pub fn finish(mut self, mut same: impl FnMut(V, V) -> bool) {
        // SAFETY: both initial endpoints are live and distinct. If begin is
        // erased, take a new predecessor of the still-live end. Neither
        // copied value nor any raw borrow survives deletion. End is never
        // used after its optional erase.
        unsafe {
            let previous = self.map.previous_cursor(self.begin);
            if !previous.is_end()
                && same(
                    *self.map.cursor_entry(previous).unwrap().1,
                    *self.map.cursor_entry(self.begin).unwrap().1,
                )
            {
                self.map.erase_cursor(self.begin);
                self.begin = self.map.previous_cursor(self.end);
            }
            if !self.map.next_cursor(self.end).is_end()
                && same(
                    *self
                        .map
                        .cursor_entry(self.begin)
                        .expect("interval predecessor")
                        .1,
                    *self.map.cursor_entry(self.end).unwrap().1,
                )
            {
                self.map.erase_cursor(self.end);
            }
        }
    }
}

#[cfg(test)]
mod borrowed_entries_tests {
    use super::*;

    #[test]
    fn emplace_builds_only_after_a_miss_and_lends_the_live_value() {
        let mut map = OrderedMap::<u32, Vec<u32>>::new();
        let mut built = 0;
        map.try_get_or_emplace_mut(2, || {
            built += 1;
            Ok(vec![4, 8])
        })
        .unwrap()
        .push(16);

        let value = map
            .try_get_or_emplace_mut(2, || panic!("the hit must not build a value"))
            .unwrap();
        assert_eq!(value, &[4, 8, 16]);
        value.push(32);
        assert_eq!(built, 1);

        assert!(matches!(
            map.try_get_or_emplace_mut(1, || {
                built += 1;
                Err(BadAlloc)
            }),
            Err(BadAlloc)
        ));
        assert_eq!(built, 2);
        assert!(map.find_mut(&1).is_none());
        assert_eq!(map.find_mut(&2).unwrap(), &[4, 8, 16, 32]);
    }

    #[test]
    fn editable_prefix_visits_successors_after_erase_and_stops_at_the_boundary() {
        use std::{cell::RefCell, rc::Rc};

        struct Tracked {
            slot: u32,
            drops: Rc<RefCell<Vec<u32>>>,
        }

        impl Drop for Tracked {
            fn drop(&mut self) {
                self.drops.borrow_mut().push(self.slot);
            }
        }

        let drops = Rc::new(RefCell::new(Vec::new()));
        let mut map = OrderedMap::new();
        for (group, value) in [
            (7, 4),
            (7, 2),
            (7, 6),
            (7, 1),
            (7, 3),
            (7, 5),
            (7, 7),
            (6, 0),
            (9, 8),
        ] {
            map.emplace_owned(
                (group, value),
                Tracked {
                    slot: value,
                    drops: drops.clone(),
                },
            )
            .unwrap();
        }
        let mut seen = Vec::new();
        map.retain_prefix_from(&(7, 2), |key, value| {
            assert_eq!(key.1, value.slot);
            seen.push(value.slot);
            (key.0 == 7).then_some(!matches!(value.slot, 2 | 4 | 5))
        });
        assert_eq!(seen, [2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(RefCell::borrow(&drops).as_slice(), &[2, 4, 5]);
        map.retain_prefix_from(&(10, 0), |_, _| panic!("end must not visit"));
        let mut remaining = Vec::new();
        map.try_for_each_key(|key| {
            remaining.push(*key);
            Ok::<_, BadAlloc>(())
        })
        .unwrap();
        assert_eq!(remaining, [(6, 0), (7, 1), (7, 3), (7, 6), (7, 7), (9, 8)]);
        drop(map);
        assert_eq!(
            RefCell::borrow(&drops).as_slice(),
            &[2, 4, 5, 8, 7, 6, 3, 1, 0]
        );
    }

    #[test]
    fn floor_entry_finds_greatest_key_not_above_query() {
        let mut map = OrderedMap::<u32, u8>::new();
        assert_eq!(map.floor_entry(&10), None);
        for (k, v) in [(10, 1), (20, 2), (30, 3)] {
            map.insert(k, v, true).unwrap();
        }
        assert_eq!(map.floor_entry(&5), None);
        assert_eq!(map.floor_entry(&10), Some((10, &1)));
        assert_eq!(map.floor_entry(&15), Some((10, &1)));
        assert_eq!(map.floor_entry(&20), Some((20, &2)));
        assert_eq!(map.floor_entry(&29), Some((20, &2)));
        assert_eq!(map.floor_entry(&30), Some((30, &3)));
        assert_eq!(map.floor_entry(&99), Some((30, &3)));
    }
}
