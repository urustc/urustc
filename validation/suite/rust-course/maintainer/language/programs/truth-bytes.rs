//# bin main
// A byte one variant or field keeps a `bool` in may hold any value in
// another: what copies it copies all eight bits (`src/lower/truth.rs`).
use std::hint::black_box;

#[derive(Clone, Copy)]
struct Pair(u8, u8);

#[derive(Clone, Copy)]
enum Item {
    Flags(bool, bool, u32),
    Bytes(Pair),
    One(u8),
    Nested(Option<bool>, u8),
}

#[inline(never)]
fn first(pair: &Pair) -> u8 {
    pair.0
}

#[inline(never)]
fn read(item: &Item) -> u32 {
    let copy = *item;
    match copy {
        Item::Flags(true, _, word) => word,
        Item::Flags(_, second, _) => second as u32 + 100,
        Item::Bytes(pair) => first(&pair) as u32 * 1000 + pair.1 as u32,
        Item::One(byte) => byte as u32,
        Item::Nested(Some(on), byte) => on as u32 * 2 + byte as u32,
        Item::Nested(None, byte) => byte as u32 + 7,
    }
}

// Two variants alone: the optimizer keeps the copy's bytes apart.
#[derive(Clone, Copy)]
enum Small {
    Flags(bool, bool),
    Bytes(Pair),
}

#[inline(never)]
fn small(item: &Small) -> u8 {
    let copy = *item;
    match copy {
        Small::Flags(on, other) => {
            if on {
                7
            } else {
                other as u8
            }
        }
        Small::Bytes(pair) => first(&pair),
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Tagged {
    truth: bool,
    data: Shared,
}

#[derive(Clone, Copy)]
#[repr(C)]
union Shared {
    flags: (bool, bool),
    bytes: Pair,
}

#[inline(never)]
fn tagged(item: &Tagged) -> u8 {
    let copy = *item;
    unsafe {
        if copy.truth {
            let (on, other) = copy.data.flags;
            if on { 7 } else { other as u8 }
        } else {
            let pair = copy.data.bytes;
            first(&pair)
        }
    }
}

#[inline(never)]
fn store(kind: u8, byte: u8, on: bool) -> Item {
    let mut made = Item::Flags(on, !on, byte as u32);
    if kind == 1 {
        made = Item::Bytes(Pair(byte, byte ^ 0xff));
    } else if kind == 2 {
        made = Item::One(byte);
    } else if kind == 3 {
        made = Item::Nested(on.then_some(byte & 1 == 1), byte);
    }
    let again = made;
    black_box(&again);
    again
}

#[derive(Clone, Copy)]
#[repr(C)]
union Mixed {
    on: bool,
    byte: u8,
    pair: (u8, bool),
}

#[inline(never)]
fn mixed(m: Mixed, truth: bool) -> u8 {
    let copy = m;
    unsafe {
        if truth {
            match copy.on {
                true => 3,
                false => 4,
            }
        } else {
            copy.byte
        }
    }
}

#[inline(never)]
fn set(m: &mut Mixed, truth: Option<bool>, byte: u8) -> Mixed {
    let mut copy = *m;
    match truth {
        Some(on) => copy.on = on,
        None => copy.byte = byte,
    }
    *m = copy;
    copy
}

#[inline(never)]
fn flip(flags: &mut [bool; 3], at: usize) -> usize {
    flags[at] = !flags[at];
    flags[0] ^= flags[2];
    flags.iter().filter(|&&on| on).count()
}

fn main() {
    for item in [
        Item::Bytes(Pair(202, 77)),
        Item::Bytes(Pair(55, 22)),
        Item::Flags(true, false, 7),
        Item::Flags(false, true, 8),
        Item::Flags(false, false, 8),
        Item::One(254),
        Item::Nested(Some(true), 200),
        Item::Nested(None, 201),
    ] {
        print!("{} ", read(&item));
    }
    println!();
    for byte in [202, 55, 1, 0] {
        let bytes = Pair(byte, byte + 1);
        let data = Shared { bytes };
        print!("{} {} ", small(&Small::Bytes(bytes)), tagged(&Tagged { truth: false, data }));
    }
    for flags in [(true, false), (false, true), (false, false)] {
        let data = Shared { flags };
        print!("{} ", small(&Small::Flags(flags.0, flags.1)));
        print!("{} ", tagged(&Tagged { truth: true, data }));
    }
    println!();
    for kind in 0..4 {
        for byte in [0, 1, 2, 202, 255] {
            print!("{} {} ", read(&store(kind, byte, true)), read(&store(kind, byte, false)));
        }
        println!();
    }
    let mut m = Mixed { byte: 0 };
    for (truth, byte) in [(None, 202), (Some(true), 0), (None, 55), (Some(false), 1), (None, 254)] {
        let copy = set(&mut m, truth, byte);
        print!("{} {} ", mixed(copy, truth.is_some()), mixed(m, false));
    }
    println!("{}", unsafe { Mixed { pair: (9, true) }.pair.1 });
    let mut flags = [true, false, true];
    println!("{} {} {:?}", flip(&mut flags, 1), flip(&mut flags, 2), flags);
}
//# output
202077 55022 7 101 100 254 202 208 
202 202 55 55 1 1 0 0 7 7 1 1 0 0 
0 101 1 101 2 101 202 101 255 101 
255 255 1254 1254 2253 2253 202053 202053 255000 255000 
0 0 1 1 2 2 202 202 255 255 
0 7 3 8 2 9 202 209 257 262 
202 202 3 1 55 55 4 0 254 254 true
2 1 [false, true, false]
