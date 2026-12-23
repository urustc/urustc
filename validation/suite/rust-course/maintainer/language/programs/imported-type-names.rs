// `type_name` of another crate's items: private modules, members of impls away
// from their type, items of function bodies, and the libraries' own.
//# lib l2
mod hidden { pub struct P; impl P { pub fn go<T>(&self, _: T) {} } pub fn free() {} pub mod deeper { pub struct Q<T>(pub T); impl<T> super::super::Open for Q<T> { fn open(&self) {} } } }
pub use hidden::{P, free}; pub use hidden::deeper::Q;
pub trait Open { fn open(&self); }
impl Open for [u8; 3] { fn open(&self) {} }
impl Open for (hidden::P, u8) { fn open(&self) {} }
impl<'a> Open for &'a P { fn open(&self) {} }
pub fn local() -> impl Default { #[derive(Default)] struct L; L }
pub fn local2<T: Default>() -> impl Default { #[derive(Default)] struct L<T>(T); L::<T>::default() }
pub fn in_closure() -> impl Fn() -> &'static str { || { struct In; fn f<T>(_: T) -> &'static str { std::any::type_name::<T>() } f(In) } }
pub fn fun() -> impl Fn() { fn inner() {} inner }
pub fn meth() -> fn() -> &'static str { struct M; impl M { fn m() -> &'static str { name(&M::m) } } M::m }
pub fn name<T>(_: &T) -> &'static str { std::any::type_name::<T>() }
pub enum En { A, B(u8) }
#[derive(Clone)] pub struct Tup(pub u8);
pub const C: fn() = hidden::free;
pub struct Host; impl Host { pub fn build<T: Default>() -> impl Default { #[derive(Default)] struct W; W } }
impl Open for Host { fn open(&self) { struct Z; println!("{}", name(&Z)); } }
//# bin u2
use l2::*;
fn main() {
    println!("{} {} {}", name(&P), name(&Q(P)), name(&free));
    println!("{}", name(&P::go::<Q<u8>>));
    println!("{} {}", name(&<[u8; 3] as Open>::open), name(&<(P, u8) as Open>::open));
    println!("{} {}", name(&<&P as Open>::open), name(&<Q<u16> as Open>::open));
    println!("{} {}", name(&local()), name(&local2::<u8>()));
    println!("{} {}", in_closure()(), name(&fun()));
    println!("{}", meth()());
    println!("{} {}", name(&En::B), name(&Tup));
    println!("{} {}", name(&<Tup as Clone>::clone), name(&C));
    println!("{}", name(&Host::build::<u8>()));
    Host.open();
    println!("{} {}", name(&std::rc::Rc::new(1)), name(&std::sync::Mutex::new(1).lock()));
    println!("{} {}", name(&[1].iter()), name(&"a".chars().map(|c| c)));
    println!("{}", name(&std::thread::spawn::<fn(), ()>));
    println!("{}", name(&<String as std::fmt::Display>::fmt));
    println!("{}", name(&<u8 as From<bool>>::from));
    println!("{}", name(&f64::sqrt));
    println!("{}", name(&std::io::stdout()));
    println!("{}", name(&<[u8]>::to_vec));
}
//# output
l2::hidden::P l2::hidden::deeper::Q<l2::hidden::P> l2::hidden::free
l2::hidden::P::go<l2::hidden::deeper::Q<u8>>
<[u8; 3] as l2::Open>::open <(l2::hidden::P, u8) as l2::Open>::open
<&l2::hidden::P as l2::Open>::open <l2::hidden::deeper::Q<u16> as l2::Open>::open
l2::local::L l2::local2::L<u8>
l2::in_closure::{{closure}}::In l2::fun::inner
l2::meth::M::m
l2::En::B::{{constructor}} l2::Tup::{{constructor}}
<l2::Tup as core::clone::Clone>::clone fn()
l2::Host::build::W
<l2::Host as l2::Open>::open::Z
alloc::rc::Rc<i32> core::result::Result<std::sync::poison::mutex::MutexGuard<'_, i32>, std::sync::poison::PoisonError<std::sync::poison::mutex::MutexGuard<'_, i32>>>
core::slice::iter::Iter<'_, i32> core::iter::adapters::map::Map<core::str::iter::Chars<'_>, u2::main::{{closure}}>
std::thread::functions::spawn<fn(), ()>
<alloc::string::String as core::fmt::Display>::fmt
<u8 as core::convert::From<bool>>::from
std::f64::<impl f64>::sqrt
std::io::stdio::Stdout
alloc::slice::<impl [u8]>::to_vec
