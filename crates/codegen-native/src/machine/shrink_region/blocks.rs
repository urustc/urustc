//! Translation of dev/src/machine/shrink_region.cpp.

use super::shrink_region_h::{ShrinkGraph, ShrinkPlan, ShrinkRegion};
use crate::compat::{BadAlloc, vector};

pub fn framed_blocks(graph: &ShrinkGraph, framed: &mut Vec<u8>) -> Result<(), BadAlloc> {
    let n = graph.needs.len() as u32;
    crate::compat::cpp_try!(vector::assign_copy(framed, &graph.needs));
    let mut work = Vec::new();
    for b in 0..n {
        if framed[b as usize] != 0 {
            crate::compat::cpp_try!(vector::push(&mut work, b));
        }
    }
    while let Some(b) = work.pop() {
        for &s in &graph.succs[b as usize] {
            if s < n && framed[s as usize] == 0 {
                framed[s as usize] = 1;
                crate::compat::cpp_try!(vector::push(&mut work, s));
            }
        }
    }
    Ok(())
}

pub fn shrink_region(
    graph: &ShrinkGraph,
    framed: &[u8],
    mode: ShrinkPlan,
    copy_budget: u32,
    mut minimal_budget: u32,
    out: &mut ShrinkRegion,
) -> Result<bool, BadAlloc> {
    let n = graph.needs.len() as u32 as usize;
    let wide = mode == ShrinkPlan::Wide;
    let mut budget = copy_budget;
    let copyable = |b: usize, budget: u32| {
        if wide {
            graph.needs[b] == 0 && graph.tabled[b] == 0 && graph.counts[b] <= budget
        } else {
            graph.short_return[b] != 0
        }
    };
    let ShrinkRegion {
        region,
        copied,
        exits,
    } = out;
    crate::compat::cpp_try!(vector::assign(region, n, 0));
    crate::compat::cpp_try!(vector::assign(copied, n, 0));
    exits.clear();
    region[0] = 1;
    let mut work = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut work, 1, 0u32));
    let mut returns = false;
    while let Some(b) = work.pop() {
        returns = returns || graph.returns[b as usize] != 0;
        for &s in &graph.succs[b as usize] {
            let index = s as usize;
            if index >= n || (mode == ShrinkPlan::Minimal && s == 0) {
                return Ok(false);
            }
            if mode == ShrinkPlan::Minimal {
                if copied[index] != 0 {
                    continue;
                }
                let short_return = graph.short_return[index] != 0;
                if short_return
                    || (graph.needs[index] == 0
                        && graph.tabled[index] == 0
                        && graph.counts[index] <= minimal_budget)
                {
                    if !short_return {
                        minimal_budget -= graph.counts[index];
                    }
                    copied[index] = 1;
                    crate::compat::cpp_try!(vector::push(&mut work, s));
                } else if !exits.contains(&s) {
                    crate::compat::cpp_try!(vector::push(exits, s));
                }
            } else if framed[index] != 0 && (copied[index] != 0 || copyable(index, budget)) {
                if copied[index] == 0 {
                    copied[index] = 1;
                    budget = budget.wrapping_sub(graph.counts[index]);
                    crate::compat::cpp_try!(vector::push(&mut work, s));
                }
            } else if framed[index] != 0 {
                if !exits.contains(&s) {
                    crate::compat::cpp_try!(vector::push(exits, s));
                }
            } else if region[index] == 0 {
                region[index] = 1;
                crate::compat::cpp_try!(vector::push(&mut work, s));
            }
        }
    }
    Ok(returns && !exits.is_empty())
}

pub fn exit_reaching(
    graph: &ShrinkGraph,
    region: &ShrinkRegion,
    to_exit: &mut Vec<u8>,
) -> Result<(), BadAlloc> {
    let n = graph.needs.len() as u32 as usize;
    crate::compat::cpp_try!(vector::assign(to_exit, n, 0));
    let mut grew = true;
    while grew {
        grew = false;
        for b in 0..n {
            if (region.region[b] == 0 && region.copied[b] == 0) || to_exit[b] != 0 {
                continue;
            }
            for &s in &graph.succs[b] {
                let s = s as usize;
                if s >= n || (region.region[s] == 0 && region.copied[s] == 0) || to_exit[s] != 0 {
                    to_exit[b] = 1;
                    grew = true;
                    break;
                }
            }
        }
    }
    Ok(())
}
