//! Translation of dev/src/aarch64/shrink_wrap.h.
pub use super::aarch64_shrink_wrap_cpp::{general_operands, rename_reads, shrink_wrap};

// The selector's prologue ends at prologue_end. Each epilogue has an event
// span beginning with RememberState and ending after RestoreState.
#[derive(Default)]
pub struct FrameCode {
    pub prologue_end: u32,
    pub prologue_events: u32,
    pub epilogues: Vec<Epilogue>,
    pub incoming: u32,
    pub returned: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Epilogue {
    pub first_event: u32,
    pub end_event: u32,
}
