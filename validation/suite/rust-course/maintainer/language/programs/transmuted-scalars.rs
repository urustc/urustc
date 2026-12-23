//# bin main
// A transmute between two forms of one scalar keeps it
// (`Lower::same_scalar`); others go through storage.
use std::mem::{MaybeUninit, transmute};
use std::ptr::NonNull;

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(transparent)]
struct Word([u8; 4]);

#[derive(Clone, Copy, Debug)]
#[repr(C)]
struct Halves(u16, u16);

#[derive(Clone, Copy, Debug)]
#[repr(transparent)]
struct Truth(bool);

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
enum Kind {
    A = 1,
    B = 2,
}

#[repr(C, packed)]
struct Loose {
    tag: u8,
    word: Word,
    long: [u8; 8],
}

#[inline(never)]
fn made(n: u32) -> Word {
    Word(n.to_be_bytes())
}

#[inline(never)]
fn forms(n: u32) -> (Word, u32, Halves, f32, i32, [MaybeUninit<u8>; 4]) {
    unsafe {
        let w: Word = transmute(n);
        (w, transmute(made(n)), transmute(w), transmute(n), transmute(n), transmute(made(n)))
    }
}

#[inline(never)]
fn loose(l: &Loose) -> (u32, u64, f64) {
    unsafe { (transmute(l.word), transmute(l.long), transmute::<[u8; 8], f64>(l.long)) }
}

#[inline(never)]
fn snapshot(w: &mut Word) -> (u32, u32) {
    unsafe {
        let before: u32 = transmute(*w);
        w.0[1] ^= 0xff;
        (before, transmute(*w))
    }
}

#[inline(never)]
fn truths(t: Truth, b: u8) -> (bool, Truth, u8, bool, Kind) {
    unsafe { (transmute(t), transmute(!t.0), transmute(t), transmute(b & 1), transmute(b)) }
}

#[inline(never)]
fn pointers<'a>(p: NonNull<u32>, r: &'a u32) -> (*mut u32, Option<NonNull<u32>>, &'a i32, usize) {
    unsafe { (transmute(p), transmute(p.as_ptr()), transmute(r), transmute::<_, usize>(r)) }
}

#[inline(never)]
fn wide(s: &str) -> (&[u8], [usize; 2]) {
    unsafe { (transmute(s), transmute(s)) }
}

#[inline(never)]
fn call(f: fn(u32) -> Word, n: u32) -> u32 {
    let g: extern "Rust" fn(u32) -> u32 = unsafe { transmute(f) };
    let f: fn(u32) -> Word = unsafe { transmute(g) };
    unsafe { transmute(f(n)) }
}

fn main() {
    for n in [0, 1, 0x4048_f5c3, u32::MAX - 7] {
        let f = forms(n);
        println!("{:?} {} {:?} {:?} {}", f.0, f.1, f.2, f.3.to_bits(), f.4);
        println!("{:?} {}", f.5.map(|b| unsafe { b.assume_init() }), call(made, n));
    }
    let l = Loose { tag: 7, word: Word([1, 2, 3, 4]), long: 2.5f64.to_ne_bytes() };
    println!("{:?} {}", loose(&l), l.tag);
    let mut w = Word([9, 8, 7, 6]);
    println!("{:?} {w:?}", snapshot(&mut w));
    println!("{:?} {:?}", truths(Truth(true), 1), truths(Truth(false), 2));
    let mut n = 5u32;
    let p = pointers(NonNull::from(&mut n), &6);
    println!("{} {} {}", unsafe { *p.0 }, p.1 == NonNull::new(p.0), p.2);
    println!("{}", p.3 == p.2 as *const i32 as usize);
    let (bytes, words) = wide("text");
    println!("{bytes:?} {} {}", words[0] == bytes.as_ptr() as usize, words[1]);
    assert_eq!(Kind::A as u8 + Kind::B as u8, 3);
}
//# output
Word([0, 0, 0, 0]) 0 Halves(0, 0) 0 0
[0, 0, 0, 0] 0
Word([1, 0, 0, 0]) 16777216 Halves(1, 0) 1 1
[0, 0, 0, 1] 16777216
Word([195, 245, 72, 64]) 3287631936 Halves(62915, 16456) 1078523331 1078523331
[64, 72, 245, 195] 3287631936
Word([248, 255, 255, 255]) 4177526783 Halves(65528, 65535) 4294967288 -8
[255, 255, 255, 248] 4177526783
(67305985, 4612811918334230528, 2.5) 7
(101124105, 101185289) Word([9, 247, 7, 6])
(true, Truth(false), 1, true, A) (false, Truth(true), 0, false, B)
5 true 6
true
[116, 101, 120, 116] true 4
