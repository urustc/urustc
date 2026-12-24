use std::fmt::Debug;

pub trait Report<T: Debug> {
    fn report(&self, value: T) -> String {
        format!("{value:?}")
    }
}
