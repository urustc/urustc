//! Translation of dev/src/preprocess/macro/hide_sets.cpp.

use super::hide_sets_h::{HideSets, IndexNode, Node};
use super::identifier_table_h::Identifier;
use crate::compat::{BadAlloc, vector};
use std::cell::RefCell;
use std::marker::PhantomData;
use std::ptr;

const kInitialSlots: u32 = 256;

impl<'a> HideSets<'a> {
    pub fn new() -> Result<Self, BadAlloc> {
        let mut nodes = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut nodes,
            1,
            Node {
                parent: 0,
                depth: 0,
                jump: 0,
                name: None,
                summary: 0,
            },
        ));
        let mut slots = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut slots, kInitialSlots as usize, 0));
        let mut index_nodes = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut index_nodes,
            1,
            IndexNode { child: [0, 0] },
        ));
        Ok(Self {
            nodes_: nodes,
            slots_: slots,
            merged_set_: 0,
            merged_other_: 0,
            merged_result_: 0,
            merge_names_: Vec::new(),
            index_roots_: RefCell::new(Vec::new()),
            index_nodes_: RefCell::new(index_nodes),
            index_path_: RefCell::new(Vec::new()),
            names_: PhantomData,
        })
    }

    /// set belongs to this table.
    pub fn add(&mut self, set: u32, name: &'a Identifier) -> Result<u32, BadAlloc> {
        let mask = (self.slots_.len() as u32).wrapping_sub(1);
        let mut index = Self::SlotHash(set, name.hash()) & mask;
        while self.slots_[index as usize] != 0 {
            let node = &self.nodes_[self.slots_[index as usize] as usize];
            if node.parent == set && node.name.is_some_and(|node| ptr::eq(node, name)) {
                return Ok(self.slots_[index as usize]);
            }
            index = index.wrapping_add(1) & mask;
        }

        let parent = self.nodes_[set as usize];
        let parent_jump = self.nodes_[parent.jump as usize];
        let jump = if set != 0
            && parent.depth.wrapping_sub(parent_jump.depth)
                == parent_jump
                    .depth
                    .wrapping_sub(self.nodes_[parent_jump.jump as usize].depth)
        {
            parent_jump.jump
        } else {
            set
        };
        let id = self.nodes_.len() as u32;
        let summary = parent.summary | Self::SummaryBit(name.hash());
        crate::compat::cpp_try!(vector::push(
            &mut self.nodes_,
            Node {
                parent: set,
                depth: parent.depth.wrapping_add(1),
                jump,
                name: Some(name),
                summary,
            },
        ));
        if 2 * self.nodes_.len() > self.slots_.len() {
            crate::compat::cpp_try!(self.grow());
            return Ok(id);
        }
        self.slots_[index as usize] = id;
        Ok(id)
    }

    pub(super) fn merge_slow(&mut self, mut set: u32, mut other: u32) -> Result<u32, BadAlloc> {
        if set == self.merged_set_ && other == self.merged_other_ {
            return Ok(self.merged_result_);
        }
        self.merged_set_ = set;
        self.merged_other_ = other;
        let shared = self.common_ancestor(set, other);
        if shared == set {
            self.merged_result_ = other;
            return Ok(other);
        }
        self.merge_names_.clear();
        while other != shared {
            crate::compat::cpp_try!(vector::push(
                &mut self.merge_names_,
                self.nodes_[other as usize].name,
            ));
            other = self.nodes_[other as usize].parent;
        }
        // Copy each pointer separately, releasing the scratch-vector borrow
        // before add mutates the table, as with the independent C++ members.
        // The names belong to nodes other than node 0, which all have one.
        for i in (0..self.merge_names_.len()).rev() {
            let name = self.merge_names_[i].expect("a merged hide-set node has a name");
            if !crate::compat::cpp_try!(self.contains(set, name)) {
                set = crate::compat::cpp_try!(self.add(set, name));
            }
        }
        self.merged_result_ = set;
        Ok(set)
    }

    pub(super) fn ancestor_at(&self, mut set: u32, depth: u32) -> u32 {
        while self.nodes_[set as usize].depth > depth {
            set = if self.nodes_[self.nodes_[set as usize].jump as usize].depth >= depth {
                self.nodes_[set as usize].jump
            } else {
                self.nodes_[set as usize].parent
            };
        }
        set
    }

    pub(super) fn common_ancestor(&self, mut a: u32, mut b: u32) -> u32 {
        if self.nodes_[a as usize].depth > self.nodes_[b as usize].depth {
            a = self.ancestor_at(a, self.nodes_[b as usize].depth);
        } else {
            b = self.ancestor_at(b, self.nodes_[a as usize].depth);
        }
        while a != b {
            if self.nodes_[a as usize].jump != self.nodes_[b as usize].jump {
                a = self.nodes_[a as usize].jump;
                b = self.nodes_[b as usize].jump;
            } else {
                a = self.nodes_[a as usize].parent;
                b = self.nodes_[b as usize].parent;
            }
        }
        a
    }

    pub(super) fn indexed_contains(
        &self,
        set: u32,
        name: &'a Identifier,
    ) -> Result<bool, BadAlloc> {
        let mut reference = crate::compat::cpp_try!(self.index_of(set));
        let mut level = 0u32;
        while reference != 0 && (reference & Self::kIndexLeaf) == 0 {
            let bit = (name.id() >> level) & 1;
            reference = self.index_nodes_.borrow()[reference as usize].child[bit as usize];
            level = level.wrapping_add(1);
        }
        Ok(reference == (Self::kIndexLeaf | name.id()))
    }

    pub(super) fn index_of(&self, set: u32) -> Result<u32, BadAlloc> {
        if self.index_roots_.borrow().len() < self.nodes_.len() {
            crate::compat::cpp_try!(vector::resize(
                &mut self.index_roots_.borrow_mut(),
                self.nodes_.len(),
                0,
            ));
        }
        self.index_path_.borrow_mut().clear();
        let mut base = set;
        while base != 0 && self.index_roots_.borrow()[base as usize] == 0 {
            crate::compat::cpp_try!(vector::push(&mut self.index_path_.borrow_mut(), base,));
            base = self.nodes_[base as usize].parent;
        }
        let mut root = self.index_roots_.borrow()[base as usize];
        for i in (0..self.index_path_.borrow().len()).rev() {
            let node = self.index_path_.borrow()[i];
            // node is on the path from set to a base other than node 0.
            let id = self.nodes_[node as usize]
                .name
                .expect("an indexed hide-set node has a name")
                .id();
            root = crate::compat::cpp_try!(self.index_insert(root, id, 0));
            self.index_roots_.borrow_mut()[node as usize] = root;
        }
        Ok(root)
    }

    pub(super) fn index_insert(
        &self,
        reference: u32,
        id: u32,
        level: u32,
    ) -> Result<u32, BadAlloc> {
        if reference == 0 {
            return Ok(Self::kIndexLeaf | id);
        }
        let mut node;
        if (reference & Self::kIndexLeaf) != 0 {
            if reference == (Self::kIndexLeaf | id) {
                return Ok(reference);
            }
            node = IndexNode { child: [0, 0] };
            node.child[(((reference & !Self::kIndexLeaf) >> level) & 1) as usize] = reference;
        } else {
            node = self.index_nodes_.borrow()[reference as usize];
        }
        let bit = (id >> level) & 1;
        node.child[bit as usize] = crate::compat::cpp_try!(self.index_insert(
            node.child[bit as usize],
            id,
            level.wrapping_add(1),
        ));
        crate::compat::cpp_try!(vector::push(&mut self.index_nodes_.borrow_mut(), node));
        Ok((self.index_nodes_.borrow().len() - 1) as u32)
    }

    pub(super) fn grow(&mut self) -> Result<(), BadAlloc> {
        let count = self.slots_.len() * 2;
        crate::compat::cpp_try!(vector::assign(&mut self.slots_, count, 0));
        let mask = (self.slots_.len() as u32).wrapping_sub(1);
        let mut id = 1u32;
        while (id as usize) < self.nodes_.len() {
            // id is at least 1, so add stored the node's name.
            let mut index = Self::SlotHash(
                self.nodes_[id as usize].parent,
                self.nodes_[id as usize]
                    .name
                    .expect("a hide-set node past the root has a name")
                    .hash(),
            ) & mask;
            while self.slots_[index as usize] != 0 {
                index = index.wrapping_add(1) & mask;
            }
            self.slots_[index as usize] = id;
            id = id.wrapping_add(1);
        }
        Ok(())
    }
}
