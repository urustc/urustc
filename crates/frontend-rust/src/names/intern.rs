//! Interned semantic names: one shared byte arena with dense IDs.
//!
//! A name is the NFC form of an identifier without its raw prefix (and a
//! lifetime or label without its quote). Its ID is its index in first
//! interning order. Lookup is an open-addressing table of IDs over the
//! arena, so interning an existing name allocates nothing.

use super::nfc;

/// A dense name ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NameId(pub u32);

pub struct Interner {
    /// The names' text, end to end.
    text: String,
    /// Leading sentinel 0 followed by `offsets[i + 1]` = end of name `i`.
    offsets: Vec<u32>,
    /// `(hash32 << 32) | (id + 1)` per slot, 0 when empty; power-of-two len.
    table: Vec<u64>,
    normalized: Vec<u8>,
    scratch: Vec<u32>,
}

#[inline]
fn hash(bytes: &[u8]) -> u64 {
    const K: u64 = 0x51_7c_c1_b7_27_22_0a_95;
    let len = bytes.len();
    let mut h: u64 = (len as u64).wrapping_mul(K);
    let (words, tail) = bytes.as_chunks::<8>();
    for &word in words {
        h = (h.rotate_left(5) ^ u64::from_le_bytes(word)).wrapping_mul(K);
    }
    if !tail.is_empty() {
        let tlen = tail.len();
        let tv = if let (Some(lo), Some(hi)) = (tail.first_chunk::<4>(), tail.last_chunk::<4>()) {
            u64::from(u32::from_le_bytes(*lo))
                | (u64::from(u32::from_le_bytes(*hi)) << (8 * (tlen - 4)))
        } else {
            u64::from(tail[0])
                | (u64::from(tail[tlen / 2]) << (8 * (tlen / 2)))
                | (u64::from(tail[tlen - 1]) << (8 * (tlen - 1)))
        };
        h = (h.rotate_left(5) ^ tv).wrapping_mul(K);
    }
    h ^ (h >> 32)
}

#[inline(always)]
fn eq_bytes(a: &[u8], b: &[u8]) -> bool {
    let len = a.len();
    if len != b.len() {
        return false;
    }
    if len <= 16 {
        if let (Some(a8), Some(b8), Some(a8e), Some(b8e)) = (
            a.first_chunk::<8>(),
            b.first_chunk::<8>(),
            a.last_chunk::<8>(),
            b.last_chunk::<8>(),
        ) {
            return u64::from_ne_bytes(*a8) == u64::from_ne_bytes(*b8)
                && u64::from_ne_bytes(*a8e) == u64::from_ne_bytes(*b8e);
        }
        if let (Some(a4), Some(b4), Some(a4e), Some(b4e)) = (
            a.first_chunk::<4>(),
            b.first_chunk::<4>(),
            a.last_chunk::<4>(),
            b.last_chunk::<4>(),
        ) {
            return u32::from_ne_bytes(*a4) == u32::from_ne_bytes(*b4)
                && u32::from_ne_bytes(*a4e) == u32::from_ne_bytes(*b4e);
        }
    }
    a == b
}

impl Default for Interner {
    fn default() -> Self {
        Self::new()
    }
}

impl Interner {
    pub fn new() -> Interner {
        let mut offsets = Vec::with_capacity(65);
        offsets.push(0);
        Interner {
            text: String::with_capacity(1024),
            offsets,
            table: vec![0; 128],
            normalized: Vec::new(),
            scratch: Vec::new(),
        }
    }

    /// How many names there are.
    #[inline]
    pub fn count(&self) -> usize {
        self.offsets.len() - 1
    }

    /// The bytes of a name, without the UTF-8 check of [`Self::get`]
    /// (hot comparisons against fixed names).
    #[inline]
    pub fn bytes(&self, id: NameId) -> &[u8] {
        let i = id.0 as usize;
        let start = self.offsets[i] as usize;
        let end = self.offsets[i + 1] as usize;
        &self.text.as_bytes()[start..end]
    }

    #[inline]
    pub fn get(&self, id: NameId) -> &str {
        let i = id.0 as usize;
        let start = self.offsets[i] as usize;
        let end = self.offsets[i + 1] as usize;
        &self.text[start..end]
    }

    /// Interns already normalized text.
    #[inline]
    pub fn intern(&mut self, text: &str) -> NameId {
        self.intern_str(text)
    }

    /// Looks up already normalized text without interning it.
    pub fn find(&self, text: &str) -> Option<NameId> {
        let bytes = text.as_bytes();
        let h = hash(bytes);
        let tag = h << 32;
        let mask = self.table.len() - 1;
        let mut slot = h as usize & mask;
        loop {
            let entry = self.table[slot];
            if entry == 0 {
                return None;
            }
            if (entry & 0xffff_ffff_0000_0000) == tag {
                let id = NameId((entry as u32) - 1);
                if eq_bytes(self.bytes(id), bytes) {
                    return Some(id);
                }
            }
            slot = (slot + 1) & mask;
        }
    }

