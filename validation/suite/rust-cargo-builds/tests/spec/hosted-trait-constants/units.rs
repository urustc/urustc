//! Constants that a dependent selects through the trait's own path.
pub trait Unit: Sized {
    const ZERO: Self;
    const NAME: &'static str;
    const WIDTH: usize = std::mem::size_of::<Self>() * 8;
}

impl Unit for u8 {
    const ZERO: u8 = 0;
    const NAME: &'static str = "byte";
}

impl Unit for (u16, bool) {
    const ZERO: Self = (0, false);
    const NAME: &'static str = "pair";
    const WIDTH: usize = 17;
}
