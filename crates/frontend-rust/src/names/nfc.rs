//! Unicode NFC normalization of identifiers (Unicode 17.0.0).
//!
//! Identifiers are almost always ASCII, which is already normalized; the
//! caller checks that first. Other text is fully decomposed, put in
//! canonical order and recomposed with the primary composites, following
//! UAX #15. Hangul syllables are handled algorithmically.

use super::nfc_tables::{CLASSES, COMPOSITE, DECOMPOSED, FIRST, PARTS, PLACES, SECOND};

const S_BASE: u32 = 0xAC00;
const L_BASE: u32 = 0x1100;
const V_BASE: u32 = 0x1161;
const T_BASE: u32 = 0x11A7;
const L_COUNT: u32 = 19;
const V_COUNT: u32 = 21;
const T_COUNT: u32 = 28;
const N_COUNT: u32 = V_COUNT * T_COUNT;
const S_COUNT: u32 = L_COUNT * N_COUNT;

fn combining_class(c: u32) -> u8 {
    if c < 0x300 {
        return 0;
    }
    match CLASSES.binary_search_by(|&entry| (entry >> 8).cmp(&c)) {
        Ok(at) => (CLASSES[at] & 0xff) as u8,
        Err(_) => 0,
    }
}

fn decompose(c: u32, out: &mut Vec<u32>) {
    if (S_BASE..S_BASE + S_COUNT).contains(&c) {
        let index = c - S_BASE;
        out.push(L_BASE + index / N_COUNT);
        out.push(V_BASE + (index % N_COUNT) / T_COUNT);
        let t = index % T_COUNT;
        if t != 0 {
            out.push(T_BASE + t);
        }
        return;
    }
    if c >= 0xC0
        && let Ok(at) = DECOMPOSED.binary_search(&c)
    {
        let packed = PLACES[at];
        let start = (packed >> 8) as usize;
        out.extend_from_slice(&PARTS[start..start + (packed & 0xff) as usize]);
        return;
    }
    out.push(c);
}

fn compose(a: u32, b: u32) -> Option<u32> {
    if (L_BASE..L_BASE + L_COUNT).contains(&a) && (V_BASE..V_BASE + V_COUNT).contains(&b) {
        return Some(S_BASE + ((a - L_BASE) * V_COUNT + (b - V_BASE)) * T_COUNT);
    }
    if (S_BASE..S_BASE + S_COUNT).contains(&a)
        && (a - S_BASE).is_multiple_of(T_COUNT)
        && (T_BASE + 1..T_BASE + T_COUNT).contains(&b)
    {
        return Some(a + (b - T_BASE));
    }
    let start = FIRST.partition_point(|&first| first < a);
    let count = FIRST[start..].partition_point(|&first| first == a);
    let at = SECOND[start..start + count].binary_search(&b).ok()?;
    Some(COMPOSITE[start + at])
}

/// The NFC form of identifier text `text` (rustc's `nfc_normalize`,
/// which every identifier and lifetime symbol goes through); ASCII text is
/// borrowed.
pub fn normalized(text: &str) -> std::borrow::Cow<'_, str> {
    if text.is_ascii() {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = Vec::with_capacity(text.len());
    normalize_into(text, &mut out, &mut Vec::new());
    match String::from_utf8(out) {
        Ok(out) if out != text => std::borrow::Cow::Owned(out),
        _ => std::borrow::Cow::Borrowed(text),
    }
}

/// Appends the NFC form of `text` to `out`, using `scratch` for the
/// decomposed code points.
pub fn normalize_into(text: &str, out: &mut Vec<u8>, scratch: &mut Vec<u32>) {
    scratch.clear();
    for c in text.chars() {
        decompose(c as u32, scratch);
    }
    // Canonical ordering: a stable insertion sort of each run of
    // nonstarters by combining class.
    let mut i = 1;
    while i < scratch.len() {
        let class = combining_class(scratch[i]);
        if class != 0 {
            let mut j = i;
            while j > 0 {
                let before = combining_class(scratch[j - 1]);
                if before == 0 || before <= class {
                    break;
                }
                scratch.swap(j - 1, j);
                j -= 1;
            }
        }
        i += 1;
    }
    // Recomposition in place.
    let mut write = 0;
    let mut starter: Option<usize> = None;
    let mut last_class: Option<u8> = None;
    for read in 0..scratch.len() {
        let c = scratch[read];
        let class = combining_class(c);
        if let Some(at) = starter
            && last_class.is_none_or(|last| last < class)
            && let Some(composite) = compose(scratch[at], c)
        {
            scratch[at] = composite;
            continue;
        }
        if class == 0 {
            starter = Some(write);
            last_class = None;
        } else {
            last_class = Some(class);
        }
        scratch[write] = c;
        write += 1;
    }
    for &c in &scratch[..write] {
        let c = char::from_u32(c).expect("normalization yields scalar values");
        let mut buf = [0; 4];
        out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nfc(text: &str) -> String {
        let mut out = Vec::new();
        normalize_into(text, &mut out, &mut Vec::new());
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn composes_canonical_sequences() {
        assert_eq!(nfc("cafe\u{301}"), "caf\u{e9}");
        assert_eq!(nfc("caf\u{e9}"), "caf\u{e9}");
        assert_eq!(nfc("\u{1100}\u{1161}\u{11a8}"), "\u{ac01}");
        assert_eq!(nfc("\u{ac00}\u{11a8}"), "\u{ac01}");
        // Reordering: dot below (220) before dot above (230).
        assert_eq!(nfc("q\u{307}\u{323}"), "q\u{323}\u{307}");
        assert_eq!(nfc("s\u{307}\u{323}"), "\u{1e69}");
        // A composition exclusion stays decomposed.
        assert_eq!(nfc("\u{958}"), "\u{915}\u{93c}");
        // Singletons map to their canonical form.
        assert_eq!(nfc("\u{212b}"), "\u{c5}");
        assert_eq!(super::super::nfc_tables::UNICODE_VERSION, (17, 0, 0));
    }
}
