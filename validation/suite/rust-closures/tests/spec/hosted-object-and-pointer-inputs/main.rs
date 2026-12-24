// A closure behind an object or a function pointer takes its inputs from the
// object or pointer. Here a type parameter stands in them. Another argument
// or the result of the call decides it, with any lifetime of the function.

struct Line<'a> {
    text: &'a str,
    seen: usize,
}

// The parameter stands behind a reference whose lifetime each call chooses.
fn change<M>(mut value: M, action: &dyn Fn(&mut M)) -> M {
    action(&mut value);
    value
}

fn change_by<M>(mut value: M, action: fn(&mut M)) -> M {
    action(&mut value);
    value
}

fn change_twice<M>(mut value: M, action: &dyn Fn(&dyn Fn(&mut M))) -> M {
    let cell = std::cell::RefCell::new(&mut value);
    action(&|change_to: &mut M| std::mem::swap(change_to, &mut cell.borrow_mut()));
    value
}

fn first_word<'a>(line: Line<'a>) -> Line<'a> {
    change(line, &|line| {
        line.text = line.text.split(' ').next().unwrap();
        line.seen += 1;
    })
}

fn last_word<'a>(line: Line<'a>) -> Line<'a> {
    change_by(line, |line| {
        line.text = line.text.rsplit(' ').next().unwrap();
        line.seen += 1;
    })
}

fn replaced<'a>(line: Line<'a>, text: &'a str) -> Line<'a> {
    change_twice(line, &|replace| replace(&mut Line { text, seen: 7 }))
}

struct Handler<M>(Box<dyn Fn(M) -> usize>);

impl<M> Handler<M> {
    fn new(action: Box<dyn Fn(M) -> usize>) -> Handler<M> {
        Handler(action)
    }
}

struct Checks<M> {
    all: Vec<Box<dyn Fn(&M) -> bool>>,
}

fn checks<M>(all: Vec<Box<dyn Fn(&M) -> bool>>) -> Checks<M> {
    Checks { all }
}

fn produce<M>(action: &dyn Fn() -> M) -> M {
    action()
}

// Only the results' types say what the closures' inputs are.
fn sizes() -> [Handler<(u8, String)>; 2] {
    [
        Handler(Box::new(|message| message.1.len())),
        Handler::new(Box::new(|message| message.1.len() + usize::from(message.0))),
    ]
}

fn limits() -> Checks<(u8, String)> {
    checks(vec![
        Box::new(|message| message.0 < 5),
        Box::new(|message| message.1.is_empty()),
    ])
}

fn step() -> Option<Box<dyn Fn(u8) -> u8>> {
    produce(&|| Some(Box::new(|value| value.wrapping_add(1))))
}

fn main() {
    let text = String::from("one two three");
    let line = first_word(Line { text: &text, seen: 0 });
    println!("{} {}", line.text, line.seen);
    let line = last_word(Line { text: &text, seen: line.seen });
    println!("{} {}", line.text, line.seen);
    let line = replaced(line, &text[4..7]);
    println!("{} {}", line.text, line.seen);
    for Handler(size) in sizes() {
        println!("{}", size((3, String::from("four"))));
    }
    let message = (3, String::from("four"));
    for check in limits().all {
        println!("{}", check(&message));
    }
    println!("{:?}", step().map(|step| step(255)));
}
