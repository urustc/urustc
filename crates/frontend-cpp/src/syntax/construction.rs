//! Compiler field-selection adapter for the leaf initialization helpers.

pub use crate::compat::initialized_fields::Construction;
pub(crate) use crate::compat::initialized_fields::write_uninit_field_at;

/// Write only one field of a record that is still under construction.
///
/// The field type and offset both come from the named field. The value is
/// allowed to be partially initialized, as in a C++ base constructor.
macro_rules! write_uninit_field {
    ($record:ty, $storage:expr, $field:ident, $value:expr) => {
        $crate::construction::write_uninit_field_at::<
            $record,
            _,
            { std::mem::offset_of!($record, $field) },
        >($storage, |record: &$record| &record.$field, $value)
    };
}
pub(crate) use write_uninit_field;
