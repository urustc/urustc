//! Translation of dev/src/native/object/host_unwind.h.
use crate::flat_map_h::{FlatMap, FlatMapHash};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LsdaTypeField {
    pub offset: u32,
    pub r#type: u32,
}

pub mod lsda_scratch {
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Record {
        pub filter: i32,
        pub next: u32,
    }
    #[derive(Default)]
    pub struct KeyHash;
    impl super::FlatMapHash<u64> for KeyHash {
        fn hash(&self, key: &u64) -> u64 {
            *key as usize as u64
        }
    }
}

pub struct LsdaScratch {
    pub records: Vec<lsda_scratch::Record>,
    pub index: FlatMap<u64, u32, lsda_scratch::KeyHash>,
    pub first: Vec<u32>,
    pub used: Vec<u8>,
    pub position: Vec<u32>,
    pub size: Vec<u32>,
    pub rest: Vec<u8>,
    pub sites: Vec<u8>,
}
impl Default for LsdaScratch {
    fn default() -> Self {
        Self {
            records: Vec::new(),
            index: FlatMap::new(),
            first: Vec::new(),
            used: Vec::new(),
            position: Vec::new(),
            size: Vec::new(),
            rest: Vec::new(),
            sites: Vec::new(),
        }
    }
}
impl Drop for LsdaScratch {
    fn drop(&mut self) {
        // C++ destroys members in reverse declaration order, including unwinding.
        drop(std::mem::take(&mut self.sites));
        drop(std::mem::take(&mut self.rest));
        drop(std::mem::take(&mut self.size));
        drop(std::mem::take(&mut self.position));
        drop(std::mem::take(&mut self.used));
        drop(std::mem::take(&mut self.first));
        drop(std::mem::replace(&mut self.index, FlatMap::new()));
        drop(std::mem::take(&mut self.records));
    }
}

#[repr(C)]
pub struct CieDescription {
    pub personality: bool,
    pub initial: bool,
    pub signal: bool,
    pub return_column: u32,
    pub personality_encoding: u8,
    pub lsda_encoding: u8,
    pub address_bytes: u8,
    pub initial_rules: Vec<u8>,
}
impl Default for CieDescription {
    fn default() -> Self {
        Self {
            personality: false,
            initial: true,
            signal: false,
            return_column: 16,
            personality_encoding: 0x9b,
            lsda_encoding: 0xff,
            address_bytes: 8,
            initial_rules: Vec::new(),
        }
    }
}
#[repr(C)]
pub struct FdeDescription {
    pub cie: u32,
    pub code_bytes: u32,
    pub lsda_encoding: u8,
    pub address_bytes: u8,
}
impl Default for FdeDescription {
    fn default() -> Self {
        Self {
            cie: 0,
            code_bytes: 0,
            lsda_encoding: 0xff,
            address_bytes: 8,
        }
    }
}
