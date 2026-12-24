pub enum Level {
    Low,
    High,
}

impl Level {
    pub fn doubled(&self) -> u32 {
        self.value() * 2
    }

    fn value(&self) -> u32 {
        match self {
            Level::Low => 1,
            Level::High => 10,
        }
    }
}
