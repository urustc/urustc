//! Defines and declares what `clashing` declares and defines, with other types.
use clashing::c;

#[unsafe(no_mangle)]
extern "C" fn twice(n: i32) -> i32 {
    n * 2
}

#[unsafe(no_mangle)]
static table: [u32; 2] = [7, 9];

unsafe extern "C" {
    fn abs(n: i64) -> i64;
    fn labs(n: u32) -> u32;
    fn next(n: u64) -> u64;
}

fn main() {
    println!("{} {}", clashing::variadic(4), twice(1));
    println!("{} {}", clashing::absolute(-4), unsafe { abs(3) } as i32);
    println!("{} {}", unsafe { c::labs(-5) }, unsafe { labs(6) });
    println!("{} {}", clashing::next(1), unsafe { next(2) } as u32);
    println!("{} {}", clashing::first(), table[0]);
}
