#[derive(Default)]
pub struct Metres(pub u32);

pub trait Reading<Source> {
    fn reading(source: Source) -> Self;
}

impl Reading<bool> for u32 {
    fn reading(source: bool) -> u32 {
        source.into()
    }
}

impl Reading<Metres> for u32 {
    fn reading(source: Metres) -> u32 {
        source.0
    }
}
