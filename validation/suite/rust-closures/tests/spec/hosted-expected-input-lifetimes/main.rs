// A closure passed to a function gets the types of its inputs from the
// callable bound. Their lifetimes are inferred as well. They are `'static`
// when the bound says so, and not because the first value that decided the
// type was a string literal.

fn known(custom: &Option<String>, stem: &str) -> bool {
    let mut names = vec!["gcc", "clang"];
    if let Some(name) = custom {
        names.push(name);
    }
    names.iter().any(|name| name.eq_ignore_ascii_case(stem))
}

fn longest(custom: &str) -> usize {
    let mut names = vec!["a", "bcd"];
    names.push(custom);
    names.sort_by(|left, right| right.len().cmp(&left.len()));
    names.into_iter().map(|name| name.len()).next().unwrap()
}

fn chosen(custom: &Option<String>) -> usize {
    let mut name = Some("default");
    if let Some(custom) = custom {
        name = Some(custom);
    }
    name.map(|name| name.len()).unwrap()
}

fn short<'a, 'b>(first: &'a str, second: &'b str) -> usize {
    let mut names = vec![first];
    names.push(second);
    names.iter().filter(|name| name.len() < 3).count()
}

// This bound does say `'static`, so the closure may keep its input.
fn visit(mut action: impl FnMut(&'static str)) {
    action("one");
    action("two");
}

fn kept() -> Vec<&'static str> {
    let mut kept = Vec::new();
    visit(|name| kept.push(name));
    kept
}

fn main() {
    let custom = Some(String::from("Mold"));
    println!("{} {}", known(&custom, "mold"), known(&None, "mold"));
    println!("{}", longest("linker"));
    println!("{} {}", chosen(&custom), chosen(&None));
    println!("{}", short("ab", &String::from("abc")));
    println!("{:?}", kept());
}
