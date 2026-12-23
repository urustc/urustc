//# bin main
// Small objects that only pass from a call or a read to their use stay
// in registers (`src/lower/held.rs`), as they were when they were made.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Odd<const N: usize>([u8; N]);

#[inline(never)]
fn odd<const N: usize>(seed: u8) -> Odd<N> {
    Odd(std::array::from_fn(|i| seed.wrapping_add(i as u8)))
}

#[inline(never)]
fn sum<const N: usize>(o: Odd<N>) -> u32 {
    o.0.iter().fold(0u32, |s, &b| s.wrapping_mul(3).wrapping_add(u32::from(b)))
}

#[inline(never)]
fn change<const N: usize>(o: &mut Odd<N>, by: u8) -> Odd<N> {
    let old = *o;
    for b in &mut o.0 {
        *b ^= by;
    }
    old
}

#[inline(never)]
fn relayed<const N: usize>(seed: u8) -> (u32, u32, u32) {
    let made = odd::<N>(seed);
    let again = made;
    let direct = sum(again);
    let mut kept = odd::<N>(seed);
    let before = kept;
    change(&mut kept, 0x55);
    (direct, sum(before), sum(kept))
}

#[inline(never)]
fn passed<const N: usize>(seed: u8) -> Odd<N> {
    let made = odd(seed);
    made
}

#[inline(never)]
fn snapshot<const N: usize>(p: &mut Odd<N>, q: &mut Odd<N>) -> Odd<N> {
    let a = *p;
    let b = *q;
    change(p, 1);
    change(q, 2);
    *p = b;
    *q = a;
    let c = *p;
    change(p, 7);
    c
}

#[inline(never)]
fn both<const N: usize>(a: Odd<N>, b: Odd<N>) -> [Odd<N>; 2] {
    [a, b]
}

/// The first argument is read before the second changes it.
#[inline(never)]
fn ordered<const N: usize>(p: &mut Odd<N>) -> [Odd<N>; 2] {
    both(*p, change(p, 0xf0))
}

struct Fields<const N: usize> {
    a: Odd<N>,
    b: Odd<N>,
    n: u8,
}

#[inline(never)]
fn fields<const N: usize>(f: &mut Fields<N>) {
    let a = odd(f.n);
    let old = f.a;
    f.a = a;
    f.b = old;
    *f = Fields { a: f.b, b: odd(9), n: 3 };
}

#[inline(never)]
fn looped<const N: usize>(turns: u8) -> u32 {
    let mut total = 0u32;
    let mut last = odd::<N>(0);
    for i in 0..turns {
        let next = odd::<N>(i);
        let held = last;
        last = next;
        total = total.wrapping_mul(5).wrapping_add(sum(held));
    }
    total.wrapping_add(sum(last))
}

#[inline(never)]
fn branched<const N: usize>(up: bool) -> Odd<N> {
    let v = if up { odd(1) } else { odd(2) };
    let w = v;
    w
}

type Packet = Result<[u8; 8], ()>;

#[inline(never)]
fn packet(word: u64) -> Packet {
    if word > 9 { Ok(word.to_le_bytes()) } else { Err(()) }
}

#[inline(never)]
fn unpack(p: Packet) -> u64 {
    p.map_or(77, u64::from_le_bytes)
}

fn stored(out: &mut [Packet; 2], word: u64) {
    out[0] = packet(word);
    let p = packet(word * 2);
    out[1] = p;
}

fn all<const N: usize>() {
    print!("{N}: {:?} {:?} ", relayed::<N>(200), passed::<N>(3));
    let (mut p, mut q) = (odd::<N>(10), odd::<N>(20));
    print!("{:?} {p:?} {q:?} ", snapshot(&mut p, &mut q));
    print!("{:?} {p:?} ", ordered(&mut p));
    let mut f = Fields { a: p, b: q, n: 40 };
    fields(&mut f);
    print!("{:?} {:?} {} ", f.a, f.b, f.n);
    println!("{} {:?} {:?}", looped::<N>(4), branched::<N>(true), branched::<N>(false));
}

