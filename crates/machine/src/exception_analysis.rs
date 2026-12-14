use super::flat_map_h::{FlatMap, FlatMapHash};
use super::lowir_instruction_h::kNoId;
use super::lowir_program_h::{FunctionBody, Program};
use crate::compat::byte_string::StringError;
use crate::compat::{BadAlloc, RuntimeError};
#[derive(Debug, Clone)]
pub struct ExceptionError(pub RuntimeError);
impl ExceptionError {
    pub fn from_string(message: &[u8]) -> Result<Self, BadAlloc> {
        Ok(Self(RuntimeError::new(message)?))
    }
}
#[derive(Debug)]
pub enum Error {
    Allocation(BadAlloc),
    Exception(ExceptionError),
    String(StringError),
}
impl From<BadAlloc> for Error {
    fn from(e: BadAlloc) -> Self {
        Self::Allocation(e)
    }
}
impl From<ExceptionError> for Error {
    fn from(e: ExceptionError) -> Self {
        Self::Exception(e)
    }
}
impl From<StringError> for Error {
    fn from(e: StringError) -> Self {
        match e {
            StringError::Allocation(e) => Self::Allocation(e),
            e => Self::String(e),
        }
    }
}
#[derive(Clone, Copy)]
pub struct ExceptionGraph<'a> {
    pub layout_of: &'a Vec<u32>,
    pub succ_first: &'a Vec<u32>,
    pub succs: &'a Vec<u32>,
    pub preds_first: &'a Vec<u32>,
    pub preds: &'a Vec<u32>,
    pub handler_first: &'a Vec<u32>,
    pub handlers: &'a Vec<u32>,
}
// Borrow the spelling owner only for the current demand. In particular the
// later coroutine query does not need to borrow the original function body.
pub(super) struct ExceptionDiagnostic<'a> {
    pub program: &'a Program,
    pub symbol: u32,
}

// Analysis does not retain its input loans, so the caller can edit the body
// afterward and supply the live program again only for a later diagnostic.
pub(super) struct ExceptionDemand<'a> {
    pub body: &'a FunctionBody,
    pub graph: ExceptionGraph<'a>,
    pub diagnostic: ExceptionDiagnostic<'a>,
}
#[derive(Clone, Copy, Default)]
pub struct ExceptionBlock {
    pub id: u32,
    pub reachable: bool,
    pub handler: bool,
}
// C++ nested names live in this owning module. Producers initialize each field.
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct EhNode {
    pub parent: u32,
    pub landing: u32,
    pub depth: u32,
    pub cleanup: bool,
    pub active: bool,
    pub inside: bool,
    pub tail_lo: u8,
    pub tail_hi: u8,
    pub tail_top: u8,
    pub protect: u32,
    pub chain: u32,
    pub chain_count: u32,
}
#[derive(Default)]
pub struct ExceptionWordHash;
impl ExceptionWordHash {
    pub fn hash_u64(&self, key: u64) -> usize {
        key as usize
    }
    pub fn hash_u32(&self, key: u32) -> usize {
        key as usize
    }
}
impl FlatMapHash<u64> for ExceptionWordHash {
    fn hash(&self, key: &u64) -> u64 {
        self.hash_u64(*key) as u64
    }
}
impl FlatMapHash<u32> for ExceptionWordHash {
    fn hash(&self, key: &u32) -> u64 {
        self.hash_u32(*key) as u64
    }
}

