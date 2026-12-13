//! Translation of dev/src/sema/constant_memo.h.
//! One evaluation owns the call table and its separate argument arena.
#![forbid(unsafe_code)]

#[path = "constant_memo/caching.rs"]
pub mod constant_memo_cpp;

use super::constant_values_h::ConstValueDraft;
use super::function_records_h::FunctionEntity;
use super::pointer_map_h::PointerMap;
use crate::call_storage::MemoCallStorage;
use crate::compat::CppDefault;
use std::mem::MaybeUninit;

/// The C++ ConstantCallKey is the memo's own key: the function's address
/// (an identity only) and the argument words, formed inside `ArenaSliceMap`.
pub type ConstantCallTag = *const FunctionEntity;

#[derive(Default)]
pub struct ConstantCallHash;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantCallResult<'a> {
    pub value: ConstValueDraft<'a>,
    pub steps: u64,
    pub depth: usize,
}
impl CppDefault for ConstantCallResult<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

pub struct ConstantMemo<'a> {
    // Rust drops in field order, which is the reverse of the C++ order here.
    // FlatMap destruction frees nodes without reading their argument words.
    pub(super) purity_: PointerMap,
    calls: MemoCallStorage<'a>,
    argument_words_: u32,
}
impl<'a> ConstantMemo<'a> {
    #[inline(always)]
    pub(super) fn cached_call(
        &mut self,
        function: &FunctionEntity,
        arguments: &[u64],
    ) -> Option<ConstantCallResult<'a>> {
        self.calls.get_words(function, arguments)
    }

    // Implicit C++ default construction, in declaration order.
    pub fn new() -> Self {
        Self {
            calls: MemoCallStorage::new(),
            argument_words_: 0,
            purity_: PointerMap::new(),
        }
    }
}
impl Default for ConstantMemo<'_> {
    fn default() -> Self {
        Self::new()
    }
}
