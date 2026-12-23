//# bin main
// A `match` or block whose `&mut` value has its target's own lifetime
// still unsizes or dereferences it.
struct N(Vec<u8>);
enum I {
    A(N),
    B(N),
}
struct B(I);
impl B {
    fn whole(&mut self) -> &mut [u8] {
        match self.0 {
            I::A(ref mut b) => &mut b.0,
            I::B(ref mut b) => &mut b.0,
        }
    }
}
fn array<'a>(v: &'a mut [u8; 4]) -> &'a mut [u8] {
    match 1 {
        _ => v,
    }
}
fn boxed<'a>(v: &'a mut Box<[u8]>) -> &'a mut [u8] {
    { match 1 { _ => v } }
}
fn text<'a>(v: &'a mut String, w: &'a mut String, c: bool) -> &'a mut str {
    return match c {
        true => v,
        false => w,
    };
}
fn object<'a>(v: &'a mut u32, c: u8) -> &'a mut dyn std::fmt::Debug {
    match c {
        0 => panic!("none"),
        _ => v,
    }
}
fn nested<'a>(v: &'a mut &'a mut Vec<u16>, c: bool) -> &'a mut [u16] {
    if c {
        match c {
            _ => v,
        }
    } else {
        loop {
            break match c {
                _ => v,
            };
        }
    }
}
fn main() {
    let mut b = B(I::A(N(vec![1, 2, 3])));
    b.whole()[0] = 5;
    println!("{:?}", b.whole());
    b = B(I::B(N(vec![7])));
    println!("{:?}", b.whole());
    let mut a = [1, 2, 3, 4];
    array(&mut a)[3] = 9;
    println!("{:?}", a);
    println!("{}", array(&mut a).len());
    println!("{:?}", boxed(&mut vec![1, 2].into_boxed_slice()));
    let (mut s, mut t) = (String::from("abc"), String::from("de"));
    text(&mut s, &mut t, true).make_ascii_uppercase();
    println!("{}", s);
    println!("{}", text(&mut s, &mut t, false));
    println!("{:?}", object(&mut 8, 1));
    println!("{:?}", nested(&mut &mut vec![1, 2, 3], true));
    println!("{:?}", nested(&mut &mut vec![4], false));
}
//# output
[5, 2, 3]
[7]
[1, 2, 3, 9]
4
[1, 2]
ABC
de
8
[1, 2, 3]
[4]
