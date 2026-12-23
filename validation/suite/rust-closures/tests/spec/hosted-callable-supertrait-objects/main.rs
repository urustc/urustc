// A trait may take its call signature from a supertrait. An object of the
// trait is called through that signature, and a closure that becomes such an
// object takes its parameter types from it. The bound's elided lifetimes
// belong to the signature, one for each reference, so a rule can be called
// with borrows of any length.
trait Rule: Fn(&u32) -> bool {}
impl<F: Fn(&u32) -> bool> Rule for F {}

trait Edit: FnMut(&mut Vec<u32>, &u32) {}
impl<F: FnMut(&mut Vec<u32>, &u32)> Edit for F {}

trait Label: FnOnce(&str) -> String {}
impl<F: FnOnce(&str) -> String> Label for F {}

// The result borrows from the one elided input.
trait Trim: Fn(&str) -> &str {}
impl<F: Fn(&str) -> &str> Trim for F {}

// The signature comes from a supertrait of the supertrait, and from the
// trait's own parameter.
trait Named: Rule {
    fn name(&self) -> &str;
}
impl Named for fn(&u32) -> bool {
    fn name(&self) -> &str {
        "odd"
    }
}
trait Measure<T>: Fn(&T) -> usize {}
impl<T, F: Fn(&T) -> usize> Measure<T> for F {}

struct Both<'r>(&'r dyn Rule, &'r dyn Rule);

impl Both<'_> {
    fn holds(&self, value: u32) -> bool {
        (self.0)(&value) && (self.1)(&value)
    }
}

fn count(rule: &dyn Rule, values: &[u32]) -> usize {
    values.iter().filter(|value| rule(value)).count()
}

fn longest<T>(measure: &dyn Measure<T>, items: &[T]) -> usize {
    items.iter().map(|item| measure(item)).max().unwrap_or(0)
}

fn describe(rule: &dyn Named, value: u32) -> String {
    format!("{} {}", rule.name(), rule(&value))
}

fn odd(value: &u32) -> bool {
    value % 2 == 1
}

fn main() {
    let even: Box<dyn Rule> = Box::new(|value| value % 2 == 0);
    println!("{} {}", count(&*even, &[1, 2, 4, 5]), even(&3));
    println!("{}", Both(&*even, &|value: &u32| *value > 2).holds(4));

    let mut kept = 0;
    let mut values = vec![1];
    {
        let mut edit: Box<dyn Edit + '_> = Box::new(|values, value| {
            values.push(*value);
            kept += 1;
        });
        edit(&mut values, &7);
        edit(&mut values, &9);
    }
    println!("{values:?} {kept}");

    let prefix = String::from("no ");
    let label: Box<dyn Label> = Box::new(move |text| prefix + text);
    println!("{}", label("name"));

    let trim: Box<dyn Trim> = Box::new(|text| &text[1..]);
    let text = String::from("[abc]");
    println!("{}", trim(&text));

    println!("{}", longest(&|item: &String| item.len(), &[text, String::new()]));
    println!("{}", describe(&(odd as fn(&u32) -> bool), 5));
}
