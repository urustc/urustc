//! The 8-byte value slot of a C++ post token: a union of an identifier
//! pointer and 64 bits (`union { const Identifier* identifier; uint64_t
//! imaginary_value; }`), with safe reads of either arm.
//!
//! Both arms span all 8 bytes, so every value, whichever arm was written
//! last, has 8 initialized bytes. Read as the pointer arm, they are a valid
//! raw pointer (one written as bits has no provenance, and this type never
//! dereferences it); read as the bits arm, they are a valid `u64` (a
//! pointer's bits lose their provenance). Neither read can be unsound, so
//! both are safe, and each costs one load, as the union read does.
//!
//! ```
//! use urc_memory::identifier_or_bits::IdentifierOrBits;
//! let id = 7u32;
//! let mut value = IdentifierOrBits::<u32> { identifier: &id };
//! assert!(std::ptr::eq(value.identifier(), &id));
//! value.imaginary_value = 0x1234;
//! assert_eq!(value.imaginary_value(), 0x1234);
//! assert_eq!(value.identifier().addr(), 0x1234);
//! ```

/// The post-token value union. Its fields stay public, so code that writes
/// or reads an arm directly keeps compiling; [`IdentifierOrBits::identifier`]
/// and [`IdentifierOrBits::imaginary_value`] read without `unsafe`.
#[repr(C)]
pub union IdentifierOrBits<Id> {
    pub identifier: *const Id,
    pub imaginary_value: u64,
}

impl<Id> Clone for IdentifierOrBits<Id> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<Id> Copy for IdentifierOrBits<Id> {}

impl<Id> IdentifierOrBits<Id> {
    const ARMS_SPAN_THE_VALUE: () = {
        assert!(size_of::<*const Id>() == size_of::<u64>());
        assert!(size_of::<Self>() == size_of::<u64>());
    };

    /// The pointer arm (a pointer without provenance if bits were written).
    #[inline(always)]
    pub const fn identifier(&self) -> *const Id {
        let () = Self::ARMS_SPAN_THE_VALUE;
        // SAFETY: both arms span all 8 bytes (asserted), so the value's
        // bytes are initialized whichever arm was written, and any 8
        // initialized bytes are a valid raw pointer, which is not
        // dereferenced here.
        unsafe { self.identifier }
    }

    /// The bits arm (a pointer's address if the pointer arm was written).
    #[inline(always)]
    pub const fn imaginary_value(&self) -> u64 {
        let () = Self::ARMS_SPAN_THE_VALUE;
        // SAFETY: both arms span all 8 bytes (asserted), so the bytes are
        // initialized, and any 8 initialized bytes are a valid `u64`.
        unsafe { self.imaginary_value }
    }
}

#[cfg(test)]
mod tests {
    use super::IdentifierOrBits;

    #[test]
    fn either_arm_reads_after_either_write() {
        let ids = [1u32, 2];
        let mut value = IdentifierOrBits::<u32> {
            identifier: std::ptr::null(),
        };
        assert!(value.identifier().is_null());
        assert_eq!(value.imaginary_value(), 0);
        value.identifier = &ids[1];
        assert!(std::ptr::eq(value.identifier(), &ids[1]));
        assert_eq!(
            value.imaginary_value(),
            std::ptr::from_ref(&ids[1]).addr() as u64
        );
        value.imaginary_value = u64::MAX;
        assert_eq!(value.imaginary_value(), u64::MAX);
        assert_eq!(value.identifier().addr(), usize::MAX);
        let copy = value;
        assert_eq!(copy.imaginary_value(), u64::MAX);
    }
}
