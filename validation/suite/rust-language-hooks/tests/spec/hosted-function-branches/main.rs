//! Branches, matches and arrays of functions, closures and function
//! pointers meet at one pointer type, whatever their ABI and safety.
type Hook = unsafe extern "C" fn(u32) -> u32;

extern "C" fn one(value: u32) -> u32 {
    value + 1
}

extern "C" fn two(value: u32) -> u32 {
    value + 2
}

unsafe extern "C" fn three(value: u32) -> u32 {
    value + 3
}

fn plain(value: u32) -> u32 {
    value * 2
}

unsafe fn raw(value: u32) -> u32 {
    value * 3
}

const CHOSEN: Option<extern "C" fn(u32) -> u32> = Some(two);
static HOOKS: [Hook; 2] = [match CHOSEN { Some(hook) => hook, None => one }; 2];

fn hook(choice: u8, given: extern "C" fn(u32) -> u32) -> Hook {
    match choice {
        0 => return one,
        1 => given,
        2 => two,
        _ => three,
    }
}

fn rust(choice: u8, given: fn(u32) -> u32) -> unsafe fn(u32) -> u32 {
    if choice == 0 {
        |value| value + 100
    } else if choice == 1 {
        plain
    } else if choice == 2 {
        given
    } else {
        raw
    }
}

fn main() {
    println!("{:?}", [0, 1, 2, 3].map(|choice| unsafe { hook(choice, one)(10) }));
    println!("{:?}", [0, 1, 2, 3].map(|choice| unsafe { rust(choice, |value| value)(10) }));
    println!("{:?}", HOOKS.map(|hook| unsafe { hook(20) }));
    let open = if HOOKS.len() == 2 { one } else { two };
    let list = [open, two, one];
    println!("{:?}", list.map(|hook| hook(0)));
    let mixed: [unsafe fn(u32) -> u32; 3] = [plain, raw, |value| value];
    println!("{:?}", mixed.map(|function| unsafe { function(4) }));
}
