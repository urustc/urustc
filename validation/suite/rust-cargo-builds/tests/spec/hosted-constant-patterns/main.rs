use kinds::{EMPTY, Kind, Span};
use std::cmp::Ordering;

const LESS: Ordering = Ordering::Less;

fn kind(kind: Kind) -> u8 {
    match kind {
        Kind::TEXT => 1,
        Kind::ONE => 2,
        Kind::Number(n) => n,
        Kind::Space => 0,
    }
}

fn span(span: Span, order: Ordering) -> &'static str {
    match (span, order) {
        (EMPTY, _) => "empty",
        (_, LESS) => "less",
        _ => "other",
    }
}

fn main() {
    let kinds = [Kind::Word, Kind::Number(1), Kind::Number(9), Kind::Space];
    println!("{:?}", kinds.map(kind));
    let one = Span { start: 0, end: 1 };
    println!("{} {} {}", span(EMPTY, LESS), span(one, LESS), span(one, 2.cmp(&1)));
}
