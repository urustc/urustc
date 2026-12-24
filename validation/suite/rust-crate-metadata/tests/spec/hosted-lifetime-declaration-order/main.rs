//! A client gives lifetimes to a library's functions in the order in which the
//! library declares them. Each `cfg` adds one use that must be rejected.
use rules::{Log, Prefix, Rule, shorter};

struct Name(String);

impl Rule for Name {
    fn check<'log, 'me: 'log>(&'me self, log: &mut Log<'log>) {
        log.lines.push(&self.0);
    }
}

struct Fixed;

impl Rule for Fixed {
    // This bound is the reverse of the trait's.
    #[cfg(reversed_bound)]
    fn check<'log: 'me, 'me>(&'me self, log: &mut Log<'log>) {
        log.lines.push("fixed");
    }

    #[cfg(not(reversed_bound))]
    fn check<'log, 'me: 'log>(&'me self, log: &mut Log<'log>) {
        log.lines.push("fixed");
    }
}

fn choose<'x>(text: &'x str) -> [&'x str; 2] {
    let prefix = Prefix("lo");
    [shorter::<'x, 'static>("static", text), prefix.pick::<'x, 'static>("long", text)]
}

// `text` does not live for `'static`.
#[cfg(swapped_function_arguments)]
fn swapped<'x>(text: &'x str) -> &'x str {
    shorter::<'static, 'x>("static", text)
}

#[cfg(swapped_method_arguments)]
fn swapped<'x>(text: &'x str) -> &'x str {
    Prefix("lo").pick::<'static, 'x>("long", text)
}

fn main() {
    let name = Name("name".to_string());
    let mut log = Log { lines: Vec::new() };
    name.check(&mut log);
    Fixed.check(&mut log);
    println!("{:?}", log.lines);
    println!("{:?}", choose(&String::from("text")));
}
