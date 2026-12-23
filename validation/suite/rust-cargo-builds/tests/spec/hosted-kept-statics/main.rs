#[used]
#[unsafe(link_section = ".fini_array")]
static EXIT: extern "C" fn() = {
    extern "C" fn exit() {
        println!("program exit");
    }
    exit
};

fn main() {
    let words = unsafe {
        hooks::WORDS[1] += 5;
        hooks::WORDS
    };
    println!("{} {words:?} {:?}", hooks::placed(), hooks::PAIR);
}
