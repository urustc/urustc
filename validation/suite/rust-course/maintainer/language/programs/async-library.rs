//! Libraries of async functions, blocks, trait methods and owned captures,
//! polled by their client: each body's state machine is in
//! the library's metadata, and a generic one is made in the client.
//# lib aslib
use std::future::Future;
pub async fn ready(x: u32) -> u32 { x + 1 }
pub async fn twice(x: u32) -> u32 { let a = ready(x).await; let s = String::from("ab"); let b = ready(a).await; b + s.len() as u32 }
pub fn block(v: Vec<u8>) -> impl Future<Output = usize> { async move { let n = v.len(); std::future::ready(()).await; n + v[0] as usize } }
pub async fn generic<T: Clone + Send>(t: &T) -> (T, T) { std::future::ready(()).await; (t.clone(), t.clone()) }
pub fn boxed<'a>(s: &'a str) -> std::pin::Pin<Box<dyn Future<Output = usize> + Send + 'a>> { Box::pin(async move { twice(1).await as usize + s.len() }) }
pub struct P(pub u8);
impl P { pub async fn go(&self) -> u8 { std::future::ready(self.0).await } }
pub trait A { async fn a(&self) -> u8; async fn d(&self) -> u8 { self.a().await + 1 } }
impl A for P { async fn a(&self) -> u8 { self.go().await } }
pub async fn apply<F: AsyncFn(u8) -> u8>(f: F) -> u8 { f(1).await + f(2).await }
pub struct D(pub u8);
impl Drop for D { fn drop(&mut self) { println!("dropped {}", self.0); } }
pub async fn held(d: D) { let _e = D(2); std::future::pending::<()>().await; drop(d); }
//# bin main
use std::{future::Future, pin::pin, task::{Context, Poll, Waker}};
use aslib::A;
fn run<F: Future>(f: F) -> F::Output { let mut f = pin!(f); let mut cx = Context::from_waker(Waker::noop()); loop { if let Poll::Ready(v) = f.as_mut().poll(&mut cx) { return v; } } }
fn main() {
    println!("{}", run(aslib::ready(1)));
    println!("{}", run(aslib::twice(1)));
    println!("{}", run(aslib::block(vec![3, 4])));
    println!("{:?}", run(aslib::generic(&String::from("x"))));
    println!("{}", run(aslib::boxed("abc")));
    println!("{}", run(aslib::P(7).go()));
    println!("{} {}", run(aslib::P(7).a()), run(aslib::P(7).d()));
    println!("{}", run(aslib::apply(async |x| x * 2)));
    let mut f = Box::pin(aslib::held(aslib::D(1)));
    let _ = f.as_mut().poll(&mut Context::from_waker(Waker::noop()));
}
//# output
2
5
5
("x", "x")
8
7
7 8
6
dropped 2
dropped 1
