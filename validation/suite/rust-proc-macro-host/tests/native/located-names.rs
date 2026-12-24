//! A name can be located at one token and resolved as another. Its location
//! is for messages only, also where declarative macros wrote the tokens.
macro_rules! located {
    () => { hygiene::located_block!(count) };
}

macro_rules! resolved {
    ($name:ident) => {
        hygiene::resolved_block!($name here) + hygiene::resolved_block!(here $name)
    };
}

// These rules are themselves the output of a macro.
macro_rules! define {
    ($name:ident) => {
        macro_rules! $name {
            ($place:ident) => {
                hygiene::located_block!($place) + hygiene::resolved_block!(count $place)
            };
        }
    };
}
define!(nested);

fn main() {
    println!("{} {} {}", located!(), resolved!(count), nested!(count));
}
