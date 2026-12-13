//! Translation of dev/src/native/mir/eh_tables.h.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EhModel(pub u8);
impl EhModel {
    pub const Course: Self = Self(0);
    pub const Host: Self = Self(1);
}

pub use super::machine_exception_tables_h::ExceptionLanding as EhLanding;
use super::machine_exception_tables_h::ExceptionTables;
#[derive(Default)]
pub struct EhTables {
    pub tables: ExceptionTables,
    pub slot: i32,
}
impl EhTables {
    pub fn clear(&mut self) {
        self.tables.clear();
        self.slot = 0;
    }
}
// Public base inheritance keeps one shared owner; field syntax uses Deref.
impl std::ops::Deref for EhTables {
    type Target = ExceptionTables;
    fn deref(&self) -> &ExceptionTables {
        &self.tables
    }
}
impl std::ops::DerefMut for EhTables {
    fn deref_mut(&mut self) -> &mut ExceptionTables {
        &mut self.tables
    }
}
