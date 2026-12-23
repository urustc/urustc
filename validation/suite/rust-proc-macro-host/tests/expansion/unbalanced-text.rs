//! `from_str` returns an error for unbalanced delimiters. The macro handles it
//! and the compilation succeeds.
const OUT: &str = isolation::unbalanced_text!();

#[cfg(rustc_oracle)]
fn main() {
    print!("{}", OUT);
}
