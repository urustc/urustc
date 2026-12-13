//! Translation of dev/src/abi/itanium/abi_graph.cpp.
use super::abi_graph_h::*;
use super::abi_mangle_h::*;
use super::flat_map_h::FlatMap;
use super::internal_error_h::InternalError;
use crate::compat::{sequence, sort, vector};
use std::mem::size_of;

const kInitialIndexSize: usize = 1024;
const kPlainTags: u32 = 0;
const kScopedTags: u32 = 1;
const kWrittenTags: u32 = 2;
const kSmallTagSet: usize = 8;

fn mix(mut hash: u32, value: u32) -> u32 {
    hash ^= value;
    hash = hash.wrapping_mul(16777619);
    hash ^ (hash >> 15)
}
fn make_data(kind: AbiNodeKind) -> AbiNodeData {
    AbiNodeData {
        kind,
        flags: 0,
        code: 0,
        a: 0,
        b: 0,
        c: 0,
        list_begin: 0,
        list_size: 0,
    }
}
impl AbiGraph {
    pub fn new() -> Result<Self, GraphError> {
        let mut graph = Self {
            texts_: AbiTexts::new(),
            nodes_: Vec::new(),
            hashes_: Vec::new(),
            lists_: Vec::new(),
            index_: Vec::new(),
            scratch_: Vec::new(),
            tag_memo_: Vec::new(),
            tag_marks_: Vec::new(),
            tag_written_marks_: Vec::new(),
            tag_epoch_: 0,
            tag_set_memo_: std::array::from_fn(|_| Vec::new()),
            tag_sets_: Vec::new(),
            tag_set_items_: Vec::new(),
            tag_scratch_: Vec::new(),
            underived_: FlatMap::new(),
            intern_requests_: 0,
            intern_hits_: 0,
        };
        crate::compat::cpp_try!(graph.texts_.start());
        crate::compat::cpp_try!(vector::push(&mut graph.nodes_, make_data(ABI_NODE_NONE)));
        crate::compat::cpp_try!(vector::push(&mut graph.hashes_, 0));
        crate::compat::cpp_try!(vector::assign(
            &mut graph.index_,
            kInitialIndexSize,
            ABI_NONE,
        ));
        Ok(graph)
    }
    pub fn reset(&mut self) -> Result<(), GraphError> {
        crate::compat::cpp_try!(vector::resize(
            &mut self.nodes_,
            1,
            make_data(ABI_NODE_NONE),
        ));
        crate::compat::cpp_try!(vector::resize(&mut self.hashes_, 1, 0));
        self.lists_.clear();
        self.texts_.clear();
        crate::compat::cpp_try!(vector::assign(
            &mut self.index_,
            kInitialIndexSize,
            ABI_NONE,
        ));
        self.tag_memo_.clear();
        self.tag_marks_.clear();
        self.tag_written_marks_.clear();
        for memo in &mut self.tag_set_memo_ {
            memo.clear();
        }
        self.tag_sets_.clear();
        self.tag_set_items_.clear();
        self.tag_epoch_ = 0;
        crate::compat::cpp_try!(self.underived_.clear());
        self.texts_.rewind();
        Ok(())
    }
    pub fn value(&self, literal: AbiNode) -> i64 {
        let data = &self.nodes_[literal as usize];
        let bits = ((data.c as u64) << 32) | data.b as u64;
        bits as i64
    }
    pub fn bytes_reserved(&self) -> usize {
        self.texts_.arena_bytes_reserved()
            + self.nodes_.capacity() * size_of::<AbiNodeData>()
            + self.hashes_.capacity() * size_of::<u32>()
            + self.lists_.capacity() * size_of::<AbiNode>()
            + self.texts_.capacity() * size_of::<AbiText>()
            + self.index_.capacity() * size_of::<AbiNode>()
    }
    fn text_hash(&self, text: &[u8]) -> u32 {
        let mut hash = 2166136261u32 ^ ABI_NODE_STRING.0 as u32;
        for &byte in text {
            hash ^= byte as u32;
            hash = hash.wrapping_mul(16777619);
        }
        hash
    }
    fn hash_of(&self, data: &AbiNodeData, items: &[AbiNode]) -> u32 {
        let mut hash = 2166136261u32;
        hash = mix(
            hash,
            data.kind.0 as u32 | ((data.flags as u32) << 8) | ((data.code as u32) << 16),
        );
        hash = mix(hash, data.a);
        hash = mix(hash, data.b);
        hash = mix(hash, data.c);
        for &item in items {
            hash = mix(hash, item);
        }
        mix(hash, items.len() as u32)
    }
    fn same(&self, id: AbiNode, data: &AbiNodeData, items: &[AbiNode]) -> bool {
        let existing = &self.nodes_[id as usize];
        if existing.kind != data.kind
            || existing.flags != data.flags
            || existing.code != data.code
            || existing.a != data.a
            || existing.b != data.b
            || existing.c != data.c
            || existing.list_size as usize != items.len()
        {
            return false;
        }
        items.is_empty() || self.list(id) == items
    }
    fn grow_index(&mut self) -> Result<(), GraphError> {
        let mut grown = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut grown,
            self.index_.len().wrapping_mul(2),
            ABI_NONE,
        ));
        let mask = (grown.len() - 1) as u32;
        for &id in &self.index_ {
            if id == ABI_NONE {
                continue;
            }
            let mut position = self.hashes_[id as usize] & mask;
            while grown[position as usize] != ABI_NONE {
                position = position.wrapping_add(1) & mask;
            }
            grown[position as usize] = id;
        }
        std::mem::swap(&mut self.index_, &mut grown);
        Ok(())
    }
    pub fn string(&mut self, text: &[u8]) -> Result<AbiNode, GraphError> {
        self.intern_requests_ = self.intern_requests_.wrapping_add(1);
        let hash = self.text_hash(text);
        let mask = (self.index_.len() - 1) as u32;
        let mut position = hash & mask;
        let mut id = self.index_[position as usize];
        while id != ABI_NONE {
            if self.hashes_[id as usize] == hash && self.nodes_[id as usize].kind == ABI_NODE_STRING
            {
                let existing = self.text(id);
                if existing.len() == text.len() && existing == text {
                    self.intern_hits_ = self.intern_hits_.wrapping_add(1);
                    return Ok(id);
                }
            }
            position = position.wrapping_add(1) & mask;
            id = self.index_[position as usize];
        }
        let mut data = make_data(ABI_NODE_STRING);
        data.a = self.texts_.len() as u32;
        crate::compat::cpp_try!(self.texts_.push(text));
        let id = self.nodes_.len() as AbiNode;
        crate::compat::cpp_try!(vector::push(&mut self.nodes_, data));
        crate::compat::cpp_try!(vector::push(&mut self.hashes_, hash));
        self.index_[position as usize] = id;
        if self.nodes_.len().wrapping_mul(2) > self.index_.len() {
            crate::compat::cpp_try!(self.grow_index());
        }
        Ok(id)
    }
    fn intern(&mut self, data: &AbiNodeData, items: AbiItems<'_>) -> Result<AbiNode, GraphError> {
        self.intern_requests_ = self.intern_requests_.wrapping_add(1);
        let items: &[AbiNode] = match items {
            AbiItems::Caller(items) => items,
            AbiItems::ListOf(node) => {
                let stored = &self.nodes_[node as usize];
                let count = stored.list_size as usize;
                if count == 0 {
                    &[]
                } else {
                    let begin = stored.list_begin as usize;
                    crate::compat::cpp_try!(sequence::assign(
                        &mut self.scratch_,
                        &self.lists_[begin..begin + count]
                    ));
                    &self.scratch_
                }
            }
        };
        let count = items.len();
        let hash = self.hash_of(data, items);
        let mask = (self.index_.len() - 1) as u32;
        let mut position = hash & mask;
        let mut id = self.index_[position as usize];
        while id != ABI_NONE {
            if self.hashes_[id as usize] == hash && self.same(id, data, items) {
                self.intern_hits_ = self.intern_hits_.wrapping_add(1);
                return Ok(id);
            }
            position = position.wrapping_add(1) & mask;
            id = self.index_[position as usize];
        }
        let mut stored = *data;
        stored.list_begin = self.lists_.len() as u32;
        stored.list_size = count as u32;
        crate::compat::cpp_try!(sequence::insert(&mut self.lists_, items));
        let id = self.nodes_.len() as AbiNode;
        crate::compat::cpp_try!(vector::push(&mut self.nodes_, stored));
        crate::compat::cpp_try!(vector::push(&mut self.hashes_, hash));
        self.index_[position as usize] = id;
        if self.nodes_.len().wrapping_mul(2) > self.index_.len() {
            crate::compat::cpp_try!(self.grow_index());
        }
        Ok(id)
    }
    pub(super) fn unary(
        &mut self,
        kind: AbiNodeKind,
        operand: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(kind);
        data.a = operand;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    /// The nodes items names, borrowed from the caller or from lists_.
    fn items<'s>(&'s self, items: AbiItems<'s>) -> &'s [AbiNode] {
        match items {
            AbiItems::Caller(items) => items,
            AbiItems::ListOf(node) => self.list(node),
        }
    }
}
fn sort_strings(graph: &AbiGraph, strings: &mut Vec<AbiNode>) {
    sort::sort(strings, |left, right| {
        let a = graph.text(left);
        let b = graph.text(right);
        let shorter = a.len().min(b.len());
        let order = a[..shorter].cmp(&b[..shorter]);
        if !order.is_eq() {
            order.is_lt()
        } else {
            a.len() < b.len()
        }
    });
    strings.dedup();
}
impl AbiGraph {
    pub fn std_scope(&mut self) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(
            self.intern(&make_data(ABI_NODE_STD), AbiItems::Caller(&[]))
        ))
    }
    pub fn function_scope(
        &mut self,
        encoding: AbiNode,
        default_argument: u32,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_FUNCTION_SCOPE);
        data.a = encoding;
        data.b = default_argument;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn data_member_prefix(
        &mut self,
        parent: AbiNode,
        member: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_NAME);
        data.a = parent;
        data.b = member;
        data.flags = ABI_FLAG_DATA_MEMBER;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn raw_function_scope(&mut self, fragment: AbiNode) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_FUNCTION_SCOPE);
        data.flags = ABI_FLAG_RAW;
        data.a = fragment;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn name(
        &mut self,
        parent: AbiNode,
        unqualified: AbiNode,
        tags: AbiItems<'_>,
        discriminator: u32,
        internal_linkage: bool,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_NAME);
        data.a = parent;
        data.b = unqualified;
        data.c = discriminator;
        data.flags = if internal_linkage {
            ABI_FLAG_INTERNAL
        } else {
            0
        };
        let tags = self.items(tags);
        if tags.is_empty() {
            return self.intern(&data, AbiItems::Caller(&[]));
        }
        let mut sorted = crate::compat::cpp_try!(sequence::copy(tags));
        sort_strings(self, &mut sorted);
        self.intern(&data, AbiItems::Caller(&sorted))
    }
    pub fn with_tags(
        &mut self,
        tagged: AbiNode,
        tags: AbiItems<'_>,
    ) -> Result<AbiNode, GraphError> {
        let data = self.nodes_[tagged as usize];
        if data.kind == ABI_NODE_TEMPLATE_ID {
            let templ = crate::compat::cpp_try!(self.with_tags(data.a, tags));
            return self.template_id(templ, AbiItems::ListOf(tagged));
        }
        if data.kind != ABI_NODE_NAME && data.kind != ABI_NODE_STD_ABBREVIATION {
            return Err(GraphError::Internal(crate::compat::cpp_try!(
                InternalError::from_cstr(c"ABI tags need a named type", InternalError::kNoLocation,)
            )));
        }
        let mut merged = crate::compat::cpp_try!(sequence::copy(self.list(tagged)));
        crate::compat::cpp_try!(sequence::insert(&mut merged, self.items(tags)));
        sort_strings(self, &mut merged);
        self.intern(&data, AbiItems::Caller(&merged))
    }
    pub fn tagged_namespace(
        &mut self,
        parent: AbiNode,
        unqualified: AbiNode,
        tags: &[AbiNode],
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_NAME);
        data.a = parent;
        data.b = unqualified;
        data.flags = ABI_FLAG_HIDDEN_TAGS;
        let mut sorted = crate::compat::cpp_try!(sequence::copy(tags));
        sort_strings(self, &mut sorted);
        self.intern(&data, AbiItems::Caller(&sorted))
    }
    pub fn sort_tags(&self, tags: &mut Vec<AbiNode>) {
        sort_strings(self, tags);
    }
    pub fn note_implicit_tags(
        &mut self,
        derived: AbiNode,
        underived: AbiNode,
    ) -> Result<(), GraphError> {
        if self.underived_.find(&derived).is_null() {
            crate::compat::cpp_try!(self.underived_.insert(&derived, &underived));
        }
        Ok(())
    }
    pub fn collect_tags(
        &mut self,
        node: AbiNode,
        tags: &mut Vec<AbiNode>,
        written_in_scopes: bool,
    ) -> Result<(), GraphError> {
        let mode = if written_in_scopes {
            kScopedTags
        } else {
            kPlainTags
        };
        let set = crate::compat::cpp_try!(self.tag_set(node, mode));
        if set >= 3 {
            let found = self.tag_sets_[(set - 3) as usize];
            crate::compat::cpp_try!(sequence::insert(
                tags,
                &self.tag_set_items_
                    [found.first as usize..found.first as usize + found.count as usize],
            ));
            return Ok(());
        }
        if set != 2 {
            return Ok(());
        }
        self.tag_epoch_ = self.tag_epoch_.wrapping_add(1);
        if self.tag_epoch_ == 0 {
            self.tag_marks_.fill(0);
            self.tag_written_marks_.fill(0);
            self.tag_epoch_ = 1;
        }
        self.walk_tags(node, tags, mode)
    }
    fn tag_set(&mut self, mut node: AbiNode, mode: u32) -> Result<u32, GraphError> {
        node = self.tag_node(node);
        if !crate::compat::cpp_try!(self.holds_tags(node)) {
            return Ok(1);
        }
        if self.tag_set_memo_[mode as usize].len() <= node as usize {
            crate::compat::cpp_try!(vector::resize(
                &mut self.tag_set_memo_[mode as usize],
                self.nodes_.len(),
                0,
            ));
        }
        if self.tag_set_memo_[mode as usize][node as usize] != 0 {
            return Ok(self.tag_set_memo_[mode as usize][node as usize]);
        }
        let (mut a, mut b, mut c, mut count, mut own) = (ABI_NONE, ABI_NONE, ABI_NONE, 0, false);
        self.tag_components(node, &mut a, &mut b, &mut c, &mut count, &mut own);
        let data = self.nodes_[node as usize];
        // The C++ keeps list(node); tag queries construct no node, so the
        // list stays at list_begin and is reread by index across the recursion.
        let items = data.list_begin as usize;
        let below = if mode == kWrittenTags
            || (mode == kScopedTags && data.kind == ABI_NODE_FUNCTION_SCOPE)
        {
            kWrittenTags
        } else {
            mode
        };
        let own_tags = own
            && data.list_size != 0
            && !(mode == kWrittenTags
                && data.kind == ABI_NODE_NAME
                && data.flags & ABI_FLAG_HIDDEN_TAGS != 0);
        let base = self.tag_scratch_.len();
        if own_tags {
            crate::compat::cpp_try!(sequence::insert(
                &mut self.tag_scratch_,
                &self.lists_[items..items + data.list_size as usize],
            ));
        }
        let mut large = false;
        let mut only = 0;
        let mut contributors = 0u32;
        let mut add = |graph: &mut Self, component: AbiNode| -> Result<(), GraphError> {
            let set = crate::compat::cpp_try!(graph.tag_set(component, below));
            if set == 2 {
                large = true;
            } else if set >= 3 {
                let found = graph.tag_sets_[(set - 3) as usize];
                crate::compat::cpp_try!(sequence::insert(
                    &mut graph.tag_scratch_,
                    &graph.tag_set_items_
                        [found.first as usize..found.first as usize + found.count as usize],
                ));
                only = set;
                contributors = contributors.wrapping_add(1);
            }
            Ok(())
        };
        crate::compat::cpp_try!(add(self, a));
        crate::compat::cpp_try!(add(self, b));
        crate::compat::cpp_try!(add(self, c));
        for i in 0..count {
            let item = self.lists_[items + i as usize];
            crate::compat::cpp_try!(add(self, item));
        }
        let mut result = 2;
        if !large {
            sort::sort(&mut self.tag_scratch_[base..], |a, b| a < b);
            // std::unique on just the suffix, preserving the outer query's scratch.
            let mut end = base;
            for i in base..self.tag_scratch_.len() {
                if end == base || self.tag_scratch_[end - 1] != self.tag_scratch_[i] {
                    self.tag_scratch_[end] = self.tag_scratch_[i];
                    end += 1;
                }
            }
            self.tag_scratch_.truncate(end);
            let size = self.tag_scratch_.len() - base;
            if size == 0 {
                result = 1;
            } else if !own_tags && contributors == 1 {
                result = only;
            } else if size <= kSmallTagSet {
                crate::compat::cpp_try!(vector::push(
                    &mut self.tag_sets_,
                    TagSet {
                        first: self.tag_set_items_.len() as u32,
                        count: size as u32,
                    },
                ));
                crate::compat::cpp_try!(sequence::insert(
                    &mut self.tag_set_items_,
                    &self.tag_scratch_[base..],
                ));
                result = self.tag_sets_.len().wrapping_add(2) as u32;
            }
        }
        self.tag_scratch_.truncate(base);
        self.tag_set_memo_[mode as usize][node as usize] = result;
        Ok(result)
    }
    fn tag_node(&mut self, node: AbiNode) -> AbiNode {
        if self.underived_.size() != 0
            && let Some(plain) = self.underived_.find_mut(&node)
        {
            return *plain;
        }
        node
    }
    fn tag_components(
        &self,
        node: AbiNode,
        a: &mut AbiNode,
        b: &mut AbiNode,
        c: &mut AbiNode,
        count: &mut u32,
        own: &mut bool,
    ) {
        let data = &self.nodes_[node as usize];
        let (mut walk_a, mut walk_b, mut walk_list) = (false, false, false);
        *own = false;
        match data.kind {
            ABI_NODE_NAME | ABI_NODE_STD_ABBREVIATION => {
                *own = true;
                walk_a = data.kind == ABI_NODE_NAME;
                walk_b = walk_a;
            }
            ABI_NODE_FUNCTION_SCOPE => {
                walk_a = data.flags & ABI_FLAG_RAW == 0;
            }
            ABI_NODE_CONVERSION_NAME
            | ABI_NODE_CTOR_DTOR_NAME
            | ABI_NODE_POINTER
            | ABI_NODE_LVALUE_REFERENCE
            | ABI_NODE_RVALUE_REFERENCE
            | ABI_NODE_PACK_EXPANSION
            | ABI_NODE_COMPLEX
            | ABI_NODE_QUALIFIED
            | ABI_NODE_VENDOR_QUALIFIED
            | ABI_NODE_DECLTYPE
            | ABI_NODE_LITERAL
            | ABI_NODE_EXPRESSION_ARGUMENT
            | ABI_NODE_ENTITY_ARGUMENT
            | ABI_NODE_SIZEOF_TYPE
            | ABI_NODE_ENTITY_REFERENCE => {
                walk_a = true;
            }
            ABI_NODE_ARRAY => {
                walk_a = true;
                walk_b = data.flags == ABI_ARRAY_BOUND_EXPRESSION.0;
            }
            ABI_NODE_MEMBER_POINTER | ABI_NODE_CAST | ABI_NODE_SUBOBJECT => {
                walk_a = true;
                walk_b = true;
            }
            ABI_NODE_ALLOCATION | ABI_NODE_FUNCTION_TYPE | ABI_NODE_FUNCTION_ENCODING => {
                walk_a = true;
                walk_b = true;
                walk_list = true;
            }
            ABI_NODE_TEMPLATE_ID
            | ABI_NODE_VENDOR_TYPE
            | ABI_NODE_TEMPLATE_PARAM_DECL
            | ABI_NODE_DECLARED_ARGUMENT
            | ABI_NODE_UNRESOLVED_NAME
            | ABI_NODE_VENDOR_EXPRESSION
            | ABI_NODE_SCOPED_MEMBER
            | ABI_NODE_UNRESOLVED_PREFIX
            | ABI_NODE_MEMBER_ACCESS
            | ABI_NODE_EXPRESSION_LIST => {
                walk_a = true;
                walk_list = true;
            }
            ABI_NODE_CLOSURE_NAME | ABI_NODE_ARGUMENT_PACK | ABI_NODE_OPERATION | ABI_NODE_CALL => {
                walk_list = true;
            }
            _ => {}
        }
        *a = if walk_a { data.a } else { ABI_NONE };
        *b = if walk_b { data.b } else { ABI_NONE };
        *c = if data.kind == ABI_NODE_FUNCTION_TYPE {
            data.c
        } else {
            ABI_NONE
        };
        *count = if walk_list { data.list_size } else { 0 };
    }
    fn holds_tags(&mut self, mut node: AbiNode) -> Result<bool, GraphError> {
        node = self.tag_node(node);
        if node == ABI_NONE {
            return Ok(false);
        }
        if self.tag_memo_.len() <= node as usize {
            crate::compat::cpp_try!(vector::resize(&mut self.tag_memo_, self.nodes_.len(), 0,));
        }
        if self.tag_memo_[node as usize] != 0 {
            return Ok(self.tag_memo_[node as usize] == 2);
        }
        let (mut a, mut b, mut c, mut count, mut own) = (ABI_NONE, ABI_NONE, ABI_NONE, 0, false);
        self.tag_components(node, &mut a, &mut b, &mut c, &mut count, &mut own);
        let items = self.nodes_[node as usize].list_begin as usize;
        let mut holds = own && self.nodes_[node as usize].list_size != 0;
        holds = holds
            || crate::compat::cpp_try!(self.holds_tags(a))
            || crate::compat::cpp_try!(self.holds_tags(b))
            || crate::compat::cpp_try!(self.holds_tags(c));
        let mut i = 0;
        while i < count && !holds {
            let item = self.lists_[items + i as usize];
            holds = crate::compat::cpp_try!(self.holds_tags(item));
            i += 1;
        }
        self.tag_memo_[node as usize] = if holds { 2 } else { 1 };
        Ok(holds)
    }
    fn walk_tags(
        &mut self,
        mut node: AbiNode,
        tags: &mut Vec<AbiNode>,
        mode: u32,
    ) -> Result<(), GraphError> {
        node = self.tag_node(node);
        let set = crate::compat::cpp_try!(self.tag_set(node, mode));
        if set == 1 {
            return Ok(());
        }
        if set >= 3 {
            let found = self.tag_sets_[(set - 3) as usize];
            crate::compat::cpp_try!(sequence::insert(
                tags,
                &self.tag_set_items_
                    [found.first as usize..found.first as usize + found.count as usize],
            ));
            return Ok(());
        }
        let written = mode == kWrittenTags;
        let marks = if written {
            &mut self.tag_written_marks_
        } else {
            &mut self.tag_marks_
        };
        if marks.len() <= node as usize {
            crate::compat::cpp_try!(vector::resize(marks, self.nodes_.len(), 0));
        }
        if marks[node as usize] == self.tag_epoch_
            || (written
                && (node as usize) < self.tag_marks_.len()
                && self.tag_marks_[node as usize] == self.tag_epoch_)
        {
            return Ok(());
        }
        // Reborrow after the disjoint mark-array observation above.
        (if written {
            &mut self.tag_written_marks_
        } else {
            &mut self.tag_marks_
        })[node as usize] = self.tag_epoch_;
        let (mut a, mut b, mut c, mut count, mut own) = (ABI_NONE, ABI_NONE, ABI_NONE, 0, false);
        self.tag_components(node, &mut a, &mut b, &mut c, &mut count, &mut own);
        let data = self.nodes_[node as usize];
        let items = data.list_begin as usize;
        if own && !(written && data.kind == ABI_NODE_NAME && data.flags & ABI_FLAG_HIDDEN_TAGS != 0)
        {
            crate::compat::cpp_try!(sequence::insert(tags, self.list(node)));
        }
        let below = if written || (mode == kScopedTags && data.kind == ABI_NODE_FUNCTION_SCOPE) {
            kWrittenTags
        } else {
            mode
        };
        crate::compat::cpp_try!(self.walk_tags(a, tags, below));
        crate::compat::cpp_try!(self.walk_tags(b, tags, below));
        crate::compat::cpp_try!(self.walk_tags(c, tags, below));
        for i in 0..count {
            let item = self.lists_[items + i as usize];
            crate::compat::cpp_try!(self.walk_tags(item, tags, below));
        }
        Ok(())
    }
    pub fn operator_name(&mut self, fixed_kind: AbiTerminalKind) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_OPERATOR_NAME);
        data.code = fixed_kind.0 as u16;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn ctor_dtor_name(
        &mut self,
        kind: AbiTerminalKind,
        inherited: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_CTOR_DTOR_NAME);
        data.code = kind.0 as u16;
        data.a = inherited;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn conversion_name(&mut self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(
            self.unary(ABI_NODE_CONVERSION_NAME, ty)
        ))
    }
    pub fn literal_operator_name(&mut self, suffix: AbiNode) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(
            self.unary(ABI_NODE_LITERAL_OPERATOR_NAME, suffix)
        ))
    }
    pub fn closure_name(
        &mut self,
        signature: &[AbiNode],
        number: u32,
        variadic: bool,
        explicit_parameters: u32,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_CLOSURE_NAME);
        data.a = number;
        data.flags = if variadic { ABI_FLAG_VARIADIC } else { 0 };
        data.c = explicit_parameters;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(signature))
        ))
    }
    pub fn unnamed_type_name(&mut self, number: u32) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(
            self.unary(ABI_NODE_UNNAMED_TYPE_NAME, number)
        ))
    }
    pub fn decomposition_name(&mut self, names: &[AbiNode]) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(self.intern_with(
            ABI_NODE_DECOMPOSITION_NAME,
            ABI_NONE,
            AbiItems::Caller(names)
        )))
    }
    pub fn template_id(
        &mut self,
        templ: AbiNode,
        args: AbiItems<'_>,
    ) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(self.intern_with(
            ABI_NODE_TEMPLATE_ID,
            templ,
            args
        )))
    }
    fn is_char(&self, ty: AbiNode) -> bool {
        self.nodes_[ty as usize].kind == ABI_NODE_BUILTIN
            && self.nodes_[ty as usize].code == ABI_BUILTIN_TYPE_CHAR.0 as u16
    }
    fn is_std_name(&self, name: AbiNode, spelling: &std::ffi::CStr) -> bool {
        let data = &self.nodes_[name as usize];
        if data.kind != ABI_NODE_NAME
            || data.flags != 0
            || data.c != 0
            || self.nodes_[data.a as usize].kind != ABI_NODE_STD
            || self.nodes_[data.b as usize].kind != ABI_NODE_STRING
        {
            return false;
        }
        let written = self.text(data.b);
        written.len() == spelling.to_bytes().len() && written == spelling.to_bytes()
    }
    fn is_char_argument_of(&self, ty: AbiNode, abbreviation: AbiStandardSubstitutionKind) -> bool {
        let data = &self.nodes_[ty as usize];
        if data.kind != ABI_NODE_TEMPLATE_ID
            || data.list_size != 1
            || !self.is_char(self.lists_[data.list_begin as usize])
        {
            return false;
        }
        let templ = &self.nodes_[data.a as usize];
        if abbreviation == ABI_STANDARD_SUBSTITUTION_NONE {
            return templ.list_size == 0 && self.is_std_name(data.a, c"char_traits");
        }
        templ.kind == ABI_NODE_STD_ABBREVIATION
            && templ.code == abbreviation.0 as u16
            && templ.list_size == 0
    }
    pub fn abbreviated_template_id(
        &mut self,
        templ: AbiNode,
        args: AbiItems<'_>,
    ) -> Result<AbiNode, GraphError> {
        let tagged = self.nodes_[templ as usize].kind == ABI_NODE_NAME
            && self.nodes_[templ as usize].list_size != 0;
        let items = self.items(args);
        let count = items.len();
        let char_traits = count >= 2
            && self.is_char(items[0])
            && self.is_char_argument_of(items[1], ABI_STANDARD_SUBSTITUTION_NONE);
        let mut kind = ABI_STANDARD_SUBSTITUTION_NONE;
        let mut whole = true;
        if self.is_std_name(templ, c"allocator") {
            kind = ABI_STANDARD_SUBSTITUTION_ALLOCATOR;
            whole = false;
        } else if self.is_std_name(templ, c"basic_string") {
            whole = count == 3
                && char_traits
                && self.is_char_argument_of(items[2], ABI_STANDARD_SUBSTITUTION_ALLOCATOR);
            kind = if whole {
                ABI_STANDARD_SUBSTITUTION_STRING
            } else {
                ABI_STANDARD_SUBSTITUTION_BASIC_STRING
            };
        } else if count == 2 && char_traits {
            kind = if self.is_std_name(templ, c"basic_istream") {
                ABI_STANDARD_SUBSTITUTION_ISTREAM
            } else if self.is_std_name(templ, c"basic_ostream") {
                ABI_STANDARD_SUBSTITUTION_OSTREAM
            } else if self.is_std_name(templ, c"basic_iostream") {
                ABI_STANDARD_SUBSTITUTION_IOSTREAM
            } else {
                ABI_STANDARD_SUBSTITUTION_NONE
            };
        }
        if kind == ABI_STANDARD_SUBSTITUTION_NONE {
            return self.template_id(templ, args);
        }
        // The arguments stay valid while the abbreviation is interned (they
        // may be another node's list, which the C++ copies before interning
        // can move it).
        let mut copied = Vec::new();
        let args = if !whole && count != 0 && matches!(args, AbiItems::ListOf(_)) {
            crate::compat::cpp_try!(sequence::assign(&mut copied, self.items(args)));
            AbiItems::Caller(&copied)
        } else {
            args
        };
        let mut abbreviation = crate::compat::cpp_try!(self.std_abbreviation(kind));
        if tagged {
            abbreviation =
                crate::compat::cpp_try!(self.with_tags(abbreviation, AbiItems::ListOf(templ)));
        }
        if whole {
            Ok(abbreviation)
        } else {
            self.template_id(abbreviation, args)
        }
    }
    pub fn std_abbreviation(
        &mut self,
        kind: AbiStandardSubstitutionKind,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_STD_ABBREVIATION);
        data.code = kind.0 as u16;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn builtin(&mut self, kind: AbiBuiltinTypeKind) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_BUILTIN);
        data.code = kind.0 as u16;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn vendor_type(
        &mut self,
        source_name: AbiNode,
        args: &[AbiNode],
    ) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(self.intern_with(
            ABI_NODE_VENDOR_TYPE,
            source_name,
            AbiItems::Caller(args)
        )))
    }
    pub fn qualified(&mut self, mut ty: AbiNode, mut cv: u32) -> Result<AbiNode, GraphError> {
        if cv == 0 {
            return Ok(ty);
        }
        if self.nodes_[ty as usize].kind == ABI_NODE_FUNCTION_TYPE {
            let mut data = self.nodes_[ty as usize];
            data.code = (data.code as u32 | cv) as u16;
            return self.intern(&data, AbiItems::ListOf(ty));
        }
        if self.nodes_[ty as usize].kind == ABI_NODE_QUALIFIED {
            cv |= self.nodes_[ty as usize].code as u32;
            ty = self.nodes_[ty as usize].a;
        }
        let mut data = make_data(ABI_NODE_QUALIFIED);
        data.a = ty;
        data.code = cv as u16;
        self.intern(&data, AbiItems::Caller(&[]))
    }
    pub fn vendor_qualified(
        &mut self,
        ty: AbiNode,
        qualifier: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_VENDOR_QUALIFIED);
        data.a = ty;
        data.b = qualifier;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn array(
        &mut self,
        element: AbiNode,
        bound_kind: AbiArrayBound,
        bound_value: i64,
        bound_expression: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_ARRAY);
        data.a = element;
        data.flags = bound_kind.0;
        if bound_kind == ABI_ARRAY_BOUND_VALUE || bound_kind == ABI_ARRAY_BOUND_VECTOR {
            let bits = bound_value as u64;
            data.b = bits as u32;
            data.c = (bits >> 32) as u32;
        } else if bound_kind == ABI_ARRAY_BOUND_EXPRESSION {
            data.b = bound_expression;
        }
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn function_type(
        &mut self,
        result: AbiNode,
        params: &[AbiNode],
        variadic: bool,
        qualifiers: u32,
        nonthrowing: bool,
        exception: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_FUNCTION_TYPE);
        data.a = result;
        data.flags = if variadic { ABI_FLAG_VARIADIC } else { 0 };
        data.code = qualifiers as u16;
        data.c = exception;
        if nonthrowing {
            data.flags |= ABI_FLAG_NONTHROWING;
        }
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(params))
        ))
    }
    pub fn member_pointer(
        &mut self,
        class_type: AbiNode,
        mut member_type: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        if self.nodes_[member_type as usize].kind == ABI_NODE_FUNCTION_TYPE
            && self.nodes_[member_type as usize].b != class_type
        {
            let mut method = self.nodes_[member_type as usize];
            method.b = class_type;
            member_type =
                crate::compat::cpp_try!(self.intern(&method, AbiItems::ListOf(member_type)));
        }
        let mut data = make_data(ABI_NODE_MEMBER_POINTER);
        data.a = class_type;
        data.b = member_type;
        self.intern(&data, AbiItems::Caller(&[]))
    }
    pub fn template_param(
        &mut self,
        index: u32,
        substitutable: bool,
        level: u32,
        kind: u32,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_TEMPLATE_PARAM);
        data.a = index;
        data.b = level;
        data.c = kind;
        data.flags = if substitutable {
            ABI_FLAG_SUBSTITUTABLE
        } else {
            0
        };
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn decltype_of(
        &mut self,
        expression: AbiNode,
        id_expression: bool,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_DECLTYPE);
        data.a = expression;
        data.flags = if id_expression {
            ABI_FLAG_ID_EXPRESSION
        } else {
            0
        };
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn literal(
        &mut self,
        ty: AbiNode,
        value: i64,
        unsigned_value: bool,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_LITERAL);
        let bits = value as u64;
        data.flags = if unsigned_value {
            ABI_FLAG_UNSIGNED_VALUE
        } else {
            0
        };
        data.a = ty;
        data.b = bits as u32;
        data.c = (bits >> 32) as u32;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn nullptr_literal(&mut self) -> Result<AbiNode, GraphError> {
        let ty = crate::compat::cpp_try!(self.builtin(ABI_BUILTIN_TYPE_NULLPTR));
        Ok(crate::compat::cpp_try!(self.type_literal(ty)))
    }
    pub fn type_literal(&mut self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_LITERAL);
        data.a = ty;
        data.flags = ABI_FLAG_NO_VALUE;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn template_param_decl(
        &mut self,
        kind: AbiTemplateParamDeclKind,
        pack: bool,
        ty: AbiNode,
        head: &[AbiNode],
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_TEMPLATE_PARAM_DECL);
        data.code = kind.0;
        data.flags = if pack { ABI_FLAG_PACK } else { 0 };
        data.a = ty;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(head))
        ))
    }
    pub fn declared_argument(
        &mut self,
        declarations: &[AbiNode],
        argument: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_DECLARED_ARGUMENT);
        data.a = argument;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(declarations))
        ))
    }
    pub fn typed_argument(
        &mut self,
        parameter_type: AbiNode,
        argument: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        let declaration = crate::compat::cpp_try!(self.template_param_decl(
            ABI_PARAM_DECL_NON_TYPE,
            false,
            parameter_type,
            &[],
        ));
        self.declared_argument(std::slice::from_ref(&declaration), argument)
    }
    pub fn expression_argument(&mut self, expression: AbiNode) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(
            self.unary(ABI_NODE_EXPRESSION_ARGUMENT, expression)
        ))
    }
    pub fn argument_pack(&mut self, args: &[AbiNode]) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(self.intern(
            &make_data(ABI_NODE_ARGUMENT_PACK),
            AbiItems::Caller(args)
        )))
    }
    pub fn entity_argument(
        &mut self,
        entity: AbiNode,
        address_of: bool,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_ENTITY_ARGUMENT);
        data.a = entity;
        data.flags = if address_of { ABI_FLAG_ADDRESS_OF } else { 0 };
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn function_param(&mut self, index: u32, level: u32) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_FUNCTION_PARAM);
        data.a = index;
        data.b = level;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn this_param(&mut self) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_FUNCTION_PARAM);
        data.flags = ABI_FLAG_THIS;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn operation(
        &mut self,
        code: u16,
        operands: &[AbiNode],
        prefix: bool,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_OPERATION);
        data.code = code;
        data.flags = if prefix { ABI_FLAG_PREFIX } else { 0 };
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(operands))
        ))
    }
    pub fn call(
        &mut self,
        callee_and_args: &[AbiNode],
        parenthesized: bool,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_CALL);
        data.flags = if parenthesized {
            ABI_FLAG_PARENTHESIZED
        } else {
            0
        };
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(callee_and_args))
        ))
    }
    pub fn cast(
        &mut self,
        code: u16,
        ty: AbiNode,
        operand: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_CAST);
        data.code = code;
        data.a = ty;
        data.b = operand;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn unresolved_name(
        &mut self,
        source_name: AbiNode,
        args: &[AbiNode],
    ) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(self.intern_with(
            ABI_NODE_UNRESOLVED_NAME,
            source_name,
            AbiItems::Caller(args)
        )))
    }
    pub fn vendor_expression(
        &mut self,
        source_name: AbiNode,
        args: &[AbiNode],
    ) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(self.intern_with(
            ABI_NODE_VENDOR_EXPRESSION,
            source_name,
            AbiItems::Caller(args)
        )))
    }
    pub fn sizeof_type(&mut self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(
            self.unary(ABI_NODE_SIZEOF_TYPE, ty)
        ))
    }
    pub fn type_operation(&mut self, code: u16, ty: AbiNode) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_SIZEOF_TYPE);
        data.code = if code == abi_pack_operation_code(b's' as i8, b't' as i8) {
            0
        } else {
            code
        };
        data.a = ty;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn scoped_member(
        &mut self,
        qualifier_type: AbiNode,
        member: AbiNode,
        close_qualifier: bool,
        args: &[AbiNode],
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_SCOPED_MEMBER);
        data.a = qualifier_type;
        data.b = member;
        data.flags = if close_qualifier {
            ABI_FLAG_CLOSE_QUALIFIER
        } else {
            0
        };
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(args))
        ))
    }
    pub fn unresolved_prefix(
        &mut self,
        unresolved_type: AbiNode,
        levels: &[AbiNode],
        global: bool,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_UNRESOLVED_PREFIX);
        data.a = unresolved_type;
        data.flags = if global { ABI_FLAG_GLOBAL } else { 0 };
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(levels))
        ))
    }
    pub fn member_access(
        &mut self,
        code: u16,
        object: AbiNode,
        member: AbiNode,
        args: &[AbiNode],
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_MEMBER_ACCESS);
        data.code = code;
        data.a = object;
        data.b = member;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(args))
        ))
    }
    pub fn entity_reference(&mut self, entity: AbiNode) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(
            self.unary(ABI_NODE_ENTITY_REFERENCE, entity)
        ))
    }
    pub fn subobject(
        &mut self,
        referent: AbiNode,
        root: AbiNode,
        offset: i64,
        one_past: bool,
        variants: &[u32],
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_SUBOBJECT);
        data.a = referent;
        data.b = root;
        data.c = if offset != 0 {
            let ty = crate::compat::cpp_try!(self.builtin(ABI_BUILTIN_TYPE_LONG_LONG));
            crate::compat::cpp_try!(self.literal(ty, offset, false))
        } else {
            ABI_NONE
        };
        data.flags = if one_past { ABI_FLAG_ONE_PAST } else { 0 };
        self.intern(&data, AbiItems::Caller(variants))
    }
    pub fn expression_list(
        &mut self,
        code: u16,
        ty: AbiNode,
        expressions: &[AbiNode],
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_EXPRESSION_LIST);
        data.code = code;
        data.a = ty;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(expressions))
        ))
    }
    pub fn allocation(
        &mut self,
        code: u16,
        global: bool,
        ty: AbiNode,
        operands: &[AbiNode],
        initializer: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_ALLOCATION);
        data.code = code;
        data.flags = if global { ABI_FLAG_GLOBAL } else { 0 };
        data.a = ty;
        data.b = initializer;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(operands))
        ))
    }
    pub fn floating_literal(&mut self, ty: AbiNode, bits: u64) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_LITERAL);
        data.a = ty;
        data.b = bits as u32;
        data.c = (bits >> 32) as u32;
        data.flags = ABI_FLAG_FLOATING;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(&[]))
        ))
    }
    pub fn function_encoding(
        &mut self,
        name: AbiNode,
        result: AbiNode,
        params: &[AbiNode],
        variadic: bool,
        qualifiers: u32,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(ABI_NODE_FUNCTION_ENCODING);
        data.a = name;
        data.b = result;
        data.flags = if variadic { ABI_FLAG_VARIADIC } else { 0 };
        data.code = qualifiers as u16;
        Ok(crate::compat::cpp_try!(
            self.intern(&data, AbiItems::Caller(params))
        ))
    }
    pub fn external_symbol(&mut self, mangled_name: AbiNode) -> Result<AbiNode, GraphError> {
        Ok(crate::compat::cpp_try!(
            self.unary(ABI_NODE_EXTERNAL_SYMBOL, mangled_name)
        ))
    }
    pub(super) fn intern_with(
        &mut self,
        kind: AbiNodeKind,
        a: AbiNode,
        items: AbiItems<'_>,
    ) -> Result<AbiNode, GraphError> {
        let mut data = make_data(kind);
        data.a = a;
        Ok(crate::compat::cpp_try!(self.intern(&data, items)))
    }
}
// C++ destroys members in reverse declaration order; retained arena is last.
impl Drop for AbiGraph {
    fn drop(&mut self) {
        // Scalars/Mark have no cleanup. Empty replacement owners have no allocation.
        self.underived_.swap(&mut FlatMap::new());
        drop(std::mem::take(&mut self.tag_scratch_));
        drop(std::mem::take(&mut self.tag_set_items_));
        drop(std::mem::take(&mut self.tag_sets_));
        for memo in self.tag_set_memo_.iter_mut().rev() {
            drop(std::mem::take(memo));
        }
        drop(std::mem::take(&mut self.tag_written_marks_));
        drop(std::mem::take(&mut self.tag_marks_));
        drop(std::mem::take(&mut self.tag_memo_));
        drop(std::mem::take(&mut self.scratch_));
        drop(std::mem::take(&mut self.index_));
        self.texts_.release_records();
        drop(std::mem::take(&mut self.lists_));
        drop(std::mem::take(&mut self.hashes_));
        drop(std::mem::take(&mut self.nodes_));
    }
}
