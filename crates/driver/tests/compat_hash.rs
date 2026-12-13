// SPDX-License-Identifier: Apache-2.0

//! The byte hash (MurmurHash64A with the host std::hash seed) and the
//! bucket-count list.
use std::hash::{Hash, Hasher};
use urc_driver::compat::hash_map::{CppHasher, MapKey, PathKey};
use urc_driver::compat::prime_rehash::PRIMES;

const VECTORS: &[(&[u8], u64)] = &[
    (b"", 0x553e93901e462a6e),
    (b"a", 0x454ddee488c1ed6b),
    (b"ab", 0x4c4da6cd289c737b),
    (b"abc", 0x32d82bf8ed3dba39),
    (b"abcdefg", 0xdeee6830a3af82af),
    (b"abcdefgh", 0x783db3e38db898bb),
    (b"abcdefghi", 0xb4ec9257851c8aaf),
    (b"hello world", 0x4d6686d362067ff9),
    (b"KW_ALIGNAS", 0x36938181ab85b46b),
    (b"alignas", 0xcd9bffd51ec99e6f),
    (b"/usr/include/stdio.h", 0x52a020e59ee0b59b),
    (b"\0", 0x6d09ee26d5863619),
    (b"\0\0\0\0\0\0\0\0", 0xf457bd22cac02869),
    (
        b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10",
        0x7c3026daef20c1c3,
    ),
    (b"\xff\xff\xff\xff\xff\xff\xff\xff\xff", 0x202e8d899f747c19),
];

/// An independent, byte-at-a-time MurmurHash64A, written from the published
/// definition, with the seed 0xC70F6907.
fn reference(bytes: &[u8]) -> u64 {
    const M: u64 = 0xC6A4A7935BD1E995;
    let mut h = 0xC70F6907u64 ^ (bytes.len() as u64).wrapping_mul(M);
    let blocks = bytes.len() / 8;
    for j in 0..blocks {
        let mut k = 0u64;
        for i in 0..8 {
            k |= (bytes[8 * j + i] as u64) << (8 * i);
        }
        k = k.wrapping_mul(M);
        k ^= k >> 47;
        k = k.wrapping_mul(M);
        h ^= k;
        h = h.wrapping_mul(M);
    }
    let rest = &bytes[8 * blocks..];
    if !rest.is_empty() {
        let mut t = 0u64;
        for (i, &byte) in rest.iter().enumerate() {
            t |= (byte as u64) << (8 * i);
        }
        h ^= t;
        h = h.wrapping_mul(M);
    }
    h ^= h >> 47;
    h = h.wrapping_mul(M);
    h ^ (h >> 47)
}

fn hasher_hash(bytes: &[u8]) -> u64 {
    let mut hasher = CppHasher::default();
    hasher.write(bytes);
    hasher.finish()
}

#[test]
fn hash_test_vectors() {
    for &(input, expected) in VECTORS {
        assert_eq!(PathKey::key_hash(input), expected, "{input:?}");
        assert_eq!(hasher_hash(input), expected, "{input:?}");
        assert_eq!(reference(input), expected, "{input:?}");
    }
}

#[test]
fn hash_matches_the_reference_at_every_length_and_offset() {
    let pattern: Vec<u8> = (0..300u32)
        .map(|i| (i.wrapping_mul(167) ^ (i >> 3)) as u8)
        .collect();
    for length in 0..=17 {
        let bytes = &pattern[..length];
        assert_eq!(
            PathKey::key_hash(bytes),
            reference(bytes),
            "length {length}"
        );
    }
    // Every alignment of the input and lengths up to a few blocks.
    for start in 0..8 {
        for length in 0..=64 {
            let bytes = &pattern[start..start + length];
            assert_eq!(PathKey::key_hash(bytes), reference(bytes));
            assert_eq!(hasher_hash(bytes), reference(bytes));
        }
    }
    // Embedded zero bytes count, and every tail byte position matters.
    for length in 1..=16 {
        for position in 0..length {
            let mut bytes = vec![0u8; length];
            bytes[position] = 0x80;
            assert_eq!(PathKey::key_hash(&bytes), reference(&bytes));
            assert_ne!(
                PathKey::key_hash(&bytes),
                PathKey::key_hash(&vec![0u8; length])
            );
        }
    }
}

