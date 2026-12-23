//! A coercion may shorten an object's own lifetime, also behind `&mut`, where
//! nothing else may change. Each arm of a `match` and each `break` of a `loop`
//! is such a coercion.

trait Counter {
    fn next(&mut self) -> u32;
}

struct Step(u32);

impl Counter for Step {
    fn next(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}

struct Borrowed<'a>(&'a mut u32);

impl Counter for Borrowed<'_> {
    fn next(&mut self) -> u32 {
        *self.0 += 10;
        *self.0
    }
}

// The box holds a `dyn Counter + 'static`.
fn whole(counter: &mut Box<dyn Counter>) -> &mut (dyn Counter + 'static) {
    &mut **counter
}

// The result is a `&'a mut (dyn Counter + 'a)`.
fn pick<'a>(
    boxed: &'a mut Box<dyn Counter>,
    borrowed: &'a mut Borrowed<'_>,
    kind: u8,
) -> &'a mut dyn Counter {
    match kind {
        0 => whole(boxed),
        1 => &mut **boxed,
        _ => borrowed,
    }
}

fn search(counters: &mut [Box<dyn Counter>], least: u32) -> &mut dyn Counter {
    let mut at = 0;
    loop {
        if counters[at].next() >= least {
            break whole(&mut counters[at]);
        }
        at += 1;
    }
}

struct Holder<'a> {
    counter: &'a mut dyn Counter,
}

fn hold(counter: Option<&mut Box<dyn Counter>>) -> Option<Holder<'_>> {
    counter.map(|counter| Holder {
        counter: match counter.next() {
            0 => unreachable!(),
            _ => whole(counter),
        },
    })
}

fn main() {
    let mut boxed: Box<dyn Counter> = Box::new(Step(0));
    let mut total = 5;
    for kind in 0..3 {
        println!("{}", pick(&mut boxed, &mut Borrowed(&mut total), kind).next());
    }

    let mut counters: Vec<Box<dyn Counter>> = vec![Box::new(Step(3)), Box::new(Step(8))];
    println!("{}", search(&mut counters, 9).next());
    println!("{}", hold(counters.last_mut()).unwrap().counter.next());
}
