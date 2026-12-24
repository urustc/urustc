use probing::{Set, describe, larger, mostly};

fn main() {
    let mut words = Set::new();
    let text = "the cat and the dog and the bird saw the other cat";
    let new = text.split(' ').filter(|word| words.insert(*word, str::len));
    println!("{}", new.count());
    println!("{}", describe(words.slots()));

    // Every number starts at the same slot.
    let mut numbers = Set::new();
    let new: Vec<bool> = [5, 1, 5, 9, 1, 13].map(|n| numbers.insert(n, |_| 3)).into();
    println!("{new:?}");
    println!("{}", describe(numbers.slots()));

    // A cold function can be a value, and a constant can call one.
    const SIZE: usize = larger(3);
    let steps: [fn(usize) -> usize; 2] = [larger, |n| n + 1];
    println!("{}", steps.iter().fold(SIZE, |n, step| step(n)));
    println!("{:?}", [true, false].map(mostly));
}
