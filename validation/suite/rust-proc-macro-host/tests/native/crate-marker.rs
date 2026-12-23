//! A `$crate` that a procedural macro returns still names the library whose
//! declarative macro wrote it, not this program.
fn number() -> u32 {
    7
}

macro_rules! own {
    () => {
        numbers::tools::rebuild!($crate::number() + 1)
    };
}

numbers::define_total!();

fn main() {
    println!("{} {}", numbers::sum!(), total!());
    println!("{}", own!());
}
