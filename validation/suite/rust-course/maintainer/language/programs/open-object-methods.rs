// Methods of trait objects whose arguments are still inferred.
//# bin main
use std::sync::Arc;
mod w {
    pub trait Base<U> { fn base(&self, u: U) -> U; }
    pub trait Get { type Out; fn get(&self) -> Self::Out; }
    pub trait P<T>: Base<Vec<T>> { fn p(&self, v: &mut [T]); fn n(&self) -> u8 { 3 } }
}
struct Z; impl<T: Default> w::P<T> for Z { fn p(&self, v: &mut [T]) { v[0] = T::default(); } }
impl<T: Default> w::Base<Vec<T>> for Z { fn base(&self, mut u: Vec<T>) -> Vec<T> { u.push(T::default()); u } }
impl w::Get for u8 { type Out = u16; fn get(&self) -> u16 { *self as u16 + 1 } }
struct Pl<T>(T);
impl<T: Default + 'static> Pl<T> { fn new() -> Self { Pl(T::default()) } fn plan(&mut self) -> Arc<dyn w::P<T>> { Arc::new(Z) } }
fn mb<T: Default + 'static>() -> Box<dyn w::P<T>> { Box::new(Z) }
fn mr<'a, T: Default + 'a>() -> &'a dyn w::P<T> { &Z }
fn ob<T>(v: Box<dyn w::Get<Out = T>>) -> Box<dyn w::Get<Out = T>> { v }
fn main() {
    let mut v = vec![4u8];
    { let p = mb(); p.p(&mut v); }
    { let p = Pl::new().plan(); println!("{}", p.n()); p.p(&mut v); }
    { let p = mb(); println!("{:?}", p.base(vec![3i64])); }
    { let p = mr(); println!("{:?}", p.base(v.clone())); }
    { let ps = vec![mr(), mr()]; for p in &ps { p.p(&mut v); } }
    { let p = ob(Box::new(4u8)); println!("{}", p.get()); }
    println!("{v:?}");
}
//# output
3
[3, 0]
[0, 0]
5
[0]
