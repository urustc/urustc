//! Byte-precise views of constant values: windows and splices.
//!
//! A value's writes are disjoint ([`Write`]: scalars, relocations and runs
//! of uninitialized bytes). A union lets a read or a store cover part of a
//! write: a `u8` field over a stored `u32`, or a wide field over a narrow
//! one's uninitialized tail. A window keeps the bytes of each write inside
//! it, and a splice keeps those outside it: a scalar is cut into its
//! nonzero bytes, a run of uninitialized bytes into the part inside, and a
//! relocation into a fragment (a raw transfer of a pointer's bytes);
//! consecutive fragments of one pointer in order join, and a whole
//! pointer's are its relocation again. In a sorted value only the write
//! before a window's first can straddle its start, so a window or splice
//! costs a binary search plus the writes it covers.

use super::constvalue::Value;
use super::data::Write;

/// The writes covering bytes `[from, to)` of `w` (which covers them),
/// pushed to `out`.
fn piece(w: &Write, from: u64, to: u64, out: &mut Vec<Write>) -> Option<()> {
    if from == w.offset && to == w.offset + w.width() {
        out.push(*w);
        return Some(());
    }
    if w.is_uninit() {
        out.push(Write::uninit(from, to - from));
        return Some(());
    }
    if w.pointer_bytes().is_some() {
        out.push(w.fragment(from, from - w.offset, to - from));
        return Some(());
    }
    for at in from..to {
        let bits = (w.bits >> (8 * (at - w.offset))) & 0xff;
        if bits != 0 {
            out.push(Write {
                offset: at,
                bytes: 1,
                bits,
            });
        }
    }
    Some(())
}

/// Bytes `[offset, offset + size)` of sorted `writes`, relative to
/// `offset`; `None` when it cuts a relocation.
pub(super) fn window(writes: &[Write], offset: u64, size: u64) -> Option<Vec<Write>> {
    let end = offset + size;
    let lo = writes.partition_point(|w| w.offset < offset);
    let hi = writes.partition_point(|w| w.offset < end);
    let mut out = Vec::new();
    for w in &writes[lo.saturating_sub(1)..hi] {
        let (from, to) = (w.offset.max(offset), (w.offset + w.width()).min(end));
        if from < to {
            piece(w, from, to, &mut out)?;
        }
    }
    for w in &mut out {
        w.offset -= offset;
    }
    if out.iter().any(|w| w.bytes == super::data::FRAGMENT) {
        out.sort_unstable_by_key(|w| w.offset);
        join(&mut out, 0, usize::MAX);
    }
    Some(out)
}

/// [`window`] as a value: most are a scalar or a pointer, one write alone.
pub(super) fn part(writes: &[Write], offset: u64, size: u64) -> Option<Value> {
    let at = writes.partition_point(|w| w.offset < offset);
    if let Some(w) = writes.get(at)
        && w.offset == offset
        && w.width() == size
        && size != 0
    {
        return Some(Value::one(Write { offset: 0, ..*w }));
    }
    window(writes, offset, size).map(Value::new)
}

/// Joins the consecutive fragments of one pointer among sorted
/// `writes[lo..hi]`.
fn join(writes: &mut Vec<Write>, lo: usize, hi: usize) {
    let hi = hi.min(writes.len());
    let mut joined: Vec<Write> = Vec::with_capacity(hi - lo);
    for w in writes.drain(lo..hi) {
        match joined.last().and_then(|last| last.joined(&w)) {
            Some(both) => *joined.last_mut().expect("a last write") = both,
            None => joined.push(w),
        }
    }
    writes.splice(lo..lo, joined);
}

/// Replaces bytes `[offset, offset + size)` of sorted `writes` with
/// `stored` (relative to `offset`), keeping them sorted; `None` when it
/// cuts a relocation.
pub(super) fn splice(
    writes: &mut Vec<Write>,
    offset: u64,
    size: u64,
    stored: &[Write],
) -> Option<()> {
    let end = offset + size;
    let mut lo = writes.partition_point(|w| w.offset < offset);
    let hi = writes.partition_point(|w| w.offset < end);
    let mut new = Vec::with_capacity(stored.len() + 2);
    let mut tail = Vec::new();
    if lo > 0 && writes[lo - 1].offset + writes[lo - 1].width() > offset {
        lo -= 1;
    }
    for w in &writes[lo..hi] {
        let to = w.offset + w.width();
        if w.offset < offset {
            piece(w, w.offset, offset, &mut new)?;
        }
        if to > end {
            piece(w, end.max(w.offset), to, &mut tail)?;
        }
    }
    let first = new.len();
    new.extend(stored.iter().map(|w| Write {
        offset: w.offset + offset,
        ..*w
    }));
    new[first..].sort_unstable_by_key(|w| w.offset);
    new.append(&mut tail);
    let count = new.len();
    let fragments = new.iter().any(|w| w.bytes == super::data::FRAGMENT);
    writes.splice(lo..hi, new);
    // Fragments join their neighbours'.
    if fragments {
        join(writes, lo.saturating_sub(1), lo + count + 1);
    }
    Some(())
}

