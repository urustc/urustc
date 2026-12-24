// A closure without `move` borrows what it uses. Used through a reference,
// the place behind the reference is borrowed, for as long as that reference
// allows. Each capture has a lifetime of its own, so a function can return a
// closure that borrows through several of its parameters.

struct Shop {
    names: Vec<String>,
    closed: Vec<usize>,
}

struct Order {
    items: Vec<usize>,
}

impl Shop {
    // The items borrow from the order only, the iterator from both.
    fn open<'o>(&self, order: &'o Order) -> impl Iterator<Item = &'o usize> + use<'_, 'o> {
        order
            .items
            .iter()
            .filter(|item| !self.closed.contains(item))
    }

    fn total<'s, 'o>(&'s self, order: &'o Order) -> impl Fn(usize) -> usize + use<'s, 'o> {
        |least| {
            let lengths = order.items.iter().map(|&item| self.names[item].len());
            lengths.filter(|&length| length >= least).sum()
        }
    }
}

fn both<'a, 'b>(left: &'a mut Vec<u8>, right: &'b mut Vec<u8>) -> impl FnMut(u8) + use<'a, 'b> {
    |value| {
        left.push(value);
        right.push(value + 1);
    }
}

struct Pair<'a, 'b> {
    first: &'a [u8],
    second: &'b [u8],
}

fn sum<'a, 'b>(pair: &Pair<'a, 'b>) -> impl Fn(usize) -> u8 {
    |at| pair.first[at] + pair.second[at]
}

fn main() {
    let shop = Shop {
        names: ["tea", "bread", "salt"].map(String::from).to_vec(),
        closed: vec![1],
    };
    let order = Order {
        items: vec![2, 1, 0],
    };
    println!("{:?}", shop.open(&order).collect::<Vec<_>>());
    let total = shop.total(&order);
    println!("{} {}", total(0), total(4));

    let (mut left, mut right) = (vec![1], vec![2]);
    {
        let mut push = both(&mut left, &mut right);
        push(10);
        push(20);
    }
    println!("{left:?} {right:?}");

    let pair = Pair {
        first: &left,
        second: &right,
    };
    println!("{}", sum(&pair)(1));
}
