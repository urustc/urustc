"""Functions that move fields and locals on some paths, assign them again and return early.

Every call counts itself and panics when its number comes, so one program observes the destruction order of each edge of
its function. A few programs have structs of many fields, whose cleanup the compiler shares between edges."""

import random

HEAD = """use std::cell::{Cell, RefCell};
use std::panic::{self, AssertUnwindSafe};
thread_local! {
    static LOG: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    static CALLS: Cell<u32> = const { Cell::new(0) };
    static STOP: Cell<u32> = const { Cell::new(0) };
    static MADE: Cell<u32> = const { Cell::new(0) };
    static BITS: Cell<u64> = const { Cell::new(0) };
}
#[inline(never)]
fn step() {
    let n = CALLS.replace(CALLS.get() + 1);
    if n == STOP.get() { panic!("stop"); }
}
#[inline(never)]
fn pick() -> bool {
    step();
    let bits = BITS.get();
    BITS.set(bits.rotate_left(7).wrapping_mul(0x9E3779B97F4A7C15) ^ bits >> 29);
    bits & 4 != 0
}
struct Loud(u32);
impl Drop for Loud {
    fn drop(&mut self) { LOG.with_borrow_mut(|log| log.push(self.0)); }
}
#[inline(never)]
fn new() -> Loud { step(); Loud(MADE.replace(MADE.get() + 1)) }
#[inline(never)]
fn take(v: Loud) { LOG.with_borrow_mut(|log| log.push(1000 + v.0)); step(); }
struct Pair { a: Loud, b: Loud, c: u32 }
fn pair() -> Pair { Pair { a: new(), b: new(), c: 1 } }
enum Either { One(Loud), Two(Loud, Loud), Zero }
fn either() -> Either { if pick() { Either::Two(new(), new()) } else if pick() { Either::One(new()) } else { Either::Zero } }
"""

MAIN = """fn main() {
    panic::set_hook(Box::new(|_| {}));
    for bits in [5u64, 0xDEADBEEF12345678, 77777777777] {
        for stop in 0..400 {
            CALLS.set(0); STOP.set(stop); MADE.set(0); BITS.set(bits); LOG.take();
            let result = panic::catch_unwind(AssertUnwindSafe(|| run(Whole { FIELDS })));
            println!("{bits} {stop} {} {:?}", result.is_err(), LOG.take());
            if result.is_ok() { break; }
        }
    }
}
"""

# How to make a value of each type, and the ways to move it or a part of it.
VALUES = {"Loud": "new()", "Pair": "pair()", "Either": "either()", "Box<Loud>": "Box::new(new())"}
MOVES = {
    "Loud": ["take({});"],
    "Box<Loud>": ["take(*{});"],
    "Pair": ["take({}.b);", "take({}.a);", "let y = {}; take(y.b);"],
    "Either": ["match {} {{ Either::Two(p, _) => take(p), Either::One(p) => {{ step(); take(p); }} Either::Zero => step() }}"],
}


def program(seed):
    choice = random.Random(seed)
    widest = 60 if seed % 20 == 0 else 16
    fields = {f"f{at}": choice.choice(["Loud", *VALUES]) for at in range(choice.randint(3, widest))}
    whole = {f"x.{name}": kind for name, kind in fields.items()}
    kinds, moved, locals_ = dict(whole), set(), 0  # `moved` holds the places that no longer have their value on some path
    lines = []
    for _ in range(choice.randint(len(fields), 3 * len(fields))):
        choose = choice.random()
        ready = [place for place in kinds if place not in moved]
        if choose < 0.15:
            kind = choice.choice(list(VALUES))
            lines.append(f"let mut v{locals_} = {VALUES[kind]};")
            kinds[f"v{locals_}"] = kind
            locals_ += 1
        elif choose < 0.70 and ready:
            place = choice.choice(ready)
            move = choice.choice(MOVES[kinds[place]]).format(place)
            moved.add(place)
            if choice.random() < 0.75:
                move = f"if pick() {{ {move} }}" + choice.choice(["", "", " else { step(); }"])
            lines.append(move)
        elif choose < 0.85:
            place = choice.choice(list(kinds))
            lines.append(f"{place} = {VALUES[kinds[place]]};")
            moved.discard(place)
        elif choose < 0.95:
            lines.append("for _ in 0..2 { let t = new(); if pick() { take(t); } }")
        else:
            lines.append("if pick() { return; }")
    declared = ", ".join(f"{name}: {kind}" for name, kind in fields.items())
    made = ", ".join(f"{name}: {VALUES[kind]}" for name, kind in fields.items())
    body = "\n    ".join([*lines, "step();"])
    return f"{HEAD}struct Whole {{ {declared} }}\nfn run(mut x: Whole) {{\n    {body}\n}}\n{MAIN.replace('FIELDS', made)}"
