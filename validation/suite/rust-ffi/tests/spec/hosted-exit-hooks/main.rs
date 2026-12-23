//! `#[used]` keeps a private static that the source never names.
#[used]
#[unsafe(link_section = ".init_array")]
static STARTUP: extern "C" fn() = {
    extern "C" fn startup() {
        println!("startup");
    }
    startup
};

#[used]
#[unsafe(link_section = ".fini_array")]
static EXIT: extern "C" fn() = {
    extern "C" fn exit() {
        println!("exit");
    }
    exit
};

fn main() {
    println!("main");
}
