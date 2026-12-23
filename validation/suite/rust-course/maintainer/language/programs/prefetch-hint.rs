// A prefetch's immediate operands are computed from its const argument.
//# bin main
use std::arch::x86_64::*; fn main() { let v = [1i32, 2]; unsafe { _mm_prefetch::<_MM_HINT_T0>(v.as_ptr().cast()); } println!("{}", v[1]); }
//# output
2
