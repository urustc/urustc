//! A trait may get its call signature from a supertrait, as in `trait Rule: Fn(u32) -> bool`. A closure that a bound by
//! the trait expects takes its parameter types, its result and its kind from that supertrait.
trait Rule: Fn(u32) -> bool {}
impl<F: Fn(u32) -> bool> Rule for F {}

trait Strict: Rule {}
impl<F: Rule> Strict for F {}

trait Step<S>: FnMut(&mut S) -> Option<u32> {}
impl<S, F: FnMut(&mut S) -> Option<u32>> Step<S> for F {}

// The result borrows from the input that the trait's lifetime names.
trait Trim<'a>: Fn(&'a str, &str) -> &'a str {}
impl<'a, F: Fn(&'a str, &str) -> &'a str> Trim<'a> for F {}

// The result borrows from the input of the supertrait's own lifetime.
trait Answer<'a>: for<'b> Fn(&'a str, &'b str) -> &'b str {}
impl<'a, F: for<'b> Fn(&'a str, &'b str) -> &'b str> Answer<'a> for F {}

fn count(rule: impl Rule) -> usize {
    (0..20).filter(|&value| rule(value)).count()
}

// The weaker bound does not make the closure an `FnOnce` only.
fn twice<R: Strict + FnOnce(u32) -> bool>(rule: R) -> bool {
    rule(1) && rule(2)
}

fn total<S>(mut state: S, mut step: impl Step<S>) -> u32 {
    let mut sum = 0;
    while let Some(value) = step(&mut state) {
        sum += value;
    }
    sum
}

fn trimmed(trim: impl for<'a> Trim<'a>, end: &str) -> usize {
    let line = String::from("value;");
    trim(&line, end).len()
}

// An object's own lifetime is chosen by each call too.
fn trimmed_by(trim: &dyn for<'a> Trim<'a>, end: &str) -> usize {
    let line = String::from("other;;");
    trim(&line, end).len()
}

fn answered<'t>(answer: &dyn for<'a> Answer<'a>, text: &'t str) -> &'t str {
    let question = String::from("which?");
    answer(&question, text)
}

// A closure returned as such a trait takes its types from it too.
fn at_least(limit: u32) -> impl Strict {
    move |value| value.checked_sub(limit).is_some()
}

fn main() {
    println!("{} {}", count(|value| value.is_power_of_two()), count(at_least(15)));
    println!("{}", twice(|value| value.pow(2) < 5));

    let mut steps = 0;
    let sum = total(vec![1, 2, 3], |rest| {
        steps += 1;
        rest.pop()
    });
    println!("{sum} in {steps}");

    println!("{}", trimmed(|line, end| line.strip_suffix(end).unwrap_or(line), ";"));
    println!("{}", trimmed_by(&|line, end| line.trim_end_matches(end), ";"));
    println!("{}", answered(&|question, text| &text[question.len()..], "right: left"));
}
