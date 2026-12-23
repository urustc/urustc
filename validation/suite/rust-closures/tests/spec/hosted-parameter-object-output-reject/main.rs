// `F` gives back its input's lifetime, the object promises `'static`.

fn object<'a, F>(rename: F) -> Box<dyn Fn(&'a str) -> &'static str>
where
    F: Fn(&'a str) -> &'a str + 'static,
{
    Box::new(rename)
}

fn main() {
    println!("{}", object(|name| name)("name"));
}
