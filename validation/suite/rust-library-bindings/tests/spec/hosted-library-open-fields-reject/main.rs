use shapes::Event;

fn main() {
    match shapes::first() {
        // Every field of today is listed, but not those of tomorrow.
        Event::Move { by } => println!("{by}"),
        Event::Stop => println!("stop"),
    }
}
