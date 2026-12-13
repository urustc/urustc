//! Translation of dev/src/abi/itanium/abi_graph.h.
use super::abi_mangle_h::*;
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::internal_error_h::InternalError;
use crate::compat::BadAlloc;
use std::convert::Infallible;

pub type AbiNode = u32;
pub const ABI_NONE: AbiNode = 0;
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbiNodeKind(pub u8);
pub const ABI_NODE_NONE: AbiNodeKind = AbiNodeKind(0);
pub const ABI_NODE_STRING: AbiNodeKind = AbiNodeKind(1);
pub const ABI_NODE_STD: AbiNodeKind = AbiNodeKind(2);
pub const ABI_NODE_FUNCTION_SCOPE: AbiNodeKind = AbiNodeKind(3);
pub const ABI_NODE_NAME: AbiNodeKind = AbiNodeKind(4);
pub const ABI_NODE_OPERATOR_NAME: AbiNodeKind = AbiNodeKind(5);
pub const ABI_NODE_CTOR_DTOR_NAME: AbiNodeKind = AbiNodeKind(6);
pub const ABI_NODE_CONVERSION_NAME: AbiNodeKind = AbiNodeKind(7);
pub const ABI_NODE_LITERAL_OPERATOR_NAME: AbiNodeKind = AbiNodeKind(8);
pub const ABI_NODE_CLOSURE_NAME: AbiNodeKind = AbiNodeKind(9);
pub const ABI_NODE_UNNAMED_TYPE_NAME: AbiNodeKind = AbiNodeKind(10);
pub const ABI_NODE_DECOMPOSITION_NAME: AbiNodeKind = AbiNodeKind(11);
pub const ABI_NODE_TEMPLATE_ID: AbiNodeKind = AbiNodeKind(12);
pub const ABI_NODE_STD_ABBREVIATION: AbiNodeKind = AbiNodeKind(13);
pub const ABI_NODE_BUILTIN: AbiNodeKind = AbiNodeKind(14);
pub const ABI_NODE_VENDOR_TYPE: AbiNodeKind = AbiNodeKind(15);
pub const ABI_NODE_POINTER: AbiNodeKind = AbiNodeKind(16);
pub const ABI_NODE_LVALUE_REFERENCE: AbiNodeKind = AbiNodeKind(17);
pub const ABI_NODE_RVALUE_REFERENCE: AbiNodeKind = AbiNodeKind(18);
pub const ABI_NODE_PACK_EXPANSION: AbiNodeKind = AbiNodeKind(19);
pub const ABI_NODE_COMPLEX: AbiNodeKind = AbiNodeKind(20);
pub const ABI_NODE_QUALIFIED: AbiNodeKind = AbiNodeKind(21);
pub const ABI_NODE_VENDOR_QUALIFIED: AbiNodeKind = AbiNodeKind(22);
pub const ABI_NODE_ARRAY: AbiNodeKind = AbiNodeKind(23);
pub const ABI_NODE_FUNCTION_TYPE: AbiNodeKind = AbiNodeKind(24);
pub const ABI_NODE_MEMBER_POINTER: AbiNodeKind = AbiNodeKind(25);
pub const ABI_NODE_TEMPLATE_PARAM: AbiNodeKind = AbiNodeKind(26);
pub const ABI_NODE_DECLTYPE: AbiNodeKind = AbiNodeKind(27);
pub const ABI_NODE_LITERAL: AbiNodeKind = AbiNodeKind(28);
pub const ABI_NODE_TEMPLATE_PARAM_DECL: AbiNodeKind = AbiNodeKind(29);
pub const ABI_NODE_DECLARED_ARGUMENT: AbiNodeKind = AbiNodeKind(30);
pub const ABI_NODE_EXPRESSION_ARGUMENT: AbiNodeKind = AbiNodeKind(31);
pub const ABI_NODE_ARGUMENT_PACK: AbiNodeKind = AbiNodeKind(32);
pub const ABI_NODE_ENTITY_ARGUMENT: AbiNodeKind = AbiNodeKind(33);
pub const ABI_NODE_FUNCTION_PARAM: AbiNodeKind = AbiNodeKind(34);
pub const ABI_NODE_OPERATION: AbiNodeKind = AbiNodeKind(35);
pub const ABI_NODE_CALL: AbiNodeKind = AbiNodeKind(36);
pub const ABI_NODE_CAST: AbiNodeKind = AbiNodeKind(37);
pub const ABI_NODE_UNRESOLVED_NAME: AbiNodeKind = AbiNodeKind(38);
pub const ABI_NODE_VENDOR_EXPRESSION: AbiNodeKind = AbiNodeKind(39);
pub const ABI_NODE_SIZEOF_TYPE: AbiNodeKind = AbiNodeKind(40);
pub const ABI_NODE_SCOPED_MEMBER: AbiNodeKind = AbiNodeKind(41);
pub const ABI_NODE_UNRESOLVED_PREFIX: AbiNodeKind = AbiNodeKind(42);
pub const ABI_NODE_MEMBER_ACCESS: AbiNodeKind = AbiNodeKind(43);
pub const ABI_NODE_ENTITY_REFERENCE: AbiNodeKind = AbiNodeKind(44);
pub const ABI_NODE_EXPRESSION_LIST: AbiNodeKind = AbiNodeKind(45);
pub const ABI_NODE_ALLOCATION: AbiNodeKind = AbiNodeKind(46);
pub const ABI_NODE_FUNCTION_ENCODING: AbiNodeKind = AbiNodeKind(47);
pub const ABI_NODE_EXTERNAL_SYMBOL: AbiNodeKind = AbiNodeKind(48);
pub const ABI_NODE_SUBOBJECT: AbiNodeKind = AbiNodeKind(49);
pub const ABI_NODE_KIND_COUNT: AbiNodeKind = AbiNodeKind(50);
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbiNodeFlag(pub u8);
pub const ABI_FLAG_RAW: u8 = 1;
pub const ABI_FLAG_INTERNAL: u8 = 1;
pub const ABI_FLAG_VARIADIC: u8 = 1;
pub const ABI_FLAG_SUBSTITUTABLE: u8 = 1;
pub const ABI_FLAG_ID_EXPRESSION: u8 = 1;
pub const ABI_FLAG_ADDRESS_OF: u8 = 1;
pub const ABI_FLAG_CLOSE_QUALIFIER: u8 = 1;
pub const ABI_FLAG_FLOATING: u8 = 1;
pub const ABI_FLAG_THIS: u8 = 1;
pub const ABI_FLAG_PREFIX: u8 = 1;
pub const ABI_FLAG_PACK: u8 = 1;
pub const ABI_FLAG_GLOBAL: u8 = 1;
pub const ABI_FLAG_PARENTHESIZED: u8 = 1;
pub const ABI_FLAG_ONE_PAST: u8 = 1;
pub const ABI_FLAG_HIDDEN_TAGS: u8 = 2;
pub const ABI_FLAG_NONTHROWING: u8 = 2;
pub const ABI_FLAG_DATA_MEMBER: u8 = 4;
pub const ABI_FLAG_UNSIGNED_VALUE: u8 = 2;
pub const ABI_FLAG_NO_VALUE: u8 = 4;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AbiNodeData {
    pub kind: AbiNodeKind,
    pub flags: u8,
    pub code: u16,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub list_begin: u32,
    pub list_size: u32,
}
pub use crate::compat::arena_slots::ArenaTextRecord as AbiText;
pub(super) use crate::compat::arena_slots::ArenaTextRecords as AbiTexts;

