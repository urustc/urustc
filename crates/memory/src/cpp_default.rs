use std::mem::MaybeUninit;

/// C++ default-initialization can leave scalar fields uninitialized. A translated
/// record supplies its exact member initializers here; Rust Default would
/// incorrectly initialize scalars or require an already valid whole record.
pub trait CppDefault: Sized {
    fn cpp_default() -> MaybeUninit<Self>;
}

macro_rules! scalar_default {
    ($($ty:ty),* $(,)?) => {$(
        impl CppDefault for $ty {
            fn cpp_default() -> MaybeUninit<Self> {
                MaybeUninit::uninit()
            }
        }
    )*};
}

scalar_default!(
    u8, i8, u16, i16, u32, i32, u64, i64, usize, isize, f32, f64, bool
);

impl<T> CppDefault for *mut T {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<T> CppDefault for *const T {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<T: ?Sized> CppDefault for &T {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<T: ?Sized> CppDefault for Option<&T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<T> CppDefault for crate::arena_link::Link<T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
