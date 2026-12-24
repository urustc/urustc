//! A constant's initializer may name a call that is not `const` where
//! control never arrives: after a statement that diverges, or where an
//! operand of the call does. A branch that is only not taken still counts.

/// Gives a type to an expression. It is not `const`.
fn same_type<T>(left: T, _right: T) -> T {
    left
}

/// Checks the types of both operands and evaluates one of them.
macro_rules! first_of {
    ($left:expr, $right:expr) => {{
        let left = $left;
        if false {
            loop {}
            same_type(left, $right)
        } else {
            left
        }
    }};
}

const FIRST: u16 = first_of!(300, 7_u16);
static SECOND: [u8; first_of!(3, 4)] = [first_of!(5, 6); 3];

const OPERAND: u32 = if FIRST == 300 { 11 } else { same_type(loop {}, 1) };

const LABELLED: char = 'found: {
    if FIRST > 1 {
        break 'found same_char('y');
        same_type('a', 'b');
    }
    'n'
};

const fn same_char(value: char) -> char {
    value
}

struct Table<T>(T);

impl<T> Table<T> {
    const LEN: usize = {
        if false {
            let _len: usize = panic!("not evaluated");
            same_type(1, 2)
        } else {
            size_of::<T>()
        }
    };
}

#[cfg(branch_not_taken)]
const BRANCH: u8 = if false { same_type(1, 2) } else { 3 };

#[cfg(after_other_loop)]
const AFTER: u8 = {
    while FIRST == 0 {}
    same_type(1, 2)
};

fn main() {
    println!("{FIRST} {SECOND:?} {OPERAND} {LABELLED}");
    println!("{} {}", Table::<u64>::LEN, const { first_of!('c', 'd') });
}
