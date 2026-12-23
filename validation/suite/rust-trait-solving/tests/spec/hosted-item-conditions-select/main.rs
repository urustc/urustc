// Two implementations of `Label` match `Doors` by their headers. The condition
// on the associated type decides between them, and it is asked about the
// type the projection stands for, also where a generic body or a vtable
// selects the implementation for concrete types.

trait Label {
    fn label(&self) -> String;
}

trait Stock {
    type Good;
    fn first(&self) -> Self::Good;
}

trait Priced {
    fn price(&self) -> u32;
}

struct Apple;
struct Door;

impl Priced for Apple {
    fn price(&self) -> u32 {
        3
    }
}

struct Fruit;
struct Doors;

impl Stock for Fruit {
    type Good = Apple;
    fn first(&self) -> Apple {
        Apple
    }
}

impl Stock for Doors {
    type Good = Door;
    fn first(&self) -> Door {
        Door
    }
}

impl<S: Stock> Label for S
where
    S::Good: Priced,
{
    fn label(&self) -> String {
        format!("from {}", self.first().price())
    }
}

// `Door` has no price, so this is no second implementation for `Doors`.
impl Label for Doors {
    fn label(&self) -> String {
        "ask for a price".to_string()
    }
}

// The condition of `Filled` names one type twice, and the two may differ in
// their lifetimes until the call has decided them.
trait Fills<T> {
    fn fill(&self) -> T;
}

struct Always<T>(T);

impl<T: Clone> Fills<T> for Always<T> {
    fn fill(&self) -> T {
        self.0.clone()
    }
}

struct Filled<S, F> {
    stock: S,
    filler: F,
}

impl<S: Iterator, F: Fills<S::Item>> Iterator for Filled<S, F> {
    type Item = S::Item;
    fn next(&mut self) -> Option<S::Item> {
        self.stock.next().map(|_| self.filler.fill())
    }
}

fn filled<S: IntoIterator>(stock: S, filler: S::Item) -> Filled<S::IntoIter, Always<S::Item>> {
    let (stock, filler) = (stock.into_iter(), Always(filler));
    Filled { stock, filler }
}

fn twice<T: Label>(item: T) -> String {
    format!("{} / {}", item.label(), item.label())
}

fn main() {
    println!("{}", Fruit.label());
    println!("{}", Doors.label());
    println!("{}", twice(Fruit));
    println!("{}", twice(Doors));
    let shelves: [&dyn Label; 2] = [&Doors, &Fruit];
    for shelf in shelves {
        println!("{}", shelf.label());
    }
    let names = ["pear".to_string(), "plum".to_string()];
    for name in filled(&names, &names[1]) {
        println!("{name}");
    }
}
