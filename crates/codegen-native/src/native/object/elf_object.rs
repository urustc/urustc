//! Translation of dev/src/native/object/elf_object.h.
// Non-inline declarations are exported from their separately mapped bodies.
pub use super::elf_object_reader_cpp::{
    decode_elf_object, is_elf_image, read_elf_object, read_object_bytes,
};
pub use super::elf_object_writer_cpp::{encode_elf_object, write_elf_assembly, write_elf_object};
