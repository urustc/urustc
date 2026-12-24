pub trait Bytes: Iterator<Item = u8> {
    fn total(self) -> u32
    where
        Self: Sized,
    {
        self.map(u32::from).sum()
    }
}
