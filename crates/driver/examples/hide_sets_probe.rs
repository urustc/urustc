//! Validation only: private state observations of the exact mapped modules.
#![allow(dead_code, non_snake_case, non_upper_case_globals)]
use urc_driver::compat;
use urc_driver::compat::BadAlloc;
use urc_driver::identifier_table_h;
use urc_driver::identifier_table_h::Identifier;
use urc_driver::token_spelling_h::TokenSpelling;
#[path = "../../frontend-cpp/src/preprocess/macro/hide_sets/storage.rs"]
mod hide_sets_cpp;
#[path = "../../frontend-cpp/src/preprocess/macro/hide_sets.rs"]
mod hide_sets_h;
use hide_sets_h::HideSets;
use std::alloc::Layout;
use std::io::{self, Read};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
static FAIL_AFTER: AtomicIsize = AtomicIsize::new(-1);
static WATCH: AtomicBool = AtomicBool::new(false);
static TRACE: AtomicU64 = AtomicU64::new(0);
struct ProbePolicy;
impl AllocationPolicy for ProbePolicy {
    fn allocate(layout: Layout) -> bool {
        if WATCH.load(Ordering::SeqCst) {
            TRACE.store(
                mix(TRACE.load(Ordering::SeqCst), layout.size() as u64),
                Ordering::SeqCst,
            );
        }
        let n = FAIL_AFTER.load(Ordering::SeqCst);
        if n == 0 {
            FAIL_AFTER.store(-1, Ordering::SeqCst);
            return false;
        }
        if n > 0 {
            FAIL_AFTER.fetch_sub(1, Ordering::SeqCst);
        }
        true
    }
}
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy> = ProbeAllocator::new();
fn mix(mut h: u64, mut v: u64) -> u64 {
    for _ in 0..8 {
        h = (h ^ (v & 255)).wrapping_mul(1099511628211);
        v >>= 8;
    }
    h
}
fn shape(h: u64, size: usize, capacity: usize) -> u64 {
    mix(mix(h, size as u64), capacity as u64)
}
fn observe(s: &HideSets) -> u64 {
    let mut h = shape(0, s.nodes_.len(), s.nodes_.capacity());
    for n in &s.nodes_ {
        let id = n.name.map_or(u32::MAX, |name| name.id());
        for v in [
            n.parent as u64,
            n.depth as u64,
            n.jump as u64,
            id as u64,
            n.summary,
        ] {
            h = mix(h, v);
        }
    }
    h = shape(h, s.slots_.len(), s.slots_.capacity());
    for &v in &s.slots_ {
        h = mix(h, v as u64);
    }
    for v in [s.merged_set_, s.merged_other_, s.merged_result_] {
        h = mix(h, v as u64);
    }
    h = shape(h, s.merge_names_.len(), s.merge_names_.capacity());
    for &p in &s.merge_names_ {
        // Merged names belong to non-root nodes, which all have one.
        h = mix(h, p.expect("merged name").id() as u64);
    }
    let roots = s.index_roots_.borrow();
    h = shape(h, roots.len(), roots.capacity());
    for &v in &*roots {
        h = mix(h, v as u64);
    }
    let nodes = s.index_nodes_.borrow();
    h = shape(h, nodes.len(), nodes.capacity());
    for n in &*nodes {
        for v in n.child {
            h = mix(h, v as u64);
        }
    }
    let path = s.index_path_.borrow();
    h = shape(h, path.len(), path.capacity());
    for &v in &*path {
        h = mix(h, v as u64);
    }
    h
}
fn start(fail: isize) {
    TRACE.store(0, Ordering::SeqCst);
    WATCH.store(true, Ordering::SeqCst);
    FAIL_AFTER.store(fail, Ordering::SeqCst);
}
fn stop() -> u64 {
    WATCH.store(false, Ordering::SeqCst);
    FAIL_AFTER.store(-1, Ordering::SeqCst);
    TRACE.load(Ordering::SeqCst)
}
fn number<T: std::str::FromStr>(words: &mut std::str::SplitWhitespace<'_>) -> T {
    words.next().unwrap().parse().ok().unwrap()
}
fn main() {
    println!(
        "LAYOUT {} {} {} {} {}",
        size_of::<TokenSpelling>(),
        align_of::<TokenSpelling>(),
        std::mem::offset_of!(TokenSpelling, length),
        size_of::<hide_sets_h::Node>(),
        size_of::<hide_sets_h::IndexNode>()
    );
    let bytes = [b'a', 0, 255];
    let a = TokenSpelling {
        text: ptr::null(),
        length: 0,
    };
    let b = TokenSpelling {
        text: bytes.as_ptr(),
        length: 0,
    };
    let c = TokenSpelling {
        text: bytes.as_ptr(),
        length: 3,
    };
    // c names the local array, so its third byte is the array's.
    assert!(ptr::eq(c.text, bytes.as_ptr()));
    let third = bytes[2];
    println!(
        "SPELL {} {} {} {}",
        a.text.is_null() as u8,
        (b.text == bytes.as_ptr()) as u8,
        c.length,
        third
    );
    for fail in -1..5 {
        start(fail);
        let error = match HideSets::new() {
            Ok(s) => {
                drop(s);
                0
            }
            Err(_) => 1,
        };
        let trace = stop();
        println!("NEW {fail} {error} {trace}");
    }
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut words = input.split_whitespace();
    while let Some(mode) = words.next() {
        let mode: u32 = mode.parse().unwrap();
        let nids: u32 = number(&mut words);
        let nops: usize = number(&mut words);
        let ids: Vec<Identifier> = (0..nids)
            .map(|i| {
                let hash = if mode == 0 {
                    0
                } else if mode == 1 {
                    i.wrapping_mul(0x9e3779b1)
                } else {
                    (i % 4) * 64
                };
                let id = if mode == 2 {
                    if i == 1 {
                        0x40000000
                    } else if i == 2 {
                        0x7ffffffe
                    } else if i & 1 != 0 {
                        0x7ffffffe - i / 2
                    } else {
                        i / 2
                    }
                } else {
                    i
                };
                // The static empty C string is a live null-terminated
                // spelling of length zero; hide sets read only hash and id.
                Identifier::from_static(c"", 0, hash, id, 0)
            })
            .collect();
        let mut s = HideSets::new().unwrap();
        let mut results = vec![0u32];
        for _ in 0..nops {
            let op = words.next().unwrap();
            let x: usize = number(&mut words);
            let y: usize = number(&mut words);
            let fail: isize = number(&mut words);
            start(fail);
            // All names borrow the immutable ids vector declared before s.
            // Handles contain only live node ids (zero on failure).
            let answer: Result<u32, BadAlloc> = {
                match op {
                    "A" => s.add(results[x], &ids[y]),
                    "M" => s.merge(results[x], results[y]),
                    "C" => s.contains(results[x], &ids[y]).map(u32::from),
                    "P" => Ok(s.without_last(results[x])),
                    "L" => {
                        // last() is the identity of the set's newest name,
                        // which the node holds as a borrow of ids.
                        let p = s.last(results[x]);
                        let name = s.nodes_[results[x] as usize].name;
                        assert!(name.map_or(p.is_null(), |name| ptr::eq(p, name)));
                        Ok(name.map_or(u32::MAX, |name| name.id()))
                    }
                    "H" => Ok(s.common_ancestor(results[x], results[y])),
                    "D" => Ok(s.ancestor_at(results[x], y as u32)),
                    "I" => s.index_of(results[x]),
                    "S" => Ok(0),
                    _ => panic!("invalid probe operation"),
                }
            };
            let trace = stop();
            let error = answer.is_err() as u8;
            let result = answer.unwrap_or(0);
            let state = if op == "S" || error != 0 {
                observe(&s)
            } else {
                0
            };
            println!("{op} {error} {result} {} {trace} {state}", s.size());
            if op == "A" || op == "M" {
                results.push(result);
            }
        }
        println!("END {}", observe(&s));
    }
}
