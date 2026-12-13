//! Translation of dev/src/machine/block_frequency.h.
use super::lowir_instruction_h::{Instruction, kNoId};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{BranchPrediction, Opcode};
use crate::compat::{BadAlloc, sort, vector};

pub const kBlockWeightUnit: u64 = 4096;

// C++ function-local statics: retain capacities/partial assignments across
// functions and exceptions; register each vector's destructor in declaration order.
struct WeightScratch {
    initialized: bool,
    state: Vec<u8>,
    back: Vec<u8>,
    in_back: Vec<u8>,
    next: Vec<u32>,
    post: Vec<u32>,
    stack: Vec<u32>,
    order: Vec<u32>,
    by_size: Vec<u32>,
    inner: Vec<u32>,
    parent: Vec<u32>,
    header_of: Vec<u32>,
    stamp: Vec<u32>,
    blocks: Vec<u32>,
    latch_header: Vec<u32>,
    prob: Vec<u64>,
    in_prob: Vec<u64>,
    again: Vec<u64>,
    flow: Vec<u64>,
}
impl WeightScratch {
    const fn new() -> Self {
        Self {
            initialized: false,
            state: Vec::new(),
            back: Vec::new(),
            in_back: Vec::new(),
            next: Vec::new(),
            post: Vec::new(),
            stack: Vec::new(),
            order: Vec::new(),
            by_size: Vec::new(),
            inner: Vec::new(),
            parent: Vec::new(),
            header_of: Vec::new(),
            stamp: Vec::new(),
            blocks: Vec::new(),
            latch_header: Vec::new(),
            prob: Vec::new(),
            in_prob: Vec::new(),
            again: Vec::new(),
            flow: Vec::new(),
        }
    }
}

// A C++ function-template static belongs to its instantiation. The x86
// selector and the AArch64 lifetime query use separate scratch owners.
thread_local! {
    static X86_WEIGHTS: std::cell::RefCell<std::mem::ManuallyDrop<WeightScratch>> =
        const { std::cell::RefCell::new(std::mem::ManuallyDrop::new(WeightScratch::new())) };
    static AARCH64_WEIGHTS: std::cell::RefCell<std::mem::ManuallyDrop<WeightScratch>> =
        const { std::cell::RefCell::new(std::mem::ManuallyDrop::new(WeightScratch::new())) };
}

#[inline(always)]
fn with_weight_scratch<const AARCH64: bool, R>(f: impl FnOnce(&mut WeightScratch) -> R) -> R {
    let key = if AARCH64 {
        &AARCH64_WEIGHTS
    } else {
        &X86_WEIGHTS
    };
    key.with(|cell| {
        let mut guard = cell.borrow_mut();
        f(&mut guard)
    })
}

