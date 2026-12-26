//! Loads the plugin while other threads run, and calls it from several.

use std::ffi::{CStr, c_char, c_int, c_void};

unsafe extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}

const NOW: c_int = 2;

macro_rules! symbol {
    ($library:expr, $name:literal: $type:ty) => {{
        let address = unsafe { dlsym($library, $name.as_ptr()) };
        assert!(!address.is_null(), "{:?}", $name);
        unsafe { std::mem::transmute::<*mut c_void, $type>(address) }
    }};
}

fn main() {
    let (start, started) = std::sync::mpsc::channel::<extern "C" fn(u64) -> u64>();
    let earlier = std::thread::spawn(move || started.recv().unwrap()(100));

    // Cargo's variable for the loader has the folder of the library.
    let library = unsafe { dlopen(c"libplugin.so".as_ptr(), NOW) };
    assert!(!library.is_null(), "{:?}", unsafe {
        CStr::from_ptr(dlerror())
    });
    let add = symbol!(library, c"plugin_add": extern "C" fn(u64) -> u64);
    let mix = symbol!(library, c"plugin_mix":
        extern "C" fn(u64, u64, u64, u64, u64, u64, u64, f64) -> f64);
    let name = symbol!(library, c"plugin_name": extern "C" fn(u64) -> usize);
    let many = symbol!(library, c"plugin_many": extern "C" fn(u64) -> u64);
    let threads = symbol!(library, c"plugin_threads": extern "C" fn() -> u64);
    let variables = symbol!(library, c"plugin_variables": extern "C" fn() -> usize);

    start.send(add).unwrap();
    println!("{} {} {}", add(1), add(2), earlier.join().unwrap());
    println!("{}", mix(1, 2, 3, 4, 5, 6, 7, 0.5));
    println!("{} {}", name(10), name(200));
    println!("{:?}", [1, 2, 3, 5, 8].map(|seed| many(seed)));
    println!("{} {}", threads(), add(0));
    println!("{}", variables() == std::env::vars_os().count());
}
