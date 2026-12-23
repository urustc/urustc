// A table that is computed in a large array, of which only a sum is kept.

pub const CELLS: usize = 1_000_000;

pub struct Table<const SEED: u32>;

impl<const SEED: u32> Table<SEED> {
    pub const SUM: u32 = {
        let mut cells = [SEED; CELLS];
        let mut at = 0;
        while at < 10 {
            cells[at * 1000] += at as u32;
            at += 1;
        }
        cells[0] + cells[1000] + cells[9000] + cells[CELLS - 1]
    };
}
