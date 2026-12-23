//! Branches that are references, raw pointers and calls with an open
//! pointee meet at the raw pointer that their context asks for.
use std::ptr;

struct Slot {
    shared: *const u8,
    unique: *mut u32,
}

fn find(index: u8) -> Result<&'static u8, ()> {
    if index == 0 { Err(()) } else { Ok(&9) }
}

impl Slot {
    fn set(&mut self, value: &u8, choice: u8) -> Result<(), ()> {
        self.shared = if choice == 0 { value } else { ptr::null() };
        if choice > 1 {
            self.shared = if choice == 2 { ptr::null() } else { find(choice - 3)? };
        }
        Ok(())
    }

    fn unique(&mut self, value: &mut u32, choice: bool) {
        self.unique = if choice { value } else { ptr::null_mut() };
    }
}

fn read(at: *const u8) -> Option<u8> {
    unsafe { at.as_ref() }.copied()
}

fn pick(value: &u8, other: *const u32, choice: u8) -> *const u8 {
    match choice {
        0 => ptr::null(),
        1 => value,
        2 => other.cast(),
        _ => ptr::null(),
    }
}

fn main() {
    let (value, mut word) = (5u8, 0x0101u32);
    let mut slot = Slot { shared: ptr::null(), unique: ptr::null_mut() };
    for choice in 0..5 {
        let done = slot.set(&value, choice);
        println!("{done:?} {:?}", read(slot.shared));
    }
    for choice in [true, false] {
        slot.unique(&mut word, choice);
        println!("{:?}", unsafe { slot.unique.as_mut() }.map(|word| { *word += 1; *word }));
    }
    let word = 7u32;
    println!("{:?}", [0, 1, 2, 3].map(|choice| read(pick(&value, &word, choice))));
    let open = loop {
        if value == 5 {
            break &raw const value;
        }
        break ptr::null();
    };
    println!("{:?}", read(open));
}
