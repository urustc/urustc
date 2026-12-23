// A const impl without the const stability of its const-unstable trait.
//# bin main
#![feature(staged_api, const_trait_impl, const_convert)]
#![stable(feature = "probe", since = "1.0.0")]
#![allow(internal_features)]
#[stable(feature = "probe", since = "1.0.0")]
pub struct Meters(pub u32);
#[stable(feature = "probe", since = "1.0.0")]
const impl From<Meters> for u64 {
    fn from(m: Meters) -> u64 {
        m.0 as u64
    }
}
fn main() {}
//# error const stability on the impl does not match the const stability on the trait
