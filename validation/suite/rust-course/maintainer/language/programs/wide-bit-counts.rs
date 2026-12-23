// 128-bit counts and rotations, at run time and by the constant machine.
//# bin main
use std::hint::black_box;

const C: [u32; 4] = [
    (1u128 << 90).leading_zeros(),
    (1u128 << 90).trailing_zeros(),
    (!0u128 >> 3).count_ones(),
    (-1i128).leading_ones(),
];

fn counts(x: u128) -> [u32; 5] {
    [x.leading_zeros(), x.trailing_zeros(), x.count_ones(), x.leading_ones(), x.trailing_ones()]
}

fn main() {
    println!("{C:?}");
    for x in [0, 1, u128::MAX, 1 << 64, (1 << 64) - 1, 3 << 127, 0xf0 << 60] {
        println!("{:?}", counts(black_box(x)));
    }
    let x = black_box(0x0123_4567_89ab_cdef_0011_2233_4455_6677u128);
    println!("{:x} {:x}", x.rotate_left(black_box(68)), x.rotate_right(4));
    println!("{:x} {:x}", x.swap_bytes(), x.reverse_bits());
}
//# output
[37, 90, 125, 128]
[128, 128, 0, 0, 0]
[127, 0, 1, 0, 1]
[0, 0, 128, 128, 128]
[63, 64, 1, 0, 0]
[64, 0, 64, 0, 64]
[0, 127, 1, 1, 0]
[60, 64, 4, 0, 0]
112233445566770123456789abcdef0 70123456789abcdef001122334455667
7766554433221100efcdab8967452301 ee66aa22cc448800f7b3d591e6a2c480
