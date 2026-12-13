//! Translation of dev/src/native/select/frame_layout.h.

// One frame allocation (FunctionSelector::frame_alloc): bytes at offset.
pub use crate::compat::sort::ByteRangeLayout as FrameObject;
use crate::compat::sort::ByteRangeOrder;

// O1+ ordering moves objects spanned by one access together, preserving their
// internal alignment phase. Sharing removes disjoint whole-value homes. va_start and course EH offsets
// elsewhere keep their layout. The implementation stays in frame_layout_cpp.
// Dead-store contract: course EH records and variadic functions keep stores.
// Host landing reads join at each throwing instruction, before normal-path
// overwrites. Scratch/work exhaustion returns before any rewrite.
// Free declarations order_frame, drop_dead_frame_stores and
// tracked_frame_objects belong to frame_layout_cpp. Rust has no non-FFI
// forward declarations; the bodies are implemented in their original mapping.
//
#[repr(transparent)]
pub struct FrameObjectIndex<'a> {
    pub(super) order_: ByteRangeOrder<'a>,
}
impl<'a> FrameObjectIndex<'a> {
    pub fn objects(&self) -> &'a Vec<FrameObject> {
        self.order_.rows()
    }
}
// Constructor and find bodies retain the separate frame_layout_cpp mapping.
// Dropping the index releases only by_offset_, never the referenced objects.
