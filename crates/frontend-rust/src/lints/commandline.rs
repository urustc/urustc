//! The lint levels a command line sets: rustc's `-A`, `-W`,
//! `--force-warn`, `-D` and `-F` in order, under its `--cap-lints`. They
//! are the outermost levels of the one crate the command line compiles;
//! the libraries around it stay under their own cap.

use std::rc::Rc;

use super::{Level, Levels, Lint, Linter, named};
use crate::configuration::checkcfg::Expected;

/// The lints rustc reports in the expansion of another crate's macro:
/// those that ask for it (`report_in_external_macro`), and what will be
/// an error in every edition.
const REPORTED_IN_FOREIGN_MACROS: [Lint; 6] = [
    Lint::MissingDocs,
    Lint::DangerousImplicitAutorefs,
    Lint::UnusedMustUse,
    Lint::UnreachableCode,
    Lint::Deprecated,
    Lint::ConflictingReprHints,
];

/// A command line's lint options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandLine {
    /// Each option's level, whether it is `--force-warn`, and its lint.
    pub specs: Vec<(Level, bool, String)>,
    pub cap: Level,
    /// The configuration options `--check-cfg` expects; without one,
    /// `unexpected_cfgs` reports nothing.
    pub expected: Option<Rc<Expected>>,
}

impl Default for CommandLine {
    fn default() -> CommandLine {
        CommandLine {
            specs: Vec::new(),
            cap: Level::Forbid,
            expected: None,
        }
    }
}

impl CommandLine {
    /// The levels a crate's root attributes start from in `edition`. A name
    /// this compiler has no lint for, a tool's among them, sets nothing, as
    /// an attribute's does.
    pub fn base(&self, edition: crate::edition::Edition) -> Levels {
        let mut levels = Levels {
            cap: self.cap,
            ..Levels::for_edition(edition)
        };
        levels.levels[Lint::NonCamelCaseTypes as usize] = Level::Warn;
        levels.levels[Lint::PrivateBounds as usize] = Level::Warn;
        for (level, forced, name) in &self.specs {
            // Lints are spelled with either separator here.
            let name = name.replace('-', "_");
            if name == "warnings" {
                levels.warnings = *level;
                continue;
            }
            let lints = named(&name);
            let group = !matches!(lints, [only] if only.name() == name);
            for &lint in lints {
                let slot = lint as usize;
                let bit = 1u64 << (lint as u8);
                levels.levels[slot] = *level;
                if group && *level == Level::Forbid {
                    levels.group_forbid |= bit;
                } else {
                    levels.group_forbid &= !bit;
                }
                if *forced {
                    levels.forced |= bit;
                }
            }
        }
        levels
    }
}

impl Linter<'_> {
    /// The levels the root attributes of graph crate `krate` start from.
    pub(super) fn base_levels(&self, krate: u32) -> Levels {
        let root_file = self.k.modules[self.k.root_of_crate(krate) as usize].file;
        let edition = self.k.edition_of(root_file);
        match &self.expanded.state.config.session {
            Some(session) if session.krate == krate => session.lints.base(edition),
            _ => Levels {
                cap: self.cap,
                ..Levels::for_edition(edition)
            },
        }
    }

    /// Whether `def` is the root of the crate a rustc command line
    /// compiles, whose levels start from the command line's.
    pub(super) fn is_own_root(&self, def: u32) -> bool {
        let session = self.expanded.state.config.session.as_ref();
        (session.and_then(|session| session.krate.checked_sub(1)))
            .and_then(|guest| self.k.guests.get(guest as usize))
            .is_some_and(|guest| guest.def == def)
    }

    /// Whether `lint` at `(file, offset)` is about text of another crate's
    /// macro, which the crate a rustc command line compiles cannot change.
    pub(super) fn is_foreign(&self, lint: Lint, at: (u32, u32)) -> bool {
        let state = &self.expanded.state;
        state.config.session.is_some()
            && !REPORTED_IN_FOREIGN_MACROS.contains(&lint)
            && state.in_foreign_macro(self.k, at)
    }

    /// Whether a lint about an item at `span` of unit `file` is about text
    /// of another crate's macro. An item that starts in source text belongs
    /// to the macro that wrote its end (rustc's `Span::to`): a rebuilt
    /// function's braces, say.
    pub(super) fn is_foreign_item(&self, lint: Lint, file: u32, span: crate::lexer::Span) -> bool {
        let files = &self.expanded.state.files;
        self.is_foreign(lint, (file, span.lo))
            || crate::expand::syntax_context(files, file, span.lo) == 0
                && self.is_foreign(lint, (file, span.hi - 1))
    }

    /// Whether every lint of the graph is capped at `allow`.
    pub(super) fn silent(&self) -> bool {
        let session = self.expanded.state.config.session.as_ref();
        self.cap == Level::Allow && session.is_none_or(|session| session.lints.cap == Level::Allow)
    }

    /// Whether the lints of unit `file` are capped at `allow`.
    pub(super) fn silent_in(&self, file: u32) -> bool {
        self.base_levels(self.k.crate_of_file(file)).cap == Level::Allow
    }
}
