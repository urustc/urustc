// SPDX-License-Identifier: Apache-2.0
//! The shared byte-string hash used by maps and sets.

const MULTIPLIER: u64 = 0xc6a4_a793_5bd1_e995;
const SHIFT: u32 = 47;
// The seed the pinned C++ standard library gives std::hash of a byte string.
const SEED: u64 = 0xc70f_6907;

/// MurmurHash64A of `bytes`, every byte included, with `SEED`.
#[inline]
pub fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut hash = SEED ^ (bytes.len() as u64).wrapping_mul(MULTIPLIER);
    let (blocks, tail) = bytes.as_chunks::<8>();
    for block in blocks {
        let mut mixed = u64::from_le_bytes(*block).wrapping_mul(MULTIPLIER);
        mixed ^= mixed >> SHIFT;
        mixed = mixed.wrapping_mul(MULTIPLIER);
        hash = (hash ^ mixed).wrapping_mul(MULTIPLIER);
    }
    if !tail.is_empty() {
        hash = (hash ^ tail_value(tail)).wrapping_mul(MULTIPLIER);
    }
    hash ^= hash >> SHIFT;
    hash = hash.wrapping_mul(MULTIPLIER);
    hash ^ (hash >> SHIFT)
}

/// The one to seven bytes of `tail` as a little-endian integer, read with at
/// most three loads instead of one per byte.
fn tail_value(tail: &[u8]) -> u64 {
    let length = tail.len();
    if let (Some(low), Some(high)) = (tail.first_chunk::<4>(), tail.last_chunk::<4>()) {
        // Four to seven bytes: the first four and the last four, which overlap
        // below eight bytes; overlapping bytes land in the same positions.
        u64::from(u32::from_le_bytes(*low))
            | (u64::from(u32::from_le_bytes(*high)) << (8 * (length - 4)))
    } else {
        // One to three bytes: the first, the middle and the last, which
        // coincide for the shorter tails.
        u64::from(tail[0])
            | (u64::from(tail[length / 2]) << (8 * (length / 2)))
            | (u64::from(tail[length - 1]) << (8 * (length - 1)))
    }
}
