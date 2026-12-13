//! Translation of dev/src/machine_model.h.

#[derive(Clone, Copy, Default)]
pub struct Range {
    pub first: u32,
    pub count: u32,
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocationKind(pub u8);
impl LocationKind {
    pub const None: Self = Self(0);
    pub const Register: Self = Self(1);
    pub const IncomingStack: Self = Self(2);
    pub const FrameObject: Self = Self(3);
    pub const Local: Self = Self(4);
}

#[derive(Clone, Copy)]
pub struct Location {
    pub kind: LocationKind,
    pub index: u32,
    pub offset: i64,
}

#[derive(Clone, Copy)]
pub struct FrameObject {
    pub bytes: u64,
    pub alignment: u32,
    pub identity: u32,
}

pub type Effect = u16;
pub const ReadMemory: Effect = 1;
pub const WriteMemory: Effect = 2;
pub const ReadGlobal: Effect = 4;
pub const WriteGlobal: Effect = 8;
pub const Call: Effect = 16;
pub const Control: Effect = 32;
pub const MayTrap: Effect = 64;
pub const MayThrow: Effect = 128;

pub fn spelling(effect: Effect) -> &'static [u8] {
    match effect {
        ReadMemory => b"read_memory",
        WriteMemory => b"write_memory",
        ReadGlobal => b"read_global",
        WriteGlobal => b"write_global",
        Call => b"call",
        Control => b"control",
        MayTrap => b"may_trap",
        MayThrow => b"may_throw",
        _ => b"",
    }
}