pub struct ExceptionAnalysis {
    pub(super) blocks_: Vec<ExceptionBlock>,
    pub(super) eh_walks_: u64,
    pub(super) eh_states_: u64,
    pub eh_sites_: Vec<u32>,
    pub eh_landing_index_: Vec<u32>,
    pub(super) eh_context_: Vec<u32>,
    pub eh_translate_: Vec<u8>,
    pub(super) eh_resumed_: Vec<u8>,
    pub(super) eh_live_: Vec<u8>,
    pub(super) eh_raw_: bool,
    // The borrowed inputs and diagnostic context no longer reside here.
    // Preserve the original sizes of the heap-allocated and embedded layouts.
    _program_layout: usize,
    _symbol_layout: u32,
    _demand_layout: [usize; 8],
    _tables_layout: usize,
    pub(super) rematch_resumes_: bool,
    pub(super) block_insts_: Vec<u32>,
    pub(super) eh_nodes_: Vec<EhNode>,
    pub(super) eh_node_index_: FlatMap<u64, u32, ExceptionWordHash>,
    pub(super) eh_in_: Vec<u32>,
    pub(super) eh_mask_in_: Vec<u64>,
    pub(super) eh_landing_node_: Vec<u32>,
    pub(super) eh_chained_: Vec<u8>,
    pub(super) eh_mid_clauses_: bool,
    pub(super) eh_identity_: bool,
    pub(super) eh_type_index_: FlatMap<u32, u32, ExceptionWordHash>,
    pub(super) eh_filter_values_: Vec<(u32, i32)>,
    pub(super) eh_chains_: Vec<i32>,
    pub(super) eh_work_: Vec<u8>,
    pub(super) eh_seen_: Vec<u32>,
    pub(super) eh_stamps_: Vec<u32>,
    pub(super) eh_work_list_: Vec<u32>,
    pub(super) eh_rank_: Vec<u64>,
    pub(super) eh_heap_: Vec<u64>,
    pub(super) eh_listed_: Vec<u8>,
    pub(super) eh_dfs_next_: Vec<u32>,
    pub(super) eh_pending_: Vec<u32>,
    pub(super) eh_own_: Vec<i32>,
    pub(super) eh_stamp_: u32,
}
impl Default for ExceptionAnalysis {
    fn default() -> Self {
        Self {
            blocks_: Vec::new(),
            eh_walks_: 0,
            eh_states_: 0,
            eh_sites_: Vec::new(),
            eh_landing_index_: Vec::new(),
            eh_context_: Vec::new(),
            eh_translate_: Vec::new(),
            eh_resumed_: Vec::new(),
            eh_live_: Vec::new(),
            eh_raw_: false,
            _program_layout: 0,
            _symbol_layout: kNoId,
            _demand_layout: [0; 8],
            _tables_layout: 0,
            rematch_resumes_: false,
            block_insts_: Vec::new(),
            eh_nodes_: Vec::new(),
            eh_node_index_: FlatMap::new(),
            eh_in_: Vec::new(),
            eh_mask_in_: Vec::new(),
            eh_landing_node_: Vec::new(),
            eh_chained_: Vec::new(),
            eh_mid_clauses_: false,
            eh_identity_: false,
            eh_type_index_: FlatMap::new(),
            eh_filter_values_: Vec::new(),
            eh_chains_: Vec::new(),
            eh_work_: Vec::new(),
            eh_seen_: Vec::new(),
            eh_stamps_: Vec::new(),
            eh_work_list_: Vec::new(),
            eh_rank_: Vec::new(),
            eh_heap_: Vec::new(),
            eh_listed_: Vec::new(),
            eh_dfs_next_: Vec::new(),
            eh_pending_: Vec::new(),
            eh_own_: Vec::new(),
            eh_stamp_: 0,
        }
    }
}
impl ExceptionAnalysis {
    pub const kResumeTerminal: u32 = kNoId;
}
impl Drop for ExceptionAnalysis {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.eh_own_));
        drop(std::mem::take(&mut self.eh_pending_));
        drop(std::mem::take(&mut self.eh_dfs_next_));
        drop(std::mem::take(&mut self.eh_listed_));
        drop(std::mem::take(&mut self.eh_heap_));
        drop(std::mem::take(&mut self.eh_rank_));
        drop(std::mem::take(&mut self.eh_work_list_));
        drop(std::mem::take(&mut self.eh_stamps_));
        drop(std::mem::take(&mut self.eh_seen_));
        drop(std::mem::take(&mut self.eh_work_));
        drop(std::mem::take(&mut self.eh_chains_));
        drop(std::mem::take(&mut self.eh_filter_values_));
        drop(std::mem::replace(&mut self.eh_type_index_, FlatMap::new()));
        drop(std::mem::take(&mut self.eh_chained_));
        drop(std::mem::take(&mut self.eh_landing_node_));
        drop(std::mem::take(&mut self.eh_mask_in_));
        drop(std::mem::take(&mut self.eh_in_));
        drop(std::mem::replace(&mut self.eh_node_index_, FlatMap::new()));
        drop(std::mem::take(&mut self.eh_nodes_));
        drop(std::mem::take(&mut self.block_insts_));
        drop(std::mem::take(&mut self.eh_live_));
        drop(std::mem::take(&mut self.eh_resumed_));
        drop(std::mem::take(&mut self.eh_translate_));
        drop(std::mem::take(&mut self.eh_context_));
        drop(std::mem::take(&mut self.eh_landing_index_));
        drop(std::mem::take(&mut self.eh_sites_));
        drop(std::mem::take(&mut self.blocks_));
    }
}

impl ExceptionAnalysis {
    /// Prepare the block facts used by the native selector, in layout order.
    pub fn prepare_blocks(&mut self, count: usize) -> Result<&mut [ExceptionBlock], BadAlloc> {
        crate::compat::vector::resize(&mut self.blocks_, count, ExceptionBlock::default())?;
        Ok(&mut self.blocks_)
    }

    #[inline]
    pub fn blocks(&self) -> &[ExceptionBlock] {
        &self.blocks_
    }

    #[inline]
    pub fn uses_raw_exceptions(&self) -> bool {
        self.eh_raw_
    }

    #[inline]
    pub fn work_counts(&self) -> (u64, u64) {
        (self.eh_walks_, self.eh_states_)
    }

    #[inline]
    pub fn live_sites(&self) -> &[u8] {
        &self.eh_live_
    }

    #[inline]
    pub fn contexts(&self) -> &[u32] {
        &self.eh_context_
    }
}
