//! Translation of dev/src/lower/coroutine_frame.h.
#![forbid(unsafe_code)]
use super::{
    entity_records_h::Entity,
    lowir_instruction_h::{BlockId, SlotId, Value, kNoId},
    semantic_types_h::Type,
};
use crate::compat::derived::GraphRef;

#[derive(Clone, Copy)]
pub(super) struct FrameParameter<'u> {
    pub entity: GraphRef<'u, Entity>,
    pub r#type: &'u Type,
    pub offset: u64,
}

// Entry pointers and the promise use the handle ABI.
pub(super) struct CoroutineFrameLayout<'u> {
    pub resume: u64,
    pub destroy: u64,
    pub promise: u64,
    pub raw_allocation: u64,
    pub state: u64,
    pub initial_resumed: u64,
    pub parameters: Vec<FrameParameter<'u>>,
    pub(super) location_: u32,
    pub(super) limit_: u64,
    pub(super) end_: u64,
    pub(super) alignment_: u64,
}

impl CoroutineFrameLayout<'_> {
    pub fn alignment(&self) -> u64 {
        self.alignment_
    }

    pub fn location(&self) -> u32 {
        self.location_
    }
}

pub(super) struct CoroutineSuspension {
    pub resume: BlockId,
    pub destroy: BlockId,
    pub suspended: BlockId,
    pub r#final: bool,
    pub transfer: Value,
}

pub(super) struct CoroutineBody {
    pub resume_offset: u64,
    pub state_offset: u64,
    pub initial_resumed_offset: u64,
    pub address: Value,
    pub suspend: BlockId,
    pub destroy: BlockId,
    pub suspensions: Vec<CoroutineSuspension>,
}

#[derive(Clone, Copy)]
pub(super) struct StartupObject<'u> {
    pub storage: Value,
    pub r#type: &'u Type,
    pub offset: u64,
}

pub(super) struct CoroutineStartup<'u> {
    pub landing: BlockId,
    pub completed: SlotId,
    pub objects: Vec<StartupObject<'u>>,
}

impl Default for CoroutineStartup<'_> {
    fn default() -> Self {
        Self {
            landing: kNoId,
            completed: kNoId,
            objects: Vec::new(),
        }
    }
}
