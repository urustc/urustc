//! Translation of dev/src/native/select/frame_extraction.h.
// Rust declarations re-export the separately mapped implementation bodies.
pub use super::frame_extraction_cpp::{
    extract_integer_carrier, frame_storage_elision_allowed, has_direct_frame_read,
    insert_frame_extractions, removable_frame_storage,
};