/// A node list a constructor reads, the C++ `const AbiNode* items, count`:
/// the caller's own storage, or the stored list of a node of this graph. The
/// C++ accepts a list() pointer and tests whether it lies in lists_, copying
/// it before the construction can grow (and move) lists_; a Rust borrow of
/// lists_ cannot cross a construction, so a stored list is named by its node
/// and is the case that test selects.
#[derive(Clone, Copy)]
pub enum AbiItems<'a> {
    Caller(&'a [AbiNode]),
    ListOf(AbiNode),
}

// Distinct original exception identities, propagated at their throw sites.
// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum GraphError as GraphErrorKind {
        Allocation(BadAlloc),
        Internal(InternalError),
    }
}
impl From<BadAlloc> for GraphError {
    fn from(value: BadAlloc) -> Self {
        Self::Allocation(value)
    }
}

/// The nodes of one translation unit or tool run. An AbiNode is a plain
/// index that no type ties to a graph or to the epoch before a reset, so the
/// accessors (node, kind, list, list_of, list_size, text) check every index
/// they form from an id or a node's data: any u32 is a sound argument, and a
/// failed check stops where the C++ would index out of range. The text
/// records and the arena they name are carried by AbiTexts.
pub struct AbiGraph {
    /// The C++ members arena_ and arena_start_, with texts_ (see AbiTexts).
    pub(super) texts_: AbiTexts,
    pub(super) nodes_: Vec<AbiNodeData>,
    pub(super) hashes_: Vec<u32>,
    pub(super) lists_: Vec<AbiNode>,
    pub(super) index_: Vec<AbiNode>,
    pub(super) scratch_: Vec<AbiNode>,
    pub(super) tag_memo_: Vec<u8>,
    pub(super) tag_marks_: Vec<u32>,
    pub(super) tag_written_marks_: Vec<u32>,
    pub(super) tag_epoch_: u32,
    pub(super) tag_set_memo_: [Vec<u32>; 3],
    pub(super) tag_sets_: Vec<TagSet>,
    pub(super) tag_set_items_: Vec<AbiNode>,
    pub(super) tag_scratch_: Vec<AbiNode>,
    pub(super) underived_: FlatMap<AbiNode, AbiNode, NodeHash>,
    pub(super) intern_requests_: usize,
    pub(super) intern_hits_: usize,
}
#[derive(Clone, Copy)]
pub(super) struct TagSet {
    pub first: u32,
    pub count: u32,
}
#[derive(Default)]
pub(super) struct NodeHash;
impl FlatMapHash<AbiNode> for NodeHash {
    fn hash(&self, node: &AbiNode) -> u64 {
        node.wrapping_mul(0x9E3779B1) as u64
    }
}
impl AbiGraph {
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
    pub fn node(&self, id: AbiNode) -> &AbiNodeData {
        &self.nodes_[id as usize]
    }
    pub fn kind(&self, id: AbiNode) -> AbiNodeKind {
        self.nodes_[id as usize].kind
    }
    /// The node's list_size(id) items (the C++ returns their first address).
    /// The borrow of the graph ends before any construction or reset.
    pub fn list(&self, id: AbiNode) -> &[AbiNode] {
        self.list_of(&self.nodes_[id as usize])
    }
    /// list() for a node whose data the caller already holds.
    pub fn list_of(&self, data: &AbiNodeData) -> &[AbiNode] {
        &self.lists_[data.list_begin as usize..data.list_begin as usize + data.list_size as usize]
    }
    pub fn list_size(&self, id: AbiNode) -> u32 {
        self.nodes_[id as usize].list_size
    }
    /// The string's length bytes (a NUL follows them in the arena). The borrow
    /// of the graph ends before reset or destruction releases the arena.
    pub fn text(&self, string: AbiNode) -> &[u8] {
        self.texts_.get(self.nodes_[string as usize].a as usize)
    }
    pub fn size(&self) -> u32 {
        self.nodes_.len() as u32
    }
    pub fn pointer(&mut self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        self.unary(ABI_NODE_POINTER, ty)
    }
    pub fn lvalue_reference(&mut self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        self.unary(ABI_NODE_LVALUE_REFERENCE, ty)
    }
    pub fn rvalue_reference(&mut self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        self.unary(ABI_NODE_RVALUE_REFERENCE, ty)
    }
    pub fn pack_expansion(&mut self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        self.unary(ABI_NODE_PACK_EXPANSION, ty)
    }
    pub fn complex_pair(&mut self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        self.unary(ABI_NODE_COMPLEX, ty)
    }
    pub fn intern_requests(&self) -> usize {
        self.intern_requests_
    }
    pub fn intern_hits(&self) -> usize {
        self.intern_hits_
    }
}
