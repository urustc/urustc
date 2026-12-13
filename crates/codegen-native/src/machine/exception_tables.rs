//! Translation of dev/src/machine/exception_tables.h.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ExceptionCallSite {
    pub begin: u32,
    pub end: u32,
    pub landing: u32,
    pub args: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ExceptionLanding {
    pub pad: u32,
    pub select: u32,
    pub first: u32,
    pub count: u32,
    pub map_first: u32,
    pub map_count: u32,
}

#[derive(Default)]
pub struct ExceptionTables {
    pub landings: Vec<ExceptionLanding>,
    pub filters: Vec<i32>,
    pub map: Vec<i32>,
    pub types: Vec<u32>,
    pub specs: Vec<u8>,
}
impl ExceptionTables {
    pub fn clear(&mut self) {
        self.landings.clear();
        self.filters.clear();
        self.map.clear();
        self.types.clear();
        self.specs.clear();
    }
}
impl Drop for ExceptionTables {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.specs));
        drop(std::mem::take(&mut self.types));
        drop(std::mem::take(&mut self.map));
        drop(std::mem::take(&mut self.filters));
        drop(std::mem::take(&mut self.landings));
    }
}
