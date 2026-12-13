//! Literal translation of support/stack_budget.h.
#[cfg(not(target_os = "wasi"))]
use crate::compat::resource::{RLIM_INFINITY, RLIMIT_STACK, read_limit};

pub fn stack_budget_bytes() -> usize {
    #[cfg(target_os = "wasi")]
    {
        4usize << 20
    }
    #[cfg(not(target_os = "wasi"))]
    {
        let kFallback: usize = (4u32 << 20) as usize;
        let kCap: usize = (256u32 << 20) as usize;
        let Some(limit) = read_limit(RLIMIT_STACK) else {
            return kFallback;
        };
        if limit.rlim_cur == RLIM_INFINITY || limit.rlim_cur / 2 > kCap as u64 {
            return kCap;
        }
        (limit.rlim_cur / 2) as usize
    }
}

pub fn stack_bytes_used(base: usize, here: usize) -> usize {
    base.abs_diff(here)
}
