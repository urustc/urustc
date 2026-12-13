// SPDX-License-Identifier: Apache-2.0
use urc_driver::compat::probe_allocator::AllocationPolicy;

// Share the memory tests’ fault schedule without a production dependency.
#[path = "../../../memory/tests/cleanroom_algo_common/recorder.rs"]
mod recorder;
pub use recorder::*;