/// Called once per registered tag after all compiler demands have ended; tags
/// are 0..18 and the static owner/callback live through host process teardown.
extern "C" fn drop_weight_vector<const AARCH64: bool>(tag: *mut std::ffi::c_void) {
    with_weight_scratch::<AARCH64, ()>(|s| match tag as usize {
        0 => drop(std::mem::take(&mut s.state)),
        1 => drop(std::mem::take(&mut s.back)),
        2 => drop(std::mem::take(&mut s.in_back)),
        3 => drop(std::mem::take(&mut s.next)),
        4 => drop(std::mem::take(&mut s.post)),
        5 => drop(std::mem::take(&mut s.stack)),
        6 => drop(std::mem::take(&mut s.order)),
        7 => drop(std::mem::take(&mut s.by_size)),
        8 => drop(std::mem::take(&mut s.inner)),
        9 => drop(std::mem::take(&mut s.parent)),
        10 => drop(std::mem::take(&mut s.header_of)),
        11 => drop(std::mem::take(&mut s.stamp)),
        12 => drop(std::mem::take(&mut s.blocks)),
        13 => drop(std::mem::take(&mut s.latch_header)),
        14 => drop(std::mem::take(&mut s.prob)),
        15 => drop(std::mem::take(&mut s.in_prob)),
        16 => drop(std::mem::take(&mut s.again)),
        17 => drop(std::mem::take(&mut s.flow)),
        _ => (),
    });
}
pub fn block_frequencies<const AARCH64: bool>(
    body: &FunctionBody,
    entry: u32,
    (succ_first, succs): (&[u32], &[u32]),
    (pred_first, preds): (&[u32], &[u32]),
    (cold, first, members, mut id): (&[u8], &[u32], &[u32], impl FnMut(u32) -> u32),
    (mut reachable, mut iteration_guard): (
        impl FnMut(u32) -> bool,
        impl FnMut(u32, u32, &[u32], &[u32], &Instruction, bool) -> bool,
    ),
    weights: &mut Vec<u64>,
) -> Result<(), BadAlloc> {
    const kOne: u64 = 1 << 20;
    const kExitShare: u64 = 32;
    const kMaxBack: u64 = kOne * (kExitShare - 1) / kExitShare;
    const kMaxFrequency: u64 = kOne << 20;
    let n = cold.len();
    crate::compat::cpp_try!(vector::assign(weights, n, 0,));
    if n == 0 {
        return Ok(());
    }
    with_weight_scratch::<AARCH64, Result<(), BadAlloc>>(|guard| {
        crate::compat::cpp_try!(build_postorder::<AARCH64>(
            guard,
            n,
            entry,
            succ_first,
            succs,
            &mut reachable
        ));
        let WeightScratch {
            back,
            in_back,
            post,
            order,
            by_size,
            inner,
            parent,
            header_of,
            stamp,
            blocks,
            latch_header,
            prob,
            in_prob,
            again,
            flow,
            ..
        } = guard;

        let loops = if first.is_empty() { 0 } else { first.len() - 1 };
        crate::compat::cpp_try!(vector::resize(by_size, loops, 0));
        for (l, size_entry) in by_size[..loops].iter_mut().enumerate() {
            *size_entry = l as u32;
        }
        sort::sort(by_size, |a, b| {
            let sa = first[a as usize + 1] - first[a as usize];
            let sb = first[b as usize + 1] - first[b as usize];
            if sa != sb { sa < sb } else { a < b }
        });
        crate::compat::cpp_try!(vector::assign(inner, n, kNoId));
        crate::compat::cpp_try!(vector::assign(parent, loops, kNoId));
        crate::compat::cpp_try!(vector::assign(header_of, n, kNoId));
        for k in (0..loops).rev() {
            let l = by_size[k] as usize;
            let h = members[first[l] as usize] as usize;
            if inner[h] != kNoId {
                parent[l] = inner[h];
            }
            for i in first[l]..first[l + 1] {
                inner[members[i as usize] as usize] = l as u32;
            }
            header_of[h] = l as u32;
        }
        let contains = |l: u32, b: u32| {
            let mut x = inner[b as usize];
            while x != kNoId {
                if x == l {
                    return true;
                }
                x = parent[x as usize];
            }
            false
        };
        crate::compat::cpp_try!(vector::assign(latch_header, n, kNoId));
        for b in 0..n {
            if inner[b] != kNoId {
                let header = members[first[inner[b] as usize] as usize];
                for k in succ_first[b]..succ_first[b + 1] {
                    if back[k as usize] != 0 && succs[k as usize] == header {
                        latch_header[b] = header;
                    }
                }
            }
        }
        crate::compat::cpp_try!(vector::assign(prob, succs.len(), 0));
        for b in 0..n {
            let ends_iteration = |edge: usize| {
                if inner[b] == kNoId {
                    return false;
                }
                let header = members[first[inner[b] as usize] as usize];
                if back[edge] != 0 && succs[edge] == header {
                    return true;
                }
                latch_header[succs[edge] as usize] == header
            };
            let (mut warm, mut exits, mut ending) = (0u32, 0u32, 0u32);
            for k in succ_first[b]..succ_first[b + 1] {
                if cold[succs[k as usize] as usize] == 0 {
                    warm += 1;
                    exits += u32::from(inner[b] != kNoId && !contains(inner[b], succs[k as usize]));
                    ending += u32::from(ends_iteration(k as usize));
                }
            }
            for k in succ_first[b]..succ_first[b + 1] {
                let k = k as usize;
                if cold[succs[k] as usize] != 0 {
                    continue;
                }
                let exit = inner[b] != kNoId && !contains(inner[b], succs[k]);
                let term = &body.instructions[body.blocks[id(b as u32) as usize].last as usize];
                let prediction = BranchPrediction(term.sub);
                prob[k] = if warm == 2
                    && term.op == Opcode::Branch
                    && prediction != BranchPrediction::None
                {
                    let on_true = term.ops[1].index == id(succs[k]);
                    let likely = on_true == (prediction == BranchPrediction::Likely);
                    if likely {
                        kOne - kOne / 2001
                    } else {
                        kOne / 2001
                    }
                } else if exits == 0
                    && warm == 2
                    && ending == 1
                    && term.op == Opcode::Branch
                    && iteration_guard(
                        inner[b],
                        members[first[inner[b] as usize] as usize],
                        inner,
                        parent,
                        term,
                        if ends_iteration(k) {
                            term.ops[1].index != id(succs[k])
                        } else {
                            term.ops[1].index == id(succs[k])
                        },
                    )
                {
                    if ends_iteration(k) {
                        kOne / 10 / ending as u64
                    } else {
                        (kOne - kOne / 10) / (warm - ending) as u64
                    }
                } else if exits == 0 || exits == warm {
                    kOne / warm as u64
                } else if exit {
                    kOne / kExitShare / exits as u64
                } else {
                    (kOne - kOne / kExitShare) / (warm - exits) as u64
                };
            }
        }
        crate::compat::cpp_try!(vector::assign(in_prob, preds.len(), 0));
        crate::compat::cpp_try!(vector::assign(in_back, preds.len(), 0));
        for b in 0..n {
            for p in pred_first[b]..pred_first[b + 1] {
                let p = p as usize;
                let pred = preds[p] as usize;
                for k in succ_first[pred]..succ_first[pred + 1] {
                    let k = k as usize;
                    if succs[k] == b as u32 {
                        in_prob[p] = prob[k];
                        in_back[p] = back[k];
                        break;
                    }
                }
            }
        }
        crate::compat::cpp_try!(vector::assign(stamp, n, 0));
        crate::compat::cpp_try!(vector::assign(again, n, 0));
        crate::compat::cpp_try!(vector::assign(flow, n, 0));
        // Explicit scratch arguments let Rust end each read before the next
        // assignment, preserving both closures' live captured-vector demands.
        let inflow = |b: u32, within: u32, backward: bool, stamp: &[u32], flow: &[u64]| {
            let mut f = 0u64;
            for p in pred_first[b as usize]..pred_first[b as usize + 1] {
                let p = p as usize;
                let pred = preds[p] as usize;
                if (within == 0 || stamp[pred] == within) && (in_back[p] != 0) == backward {
                    f = f.wrapping_add(flow[pred].wrapping_mul(in_prob[p]) / kOne);
                }
            }
            f
        };
        let settle = |b: u32, mut f: u64, again: &[u64]| {
            f = f.min(kMaxFrequency);
            if header_of[b as usize] != kNoId {
                f = (f * kOne / (kOne - again[b as usize])).min(kMaxFrequency);
            }
            f
        };
        for &l in by_size.iter() {
            let l = l as usize;
            let h = members[first[l] as usize] as usize;
            crate::compat::cpp_try!(vector::assign_copy(
                blocks,
                &members[first[l] as usize..first[l + 1] as usize],
            ));
            sort::sort(blocks, |a, b| order[a as usize] < order[b as usize]);
            for &b in blocks.iter() {
                flow[b as usize] = 0;
                stamp[b as usize] = l as u32 + 1;
            }
            flow[h] = kOne;
            for &b in blocks.iter() {
                if b as usize != h && order[b as usize] != kNoId {
                    flow[b as usize] =
                        settle(b, inflow(b, l as u32 + 1, false, stamp, flow), again);
                }
            }
            again[h] = inflow(h as u32, l as u32 + 1, true, stamp, flow).min(kMaxBack);
        }
        for k in (0..post.len()).rev() {
            let b = post[k];
            flow[b as usize] = settle(
                b,
                (if b == entry { kOne } else { 0 }) + inflow(b, 0, false, stamp, flow),
                again,
            );
        }
        for b in 0..n {
            if cold[b] == 0 && reachable(b as u32) {
                weights[b] = 1.max((flow[b] * kBlockWeightUnit + kOne / 2) / kOne);
            }
        }
        Ok(())
    })
}

