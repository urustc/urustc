//! An array expression can repeat a closure whose captures are `Copy`, also
//! inside another value, and a generic one that is `Copy` by its bounds.

struct Table<F> {
    cells: [F; 3],
}

fn table<F: Fn(u32) -> u32 + Copy>(cell: F) -> Table<F> {
    Table { cells: [cell; 3] }
}

fn constant<T: Copy>(value: T) -> [T; 2] {
    let give = move || value;
    [give; 2].map(|give| give())
}

fn main() {
    let word = String::from("four");
    let step = 10;
    // The first captures a reference, the second a copied number.
    let longer = |n: u32| n + word.len() as u32;
    let next = move |n: u32| n + step;

    let mut cells = [longer; 4];
    cells.fill(longer);
    println!("{:?}", cells.map(|cell| cell(1)));
    println!("{}", table(next).cells.iter().fold(0, |n, cell| cell(n)));
    println!("{:?}", constant('c'));

    let nested = [[Some((next, "next")); 2]; 2];
    if let [_, [_, Some((cell, name))]] = nested {
        println!("{name} {}", cell(5));
    }
    let empty = [longer; 0];
    println!("{} {}", empty.len(), longer(0));
}
