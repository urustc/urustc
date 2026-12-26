//! The CPU clock, the counter of instructions, and the checksums of results.

use std::any::Any;

#[cfg_attr(target_os = "wasi", path = "clock/wasi.rs")]
#[cfg_attr(not(target_os = "wasi"), path = "clock/linux.rs")]
mod clock;

pub use clock::{Counter, cpu_time};

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x100_0000_01b3;

fn fnv_update(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |acc, &byte| (acc ^ u64::from(byte)).wrapping_mul(FNV_PRIME))
}

/// FNV-1a checksum over a borrowed byte slice, independent of standard library Hasher internals.
pub fn checksum_bytes(bytes: &[u8]) -> u64 {
    fnv_update(FNV_OFFSET, bytes)
}

fn tagged_bytes(tag: u8, bytes: &[u8]) -> u64 {
    let seeded = fnv_update(FNV_OFFSET, &[tag]);
    fnv_update(seeded, bytes)
}

/// Safe, type-directed checksum for owned `'static` benchmark results via `Any::downcast_ref`.
///
/// Returns `None` for opaque or unrecognized types; callers with borrowed or custom results
/// should register an explicit comparator via `BenchmarkGroup::register_benchmark_checked`.
pub fn checksum_any(result: &dyn Any) -> Option<u64> {
    if let Some(bytes) = result.downcast_ref::<Vec<u8>>() {
        return Some(checksum_bytes(bytes));
    }
    if let Some(text) = result.downcast_ref::<String>() {
        return Some(checksum_bytes(text.as_bytes()));
    }
    if let Some(bytes) = result.downcast_ref::<&'static [u8]>() {
        return Some(checksum_bytes(bytes));
    }
    if let Some(text) = result.downcast_ref::<&'static str>() {
        return Some(checksum_bytes(text.as_bytes()));
    }
    if let Some(bytes) = result.downcast_ref::<Box<[u8]>>() {
        return Some(checksum_bytes(bytes));
    }
    if let Some(text) = result.downcast_ref::<Box<str>>() {
        return Some(checksum_bytes(text.as_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<u64>() {
        return Some(n);
    }
    if let Some(&n) = result.downcast_ref::<usize>() {
        return Some(n as u64);
    }
    if let Some(&n) = result.downcast_ref::<u8>() {
        return Some(tagged_bytes(1, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<u16>() {
        return Some(tagged_bytes(2, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<u32>() {
        return Some(tagged_bytes(3, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<u128>() {
        return Some(tagged_bytes(4, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<i8>() {
        return Some(tagged_bytes(5, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<i16>() {
        return Some(tagged_bytes(6, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<i32>() {
        return Some(tagged_bytes(7, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<i64>() {
        return Some(tagged_bytes(8, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<i128>() {
        return Some(tagged_bytes(9, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<isize>() {
        return Some(tagged_bytes(10, &(n as i64).to_le_bytes()));
    }
    if let Some(&b) = result.downcast_ref::<bool>() {
        return Some(tagged_bytes(11, &[u8::from(b)]));
    }
    if let Some(&f) = result.downcast_ref::<f32>() {
        return Some(tagged_bytes(12, &f.to_bits().to_le_bytes()));
    }
    if let Some(&f) = result.downcast_ref::<f64>() {
        return Some(tagged_bytes(13, &f.to_bits().to_le_bytes()));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{checksum_any, checksum_bytes};

    #[test]
    fn custom_types_with_std_short_names_are_not_confused() {
        #[allow(dead_code)]
        struct String(std::vec::Vec<u8>);
        #[allow(dead_code)]
        struct Vec<T>(T);
        #[allow(non_camel_case_types, dead_code)]
        struct u64(usize);

        assert_eq!(checksum_any(&String(b"abc".to_vec())), None);
        assert_eq!(checksum_any(&Vec(123u8)), None);
        assert_eq!(checksum_any(&u64(42)), None);
    }

    #[test]
    fn borrowed_bytes_and_owned_bytes_match() {
        let local = std::string::String::from("hello world");
        let borrowed: &[u8] = local.as_bytes();
        assert_eq!(checksum_bytes(borrowed), checksum_any(&local).unwrap());
        assert_eq!(checksum_bytes(borrowed), checksum_any(&local.clone().into_bytes()).unwrap());
        assert_eq!(checksum_bytes(b"hello world"), checksum_any(&"hello world").unwrap());
        assert_eq!(checksum_bytes(b"hello world"), checksum_any(&(&b"hello world"[..])).unwrap());
    }

    #[test]
    fn numeric_widths_and_floats_are_checksummed_safely() {
        assert_eq!(checksum_any(&42u64), Some(42));
        assert_eq!(checksum_any(&42usize), Some(42));
        assert!(checksum_any(&7u8).is_some());
        assert!(checksum_any(&7u16).is_some());
        assert!(checksum_any(&7u32).is_some());
        assert!(checksum_any(&7u128).is_some());
        assert!(checksum_any(&-7i8).is_some());
        assert!(checksum_any(&-7i16).is_some());
        assert!(checksum_any(&-7i32).is_some());
        assert!(checksum_any(&-7i64).is_some());
        assert!(checksum_any(&-7i128).is_some());
        assert!(checksum_any(&-7isize).is_some());
        assert!(checksum_any(&true).is_some());
        assert_ne!(checksum_any(&true), checksum_any(&false));
        assert_ne!(checksum_any(&7u8), checksum_any(&7u16));
        assert_ne!(checksum_any(&7u32), checksum_any(&7i32));
        assert_ne!(checksum_any(&1.5f32), checksum_any(&2.5f32));
        assert_ne!(checksum_any(&1.5f64), checksum_any(&2.5f64));
        assert_eq!(checksum_any(&()), None);
    }
}
