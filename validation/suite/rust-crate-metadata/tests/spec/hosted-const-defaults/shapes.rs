// Const parameters with defaults, for another crate to omit.

const SMALL: usize = 3;

pub struct Row<const N: usize = SMALL>(pub [u8; N]);

pub struct Table<T = u16, const N: usize = { SMALL + 1 }>(pub [T; N]);

pub struct Square<const N: usize, const M: usize = N>(pub [[u8; N]; M]);

pub struct Options<const MARK: char = '#', const ON: bool = true, const SHIFT: i8 = -3>;

impl<const MARK: char, const ON: bool, const SHIFT: i8> Options<MARK, ON, SHIFT> {
    pub fn text(&self) -> String {
        format!("{MARK} {ON} {SHIFT}")
    }
}

impl Row {
    pub const fn filled(value: u8) -> Row {
        Row([value; SMALL])
    }
}

pub trait Step<const BY: usize = 2> {
    fn step(&self) -> usize {
        BY
    }
}

pub type Line<const N: usize = 5> = [char; N];
