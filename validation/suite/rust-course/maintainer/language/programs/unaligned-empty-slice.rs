// A constant's reference to an unaligned empty slice.
//# bin main --cfg a
#[cfg(a)] const _: &[u16] = unsafe { std::slice::from_raw_parts(3 as *const u16, 0) };
#[cfg(b)] const _: &u16 = unsafe { &*(3 as *const u16) };
#[cfg(c)] const X: &[u16] = unsafe { &*std::ptr::slice_from_raw_parts(3 as *const u16, 0) };
#[cfg(d)] static X: &[u16] = unsafe { std::slice::from_raw_parts(3 as *const u16, 0) };
#[cfg(e)] const X: (u8, &()) = unsafe { (1, &*(0 as *const ())) };
#[cfg(f)] struct A<T>(T); #[cfg(f)] impl<T> A<T> { const X: &[T] = unsafe { std::slice::from_raw_parts(3 as *const T, 0) }; }
#[cfg(g)] const X: bool = unsafe { std::mem::transmute(3u8) };
#[cfg(h)] #[repr(align(16))] struct E; #[cfg(h)] const X: &E = unsafe { &*(0x24usize as *const E) };
fn main() { #[cfg(f)] println!("{}", A::<u16>::X.len()); }
//# error constant reference is unaligned
