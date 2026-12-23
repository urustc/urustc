// The object promises a static result, but the closure gives back its input.

type Rename<'a> = Box<dyn Fn(&'a str) -> &'static str>;

fn same<'a>() -> Rename<'a> {
    Box::new(|name| name)
}

fn main() {
    println!("{}", same()("name"));
}
