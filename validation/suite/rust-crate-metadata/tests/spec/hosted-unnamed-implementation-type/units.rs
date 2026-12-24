pub struct Metres(pub u32);

pub struct Feet(pub u32);

pub struct Track {
    pub length: Feet,
}

pub fn track() -> Track {
    Track { length: Feet(100) }
}

pub trait Reading<Source> {
    fn reading(source: Source) -> Self;
}

impl Reading<bool> for u32 {
    fn reading(source: bool) -> u32 {
        source.into()
    }
}

impl Reading<char> for u32 {
    fn reading(source: char) -> u32 {
        source.into()
    }
}

impl Reading<Metres> for u32 {
    fn reading(source: Metres) -> u32 {
        source.0
    }
}

impl Reading<Feet> for u32 {
    fn reading(source: Feet) -> u32 {
        source.0 * 3 / 10
    }
}
