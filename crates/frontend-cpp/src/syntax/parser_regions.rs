//! Translation of dev/src/syntax/parser_regions.h.
//!
//! The regions are guards that restore parser state when they end, while the
//! function that opened them goes on parsing through the same state. The
//! state is therefore a re-entered record (see ParserState): each guard holds
//! a shared borrow of the state, or of the one cell it restores, and every
//! member it writes is a Cell or a Slot.
#![forbid(unsafe_code)]
use super::parse_token_stream_h::{ParseError, ParseTokenFailure};
use super::parser_state_h::{ParserFailure, ParserState, ParserThrown};
use super::source_buffer_h::SourceFailure;
use super::stack_budget_h::stack_bytes_used;
use super::telemetry_h as telemetry;
use crate::compat::{BadAlloc, byte_string::StringError, process};
use std::cell::Cell;
use std::convert::Infallible;

pub(super) struct CExtensionScope<'s> {
    state_: &'s Cell<bool>,
    saved_: bool,
}

impl<'s> CExtensionScope<'s> {
    pub(super) fn new(state: &'s Cell<bool>) -> Self {
        let scope = Self {
            state_: state,
            saved_: state.get(),
        };
        state.set(true);
        scope
    }
}

impl Drop for CExtensionScope<'_> {
    fn drop(&mut self) {
        self.state_.set(self.saved_)
    }
}

// note_peak on a counter cell of the re-entered state: the same comparison
// and assignment, and the cell is written only when the peak rises, as
// note_peak writes through its reference.
#[cfg(not(feature = "telemetry-off"))]
#[inline(always)]
fn note_state_peak(peak: &Cell<telemetry::SmallCounter>, value: u32) {
    use super::telemetry_h::PeakValue;
    let mut current = peak.get();
    if value.greater_than(&current) {
        std::hint::cold_path();
        value.assign_to(&mut current);
        peak.set(current);
    }
}
#[cfg(feature = "telemetry-off")]
#[inline(always)]
fn note_state_peak(peak: &Cell<telemetry::SmallCounter>, value: u32) {
    let mut current = peak.get();
    telemetry::note_peak(&mut current, value);
    peak.set(current);
}

pub struct NestingGuard<'p, 'a, E = SourceFailure> {
    parser_: &'p ParserState<'a, E>,
}
impl<'p, 'a, E: ParserThrown> NestingGuard<'p, 'a, E> {
    pub fn new(parser: &'p ParserState<'a, E>) -> Result<Self, ParserFailure<E>> {
        let marker = 0u8;
        // The stack marker's address is observed numerically, never dereferenced.
        if stack_bytes_used(parser.stack_base_.get(), (&marker as *const u8) as usize)
            > parser.stack_budget_
        {
            return Err(ParserFailure::Tokens(ParseTokenFailure::Parse(
                ParseError::new(parser.location()?, c"constructs nested too deeply")?,
            )));
        }
        parser.nesting_.set(parser.nesting_.get().wrapping_add(1));
        note_state_peak(&parser.peak_nesting_, parser.nesting_.get());
        Ok(Self { parser_: parser })
    }
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
}
impl<E> Drop for NestingGuard<'_, '_, E> {
    fn drop(&mut self) {
        self.parser_
            .nesting_
            .set(self.parser_.nesting_.get().wrapping_sub(1));
    }
}

pub struct SpeculationBoundary<'p, 'a, E = SourceFailure> {
    parser_: &'p ParserState<'a, E>,
    speculation_: u32,
    open_lists_base_: usize,
}
impl<'p, 'a, E: ParserThrown> SpeculationBoundary<'p, 'a, E> {
    pub fn new(parser: &'p ParserState<'a, E>) -> Self {
        // Copy both saved scalars before either source store.
        let result = Self {
            parser_: parser,
            speculation_: parser.speculation_.get(),
            open_lists_base_: parser.open_lists_base_.get(),
        };
        parser.speculation_.set(0);
        parser.open_lists_base_.set(parser.open_lists_.len());
        result
    }
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
}
impl<E> Drop for SpeculationBoundary<'_, '_, E> {
    fn drop(&mut self) {
        self.parser_.speculation_.set(self.speculation_);
        self.parser_.open_lists_base_.set(self.open_lists_base_);
    }
}
