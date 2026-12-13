// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/src/support/not_implemented.h.
use crate::compat::{BadAlloc, RuntimeError};

pub const CPPGM_EXIT_NOT_IMPLEMENTED: i32 = 86;

#[derive(Debug, Clone)]
pub struct NotImplementedException {
    // Same pinned logic_error message ownership as InternalError; the distinct
    // enclosing type preserves the derived catch before std::exception.
    pub logic_error: RuntimeError,
}
impl NotImplementedException {
    pub fn new() -> Result<Self, BadAlloc> {
        Ok(Self {
            logic_error: RuntimeError::new(b"not yet implemented")?,
        })
    }
}
