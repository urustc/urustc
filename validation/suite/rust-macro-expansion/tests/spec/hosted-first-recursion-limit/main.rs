//! Of repeated limits, the first one counts.
#![recursion_limit = "200"]
#![recursion_limit = "20"]

macro_rules! count {
    () => { 0 };
    ($head:tt $($tail:tt)*) => { 1 + count!($($tail)*) };
}

fn main() {
    // One expansion inside the other for each letter.
    println!("{}", count!(a b c d e f g h i j k l m n o p q r s t u v w x y z));
}
