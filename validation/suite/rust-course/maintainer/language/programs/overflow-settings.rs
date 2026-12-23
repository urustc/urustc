// A library's body keeps its crate's overflow setting in the client's copies,
// unless the setting is the session's to choose.
//# lib wraps -Coverflow-checks=no
#[inline] pub fn hinted(x: u8) -> u8 { x + 1 }
pub fn small(x: u8) -> u8 { x + 1 }
pub fn generic<T: Copy + Into<u8>>(x: T) -> u8 { x.into() + 1 }
#[inline(never)] pub fn far(x: u8) -> u8 { x + 1 }
//# lib checks -Coverflow-checks=yes
#[inline] pub fn hinted(x: u8) -> u8 { x + 1 }
//# bin main -Coverflow-checks=no
fn main() {
    let x = std::hint::black_box(255u8);
    println!("{} {} {} {}", wraps::hinted(x), wraps::small(x), wraps::generic(x), wraps::far(x));
    println!("{}", checks::hinted(std::hint::black_box(4)));
    println!("{}", [100u8, 200].iter().sum::<u8>());
}
//# output
0 0 0 0
5
44