fn main() {
    all::<1>();
    all::<2>();
    all::<3>();
    all::<4>();
    all::<7>();
    all::<8>();
    all::<9>();
    all::<13>();
    all::<16>();
    all::<17>();
    let mut out = [Err(()); 2];
    stored(&mut out, 7);
    println!("{out:?} {} {}", unpack(packet(1 << 60)), unpack(out[0]));
}
//# output
1: (200, 200, 157) Odd([3]) Odd([20]) Odd([19]) Odd([10]) [Odd([19]), Odd([19])] Odd([227]) Odd([227]) Odd([9]) 3 10 Odd([1]) Odd([2])
2: (801, 801, 627) Odd([3, 4]) Odd([20, 21]) Odd([19, 18]) Odd([10, 11]) [Odd([19, 18]), Odd([19, 18])] Odd([227, 226]) Odd([227, 226]) Odd([9, 10]) 3 197 Odd([1, 2]) Odd([2, 3])
3: (2605, 2605, 2040) Odd([3, 4, 5]) Odd([20, 21, 22]) Odd([19, 18, 17]) Odd([10, 11, 12]) [Odd([19, 18, 17]), Odd([19, 18, 17])] Odd([227, 226, 225]) Odd([227, 226, 225]) Odd([9, 10, 11]) 3 915 Odd([1, 2, 3]) Odd([2, 3, 4])
4: (8018, 8018, 6278) Odd([3, 4, 5, 6]) Odd([20, 21, 22, 23]) Odd([19, 18, 17, 16]) Odd([10, 11, 12, 13]) [Odd([19, 18, 17, 16]), Odd([19, 18, 17, 16])] Odd([227, 226, 225, 224]) Odd([227, 226, 225, 224]) Odd([9, 10, 11, 12]) 3 3226 Odd([1, 2, 3, 4]) Odd([2, 3, 4, 5])
7: (219143, 219143, 171494) Odd([3, 4, 5, 6, 7, 8, 9]) Odd([20, 21, 22, 23, 24, 25, 26]) Odd([19, 18, 17, 16, 31, 30, 29]) Odd([10, 11, 12, 13, 14, 15, 16]) [Odd([19, 18, 17, 16, 31, 30, 29]), Odd([19, 18, 17, 16, 31, 30, 29])] Odd([227, 226, 225, 224, 239, 238, 237]) Odd([227, 226, 225, 224, 239, 238, 237]) Odd([9, 10, 11, 12, 13, 14, 15]) 3 96181 Odd([1, 2, 3, 4, 5, 6, 7]) Odd([2, 3, 4, 5, 6, 7, 8])
8: (657636, 657636, 514636) Odd([3, 4, 5, 6, 7, 8, 9, 10]) Odd([20, 21, 22, 23, 24, 25, 26, 27]) Odd([19, 18, 17, 16, 31, 30, 29, 28]) Odd([10, 11, 12, 13, 14, 15, 16, 17]) [Odd([19, 18, 17, 16, 31, 30, 29, 28]), Odd([19, 18, 17, 16, 31, 30, 29, 28])] Odd([227, 226, 225, 224, 239, 238, 237, 236]) Odd([227, 226, 225, 224, 239, 238, 237, 236]) Odd([9, 10, 11, 12, 13, 14, 15, 16]) 3 289652 Odd([1, 2, 3, 4, 5, 6, 7, 8]) Odd([2, 3, 4, 5, 6, 7, 8, 9])
9: (1973116, 1973116, 1544041) Odd([3, 4, 5, 6, 7, 8, 9, 10, 11]) Odd([20, 21, 22, 23, 24, 25, 26, 27, 28]) Odd([19, 18, 17, 16, 31, 30, 29, 28, 27]) Odd([10, 11, 12, 13, 14, 15, 16, 17, 18]) [Odd([19, 18, 17, 16, 31, 30, 29, 28, 27]), Odd([19, 18, 17, 16, 31, 30, 29, 28, 27])] Odd([227, 226, 225, 224, 239, 238, 237, 236, 235]) Odd([227, 226, 225, 224, 239, 238, 237, 236, 235]) Odd([9, 10, 11, 12, 13, 14, 15, 16, 17]) 3 870222 Odd([1, 2, 3, 4, 5, 6, 7, 8, 9]) Odd([2, 3, 4, 5, 6, 7, 8, 9, 10])
13: (159830774, 159830774, 125072631) Odd([3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]) Odd([20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]) Odd([19, 18, 17, 16, 31, 30, 29, 28, 27, 26, 25, 24, 39]) Odd([10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22]) [Odd([19, 18, 17, 16, 31, 30, 29, 28, 27, 26, 25, 24, 39]), Odd([19, 18, 17, 16, 31, 30, 29, 28, 27, 26, 25, 24, 39])] Odd([227, 226, 225, 224, 239, 238, 237, 236, 235, 234, 233, 232, 215]) Odd([227, 226, 225, 224, 239, 238, 237, 236, 235, 234, 233, 232, 215]) Odd([9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21]) 3 70547728 Odd([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]) Odd([2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14])
16: (20466376, 20466376, 3376962712) Odd([3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18]) Odd([20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35]) Odd([19, 18, 17, 16, 31, 30, 29, 28, 27, 26, 25, 24, 39, 38, 37, 36]) Odd([10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25]) [Odd([19, 18, 17, 16, 31, 30, 29, 28, 27, 26, 25, 24, 39, 38, 37, 36]), Odd([19, 18, 17, 16, 31, 30, 29, 28, 27, 26, 25, 24, 39, 38, 37, 36])] Odd([227, 226, 225, 224, 239, 238, 237, 236, 235, 234, 233, 232, 215, 214, 213, 212]) Odd([227, 226, 225, 224, 239, 238, 237, 236, 235, 234, 233, 232, 215, 214, 213, 212]) Odd([9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24]) 3 1904816104 Odd([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]) Odd([2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17])
17: (61399344, 61399344, 1540953685) Odd([3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19]) Odd([20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36]) Odd([19, 18, 17, 16, 31, 30, 29, 28, 27, 26, 25, 24, 39, 38, 37, 36, 35]) Odd([10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26]) [Odd([19, 18, 17, 16, 31, 30, 29, 28, 27, 26, 25, 24, 39, 38, 37, 36, 35]), Odd([19, 18, 17, 16, 31, 30, 29, 28, 27, 26, 25, 24, 39, 38, 37, 36, 35])] Odd([227, 226, 225, 224, 239, 238, 237, 236, 235, 234, 233, 232, 215, 214, 213, 212, 211]) Odd([227, 226, 225, 224, 239, 238, 237, 236, 235, 234, 233, 232, 215, 214, 213, 212, 211]) Odd([9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25]) 3 1419483538 Odd([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17]) Odd([2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18])
[Err(()), Ok([14, 0, 0, 0, 0, 0, 0, 0])] 1152921504606846976 77
