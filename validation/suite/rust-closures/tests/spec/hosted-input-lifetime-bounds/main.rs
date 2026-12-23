//! A closure may use what the types of its inputs already require.
struct Table<'s>(Vec<&'s str>);

// Any scope that exists has a value that outlives its table's names.
struct Scope<'p, 's: 'p, T: 's>(&'p T, &'p mut Table<'s>);

impl<'p, 's, T> Scope<'p, 's, T> {
    fn add(&mut self, name: &'s str) -> usize {
        self.1.0.push(name);
        self.1.0.len()
    }
}

fn enter<'s, T: 's, F: FnOnce(Scope<'_, 's, T>) -> usize>(value: &T, table: &mut Table<'s>, body: F) -> usize {
    body(Scope(value, table))
}

fn both<'s, 'a: 's, E: 's>(pair: (&'a str, E), table: &mut Table<'s>) -> usize {
    enter::<'s, (&'a str, E), _>(&pair, table, |mut scope| {
        scope.add("one") + scope.add("two") + scope.0.0.len()
    })
}

fn main() {
    let mut table = Table(Vec::new());
    println!("{} {:?}", both(("abc", 5u8), &mut table), table.0);
}
