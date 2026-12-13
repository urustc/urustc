//! The wasm32 WASI scalar `va_list` cursor used by the stdio argument helpers.

/// `memory` starts at linear address zero and `next` is the current address.
/// Copying the cursor preserves the borrowed argument area and the current
/// position. Each copy can advance independently, as with WASI `va_copy`.
#[derive(Clone, Copy)]
pub struct VaList<'a> {
    pub memory: &'a [u8],
    pub next: usize,
}

impl VaList<'_> {
    // These helpers read only the ABI's 4-, 8- and 16-byte scalar slots,
    // which are each aligned to their size.
    pub fn take<const N: usize>(&mut self) -> [u8; N] {
        let aligned = self.next.next_multiple_of(N);
        self.next = aligned + N;
        self.memory[aligned..self.next].try_into().unwrap()
    }
}
