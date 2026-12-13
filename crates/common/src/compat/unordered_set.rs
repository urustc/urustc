//! Compiler termination policy for static set initializers.

pub use urc_memory::unordered_set::*;

pub trait StaticSetInsert<K: SetKey> {
    fn insert_static(&mut self, key: &K::View);
}

impl<K: SetKey> StaticSetInsert<K> for UnorderedSet<K> {
    #[inline]
    fn insert_static(&mut self, key: &K::View) {
        self.insert_or_terminate(key, super::process::terminate);
    }
}
