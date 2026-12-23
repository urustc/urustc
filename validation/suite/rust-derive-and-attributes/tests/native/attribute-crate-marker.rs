//! `$crate` is one identifier in the item an attribute macro receives, and
//! names the same crate in the item it returns.
fn number() -> u32 {
    7
}

macro_rules! function {
    ($name:ident) => {
        #[probe::stamp($name)]
        fn $name() -> u32 {
            $crate::number() + 1
        }
    };
}
function!(made);

// Written in the item's own text it is two tokens until `outer!` expands.
#[probe::stamp(inner)]
mod inner {
    macro_rules! outer {
        () => { $crate::number() + 2 };
    }
    pub fn call() -> u32 {
        outer!()
    }
}

fn main() {
    println!("{STAMP_MADE}");
    println!("{STAMP_INNER}");
    println!("{} {}", made(), inner::call());
}
