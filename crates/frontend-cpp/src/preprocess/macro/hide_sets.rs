//! Translation of dev/src/preprocess/macro/hide_sets.h.

use super::identifier_table_h::Identifier;
use crate::compat::BadAlloc;
use std::cell::RefCell;
use std::marker::PhantomData;

// Node 0 alone has no name; every other node's name is the &'a Identifier
// passed to add. The option has the C++ pointer's size and null encoding.
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Node<'a> {
    pub(super) parent: u32,
    pub(super) depth: u32,
    pub(super) jump: u32,
    pub(super) name: Option<&'a Identifier>,
    pub(super) summary: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct IndexNode {
    pub(super) child: [u32; 2],
}

pub struct HideSets<'a> {
    // Rust drops fields forward; retain C++ reverse member destruction order.
    // The three mutable C++ cache vectors need interior mutability for const
    // membership queries. Each short borrow ends before recursive insertion.
    pub(super) index_path_: RefCell<Vec<u32>>,
    pub(super) index_nodes_: RefCell<Vec<IndexNode>>,
    pub(super) index_roots_: RefCell<Vec<u32>>,
    pub(super) merge_names_: Vec<Option<&'a Identifier>>,
    pub(super) merged_result_: u32,
    pub(super) merged_other_: u32,
    pub(super) merged_set_: u32,
    pub(super) slots_: Vec<u32>,
    pub(super) nodes_: Vec<Node<'a>>,
    pub(super) names_: PhantomData<&'a Identifier>,
}

impl<'a> HideSets<'a> {
    pub(super) const kWalkLimit: u32 = 32;
    pub(super) const kIndexLeaf: u32 = 0x80000000;

    /// Both set ids must refer to nodes in this table.
    pub fn merge(&mut self, set: u32, other: u32) -> Result<u32, BadAlloc> {
        if other == 0 || other == set {
            return Ok(set);
        }
        Ok(if set == 0 {
            other
        } else {
            self.merge_slow(set, other)?
        })
    }

    pub fn without_last(&self, set: u32) -> u32 {
        self.nodes_[set as usize].parent
    }

    pub fn last(&self, set: u32) -> *const Identifier {
        self.nodes_[set as usize]
            .name
            .map_or(std::ptr::null(), std::ptr::from_ref)
    }

    /// set belongs to this table.
    pub fn contains(&self, mut set: u32, name: &'a Identifier) -> Result<bool, BadAlloc> {
        let bit = Self::SummaryBit(name.hash());
        let mut steps = 0u32;
        while set != 0 && (self.nodes_[set as usize].summary & bit) != 0 {
            if self.nodes_[set as usize]
                .name
                .is_some_and(|node| std::ptr::eq(node, name))
            {
                return Ok(true);
            }
            if steps == Self::kWalkLimit {
                return self.indexed_contains(set, name);
            }
            set = self.nodes_[set as usize].parent;
            steps = steps.wrapping_add(1);
        }
        Ok(false)
    }

    pub fn size(&self) -> u32 {
        (self.nodes_.len() - 1) as u32
    }

    // These take the name's hash, which each caller reads from the live
    // immutable name record its own contract supplies.
    pub(super) fn SummaryBit(hash: u32) -> u64 {
        1u64 << (hash & 63)
    }

    pub(super) fn SlotHash(set: u32, hash: u32) -> u32 {
        set.wrapping_mul(0x9E3779B1) ^ hash
    }
}
