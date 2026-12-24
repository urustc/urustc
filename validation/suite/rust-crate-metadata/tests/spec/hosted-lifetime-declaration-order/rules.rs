//! Each function here declares its lifetimes in another order than its
//! signature names them.

pub struct Log<'r> {
    pub lines: Vec<&'r str>,
}

pub trait Rule {
    // Declared: `'r`, `'s`. Named first: `'s`.
    fn check<'r, 's: 'r>(&'s self, log: &mut Log<'r>);
}

pub fn shorter<'a, 'b: 'a>(first: &'b str, second: &'a str) -> &'a str {
    if first.len() < second.len() { first } else { second }
}

pub struct Prefix<'p>(pub &'p str);

impl<'p> Prefix<'p> {
    pub fn pick<'a, 'b: 'a>(&self, first: &'b str, second: &'a str) -> &'a str {
        if first.starts_with(self.0) { first } else { second }
    }
}
