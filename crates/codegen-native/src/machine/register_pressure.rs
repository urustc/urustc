//! Translation of dev/src/machine/register_pressure.h.
pub struct PressureTree {
    pub(super) size_: usize,
    pub(super) max_: Vec<i32>,
    pub(super) add_: Vec<i32>,
    pub(super) cover_: Vec<u32>,
    pub(super) below_: Vec<u32>,
}
impl Default for PressureTree {
    fn default() -> Self {
        Self {
            size_: 1,
            max_: Vec::new(),
            add_: Vec::new(),
            cover_: Vec::new(),
            below_: Vec::new(),
        }
    }
}
impl Drop for PressureTree {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.below_));
        drop(std::mem::take(&mut self.cover_));
        drop(std::mem::take(&mut self.add_));
        drop(std::mem::take(&mut self.max_));
    }
}
