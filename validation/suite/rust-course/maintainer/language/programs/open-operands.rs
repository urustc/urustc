// Operators over closure parameters of unknown type call the trait; scalars stay builtin.
//# bin main
use std::ops::{Add, Mul, Shl};
struct Step(usize);
impl Mul<Step> for usize { type Output = usize; fn mul(self, s: Step) -> usize { self * s.0 + 1 } }
fn g<T: Add<U, Output = usize>, U>(x: T, y: U) -> usize { let op = |a, b| a + b; op(x, y) }
fn sh<T: Shl<u32, Output = T>>(x: T) -> T { (|a| a << 3u32)(x) }
fn main() {
    let f = |a, b| a + b;
    println!("{}", f(1u8, 2));
    let f = |a| 5u64 - a; println!("{}", f(2));
    let f = |a| 5u64 - a; println!("{}", f(&2));
    let f = |a| a * 2.5; println!("{}", f(2.0f32));
    let f = |a, b| a & b; println!("{}", f(true, false));
    let f = |a, b| a % b; println!("{}", f(17i64, 5));
    let f = |a, b| a << b; println!("{}", f(1u8, 5i32));
    let f = |a| 1u8 << a; println!("{}", f(3usize));
    let v = [1u32, 2, 3];
    println!("{}", v.iter().fold(0, |s, x| s + x));
    println!("{}", v.iter().map(|x| x * 2).sum::<u32>());
    println!("{}", v.iter().copied().reduce(|s, x| s * 2 + x).unwrap());
    println!("{} {}", g(3usize, 4usize), sh(2i16));
    let m = |s| 2usize * s; println!("{}", m(Step(3)));
    let s = |a, b| a + b; println!("{}", s(String::from("x"), "y"));
    let c = |a, b| a < b; println!("{}", c("a", "b"));
    let d = |a, b| if a == 0u8 { b } else { b - a }; println!("{}", d(1, 4));
    let mut t = [[1i32; 2]; 2]; t[0][0] = (|a, b| a + b)(t[1][1], 5); println!("{:?}", t);
    let mut sum = 0u32; let mut add = |x| sum += x; add(3); add(4); println!("{sum}");
    let f = |mut a, b| { a += b; a <<= 1; a }; println!("{}", f(1u8, 2u8));
    let f = |mut a, b| { a |= b; a }; println!("{}", f(true, false));
    let f = |mut a, b| { a += b; a }; println!("{}", f(String::from("q"), "r"));
    let f = |mut a, b| { a -= b; a }; println!("{}", f(9i64, &2i64));
}
//# output
3
3
3
5
false
2
32
8
6
12
11
7 16
7
xy
true
3
[[6, 1], [1, 1]]
7
6
true
qr
7
