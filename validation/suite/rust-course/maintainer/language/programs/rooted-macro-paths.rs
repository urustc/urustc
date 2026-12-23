// Before 2018 `::name!` is `crate::name!`, whose root also holds its
// `extern crate` items and the injected `std`; exported macros are there.
// A visibility path that no path word starts is a root path too.
//# bin main --edition=2015
extern crate core as k;

#[macro_export]
macro_rules! seven {
    () => {
        7u8
    };
}
pub mod q {
    pub use seven as r;
}

mod m {
    pub fn f() -> u8 {
        ::seven!() + ::q::r!()
    }
    #[derive(::k::clone::Clone, ::std::fmt::Debug)]
    pub struct S;
    pub mod n {
        pub(in m) fn g() -> String {
            super::g()
        }
    }
    pub fn h() -> String {
        n::g()
    }
    fn g() -> String {
        ::k::assert!(true);
        ::std::format!("x")
    }
}

fn main() {
    println!("{} {} {:?}", m::f(), m::h(), m::S.clone());
}
//# output
14 x S
