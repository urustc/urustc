//! Translation of dev/src/native/link/runtime_library.h.
//! Per-link runtime members are generated as weak relocatable definitions.
//! build_runtime keeps partial output and prefixes only backend failure text.
pub use super::runtime_library_cpp::{
    build_runtime, kEntrySymbol, kFiniArrayEnd, kFiniArrayStart, kInitArrayEnd, kInitArrayStart,
    runtime_provides,
};
