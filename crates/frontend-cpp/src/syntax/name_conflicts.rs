//! Translation of dev/src/syntax/name_conflicts.h.
#![forbid(unsafe_code)]
use super::ast_names_h::Name;
use super::ast_statements_h::ReadingCategory;
use super::name_scopes_h::NameCategory;
use std::{cell::Cell, convert::Infallible, ptr};

pub fn ReadingOf(category: NameCategory) -> ReadingCategory {
    if category == NameCategory::TypeTemplate || category == NameCategory::FunctionTemplate {
        ReadingCategory::Template
    } else if category == NameCategory::Type {
        ReadingCategory::Type
    } else if category == NameCategory::None {
        ReadingCategory::Unknown
    } else {
        ReadingCategory::Value
    }
}

/// The name conflict a statement reading noted.
///
/// The name pointer is an inert identity. To read the node the parser
/// takes the branded value from the stage's snapshot cell.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementConflict {
    name: *const Name,
    pub component: u32,
    pub category: NameCategory,
    pub alternatives: u8,
}
impl StatementConflict {
    /// No conflict noted (the C++ value-initialized record).
    pub const NONE: Self = Self {
        name: ptr::null(),
        component: 0,
        category: NameCategory::None,
        alternatives: 0,
    };
    /// A noted conflict. Making the value is harmless; storing it in the
    /// parser's conflicts is what the setters guard.
    pub const fn new(
        name: *const Name,
        component: u32,
        category: NameCategory,
        alternatives: u8,
    ) -> Self {
        Self {
            name,
            component,
            category,
            alternatives,
        }
    }
    /// The noted name's identity (null when none).
    pub fn name(&self) -> *const Name {
        self.name
    }
    /// Whether a name is noted (the C++ `statement.name != nullptr`).
    pub fn has_name(&self) -> bool {
        !self.name.is_null()
    }
}

#[repr(C)]
pub struct NameConflicts {
    pub uses: Cell<u32>,
    pub take: Cell<NameCategory>,
    pub seen: Cell<u8>,
    pub last: Cell<NameCategory>,
    pub last_alternatives: Cell<u8>,
    // Private: see StatementConflict.
    statement: Cell<StatementConflict>,
    pub name_component: Cell<i32>,
    pub name_category: Cell<NameCategory>,
    pub name_alternatives: Cell<u8>,
}
impl Default for NameConflicts {
    fn default() -> Self {
        Self::new()
    }
}

impl NameConflicts {
    // C++ implicit construction applies the original member initializers.
    pub fn new() -> Self {
        Self {
            uses: Cell::new(0),
            take: Cell::new(NameCategory::None),
            seen: Cell::new(0),
            last: Cell::new(NameCategory::None),
            last_alternatives: Cell::new(0),
            statement: Cell::new(StatementConflict::NONE),
            name_component: Cell::new(-1),
            name_category: Cell::new(NameCategory::None),
            name_alternatives: Cell::new(0),
        }
    }
    /// The statement conflict noted so far.
    pub fn statement(&self) -> StatementConflict {
        self.statement.get()
    }
    /// Forget the noted name, keep the rest (the C++
    /// `conflicts_.statement.name = nullptr`).
    pub fn clear_statement_name(&self) {
        let mut statement = self.statement.get();
        statement.name = ptr::null();
        self.statement.set(statement);
    }
    pub fn set_statement(&self, value: StatementConflict) {
        self.statement.set(value);
    }
}

pub struct ConflictScope<'s> {
    conflicts_: &'s NameConflicts,
    take_: NameCategory,
    seen_: u8,
    statement_: StatementConflict,
}
impl<'s> ConflictScope<'s> {
    pub fn new(conflicts: &'s NameConflicts) -> Self {
        // Copy saved fields before the source resets.
        let result = Self {
            conflicts_: conflicts,
            take_: conflicts.take.get(),
            seen_: conflicts.seen.get(),
            statement_: conflicts.statement.get(),
        };
        conflicts.take.set(NameCategory::None);
        conflicts.seen.set(0);
        let mut statement = result.statement_;
        statement.name = ptr::null();
        conflicts.statement.set(statement);
        result
    }
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
}
impl Drop for ConflictScope<'_> {
    fn drop(&mut self) {
        // Restore exactly the three saved fields; other parser history stays live.
        self.conflicts_.take.set(self.take_);
        self.conflicts_.seen.set(self.seen_);
        self.conflicts_.statement.set(self.statement_);
    }
}
