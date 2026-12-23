// `type_name` of another crate's closures, nested and in methods.
//# lib l
pub fn name<T>(_: &T) -> &'static str { std::any::type_name::<T>() }
pub fn plain() -> impl Fn(u8) -> u8 { |x| x + 1 }
pub fn nested() -> impl Fn() -> &'static str { || { let inner = || 1; name(&inner) } }
pub struct S;
impl S {
    pub fn method<T: Copy>(value: T) -> impl Fn() -> T { move || value }
}
//# bin u
fn main() {
    println!("{} {}", l::name(&l::plain()), l::plain()(1));
    println!("{}", l::nested()());
    println!("{} {}", l::name(&l::S::method(3u8)), l::S::method(3u8)());
    println!("{}", l::name(&|| 0));
}
//# output
l::plain::{{closure}} 2
l::nested::{{closure}}::{{closure}}
l::S::method<u8>::{{closure}} 3
u::main::{{closure}}
