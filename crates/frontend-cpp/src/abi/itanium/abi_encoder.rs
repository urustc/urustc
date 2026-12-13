//! Translation of dev/src/abi/itanium/abi_encoder.h.
use super::abi_encoding_error_h::EncodingError;
use super::abi_graph_h::{ABI_NONE, AbiGraph, AbiNode};
use super::abi_mangle_h::{ABI_TARGET_TYPE, AbiCallOffset, AbiTargetKind};
use super::abi_stats_h::AbiMangleStats;
use crate::compat::BadAlloc;
use crate::compat::byte_string::{ByteString, StringError};
use std::convert::Infallible;
use std::ffi::CStr;

#[derive(Clone, Copy, Debug)]
pub struct AbiTarget {
    pub kind: AbiTargetKind,
    pub node: AbiNode,
    pub base: AbiNode,
    pub offset: i64,
    pub this_adjustment: AbiCallOffset,
    pub has_result_adjustment: bool,
    pub result_adjustment: AbiCallOffset,
}
impl Default for AbiTarget {
    fn default() -> Self {
        Self {
            kind: ABI_TARGET_TYPE,
            node: ABI_NONE,
            base: ABI_NONE,
            offset: 0,
            this_adjustment: AbiCallOffset::default(),
            has_result_adjustment: false,
            result_adjustment: AbiCallOffset::default(),
        }
    }
}

// C++ exceptions are propagated at their original operation, including failure
// to allocate the EncodingError itself. No cleanup is added on encode failure.
// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum EncoderError as EncoderErrorKind {
        Allocation(BadAlloc),
        String(StringError),
        Encoding(EncodingError),
    }
}
impl From<BadAlloc> for EncoderError {
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}
impl From<StringError> for EncoderError {
    fn from(error: StringError) -> Self {
        Self::String(error)
    }
}

// Nonowning identities permit graph construction/reset and stats observations
// between encode calls, as required by FileReader and ProgramLowering. encode
// receives the call's borrows of the graph, statistics and output and binds
// these fields to them for the call (Encoding below).
pub struct AbiEncoder {
    // Private identities used to bind the corresponding call borrows.
    graph_: *const AbiGraph,
    stats_: *mut AbiMangleStats,
    out_: *mut ByteString,
    pub(super) entries_: Vec<AbiNode>,
    pub(super) slots_: Vec<u32>,
    pub(super) chain_: Vec<AbiNode>,
    pub(super) stack_base_: usize,
    pub(super) stack_budget_: usize,
}
impl AbiEncoder {
    /// The C++ constructor's member initializers, out_ unbound.
    pub(super) fn unbound(
        graph: *const AbiGraph,
        stats: *mut AbiMangleStats,
        stack_budget: usize,
    ) -> Self {
        Self {
            graph_: graph,
            stats_: stats,
            out_: std::ptr::null_mut(),
            entries_: Vec::new(),
            slots_: Vec::new(),
            chain_: Vec::new(),
            stack_base_: 0,
            stack_budget_: stack_budget,
        }
    }
    /// The graph and statistics identities the encoder was constructed with.
    pub(super) fn identities(&self) -> (*const AbiGraph, *mut AbiMangleStats) {
        (self.graph_, self.stats_)
    }
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
}

/// The live graph, statistics and output of one encode call. The
/// retained encoder still owns its buffers and counters.
pub(super) struct Encoding<'a> {
    encoder: &'a mut AbiEncoder,
    graph: &'a AbiGraph,
    stats: Option<&'a mut AbiMangleStats>,
    out: &'a mut ByteString,
}
impl<'a> Encoding<'a> {
    /// Bind the original member identities, then keep the actual borrows
    /// for this call. No outstanding borrower can replace the encoder.
    pub(super) fn bind(
        encoder: &'a mut AbiEncoder,
        graph: &'a AbiGraph,
        mut stats: Option<&'a mut AbiMangleStats>,
        out: &'a mut ByteString,
    ) -> Self {
        encoder.graph_ = graph;
        encoder.stats_ = stats
            .as_deref_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut);
        encoder.out_ = std::ptr::from_mut(&mut *out);
        Self {
            encoder,
            graph,
            stats,
            out,
        }
    }
    #[inline(always)]
    pub(super) fn graph(&self) -> &'a AbiGraph {
        self.graph
    }
    #[inline(always)]
    pub(super) fn stats(&mut self) -> Option<&mut AbiMangleStats> {
        self.stats.as_deref_mut()
    }
    #[inline(always)]
    pub(super) fn out(&mut self) -> &mut ByteString {
        self.out
    }
    #[inline(always)]
    pub(super) fn entries(&mut self) -> &mut Vec<AbiNode> {
        &mut self.encoder.entries_
    }
    #[inline(always)]
    pub(super) fn slots(&mut self) -> &mut Vec<u32> {
        &mut self.encoder.slots_
    }
    #[inline(always)]
    pub(super) fn entries_ref(&self) -> &[AbiNode] {
        &self.encoder.entries_
    }
    #[inline(always)]
    pub(super) fn slots_ref(&self) -> &[u32] {
        &self.encoder.slots_
    }
    #[inline(always)]
    pub(super) fn chain(&mut self) -> &mut Vec<AbiNode> {
        &mut self.encoder.chain_
    }
    #[inline(always)]
    pub(super) fn stack_base(&self) -> usize {
        self.encoder.stack_base_
    }
    #[inline(always)]
    pub(super) fn stack_budget(&self) -> usize {
        self.encoder.stack_budget_
    }
    pub(super) fn put_text(&mut self, text: &CStr) -> Result<(), EncoderError> {
        self.out().append(text.to_bytes())?;
        Ok(())
    }
    pub(super) fn put_byte(&mut self, c: u8) -> Result<(), EncoderError> {
        self.out().push_back(c)?;
        Ok(())
    }
}
impl Drop for AbiEncoder {
    fn drop(&mut self) {
        // Reverse C++ member destruction order; raw observers own nothing.
        drop(std::mem::take(&mut self.chain_));
        drop(std::mem::take(&mut self.slots_));
        drop(std::mem::take(&mut self.entries_));
    }
}
