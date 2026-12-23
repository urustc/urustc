// Values of 3, 5, 6, 7 and 12 bytes copied through memory: a copy as
// wide as the next power of two would write over what follows them.
//# bin main
use std::hint::black_box;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Odd<const N: usize>([u8; N]);
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pair(u16, u8);
#[repr(C, packed)]
#[derive(Clone, Copy)]
struct Packed(u32, u8, u16);

#[inline(never)]
fn turned<const N: usize>(mut odd: Odd<N>) -> Odd<N> {
    odd.0.reverse();
    odd
}

fn check<const N: usize>() {
    let mut row = [Odd([0xaau8; N]); 3];
    row[1] = turned(black_box(Odd(std::array::from_fn(|i| i as u8))));
    println!("{row:?}");
}

fn main() {
    check::<3>();
    check::<5>();
    check::<6>();
    check::<7>();
    check::<12>();
    let mut pairs = [Pair(1, 2); 3];
    pairs[1] = black_box(Pair(0xffff, 0xff));
    println!("{pairs:?}");
    let mut packed = [Packed(1, 2, 3); 3];
    packed[1] = black_box(Packed(u32::MAX, 0, u16::MAX));
    let [a, _, c] = packed;
    println!("{} {} {} {} {}", { a.0 }, a.1, { a.2 }, { c.0 }, { packed[1].2 });
}
//# output
[Odd([170, 170, 170]), Odd([2, 1, 0]), Odd([170, 170, 170])]
[Odd([170, 170, 170, 170, 170]), Odd([4, 3, 2, 1, 0]), Odd([170, 170, 170, 170, 170])]
[Odd([170, 170, 170, 170, 170, 170]), Odd([5, 4, 3, 2, 1, 0]), Odd([170, 170, 170, 170, 170, 170])]
[Odd([170, 170, 170, 170, 170, 170, 170]), Odd([6, 5, 4, 3, 2, 1, 0]), Odd([170, 170, 170, 170, 170, 170, 170])]
[Odd([170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170]), Odd([11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0]), Odd([170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170])]
[Pair(1, 2), Pair(65535, 255), Pair(1, 2)]
1 2 3 1 65535
