//! Target-independent machine models, layout, liveness and exception analysis.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use urc_common::*;
use urc_lowir::*;
use urc_lowir_opt::*;

#[path = "backend_options.rs"]
pub mod backend_options_h;
#[path = "constant_division.rs"]
pub mod constant_division_h;
#[path = "exact_division.rs"]
pub mod exact_division_h;
#[path = "global_data/addresses.rs"]
pub mod global_data_cpp;
#[path = "block_frequency.rs"]
pub mod machine_block_frequency_h;
#[path = "block_layout/placement.rs"]
pub mod machine_block_layout_cpp;
#[path = "block_layout.rs"]
pub mod machine_block_layout_h;
#[path = "builtin_contract.rs"]
pub mod machine_builtin_contract_h;
#[path = "call_arguments/types.rs"]
pub mod machine_call_arguments_cpp;
#[path = "call_arguments.rs"]
pub mod machine_call_arguments_h;
#[path = "exception_analysis.rs"]
pub mod machine_exception_analysis_h;
#[path = "exception_clauses.rs"]
pub mod machine_exception_clauses_h;
#[path = "exception_layout/analysis.rs"]
pub mod machine_exception_layout_cpp;
#[path = "exception_layout.rs"]
pub mod machine_exception_layout_h;
#[path = "exception_predecessors.rs"]
pub mod machine_exception_predecessors_h;
#[path = "exception_regions.rs"]
pub mod machine_exception_regions_cpp;
#[path = "exception_tables/clauses.rs"]
pub mod machine_exception_tables_cpp;
#[path = "exception_tables.rs"]
pub mod machine_exception_tables_h;
#[path = "frame_lifetimes/slots.rs"]
pub mod machine_frame_lifetimes_cpp;
#[path = "frame_lifetimes.rs"]
pub mod machine_frame_lifetimes_h;
#[path = "global_data.rs"]
pub mod machine_global_data_h;
#[path = "interval_slots.rs"]
pub mod machine_interval_slots_h;
#[path = "model.rs"]
pub mod machine_model_h;
#[path = "parallel_register_moves.rs"]
pub mod machine_parallel_register_moves_h;
#[path = "register_pressure/analysis.rs"]
pub mod machine_register_pressure_cpp;
#[path = "register_pressure.rs"]
pub mod machine_register_pressure_h;
#[path = "ssa_liveness.rs"]
pub mod machine_ssa_liveness_h;
#[path = "ssa_segments.rs"]
pub mod machine_ssa_segments_h;
#[path = "wide_helpers/legalization.rs"]
mod machine_wide_helpers_cpp;
#[path = "wide_helpers.rs"]
pub mod machine_wide_helpers_h;
#[path = "phi_inputs/incoming.rs"]
pub mod phi_inputs_cpp;
#[path = "phi_inputs.rs"]
pub mod phi_inputs_h;
#[path = "shrink_region/blocks.rs"]
pub mod shrink_region_cpp;
#[path = "shrink_region.rs"]
pub mod shrink_region_h;
