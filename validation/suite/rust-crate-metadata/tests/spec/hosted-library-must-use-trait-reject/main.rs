#![deny(unused_must_use)]
use jobs::Job;

fn main() {
    println!("{}", jobs::add(1, 2).run());
    jobs::add(3, 4);
}
