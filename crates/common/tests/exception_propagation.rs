use std::{cell::RefCell, rc::Rc};
use urc_common::compat::cpp_try;
type Log = Rc<RefCell<Vec<String>>>;
struct Guard(&'static str, Log);
impl Guard {
    fn new(tag: &'static str, log: &Log) -> Self {
        log.borrow_mut().push(format!("new {tag}"));
        Self(tag, log.clone())
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        self.1.borrow_mut().push(format!("drop {}", self.0));
    }
}
struct Inner(Log);
impl Drop for Inner {
    fn drop(&mut self) {
        self.0.borrow_mut().push("inner drop".into());
    }
}
struct Outer(Log);
impl From<Inner> for Outer {
    fn from(error: Inner) -> Self {
        error.0.borrow_mut().push("convert".into());
        Self(error.0.clone())
    }
}
impl Drop for Outer {
    fn drop(&mut self) {
        self.0.borrow_mut().push("outer error drop".into());
    }
}
fn step(id: usize, fail: usize, borrowed: &Guard, log: &Log) -> Result<Guard, Inner> {
    log.borrow_mut().push(format!("step {id} {}", borrowed.0));
    if id == fail {
        Err(Inner(log.clone()))
    } else {
        Ok(Guard::new("owned", log))
    }
}
struct Pair {
    _left: Guard,
    _right: Guard,
}
macro_rules! standard {
    ($e:expr) => {
        $e?
    };
}
macro_rules! scenario {
    ($name:ident,$propagate:ident) => {
        fn $name(fail: usize, log: &Log) -> Result<Guard, Outer> {
            let _outer = Guard::new("outer", log);
            let _a = $propagate!(step(0, fail, &Guard::new("temporary a", log), log));
            let _pair = Pair {
                _left: $propagate!(step(1, fail, &Guard::new("temporary left", log), log)),
                _right: $propagate!(step(2, fail, &Guard::new("temporary right", log), log)),
            };
            let _end = Guard::new("end", log);
            Ok($propagate!(step(
                3,
                fail,
                &Guard::new("temporary tail", log),
                log
            )))
        }
    };
}

scenario!(question, standard);
scenario!(cold_match, cpp_try);

#[test]
fn explicit_propagation_preserves_conversion_cleanup_and_temporary_order() {
    for fail in 0..=6 {
        let mut reference = None;
        for function in [question, cold_match] {
            let log = Log::default();
            let result = function(fail, &log);
            let ok = result.is_ok();
            drop(result);
            let trace = (ok, log.borrow().clone());
            if let Some(ref expected) = reference {
                assert_eq!(&trace, expected);
            } else {
                reference = Some(trace);
            }
        }
    }
}