    /// Interns an identifier's spelling: removes a raw prefix and a
    /// leading quote, then normalizes to NFC.
    pub fn intern_ident(&mut self, spelling: &str) -> NameId {
        let text = spelling.strip_prefix('\'').unwrap_or(spelling);
        let text = text.strip_prefix("r#").unwrap_or(text);
        if text.is_ascii() {
            return self.intern_str(text);
        }
        let mut normalized = std::mem::take(&mut self.normalized);
        normalized.clear();
        nfc::normalize_into(text, &mut normalized, &mut self.scratch);
        let s = std::str::from_utf8(&normalized).expect("names are UTF-8");
        let id = self.intern_str(s);
        self.normalized = normalized;
        id
    }

    #[inline]
    fn intern_str(&mut self, text: &str) -> NameId {
        let bytes = text.as_bytes();
        let h = hash(bytes);
        let tag = h << 32;
        let mask = self.table.len() - 1;
        let mut slot = h as usize & mask;
        loop {
            let entry = self.table[slot];
            if entry == 0 {
                break;
            }
            if (entry & 0xffff_ffff_0000_0000) == tag {
                let id = NameId((entry as u32) - 1);
                if eq_bytes(self.bytes(id), bytes) {
                    return id;
                }
            }
            slot = (slot + 1) & mask;
        }
        let id = (self.offsets.len() - 1) as u32;
        self.text.push_str(text);
        self.offsets.push(self.text.len() as u32);
        self.table[slot] = tag | u64::from(id + 1);
        if self.count() * 2 > self.table.len() {
            self.grow();
        }
        NameId(id)
    }

    /// Makes room for `names` more names of `bytes` bytes in all, in one
    /// allocation.
    pub fn reserve_with_bytes(&mut self, names: usize, bytes: usize) {
        self.offsets.reserve(names);
        self.text.reserve(bytes);
        let size = ((self.count() + names) * 2).next_power_of_two();
        if size > self.table.len() {
            self.rehash(size);
        }
    }

    /// Interns the names a provider's table holds end to end in `text`,
    /// each up to its end in `ends`: `None` if an end is none. New names
    /// that follow each other are copied together.
    pub fn intern_table(
        &mut self,
        text: &str,
        first: u32,
        ends: &[[u8; 4]],
    ) -> Option<Vec<NameId>> {
        let mut out = Vec::with_capacity(ends.len());
        let mut at = first as usize;
        if !text.is_ascii() {
            for &end in ends {
                let end = u32::from_le_bytes(end) as usize;
                out.push(self.intern(text.get(at..end)?));
                at = end;
            }
            return Some(out);
        }
        self.reserve_with_bytes(ends.len(), text.len());
        let bytes = text.as_bytes();
        let mask = self.table.len() - 1;
        // The new names' text from here on is not in the arena yet.
        let mut copied = at;
        for &end in ends {
            let end = u32::from_le_bytes(end) as usize;
            let name = bytes.get(at..end)?;
            let h = hash(name);
            let tag = h << 32;
            let mut slot = h as usize & mask;
            let known = loop {
                let entry = self.table[slot];
                if entry == 0 {
                    break None;
                }
                if (entry & 0xffff_ffff_0000_0000) == tag {
                    self.text.push_str(&text[copied..at]);
                    copied = at;
                    let id = NameId((entry as u32) - 1);
                    if self.is(id, name) {
                        break Some(id);
                    }
                }
                slot = (slot + 1) & mask;
            };
            out.push(known.unwrap_or_else(|| {
                let id = self.count() as u32;
                (self.offsets).push((self.text.len() + end - copied) as u32);
                self.table[slot] = tag | u64::from(id + 1);
                NameId(id)
            }));
            if known.is_some() {
                copied = end;
            }
            at = end;
        }
        self.text.push_str(&text[copied..at]);
        Some(out)
    }

    /// Whether `id`'s text is `name` (out of line for the loop that rarely
    /// asks).
    #[inline(never)]
    fn is(&self, id: NameId, name: &[u8]) -> bool {
        eq_bytes(self.bytes(id), name)
    }

    #[cold]
    #[inline(never)]
    fn grow(&mut self) {
        self.rehash(self.table.len() * 2);
    }

    #[cold]
    #[inline(never)]
    fn rehash(&mut self, size: usize) {
        let mut table = vec![0u64; size];
        let mask = size - 1;
        for &entry in &self.table {
            if entry == 0 {
                continue;
            }
            let h32 = (entry >> 32) as usize;
            let mut slot = h32 & mask;
            while table[slot] != 0 {
                slot = (slot + 1) & mask;
            }
            table[slot] = entry;
        }
        self.table = table;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interns_nfc_names_once() {
        let mut names = Interner::new();
        let a = names.intern_ident("caf\u{e9}");
        let b = names.intern_ident("cafe\u{301}");
        let c = names.intern_ident("r#type");
        let d = names.intern_ident("'a");
        assert_eq!(a, b);
        assert_eq!(names.get(c), "type");
        assert_eq!(names.get(d), "a");
        assert_eq!(names.count(), 3);
        for i in 0..1000 {
            names.intern(&format!("n{i}"));
        }
        assert_eq!(names.find("n999").map(|id| names.get(id)), Some("n999"));
        assert_eq!(names.intern("type"), c);
    }
}
