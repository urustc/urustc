//! Declarative macros that send paths to this library's own items through a
//! procedural macro.
pub use introspect as tools;

pub fn number() -> u32 {
    100
}

/// The procedural macro returns the `$crate` it received.
#[macro_export]
macro_rules! sum {
    () => {
        $crate::tools::rebuild!($crate::number() + 1)
    };
}

/// The macro that this defines names this library too.
#[macro_export]
macro_rules! define_total {
    () => {
        $crate::tools::rebuild! {
            macro_rules! total {
                () => { $crate::number() + 2 };
            }
        }
    };
}
