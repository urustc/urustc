//! In a generic function, a closure's input and result can have the opaque
//! type that a trait method returns. Each instance knows what it stands for.
use std::fmt::Display;

trait Price {
    fn price(&self) -> impl Display;
}

struct Fixed(u32);

impl Price for Fixed {
    fn price(&self) -> impl Display {
        self.0
    }
}

struct Sale(&'static str);

impl Price for Sale {
    fn price(&self) -> impl Display {
        format!("only {}", self.0)
    }
}

fn labels<P: Price>(items: &[P]) -> Vec<String> {
    let prices = items.iter().map(|item| item.price());
    prices.map(|price| format!("<{price}>")).collect()
}

fn main() {
    println!("{:?}", labels(&[Fixed(3), Fixed(4)]));
    println!("{:?}", labels(&[Sale("two")]));
}
