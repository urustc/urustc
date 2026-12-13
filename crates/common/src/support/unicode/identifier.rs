//! Translation of dev/src/support/unicode/identifier.h.

#[derive(Clone, Copy, Default)]
pub struct CharacterProperties {
    pub combining_class: u8,
    pub flags: u8,
}

impl CharacterProperties {
    pub fn xid_start(self) -> bool {
        self.flags & 1 != 0
    }

    pub fn xid_continue(self) -> bool {
        self.flags & 2 != 0
    }

    pub fn nfc_no(self) -> bool {
        self.flags & 4 != 0
    }

    pub fn nfc_maybe(self) -> bool {
        self.flags & 8 != 0
    }

    pub fn decomposes(self) -> bool {
        self.flags & 16 != 0
    }
}

pub use super::identifier_cpp::Properties;

pub struct NfcCheck {
    pub(super) starter_: u32,
    pub(super) following_: Vec<u32>,
    pub(super) last_class_: u8,
    pub(super) starter_decomposes_: bool,
    pub(super) maybe_: bool,
}

impl NfcCheck {
    pub(super) const NoStarter: u32 = 0x110000;
}

impl Default for NfcCheck {
    fn default() -> Self {
        Self {
            starter_: Self::NoStarter,
            following_: Vec::new(),
            last_class_: 0,
            starter_decomposes_: false,
            maybe_: false,
        }
    }
}
