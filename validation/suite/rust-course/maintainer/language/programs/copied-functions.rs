// Small and hinted functions called directly, through pointers and objects.
//# lib l
#[inline] pub fn hinted(x: u32) -> u32 { x.wrapping_mul(3) }
pub fn small(x: u32) -> u32 { x ^ 0x55 }
pub static CALLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
#[inline] pub fn counted() -> u32 { CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }
pub fn table() -> [fn(u32) -> u32; 2] { [hinted, small] }
pub trait Shape { fn area(&self) -> u32; }
pub struct Square(pub u32);
impl Shape for Square { #[inline] fn area(&self) -> u32 { self.0 * self.0 } }
pub fn shape(n: u32) -> Box<dyn Shape> { Box::new(Square(n)) }
#[inline] pub fn local() -> &'static u32 { static ONE: u32 = 7; &ONE }
pub fn same(at: *const u32) -> bool { std::ptr::eq(at, local()) }
//# bin main
use l::Shape;
fn main() {
    let own: [fn(u32) -> u32; 2] = [l::hinted, l::small];
    println!("{} {} {}", l::hinted(5), l::small(5), l::Square(4).area());
    println!("{:?} {:?}", own.map(|f| f(7)), l::table().map(|f| f(7)));
    println!("{} {}", l::counted() + l::counted(), l::CALLS.load(std::sync::atomic::Ordering::Relaxed));
    println!("{} {}", l::shape(6).area(), l::same(l::local()));
}
//# output
15 80 16
[21, 82] [21, 82]
1 2
36 true
