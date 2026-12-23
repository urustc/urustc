// A boxed callable is consumed by its call: its box is freed, its captures
// are destroyed once, by the callee.
//# bin main
struct D(u8);

impl Drop for D {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn call(f: Box<dyn FnOnce(D)>, with: u8) {
    f(D(with));
}

fn kept(f: Box<dyn FnOnce(D)>, run: bool) {
    if run {
        f(D(6));
    }
}

fn main() {
    let d = D(3);
    call(Box::new(move |given: D| {
        let _ = &d;
        println!("read {}", given.0);
    }), 1);
    let d = D(4);
    call(Box::new(move |_given: D| {
        println!("moved");
        drop(d);
    }), 2);
    let d = D(5);
    kept(Box::new(move |_: D| drop(d)), false);
}
//# output
read 1
drop 1
drop 3
moved
drop 4
drop 2
drop 5
