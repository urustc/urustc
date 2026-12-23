//! A reference whose referent the solver still has to find meets a type
//! that it dereferences or unsizes to.
use std::cell::RefCell;
use std::fmt::Debug;

trait Must {
    type Out;
    fn must(self) -> Self::Out;
}

impl<T, E: Debug> Must for Result<T, E> {
    type Out = T;
    fn must(self) -> T {
        self.unwrap()
    }
}

struct Store(RefCell<Vec<u8>>);

impl Store {
    fn read<R>(&self, body: impl FnOnce(&Vec<u8>) -> R) -> R {
        body(&self.0.try_borrow().must())
    }

    fn slice<R>(&self, body: impl FnOnce(&[u8]) -> R) -> R {
        body(&self.0.try_borrow().must())
    }
}

trait Inner<T: ?Sized> {
    fn inner(&self) -> &T;
}

impl Inner<Vec<u8>> for Store {
    fn inner(&self) -> &Vec<u8> {
        const { &Vec::new() }
    }
}

fn show(value: &dyn Debug) -> String {
    format!("{value:?}")
}

fn main() {
    let store = Store(RefCell::new(vec![3, 4]));
    println!("{} {:?}", store.read(|bytes| bytes.len()), store.slice(|bytes| bytes.first().copied()));
    let text: &str = &RefCell::new(String::from("held")).try_borrow().must().clone();
    println!("{text} {}", show(store.inner()));
}
