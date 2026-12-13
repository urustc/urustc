//! Ordered observations shared by the two LowIR layout probes.
macro_rules! enum_layout {
    ($out:ident, $ty:ident, variants [$($value:ident),+ $(,)?]) => {
        $(enum_layout!(@entry $out, $ty, $value, $ty::$value);)+
    };
    ($out:ident, $ty:ident, constants [$($value:ident),+ $(,)?]) => {
        $(enum_layout!(@entry $out, $ty, $value, $value);)+
    };
    (@entry $out:ident, $ty:ident, $value:ident, $path:path) => {
        writeln!($out, concat!("enum ", stringify!($ty), " ", stringify!($value), " {} {} {}"),
                 $path.0, std::mem::size_of::<$ty>(), std::mem::align_of::<$ty>()).unwrap();
    };
}

pub(crate) use enum_layout;
