//! Translation of dev/src/machine/constant_division.h.

pub struct UnsignedMagic {
    pub multiplier: u64,
    pub shift: u32,
    pub add: bool,
}
pub struct SignedMagic {
    pub multiplier: i64,
    pub shift: u32,
}
pub struct WordMagic {
    pub multiplier: u64,
    pub shift: u32,
}

pub fn word_magic(d: u64, precision: u32) -> WordMagic {
    let mut bits = 0;
    while (1u64 << bits) < d {
        bits += 1;
    }
    let power = 32 + bits;
    let mut low = (1u64 << power) / d;
    let mut high = ((1u64 << power) + (1u64 << (power - precision))) / d;
    let mut post = bits;
    while post > 0 && (low >> 1) < (high >> 1) {
        low >>= 1;
        high >>= 1;
        post -= 1;
    }
    WordMagic {
        multiplier: high,
        shift: 32 + post,
    }
}
pub fn unsigned_magic<const BITS: u32>(d: u64) -> UnsignedMagic {
    let top = 1u64 << (BITS - 1);
    let mask = (top - 1) | top;
    let mut magic = UnsignedMagic {
        multiplier: 0,
        shift: 0,
        add: false,
    };
    let nc = mask - (0u64.wrapping_sub(d) & mask) % d;
    let mut p = BITS - 1;
    let mut q1 = top / nc;
    let mut r1 = top - q1 * nc;
    let mut q2 = (top - 1) / d;
    let mut r2 = (top - 1) - q2 * d;
    let mut delta: u64;
    loop {
        p += 1;
        if r1 >= nc - r1 {
            q1 = 2u64.wrapping_mul(q1).wrapping_add(1) & mask;
            r1 = 2u64.wrapping_mul(r1).wrapping_sub(nc);
        } else {
            q1 = 2u64.wrapping_mul(q1) & mask;
            r1 = 2u64.wrapping_mul(r1);
        }
        if r2.wrapping_add(1) >= d - r2 {
            if q2 >= top - 1 {
                magic.add = true;
            }
            q2 = 2u64.wrapping_mul(q2).wrapping_add(1) & mask;
            r2 = 2u64.wrapping_mul(r2).wrapping_add(1).wrapping_sub(d);
        } else {
            if q2 >= top {
                magic.add = true;
            }
            q2 = 2u64.wrapping_mul(q2) & mask;
            r2 = 2u64.wrapping_mul(r2).wrapping_add(1);
        }
        delta = d - 1 - r2;
        if !(p < 2 * BITS && (q1 < delta || (q1 == delta && r1 == 0))) {
            break;
        }
    }
    magic.multiplier = q2.wrapping_add(1) & mask;
    magic.shift = p - BITS;
    magic
}
pub fn narrow_unsigned_magic(d: u64, bits: u32) -> UnsignedMagic {
    let log = 64 - (d - 1).leading_zeros();
    let mut magic = UnsignedMagic {
        multiplier: 0,
        shift: log,
        add: false,
    };
    let low = (1u128 << (64 + log)) / u128::from(d);
    let high = ((1u128 << (64 + log)) + (1u128 << (64 + log - bits))) / u128::from(d);
    let mut lo = low;
    let mut hi = high;
    while magic.shift > 0 && lo >> 1 < hi >> 1 {
        lo >>= 1;
        hi >>= 1;
        magic.shift -= 1;
    }
    magic.multiplier = hi as u64;
    magic
}
pub fn signed_magic<const BITS: u32>(d: i64) -> SignedMagic {
    let top = 1u64 << (BITS - 1);
    let ad = if d < 0 {
        0u64.wrapping_sub(d as u64)
    } else {
        d as u64
    };
    let t = top + u64::from(d < 0);
    let anc = t - 1 - t % ad;
    let mut p = BITS - 1;
    let mut q1 = top / anc;
    let mut r1 = top - q1 * anc;
    let mut q2 = top / ad;
    let mut r2 = top - q2 * ad;
    let mut delta: u64;
    loop {
        p += 1;
        q1 = 2u64.wrapping_mul(q1);
        r1 = 2u64.wrapping_mul(r1);
        if r1 >= anc {
            q1 = q1.wrapping_add(1);
            r1 -= anc;
        }
        q2 = 2u64.wrapping_mul(q2);
        r2 = 2u64.wrapping_mul(r2);
        if r2 >= ad {
            q2 = q2.wrapping_add(1);
            r2 -= ad;
        }
        delta = ad - r2;
        if !(q1 < delta || (q1 == delta && r1 == 0)) {
            break;
        }
    }
    let raw = if d < 0 {
        0u64.wrapping_sub(q2.wrapping_add(1))
    } else {
        q2.wrapping_add(1)
    };
    let multiplier = if BITS == 32 {
        i64::from(raw as i32)
    } else {
        raw as i64
    };
    SignedMagic {
        multiplier,
        shift: p - BITS,
    }
}
