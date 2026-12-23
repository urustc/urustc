// Each constant is an evaluation of its own: the storage one of them used does
// not count for the next. Together these need more than one may use.

use tables::Table;

const ZERO: u32 = Table::<0>::SUM;
static SUMS: [u32; 4] = [
    Table::<1>::SUM,
    Table::<2>::SUM,
    Table::<3>::SUM,
    Table::<4>::SUM,
];
static ROW: [u8; Table::<5>::SUM as usize] = [1; 30];

fn main() {
    println!("{ZERO} {SUMS:?} {}", ROW.len());
}
