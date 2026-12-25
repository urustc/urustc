//! What the runtime benchmarks of rustc-perf call from its `benchlib`, over the standard library alone.
//!
//! The original also brings a logger, a parser of command lines and a serializer, which every program would have to
//! compile. A program called with a number of iterations and names of benchmarks runs those benchmarks, or all of them
//! without a name. It prints one line for each iteration but the first, which fills the caches: the name, the CPU time
//! in nanoseconds, the user instructions or `-`, and a checksum of the result or `-`, separated by tabs.
//! Without arguments it prints the names of its benchmarks.

pub mod benchmark;
pub mod measure;

/// The contents of a gzip archive, which is part of the program.
#[cfg(feature = "compression")]
pub fn decompress_file(data: &[u8]) -> Vec<u8> {
    use std::io::Read;

    let mut contents = Vec::new();
    flate2::read::GzDecoder::new(data).read_to_end(&mut contents).expect("a gzip archive");
    contents
}
