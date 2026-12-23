//# bin main -Cpanic=unwind
// Values owned on some paths only, destroyed once whichever step fails:
// a flag's store may be left out only where the next follows it before
// anything can unwind (`src/drops/mod.rs`).
use std::cell::{Cell, RefCell};

thread_local! {
    static LOG: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    static STEP: Cell<u32> = const { Cell::new(0) };
    static FAIL: Cell<u32> = const { Cell::new(0) };
}

/// The call that the run is to fail at unwinds.
fn step() {
    let n = STEP.with(|s| {
        s.set(s.get() + 1);
        s.get()
    });
    if n == FAIL.with(|f| f.get()) {
        std::panic::resume_unwind(Box::new(n));
    }
}

struct D(u32);

impl Drop for D {
    fn drop(&mut self) {
        LOG.with(|l| l.borrow_mut().push(self.0));
    }
}

#[inline(never)]
fn d(n: u32) -> D {
    step();
    D(n)
}

#[inline(never)]
fn eat(x: D) -> u32 {
    step();
    x.0
}

#[inline(never)]
fn yes(b: bool) -> bool {
    step();
    b
}

fn initialized(c: bool) {
    let x;
    let y;
    if yes(c) {
        x = d(1);
        step();
        if yes(!c) {
            y = x;
        } else {
            y = d(2);
        }
        step();
        let _ = y.0;
    }
    step();
}

fn again(c: bool) {
    let mut x = d(1);
    eat(x);
    x = d(2);
    if c {
        eat(x);
        x = d(3);
        x = d(4);
        eat(x);
    } else {
        x = d(5);
    }
    step();
    if !c {
        x = d(6);
        step();
        drop(x);
    }
    step();
}

struct Pair {
    a: D,
    b: D,
    n: u32,
}

fn fields(c: bool, e: bool) -> u32 {
    let mut p = Pair { a: d(1), b: d(2), n: 3 };
    if c {
        eat(p.a);
        if e {
            p.a = d(4);
        }
    }
    if e {
        eat(p.b);
        p.b = d(5);
        eat(p.b);
        p.b = d(6);
    } else if c {
        drop(p.b);
    }
    step();
    p.n
}

enum Two {
    One(D, D),
    Other { a: D, b: Option<D> },
    None,
}

fn variants(t: Two, c: bool) -> u32 {
    let kept;
    let n = match t {
        Two::One(a, _) if yes(c) => {
            kept = a;
            1
        }
        Two::One(_, b) => {
            step();
            kept = b;
            2
        }
        Two::Other { a, b: Some(b) } if yes(c) => {
            eat(b);
            kept = a;
            3
        }
        Two::Other { b, .. } => {
            step();
            drop(b);
            4
        }
        Two::None => 5,
    };
    step();
    n
}

fn or_patterns(t: Result<D, D>, c: bool) {
    let (Ok(x) | Err(x)) = t;
    if c {
        eat(x);
    }
    step();
}

fn turns(n: u32) {
    let mut held = None;
    let mut last;
    for i in 0..n {
        last = d(10 + i);
        if yes(i % 2 == 0) {
            held = Some(last);
            continue;
        }
        if i == 3 {
            break;
        }
        step();
        eat(last);
    }
    step();
    drop(held);
    step();
}

fn array(c: bool) {
    let [a, .., z] = [d(1), d(2), d(3)];
    if c {
        eat(z);
    }
    step();
    drop(a);
}

fn cursor(c: bool, e: bool) {
    let own;
    let other = d(1);
    let r: &D = if c {
        own = d(2);
        &own
    } else {
        &other
    };
    step();
    if e && r.0 == 1 {
        eat(other);
    }
    step();
}

fn generic<T>(x: T, y: T, c: bool) -> Option<T> {
    let out = if yes(c) { Some(x) } else { None };
    step();
    if c {
        drop(y);
    }
    step();
    out
}

fn returned(c: bool) -> D {
    let x = d(1);
    let y = d(2);
    if yes(c) {
        return x;
    }
    step();
    y
}

fn two(k: u32) -> Two {
    match k {
        0 => Two::One(d(1), d(2)),
        1 => Two::Other { a: d(3), b: Some(d(4)) },
        2 => Two::Other { a: d(5), b: None },
        _ => Two::None,
    }
}

fn run(name: &str, f: &dyn Fn()) {
    print!("{name}:");
    for fail in 0.. {
        STEP.with(|s| s.set(0));
        FAIL.with(|f| f.set(fail));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        print!(" {:?}", LOG.with(|l| l.take()));
        if fail > 0 && r.is_ok() {
            break;
        }
    }
    println!();
}

