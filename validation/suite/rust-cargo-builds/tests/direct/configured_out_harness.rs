//! Tests of another target. The attribute removes the whole crate.
#![cfg(target_os = "none")]

#[test]
fn not_built() {
    missing::function();
}
