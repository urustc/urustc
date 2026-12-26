//! Functions of another crate whose results are too large for registers, or of several kinds.

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub words: [u64; 5],
    pub half: u16,
}

pub fn row(start: u64) -> Row {
    Row {
        words: std::array::from_fn(|at| start + at as u64),
        half: start as u16,
    }
}

/// Three words come back through memory, two in registers.
pub fn triple(a: u64, b: f64, c: u8) -> (u64, f64, u8) {
    (a + 1, b * 2.0, c ^ 0xff)
}

pub fn repeated<T: Copy, const N: usize>(value: T) -> [T; N] {
    [value; N]
}

pub fn checked(row: Row, limit: u64) -> Result<Row, (u64, String)> {
    match row.words.iter().find(|word| **word > limit) {
        None => Ok(Row {
            half: row.half + 1,
            ..row
        }),
        Some(word) => Err((*word, format!("{word} > {limit}"))),
    }
}

pub trait Shape {
    fn bounds(&self) -> [f64; 6];
    fn moved(&self, by: f32) -> Box<dyn Shape>;
    fn describe(&self) -> (String, usize);
}

pub struct Ball {
    pub center: [f64; 3],
    pub radius: f64,
}

impl Shape for Ball {
    fn bounds(&self) -> [f64; 6] {
        std::array::from_fn(|at| self.center[at / 2] + self.radius * [-1.0, 1.0][at % 2])
    }

    fn moved(&self, by: f32) -> Box<dyn Shape> {
        Box::new(Ball {
            center: self.center.map(|at| at + f64::from(by)),
            radius: self.radius,
        })
    }

    fn describe(&self) -> (String, usize) {
        (format!("ball of {}", self.radius), size_of::<Self>())
    }
}
