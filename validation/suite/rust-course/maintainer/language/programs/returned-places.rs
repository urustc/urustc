//# bin main
// The place a call returns is found before the right-hand side runs and
// kept across it (`src/lower/returned.rs`).
use std::cell::RefCell;
use std::ops::{AddAssign, Index, IndexMut, ShlAssign, SubAssign};

thread_local!(static LOG: RefCell<String> = const { RefCell::new(String::new()) });

fn log(s: &str) {
    LOG.with(|l| l.borrow_mut().push_str(s));
}

#[derive(Clone, Copy, Debug)]
struct C(u32);

impl AddAssign<u32> for C {
    fn add_assign(&mut self, r: u32) {
        log("+");
        self.0 += r;
    }
}

impl SubAssign<C> for C {
    fn sub_assign(&mut self, r: C) {
        log("-");
        self.0 -= r.0;
    }
}

impl ShlAssign<&C> for C {
    fn shl_assign(&mut self, r: &C) {
        log("<");
        self.0 <<= r.0;
    }
}

#[derive(Debug)]
struct V {
    a: C,
    b: C,
}

impl Index<bool> for V {
    type Output = C;
    fn index(&self, i: bool) -> &C {
        log("i");
        if i { &self.a } else { &self.b }
    }
}

impl IndexMut<bool> for V {
    fn index_mut(&mut self, i: bool) -> &mut C {
        log("m");
        if i { &mut self.a } else { &mut self.b }
    }
}

struct Cursor<'a> {
    items: &'a mut [C],
    at: usize,
}

impl Cursor<'_> {
    fn next(&mut self) -> &mut C {
        log("n");
        self.at += 1;
        &mut self.items[self.at - 1]
    }
}

fn value(n: u32) -> u32 {
    log("v");
    n
}

fn pick<'a, T>(x: &'a mut T, _: u32) -> &'a mut T {
    log("p");
    x
}

fn generic<T: AddAssign<U> + Copy, U>(x: &mut T, u: impl FnOnce() -> U) -> T {
    *pick(x, value(0)) += u();
    *x
}

fn element(v: &mut V, k: bool) -> &mut C {
    &mut v[k]
}

fn read(c: &C) -> u32 {
    c.0
}

fn main() {
    let mut c = C(1);
    let mut v = V { a: C(10), b: C(20) };
    let mut items = [C(1), C(2), C(3), C(4)];
    *pick(&mut c, value(1)) += value(2);
    v[true] += value(3);
    let first = v[true];
    v[false] -= first;
    v[c.0 == 3] <<= &C(1);
    let mut cursor = Cursor { items: &mut items, at: 0 };
    *cursor.next() += value(10);
    *cursor.next() -= C(value(1));
    *&mut *cursor.next() += { log("b"); 7 };
    let last: &mut C = &mut *cursor.next();
    *last += 5;
    println!("{c:?} {v:?} {items:?}");
    println!("{} {:?}", generic(&mut 5u8, || value(4) as u8), generic(&mut c, || value(6)));
    println!("{} {}", read(&v[true]), read(&*pick(&mut c, 0)));
    *element(&mut v, true) += 1;
    element(&mut v, false).0 += 3;
    let mut nested = [[1u32; 2]; 2];
    *pick(&mut pick(&mut nested, 0)[1], 1).first_mut().unwrap() += value(8);
    println!("{v:?} {nested:?}");
    println!("{}", LOG.with(|l| l.take()));
}
//# output
C(3) V { a: C(26), b: C(7) } [C(11), C(1), C(10), C(9)]
9 C(9)
26 9
V { a: C(27), b: C(10) } [[1, 1], [9, 1]]
vpv+mv+im-m<nv+nv-nb+n+vpvvpv+ipm+mvpp
