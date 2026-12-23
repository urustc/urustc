//# bin main -Cpanic=unwind
#![allow(unused, dropping_references)]
use std::{cell::{Cell, RefCell}, panic::{catch_unwind, AssertUnwindSafe}, rc::Rc};
thread_local! { static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) }; static AT: Cell<i32> = const { Cell::new(0) }; }
fn event(what: &str, n: u32) {
    LOG.with(|l| l.borrow_mut().push(format!("{what}{n}")));
    let at = AT.with(|a| { let v = a.get() - 1; a.set(v); v });
    if at == 0 { LOG.with(|l| l.borrow_mut().push("!".into())); panic!("at {what}{n}"); }
}
struct D(u32);
impl Drop for D { fn drop(&mut self) { event("d", self.0) } }
impl Clone for D { fn clone(&self) -> D { event("c", self.0); D(self.0 + 1000) } }
fn mk(n: u32) -> D { event("m", n); D(n) }
#[derive(Clone)] struct Pair { a: D, b: D }
struct Own { x: D, y: D, n: u32 }
impl Drop for Own { fn drop(&mut self) { event("o", self.n) } }
#[derive(Clone)] enum E { None, One(D), Two { l: D, r: D }, Many(Vec<D>) }
struct G<T>(T, D);
struct Count { n: u32, at: u32 }
impl Drop for Count { fn drop(&mut self) { event("k", self.n * 1000 + self.at) } }
trait Obj { fn go(&self) -> u32; }
impl Obj for Pair { fn go(&self) -> u32 { event("g", self.a.0); self.b.0 } }
impl Obj for D { fn go(&self) -> u32 { event("g", self.0); self.0 } }
#[repr(C, packed)] struct Packed(u8, D);
fn take<T>(t: T) { event("t", 0); }
fn pass<T>(t: T) -> T { event("p", 0); t }
fn flag(n: u32) -> bool { event("f", n); n % 2 == 0 }
fn fill(d: &mut D) -> &mut D { event("s", d.0); d }
fn body(at: u32) -> D {
    let mut k = Count { n: 0, at: 1 };
    let whole = Pair { a: mk(2), b: mk(3) };
    let mut e = E::Two { l: mk(4), r: mk(5) };
    let boxed: Box<dyn Obj> = Box::new(Pair { a: mk(6), b: mk(7) });
    let late: D;
    for i in 0..3u32 {
        k.n = i;
        let _held = [mk(10 + i), mk(20 + i)];
        if flag(at + i) { continue; }
        event("e", i);
    }
    if flag(at) { take(whole.a); k.n = 7; }
    e = E::Many(vec![mk(30), mk(31)]);
    let copy = e.clone();
    if flag(at + 1) { late = mk(32); event("e", 32); }
    let run = move || { let _q = &boxed; event("e", 33); };
    run();
    match copy { E::Many(v) if flag(34) => take(v), _ => event("n", 35) }
    mk(36)
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut total = 0u64;
    for at in 0.. {
        AT.with(|a| a.set(at));
        LOG.with(|l| l.borrow_mut().clear());
        let r = catch_unwind(AssertUnwindSafe(|| body(at as u32)));
        let log = LOG.with(|l| std::mem::take(&mut *l.borrow_mut()));
        total = total.wrapping_mul(31).wrapping_add(log.join(" ").bytes().fold(0u64, |h, b| h.wrapping_mul(131).wrapping_add(b as u64)));
        if at % 12 == 1 { println!("{at} {} {}", r.is_ok(), log.join(" ")); }
        if at > 0 && r.is_ok() && !log.iter().any(|l| l == "!") || at > 400 { break; }
    }
    println!("{total:x}");
}
//# output
1 false m2 ! k1
13 false m2 m3 m4 m5 m6 m7 m10 m20 f13 e0 d10 d20 m11 ! d6 d7 d4 d5 d2 d3 k1001
25 false m2 m3 m4 m5 m6 m7 m10 m20 f25 e0 d10 d20 m11 m21 f26 d11 d21 m12 m22 f27 e2 d12 d22 f25 m30 ! d6 d7 d4 d5 d2 d3 k2001
37 false m2 m3 m4 m5 m6 m7 m10 m20 f37 e0 d10 d20 m11 m21 f38 d11 d21 m12 m22 f39 e2 d12 d22 f37 m30 m31 d4 d5 c30 c31 f38 m32 e32 e33 f34 t0 d1030 ! d1031 d6 d7 d32 d30 d31 d2 d3 k2001
70ea12754a656eb2
