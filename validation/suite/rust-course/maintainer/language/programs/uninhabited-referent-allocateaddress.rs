// A constant's reference to a type without values.
//# bin main --cfg a
#![allow(dead_code, unused, invalid_reference_casting)]
enum N {} type P = (N, u32); struct Q(u8, N);
#[cfg(a)] const X: &N = unsafe { &*(&() as *const () as *const N) };
#[cfg(b)] const X: &[N] = unsafe { std::slice::from_raw_parts(&() as *const () as *const N, 2) };
#[cfg(c)] const X: &P = unsafe { &*(&7u64 as *const u64 as *const P) };
#[cfg(d)] const X: &N = unsafe { &*(1 as *const N) };
#[cfg(e)] #[repr(align(8))] enum M {} #[cfg(e)] const X: &[M] = unsafe { std::slice::from_raw_parts(4 as *const M, 1) };
#[cfg(f)] const X: &[N; 0] = unsafe { &*(1 as *const [N; 0]) };
#[cfg(g)] const X: &[N; 2] = unsafe { &*(1 as *const [N; 2]) };
#[cfg(h)] const fn f(x: *const N) -> usize { unsafe { let y = &*x; } 3 } #[cfg(h)] const X: usize = f(1 as *const N);
#[cfg(i)] const X: *const N = 1 as *const N;
#[cfg(j)] const X: Option<&N> = unsafe { std::mem::transmute(1usize) };
#[cfg(k)] static X: &N = unsafe { &*(1 as *const N) };
fn main() { }
//# error constant reference requires inhabited storage
