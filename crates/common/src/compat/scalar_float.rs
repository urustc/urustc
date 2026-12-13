//! Frozen scalar policy; the native long-double ABI itself is in cppgm-host.
use super::long_double::LongDouble;

/// The three scalar instantiations of the frozen C++ FloatingArithmetic<T>.
/// Rust has no built-in x87 scalar; these operations keep each T's rounding.
pub trait FrozenScalar: Copy {
    fn from_extended(value: LongDouble) -> Self;
    fn extended(self) -> LongDouble;
    fn add_scalar(self, right: Self) -> Self;
    fn sub_scalar(self, right: Self) -> Self;
    fn mul_scalar(self, right: Self) -> Self;
    fn div_scalar(self, right: Self) -> Self;
}
macro_rules! native_scalar {
    ($scalar:ty, $from:ident, $to:ident) => {
        impl FrozenScalar for $scalar {
            fn from_extended(value: LongDouble) -> Self {
                value.$to()
            }
            fn extended(self) -> LongDouble {
                LongDouble::$from(self)
            }
            fn add_scalar(self, right: Self) -> Self {
                self + right
            }
            fn sub_scalar(self, right: Self) -> Self {
                self - right
            }
            fn mul_scalar(self, right: Self) -> Self {
                self * right
            }
            fn div_scalar(self, right: Self) -> Self {
                self / right
            }
        }
    };
}
native_scalar!(f32, from_float, to_float);
native_scalar!(f64, from_double, to_double);
impl FrozenScalar for LongDouble {
    fn from_extended(value: LongDouble) -> Self {
        value
    }
    fn extended(self) -> LongDouble {
        self
    }
    fn add_scalar(self, right: Self) -> Self {
        self.add_extended(right)
    }
    fn sub_scalar(self, right: Self) -> Self {
        self.sub_extended(right)
    }
    fn mul_scalar(self, right: Self) -> Self {
        self.mul_extended(right)
    }
    fn div_scalar(self, right: Self) -> Self {
        self.div_extended(right)
    }
}
