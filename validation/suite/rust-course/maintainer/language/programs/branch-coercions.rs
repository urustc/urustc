// Branches that coerce to one another's types keep their lifetimes.
//# bin main
use std::fmt::Debug;
fn main() {
    let n = 7u16;
    let c = std::env::args().count() > 5;
    let d: Box<dyn Debug> = Box::new(1u8);
    let a = if c { d } else { Box::new(2u16) };
    println!("{a:?} {n:?}");
    let d: Box<dyn Debug> = Box::new(3i8);
    let b = if c { Box::new(2u16) } else { d };
    println!("{b:?} {n:?}");
    let v = vec![4u16, 5];
    let w = match c { true => &v, false => { let _k = 1; &v[..1] } };
    let x = match c { true => &v[..1], false => { let _k = 1; &v } };
    let y = if c { &v[..] } else { &[1, 2] };
    println!("{w:?} {x:?} {y:?}");
    let z = loop { if c { break &v[..] } break &v };
    let q = 'l: { if c { break 'l &v[..] } &v };
    println!("{z:?} {q:?}");
}
//# output
2 7
3 7
[4] [4, 5] [1, 2]
[4, 5] [4, 5]
