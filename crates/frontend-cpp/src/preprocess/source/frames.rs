use crate::*;

// The mapped header re-exports this record. The stable frame and its
// scoped lexer projection share one definition with the focused probes.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuardState(pub u8);

impl GuardState {
    pub const Start: Self = Self(0);
    pub const Open: Self = Self(1);
    pub const Closed: Self = Self(2);
    pub const None: Self = Self(3);
}

pub use urc_memory::initialized_fields::{FrameLexerFamily, source_frame_lex};

type SourceSpliceSink = crate::compat::reentrant::Slot<Vec<u32>>;

pub type SourceFrameStorage<F, L, I> =
    urc_memory::initialized_fields::SourceFrameStorage<F, L, I, SourceSpliceSink, GuardState>;
pub type SourceFrameOwner<F, L, I> =
    urc_memory::initialized_fields::SourceFrameOwner<F, L, I, SourceSpliceSink, GuardState>;
pub type SourceFrameBuild<F, L, I, State> =
    urc_memory::initialized_fields::SourceFrameBuild<F, L, I, SourceSpliceSink, GuardState, State>;
