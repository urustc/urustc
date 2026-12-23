//! `pin!` in an argument: its value leaves the macro's labeled block by a
//! `break` and lives to the end of the statement around the call.
use std::cell::RefCell;
use std::pin::{Pin, pin};

struct Noted<'a>(&'static str, &'a RefCell<Vec<&'static str>>);

impl Noted<'_> {
    fn name(self: Pin<&mut Self>) -> &'static str {
        self.1.borrow_mut().push("called");
        self.0
    }
}

impl Drop for Noted<'_> {
    fn drop(&mut self) {
        self.1.borrow_mut().push(self.0);
    }
}

fn pass<'a>(value: Pin<&mut Noted<'a>>, early: bool) -> Option<&'static str> {
    if early {
        return None;
    }
    Some(value.name())
}

fn matched(log: &RefCell<Vec<&'static str>>) -> usize {
    match pin!(Noted("tested", log)).name() {
        name => {
            log.borrow_mut().push("arm");
            name.len()
        }
    }
}

fn main() {
    let log = RefCell::new(Vec::new());
    let moved = Noted("moved", &log);
    let name = pass(pin!(moved), false);
    log.borrow_mut().push("next");
    println!("{name:?} {:?}", log.take());

    for early in [true, false] {
        let _ = pass(pin!(Noted("looped", &log)), early);
    }
    println!("{:?}", log.take());

    println!("{} {:?}", matched(&log), log.take());

    let kept = pin!(Noted("kept", &log));
    log.borrow_mut().push("before");
    println!("{} {:?}", kept.name(), log.take());
}
