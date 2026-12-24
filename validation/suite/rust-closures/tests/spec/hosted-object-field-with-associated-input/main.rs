//! Calls through object fields whose signature has a lifetime of its own
//! and an associated type of the struct's parameter.

use std::fmt::Debug;

trait Fact {
    type Value: Debug;
    fn value(&self) -> Option<Self::Value>;
}

struct Length(Option<usize>);

impl Fact for Length {
    type Value = usize;
    fn value(&self) -> Option<usize> {
        self.0
    }
}

struct Rule<'r, T: Fact> {
    fact: T,
    then: Box<dyn Fn(&mut Vec<&'r str>, T::Value) -> bool + 'r>,
}

impl<'r, T: Fact> Rule<'r, T> {
    fn apply(&self, names: &mut Vec<&'r str>) -> bool {
        match self.fact.value() {
            Some(value) => (self.then)(names, value),
            None => false,
        }
    }
}

struct Reader<'r, T: Fact> {
    read: &'r dyn Fn(&T) -> T::Value,
    count: Box<dyn FnMut(&T::Value) -> usize>,
    finish: Box<dyn FnOnce(&str, Vec<T::Value>) -> String>,
}

impl<T: Fact> Reader<'_, T> {
    fn run(mut self, facts: &[T]) -> String {
        let values: Vec<T::Value> = facts.iter().map(|fact| (self.read)(fact)).collect();
        let last = values.iter().map(|value| (self.count)(value)).last();
        (self.finish)(&format!("{last:?}"), values)
    }
}

fn main() {
    let name = String::from("long");
    let mut names = Vec::new();
    for length in [Some(2), Some(7), None] {
        let rule = Rule {
            fact: Length(length),
            then: Box::new(|names, value| {
                if value > 3 {
                    names.push(name.as_str());
                }
                value > 3
            }),
        };
        println!("{}", rule.apply(&mut names));
    }
    println!("{names:?}");

    let mut calls = 0;
    let reader = Reader {
        read: &|length: &Length| length.0.unwrap_or(1),
        count: Box::new(move |value| {
            calls += value;
            calls
        }),
        finish: Box::new(|last, values| format!("{last} {values:?}")),
    };
    println!("{}", reader.run(&[Length(Some(4)), Length(None)]));
}