fn main() {
    for c in [false, true] {
        run("initialized", &|| initialized(c));
        run("again", &|| again(c));
        run("or", &|| or_patterns(Ok(d(1)), c));
        run("or", &|| or_patterns(Err(d(2)), c));
        run("array", &|| array(c));
        run("generic", &|| drop(generic(d(1), d(2), c)));
        run("returned", &|| drop(returned(c)));
        for e in [false, true] {
            run("fields", &|| drop(fields(c, e)));
            run("cursor", &|| cursor(c, e));
        }
        for k in 0..4 {
            run("variants", &|| drop(variants(two(k), c)));
        }
    }
    for n in 0..6 {
        run("turns", &|| turns(n));
    }
}
//# output
initialized: [] [] [] []
again: [1, 2, 5, 6] [] [1] [1] [1, 2] [1, 2, 5] [1, 2, 5] [1, 2, 5, 6] [1, 2, 5, 6] [1, 2, 5, 6]
or: [1] [] [1] [1]
or: [2] [] [2] [2]
array: [2, 1, 3] [] [1] [2, 1] [2, 3, 1] [2, 1, 3]
generic: [2, 1] [] [1] [2, 1] [2, 1] [2, 1] [2, 1]
returned: [1, 2] [] [1] [2, 1] [2, 1] [1, 2]
fields: [1, 2] [] [1] [1, 2] [1, 2]
cursor: [1] [] [1] [1] [1]
fields: [2, 5, 1, 6] [] [1] [2, 1] [2, 1] [2, 5, 1] [2, 5, 1] [2, 5, 1, 6] [2, 5, 1, 6]
cursor: [1] [] [1] [1] [1] [1]
variants: [2, 1] [] [1] [1, 2] [2, 1] [2, 1] [2, 1]
variants: [4, 3] [] [3] [3, 4] [4, 3] [4, 3] [4, 3]
variants: [5] [] [5] [5] [5]
variants: [] [] []
initialized: [2, 1] [] [] [1] [1] [1] [2, 1] [2, 1] [2, 1]
again: [1, 2, 3, 4] [] [1] [1] [1, 2] [1, 2] [1, 2, 3] [1, 2, 3, 4] [1, 2, 3, 4] [1, 2, 3, 4] [1, 2, 3, 4]
or: [1] [] [1] [1] [1]
or: [2] [] [2] [2] [2]
array: [2, 3, 1] [] [1] [2, 1] [2, 3, 1] [2, 3, 1] [2, 3, 1]
generic: [2, 1] [] [1] [2, 1] [1, 2] [2, 1] [2, 1]
returned: [2, 1] [] [1] [2, 1] [2, 1]
fields: [1, 2] [] [1] [1, 2] [1, 2] [1, 2]
cursor: [1, 2] [] [1] [1, 2] [1, 2] [1, 2]
fields: [1, 2, 5, 4, 6] [] [1] [1, 2] [1, 2] [1, 2, 4] [1, 2, 4] [1, 2, 5, 4] [1, 2, 5, 4] [1, 2, 5, 4, 6] [1, 2, 5, 4, 6]
cursor: [1, 2] [] [1] [1, 2] [1, 2] [1, 2]
variants: [1, 2] [] [1] [1, 2] [1, 2] [1, 2]
variants: [4, 3] [] [3] [3, 4] [4, 3] [4, 3] [4, 3]
variants: [5] [] [5] [5] [5]
variants: [] [] []
turns: [] [] [] []
turns: [10] [] [10] [10] [10] [10]
turns: [11, 10] [] [10] [10] [11, 10] [11, 10] [11, 10] [11, 10] [11, 10] [11, 10]
turns: [11, 10, 12] [] [10] [10] [11, 10] [11, 10] [11, 10] [11, 10] [11, 12, 10] [11, 10, 12] [11, 10, 12] [11, 10, 12]
turns: [11, 10, 12, 13] [] [10] [10] [11, 10] [11, 10] [11, 10] [11, 10] [11, 12, 10] [11, 10, 12] [11, 10, 13, 12] [11, 10, 13, 12] [11, 10, 12, 13] [11, 10, 12, 13]
turns: [11, 10, 12, 13] [] [10] [10] [11, 10] [11, 10] [11, 10] [11, 10] [11, 12, 10] [11, 10, 12] [11, 10, 13, 12] [11, 10, 13, 12] [11, 10, 12, 13] [11, 10, 12, 13]
