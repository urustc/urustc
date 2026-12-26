//! A panic ends a WASI program: the hook runs, no destructor does, and the program aborts.

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let text = info.payload().downcast_ref::<String>().map_or("?", |text| text);
        println!("{text:?} at line {}", info.location().unwrap().line());
    }));
    let _outer = Loud("outer");
    drop(Loud("inner"));
    let result = std::panic::catch_unwind(|| {
        let _caught = Loud("caught");
        let numbers = std::hint::black_box(vec![1, 2, 3]);
        numbers[numbers.len()]
    });
    println!("never {}", result.is_err());
}
