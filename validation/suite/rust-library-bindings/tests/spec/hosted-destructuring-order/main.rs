//! When a destructuring assignment drops the values it replaces, those it
//! leaves out and its temporaries, also when one of them panics.
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind, set_hook};

thread_local!(static LOG: RefCell<String> = RefCell::new(String::new()));

fn note(text: &str) {
    LOG.with(|log| log.borrow_mut().push_str(text));
}

struct Part(&'static str);

impl Drop for Part {
    fn drop(&mut self) {
        note(self.0);
        if self.0 == "!" {
            panic!()
        }
    }
}

struct Two {
    x: Part,
    y: Part,
}

fn two(a: &'static str, b: &'static str) -> (Part, Part) {
    (Part(a), Part(b))
}

fn same(part: &Part) -> &Part {
    part
}

fn check(name: &str, body: impl FnOnce()) {
    let done = catch_unwind(AssertUnwindSafe(body)).is_ok();
    println!("{name}: {} {done}", LOG.with(|log| std::mem::take(&mut *log.borrow_mut())));
}

fn values() {
    check("tuple", || {
        let mut p = Part("p");
        (p, _) = (Part("a"), Part("b"));
        note("|");
    });
    check("call", || {
        let mut p = Part("p");
        (p, _) = two("a", "b");
        note("|");
    });
    check("local", || {
        let mut p = Part("p");
        let value = two("a", "b");
        (p, _) = value;
        note("|");
    });
    check("record", || {
        let mut p = Part("p");
        Two { x: p, .. } = Two { x: Part("a"), y: Part("b") };
        note("|");
    });
    check("array", || {
        let mut p = Part("p");
        [p, ..] = [Part("a"), Part("b"), Part("c")];
        note("|");
    });
    check("wild", || {
        let _p = Part("p");
        _ = Part("a");
        (_, _) = two("b", "c");
        note("|");
    });
    check("nested", || {
        let (mut p, mut q) = two("p", "q");
        ((p, _), (_, q)) = (two("a", "b"), two("c", "d"));
        note("|");
    });
}

fn temporaries() {
    check("place", || {
        let mut list = vec![Part("p"), Part("q")];
        (list[{ note("i"); 0 }], _, list[1]) = (Part("a"), Part("b"), Part("c"));
        note("|");
    });
    check("extended", || {
        let mut p = Part("p");
        let mut _at: *const Part = &Part("z");
        (p, _at) = (Part("a"), &Part("t"));
        note("|");
    });
    check("inner", || {
        let mut p = Part("p");
        let mut _n = 0;
        (p, _n) = (Part("a"), same(&Part("t")).0.len());
        note("|");
    });
    check("value", || {
        let mut p = Part("p");
        let _both = ({ (p, _) = two("a", "b"); }, Part("x"));
        note("|");
    });
}

fn jumps() {
    check("part panics", || {
        let (mut p, mut q) = two("p", "q");
        (p, _, q) = (Part("a"), Part("!"), Part("b"));
        note("|");
    });
    check("old value panics", || {
        let (mut p, mut q) = two("!", "q");
        (p, _, q) = (Part("a"), Part("c"), Part("b"));
        note("|");
    });
    check("place panics", || {
        let mut list = vec![Part("q")];
        (_, list[3], list[0]) = (Part("a"), Part("c"), Part("b"));
        note("|");
    });
    check("continue", || {
        let mut p = Part("p");
        for i in 0..3 {
            (p, _) = if i == 1 { continue } else { two("a", "b") };
            note("|");
        }
    });
    check("return", || {
        let mut p = Part("p");
        if std::hint::black_box(true) {
            (p, _) = if std::hint::black_box(true) { return } else { two("a", "b") };
        }
        note("|");
    });
    check("moved", || {
        let mut p = Part("p");
        if std::hint::black_box(true) {
            drop(p);
            (p, _) = two("a", "b");
        }
        note("|");
    });
}

fn main() {
    set_hook(Box::new(|_| {}));
    values();
    temporaries();
    jumps();
}
