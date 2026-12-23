// An assignment whose old value's destructor unwinds still stores the new
// value, wherever the assignment stands in an expression, and nothing is
// destroyed twice.
#![allow(unused, unused_assignments)]
use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};

thread_local! {
    static BAD: Cell<u32> = const { Cell::new(0) };
    static LOG: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        LOG.with_borrow_mut(|log| log.push(self.0));
        if BAD.get() == self.0 {
            BAD.set(0);
            panic!("destructor");
        }
    }
}

struct State {
    a: Noisy,
    all: Vec<Noisy>,
    maybe: Option<Noisy>,
    boxed: Box<Noisy>,
}

fn unit_and(_: (), n: u32) -> u32 {
    n
}

fn owners(_: (), _: Noisy, _: Noisy) {}

fn number() -> u32 {
    7
}

#[unsafe(no_mangle)]
#[inline(never)]
fn plain(slot: &mut Noisy, new: Noisy) {
    *slot = new;
}

fn argument(s: &mut State) {
    unit_and(s.a = Noisy(10), number());
}

fn held_arguments(s: &mut State) {
    let (first, second) = (Noisy(20), Noisy(21));
    owners(s.a = Noisy(10), first, second);
}

fn tuple(s: &mut State) {
    let late = Noisy(20);
    let pair = (s.a = Noisy(10), late, number());
}

fn condition(s: &mut State) {
    let mut i = 0;
    while {
        s.a = Noisy(10 + i);
        number() + i < 9
    } {
        i += 1;
    }
}

fn array(s: &mut State) {
    let units = [s.a = Noisy(10), s.all[1] = Noisy(11), *s.boxed = Noisy(12)];
}

fn returned(s: &mut State) {
    let held = Noisy(20);
    return s.a = Noisy(10);
}

fn broken(s: &mut State) {
    let held = Noisy(20);
    loop {
        let inner = Noisy(21);
        break s.a = Noisy(10);
    }
}

fn nested(s: &mut State) {
    s.a = {
        s.all[0] = Noisy(10);
        Noisy(11)
    };
}

fn whole(s: &mut State) {
    s.maybe = None;
    s.maybe = Some(Noisy(10));
    s.maybe = Some(Noisy(11));
    s.boxed = Box::new(Noisy(12));
    s.all = vec![Noisy(13)];
}

fn local(_: &mut State) {
    let mut a = Noisy(10);
    let b = Noisy(20);
    if number() == 7 {
        drop(a);
    }
    a = Noisy(11);
    a = Noisy(12);
}

fn parts(_: &mut State) {
    let mut pair = (Noisy(10), Noisy(11));
    drop(pair.0);
    pair.0 = Noisy(12);
    pair.0 = Noisy(13);
    pair = (Noisy(14), Noisy(15));
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let cases: [(&str, fn(&mut State)); 12] = [
        ("plain", |s| plain(&mut s.a, Noisy(10))),
        ("argument", argument),
        ("held arguments", held_arguments),
        ("tuple", tuple),
        ("condition", condition),
        ("array", array),
        ("returned", returned),
        ("broken", broken),
        ("nested", nested),
        ("whole", whole),
        ("local", local),
        ("parts", parts),
    ];
    for (name, case) in cases {
        for bad in [0, 1, 2, 3, 4, 5, 10, 11, 12, 14] {
            let mut state = State {
                a: Noisy(1),
                all: vec![Noisy(2), Noisy(3)],
                maybe: Some(Noisy(4)),
                boxed: Box::new(Noisy(5)),
            };
            BAD.set(bad);
            let done = catch_unwind(AssertUnwindSafe(|| case(&mut state))).is_ok();
            BAD.set(0);
            let during = LOG.take();
            drop(state);
            if done && bad != 0 {
                LOG.take();
                continue;
            }
            println!("{name}, {bad} unwinds: {during:?}, then {:?}", LOG.take());
        }
    }
}
