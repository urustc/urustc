//! Futures over any type: their bodies are compiled where they are used.

pub async fn doubled<T: Copy + std::ops::Add<Output = T>>(value: T) -> T {
    value + value
}

pub fn picked<T: Copy>(values: Vec<T>, at: usize) -> impl Future<Output = T> {
    async move { values[at] }
}
