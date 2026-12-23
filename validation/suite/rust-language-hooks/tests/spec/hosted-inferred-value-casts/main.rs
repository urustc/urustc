// A value cast to its own type with parts left out: later uses decide them.

use std::collections::BTreeMap;

fn total(numbers: &[u8]) -> u32 {
    numbers.iter().map(|&n| n as u32).sum()
}

fn main() {
    let mut numbers = Vec::new() as Vec<_>;
    numbers.push(200);
    numbers.push(100);
    println!("{}", total(&numbers));

    let mut names = BTreeMap::new() as BTreeMap<_, &str>;
    names.insert(2u16, "two");
    names.insert(1, "one");
    println!("{names:?}");

    let (mut words, mark) = (vec![], 'c') as (Vec<_>, _);
    words.push(String::from("word"));
    println!("{} {}", words[0], mark);

    let nothing = None as Option<_>;
    println!("{}", nothing.unwrap_or(7i64));

    // Only the element's default is left to decide.
    println!("{:?}", vec![1, 2] as Vec<_>);
}
