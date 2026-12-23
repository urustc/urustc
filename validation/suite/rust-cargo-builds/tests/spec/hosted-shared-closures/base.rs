//! Closures and futures that two other crates name by their opaque types.
pub struct Row<V>(pub V);

impl<V> Row<V> {
    pub fn values(&self) -> impl Iterator<Item = &V> + Clone {
        std::iter::once(&self.0).map(|value| value)
    }
}

pub fn adder<V: Copy + Into<u64>>(value: V) -> impl Fn(u64) -> u64 + Copy {
    move |x| x + value.into()
}

pub fn repeater<V: Clone>(value: V) -> impl Fn() -> Vec<V> {
    move || {
        let copies = |n: usize| (0..n).map(|_| value.clone()).collect::<Vec<V>>();
        copies(3)
    }
}

pub async fn later<V>(value: V) -> V {
    std::future::ready(()).await;
    value
}
