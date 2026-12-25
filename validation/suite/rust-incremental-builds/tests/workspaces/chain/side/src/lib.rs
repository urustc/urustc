//! A crate that a build script writes, and that does not use `leaf`.

witness::compiled!();

include!(concat!(env!("OUT_DIR"), "/table.rs"));
