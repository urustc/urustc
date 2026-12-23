//! The allocator of a program that declares none: each entry gets the size
//! and the alignment of its layout.
use std::alloc::{Layout, alloc, alloc_zeroed, dealloc, realloc};
use std::hint::black_box;

fn aligned(pointer: *mut u8, layout: Layout) -> bool {
    !pointer.is_null() && pointer.addr() % layout.align() == 0
}

/// Fills a block, lets it grow and shrink, and says what it still holds.
fn resized(align: usize) -> (bool, bool) {
    let small = Layout::from_size_align(black_box(40), align).unwrap();
    let large = Layout::from_size_align(small.size() * 300, align).unwrap();
    unsafe {
        let first = alloc(small);
        let mut placed = aligned(first, small);
        for at in 0..small.size() {
            first.add(at).write(at as u8 ^ 0x5a);
        }
        let grown = realloc(first, small, large.size());
        placed &= aligned(grown, large);
        grown.add(large.size() - 1).write(1);
        let last = realloc(grown, large, 7);
        let shrunk = Layout::from_size_align(7, align).unwrap();
        placed &= aligned(last, shrunk);
        let kept = (0..7).all(|at| last.add(at).read() == at as u8 ^ 0x5a);
        dealloc(last, shrunk);
        (placed, kept)
    }
}

/// Dirties blocks and gives them back before it asks for zeroed ones.
fn zeroed(align: usize) -> bool {
    let layout = Layout::from_size_align(black_box(1000), align).unwrap();
    (0..8).all(|_| unsafe {
        let used = alloc(layout);
        used.write_bytes(0xff, layout.size());
        dealloc(used, layout);
        let clear = alloc_zeroed(layout);
        let bytes = std::slice::from_raw_parts(clear, layout.size());
        let holds = aligned(clear, layout) && bytes.iter().all(|&byte| byte == 0);
        dealloc(clear, layout);
        holds
    })
}

#[repr(align(256))]
struct Wide([u8; 3]);

fn main() {
    for align in [1, 2, 8, 16, 32, 64, 4096] {
        println!("{align}: {:?} {}", resized(align), zeroed(align));
    }
    let wide: Vec<Box<Wide>> = (0..9).map(|n| Box::new(Wide([n; 3]))).collect();
    let sum: u32 = wide.iter().map(|w| u32::from(w.0[2])).sum();
    println!("{} {sum}", wide.iter().all(|w| (&raw const **w).addr() % 256 == 0));
    let huge = Layout::from_size_align(isize::MAX as usize - 4096, 1).unwrap();
    println!("{}", black_box(unsafe { alloc(black_box(huge)) }).is_null());
}
