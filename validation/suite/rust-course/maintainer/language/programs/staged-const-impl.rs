// A staged crate's const impl has the const stability of its trait.
//# bin main
#![feature(staged_api, const_trait_impl, const_convert)]
#![stable(feature = "probe", since = "1.0.0")]
#![allow(internal_features)]
#[stable(feature = "probe", since = "1.0.0")]
pub struct Meters(pub u32);
#[stable(feature = "probe", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "1")]
const impl From<Meters> for u64 {
    fn from(m: Meters) -> u64 {
        m.0 as u64
    }
}
#[stable(feature = "probe", since = "1.0.0")]
impl From<Meters> for u32 {
    fn from(m: Meters) -> u32 {
        m.0
    }
}
fn main() {
    println!("{} {}", u64::from(Meters(3)), u32::from(Meters(4)));
}
//# output
3 4
