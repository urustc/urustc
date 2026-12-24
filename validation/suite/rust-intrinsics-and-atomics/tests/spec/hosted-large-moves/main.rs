// Large objects that pass through a local on their way to another place.
// The two places can overlap, the first one can change before the second is
// written, and a bounds check can end the function in between.
use std::hint::black_box;

#[derive(Clone, Copy)]
struct Page<const N: usize>([u64; N]);

type Large = Page<96>;

impl<const N: usize> Page<N> {
    fn new(seed: u64) -> Self {
        let mut words = [0; N];
        for (i, word) in words.iter_mut().enumerate() {
            *word = seed.wrapping_mul(i as u64 * 2 + 1).rotate_left(i as u32 % 63) ^ i as u64;
        }
        Page(words)
    }
    fn sum(&self) -> u64 {
        self.0.iter().enumerate().fold(N as u64, |sum, (i, word)| sum.rotate_left(5) ^ word.wrapping_add(i as u64))
    }
}

// From a box that is freed afterwards.
#[unsafe(no_mangle)]
#[inline(never)]
fn restore(pages: &mut [Large], at: usize, saved: Box<Large>) {
    pages[at] = *saved;
}

// The index is checked by a call that can panic, after the object was read.
#[unsafe(no_mangle)]
#[inline(never)]
fn restore_in(pages: &mut Vec<Large>, at: usize, saved: Box<Large>) {
    pages[at] = *saved;
}

// The places are parts of one slice and may overlap in either direction.
#[unsafe(no_mangle)]
#[inline(never)]
fn shift(words: &mut [u64], from: usize, to: usize) {
    assert!(from + 96 <= words.len());
    let start = words.as_mut_ptr();
    let page = unsafe { start.add(from).cast::<Large>().read() };
    if to + 96 <= words.len() {
        unsafe { start.add(to).cast::<Large>().write(page) };
    }
}

// The first place changes in between: the old contents are stored.
#[inline(never)]
fn changed(pages: &mut [Large], at: usize, page: &mut Large) {
    let old = *page;
    page.0[95] = !page.0[95];
    pages[at] = old;
}

// Two places are exchanged; each needs the old contents of the other.
#[inline(never)]
fn exchange(pages: &mut [Large], a: usize, b: usize) {
    let first = pages[a];
    pages[a] = pages[b];
    pages[b] = first;
}

// The local is read again after the move.
#[inline(never)]
fn read_later(pages: &mut [Large], at: usize, page: &Large, word: usize) -> u64 {
    let local = *page;
    pages[at] = local;
    pages[at].0[word] = 1;
    local.0[word]
}

// Below and above the sizes that are moved by a call.
#[inline(never)]
fn of_size<const N: usize>(pages: &mut [Page<N>], at: usize, page: &Page<N>) -> u64 {
    let local = *page;
    pages[at] = local;
    pages.iter().fold(0, |sum, page| sum.rotate_left(9) ^ page.sum())
}

fn sum(pages: &[Large]) -> u64 {
    pages.iter().fold(7, |sum, page| sum.rotate_left(11) ^ page.sum())
}

fn main() {
    let mut pages = vec![Large::new(3), Large::new(5), Large::new(7)];
    restore(&mut pages, black_box(1), Box::new(Large::new(11)));
    println!("restored {:016x}", sum(&pages));

    restore_in(&mut pages, black_box(2), Box::new(Large::new(17)));
    println!("restored {:016x}", sum(&pages));

    let mut words: Vec<u64> = (0..300).collect();
    for (from, to) in [(0, 0), (0, 1), (1, 0), (100, 53), (53, 149), (149, 53), (204, 200), (200, 205)] {
        shift(&mut words, black_box(from), black_box(to));
        let sum = words.iter().fold(0u64, |sum, word| sum.rotate_left(3) ^ word);
        println!("shifted {from} to {to}: {sum:016x}");
    }

    let mut page = Large::new(13);
    changed(&mut pages, black_box(2), &mut page);
    println!("changed {:016x} {:016x}", sum(&pages), page.sum());
    exchange(&mut pages, black_box(0), black_box(2));
    exchange(&mut pages, black_box(1), black_box(1));
    println!("exchanged {:016x}", sum(&pages));
    println!("read {:016x} {:016x}", read_later(&mut pages, 0, &page, black_box(95)), sum(&pages));

    println!("{:016x}", of_size(&mut [Page::<63>::new(1); 2], black_box(1), &Page::new(2)));
    println!("{:016x}", of_size(&mut [Page::<64>::new(1); 2], black_box(1), &Page::new(2)));
    println!("{:016x}", of_size(&mut [Page::<384>::new(1); 2], black_box(0), &Page::new(2)));
    println!("{:016x}", of_size(&mut [Page::<1000>::new(1); 2], black_box(0), &Page::new(2)));
}
