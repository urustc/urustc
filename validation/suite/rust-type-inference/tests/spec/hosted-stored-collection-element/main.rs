//! `let parts: Vec<_> = text.split('-').collect();` leaves the element type
//! to the obligation `Vec<_>: FromIterator<&str>`. Solve it before a use of
//! an element coerces: `&parts[1]` is a `&&str`, which dereferences.
use std::fmt::Debug;

fn suffix(text: &str) -> Option<(&str, &str)> {
    match text {
        "gnu" => Some(("gnu", "")),
        "gnueabi" => Some(("gnu", "eabi")),
        _ => None,
    }
}

fn split(target: &str) -> (&str, &str) {
    let parts: Vec<_> = target.split('-').collect();
    match &*parts {
        [arch] => (*arch, ""),
        [arch, last] => {
            if let Some((env, abi)) = suffix(last) {
                (env, abi)
            } else {
                (*arch, *last)
            }
        }
        _ => ("", ""),
    }
}

fn show(value: &dyn Debug) -> String {
    format!("{value:?}")
}

fn sum(values: &[u8]) -> u8 {
    values.iter().sum()
}

fn main() {
    println!("{:?}", ["arm", "arm-gnueabi", "arm-none", "a-b-c"].map(split));

    let late: Vec<_>;
    late = "x y".split(' ').map(String::from).collect();
    let second = &late[1];
    let text: &str = second;
    println!("{text} {}", show(second));

    let (names, rows): (Vec<_>, Vec<_>) = [("a", [1, 2]), ("b", [3, 4])].into_iter().unzip();
    println!("{} {:?}", sum(&rows[1]), suffix(&names[0]));
}
