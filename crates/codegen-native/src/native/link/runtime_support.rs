//! Translation of dev/src/native/link/runtime_support.h.
//! Runtime library LowIR members: allocation, exit handlers, exceptions,
//! dynamic/bad casts, wide division and floating conversions.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportMember(pub u8);
pub const kAllocation: SupportMember = SupportMember(0);
pub const kExitHandlers: SupportMember = SupportMember(1);
pub const kExceptions: SupportMember = SupportMember(2);
pub const kDynamicCast: SupportMember = SupportMember(3);
pub const kBadCast: SupportMember = SupportMember(4);
pub const kWideDivision: SupportMember = SupportMember(5);
pub const kFloatConversion: SupportMember = SupportMember(6);
pub const kSupportMembers: SupportMember = SupportMember(7);
pub use super::runtime_support_cpp::{build_support_member, support_member_of};
