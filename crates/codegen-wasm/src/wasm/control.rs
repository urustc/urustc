//! Translation of dev/src/wasm/control.h.

// C layout in declaration order: the C++ 40-byte vector element.
#[derive(Default)]
#[repr(C)]
pub struct Region {
    pub header: u32,
    pub children: Vec<u32>,
    pub dispatch: bool,
}

#[derive(Default)]
pub struct ControlPlan {
    pub block_count: u32,
    // Rust drops fields in declaration order, so put the C++ owners in reverse.
    pub dispatch_case: Vec<u32>,
    pub dispatch_region: Vec<u32>,
    pub regions: Vec<Region>,
    pub dispatch_children: u32,
}

impl ControlPlan {
    pub fn entry(&self, child: u32) -> u32 {
        if child < self.block_count {
            child
        } else {
            self.regions[(child - self.block_count + 1) as usize].header
        }
    }
}
