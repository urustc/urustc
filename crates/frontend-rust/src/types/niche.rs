//! Niches of the reference's source layout model: the invalid values of
//! a scalar a two-variant enum may encode its field-less variant in. The
//! typer's constant layouts ([`super::constlayout`]) and a source
//! crate's runtime layouts ([`super::layout`]) share them.
//!
//! A `bool` offers 2, then 255 down; a thin reference, a function pointer,
//! a `!null` pattern or a range pattern excluding just zero offers 0
//! once; a range pattern `0..=N` offers its base's maximum down to `N +
//! 1`; one `1..=N` offers 0 before those. Another range pattern's niche is
//! outside the reference's profile.
//!
//! A whole graph's compact model ([`super::compactlayout`]) takes a
//! scalar's invalid values in ascending order as one run instead. Zero
//! comes before that run for an enum that needs one value: core makes an
//! `Option<NonZero<char>>` of a `char`'s bits.

/// The kind of a scalar's niche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NicheKind {
    Bool,
    NonZero,
    /// Valid `0..=N`.
    Below(u128),
    /// Invalid zero and `start..start + count`, to the greatest value.
    ZeroAndRun {
        start: u128,
        count: u128,
    },
    /// Invalid `start..start + count`, taken in order (the compact
    /// model's).
    Run {
        start: u128,
        count: u128,
    },
    Unsupported,
}

impl NicheKind {
    /// The next niche value of a `width`-byte scalar after `used` taken.
    pub fn value(self, width: u8, used: u32) -> Option<u128> {
        let used = u128::from(used);
        match self {
            NicheKind::Bool if used == 0 => Some(2),
            NicheKind::Bool => (used < 254).then(|| 256 - used),
            NicheKind::NonZero => (used == 0).then_some(0),
            NicheKind::Below(n) => width_mask(width).checked_sub(used).filter(|&v| v > n),
            NicheKind::ZeroAndRun { .. } if used == 0 => Some(0),
            NicheKind::ZeroAndRun { start, count } => {
                (used <= count).then(|| start + (count - used))
            }
            NicheKind::Run { start, count } => (used < count).then(|| start + used),
            NicheKind::Unsupported => None,
        }
    }

    /// The kind of a `width`-byte scalar's niche in the compact model,
    /// whose values are consecutive.
    pub fn compact(self, width: u8) -> Option<NicheKind> {
        let (start, count) = match self {
            NicheKind::Bool => (2, 254),
            NicheKind::Below(n) => (n + 1, width_mask(width) - n),
            NicheKind::NonZero | NicheKind::ZeroAndRun { .. } | NicheKind::Run { .. } => {
                return Some(self);
            }
            NicheKind::Unsupported => return None,
        };
        (count != 0).then_some(NicheKind::Run { start, count })
    }

    /// How many consecutive values a compact kind has left after `used`.
    pub fn available(self, used: u32) -> u128 {
        let used = u128::from(used);
        match self {
            NicheKind::NonZero => u128::from(used == 0),
            NicheKind::ZeroAndRun { count, .. } => (count + 1).saturating_sub(used),
            NicheKind::Run { count, .. } => count.saturating_sub(used),
            _ => 0,
        }
    }
}

/// The all-ones value of `width` bytes.
pub fn width_mask(width: u8) -> u128 {
    match width {
        16.. => u128::MAX,
        w => (1u128 << (8 * u32::from(w))) - 1,
    }
}

/// The niche of a range pattern over a `width`-byte base: its valid
/// values in unsigned bits, merged.
pub fn range_niche(ranges: &[(u128, u128)], width: u8) -> Option<NicheKind> {
    let max = width_mask(width);
    let mut valid = Vec::with_capacity(ranges.len() * 2);
    for &(lo, hi) in ranges {
        let (lo, hi) = (lo & max, hi & max);
        match lo <= hi {
            true => valid.push((lo, hi)),
            false => valid.extend([(lo, max), (0, hi)]),
        }
    }
    valid.sort_unstable();
    let mut merged: Vec<(u128, u128)> = Vec::with_capacity(valid.len());
    for (lo, hi) in valid {
        match merged.last_mut() {
            Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    match merged[..] {
        [(0, hi)] if hi == max => None,
        [(1, hi)] if hi == max => Some(NicheKind::NonZero),
        [(0, n)] => Some(NicheKind::Below(n)),
        [(1, n)] => Some(NicheKind::ZeroAndRun {
            start: n + 1,
            count: max - n,
        }),
        _ => Some(NicheKind::Unsupported),
    }
}
