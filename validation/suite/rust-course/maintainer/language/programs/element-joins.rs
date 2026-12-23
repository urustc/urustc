// Array elements meet at the type every earlier one coerces to.
//# bin main
use std::ops::Deref; struct W(u16); impl Deref for W { type Target = u16; fn deref(&self) -> &u16 { &self.0 } }
fn mk() -> String { String::from("a") }
fn main() {
    let first = W(41); let second = 1u16; let b = vec![1, 2]; let o = &[3u8, 4][..];
    { println!("{}", [&mk(), "m", &mk()].join("-")); }
    { let v = [&first, &second, &first]; println!("{}", *v[0] + *v[1]); }
    { let p = [&b, o, &b]; println!("{:?} {:?}", p[0], p[1]); }
    { let p = ["m", &mk()]; println!("{:?}", p); }
    { let p = [&mk(), &mk(), "m"]; println!("{:?}", p); }
    { let p = [&b[..], &[3, 4], &b]; println!("{:?}", p); }
    { let p = [&[3, 4], &b[..], &b]; println!("{:?}", p); }
    { let p = [Box::new(1u8) as Box<dyn std::fmt::Debug>, Box::new(2u16)]; println!("{:?}", p); }
    { let p = [Box::new(2u16), Box::new(1u8) as Box<dyn std::fmt::Debug>]; println!("{:?}", p); }
}
//# output
a-m-a
42
[1, 2] [3, 4]
["m", "a"]
["a", "a", "m"]
[[1, 2], [3, 4], [1, 2]]
[[3, 4], [1, 2], [1, 2]]
[1, 2]
[2, 1]
