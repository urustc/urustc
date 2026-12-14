//! Common representation rules for the literal port.
//!
//! Owners retain their C++ scope and drop order. Arena allocations are separate
//! from the movable owner and are addressed by raw pointers, never long-lived
//! Rust references. A retained writable owner identity must preserve its raw
//! provenance: use addr_of_mut! at the owner when direct owner observations
//! occur between demands, rather than retaining a temporary mutable reborrow
//! that those parent accesses can freeze. After retaining a writable raw owner
//! identity, derive intervening reads/writes and temporary borrows from that
//! same identity. Direct parent writes can invalidate even an addr_of_mut!
//! observer. End each conflicting temporary borrow before the next observer
//! access; UnsafeCell at an interior-mutable owner is another representation
//! option when its source lifetime requires it. Null is a null raw pointer, not a
//! sentinel allocation. A
//! temporary reference may exist only while all conflicting graph access and
//! rewind are excluded. Rewind invalidates every later allocation, including
//! allocations in the retained block; callers must restore their graphs first.
//!
//! Pointer-key tables compare addresses without dereferencing them. They do not
//! own the pointed-to objects. Shared ownership will use reference-counted
//! ownership only where the corresponding C++ owner does; an arena is not Rc.
//!
//! C++ exceptions become typed Result propagation, with cleanup at the same
//! scopes. BadAlloc is distinct from input/phase errors and internal invariants;
//! tool boundaries must preserve the original catches and exit statuses.
//! Target integers use explicit widths, unsigned arithmetic uses wrapping
//! operations, and casts truncate exactly where C++ casts do. Host size_t is
//! usize on the pinned 64-bit host. Signed overflow must follow each source's
//! explicit unsigned conversion rules, never Rust's build-mode defaults.

pub use urc_host::borrowed_stdio;
pub use urc_memory::algorithm;
pub use urc_memory::arena_cpp;
pub use urc_memory::arena_h;
pub use urc_memory::arena_slice;
pub use urc_memory::arena_slots;
pub use urc_memory::ast_node;
pub mod bit_field;
pub use urc_memory::bit_vector;
pub use urc_memory::byte_hash;
pub use urc_memory::byte_string;
#[doc(hidden)]
pub use urc_memory::initialized_fields;
pub mod decimal;
pub use urc_memory::deque;
pub mod file_input;
pub mod file_output;
pub use urc_memory::flagless_cell;
pub use urc_memory::flat_map_h;
pub use urc_memory::hash_chain_storage;
pub mod hash_map;
pub use urc_host::host_file;
pub use urc_host::host_float;
pub use urc_host::host_integer;
pub use urc_memory::heap;
pub use urc_memory::identifier_or_bits;
pub use urc_memory::indexed;
pub mod host_metrics;
pub mod host_time;
pub use urc_host::output_buffer;
pub use urc_memory::lent;
pub use urc_memory::lent_lookahead;
pub use urc_memory::map_slots;
pub use urc_memory::ordered_map;
pub mod output_stream;
pub use urc_memory::owned;
pub use urc_memory::pointer_map_h;
pub use urc_memory::pointer_set;
pub use urc_memory::prime_rehash;
pub use urc_memory::recycled_slot;
pub use urc_memory::rewind_pool;
pub mod process;
pub use urc_host::process_abi;
pub use urc_host::resource;
pub use urc_memory::scratch_list_h;
pub use urc_memory::stage;
pub mod standard_streams;
pub use urc_host::stdio;
pub mod stream;
pub use urc_memory::storage_slot;
pub use urc_memory::tagged_const;
pub use urc_memory::typed_key;
pub mod thrown;
pub use urc_host::tool_boundary;
pub use urc_memory::u32_map;
pub mod unordered_set;
pub use urc_memory::vector;
pub mod wasi_variadic;

// These are the frozen host's size_t, uintptr_t and malloc alignment rules.
// A different host needs a reviewed representation change, not silent resizing.
const _: () = assert!(std::mem::size_of::<usize>() == if cfg!(target_os = "wasi") { 4 } else { 8 });
const _: () = assert!(size_of::<*mut u8>() == size_of::<usize>());
const _: () = assert!(std::mem::align_of::<u128>() == 16);

pub use bad_alloc::BadAlloc;
#[doc(hidden)]
pub use urc_memory::bad_alloc;

pub use exception::RuntimeError;
pub use urc_memory::exception;

pub use cpp_default::CppDefault;
#[doc(hidden)]
pub use urc_memory::cpp_default;

pub use urc_memory::nullable_owned;
pub use urc_memory::sequence;
pub use urc_memory::sort;

#[cfg(not(any(
    target_os = "wasi",
    all(target_vendor = "apple", target_arch = "aarch64")
)))]
pub mod long_double;
#[cfg(target_os = "wasi")]
#[path = "long_double_wasi.rs"]
pub mod long_double;
#[cfg(all(target_vendor = "apple", target_arch = "aarch64"))]
#[path = "long_double_binary64.rs"]
pub mod long_double;

// On the SysV host these are just the ten stored bytes. Other hosts keep
// their original target-specific conversions and allocation errors.
#[inline]
pub fn load_extended80(low: u64, high: u16) -> Result<long_double::LongDouble, BadAlloc> {
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        Ok(long_double::LongDouble::from_words(low, high))
    }
    #[cfg(not(all(target_arch = "x86_64", target_os = "linux")))]
    {
        long_double::LongDouble::load_extended80(low, high)
    }
}

#[inline]
pub fn store_extended80(value: long_double::LongDouble) -> Result<(u64, u16), BadAlloc> {
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        Ok(value.words())
    }
    #[cfg(not(all(target_arch = "x86_64", target_os = "linux")))]
    {
        value.store_extended80()
    }
}

pub use urc_host::static_destructors;
pub use urc_memory::stable_sort;

#[cfg(all(target_arch = "x86_64", target_os = "linux"))]
pub mod scalar_float;

pub mod sort_move;

pub mod float_input;

pub use urc_memory::array;

pub mod string_sort;

mod process_startup;

/// Explicit source-exception propagation: the same match/From/return as `?`,
/// with a cold error edge and no intermediate Result identity wrapper.
#[doc(hidden)]
#[macro_export]
macro_rules! cpp_try {
    ($expression:expr) => {
        match $expression {
            ::std::result::Result::Ok(value) => value,
            ::std::result::Result::Err(error) => {
                ::std::hint::cold_path();
                return ::std::result::Result::Err(::std::convert::From::from(error));
            }
        }
    };
}

pub use crate::cpp_try;
pub use crate::{thrown_exception, thrown_slot};

pub mod host_environment;

pub use urc_memory::integer_map;

pub use urc_memory::shared;

pub use urc_memory::owned::probe_allocator;

pub use urc_memory::arena_link;

pub use urc_memory::derived;

pub mod reentrant;

pub use urc_memory::zeroed;
pub use urc_memory::zeroed_slots;

pub use urc_memory::node;
