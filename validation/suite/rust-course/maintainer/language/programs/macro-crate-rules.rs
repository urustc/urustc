//# proc-macro m --extern=proc_macro
#[macro_export]
macro_rules! exported { () => {} }
//# error cannot export macro_rules! macros from a `proc-macro` crate type currently
