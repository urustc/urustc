//! A closure captures each place that it compares with a constant, whatever
//! the patterns beside it: the text in `Some("a")` is selected before the
//! constant next to it, whose pattern was numbered first.

#[derive(Clone, Copy, PartialEq, Eq)]
struct Word(u32);

const ONE: Word = Word(1);

fn text(name: Option<&str>, kind: &str) -> u32 {
    let pair = (name, kind);
    let class = move || match pair {
        (Some("a"), "x") => 1,
        (Some("a" | "b"), _) => 2,
        (None, "x") => 3,
        _ => 4,
    };
    class()
}

fn word(name: Option<&str>, word: Word) -> u32 {
    let pair = (name, word);
    let class = || matches!(pair, (Some("a"), ONE));
    u32::from(class())
}

fn main() {
    let pairs = [
        (Some("a"), "x"),
        (Some("a"), "y"),
        (Some("b"), "x"),
        (None, "x"),
        (None, "y"),
    ];
    assert_eq!(pairs.map(|(name, kind)| text(name, kind)), [1, 2, 2, 3, 4]);
    let words = [(Some("a"), 1), (Some("a"), 2), (Some("b"), 1), (None, 1)];
    assert_eq!(words.map(|(name, n)| word(name, Word(n))), [1, 0, 0, 0]);
}
