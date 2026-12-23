// Casts that are coercions, through Deref and of operands of unknown type.
//# bin main
use std::borrow::Cow;
use std::fmt::Debug;
trait Tr { fn n(&self) -> u8 { 7 } }
impl Tr for u8 {}
fn id(x: u8) -> u8 { x }
fn main() {
    let (s, mut a, n, b) = (String::from("ab"), [1u16, 2], 4u8, Box::new(5u16));
    let mut v = vec![(Cow::Borrowed("k"), 1u32)];
    println!("{} {:?} {} {}", &s as &str, &v as &[(Cow<str>, u32)], &b as &u16, &&s as &str);
    println!("{:?}", v.iter().map(|(k, n)| (k as &str, *n)).collect::<Vec<_>>());
    println!("{:?}", v.iter().map(|k| &k.0 as &str).collect::<Vec<_>>());
    let m = &mut v as &mut [(Cow<str>, u32)]; m[0].1 = 9; println!("{v:?}");
    let f = |k| k as &str; println!("{}", f(&s));
    let f = |k| k as &[u16]; println!("{:?}", f(&a));
    let f = |k| k as &dyn Debug; println!("{:?}", f(&a));
    let f = |k| k as *const [u16]; println!("{}", unsafe { &*f(&a) }.len());
    let f = |k| k as *mut u16; println!("{}", unsafe { *f(&mut a[1]) });
    let f = |k| k as fn(u8) -> u8; println!("{}", f(id)(3));
    let f = |k| (k as &dyn Tr).n(); println!("{}", f(&n));
    let f = |k| k as Box<dyn Tr>; println!("{}", f(Box::new(n)).n());
}
//# output
ab [("k", 1)] 5 ab
[("k", 1)]
["k"]
[("k", 9)]
ab
[1, 2]
[1, 2]
2
2
3
7
7