fn build_postorder<const AARCH64: bool>(
    guard: &mut WeightScratch,
    n: usize,
    entry: u32,
    succ_first: &[u32],
    succs: &[u32],
    reachable: &mut impl FnMut(u32) -> bool,
) -> Result<(), BadAlloc> {
    let WeightScratch {
        initialized,
        state,
        back,
        next,
        post,
        stack,
        order,
        ..
    } = guard;
    if !*initialized {
        for tag in 0..18 {
            crate::compat::static_destructors::register(drop_weight_vector::<AARCH64>, tag);
        }
        *initialized = true;
    }
    crate::compat::cpp_try!(vector::assign(state, n, 0));
    crate::compat::cpp_try!(vector::assign(back, succs.len(), 0));
    crate::compat::cpp_try!(vector::assign(next, n, 0));
    post.clear();
    crate::compat::cpp_try!(vector::assign(stack, 1, entry));
    state[entry as usize] = 1;
    next[entry as usize] = succ_first[entry as usize];
    while let Some(&b) = stack.last() {
        let b = b as usize;
        if next[b] == succ_first[b + 1] {
            state[b] = 2;
            crate::compat::cpp_try!(vector::push(post, b as u32));
            stack.pop();
            continue;
        }
        let k = next[b] as usize;
        next[b] += 1;
        let s = succs[k] as usize;
        if state[s] == 1 {
            back[k] = 1;
        } else if state[s] == 0 && reachable(s as u32) {
            state[s] = 1;
            next[s] = succ_first[s];
            crate::compat::cpp_try!(vector::push(stack, s as u32));
        }
    }
    crate::compat::cpp_try!(vector::assign(order, n, kNoId));
    for k in 0..post.len() {
        order[post[post.len() - 1 - k] as usize] = k as u32;
    }

    Ok(())
}
