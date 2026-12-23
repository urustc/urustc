//! The selected source sysroot (PA31): a `no_core` crate built with
//! `--source-core NAME@DISAMBIGUATOR` declares the language items,
//! diagnostic items and library declarations that stand for the
//! library's, and a client built with `--source-client` uses that
//! provider's declarations.
//!
//! [`roles`] binds each `#[lang = "..."]` and `#[rustc_diagnostic_item =
//! "..."]` declaration by its validated source identity, once, before
//! typing. The metadata artifact publishes the bound roles
//! ([`crate::metadata::export`]) so a fresh client finds them by the
//! provider's declaration identity, never by a name.
//!
//! [`stability`] keeps a staged provider's library feature policies and
//! checks a source crate's feature requests and its uses of imported
//! unstable declarations.
//!
//! [`deprecation`] reads `#[deprecated]` and reports the `deprecated`
//! lint at imports and value paths (macros: [`crate::expand`]).
//!
//! [`intrinsics`] binds a source core's `#[rustc_intrinsic]` functions to
//! the pinned declarations ([`intrinsic_table`]).
//!
//! [`reservation`] validates `#[rustc_reservation_impl]` (PA32).
//!
//! [`impl_stability`] lints a staged crate's ineffective `#[unstable]`
//! trait impls (PA41).

pub mod deprecation;
pub mod impl_stability;
mod intrinsic_table;
pub mod intrinsics;
pub mod language_features;
pub mod reservation;
pub mod roles;
pub mod stability;