/// The bits of scalar value `writes` (little-endian), or `None` when one
/// of its bytes is uninitialized.
pub(super) fn scalar_bits(writes: &[Write]) -> Option<u128> {
    if let [w] = writes
        && w.offset == 0
        && !w.is_uninit()
    {
        return Some(w.bits);
    }
    let mut bits = 0u128;
    for w in writes {
        if w.is_uninit() {
            return None;
        }
        if w.offset < 16 {
            bits |= w.bits << (8 * w.offset);
        }
    }
    Some(bits)
}

#[cfg(test)]
mod tests {
    use super::{Write, scalar_bits, splice, window};
    use crate::configuration::Platform;

    fn scalar(offset: u64, bytes: u8, bits: u128) -> Write {
        Write {
            offset,
            bytes,
            bits,
        }
    }

    #[test]
    fn narrow_store_keeps_the_wide_scalars_other_bytes() {
        let mut writes = vec![scalar(0, 4, 0x1234_5678)];
        splice(&mut writes, 0, 1, &[scalar(0, 1, 5)]).expect("no relocation");
        let read = window(&writes, 0, 4).expect("no relocation");
        assert_eq!(scalar_bits(&read), Some(0x1234_5605));
    }

    #[test]
    fn wide_read_of_a_narrow_field_sees_its_uninitialized_tail() {
        let writes = vec![scalar(0, 1, 7), Write::uninit(1, 7)];
        let read = window(&writes, 4, 4).expect("no relocation");
        assert_eq!(scalar_bits(&read), None);
        assert_eq!(scalar_bits(&window(&writes, 0, 1).expect("bytes")), Some(7));
    }

    #[test]
    fn a_pointers_halves_rejoin_in_order() {
        let pointer = Write::reloc(0, 3, 16, Platform::X86_64Linux);
        let mut writes = vec![pointer];
        splice(&mut writes, 0, 4, &[]).expect("a fragment");
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0].pointer_bytes(), Some((4, 4)));
        let low = window(&[pointer], 0, 4).expect("a fragment");
        splice(&mut writes, 0, 4, &low).expect("joined");
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0].target(), Some((3, 16)));
    }

    #[test]
    fn a_pointer_of_four_bytes_leaves_the_next_word_alone() {
        let pointer = Write::reloc(0, 3, 16, Platform::Wasm32Wasi);
        let mut writes = vec![pointer, scalar(4, 4, 9)];
        assert_eq!(pointer.width(), 4);
        splice(&mut writes, 0, 2, &[]).expect("a fragment");
        assert_eq!(writes[0].pointer_bytes(), Some((2, 2)));
        let low = window(&[pointer], 0, 2).expect("a fragment");
        splice(&mut writes, 0, 2, &low).expect("joined");
        assert_eq!(writes, vec![pointer, scalar(4, 4, 9)]);
    }

    #[test]
    fn swapped_halves_stay_fragments() {
        let pointer = Write::reloc(0, 3, 16, Platform::X86_64Linux);
        let (low, high) = (
            window(&[pointer], 0, 4).expect("low"),
            window(&[pointer], 4, 4).expect("high"),
        );
        let mut writes = Vec::new();
        splice(&mut writes, 0, 4, &high).expect("stored");
        splice(&mut writes, 4, 4, &low).expect("stored");
        assert_eq!(writes.len(), 2);
        assert!(
            writes
                .iter()
                .all(|w| w.target().is_none() && w.pointer_bytes().is_some())
        );
    }

    #[test]
    fn store_inside_an_uninitialized_run_splits_it() {
        let mut writes = vec![Write::uninit(0, 8)];
        splice(&mut writes, 2, 2, &[scalar(0, 2, 0x0101)]).expect("no relocation");
        let widths: Vec<(u64, u64)> = writes.iter().map(|w| (w.offset, w.width())).collect();
        assert_eq!(widths, vec![(0, 2), (2, 2), (4, 4)]);
    }
}
