//! What a search for a macro through `use` leaves has learned.
//!
//! A glob gives a name to its module only if that module may use it, and a
//! chain of globs only if every module on the chain may: those are the
//! names visible from the innermost module that holds them all, the
//! *viewer*. One module can be reached by several chains (a private `use
//! b::*` in one module, a public one in the next), so what it gives is an
//! answer to one viewer, which another can use when the found name's
//! access allows it.

use super::NONE;
use crate::names::intern::NameId;
use crate::names::{Crate, FxMap};

/// What a scope gives for a name.
struct Answer {
    viewer: u32,
    /// The macro and its access, else [`NONE`].
    found: (u32, u32),
    state: State,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    /// Being searched: met again on a cycle, it adds nothing.
    Open,
    /// Found nothing, but met an open question on the way.
    Partial,
    Whole,
    /// A partial answer whose open question was answered since.
    Forgotten,
}

/// What [`MacroSearch::ask`] says of a question.
pub(super) enum Asked {
    Known(Option<(u32, u32)>),
    /// Not answered yet: [`MacroSearch::answer`] takes the ticket.
    New(Ticket),
}

pub(super) struct Ticket {
    at: u32,
    cut: bool,
}

/// One search. Nearly every question is for the name it began with, whose
/// answers are found by scope without hashing.
#[derive(Default)]
pub(super) struct MacroSearch {
    /// By scope, the search that last asked it for its first name and the
    /// answer's index.
    asked: Vec<(u32, u32)>,
    search: u32,
    name: Option<NameId>,
    others: FxMap<(u32, NameId), u32>,
    answers: Vec<Answer>,
    /// An open question was asked again.
    cut: bool,
}

impl MacroSearch {
    /// Begins a search, forgetting the last one.
    #[inline]
    pub(super) fn begin(&mut self) {
        if self.search == u32::MAX {
            self.asked.fill((0, 0));
            self.search = 0;
        }
        self.search += 1;
        self.name = None;
        self.answers.clear();
        self.cut = false;
        if !self.others.is_empty() {
            self.others.clear();
        }
    }

    /// Asks what `scope` gives for `name` to module `viewer`.
    #[inline]
    pub(super) fn ask(&mut self, k: &Crate, scope: u32, name: NameId, viewer: u32) -> Asked {
        let next = self.answers.len() as u32;
        let at = if *self.name.get_or_insert(name) == name {
            let s = scope as usize;
            if s >= self.asked.len() {
                self.asked.resize(s + 1, (0, 0));
            }
            let (search, at) = &mut self.asked[s];
            if *search != self.search {
                (*search, *at) = (self.search, next);
            }
            *at
        } else {
            *self.others.entry((scope, name)).or_insert(next)
        };
        let open = Answer {
            viewer,
            found: (NONE, NONE),
            state: State::Open,
        };
        if at == next {
            self.answers.push(open);
        } else {
            let known = &mut self.answers[at as usize];
            let (mac, access) = known.found;
            if mac != NONE && k.accessible(access, viewer) {
                return Asked::Known(Some((mac, access)));
            }
            // What gave a module nothing gives nothing to one around it.
            let nothing = mac == NONE && known.state != State::Forgotten;
            if nothing && k.is_within(known.viewer, viewer) {
                self.cut |= known.state == State::Open;
                return Asked::Known(None);
            }
            *known = open;
        }
        let cut = std::mem::take(&mut self.cut);
        Asked::New(Ticket { at, cut })
    }

    /// Records what the scope asked for `ticket` gives to `viewer`.
    pub(super) fn answer(&mut self, ticket: Ticket, viewer: u32, found: Option<(u32, u32)>) {
        self.answers[ticket.at as usize] = Answer {
            viewer,
            found: found.unwrap_or((NONE, NONE)),
            state: match self.cut {
                true => State::Partial,
                false => State::Whole,
            },
        };
        self.cut |= ticket.cut;
    }

    /// An import on the path to the current question was met again.
    pub(super) fn meet_open(&mut self) {
        self.cut = true;
    }

    /// The number of answers so far, for [`Self::forget_partial`].
    pub(super) fn mark(&self) -> usize {
        self.answers.len()
    }

    /// Drops the partial answers given since `mark`: their open question
    /// found a macro, but its import is not visible to the viewer, so the
    /// search goes on.
    pub(super) fn forget_partial(&mut self, mark: usize) {
        for answer in &mut self.answers[mark..] {
            if answer.state == State::Partial && answer.found.0 == NONE {
                answer.state = State::Forgotten;
            }
        }
    }
}
