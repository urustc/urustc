//! A `_` in a written type argument leaves the lifetimes of that part to be
//! inferred as well. A lifetime written beside it is required.

struct Card {
    title: &'static str,
}

struct Shelf {
    width: usize,
}

struct Slot<T>(T);

impl<T> Slot<T> {
    fn new(value: T) -> Slot<T> {
        Slot(value)
    }
}

fn same<T>(value: T) -> T {
    value
}

impl Shelf {
    fn measured<'card>(&self, cards: &[&'card Card]) -> Vec<(&'card Card, usize)> {
        let mut measured = Vec::new();
        for card in cards {
            measured.push((*card, card.title.len().min(self.width)));
        }
        measured
    }

    // The `_` is a reference to a local pair that holds a `&Card`. It requires
    // nothing of the lifetimes of `label`, `cards` and `&self`.
    fn describe(&self, label: &str, cards: &[&Card], end: &str) -> String {
        let measured = self.measured(cards);
        let mut text = String::from(label);
        for (card, width) in measured.iter().collect::<Vec<_>>() {
            text += &card.title[..*width];
            text += end;
        }
        text
    }
}

fn kept<'x>(text: &'x str) -> (&'x str, usize) {
    let slot = Slot::<&'x _>::new(text);
    same::<(&'x _, _)>((slot.0, 1))
}

// `other` is not known to live for `'x`.
#[cfg(shorter_argument)]
fn shorter<'x>(text: &'x str, other: &str) -> bool {
    same::<&'x _>(other) == text
}

#[cfg(shorter_argument_of_a_type)]
fn shorter<'x>(text: &'x str, other: &str) -> bool {
    Slot::<&'x _>::new(other).0 == text
}

#[cfg(shorter_elements)]
fn shorter<'x, const N: usize>(text: &'x str, others: [&str; N]) -> bool {
    same::<[&'x _; N]>(others).contains(&text)
}

fn main() {
    let cards = [Card { title: "atlas" }, Card { title: "poems" }];
    let shelf = Shelf { width: 4 };
    println!("{}", shelf.describe("on it: ", &[&cards[0], &cards[1]], ". "));
    println!("{:?}", kept(&String::from("map")));
}
