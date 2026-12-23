//# bin main -Cpanic=unwind
#![allow(warnings)]
struct Guard<'a> { n: usize, p: &'a mut usize }
impl Drop for Guard<'_> { fn drop(&mut self) { *self.p = self.n; } }
#[inline(never)] fn may(i: usize) { if i < 9 { panic!() } }
#[inline(never)] pub fn go(p: &mut usize, at: usize) {
    let mut g = Guard { n: 0, p };
    if at == 1 { g.n = 1; may(at); } else { g.n = 2; may(at); }
    std::mem::forget(g);
}
#[inline(never)] pub fn each(p: &mut usize, at: usize) {
    let mut g = Guard { n: 0, p };
    let mut i = 0;
    while i < 4 { g.n = i; may(at + i * 0); i += 1; }
    while i < 8 { g.n = i; may(at - 9); i += 1; }
    std::mem::forget(g);
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut n = 77;
    for at in [1, 2] { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| go(&mut n, at))); print!("{n} "); }
    for at in [1, 9] { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| each(&mut n, at))); print!("{n} "); }
    println!();
}
//# output
1 2 0 4 
