//! `unreachable_code` (PA41), reported on request: allow by default here,
//! warn by default in rustc. Typing finds the first active statement or
//! tail expression a block still holds once control has left it
//! ([`crate::types::SiteLint::Unreachable`]); a block nested in the
//! unreachable part is not reported again. It is reported where it
//! starts, at its own levels: its attributes, those a macro wrote among
//! them, are in scope.

use super::unsafeops::{Bodies, site_levels};
use super::{LResult, Lint, LintError, Linter};
use crate::types::foreign::UnsafeLint;

/// Reports the unreachable `site`, a statement or a tail expression.
pub fn report(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    site: &UnsafeLint,
    statement: bool,
) -> LResult<()> {
    let levels = site_levels(linter, bodies, site)?;
    let message = match statement {
        true => "unreachable statement",
        false => "unreachable expression",
    };
    let error = LintError::new(site.file, site.offset, message);
    linter.report(&levels, Lint::UnreachableCode, error)
}
