//! Constants that compare addresses: a null check of a reference, of a
//! place in an allocation and of a number.
use std::ffi::{CStr, c_char};
use std::fmt::Debug;
use std::ptr::{self, NonNull};

#[repr(transparent)]
#[derive(Clone, Copy)]
struct Name(NonNull<c_char>);

unsafe impl Sync for Name {}

impl Name {
    const fn new(text: &'static CStr) -> Name {
        match NonNull::new(text.as_ptr().cast_mut()) {
            Some(start) => Name(start),
            None => panic!("a string has an address"),
        }
    }

    fn text(self) -> &'static CStr {
        unsafe { CStr::from_ptr(self.0.as_ptr()) }
    }
}

static NAMES: [Name; 2] = [Name::new(c"first"), Name::new(c"second")];
static WORDS: [u32; 2] = [1, 2];

const CHECKS: [bool; 8] = [
    ptr::null::<u8>().is_null(),
    (8 as *const u8).is_null(),
    (&raw const WORDS).is_null(),
    // An address below the static's start is not null: the static is
    // aligned and the address is not.
    (&raw const WORDS).cast::<u8>().wrapping_sub(3).is_null(),
    (&raw const WORDS).wrapping_add(1).is_null(),
    (&[1u8, 2] as *const [u8]).is_null(),
    (&WORDS as &dyn Debug as *const dyn Debug).is_null(),
    c"".as_ptr().is_null(),
];
const SOME: Option<&[u32; 2]> = unsafe { (&raw const WORDS).as_ref() };
const NONE: Option<&u32> = unsafe { ptr::null::<u32>().as_ref() };

fn main() {
    println!("{CHECKS:?} {SOME:?} {NONE:?}");
    println!("{:?}", NAMES.map(Name::text));
}
