// A box owns its contents. A place inside is as mutable as the place that
// holds the box, and can be moved out of like a field of a local.

struct Name(String);

struct Record {
    name: Name,
    counts: [u32; 3],
    next: Option<Box<Record>>,
}

fn record(name: &str) -> Box<Record> {
    Box::new(Record { name: Name(name.to_string()), counts: [1, 2, 3], next: None })
}

// A mutable binding allows writes and mutable borrows at any depth.
fn change(mut record: Box<Record>, at: usize) -> Box<Record> {
    record.counts[at] += 10;
    record.name.0.push('!');
    let counts = &mut record.counts;
    counts[0] = 5;
    if let Some(next) = &mut record.next {
        next.counts[1] = 6;
    }
    let mut again = || record.counts[2] += 1;
    again();
    again();
    record
}

// The box may stay immutable when the write goes through a reference or a raw
// pointer that it holds.
fn through(total: Box<&mut u32>, raw: Box<*mut u32>) {
    **total += 1;
    // SAFETY: the caller passes a pointer to a live local.
    unsafe { **raw += 2 };
}

// Moving one field leaves the others usable. A new value makes the whole box
// usable again.
fn split(mut record: Box<Record>) -> (Name, Box<Record>) {
    let name = record.name;
    let total: u32 = record.counts.iter().sum();
    record.name = Name(format!("{} was {total}", name.0));
    (name, record)
}

fn main() {
    let mut first = record("first");
    first.next = Some(record("second"));
    let first = change(first, 1);
    println!("{} {:?}", first.name.0, first.counts);
    println!("{:?}", first.next.as_ref().map(|next| next.counts));

    let (mut a, mut b) = (1, 2);
    through(Box::new(&mut a), Box::new(&mut b));
    println!("{a} {b}");

    let (name, rest) = split(first);
    println!("{} / {}", name.0, rest.name.0);

    // Declared without a value, an immutable box is written once as a whole.
    let late: Box<[Name; 2]>;
    late = Box::new([Name("x".to_string()), Name("y".to_string())]);
    let [x, y] = *late;
    println!("{}{}", y.0, x.0);
}
