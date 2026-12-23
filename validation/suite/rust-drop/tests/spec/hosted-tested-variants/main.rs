// What a test of an enum's variant leaves to destroy. Past a test that
// failed, the fields of the tested variant are not there; past one that
// held, those of the others are not.
use std::cell::RefCell;
use std::hint::black_box;

thread_local! { static LOG: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) } }

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        LOG.with_borrow_mut(|log| log.push(self.0));
    }
}

enum Event {
    Empty,
    One(Loud),
    Two(Loud, Option<Loud>),
    Count(u32),
}

fn event(kind: u32) -> Event {
    match kind {
        0 => Event::Empty,
        1 => Event::One(Loud(1)),
        2 => Event::Two(Loud(2), Some(Loud(3))),
        3 => Event::Two(Loud(4), None),
        _ => Event::Count(5),
    }
}

/// Nothing of the result is left past the return.
#[unsafe(no_mangle)]
#[inline(never)]
fn past_error(result: Result<u32, Loud>) -> Result<u32, Loud> {
    if let Err(error) = result {
        return Err(error);
    }
    Ok(7)
}

/// As little is left where the error was only looked at.
#[unsafe(no_mangle)]
#[inline(never)]
fn counted(result: Result<u32, Loud>) -> u32 {
    match result {
        Ok(count) => count,
        Err(_) => std::process::abort(),
    }
}

/// The values declared after a tested one are whole on every path.
#[inline(never)]
fn followed(first: Event, second: Loud) -> u32 {
    let third = Loud(12);
    let fourth = Some(Loud(13));
    if let Event::Empty = first {
        return second.0;
    }
    if let Event::Count(n) = first {
        return n + third.0;
    }
    if let Event::Two(_, Some(_)) = first {
        return 40;
    }
    fourth.map_or(0, |last| last.0)
}

/// Past the test `value` holds nothing to destroy, until it is stored to.
/// Each way of storing has its function: no other path says that the new
/// value is there.
#[inline(never)]
fn assigned(mut value: Event) {
    if let Event::One(_) | Event::Two(..) = value {
        return;
    }
    value = event(1);
}

#[inline(never)]
fn borrowed(mut value: Event) {
    if let Event::One(_) | Event::Two(..) = value {
        return;
    }
    *(&mut value) = event(2);
}

#[inline(never)]
fn captured(mut value: Event) {
    if let Event::One(_) | Event::Two(..) = value {
        return;
    }
    let mut change = || value = event(3);
    change();
}

#[inline(never)]
fn pointed(mut value: Event) {
    let place = &raw mut value;
    // The pointer is to this function's own value, here and below.
    if let Event::One(_) | Event::Two(..) = value {
        return;
    }
    unsafe { *place = event(2) };
}

/// A part that moves only on some paths, below a tested enum.
#[inline(never)]
fn partly(value: Event, take: bool) -> Option<Loud> {
    let mut kept = None;
    match value {
        Event::Two(first, _) if take => kept = Some(first),
        Event::One(only) => drop(only),
        _ => {}
    }
    LOG.with_borrow_mut(|log| log.push(100));
    kept
}

/// The test of one turn says nothing about the next.
#[inline(never)]
fn turns(mut value: Event) {
    for kind in 1..5 {
        if let Event::One(_) = value {
            LOG.with_borrow_mut(|log| log.push(200));
        } else {
            value = event(kind);
        }
    }
}

fn show(name: &str, run: impl FnOnce()) {
    run();
    println!("{name}: {:?}", LOG.with_borrow_mut(std::mem::take));
}

fn main() {
    show("error", || drop(past_error(black_box(Err(Loud(20))))));
    show("no error", || drop(past_error(black_box(Ok(21)))));
    show("counted", || assert_eq!(counted(black_box(Ok(22))), 22));
    for kind in 0..5 {
        show("followed", || {
            followed(black_box(event(kind)), Loud(11));
        });
        show("assigned", || assigned(black_box(event(kind))));
        show("borrowed", || borrowed(black_box(event(kind))));
        show("captured", || captured(black_box(event(kind))));
        show("pointed", || pointed(black_box(event(kind))));
        show("partly", || drop(partly(event(kind), black_box(true))));
        show("partly", || drop(partly(event(kind), black_box(false))));
        show("turns", || turns(black_box(event(kind))));
    }
}
