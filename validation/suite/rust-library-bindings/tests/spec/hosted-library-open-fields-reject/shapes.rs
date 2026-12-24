pub enum Event {
    #[non_exhaustive]
    Move { by: i32 },
    Stop,
}

pub fn first() -> Event {
    Event::Move { by: 2 }
}
