//! Translation of dev/src/opt/vector_lanes.h.
pub use super::vector_lanes_cpp::{
    lane_bytes, lane_bytes_for_read, lane_operation, lane_read, make_lane_instruction,
};

pub const kMinLoopF64Phis: u32 = 16;

pub use super::loop_lane_packing_cpp::pack_loop_lanes;
