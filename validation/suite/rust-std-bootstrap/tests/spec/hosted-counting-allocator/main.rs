//! The library's allocator serves this program, std and alloc.
use counted::calls;
use std::hint::black_box;

fn main() {
    println!("{:?}", calls(|| drop(black_box(Box::new([1u32; 5])))));
    println!("{:?}", calls(|| black_box(vec![0u64; black_box(6)]).len()));
    let (pushes, list) = calls(|| {
        let mut list = Vec::with_capacity(black_box(2));
        for n in 0..9u16 {
            list.push(black_box(n));
        }
        list
    });
    println!("{pushes:?} {list:?}");
    println!("{:?}", calls(|| list.into_iter().rev().take(2).collect::<Vec<_>>()));
    println!("{:?}", calls(|| black_box(String::from("text")) + black_box("s")));
    println!("{:?}", calls(|| black_box(Vec::<u8>::new()).capacity()));
}