#[test]
fn hasher_writes_replace_the_state() {
    assert_eq!(CppHasher::default().finish(), 0);
    let mut hasher = CppHasher::default();
    hasher.write(b"first");
    hasher.write(b"abc");
    assert_eq!(hasher.finish(), 0x32d82bf8ed3dba39);
    hasher.write_u64(0x1234_5678_9abc_def0);
    assert_eq!(hasher.finish(), 0x1234_5678_9abc_def0);
    hasher.write(b"");
    assert_eq!(hasher.finish(), 0x553e93901e462a6e);

    // The default write_usize hashes the native byte image, which the slice
    // bytes then replace: hashing a slice through Hash gives H(slice).
    let mut hasher = CppHasher::default();
    b"hello world"[..].hash(&mut hasher);
    assert_eq!(hasher.finish(), 0x4d6686d362067ff9);
    let mut hasher = CppHasher::default();
    hasher.write_usize(7);
    assert_eq!(hasher.finish(), reference(&7usize.to_ne_bytes()));
    let mut hasher = CppHasher::default();
    hasher.write_u32(0x0403_0201);
    assert_eq!(hasher.finish(), reference(&[1, 2, 3, 4]));
    let mut hasher = CppHasher::default();
    99u64.hash(&mut hasher);
    assert_eq!(hasher.finish(), 99);
}

#[test]
fn integer_keys_hash_to_themselves() {
    for value in [0u64, 1, 13, u64::MAX] {
        assert_eq!(<u64 as MapKey>::key_hash(&value), value);
        assert!(<u64 as MapKey>::key_equal(&value, &value));
        assert!(!<u64 as MapKey>::key_equal(&value, &value.wrapping_add(1)));
        assert_eq!(<u64 as MapKey>::copy_key(&value).unwrap(), value);
    }
    assert_eq!(<u64 as MapKey>::SMALL, 0);
    assert_eq!(<PathKey as MapKey>::SMALL, 20);
    let key = <PathKey as MapKey>::copy_key(b"a\0b").unwrap();
    assert_eq!(key.view(), b"a\0b");
    assert!(PathKey::key_equal(b"a\0b", key.view()));
    assert!(!PathKey::key_equal(b"a\0b", b"a\0c"));
    assert!(!PathKey::key_equal(b"a", b"a\0"));
}

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    for p in BASES {
        if n.is_multiple_of(p) {
            return n == p;
        }
    }
    let multiply = |a: u64, b: u64| ((a as u128 * b as u128) % n as u128) as u64;
    let power = |mut base: u64, mut exponent: u64| {
        let mut result = 1u64;
        while exponent > 0 {
            if exponent & 1 == 1 {
                result = multiply(result, base);
            }
            base = multiply(base, base);
            exponent >>= 1;
        }
        result
    };
    let (mut d, mut s) = (n - 1, 0);
    while d % 2 == 0 {
        d /= 2;
        s += 1;
    }
    'bases: for a in BASES {
        let mut x = power(a, d);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = multiply(x, x);
            if x == n - 1 {
                continue 'bases;
            }
        }
        return false;
    }
    true
}

/// SHA-256 (FIPS 180-4) of `message`.
fn sha256(message: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut padded = message.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&((message.len() as u64) * 8).to_be_bytes());
    for chunk in padded.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[4 * i..4 * i + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choose = (e & f) ^ (!e & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(choose)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(majority);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (word, add) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *word = word.wrapping_add(add);
        }
    }
    let mut digest = [0u8; 32];
    for (i, word) in state.iter().enumerate() {
        digest[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
    }
    digest
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn sha256_known_answers() {
    assert_eq!(
        hex(&sha256(b"")),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        hex(&sha256(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn prime_list_contents() {
    assert_eq!(PRIMES.len(), 305);
    assert!(PRIMES[..304].windows(2).all(|pair| pair[0] < pair[1]));
    assert!(PRIMES[..304].iter().all(|&prime| is_prime(prime as u64)));
    assert_eq!(PRIMES[303], 18_446_744_073_709_551_557);
    assert_eq!(PRIMES[303] as u128, (1u128 << 64) - 59);
    assert_eq!(PRIMES[304], PRIMES[303]);
    let sum: u128 = PRIMES.iter().map(|&prime| prime as u128).sum();
    assert_eq!(sum, 55_340_654_477_044_379_824);
    let text: String = PRIMES.iter().map(|prime| format!("{prime}\n")).collect();
    assert_eq!(
        hex(&sha256(text.as_bytes())),
        "c8597d34092c85f83c9c4389850d421c6f417f2ddf2d55caaf2e472e53760281"
    );
    // The growth sequence of the map starts at 13 and reaches 2^32 - 5.
    assert_eq!(PRIMES[5], 13);
    assert_eq!(PRIMES[255], 4_294_967_291);
}
