//# bin main
// An assignment reads its whole value before it writes any of it, also
// where the two places overlap in part (`src/lower/apart.rs`).
#![allow(static_mut_refs)]
use std::hint::black_box;

type Row = [u64; 4];

#[inline(never)]
unsafe fn slide<T: Copy>(right: *mut T, left: *const T) {
    unsafe { *right = *left }
}

#[inline(never)]
unsafe fn by_reference<T: Copy>(right: *mut T, left: *const T) {
    let left = unsafe { &*left };
    unsafe { *right = *left }
}

#[inline(never)]
unsafe fn late_reference<T: Copy>(right: *mut T, left: *const T) {
    unsafe { *(&mut *right) = *left }
}

#[inline(never)]
unsafe fn written<T: Copy>(right: *mut T, left: *const T, how: u8) {
    unsafe {
        match how {
            0 => right.write(*left),
            1 => right.write(left.read()),
            2 => std::ptr::write_unaligned(right, *left),
            _ => {
                let _ = std::mem::replace(&mut *right, *left);
            }
        }
    }
}

#[inline(never)]
unsafe fn through<T>(right: *mut T, left: *const T, f: fn(T) -> T)
where
    T: Copy,
{
    unsafe { *right = f(*left) }
}

/// Every offset of a window of `N` bytes in a buffer, both ways.
fn windows<const N: usize>() -> u64 {
    let mut sum = 0u64;
    for from in 0..=N {
        for to in 0..=N {
            for how in 0..8u8 {
                let mut bytes = [0u8; 128];
                bytes.iter_mut().enumerate().for_each(|(i, b)| *b = i as u8 + 1);
                let mut expected = bytes;
                expected.copy_within(from..from + N, to);
                let p = bytes.as_mut_ptr();
                unsafe {
                    let (left, right) = (p.add(from).cast::<[u8; N]>(), p.add(to).cast::<[u8; N]>());
                    match how {
                        0 => slide(right, left),
                        1 => by_reference(right, left),
                        2 => late_reference(right, left),
                        3 => through(right, left, black_box(|t| t)),
                        _ => written(right, left, how - 4),
                    }
                }
                assert_eq!(bytes, expected, "{N} bytes from {from} to {to}, {how}");
                sum = sum * 31 % 1_000_003 + u64::from(bytes[to]);
            }
        }
    }
    sum
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Two {
    x: [u32; 3],
    y: [u32; 3],
}

#[inline(never)]
unsafe fn fields(p: *mut u32, at: usize) {
    unsafe {
        let (a, b) = (p.cast::<Two>(), p.add(at).cast::<Two>());
        (*a).y = (*b).x;
        (*b).x = (*a).x;
        *b = Two { x: (*a).y, y: (*a).x };
        (*a, *b) = (*b, *a);
    }
}

#[repr(C)]
union Shared {
    whole: [u64; 6],
    first: Row,
    second: (u64, Row),
}

#[inline(never)]
fn shared(u: &mut Shared, up: bool) {
    unsafe {
        if up {
            u.second.1 = u.first;
        } else {
            u.first = u.second.1;
        }
    }
}

// Safe programs make such references too.
#[inline(never)]
fn flattened(a: &mut [[u8; 20]; 3], at: usize) {
    let w: &[u8; 20] = a.as_flattened()[at..at + 20].try_into().unwrap();
    a[1] = *w;
}

#[inline(never)]
fn flattened_local(at: usize) -> [[u8; 20]; 3] {
    let mut a = [[0u8; 20]; 3];
    a.as_flattened_mut().iter_mut().enumerate().for_each(|(i, b)| *b = i as u8);
    let w: &[u8; 20] = a.as_flattened()[at..at + 20].try_into().unwrap();
    a[1] = *w;
    a
}

static mut LINE: [u64; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

#[inline(never)]
fn line(from: usize, to: usize) {
    unsafe {
        let p = LINE.as_mut_ptr();
        *p.add(to).cast::<Row>() = *p.add(from).cast::<Row>();
    }
}

// Places that cannot overlap in part.
#[inline(never)]
fn elements(s: &mut [Row], own: &mut [Row; 3], boxed: Box<Row>, other: &Row) -> Row {
    let kept = s[0];
    s[0] = s[2];
    s[2] = s[2];
    s[1] = *other;
    own[2] = own[0];
    own[0] = *boxed;
    let mut last = *other;
    last[1] = 9;
    black_box(&mut last);
    own[1] = last;
    kept
}

fn main() {
    println!("{} {} {}", windows::<3>(), windows::<8>(), windows::<9>());
    println!("{} {} {}", windows::<16>(), windows::<17>(), windows::<40>());
    for at in 1..6 {
        let mut words: [u32; 12] = std::array::from_fn(|i| i as u32);
        unsafe { fields(words.as_mut_ptr(), at) };
        println!("{words:?}");
    }
    for up in [true, false] {
        let mut u = Shared { whole: [1, 2, 3, 4, 5, 6] };
        shared(&mut u, up);
        println!("{:?}", unsafe { u.whole });
    }
    for at in [5, 13, 27, 40] {
        let mut a = flattened_local(20);
        flattened(&mut a, at);
        println!("{:?} {:?}", a[1], flattened_local(at)[1]);
    }
    line(0, 1);
    println!("{:?}", unsafe { LINE });
    line(3, 1);
    println!("{:?}", unsafe { LINE });
    let mut s = [[1u64; 4], [2; 4], [3; 4]];
    let mut own = [[4u64; 4], [5; 4], [6; 4]];
    let kept = elements(&mut s, &mut own, Box::new([7; 4]), &[8; 4]);
    println!("{kept:?} {s:?} {own:?}");
}
//# output
405413 605401 123796
960646 460019 569906
[2, 0, 2, 2, 3, 0, 0, 7, 8, 9, 10, 11]
[1, 2, 0, 1, 1, 2, 4, 0, 8, 9, 10, 11]
[0, 1, 2, 0, 1, 2, 0, 1, 2, 9, 10, 11]
[4, 0, 1, 0, 0, 1, 2, 4, 4, 0, 10, 11]
[5, 6, 0, 0, 1, 0, 1, 2, 5, 6, 5, 11]
[1, 1, 2, 3, 4, 6]
[2, 3, 4, 5, 5, 6]
[5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24] [5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24]
[13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32] [13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]
[27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46] [27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46]
[40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59] [40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59]
[1, 1, 2, 3, 4, 6, 7, 8]
[1, 3, 4, 6, 7, 6, 7, 8]
[1, 1, 1, 1] [[3, 3, 3, 3], [8, 8, 8, 8], [3, 3, 3, 3]] [[7, 7, 7, 7], [8, 9, 8, 8], [4, 4, 4, 4]]
