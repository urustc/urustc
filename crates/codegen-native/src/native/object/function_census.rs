//! Translation of dev/src/native/object/function_census.h.
// Both conditional bodies retain the same declaration and observable API.
#[cfg(not(feature = "telemetry-off"))]
pub use super::function_census_cpp::append_function_census;
#[cfg(feature = "telemetry-off")]
pub use super::function_census_cpp::append_function_census_disabled as append_function_census;
