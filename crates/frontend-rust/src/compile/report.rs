//! Errors as diagnostics at their places. Each leaves its crate stopped.

use super::Stopped;
use crate::bodies::IMPORTED_FILE;
use crate::diagnostics;
use crate::expand::{ExpandError, Expanded};
use crate::lints::LintError;
use crate::lower::{INPUT, LowerError};
use crate::names::Crate;
use crate::types::TypeError;

pub(super) fn expansion(error: &ExpandError) -> Stopped {
    diagnostics::error_in(error.file, error.offset, &error.message);
    for note in &error.notes {
        diagnostics::note(note);
    }
    Stopped::Error
}

pub(super) fn located(
    expanded: &Expanded,
    (file, offset, message): (u32, u32, &'static str),
) -> Stopped {
    expansion(&expanded.locate(file, offset, message))
}

pub(super) fn lint(expanded: &Expanded, error: LintError) -> Stopped {
    expansion(&error.locate(expanded))
}

/// A typing error: one at the input without a position (specialization's
/// order checks), a fault of the typer's constant machine in an imported
/// template at its provider body (graph crate `file - IMPORTED_FILE`, body
/// `offset`), else at its source.
pub(super) fn typing(expanded: &Expanded, error: &TypeError) -> Stopped {
    if error.file == INPUT {
        diagnostics::error(format_args!("input: {}", error.message));
    } else if error.file >= IMPORTED_FILE {
        let origin = (error.file - IMPORTED_FILE, error.offset);
        template(&expanded.krate, origin, error.message);
    } else {
        return located(expanded, (error.file, error.offset, error.message));
    }
    Stopped::Error
}

/// A lowering error: an input fault, a fault inside an imported template
/// at its provider body (`origins` has each template's), or one at its
/// source.
pub(super) fn lowering(expanded: &Expanded, origins: &[(u32, u32)], error: &LowerError) -> Stopped {
    if error.file == INPUT {
        diagnostics::error(format_args!("input: {}", error.message));
    } else if error.file >= IMPORTED_FILE {
        let origin = origins[(error.file - IMPORTED_FILE) as usize];
        template(&expanded.krate, origin, error.message);
    } else {
        return located(expanded, (error.file, error.offset, error.message));
    }
    Stopped::Error
}

/// A fault in `body` of graph crate `krate`.
fn template(k: &Crate, (krate, body): (u32, u32), message: &str) {
    let a = k.imported.artifact(krate);
    diagnostics::error(format_args!(
        "file crate {}[{}] body {body} site 0: 0: {message}",
        a.name, a.disambiguator
    ));
}

pub(super) fn unimplemented(what: &str) -> Stopped {
    diagnostics::unimplemented(what);
    Stopped::Unimplemented
}
