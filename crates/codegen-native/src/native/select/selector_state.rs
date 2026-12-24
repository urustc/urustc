use super::allocation_structures_h::{PressureTree, RangeOr};
use super::call_abi_h::{CallLayout, CallLayoutCache};
use super::flat_map_h::FlatMapHash;
use super::frame_layout_h::FrameObject;
use super::loop_split_h::LoopSplitter;
use super::lowir_instruction_h::{Literal, SymbolId, Value, kNoId};
use super::lowir_types_h::Type;
use super::mir_h::{
    EhModel, Operand, Reg, kAllocatableGprs, kCalleeSavedGprs, kCallerSavedGprs, kEmitScratch,
    kSelectScratch,
};
use super::selector_facts_h::*;

#[derive(Default)]
pub struct WordKeyHash;
impl WordKeyHash {
    pub fn hash_u64(&self, key: u64) -> usize {
        key as usize
    }
    pub fn hash_u32(&self, key: u32) -> usize {
        key as usize
    }
}
impl FlatMapHash<u64> for WordKeyHash {
    fn hash(&self, key: &u64) -> u64 {
        self.hash_u64(*key) as u64
    }
}
impl FlatMapHash<u32> for WordKeyHash {
    fn hash(&self, key: &u32) -> u64 {
        self.hash_u32(*key) as u64
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalEntry {
    pub temp: u32,
    pub release: i32,
    pub live_in: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeldParameter {
    pub temp: u32,
    pub last: i32,
    pub reg: Reg,
}

/// A signed lexicographic (first, last) range occupying the source pair's
/// eight bytes at four-byte alignment.
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct AllocationRange(i64);

const _: () = {
    assert!(std::mem::size_of::<AllocationRange>() == std::mem::size_of::<(i32, i32)>());
    assert!(std::mem::align_of::<AllocationRange>() == std::mem::align_of::<(i32, i32)>());
};

impl AllocationRange {
    #[inline]
    pub fn new(first: i32, last: i32) -> Self {
        Self((i64::from(first) << 32) | i64::from((last as u32) ^ 0x8000_0000))
    }

    #[inline]
    pub fn first(self) -> i32 {
        (self.0 >> 32) as i32
    }

    #[inline]
    pub fn last(self) -> i32 {
        (self.0 as u32 ^ 0x8000_0000) as i32
    }

    #[inline]
    pub fn bounds(self) -> (i32, i32) {
        (self.first(), self.last())
    }

    #[inline]
    pub(super) fn precedes(self, other: Self) -> bool {
        self.0 < other.0
    }
}

// The FunctionSelector keeps this state across all functions in the program.
// Its phases clear and reuse the buffers at their original boundaries.
//
// Selector sizing. reset() sizes the per-function arrays from the body it
// selects, and that body is immutable until the next reset, so for the whole
// selection of one function:
//  - blocks_ has one entry per layout position and layout_of_ one per body
//    block; succ_first_ has one more entry than blocks_;
//  - temps_ and alias_ have one entry per body temp;
//  - pos_, inst_block_ and marks_ have one entry per body instruction;
//  - slot_state_, slot_value_, slot_store_ and slot_offset_ have one entry
//    per body slot.
// build_cfg then fills blocks_[b].id with layout[b], layout_of_ with the
// inverse, and succs_ and handlers_ with layout positions, delimited by the
// succ_first_ and handler_first_ offsets. The passes index these arrays with
// dense body ids and layout positions exactly as the source does; an
// unchecked access whose SAFETY comment says "selector sizing" relies on
// these facts.
//
// Allocation tables, valid from live_ranges to the end of assign_registers.
// ra_base_ has one entry per layout position and one more. ra_range_first_
// has one entry per allocation candidate and one more; its entries never
// decrease and delimit that candidate's entries of ra_ranges_ and
// ra_range_block_, which live_ranges pushes in pairs and later trials only
// extend. ra_range_block_ holds layout positions and ra_freq_ has one entry
// per candidate. preds_first_ with preds_, and ra_exc_first_ with
// ra_exc_preds_, are offset tables with one entry per layout position and one
// more, whose stored entries are layout positions. The loop splitter's marks
// (range_at_, used_at_, inside_at_, reload_at_, loop_at_, split_at_) have one
// entry per layout position, its exc_succ_first_ one more, and its exc_succs_
// one entry per exception edge. An unchecked access whose SAFETY comment says
// "allocation tables" relies on these facts.
#[repr(C)]
pub struct SelectorState {
    pub(super) i386_: bool,
    pub(super) code16gcc_: bool,
    pub(super) regparm_: u8,
    pub(super) stack_alignment_: u8,
    pub(super) select_scratch_: Reg,
    pub(super) emit_scratch_: Reg,
    pub(super) allocatable_gprs_: u32,
    pub(super) callee_saved_gprs_: u32,
    pub(super) caller_saved_gprs_: u32,
    pub(super) symbol_: SymbolId,
    pub(super) blocks_: Vec<BlockInfo>,
    pub(super) layout_of_: Vec<u32>,
    pub(super) succ_first_: Vec<u32>,
    pub(super) succs_: Vec<u32>,
    pub(super) edges_: Vec<EdgeBlock>,
    pub(super) switches_: SwitchLowering,
    pub(super) edge_first_: Vec<u32>,
    pub(super) edge_mir_: Vec<u32>,
    pub(super) phi_inputs_: super::phi_inputs_h::PhiInputs,
    pub(super) temps_: Vec<TempInfo>,
    pub(super) wide_parts_: Vec<super::selector_facts_h::WordPair>,
    pub(super) incoming_words_: Vec<super::selector_facts_h::WordPair>,
    pub(super) incoming_origin_: Vec<u32>,
    pub(super) alias_: Vec<Value>,
    pub(super) fits_: Vec<u8>,
    pub(super) addrs_: Vec<AddrExpr>,
    pub(super) pos_: Vec<i32>,
    pub(super) inst_block_: Vec<u32>,
    pub(super) marks_: Vec<u8>,
    pub(super) slot_state_: Vec<u8>,
    pub(super) slot_value_: Vec<Value>,
    pub(super) slot_store_: Vec<u32>,
    pub(super) slot_offset_: Vec<i32>,
    pub(super) slot_blocks_: Vec<(u32, u32)>,
    pub(super) landing_sites_: Vec<(u32, u32)>,
    pub(super) extra_literals_: Vec<Literal>,
    pub(super) block_insts_: Vec<u32>,
    pub(super) entry_layout_: CallLayout,
    pub(super) call_layouts_: CallLayoutCache,
    pub(super) moves_: Vec<Move>,
    pub(super) pm_readers_: Vec<u32>,
    pub(super) pm_done_: Vec<u8>,
    pub(super) pm_ready_: Vec<u32>,
    pub(super) pm_mem_dsts_: Vec<u32>,
    pub(super) pm_mem_srcs_: Vec<u32>,
    pub(super) pm_reg_readers_: Vec<u32>,
    pub(super) pm_written_: Vec<u32>,
    pub(super) stack_constants_: Vec<Move>,
    pub(super) joined_halves_: Vec<(Reg, Operand)>,
    pub(super) arg_types_: Vec<Type>,
    pub(super) arg_classes_: Vec<u8>,
    pub(super) owner_: [u32; 32],
    pub(super) occupied_: u32,
    pub(super) pinned_: u32,
    pub(super) used_callee_saved_: u32,
    pub(super) frame_size_: u32,
    pub(super) frame_objects_: Vec<FrameObject>,
    pub(super) frame_pinned_: bool,
    /// Bytes of the frame object of a slot that was given a spare word
    /// because its end address is formed; zero for any other slot.
    pub(super) slot_room_: Vec<u64>,
    pub(super) returns_twice_: bool,
    pub(super) block_: u32,
    pub(super) position_: i32,
    pub(super) location_: u32,
    pub(super) sret_home_: i32,
    pub(super) va_save_area_: i32,
    pub(super) named_gprs_: u32,
    pub(super) named_xmms_: u32,
    pub(super) named_stack_: u32,
    pub(super) needs_scratch_area_: bool,
    pub(super) excluded_: u32,
    pub(super) dying_: Vec<u32>,
    pub(super) clobber_: Vec<u32>,
    pub(super) early_: Vec<u32>,
    pub(super) has_eh_: bool,
    pub(super) has_stack_alloc_: bool,
    pub(super) eh_model_: EhModel,
    pub(super) position_independent_: bool,
    pub(super) sse2_: bool,
    pub(super) jump_tables_: bool,
    pub(super) kernel_model_: bool,
    pub(super) tls_descriptors_: bool,
    pub(super) level_: i32,
    pub(super) eh_: super::machine_exception_analysis_h::ExceptionAnalysis,
    pub(super) pad_mir_: Vec<u32>,
    pub(super) select_mir_: Vec<u32>,
    pub(super) block_base_: Vec<i32>,
    pub(super) reserved_: Vec<u32>,
    pub(super) hull_start_: Vec<i32>,
    pub(super) hull_end_: Vec<i32>,
    pub(super) clobber_at_: Vec<u32>,
    pub(super) clobber_prefix_: Vec<u32>,
    pub(super) clobber_suffix_: Vec<u32>,
    pub(super) chunk_or_: Vec<u32>,
    pub(super) chunk_count_: u32,
    pub(super) preds_first_: Vec<u32>,
    pub(super) preds_: Vec<u32>,
    pub(super) narrow_observed_: Vec<u8>,
    pub(super) narrow_from_: Vec<u64>,
    pub(super) byte_only_: Vec<u8>,
    pub(super) low_read_: Vec<u8>,
    pub(super) scale_of_: Vec<u8>,
    pub(super) shift_of_: Vec<i32>,
    pub(super) rotate_: Vec<u8>,
    pub(super) high_product_: Vec<u8>,
    pub(super) handler_first_: Vec<u32>,
    pub(super) handlers_: Vec<u32>,
    pub(super) global_temps_: Vec<u32>,
    pub(super) block_globals_first_: Vec<u32>,
    pub(super) block_globals_: Vec<u32>,
    pub(super) exit_block_: bool,
    pub(super) param_last_: Vec<i32>,
    pub(super) avail_out_: Vec<u32>,
    pub(super) emitted_: Vec<u8>,
    pub(super) avail_in_: u32,
    pub(super) written_: u32,
    pub(super) precise_globals_: bool,
    pub(super) rbp_free_: bool,
    pub(super) frame_addressed_: bool,
    pub(super) pm_src_at_: Vec<Operand>,
    pub(super) block_entries_: Vec<GlobalEntry>,
    pub(super) block_def_gregs_: Vec<u32>,
    pub(super) block_gregs_: u32,
    pub(super) ra_base_: Vec<i32>,
    pub(super) ra_clobber_at_: Vec<u32>,
    pub(super) ra_early_at_: Vec<u32>,
    ra_clobber_: RangeOr,
    ra_early_: RangeOr,
    pub(super) ra_gpr_pressure_: PressureTree,
    pub(super) ra_xmm_pressure_: PressureTree,
    pub(super) ra_exc_first_: Vec<u32>,
    pub(super) ra_exc_preds_: Vec<u32>,
    pub(super) loop_facts_ready_: bool,
    pub(super) ra_depth_: Vec<u32>,
    pub(super) ra_cold_: Vec<u8>,
    pub(super) ra_candidates_: Vec<u32>,
    pub(super) ra_use_first_: Vec<u32>,
    pub(super) ra_uses_: Vec<(u32, i32)>,
    pub(super) ra_range_first_: Vec<u32>,
    pub(super) ra_range_block_: Vec<u32>,
    pub(super) ra_ranges_: Vec<AllocationRange>,
    pub(super) ra_freq_: Vec<u64>,
    pub(super) ra_looped_: Vec<u8>,
    pub(super) ra_use_hint_: Vec<Reg>,
    pub(super) ra_held_: Vec<HeldParameter>,
    pub(super) loop_splitter_: LoopSplitter,
    pub(super) split_moves_: Vec<SplitMove>,
    pub(super) split_homes_: SplitHomes,
    pub(super) home_root_: Vec<u32>,
    pub(super) layout_map_: Vec<u32>,
    pub(super) layout_frequency_: Vec<u64>,
    pub(super) layout_odds_: Vec<u16>,
    pub(super) layout_chain_: Vec<u32>,
    pub(super) layout_live_: Vec<u8>,
}
impl SelectorState {
    pub(super) fn reset_register_masks(
        &mut self,
        slots: usize,
    ) -> Result<(), crate::compat::BadAlloc> {
        crate::compat::cpp_try!(crate::compat::vector::assign(
            &mut self.ra_clobber_at_,
            slots,
            0
        ));
        crate::compat::vector::assign(&mut self.ra_early_at_, slots, 0)
    }

    #[inline(always)]
    pub(super) fn add_register_clobber(&mut self, position: usize, mask: u32) {
        self.ra_clobber_at_[position] |= mask;
    }

    #[inline(always)]
    pub(super) fn add_register_early(&mut self, position: usize, mask: u32) {
        self.ra_early_at_[position] |= mask;
    }

    pub(super) fn build_register_masks(&mut self) -> Result<(), crate::compat::BadAlloc> {
        crate::compat::cpp_try!(self.ra_clobber_.build(&self.ra_clobber_at_));
        self.ra_early_.build(&self.ra_early_at_)
    }

    #[inline(always)]
    pub(super) fn register_clobbers(&self, first: i32, last: i32) -> u32 {
        self.ra_clobber_.query(&self.ra_clobber_at_, first, last)
    }

    #[inline(always)]
    pub(super) fn register_early(&self, first: i32, last: i32) -> u32 {
        self.ra_early_.query(&self.ra_early_at_, first, last)
    }
}

impl Default for SelectorState {
    fn default() -> Self {
        Self {
            i386_: false,
            code16gcc_: false,
            regparm_: 0,
            stack_alignment_: 16,
            select_scratch_: kSelectScratch,
            emit_scratch_: kEmitScratch,
            allocatable_gprs_: kAllocatableGprs,
            callee_saved_gprs_: kCalleeSavedGprs,
            caller_saved_gprs_: kCallerSavedGprs,
            symbol_: kNoId,
            blocks_: Vec::new(),
            layout_of_: Vec::new(),
            succ_first_: Vec::new(),
            succs_: Vec::new(),
            edges_: Vec::new(),
            switches_: SwitchLowering::default(),
            edge_first_: Vec::new(),
            edge_mir_: Vec::new(),
            phi_inputs_: super::phi_inputs_h::PhiInputs::default(),
            temps_: Vec::new(),
            wide_parts_: Vec::new(),
            incoming_words_: Vec::new(),
            incoming_origin_: Vec::new(),
            alias_: Vec::new(),
            fits_: Vec::new(),
            addrs_: Vec::new(),
            pos_: Vec::new(),
            inst_block_: Vec::new(),
            marks_: Vec::new(),
            slot_state_: Vec::new(),
            slot_value_: Vec::new(),
            slot_store_: Vec::new(),
            slot_offset_: Vec::new(),
            slot_blocks_: Vec::new(),
            landing_sites_: Vec::new(),
            extra_literals_: Vec::new(),
            block_insts_: Vec::new(),
            entry_layout_: CallLayout::default(),
            call_layouts_: CallLayoutCache::default(),
            moves_: Vec::new(),
            pm_readers_: Vec::new(),
            pm_done_: Vec::new(),
            pm_ready_: Vec::new(),
            pm_mem_dsts_: Vec::new(),
            pm_mem_srcs_: Vec::new(),
            pm_reg_readers_: Vec::new(),
            pm_written_: Vec::new(),
            stack_constants_: Vec::new(),
            joined_halves_: Vec::new(),
            arg_types_: Vec::new(),
            arg_classes_: Vec::new(),
            // C++ leaves owner_ uninitialized until reset() fills it; every
            // read follows that reset, so this one-time value is never read.
            owner_: [kNoId; 32],
            occupied_: 0,
            pinned_: 0,
            used_callee_saved_: 0,
            frame_size_: 0,
            frame_objects_: Vec::new(),
            frame_pinned_: false,
            slot_room_: Vec::new(),
            returns_twice_: false,
            block_: 0,
            position_: 0,
            location_: 0,
            sret_home_: 0,
            va_save_area_: 0,
            named_gprs_: 0,
            named_xmms_: 0,
            named_stack_: 0,
            needs_scratch_area_: false,
            excluded_: 0,
            dying_: Vec::new(),
            clobber_: Vec::new(),
            early_: Vec::new(),
            has_eh_: false,
            has_stack_alloc_: false,
            eh_model_: EhModel::Course,
            position_independent_: false,
            sse2_: true,
            jump_tables_: true,
            kernel_model_: false,
            tls_descriptors_: false,
            level_: 0,
            eh_: super::machine_exception_analysis_h::ExceptionAnalysis::default(),
            pad_mir_: Vec::new(),
            select_mir_: Vec::new(),
            block_base_: Vec::new(),
            reserved_: Vec::new(),
            hull_start_: Vec::new(),
            hull_end_: Vec::new(),
            clobber_at_: Vec::new(),
            clobber_prefix_: Vec::new(),
            clobber_suffix_: Vec::new(),
            chunk_or_: Vec::new(),
            chunk_count_: 0,
            preds_first_: Vec::new(),
            preds_: Vec::new(),
            narrow_observed_: Vec::new(),
            narrow_from_: Vec::new(),
            byte_only_: Vec::new(),
            low_read_: Vec::new(),
            scale_of_: Vec::new(),
            shift_of_: Vec::new(),
            rotate_: Vec::new(),
            high_product_: Vec::new(),
            handler_first_: Vec::new(),
            handlers_: Vec::new(),
            global_temps_: Vec::new(),
            block_globals_first_: Vec::new(),
            block_globals_: Vec::new(),
            exit_block_: false,
            param_last_: Vec::new(),
            avail_out_: Vec::new(),
            emitted_: Vec::new(),
            avail_in_: 0,
            written_: 0,
            precise_globals_: false,
            rbp_free_: false,
            frame_addressed_: false,
            pm_src_at_: Vec::new(),
            block_entries_: Vec::new(),
            block_def_gregs_: Vec::new(),
            block_gregs_: 0,
            ra_base_: Vec::new(),
            ra_clobber_at_: Vec::new(),
            ra_early_at_: Vec::new(),
            ra_clobber_: RangeOr::default(),
            ra_early_: RangeOr::default(),
            ra_gpr_pressure_: PressureTree::default(),
            ra_xmm_pressure_: PressureTree::default(),
            ra_exc_first_: Vec::new(),
            ra_exc_preds_: Vec::new(),
            loop_facts_ready_: false,
            ra_depth_: Vec::new(),
            ra_cold_: Vec::new(),
            ra_candidates_: Vec::new(),
            ra_use_first_: Vec::new(),
            ra_uses_: Vec::new(),
            ra_range_first_: Vec::new(),
            ra_range_block_: Vec::new(),
            ra_ranges_: Vec::new(),
            ra_freq_: Vec::new(),
            ra_looped_: Vec::new(),
            ra_use_hint_: Vec::new(),
            ra_held_: Vec::new(),
            loop_splitter_: LoopSplitter::default(),
            split_moves_: Vec::new(),
            split_homes_: SplitHomes::default(),
            home_root_: Vec::new(),
            layout_map_: Vec::new(),
            layout_frequency_: Vec::new(),
            layout_odds_: Vec::new(),
            layout_chain_: Vec::new(),
            layout_live_: Vec::new(),
        }
    }
}
// Reverse C++ member destruction, including nested owners and map storage.
impl Drop for SelectorState {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.layout_live_));
        drop(std::mem::take(&mut self.layout_chain_));
        drop(std::mem::take(&mut self.layout_odds_));
        drop(std::mem::take(&mut self.layout_frequency_));
        drop(std::mem::take(&mut self.layout_map_));
        drop(std::mem::take(&mut self.home_root_));
        drop(std::mem::take(&mut self.split_homes_));
        drop(std::mem::take(&mut self.split_moves_));
        drop(std::mem::take(&mut self.loop_splitter_));
        drop(std::mem::take(&mut self.ra_held_));
        drop(std::mem::take(&mut self.ra_use_hint_));
        drop(std::mem::take(&mut self.ra_looped_));
        drop(std::mem::take(&mut self.ra_freq_));
        drop(std::mem::take(&mut self.ra_ranges_));
        drop(std::mem::take(&mut self.ra_range_block_));
        drop(std::mem::take(&mut self.ra_range_first_));
        drop(std::mem::take(&mut self.ra_uses_));
        drop(std::mem::take(&mut self.ra_use_first_));
        drop(std::mem::take(&mut self.ra_candidates_));
        drop(std::mem::take(&mut self.ra_cold_));
        drop(std::mem::take(&mut self.ra_depth_));
        drop(std::mem::take(&mut self.ra_exc_preds_));
        drop(std::mem::take(&mut self.ra_exc_first_));
        drop(std::mem::take(&mut self.ra_xmm_pressure_));
        drop(std::mem::take(&mut self.ra_gpr_pressure_));
        drop(std::mem::take(&mut self.ra_early_));
        drop(std::mem::take(&mut self.ra_clobber_));
        drop(std::mem::take(&mut self.ra_early_at_));
        drop(std::mem::take(&mut self.ra_clobber_at_));
        drop(std::mem::take(&mut self.ra_base_));
        drop(std::mem::take(&mut self.block_def_gregs_));
        drop(std::mem::take(&mut self.block_entries_));
        drop(std::mem::take(&mut self.pm_src_at_));
        drop(std::mem::take(&mut self.emitted_));
        drop(std::mem::take(&mut self.avail_out_));
        drop(std::mem::take(&mut self.param_last_));
        drop(std::mem::take(&mut self.block_globals_));
        drop(std::mem::take(&mut self.block_globals_first_));
        drop(std::mem::take(&mut self.global_temps_));
        drop(std::mem::take(&mut self.handlers_));
        drop(std::mem::take(&mut self.handler_first_));
        drop(std::mem::take(&mut self.high_product_));
        drop(std::mem::take(&mut self.rotate_));
        drop(std::mem::take(&mut self.shift_of_));
        drop(std::mem::take(&mut self.scale_of_));
        drop(std::mem::take(&mut self.low_read_));
        drop(std::mem::take(&mut self.byte_only_));
        drop(std::mem::take(&mut self.narrow_from_));
        drop(std::mem::take(&mut self.narrow_observed_));
        drop(std::mem::take(&mut self.preds_));
        drop(std::mem::take(&mut self.preds_first_));
        drop(std::mem::take(&mut self.chunk_or_));
        drop(std::mem::take(&mut self.clobber_suffix_));
        drop(std::mem::take(&mut self.clobber_prefix_));
        drop(std::mem::take(&mut self.clobber_at_));
        drop(std::mem::take(&mut self.hull_end_));
        drop(std::mem::take(&mut self.hull_start_));
        drop(std::mem::take(&mut self.reserved_));
        drop(std::mem::take(&mut self.block_base_));
        drop(std::mem::take(&mut self.select_mir_));
        drop(std::mem::take(&mut self.pad_mir_));
        drop(std::mem::take(&mut self.eh_));
        drop(std::mem::take(&mut self.early_));
        drop(std::mem::take(&mut self.clobber_));
        drop(std::mem::take(&mut self.dying_));
        drop(std::mem::take(&mut self.frame_objects_));
        drop(std::mem::take(&mut self.slot_room_));
        drop(std::mem::take(&mut self.arg_classes_));
        drop(std::mem::take(&mut self.arg_types_));
        drop(std::mem::take(&mut self.joined_halves_));
        drop(std::mem::take(&mut self.stack_constants_));
        drop(std::mem::take(&mut self.pm_written_));
        drop(std::mem::take(&mut self.pm_reg_readers_));
        drop(std::mem::take(&mut self.pm_mem_srcs_));
        drop(std::mem::take(&mut self.pm_mem_dsts_));
        drop(std::mem::take(&mut self.pm_ready_));
        drop(std::mem::take(&mut self.pm_done_));
        drop(std::mem::take(&mut self.pm_readers_));
        drop(std::mem::take(&mut self.moves_));
        drop(std::mem::take(&mut self.call_layouts_));
        drop(std::mem::take(&mut self.entry_layout_));
        drop(std::mem::take(&mut self.block_insts_));
        drop(std::mem::take(&mut self.extra_literals_));
        drop(std::mem::take(&mut self.landing_sites_));
        drop(std::mem::take(&mut self.slot_blocks_));
        drop(std::mem::take(&mut self.slot_offset_));
        drop(std::mem::take(&mut self.slot_store_));
        drop(std::mem::take(&mut self.slot_value_));
        drop(std::mem::take(&mut self.slot_state_));
        drop(std::mem::take(&mut self.marks_));
        drop(std::mem::take(&mut self.inst_block_));
        drop(std::mem::take(&mut self.pos_));
        drop(std::mem::take(&mut self.addrs_));
        drop(std::mem::take(&mut self.fits_));
        drop(std::mem::take(&mut self.alias_));
        drop(std::mem::take(&mut self.incoming_origin_));
        drop(std::mem::take(&mut self.incoming_words_));
        drop(std::mem::take(&mut self.wide_parts_));
        drop(std::mem::take(&mut self.temps_));
        drop(std::mem::take(&mut self.phi_inputs_));
        drop(std::mem::take(&mut self.edge_mir_));
        drop(std::mem::take(&mut self.edge_first_));
        drop(std::mem::take(&mut self.switches_));
        drop(std::mem::take(&mut self.edges_));
        drop(std::mem::take(&mut self.succs_));
        drop(std::mem::take(&mut self.succ_first_));
        drop(std::mem::take(&mut self.layout_of_));
        drop(std::mem::take(&mut self.blocks_));
    }
}
