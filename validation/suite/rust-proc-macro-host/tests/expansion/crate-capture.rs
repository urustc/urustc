//! `$crate` is one identifier in a captured expression too.
macro_rules! describe_path {
    ($path:expr) => { introspect::describe!($path) };
}
macro_rules! root_path {
    () => { describe_path!($crate::value) };
}
const OUT: &str = root_path!();

#[cfg(rustc_oracle)]
fn main() {
    print!("{}", OUT);
}
