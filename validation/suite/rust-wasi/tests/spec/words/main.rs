//! Lengths, distances and addresses have 32 bits. Their arithmetic wraps there, in a program
//! as in a constant, while other integers keep their own widths.

use std::collections::HashMap;
use std::fmt::Debug;
use std::hint::black_box;

const LAST: usize = 0usize.wrapping_sub(1);
const DOUBLED: (usize, bool) = LAST.overflowing_mul(2);
const TEXT: &str = "constant";
const PARTS: (&str, &[u16]) = (TEXT, &[1, 2, 3]);
static TABLE: [&(dyn Debug + Sync); 3] = [&1u8, &"two", &3.5f64];

#[repr(C)]
struct Node {
    before: u8,
    next: Option<&'static Node>,
    name: &'static str,
    count: usize,
}

static SECOND: Node = Node { before: 2, next: None, name: "second", count: LAST };
static FIRST: Node = Node { before: 1, next: Some(&SECOND), name: "first", count: 7 };

#[inline(never)]
fn wrapped(a: usize, b: usize) -> [usize; 4] {
    [a.wrapping_add(b), a.wrapping_mul(b), a.rotate_left(8), a.swap_bytes()]
}

#[inline(never)]
fn checked(a: usize, b: usize) -> (Option<usize>, usize, Option<isize>) {
    (a.checked_mul(b), a.saturating_add(b), (a as isize).checked_neg())
}

/// Steps from the end to the start, as a hash table does to its entries.
#[inline(never)]
fn backward(end: *const u32, count: usize) -> u64 {
    (1..=count).map(|at| u64::from(unsafe { *end.sub(at) }) * at as u64).sum()
}

fn main() {
    println!("{LAST} {DOUBLED:?} {PARTS:?} {TABLE:?}");
    let mut node = Some(&FIRST);
    while let Some(Node { before, next, name, count }) = node {
        println!("{before} {name} {count}");
        node = *next;
    }
    println!("{:?}", wrapped(black_box(0xffff_fff0), black_box(0x11)));
    println!("{:?}", checked(black_box(0x8000_0000), black_box(2)));
    // The widths of these stay, and a conversion from one drops or fills the upper half.
    let wide = black_box(0x1_2345_6789_u64);
    println!("{:x} {:x} {}", wide as usize, (wide as usize) as u64, (wide as isize) as i64);
    println!("{} {}", black_box(-1isize) as i64, black_box(-1isize) as usize as u64);
    println!("{:?} {:?}", usize::try_from(wide), u32::try_from(black_box(LAST)));

    let numbers: Vec<u32> = (0..100).map(|n| n * n).collect();
    let range = black_box(&numbers[..]).as_ptr_range();
    println!("{}", backward(range.end, numbers.len()));
    println!("{}", unsafe { range.end.offset_from(range.start) });
    let middle = &numbers[40..60];
    println!("{} {}", middle.len(), size_of_val(middle));
    println!("{}", (middle.as_ptr() as usize - numbers.as_ptr() as usize) / 4);

    let mut words: HashMap<String, usize> = HashMap::new();
    for word in "one two one three two one".split(' ') {
        *words.entry(word.to_owned()).or_default() += 1;
    }
    let mut words: Vec<_> = words.into_iter().collect();
    words.sort();
    println!("{words:?}");
    let objects: Vec<Box<dyn Fn(usize) -> usize>> =
        vec![Box::new(|n| n + 1), Box::new(move |n| n * middle.len())];
    println!("{:?}", objects.iter().map(|f| f(black_box(3))).collect::<Vec<_>>());
    println!("{}", Vec::<u64>::new().try_reserve(1 << 29).is_err());
}
