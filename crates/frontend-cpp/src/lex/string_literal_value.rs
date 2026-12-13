//! Translation of dev/src/lex/string_literal_value.h.
#![forbid(unsafe_code)]
use super::fundamental_type_h::FundamentalType;
use crate::compat::arena_slice::CountedByteHeader;

/// The count includes the terminating null. The little-endian code units
/// immediately follow the header in the same spelling-arena allocation.
#[repr(C)]
pub struct StringLiteralValue {
    pub count: u32,
    pub element: FundamentalType,
    pub width: u8,
    pub numeric_escapes: bool,
}

const _: () = {
    assert!(
        size_of::<StringLiteralValue>() == size_of::<CountedByteHeader<FundamentalType, bool>>()
    );
    assert!(
        align_of::<StringLiteralValue>() == align_of::<CountedByteHeader<FundamentalType, bool>>()
    );
    assert!(
        std::mem::offset_of!(StringLiteralValue, count)
            == std::mem::offset_of!(CountedByteHeader<FundamentalType, bool>, count)
    );
    assert!(
        std::mem::offset_of!(StringLiteralValue, element)
            == std::mem::offset_of!(CountedByteHeader<FundamentalType, bool>, aux_a)
    );
    assert!(
        std::mem::offset_of!(StringLiteralValue, width)
            == std::mem::offset_of!(CountedByteHeader<FundamentalType, bool>, width)
    );
    assert!(
        std::mem::offset_of!(StringLiteralValue, numeric_escapes)
            == std::mem::offset_of!(CountedByteHeader<FundamentalType, bool>, aux_b)
    );
};

impl StringLiteralValue {
    #[inline(always)]
    pub const fn into_header(self) -> CountedByteHeader<FundamentalType, bool> {
        CountedByteHeader {
            count: self.count,
            aux_a: self.element,
            width: self.width,
            aux_b: self.numeric_escapes,
        }
    }

    pub fn data(this: *const Self) -> *const u8 {
        this.wrapping_add(1).cast()
    }
}
