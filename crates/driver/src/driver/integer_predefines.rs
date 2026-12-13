//! Translation of dev/src/driver/integer_predefines.h.
use crate::compat::byte_string::ByteString;
use std::ops::Deref;
use std::sync::RwLockReadGuard;

pub use super::integer_predefines_cpp::target_integer_predefines;

// The guard leases the immutable process-static string through its use.
pub struct IntegerPredefines(pub(super) RwLockReadGuard<'static, Option<ByteString>>);

impl Deref for IntegerPredefines {
    type Target = ByteString;

    fn deref(&self) -> &ByteString {
        self.0.as_ref().unwrap()
    }
}
