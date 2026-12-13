//! Translation of dev/src/support/telemetry.h, including its telemetry-off arm.

use std::marker::PhantomData;
use std::mem::MaybeUninit;

pub const kEnabled: bool = !cfg!(feature = "telemetry-off");
pub const kUnavailable: &std::ffi::CStr = c"statistics are unavailable in the telemetry-off build";

#[cfg(feature = "telemetry-off")]
pub use disabled::{Counter, Milliseconds, SmallCounter, note_peak};
#[cfg(not(feature = "telemetry-off"))]
pub use enabled::{Counter, Milliseconds, SmallCounter, note_peak};

/// Bind the C++ template's comparison and assignment operators separately:
/// assignment may narrow even though comparison used a wider common type.
pub trait PeakValue<Peak> {
    fn greater_than(&self, peak: &Peak) -> bool;
    fn assign_to(&self, peak: &mut Peak);
}

// Builtin scalar assignment copies. Other translated C++ types can provide
// their own operators, including observable assignment, without a blanket
// Rust implementation replacing their copy-assignment behavior.
macro_rules! scalar_peak_value {
    ($($ty:ty),* $(,)?) => {$(
        impl PeakValue<$ty> for $ty {
            fn greater_than(&self, peak: &$ty) -> bool {
                self > peak
            }
            fn assign_to(&self, peak: &mut $ty) {
                *peak = *self;
            }
        }
    )*};
}
scalar_peak_value!(
    u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, f32, f64, bool
);

// The mixed instantiations needed by source users: uint32_t, uint64_t and
// size_t. All are unsigned and compare in the wider type on the pinned host.
macro_rules! mixed_peak_value {
    ($value:ty, $peak:ty, $common:ty) => {
        impl PeakValue<$peak> for $value {
            fn greater_than(&self, peak: &$peak) -> bool {
                (*self as $common) > (*peak as $common)
            }
            fn assign_to(&self, peak: &mut $peak) {
                *peak = *self as $peak;
            }
        }
    };
}
mixed_peak_value!(u32, u64, u64);
mixed_peak_value!(u32, usize, usize);
mixed_peak_value!(u64, u32, u64);
mixed_peak_value!(u64, usize, u64);
mixed_peak_value!(usize, u32, usize);
mixed_peak_value!(usize, u64, u64);

pub mod enabled {
    use super::PeakValue;

    pub type Counter = u64;
    pub type SmallCounter = u32;
    pub type Milliseconds = f64;

    pub fn note_peak<Peak, Value: PeakValue<Peak>>(peak: &mut Peak, value: Value) {
        if value.greater_than(peak) {
            std::hint::cold_path();
            value.assign_to(peak);
        }
    }
}

/// No numeric value, read conversion or arithmetic is stored. The byte is the
/// pinned C++ empty object's size, not a counter. It is never read or written.
#[repr(C)]
pub struct NullCounter<T> {
    empty_object: MaybeUninit<u8>,
    value_type: PhantomData<fn() -> T>,
}

// C++ implicitly supplies trivial copy construction/assignment for this empty
// class, independently of T. No T object is present or copied.
impl<T> Copy for NullCounter<T> {}
impl<T> Clone for NullCounter<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Default for NullCounter<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> NullCounter<T> {
    pub fn new() -> Self {
        Self {
            empty_object: MaybeUninit::uninit(),
            value_type: PhantomData,
        }
    }
    pub fn from_value(_value: T) -> Self {
        Self {
            empty_object: MaybeUninit::uninit(),
            value_type: PhantomData,
        }
    }
    pub fn assign(&mut self, _value: T) -> &mut Self {
        self
    }
    pub fn pre_increment(&mut self) -> &mut Self {
        self
    }
    pub fn post_increment(&mut self, _dummy: i32) -> &mut Self {
        self
    }
    pub fn pre_decrement(&mut self) -> &mut Self {
        self
    }
    pub fn add_value(&mut self, _value: T) -> &mut Self {
        self
    }
    /// The unused raw operand permits the original `counter += counter`
    /// without overlapping Rust references. No operand dereference occurs.
    pub fn add_counter(&mut self, _other: *const Self) -> &mut Self {
        self
    }
    pub fn subtract_value(&mut self, _value: T) -> &mut Self {
        self
    }
}

pub mod disabled {
    use super::NullCounter;

    pub type Counter = NullCounter<u64>;
    pub type SmallCounter = NullCounter<u32>;
    pub type Milliseconds = NullCounter<f64>;

    pub fn note_peak<T, Value>(_peak: &mut NullCounter<T>, _value: Value) {}
}
