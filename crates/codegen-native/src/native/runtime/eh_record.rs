//! Translation of dev/src/native/runtime/eh_record.h.
//! Handler records retain the previous top, landing, RBP, RSP and saved GPRs.
//! Aligned saved RBP carries cleanup/active state in its low bits. O1 records
//! nest below the static frame unless stack_alloc requires individual slots;
//! the selector places them, the emitter fills them, and the runtime walks them.
pub const kEhRecordBytes: u32 = 80;
pub const kEhPrev: i32 = 0;
pub const kEhTarget: i32 = 8;
pub const kEhRbp: i32 = 16;
pub const kEhRsp: i32 = 24;
pub const kEhSaved: i32 = 32;
pub const kEhTry: u8 = 0;
pub const kEhCleanup: u8 = 1;
pub const kEhActive: u8 = 2;
pub const kEhStateBits: u8 = 3;
