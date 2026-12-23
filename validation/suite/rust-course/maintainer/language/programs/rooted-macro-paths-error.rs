// From 2018 on `::name!` needs a crate; a macro that is not exported is in
// no path scope in any edition.
//# bin main --edition=2018
#[macro_export]
macro_rules! seven {
    () => {
        7u8
    };
}

fn main() {
    let _ = ::seven!();
}
//# error unresolved macro is not in textual scope or path scope
