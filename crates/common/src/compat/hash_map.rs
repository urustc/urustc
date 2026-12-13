// SPDX-License-Identifier: Apache-2.0

//! Compiler termination policy for the memory leaf's unique-key hash map.

pub use urc_memory::hash_chain_storage::unordered_map::{CppHasher, MapKey, PathKey};
use urc_memory::hash_chain_storage::unordered_map::{StaticMapFailure, UnorderedMap as Map};

pub struct CompilerMapFailure;

impl StaticMapFailure for CompilerMapFailure {
    #[inline(always)]
    fn terminate(error: super::byte_string::StringError) -> ! {
        super::process::terminate(error)
    }
}

pub type UnorderedMap<K, V> = Map<K, V, CompilerMapFailure>;
