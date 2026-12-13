use crate::compat::BadAlloc;
use crate::*;

/// Constant call keys refer only to words in this cache's own arena, and
/// the map keeps them to itself.
pub(crate) struct MemoCallStorage<'a> {
    storage: urc_memory::arena_h::ArenaSliceMap<
        constant_memo_h::ConstantCallTag,
        u64,
        constant_memo_h::ConstantCallResult<'a>,
        constant_memo_h::ConstantCallHash,
    >,
}

impl<'a> MemoCallStorage<'a> {
    pub(crate) fn new() -> Self {
        Self {
            storage: urc_memory::arena_h::ArenaSliceMap::new(),
        }
    }

    #[inline(always)]
    pub(crate) fn size(&self) -> usize {
        self.storage.size()
    }

    #[inline(always)]
    pub(crate) fn get_words(
        &mut self,
        function: &function_records_h::FunctionEntity,
        arguments: &[u64],
    ) -> Option<constant_memo_h::ConstantCallResult<'a>> {
        self.storage.get(std::ptr::from_ref(function), arguments)
    }

    pub(crate) fn insert_words(
        &mut self,
        function: &function_records_h::FunctionEntity,
        arguments: &[u64],
        result: &constant_memo_h::ConstantCallResult<'a>,
    ) -> Result<(), BadAlloc> {
        self.storage
            .insert(std::ptr::from_ref(function), arguments, result)
    }
}
