//! Translation of dev/src/native/image/macho_signature.cpp.
use crate::compat::{BadAlloc, vector};

// FIPS 180-4, SHA-256. Each code-signature slot hashes one independent page.
const rounds: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn rotate(word: u32, n: u32) -> u32 {
    word.rotate_right(n)
}

fn block(input: &[u8], state: &mut [u32; 8]) {
    let mut w = [0u32; 64];
    for i in 0..16 {
        w[i] = ((input[4 * i] as u32) << 24)
            | ((input[4 * i + 1] as u32) << 16)
            | ((input[4 * i + 2] as u32) << 8)
            | input[4 * i + 3] as u32;
    }
    for i in 16..64 {
        let a = w[i - 15];
        let b = w[i - 2];
        w[i] = w[i - 16]
            .wrapping_add(rotate(a, 7) ^ rotate(a, 18) ^ (a >> 3))
            .wrapping_add(w[i - 7])
            .wrapping_add(rotate(b, 17) ^ rotate(b, 19) ^ (b >> 10));
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for i in 0..64 {
        let t = h
            .wrapping_add(rotate(e, 6) ^ rotate(e, 11) ^ rotate(e, 25))
            .wrapping_add((e & f) ^ (!e & g))
            .wrapping_add(rounds[i])
            .wrapping_add(w[i]);
        let u = (rotate(a, 2) ^ rotate(a, 13) ^ rotate(a, 22))
            .wrapping_add((a & b) ^ (a & c) ^ (b & c));
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(t);
        d = c;
        c = b;
        b = a;
        a = t.wrapping_add(u);
    }
    let result = [a, b, c, d, e, f, g, h];
    for i in 0..8 {
        state[i] = state[i].wrapping_add(result[i]);
    }
}

fn big(out: &mut Vec<u8>, value: u32) -> Result<(), BadAlloc> {
    for shift in [24, 16, 8, 0] {
        vector::push(out, (value >> shift) as u8)?;
    }
    Ok(())
}

fn hash_bytes(input: &[u8], digest: &mut [u8; 32]) {
    let mut state = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let size = input.len();
    let full = size & !63;
    for i in (0..full).step_by(64) {
        block(&input[i..i + 64], &mut state);
    }
    let mut tail = [0u8; 128];
    tail[..size - full].copy_from_slice(&input[full..]);
    tail[size - full] = 0x80;
    let n = if size - full < 56 { 64 } else { 128 };
    for i in 0..8 {
        tail[n - 1 - i] = ((size as u64).wrapping_mul(8) >> (8 * i)) as u8;
    }
    block(&tail[..64], &mut state);
    if n == 128 {
        block(&tail[64..], &mut state);
    }
    let mut at = 0;
    for word in state {
        for shift in [24, 16, 8, 0] {
            digest[at] = (word >> shift) as u8;
            at += 1;
        }
    }
}

pub fn set_macho_uuid(image: &mut [u8], offset: usize) {
    let mut digest = [0; 32];
    hash_bytes(image, &mut digest);
    // RFC 9562 variant, content-derived UUID (version 8).
    digest[6] = (digest[6] & 15) | 0x80;
    digest[8] = (digest[8] & 63) | 0x80;
    image[offset..offset + 16].copy_from_slice(&digest[..16]);
}

pub fn macho_signature_size(limit: u64) -> u64 {
    24 + 96 + (limit.wrapping_add(4095) / 4096) * 32
}

pub fn append_macho_signature(out: &mut Vec<u8>, executable_bytes: u64) -> Result<(), BadAlloc> {
    let limit = out.len() as u32;
    let size = macho_signature_size(u64::from(limit)) as u32;
    let super_blob = [0xfade0cc0, size, 1, 0, 24, 0];
    for word in super_blob {
        big(out, word)?;
    }
    // CS_CodeDirectory v0x20400, CS_ADHOC | CS_LINKER_SIGNED, SHA-256.
    let directory = [
        0xfade0c02,
        size - 24,
        0x20400,
        0x20002,
        96,
        88,
        0,
        limit.wrapping_add(4095) / 4096,
        limit,
        0x2002000c,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        executable_bytes as u32,
        0,
        1,
    ];
    for word in directory {
        big(out, word)?;
    }
    let identifier = b"cppgm\0\0\0";
    vector::insert_copy(out, identifier)?;
    for i in (0..limit as usize).step_by(4096) {
        let mut digest = [0; 32];
        let bytes = 4096.min(limit as usize - i);
        hash_bytes(&out[i..i + bytes], &mut digest);
        vector::insert_copy(out, &digest)?;
    }
    Ok(())
}
