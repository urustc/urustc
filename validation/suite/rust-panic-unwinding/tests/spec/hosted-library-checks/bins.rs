//! Counts sorted into bins. The client compiles the generic bodies.

pub struct Bins<T, const N: usize>([T; N]);

impl<T: Copy + Into<u32>, const N: usize> Bins<T, N> {
    pub fn new(counts: [T; N]) -> Self {
        Bins(counts)
    }

    pub fn count(&self, bin: usize) -> u32 {
        self.0[bin].into()
    }

    pub fn share(&self, bin: usize, whole: u32) -> u32 {
        100 * self.count(bin) / whole
    }

    pub fn fewer(&self, bin: usize, by: u32) -> u32 {
        2 * (self.count(bin) - by)
    }

    pub fn scaled(&self, by: u32) -> impl Fn(usize) -> u32 {
        move |bin| self.count(bin) << by
    }
}

macro_rules! mean {
    ($sum:expr, $count:expr) => {
        $sum / $count
    };
}

pub fn mean<T: Into<u32>>(values: Vec<T>) -> u32 {
    let count = values.len() as u32;
    let sum = values.into_iter().map(Into::into).sum::<u32>();
    mean!(sum, count)
}

pub fn last(values: &[u8]) -> u8 {
    values[values.len() - 1]
}
