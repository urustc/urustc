//! `module_path!` writes `r#` before a name that is a keyword, as the program
//! has to. It is not part of any other name.

macro_rules! place {
    ($name:ident) => {
        pub mod $name {
            pub fn place() -> &'static str {
                module_path!()
            }
        }
    };
}

mod r#type {
    place!(r#match);
    place!(plain);

    pub fn place() -> &'static str {
        concat!("<", module_path!(), ">")
    }
}

// Neither is a keyword.
mod r#raw {
    place!(union);
}

fn main() {
    println!("{} {}", r#type::place(), r#type::r#match::place());
    println!("{} {}", r#type::plain::place(), raw::union::place());
}
