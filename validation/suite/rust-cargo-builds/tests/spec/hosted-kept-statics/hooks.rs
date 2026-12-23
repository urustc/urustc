//! Statics that no code names, some in the sections that run at startup
//! and exit.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

pub static CALLS: AtomicU32 = AtomicU32::new(0);

extern "C" fn early() {
    CALLS.fetch_add(1, Relaxed);
}

extern "C" fn late() {
    println!("library exit {}", CALLS.load(Relaxed));
}

#[used]
#[unsafe(link_section = ".init_array")]
static STARTUP: extern "C" fn() = early;

const _: () = {
    #[used]
    #[unsafe(link_section = ".init_array.00200")]
    static NESTED: extern "C" fn() = {
        extern "C" fn nested() {
            CALLS.fetch_add(10, Relaxed);
        }
        nested
    };
};

#[used]
#[unsafe(link_section = ".fini_array")]
static EXIT: extern "C" fn() = late;

// An empty static adds nothing to its section.
#[used]
#[unsafe(link_section = ".init_array")]
static ABSENT: [extern "C" fn(); 0] = [];

#[unsafe(link_section = ".text.placed")]
#[inline(never)]
pub fn placed() -> u32 {
    CALLS.load(Relaxed)
}

#[unsafe(link_section = "placed_data")]
pub static mut WORDS: [u32; 3] = [1, 2, 3];
#[unsafe(link_section = "placed_constants")]
pub static PAIR: [u32; 2] = [7, 8];
