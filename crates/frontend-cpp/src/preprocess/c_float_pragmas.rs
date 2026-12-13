//! Translation of dev/src/preprocess/c_float_pragmas.h.

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CFloatPragma {
    None,
    FenvAccess,
    FpContract,
    CxLimitedRange,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum CPragmaSetting {
    #[default]
    Unspecified,
    Default,
    Off,
    On,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CFloatPragmas {
    pub fenv: CPragmaSetting,
    pub contract: CPragmaSetting,
    pub complex_range: CPragmaSetting,
}
