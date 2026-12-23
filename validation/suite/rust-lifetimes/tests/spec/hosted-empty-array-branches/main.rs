//! An empty array's elements have lifetimes of their own, which a branch
//! relates to the other slice's.
struct Type(u8);

struct List<'a> {
    types: Vec<&'a Type>,
}

struct Arguments<'s, 'a> {
    types: &'s [Option<&'a Type>],
}

fn options<'s, 'a>(types: &'s [&'a Type]) -> &'s [Option<&'a Type>] {
    // A reference and an optional reference have the same representation.
    unsafe { std::slice::from_raw_parts(types.as_ptr().cast(), types.len()) }
}

impl<'a> List<'a> {
    fn arguments(&self, empty: bool) -> Arguments<'_, 'a> {
        let types = if empty { &[] } else { options(&self.types) };
        Arguments { types }
    }
}

fn first<'a>(types: &[&'a Type], choice: u8) -> Option<&'a Type> {
    let types = match choice {
        0 => &[],
        1 => types,
        _ => &[],
    };
    types.first().copied()
}

fn main() {
    let types = [Type(1), Type(2)];
    let list = List { types: types.iter().collect() };
    println!("{} {}", list.arguments(true).types.len(), list.arguments(false).types.len());
    println!("{:?}", [0, 1, 2].map(|choice| first(&list.types, choice).map(|ty| ty.0)));
}
