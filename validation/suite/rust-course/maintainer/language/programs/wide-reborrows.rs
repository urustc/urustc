//# bin main
// `&*p` through a wide pointer is `p`'s two words, read where the borrow
// is evaluated (`src/lower/direct.rs`).
use std::fmt::{Debug, Display};
use std::hint::black_box;

#[inline(never)]
fn two(a: &[u8], b: &[u8]) -> String {
    format!("{a:?}{b:?}")
}

#[inline(never)]
fn cut<'a>(p: &mut *mut [u8], n: usize) -> &'a [u8] {
    unsafe {
        let whole = &mut **p;
        let (head, tail) = whole.split_at_mut(n);
        *p = tail;
        head
    }
}

/// The first argument is read before the call changes the pointer.
#[inline(never)]
fn ordered(bytes: &mut [u8]) -> String {
    let mut p: *mut [u8] = bytes;
    unsafe { two(&mut *p, cut(&mut p, 2)) + &two(&*p, cut(&mut p, 1)) + &two(cut(&mut p, 1), &*p) }
}

struct Views<'a> {
    a: &'a [u8],
    b: &'a [u8],
    n: u32,
}

#[inline(never)]
fn swapped<'a>(mut v: Views<'a>, times: usize) -> Views<'a> {
    for _ in 0..times {
        v = Views { a: &*v.b, b: &*v.a, n: v.n + 1 };
    }
    v
}

#[inline(never)]
fn stored<'a>(row: &mut &'a [u8], other: &'a [u8]) -> (&'a [u8], &'a [u8]) {
    let previous = &**row;
    *row = other;
    let now = &**row;
    *row = &previous[1..];
    (previous, now)
}

#[inline(never)]
fn chained(raw: *mut [u16], at: usize) -> *mut [u16] {
    let kept = unsafe { &mut *(&mut *(&mut *raw)) };
    kept[at] += 1;
    let again: &mut [u16] = unsafe { &mut *(kept as *mut [u16]) };
    again
}

trait Named: Debug {
    fn name(&self) -> String;
}

#[derive(Debug)]
struct One(u32);

impl Named for One {
    fn name(&self) -> String {
        format!("one {}", self.0)
    }
}

impl Drop for One {
    fn drop(&mut self) {
        print!("drop {} ", self.0);
    }
}

#[inline(never)]
fn same(p: *const dyn Named) -> &'static dyn Named {
    unsafe { &*p }
}

#[inline(never)]
fn above(p: *const dyn Named) -> &'static dyn Debug {
    unsafe { &*p }
}

#[inline(never)]
fn boxed(b: &Box<dyn Named>, s: &Box<[u8]>) -> (String, usize) {
    ((&**b).name(), (&**s).len())
}

#[repr(C)]
struct Tail<T: ?Sized> {
    n: u16,
    rest: T,
}

#[inline(never)]
fn tail(p: *const Tail<[u8]>) -> &'static Tail<[u8]> {
    unsafe { &*p }
}

#[inline(never)]
fn text(s: &str, or: &str) -> String {
    let s = &*s;
    let t: &str = if s.is_empty() { &*or } else { &*s };
    [&*t, &*or].concat()
}

#[inline(never)]
fn guarded(o: Option<&mut [u8]>) -> usize {
    match o {
        Some(s) if (&*s).len() > 2 => {
            s[0] = 9;
            (&*s).iter().map(|&b| b as usize).sum()
        }
        Some(s) => (&mut *s).len(),
        None => 77,
    }
}

#[inline(never)]
fn dropped(items: &mut [std::mem::ManuallyDrop<One>], object: Box<dyn Named>) {
    let p = items as *mut [_] as *mut [One];
    unsafe {
        std::ptr::drop_in_place(&mut *p);
        let object = Box::into_raw(object);
        std::ptr::drop_in_place(&mut *object);
        drop(Box::from_raw(object as *mut std::mem::ManuallyDrop<One>));
    }
    println!();
}

#[inline(never)]
fn captured(raw: *const [u8]) -> impl Fn(usize) -> u8 {
    let r = unsafe { &*raw };
    move |i| (&*r)[i]
}

fn shown<T: ?Sized + Display>(t: &T) -> String {
    let u = &*t;
    u.to_string()
}

fn main() {
    let mut bytes = [1, 2, 3, 4, 5, 6, 7];
    println!("{}", ordered(&mut bytes));
    let v = swapped(Views { a: &bytes[..2], b: &bytes[4..], n: 0 }, black_box(3));
    println!("{:?} {:?} {}", v.a, v.b, v.n);
    let mut row = &bytes[..3];
    println!("{:?} {:?}", stored(&mut row, &bytes[3..5]), row);
    let mut words = [1u16, 2, 3, 4];
    let q = chained(&mut words[1..], 1);
    unsafe { (&mut *q)[2] = 40 };
    println!("{words:?}");
    let one = Box::leak(Box::new(One(5)));
    println!("{} {:?}", same(one).name(), above(one));
    println!("{:?}", boxed(&(Box::new(One(6)) as Box<dyn Named>), &vec![1, 2].into_boxed_slice()));
    let t = Box::leak(Box::new(Tail { n: 3, rest: [1u8, 2, 3] }));
    println!("{} {:?}", tail(t).n, &tail(t).rest);
    println!("{} {}", text("", "ab"), text("c", "de"));
    println!("{} {} {}", guarded(Some(&mut [1, 2, 3])), guarded(Some(&mut [1])), guarded(None));
    let mut items = [One(1), One(2)].map(std::mem::ManuallyDrop::new);
    dropped(&mut items, Box::new(One(3)));
    println!("{} {}", captured(&bytes[2..])(1), shown("x") + &shown(&4));
}
//# output
[1, 2, 3, 4, 5, 6, 7][1, 2][3, 4, 5, 6, 7][3][4][5, 6, 7]
[5, 6, 7] [1, 2] 3
([1, 2, 3], [4, 5]) [2, 3]
[1, 2, 4, 40]
one 5 One(5)
("one 6", 2)
drop 6 3 [1, 2, 3]
abab cde
14 1 77
drop 1 drop 2 drop 3 
4 x4
