// The operand of a unary operator that is a block, ? or match takes the expected type.
//# bin main
use std::ops::{Neg, Not}; use std::str::FromStr;
#[derive(Clone, Copy, Debug, Default)] struct L(i64);
impl Neg for L { type Output = L; fn neg(self) -> L { L(-self.0) } }
impl Not for L { type Output = L; fn not(self) -> L { L(!self.0) } }
impl FromStr for L { type Err = String; fn from_str(t: &str) -> Result<L, String> { t.parse().map(L).map_err(|_| "bad".into()) } }
fn p<N: FromStr>(t: &str) -> Result<N, String> where N::Err: std::fmt::Display { t.parse::<N>().map_err(|e| format!("{e}")) }
fn main() {
    { let b: L = -{ p("5").unwrap() }; println!("{b:?}"); }
    { let b: L = !match true { true => Default::default(), false => Default::default() }; println!("{b:?}"); }
    { let b: L = -loop { break p("3").unwrap(); }; println!("{b:?}"); }
    { let b: L = -if true { p("9").unwrap() } else { p("1").unwrap() }; println!("{b:?}"); }
    { let mut c = L(0); let r: Result<(), String> = (|| { c = -p("7")?; Ok(()) })(); println!("{c:?}"); }
    { let mut c = L(0); let r: Result<(), String> = (|| { c = -p("7").map_err(|e| e + "x")?; Ok(()) })(); println!("{c:?}"); }
    { let b: i64 = -{ p("5").unwrap() }; println!("{b:?}"); }
    { let b: L = - -{ p("5").unwrap() }; println!("{b:?}"); }
    { let b: L = -'a: { break 'a p("5").unwrap() }; println!("{b:?}"); }
}
//# output
L(-5)
L(-1)
L(-3)
L(-9)
L(-7)
L(-7)
-5
L(5)
L(-5)
