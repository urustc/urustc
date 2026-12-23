use std::ops::{Deref, DerefMut};

// A collection that starts with string literals can take a borrowed name
// later. All its elements then share the shorter lifetime. A method of the
// slice or string it dereferences to must use that lifetime, and not the
// `'static` of the first elements.

struct Table<T>(Vec<T>);

impl<T> Deref for Table<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.0
    }
}

impl<T> DerefMut for Table<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.0
    }
}

struct Label<T>(T);

impl<T> Label<T> {
    fn replace(&mut self, value: T) {
        self.0 = value;
    }
}

impl<T> Deref for Label<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

fn last<'a>(custom: &'a Option<String>) -> &'a str {
    let mut names = vec!["gcc", "clang"];
    if let Some(name) = custom {
        names.push(name);
    }
    names.last().unwrap()
}

fn letters(custom: &str) -> usize {
    let mut names = Vec::new();
    names.push("cl");
    names.push(custom);
    let mut total = 0;
    for name in names.iter() {
        total += name.len();
    }
    total
}

fn in_table(custom: &str) -> usize {
    let mut names = Table(vec!["ld", "gold"]);
    names[1] = custom;
    names.reverse();
    names.first().unwrap().len()
}

fn in_label(custom: &str) -> String {
    let mut label = Label(" none ");
    label.replace(custom);
    label.trim().to_owned()
}

fn as_slice(custom: &str) -> usize {
    let mut names = vec!["ar"];
    names.push(custom);
    let slice: &[&str] = &names;
    slice.len()
}

fn main() {
    println!("{} {}", last(&None), last(&Some("tcc".to_owned())));
    let custom = String::from(" mold ");
    println!("{}", letters(&custom));
    println!("{}", in_table(&custom));
    println!("{:?}", in_label(&custom));
    println!("{}", as_slice(&custom));
}
