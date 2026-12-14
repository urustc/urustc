//! Leaf memory ownership, borrowing, provenance, and initialization primitives.
//! Compiler-specific proofs stay at their owners.

pub mod algorithm;
pub mod append_frozen;
#[path = "arena/blocks.rs"]
pub mod arena_cpp;
#[path = "arena.rs"]
pub mod arena_h;
pub mod arena_link;
pub mod arena_slice;
pub mod arena_slots;
pub mod array;
pub mod ast_node;
pub mod bad_alloc;
pub mod cpp_default;
pub mod derived;
pub mod flagless_cell;
#[path = "flat_map.rs"]
pub mod flat_map_h;
pub mod hash_chain_storage;
pub mod heap;
pub mod identifier_or_bits;
pub mod indexed;
pub mod initialized_fields;
pub mod integer_map;
pub mod lent;
pub mod lent_lookahead;
#[path = "lowir_name_table/interning.rs"]
mod lowir_name_table_cpp;
#[path = "lowir_name_table.rs"]
pub mod lowir_name_table_h;
pub mod map_slots;
pub mod node;
pub mod nullable_owned;
pub mod ordered_map;
pub mod owned;
#[path = "pointer_map.rs"]
pub mod pointer_map_h;
pub mod pointer_set;
pub mod prime_rehash;
pub mod recycled_slot;
pub mod rewind_arena;
pub mod rewind_pool;
#[path = "scratch_list.rs"]
pub mod scratch_list_h;
pub mod shared;
pub mod sort;
pub mod stable_sort;
pub mod stage;
pub mod storage_slot;
pub mod tagged_const;
pub mod trusted_slot;
pub mod typed_key;
pub mod u32_map;
pub mod unordered_set;
pub mod zeroed;
pub mod zeroed_slots;

pub use bad_alloc::BadAlloc;
pub use cpp_default::CppDefault;
pub mod bit_vector;
pub mod byte_hash;
pub mod byte_string;
pub mod deque;
pub mod exception;
pub mod sequence;
pub mod vector;
pub use exception::RuntimeError;

/// Invariance over both a cursor or scratch scope and its element type.
type ScopeBrand<'s, T> = std::marker::PhantomData<(fn(&'s ()) -> &'s (), fn(T) -> T)>;

/// Expected byte size, alignment or offset for a host-side layout assertion.
/// These widths refer to the machine running urc, independent of the output target.
pub const fn host_layout(bytes32: usize, bytes64: usize) -> usize {
    match usize::BITS {
        32 => bytes32,
        64 => bytes64,
        _ => panic!("unsupported host pointer width"),
    }
}
