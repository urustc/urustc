// A closure captures what the fields of a struct expression use. This holds
// for a field with attributes too. A field that `cfg` removes captures
// nothing.

#[derive(Debug)]
struct Entry {
    length: usize,
    name: String,
}

fn by_reference(name: &String) -> Entry {
    let prefix = String::from("ab");
    let make = || Entry {
        #[cfg(all())]
        length: name.len() + prefix.len(),
        name: String::new(),
    };
    let made = make();
    println!("{prefix}");
    made
}

fn by_value(name: String) -> Entry {
    let prefix = String::from("abc");
    let make = move || Entry {
        #[allow(unused_parens)]
        length: (prefix.len()),
        #[cfg(all())]
        name,
    };
    make()
}

fn removed(name: String) -> usize {
    let make = || Entry {
        #[cfg(any())]
        length: drop(name),
        #[cfg(not(any()))]
        length: 1,
        name: String::new(),
    };
    make().length + name.len()
}

fn main() {
    let name = String::from("window");
    println!("{:?}", by_reference(&name));
    println!("{:?}", by_value(name.clone()));
    println!("{}", removed(name));
}
