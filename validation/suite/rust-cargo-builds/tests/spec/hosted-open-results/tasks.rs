//! Generic functions whose results are closures and futures.
use std::future::Future;

pub async fn later<V>(value: V) -> V {
    value
}

pub fn ready<V>(value: V) -> impl Future<Output = V> {
    async { value }
}

pub fn constant<V: Copy>(value: V) -> impl Fn(V) -> V {
    move |_| value
}
