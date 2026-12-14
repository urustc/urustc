#![forbid(unsafe_code)]
// Translation of dev/src/preprocess/macro/macro_expander.cpp.

use super::super::arena_h::MonotonicArena;
use super::super::gnu_builtins_h::{FindGnuTrait, GnuTrait, IsGnuKeyword, ProvidedBuiltinVersion};
use super::super::hide_sets_h::HideSets;
use super::super::identifier_table_h::IdentifierTable;
use super::super::macro_definition_h::*;
use super::super::pp_lexer_h::{PPLexer, PPLexerOptions};
use super::super::pp_token_h::*;
use super::super::preprocess_error_h::PreprocessError;
use super::super::preprocessor_names_h::{PreprocessorNames, VariadicMacroName};
use super::super::source_buffer_h::{SourceBuffer, SourceFailure, SourceFailureKind};
use super::super::telemetry_h::Counter;
#[cfg(feature = "telemetry-off")]
use super::super::telemetry_h::note_peak;
use super::super::text_literal_h::{EncodingPrefix, SplitTextLiteral, TextLiteralParts};
use super::super::token_kind_h::TokenKind;
use super::*;
use crate::compat::byte_string::ByteString;
use crate::compat::vector;
use std::cell::Cell;

// The caller holds stabilized line records or the macro expander's operand
// for the entire parse. Unlike an expression cursor, this proof allows
// random access without shortening the lifetime of another token's spelling.
pub struct StableEmbedTokens<'s, 'a> {
    records: &'s [StablePPToken<'a>],
}

impl<'s, 'a> StableEmbedTokens<'s, 'a> {
    pub(crate) fn from_records(records: &'s [StablePPToken<'a>]) -> Self {
        Self { records }
    }

    pub fn records(&self) -> &'s [StablePPToken<'a>] {
        self.records
    }

    pub fn spelling(&self, index: usize) -> &'a [u8] {
        self.records[index].spelling()
    }
}

fn format_u64(mut value: u64, buffer: &mut [u8; 32]) -> &[u8] {
    let mut pos = buffer.len();
    loop {
        pos -= 1;
        buffer[pos] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    &buffer[pos..]
}

// Result propagation preserves the allocation failure constructing an exception.
macro_rules! error {
    ($location:expr, $message:expr) => {
        ExpansionFailure::Preprocess(
            PreprocessError::new($location, $message).map_err(ExpansionFailure::Allocation)?,
        )
    };
}
// Unsigned C++ telemetry wraps in debug as well as release; the off arm still
// evaluates the increment's operand and uses the existing empty counter type.
// The counter is a cell of the shared expansion state, updated in place.
macro_rules! count {
    ($counter:expr, $amount:expr) => {{
        let counter: &Cell<Counter> = &$counter;
        #[cfg(not(feature = "telemetry-off"))]
        {
            counter.set(counter.get().wrapping_add($amount as u64));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut value = counter.get();
            value.add_value($amount as u64);
            counter.set(value);
        }
    }};
}

// note_peak on a counter cell of the shared expansion state: the same
// comparison and assignment, and the cell is written only when the peak rises,
// as note_peak writes its reference.
#[cfg(not(feature = "telemetry-off"))]
#[inline(always)]
fn note_state_peak(peak: &Cell<Counter>, value: usize) {
    use super::super::telemetry_h::PeakValue;
    let mut current = peak.get();
    if value.greater_than(&current) {
        std::hint::cold_path();
        value.assign_to(&mut current);
        peak.set(current);
    }
}
#[cfg(feature = "telemetry-off")]
#[inline(always)]
fn note_state_peak(peak: &Cell<Counter>, value: usize) {
    let mut current = peak.get();
    note_peak(&mut current, value);
    peak.set(current);
}

fn IsPunctuatorToken(token: &StablePPToken<'_>, kind: TokenKind) -> bool {
    token.kind() == PPTokenKind::PreprocessingOpOrPunc && IsPunctuator(token.punctuator(), kind)
}
fn IsTextLiteral(kind: PPTokenKind) -> bool {
    kind == PPTokenKind::CharacterLiteral
        || kind == PPTokenKind::UserDefinedCharacterLiteral
        || kind == PPTokenKind::StringLiteral
        || kind == PPTokenKind::UserDefinedStringLiteral
}
fn IsIdentifierLikeOperator(token: &StablePPToken<'_>) -> bool {
    token.kind() == PPTokenKind::PreprocessingOpOrPunc
        && token
            .spelling()
            .first()
            .is_some_and(|&c| c.is_ascii_lowercase())
}
fn IsReportedAttribute(mut spelling: &[u8], mut length: u32, gnu: bool) -> bool {
    if length > 4
        && &spelling[..2] == b"__"
        && &spelling[length as usize - 2..length as usize] == b"__"
    {
        spelling = &spelling[2..];
        length -= 4;
    }
    const kStandard: &[&[u8]] = &[b"no_unique_address", b"noreturn"];
    const kGnu: &[&[u8]] = &[
        b"always_inline",
        b"noinline",
        b"noreturn",
        b"deprecated",
        b"pure",
        b"const",
        b"used",
        b"weak",
        b"packed",
        b"aligned",
        b"section",
        b"visibility",
        b"vector_size",
        b"gnu_inline",
        b"abi_tag",
        b"may_alias",
        b"using_if_exists",
        b"exclude_from_explicit_instantiation",
        b"mode",
        b"returns_nonnull",
        b"malloc",
        b"naked",
        b"ext_vector_type",
        b"cold",
        b"alias",
        b"overloadable",
        b"unavailable",
        b"constructor",
        b"destructor",
        b"transparent_union",
        b"uninitialized",
    ];
    let reported = if gnu { kGnu } else { kStandard };
    for entry in reported {
        if entry.len() == length as usize && *entry == &spelling[..length as usize] {
            return true;
        }
    }
    false
}
fn EndToken<'a>() -> StablePPToken<'a> {
    StablePPToken::end_of_file(0)
}

fn Placemark<'a>(head: &StablePPToken<'_>, flags: u8) -> StablePPToken<'a> {
    StablePPToken::new(
        PPTokenHead {
            kind: PPTokenKind::Placemarker,
            flags: flags & kLeadingSpace,
            punctuator: 0,
            spelling_flags: 0,
            begin: head.begin(),
            end: head.end(),
        },
        b"",
        None,
        0,
        0,
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ContextRead {
    Token,
    BarrierEnd,
    Empty,
}

impl<'env, 'a> MacroExpander<'env, 'a> {
    pub fn new(
        arena: MonotonicArena<'a>,
        identifiers: &'env IdentifierTable<'a>,
        names: &'env PreprocessorNames<'a>,
        environment: &'env dyn ExpansionEnvironment<'a>,
        state: &'env MacroExpansionState,
    ) -> Result<Self, ExpansionFailure> {
        // Member initialization follows C++ declaration order; HideSets is the
        // only allocating member constructor.
        let hide_sets =
            crate::compat::cpp_try!(HideSets::new().map_err(ExpansionFailure::Allocation));
        Ok(Self {
            arena_: arena,
            identifiers_: identifiers,
            names_: names,
            environment_: environment,
            controlling_expression_: false,
            embed_operand_: false,
            binary_exponents_: false,
            digit_separators_: false,
            hosted_recursion_: false,
            conditional_escapes_: false,
            assembler_: false,
            unicode_literal_prefixes_: true,
            c_edition_: super::super::source_language_h::CEdition::C17,
            digraphs_: true,
            cxx_edition_: 11,
            pending_spacing_: 0,
            building_head_: EndToken(),
            building_serial_: 0,
            building_chain_: 0,
            building_can_share_: false,
            building_has_shared_: false,
            read_serial_: 0,
            read_chain_: 0,
            read_root_: 0,
            read_disabled_: 0,
            current_: EndToken(),
            state_: state,
            scratch_: ByteString::new(),
            materialized_tokens_: Vec::new(),
            shared_reads_: Vec::new(),
            shared_tokens_: Vec::new(),
            expanded_bounds_: Vec::new(),
            expanded_tokens_: Vec::new(),
            invocations_: Vec::new(),
            argument_bounds_: Vec::new(),
            link_stack_: Vec::new(),
            argument_links_: Vec::new(),
            argument_tokens_: Vec::new(),
            context_tokens_: Vec::new(),
            contexts_: Vec::new(),
            hide_sets_: hide_sets,
        })
    }

    #[inline(never)]
    pub fn next_from<I: ExpansionInput<'a>>(
        &mut self,
        input: &mut I,
    ) -> Result<&StablePPToken<'a>, ExpansionFailure> {
        loop {
            let from_context = if !self.contexts_.is_empty() {
                match crate::compat::cpp_try!(self.read_context::<true>(None)) {
                    ContextRead::Token => true,
                    ContextRead::BarrierEnd => {
                        crate::compat::cpp_try!(self.finish_argument());
                        continue;
                    }
                    ContextRead::Empty => false,
                }
            } else {
                false
            };
            if !from_context {
                let input_token = *crate::compat::cpp_try!(input.next());
                self.current_ = input_token;
                self.read_serial_ = 0;
                self.read_disabled_ = 0;
                if self.pending_spacing_ != 0 {
                    *self.current_.flags_mut() |= self.pending_spacing_;
                    self.pending_spacing_ = 0;
                }
            }
            if self.current_.kind() == PPTokenKind::Identifier
                && crate::compat::cpp_try!(self.start_expansion(input))
            {
                continue;
            }
            if self.invocations_.is_empty() {
                return Ok(&self.current_);
            }
            crate::compat::cpp_try!(
                vector::push(&mut self.expanded_tokens_, self.current_)
                    .map_err(ExpansionFailure::Allocation)
            );
        }
    }

    #[inline(always)]
    fn start_expansion(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
    ) -> Result<bool, ExpansionFailure> {
        let Some(identifier) = self.current_.identifier() else {
            return Ok(false);
        };
        if self.controlling_expression_
            && std::ptr::eq(identifier, self.names_.defined.as_ref())
            && !self.embed_operand_
        {
            crate::compat::cpp_try!(self.replace_defined(input));
            return Ok(false);
        }
        let Some(m) = identifier.r#macro.get() else {
            return Ok(false);
        };
        if (self.current_.flags() & kPainted) != 0 {
            return Ok(false);
        }
        self.start_macro_expansion(input, m)
    }

    #[inline(never)]
    fn start_macro_expansion(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
        m: &'a MacroDefinition,
    ) -> Result<bool, ExpansionFailure> {
        let disabled = if self.hosted_recursion_
            || (self.read_serial_ != 0 && (self.current_.flags() & kArgument) != 0)
        {
            0
        } else {
            self.read_disabled_
        };
        let hidden_by_set = if self.hosted_recursion_ {
            m.name().macro_open_serial.get() != 0
        } else {
            crate::compat::cpp_try!(self.hidden(&self.current_, m))
        };
        if hidden_by_set
            || (disabled != 0 && crate::compat::cpp_try!(self.disabled_here(m, disabled)))
        {
            if !self.hosted_recursion_
                && hidden_by_set
                && (self.current_.flags() & (kArgument | kReplacedArgument)) == kArgument
            {
                count!(self.state_.counters.raw_operands_hidden, 1u64);
            }
            *self.current_.flags_mut() |= kPainted;
            return Ok(false);
        }
        if m.meta3.builtin != BuiltinMacro::None {
            crate::compat::cpp_try!(self.replace_builtin(input, m));
            return Ok(false);
        }
        let head = self.current_;
        let context_disabled = self.read_disabled_;
        let head_serial = self.read_serial_;
        let from_argument = self.read_serial_ == 0 && !self.contexts_.is_empty();
        if !m.meta3.function_like {
            let nesting = self.nesting_of(&head, from_argument, false);
            let passes = Self::passes_disabled(&head, nesting.parent);
            let inherited = if passes {
                self.begin_inherited(&head, head_serial, from_argument)
            } else {
                0
            };
            crate::compat::cpp_try!(self.push_expansion(
                m,
                &head,
                &nesting,
                if passes { context_disabled } else { 0 },
                inherited,
                None,
            ));
            return Ok(true);
        }
        if !crate::compat::cpp_try!(self.peek_is_left_paren(input)) {
            return Ok(false);
        }
        let inherited = self.begin_inherited(&head, head_serial, from_argument);
        crate::compat::cpp_try!(self.begin_invocation(
            input,
            m,
            &head,
            context_disabled,
            inherited,
            from_argument
        ));
        Ok(true)
    }

    fn hidden(
        &self,
        token: &StablePPToken<'a>,
        m: &'a MacroDefinition,
    ) -> Result<bool, ExpansionFailure> {
        if self.read_serial_ != 0
            && self.read_root_ != 0
            && token.origin() == self.read_serial_
            && token.hide_set() == self.read_chain_
        {
            return Ok(self.in_open_chain(m.name(), self.read_root_));
        }
        let origin = if token.origin() != 0 && token.hide_set() != 0 {
            self.find_open_context(token.origin())
        } else {
            None
        };
        if let Some(origin) = origin {
            let expansion = origin.state.expansion();
            if expansion.root != 0
                && m.name().macro_open_serial.get() <= origin.serial
                && expansion.chain == token.hide_set()
            {
                return Ok(self.in_open_chain(m.name(), expansion.root));
            }
        }
        self.hide_sets_
            .contains(token.hide_set(), m.name())
            .map_err(ExpansionFailure::Allocation)
    }

    fn disabled_here(
        &self,
        m: &'a MacroDefinition,
        disabled: u32,
    ) -> Result<bool, ExpansionFailure> {
        if let Some(from) = self.contexts_.last()
            && from.r#macro.is_none()
        {
            let barrier = from.state.barrier();
            if barrier.disabled_top != 0
                && disabled == from.disabled
                && m.name().macro_open_serial.get() <= barrier.disabled_top
            {
                return Ok(self.in_open_chain(m.name(), barrier.disabled_root));
            }
        }
        self.hide_sets_
            .contains(disabled, m.name())
            .map_err(ExpansionFailure::Allocation)
    }

    #[inline(always)]
    fn read_context<const KEEP_SHARED: bool>(
        &mut self,
        mut output: Option<&mut StablePPToken<'a>>,
    ) -> Result<ContextRead, ExpansionFailure> {
        loop {
            let Some(context) = self.contexts_.last_mut() else {
                return Ok(ContextRead::Empty);
            };
            if context.cursor < context.end {
                if context.r#macro.is_some() {
                    let cursor = context.cursor as usize;
                    let Some(&next) = self.context_tokens_.get(cursor) else {
                        return Ok(ContextRead::BarrierEnd);
                    };
                    if context.has_shared
                        && next.kind() == PPTokenKind::SharedExpansion
                        && (!KEEP_SHARED
                            || self.invocations_.is_empty()
                            || u64::from(next.origin()) != self.state_.binding_revision.get())
                    {
                        let index = self.contexts_.len() - 1;
                        self.materialize_context(index)?;
                        continue;
                    }
                    let token = output.as_deref_mut().unwrap_or(&mut self.current_);
                    *token = next;
                    context.cursor = context.cursor.wrapping_add(1);
                    let expansion = context.state.expansion();
                    self.read_serial_ = context.serial;
                    self.read_chain_ = expansion.chain;
                    self.read_root_ = expansion.root;
                    self.read_disabled_ = context.disabled;
                    if self.pending_spacing_ != 0 {
                        *token.flags_mut() |= self.pending_spacing_;
                        self.pending_spacing_ = 0;
                    }
                    return Ok(ContextRead::Token);
                }
                let Some(&next) = self.argument_tokens_.get(context.cursor as usize) else {
                    return Ok(ContextRead::BarrierEnd);
                };
                let token = output.as_deref_mut().unwrap_or(&mut self.current_);
                *token = next;
                context.cursor = context.cursor.wrapping_add(1);
                self.read_serial_ = 0;
                self.read_disabled_ = if (token.flags() & kFromArgument) != 0 {
                    context.state.barrier().outer
                } else {
                    context.disabled
                };
                if self.pending_spacing_ != 0 {
                    *token.flags_mut() |= self.pending_spacing_;
                    self.pending_spacing_ = 0;
                }
                return Ok(ContextRead::Token);
            }
            if context.r#macro.is_none() {
                *output.as_deref_mut().unwrap_or(&mut self.current_) = EndToken();
                return Ok(ContextRead::BarrierEnd);
            }
            self.pop_context();
        }
    }

    fn read<const HEADER_OPERAND: bool, const KEEP_SHARED: bool>(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
        mut output: Option<&mut StablePPToken<'a>>,
    ) -> Result<bool, ExpansionFailure> {
        match crate::compat::cpp_try!(self.read_context::<KEEP_SHARED>(output.as_deref_mut())) {
            ContextRead::Token => Ok(true),
            ContextRead::BarrierEnd => Ok(false),
            ContextRead::Empty => {
                let input_token = *if HEADER_OPERAND {
                    input.next_header_operand()?
                } else {
                    input.next()?
                };
                // Select the member destination only after the producer demand.
                let token = output.unwrap_or(&mut self.current_);
                *token = input_token;
                self.read_serial_ = 0;
                self.read_disabled_ = 0;
                if self.pending_spacing_ != 0 {
                    *token.flags_mut() |= self.pending_spacing_;
                    self.pending_spacing_ = 0;
                }
                Ok(true)
            }
        }
    }

    fn peek_is_left_paren(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
    ) -> Result<bool, ExpansionFailure> {
        loop {
            let Some(context) = self.contexts_.last() else {
                let peeked = crate::compat::cpp_try!(input.peek());
                return Ok(IsPunctuatorToken(peeked, TokenKind::OP_LPAREN));
            };
            if context.cursor < context.end {
                let Some(next) = self.tokens_of(context).get(context.cursor as usize) else {
                    return Ok(false);
                };
                return Ok(if next.kind() == PPTokenKind::SharedExpansion {
                    IsPunctuator(next.punctuator(), TokenKind::OP_LPAREN)
                } else {
                    IsPunctuatorToken(next, TokenKind::OP_LPAREN)
                });
            }
            if context.r#macro.is_none() {
                return Ok(false);
            }
            self.pop_context();
        }
    }

    fn pop_context(&mut self) {
        if let Some(context) = self.contexts_.pop() {
            if let Some(m) = context.r#macro {
                m.name()
                    .macro_open_serial
                    .set(context.state.expansion().previous_open);
                self.context_tokens_.truncate(context.begin as usize);
            }
            if self.contexts_.is_empty() && self.invocations_.is_empty() {
                self.shared_tokens_.clear();
            }
        }
    }

    fn find_open_context(&self, serial: u32) -> Option<&Context<'a>> {
        let len = self.contexts_.len();
        let top = len.saturating_sub(Self::kTopProbe);
        for context in self.contexts_[top..].iter().rev() {
            if context.serial < serial {
                return None;
            }
            if context.serial == serial && context.r#macro.is_some() {
                return Some(context);
            }
        }
        let prefix = &self.contexts_[..top];
        let first = prefix.partition_point(|context| context.serial < serial);
        prefix
            .get(first)
            .filter(|context| context.r#macro.is_some() && context.serial == serial)
    }

    fn nesting_of(
        &self,
        head: &StablePPToken<'a>,
        from_argument: bool,
        function_like: bool,
    ) -> Nesting {
        if self.hosted_recursion_ {
            return Nesting {
                parent: 0,
                chain: 0,
            };
        }
        if (head.flags() & kArgument) != 0 || head.origin() == 0 {
            return Nesting {
                parent: 0,
                chain: 0,
            };
        }
        if let Some(context) = self.find_open_context(head.origin()) {
            return Nesting {
                parent: context.serial,
                chain: context.state.expansion().chain,
            };
        }
        if from_argument
            && let Some(barrier) = self.contexts_.last()
            && (!function_like
                || self
                    .argument_tokens_
                    .get(barrier.cursor as usize)
                    .is_some_and(|t| (t.flags() & kFollowsInContext) != 0))
        {
            return Nesting {
                parent: head.origin(),
                chain: head.hide_set(),
            };
        }
        Nesting {
            parent: 0,
            chain: 0,
        }
    }

    fn begin_inherited(
        &self,
        head: &StablePPToken<'a>,
        head_serial: u32,
        from_argument: bool,
    ) -> u32 {
        if self.hosted_recursion_ {
            return 0;
        }
        if self.contexts_.is_empty() {
            return 0;
        }
        let top = self.contexts_.last().unwrap();
        if top.r#macro.is_none() {
            return if from_argument && (head.flags() & kFromArgument) != 0 {
                top.state.barrier().outer
            } else {
                top.inherited
            };
        }
        if top.serial == head_serial
            && (head.flags() & (kArgument | kReplacedArgument)) == kArgument
        {
            return 0;
        }
        top.inherited
    }

    fn chain_root(&self, parent: u32) -> u32 {
        if parent == 0 {
            return self.building_serial_;
        }
        if let Some(top) = self.contexts_.last()
            && top.r#macro.is_some()
            && top.serial == parent
        {
            return top.state.expansion().root;
        }
        0
    }

    fn begin_invocation(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
        m: &'a MacroDefinition,
        head: &StablePPToken<'a>,
        context_disabled: u32,
        inherited: u32,
        from_argument: bool,
    ) -> Result<(), ExpansionFailure> {
        // Rust initializes the local descriptor before borrowing it; count
        // and the unused fields are overwritten before any published use.
        let mut arguments = Arguments {
            bounds: self.argument_bounds_.len() as u32,
            expanded: self.expanded_bounds_.len() as u32,
            token_mark: self.argument_tokens_.len() as u32,
            expanded_mark: self.expanded_tokens_.len() as u32,
            count: 0,
            disabled: 0,
            outer: 0,
            disabled_top: 0,
            disabled_root: 0,
        };
        let nesting = self.nesting_of(head, from_argument, true);
        arguments.disabled = crate::compat::cpp_try!(
            self.hide_sets_
                .merge(
                    if nesting.parent != 0 {
                        head.hide_set()
                    } else {
                        0
                    },
                    inherited,
                )
                .map_err(ExpansionFailure::Allocation)
        );
        arguments.outer = arguments.disabled;
        arguments.disabled_top = 0;
        arguments.disabled_root = 0;
        if !crate::compat::cpp_try!(self.collect_nested_arguments(m, &mut arguments)) {
            let mut left_paren = EndToken();
            crate::compat::cpp_try!(self.read::<false, false>(input, Some(&mut left_paren)));
            crate::compat::cpp_try!(self.collect_arguments(input, m, head, &mut arguments));
        }
        if nesting.parent != 0
            && arguments.disabled == nesting.chain
            && let Some(parent) = self.find_open_context(nesting.parent)
        {
            let root = parent.state.expansion().root;
            if root != 0 {
                arguments.disabled_top = parent.serial;
                arguments.disabled_root = root;
            }
        }
        crate::compat::cpp_try!(self.check_argument_count(m, head, &mut arguments));
        crate::compat::cpp_try!(
            vector::push(
                &mut self.invocations_,
                Invocation {
                    r#macro: m,
                    head: *head,
                    nesting,
                    list_disabled: if Self::passes_disabled(head, nesting.parent) {
                        context_disabled
                    } else {
                        0
                    },
                    inherited: if Self::passes_disabled(head, nesting.parent) {
                        inherited
                    } else {
                        0
                    },
                    arguments,
                    argument: 0,
                    replacement: 0,
                    pending_spacing: self.pending_spacing_,
                },
            )
            .map_err(ExpansionFailure::Allocation)
        );
        note_state_peak(
            &self.state_.counters.peak_invocations,
            self.invocations_.len(),
        );
        if m.meta3.has_va_opt {
            let count = arguments
                .expanded
                .wrapping_add(2u32.wrapping_mul(arguments.count));
            vector::resize(&mut self.expanded_bounds_, count as usize, u32::MAX)?;
            return self.advance_optional_arguments();
        }
        self.advance_arguments()
    }

    fn collect_arguments(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
        m: &'a MacroDefinition,
        head: &StablePPToken<'a>,
        arguments: &mut Arguments,
    ) -> Result<(), ExpansionFailure> {
        let variable = if m.meta3.variadic {
            u32::from(m.param_len()).wrapping_sub(1)
        } else {
            u32::MAX
        };
        let mut index = 0u32;
        let mut depth = 0u32;
        let mut start = arguments.token_mark;
        self.link_stack_.clear();
        let mut previous_serial = 0;
        let mut token = EndToken();
        loop {
            if !crate::compat::cpp_try!(self.read::<false, false>(input, Some(&mut token)))
                || token.kind() == PPTokenKind::EndOfFile
            {
                if token.kind() == PPTokenKind::EndOfFile
                    && crate::compat::cpp_try!(input.continue_macro_arguments(self.environment_))
                {
                    previous_serial = 0;
                    continue;
                }
                return Err(error!(head.begin(), c"unterminated macro invocation"));
            }
            if self.hosted_recursion_
                && token.kind() == PPTokenKind::Identifier
                && token
                    .identifier()
                    .is_some_and(|id| !id.r#macro.is_null() && id.macro_open_serial.get() != 0)
            {
                *token.flags_mut() |= kPainted;
            }
            if self.read_serial_ != 0 && self.read_serial_ == previous_serial {
                *token.flags_mut() |= kFollowsInContext;
            }
            previous_serial = self.read_serial_;
            if self.read_serial_ == 0 && !self.contexts_.is_empty() {
                arguments.outer = crate::compat::cpp_try!(
                    self.hide_sets_
                        .merge(arguments.outer, self.read_disabled_)
                        .map_err(ExpansionFailure::Allocation)
                );
                *token.flags_mut() |= kFromArgument;
            }
            let position = self.argument_tokens_.len() as u32;
            if token.kind() == PPTokenKind::PreprocessingOpOrPunc {
                if IsPunctuator(token.punctuator(), TokenKind::OP_LPAREN) {
                    depth = depth.wrapping_add(1);
                    crate::compat::cpp_try!(
                        vector::push(&mut self.link_stack_, position)
                            .map_err(ExpansionFailure::Allocation)
                    );
                } else if IsPunctuator(token.punctuator(), TokenKind::OP_RPAREN) {
                    if depth == 0 {
                        break;
                    }
                    depth = depth.wrapping_sub(1);
                    if let Some(link) = self.link_stack_.pop()
                        && let Some(slot) = self.argument_links_.get_mut(link as usize)
                    {
                        *slot = position;
                    }
                } else if IsPunctuator(token.punctuator(), TokenKind::OP_COMMA) {
                    if depth != 0 {
                        if let Some(top) = self.link_stack_.last_mut() {
                            if let Some(slot) = self.argument_links_.get_mut(*top as usize) {
                                *slot = position;
                            }
                            *top = position;
                        }
                    } else if index != variable {
                        crate::compat::cpp_try!(
                            vector::push(&mut self.argument_bounds_, start)
                                .map_err(ExpansionFailure::Allocation)
                        );
                        crate::compat::cpp_try!(
                            vector::push(&mut self.argument_bounds_, position)
                                .map_err(ExpansionFailure::Allocation)
                        );
                        start = position;
                        index = index.wrapping_add(1);
                        continue;
                    }
                }
            }
            crate::compat::cpp_try!(
                vector::push(&mut self.argument_tokens_, token)
                    .map_err(ExpansionFailure::Allocation)
            );
            crate::compat::cpp_try!(
                vector::push(&mut self.argument_links_, u32::MAX)
                    .map_err(ExpansionFailure::Allocation)
            );
        }
        crate::compat::cpp_try!(
            vector::push(&mut self.argument_bounds_, start).map_err(ExpansionFailure::Allocation)
        );
        crate::compat::cpp_try!(
            vector::push(
                &mut self.argument_bounds_,
                self.argument_tokens_.len() as u32,
            )
            .map_err(ExpansionFailure::Allocation)
        );
        arguments.count = index.wrapping_add(1);
        count!(
            self.state_.counters.argument_tokens,
            self.argument_tokens_
                .len()
                .wrapping_sub(arguments.token_mark as usize)
        );
        Ok(())
    }

    fn collect_nested_arguments(
        &mut self,
        m: &'a MacroDefinition,
        arguments: &mut Arguments,
    ) -> Result<bool, ExpansionFailure> {
        let Some(context) = self.contexts_.last_mut() else {
            return Ok(false);
        };
        if context.r#macro.is_some() {
            return Ok(false);
        }
        count!(self.state_.counters.nested_collections, 1u64);
        arguments.outer = crate::compat::cpp_try!(
            self.hide_sets_
                .merge(arguments.disabled, context.state.barrier().outer)
                .map_err(ExpansionFailure::Allocation)
        );
        let variable = if m.meta3.variadic {
            u32::from(m.param_len()).wrapping_sub(1)
        } else {
            u32::MAX
        };
        let open = context.cursor;
        let mut index = 0u32;
        let mut start = open.wrapping_add(1);
        let Some(&mut_at) = self.argument_links_.get(open as usize) else {
            return Ok(false);
        };
        let mut at = mut_at;
        while let Some(token) = self.argument_tokens_.get(at as usize)
            && !IsPunctuatorToken(token, TokenKind::OP_RPAREN)
        {
            if index != variable {
                crate::compat::cpp_try!(
                    vector::push(&mut self.argument_bounds_, start)
                        .map_err(ExpansionFailure::Allocation)
                );
                crate::compat::cpp_try!(
                    vector::push(&mut self.argument_bounds_, at)
                        .map_err(ExpansionFailure::Allocation)
                );
                start = at.wrapping_add(1);
                index = index.wrapping_add(1);
            }
            let Some(&next_at) = self.argument_links_.get(at as usize) else {
                break;
            };
            at = next_at;
        }
        crate::compat::cpp_try!(
            vector::push(&mut self.argument_bounds_, start).map_err(ExpansionFailure::Allocation)
        );
        crate::compat::cpp_try!(
            vector::push(&mut self.argument_bounds_, at).map_err(ExpansionFailure::Allocation)
        );
        arguments.count = index.wrapping_add(1);
        context.cursor = at.wrapping_add(1);
        Ok(true)
    }

    fn check_argument_count(
        &mut self,
        m: &'a MacroDefinition,
        head: &StablePPToken<'a>,
        arguments: &mut Arguments,
    ) -> Result<(), ExpansionFailure> {
        let (parameters, variadic) = (u32::from(m.param_len()), m.meta3.variadic);
        if parameters == 0 {
            let bounds = arguments.bounds as usize;
            let empty_single = self
                .argument_bounds_
                .get(bounds..)
                .and_then(|s| s.first_chunk::<2>())
                .is_some_and(|&[b, e]| b == e);
            if arguments.count != 1 || !empty_single {
                return Err(error!(head.begin(), c"too many macro arguments"));
            }
            arguments.count = 0;
        } else if arguments.count.wrapping_add(1) == parameters && variadic {
            self.environment_
                .check_variadic_omission(head, m.meta1.location)?;
            let end = self.argument_bounds_.last().copied().unwrap_or(0);
            crate::compat::cpp_try!(
                vector::push(&mut self.argument_bounds_, end).map_err(ExpansionFailure::Allocation)
            );
            crate::compat::cpp_try!(
                vector::push(&mut self.argument_bounds_, end).map_err(ExpansionFailure::Allocation)
            );
            arguments.count = parameters;
        } else if arguments.count != parameters {
            return Err(error!(
                head.begin(),
                if arguments.count < parameters {
                    c"too few macro arguments"
                } else {
                    c"too many macro arguments"
                }
            ));
        }
        Ok(())
    }

    fn advance_arguments(&mut self) -> Result<(), ExpansionFailure> {
        let invocation_index = self.invocations_.len() - 1;
        let arguments = self.invocations_[invocation_index].arguments;
        while self.invocations_[invocation_index].argument < arguments.count {
            let i = self.invocations_[invocation_index].argument;
            let m = self.invocations_[invocation_index].r#macro;
            let expanded = (m.uses()[i as usize] & kParameterExpanded) != 0;
            if expanded {
                count!(self.state_.counters.argument_expansions, 1u64);
                crate::compat::cpp_try!(
                    vector::push(
                        &mut self.expanded_bounds_,
                        self.expanded_tokens_.len() as u32,
                    )
                    .map_err(ExpansionFailure::Allocation)
                );
                let begin = self.argument_bounds_
                    [arguments.bounds.wrapping_add(2u32.wrapping_mul(i)) as usize];
                let end = self.argument_bounds_[arguments
                    .bounds
                    .wrapping_add(2u32.wrapping_mul(i))
                    .wrapping_add(1) as usize];
                crate::compat::cpp_try!(self.push_barrier(&arguments, begin, end));
                self.pending_spacing_ = 0;
                return Ok(());
            }
            crate::compat::cpp_try!(
                vector::push(&mut self.expanded_bounds_, 0).map_err(ExpansionFailure::Allocation)
            );
            crate::compat::cpp_try!(
                vector::push(&mut self.expanded_bounds_, 0).map_err(ExpansionFailure::Allocation)
            );
            self.invocations_[invocation_index].argument = i.wrapping_add(1);
        }
        self.complete_invocation()
    }

    fn request_argument(
        &mut self,
        invocation: usize,
        parameter: u32,
    ) -> Result<bool, ExpansionFailure> {
        let arguments = self.invocations_[invocation].arguments;
        let index = arguments
            .expanded
            .wrapping_add(2u32.wrapping_mul(parameter));
        let first = &mut self.expanded_bounds_[index as usize];
        if *first != u32::MAX {
            return Ok(false);
        }
        *first = self.expanded_tokens_.len() as u32;
        self.invocations_[invocation].argument = parameter;
        count!(self.state_.counters.argument_expansions, 1u64);
        let raw = arguments.bounds.wrapping_add(2u32.wrapping_mul(parameter));
        self.push_barrier(
            &arguments,
            self.argument_bounds_[raw as usize],
            self.argument_bounds_[raw.wrapping_add(1) as usize],
        )?;
        self.pending_spacing_ = 0;
        Ok(true)
    }

    fn has_variable_tokens(&self, definition: &MacroDefinition, arguments: &Arguments) -> bool {
        let range = arguments
            .expanded
            .wrapping_add(2 * (u32::from(definition.param_len()) - 1));
        self.expanded_bounds_[range as usize]
            != self.expanded_bounds_[range.wrapping_add(1) as usize]
    }

    fn advance_optional_arguments(&mut self) -> Result<(), ExpansionFailure> {
        let index = self.invocations_.len() - 1;
        let definition = self.invocations_[index].r#macro;
        let body = definition.body();
        while self.invocations_[index].replacement < definition.body_len() {
            let cursor = self.invocations_[index].replacement;
            let tail = body[cursor as usize].tail();
            if tail.role == ReplacementRole::VaOpt {
                if self.request_argument(index, u32::from(definition.param_len()) - 1)? {
                    return Ok(());
                }
                self.invocations_[index].replacement =
                    if self.has_variable_tokens(definition, &self.invocations_[index].arguments) {
                        cursor.wrapping_add(2)
                    } else {
                        tail.parameter.wrapping_add(1)
                    };
            } else {
                self.invocations_[index].replacement = cursor.wrapping_add(1);
                if tail.role == ReplacementRole::Parameter
                    && self.request_argument(index, tail.parameter)?
                {
                    return Ok(());
                }
            }
        }
        self.complete_invocation()
    }

    fn push_barrier(
        &mut self,
        arguments: &Arguments,
        begin: u32,
        end: u32,
    ) -> Result<(), ExpansionFailure> {
        vector::push(
            &mut self.contexts_,
            Context {
                begin,
                cursor: begin,
                end,
                serial: self.state_.serial.get(),
                r#macro: None,
                disabled: arguments.disabled,
                inherited: arguments.disabled,
                state: ContextState::from_barrier(BarrierContext {
                    outer: arguments.outer,
                    disabled_top: arguments.disabled_top,
                    disabled_root: arguments.disabled_root,
                }),
                has_shared: false,
            },
        )
        .map_err(ExpansionFailure::Allocation)
    }

    #[inline(never)]
    fn finish_argument(&mut self) -> Result<(), ExpansionFailure> {
        self.contexts_.pop();
        let Some(invocation) = self.invocations_.last() else {
            return Ok(());
        };
        if invocation.r#macro.meta3.has_va_opt {
            let end = invocation
                .arguments
                .expanded
                .wrapping_add(2u32.wrapping_mul(invocation.argument))
                .wrapping_add(1);
            if let Some(slot) = self.expanded_bounds_.get_mut(end as usize) {
                *slot = self.expanded_tokens_.len() as u32;
            }
            return self.advance_optional_arguments();
        }
        crate::compat::cpp_try!(
            vector::push(
                &mut self.expanded_bounds_,
                self.expanded_tokens_.len() as u32,
            )
            .map_err(ExpansionFailure::Allocation)
        );
        if let Some(invocation) = self.invocations_.last_mut() {
            invocation.argument = invocation.argument.wrapping_add(1);
        }
        self.advance_arguments()
    }

    fn complete_invocation(&mut self) -> Result<(), ExpansionFailure> {
        // Copy the trivial descriptor to avoid a self/member borrow across
        // push_expansion; the owning live invocation is removed only afterward.
        let invocation = *self.invocations_.last().unwrap();
        self.pending_spacing_ = invocation.pending_spacing;
        crate::compat::cpp_try!(self.push_expansion(
            invocation.r#macro,
            &invocation.head,
            &invocation.nesting,
            invocation.list_disabled,
            invocation.inherited,
            Some(&invocation.arguments),
        ));
        let arguments = invocation.arguments;
        self.argument_tokens_
            .truncate(arguments.token_mark as usize);
        self.argument_links_.truncate(arguments.token_mark as usize);
        self.argument_bounds_.truncate(arguments.bounds as usize);
        self.expanded_tokens_
            .truncate(arguments.expanded_mark as usize);
        self.expanded_bounds_.truncate(arguments.expanded as usize);
        self.invocations_.pop();
        Ok(())
    }

    fn push_expansion(
        &mut self,
        m: &'a MacroDefinition,
        head: &StablePPToken<'a>,
        nesting: &Nesting,
        disabled: u32,
        inherited: u32,
        arguments: Option<&Arguments>,
    ) -> Result<(), ExpansionFailure> {
        count!(self.state_.counters.invocations, 1u64);
        if m.body_len() == 0 {
            self.pending_spacing_ |= head.flags() & (kLeadingSpace | kStartOfLine);
            return Ok(());
        }
        let begin = self.context_tokens_.len() as u32;
        let argument_hide_set = if arguments.is_some() && !self.hosted_recursion_ {
            crate::compat::cpp_try!(
                self.hide_sets_
                    .add(
                        if (head.flags() & kArgument) != 0 {
                            head.hide_set()
                        } else {
                            0
                        },
                        m.name(),
                    )
                    .map_err(ExpansionFailure::Allocation)
            )
        } else {
            0
        };
        if self.state_.serial.get() == u32::MAX {
            return Err(error!(
                head.begin(),
                c"too many macro invocations in one translation unit"
            ));
        }
        self.building_head_ = *head;
        let serial = &self.state_.serial;
        serial.set(serial.get().wrapping_add(1));
        self.building_serial_ = serial.get();
        // chain is a same-owner set id.
        self.building_chain_ = if self.hosted_recursion_ {
            0
        } else {
            crate::compat::cpp_try!(
                self.hide_sets_
                    .add(nesting.chain, m.name())
                    .map_err(ExpansionFailure::Allocation)
            )
        };
        self.building_can_share_ = self.invocations_.len() > 1
            && arguments.is_some()
            && !m.meta3.has_va_opt
            && !m.meta3.has_paste
            && !self.controlling_expression_;
        self.building_has_shared_ = false;
        let mut has_placemarkers = false;
        let mut first_item_emitted = self.substitute_list::<false>(
            m,
            arguments,
            argument_hide_set,
            0,
            m.body_len(),
            &mut has_placemarkers,
        )?;
        first_item_emitted = first_item_emitted
            && self
                .context_tokens_
                .get(begin as usize)
                .is_some_and(|t| t.kind() != PPTokenKind::Placemarker);
        if has_placemarkers {
            self.remove_placemarkers(begin);
        }
        let end = self.context_tokens_.len() as u32;
        count!(
            self.state_.counters.produced_tokens,
            end.wrapping_sub(begin)
        );
        if self.building_has_shared_ {
            for &record in self
                .context_tokens_
                .get(begin as usize..end as usize)
                .unwrap_or(&[])
            {
                if record.kind() == PPTokenKind::SharedExpansion {
                    let saved = record.len().wrapping_sub(1);
                    count!(self.state_.counters.produced_tokens, saved);
                    count!(self.state_.counters.shared_replacement_tokens, saved);
                }
            }
        }
        if begin == end {
            self.pending_spacing_ |= head.flags() & (kLeadingSpace | kStartOfLine);
            return Ok(());
        }
        if let Some(first) = self.context_tokens_.get_mut(begin as usize) {
            let own = if first_item_emitted { 0 } else { first.flags() };
            first.set_flags(
                (first.flags() & !(kLeadingSpace | kStartOfLine))
                    | ((head.flags() | own) & (kLeadingSpace | kStartOfLine)),
            );
        }
        let context = Context {
            begin,
            cursor: begin,
            end,
            serial: self.building_serial_,
            r#macro: Some(m),
            disabled,
            inherited,
            state: ContextState::from_expansion(ExpansionContext {
                chain: self.building_chain_,
                root: self.chain_root(nesting.parent),
                previous_open: m.name().macro_open_serial.get(),
            }),
            has_shared: self.building_has_shared_,
        };
        crate::compat::cpp_try!(
            vector::push(&mut self.contexts_, context).map_err(ExpansionFailure::Allocation)
        );
        m.name().macro_open_serial.set(self.building_serial_);
        note_state_peak(&self.state_.counters.peak_contexts, self.contexts_.len());
        note_state_peak(
            &self.state_.counters.peak_context_tokens,
            self.context_tokens_.len(),
        );
        Ok(())
    }

    fn substitute_list<const OPTIONAL: bool>(
        &mut self,
        definition: &'a MacroDefinition,
        arguments: Option<&Arguments>,
        argument_hide_set: u32,
        first: u32,
        last: u32,
        has_placemarkers: &mut bool,
    ) -> Result<bool, ExpansionFailure> {
        let begin = self.context_tokens_.len();
        let head = self.building_head_;
        let body = definition.body();
        let mut paste = false;
        let mut comma_paste = false;
        let mut first_item_emitted = false;
        let mut i = first;
        while i < last {
            let Some(slot) = body.get(i as usize) else {
                break;
            };
            let tail = slot.tail();
            match tail.role {
                ReplacementRole::Token => {
                    let mut token = macro_body_token(slot);
                    token.set_begin(head.begin());
                    token.set_end(head.end());
                    token.set_hide_set(self.building_chain_);
                    token.set_origin(self.building_serial_);
                    crate::compat::cpp_try!(self.emit(&token, &mut paste));
                }
                ReplacementRole::Parameter => {
                    let Some(args) = arguments else {
                        break;
                    };
                    let index = args
                        .expanded
                        .wrapping_add(2u32.wrapping_mul(tail.parameter))
                        as usize;
                    let Some(&[argument_begin, argument_end]) = self
                        .expanded_bounds_
                        .get(index..)
                        .and_then(|s| s.first_chunk::<2>())
                    else {
                        break;
                    };
                    let flags = macro_body_token(slot).flags();
                    if OPTIONAL && argument_begin == argument_end {
                        *has_placemarkers = true;
                        self.emit(&Placemark(&head, flags), &mut paste)?;
                    } else {
                        self.substitute::<true>(
                            argument_begin,
                            argument_end,
                            flags,
                            argument_hide_set,
                            true,
                            &mut paste,
                        )?;
                    }
                }
                ReplacementRole::RawParameter => {
                    let Some(args) = arguments else {
                        break;
                    };
                    let index =
                        args.bounds.wrapping_add(2u32.wrapping_mul(tail.parameter)) as usize;
                    let Some(&[raw_begin, raw_end]) = self
                        .argument_bounds_
                        .get(index..)
                        .and_then(|s| s.first_chunk::<2>())
                    else {
                        break;
                    };
                    if comma_paste {
                        comma_paste = false;
                        if raw_begin == raw_end {
                            self.context_tokens_.pop();
                        }
                    }
                    if raw_begin == raw_end {
                        *has_placemarkers = true;
                        self.emit(&Placemark(&head, 0), &mut paste)?;
                    } else {
                        let flags = macro_body_token(slot).flags();
                        crate::compat::cpp_try!(
                            self.substitute::<false>(
                                raw_begin, raw_end, flags, 0, false, &mut paste,
                            )
                        );
                    }
                }
                ReplacementRole::Stringize => {
                    let Some(args) = arguments else {
                        break;
                    };
                    let index =
                        args.bounds.wrapping_add(2u32.wrapping_mul(tail.parameter)) as usize;
                    let Some(&[raw_begin, raw_end]) = self
                        .argument_bounds_
                        .get(index..)
                        .and_then(|s| s.first_chunk::<2>())
                    else {
                        break;
                    };
                    let flags = macro_body_token(slot).flags();
                    let token = self.stringize::<false>(raw_begin, raw_end, flags, &head)?;
                    crate::compat::cpp_try!(self.emit(&token, &mut paste));
                }
                ReplacementRole::StringizedParameter => {}
                ReplacementRole::Paste => {
                    paste = true;
                }
                ReplacementRole::CommaPaste => {
                    comma_paste = true;
                }
                ReplacementRole::VaOpt | ReplacementRole::StringizeVaOpt => {
                    let Some(args) = arguments else {
                        break;
                    };
                    first_item_emitted |= i == first;
                    i = self
                        .substitute_optional(
                            definition,
                            args,
                            argument_hide_set,
                            i,
                            &mut paste,
                            has_placemarkers,
                        )?
                        .wrapping_add(1);
                    continue;
                }
                _ => {}
            }
            if i == first {
                first_item_emitted = self.context_tokens_.len() != begin;
            }
            i = i.wrapping_add(1);
        }
        Ok(first_item_emitted)
    }

    fn substitute_optional(
        &mut self,
        definition: &'a MacroDefinition,
        arguments: &Arguments,
        argument_hide_set: u32,
        index: u32,
        paste: &mut bool,
        has_placemarkers: &mut bool,
    ) -> Result<u32, ExpansionFailure> {
        let body = definition.body();
        let op_slot = &body[index as usize];
        let op_flags = macro_body_token(op_slot).flags();
        let stringify = op_slot.tail().role == ReplacementRole::StringizeVaOpt;
        let open = index.wrapping_add(u32::from(stringify));
        let close = body[open as usize].tail().parameter;
        let begin = self.context_tokens_.len() as u32;
        if self.has_variable_tokens(definition, arguments) {
            self.substitute_list::<true>(
                definition,
                Some(arguments),
                argument_hide_set,
                open.wrapping_add(2),
                close,
                has_placemarkers,
            )?;
        }
        if stringify {
            let head = self.building_head_;
            let literal =
                self.stringize::<true>(begin, self.context_tokens_.len() as u32, op_flags, &head)?;
            self.context_tokens_.truncate(begin as usize);
            self.emit(&literal, paste)?;
        } else if begin as usize == self.context_tokens_.len() {
            *has_placemarkers = true;
            self.emit(&Placemark(&self.building_head_, op_flags), paste)?;
        } else {
            let begin = begin as usize;
            let flags = self.context_tokens_[begin].flags();
            self.context_tokens_[begin]
                .set_flags((flags & !kLeadingSpace) | (op_flags & kLeadingSpace));
            if *paste {
                let mut left = self.context_tokens_[begin - 1];
                let mut first = self.context_tokens_[begin];
                if self.paste_tokens(&mut left, &mut first)? {
                    self.context_tokens_[begin - 1] = left;
                    self.context_tokens_.remove(begin);
                } else {
                    self.context_tokens_[begin] = first;
                }
                *paste = false;
            }
        }
        Ok(close)
    }

    fn substitute<const FROM_EXPANDED: bool>(
        &mut self,
        begin: u32,
        end: u32,
        flags: u8,
        hide_set: u32,
        replace_hide_set: bool,
        paste: &mut bool,
    ) -> Result<(), ExpansionFailure> {
        let count = end.wrapping_sub(begin);
        if replace_hide_set
            && self.building_can_share_
            && !*paste
            && count != 0
            && (count >= 32 || !self.shared_tokens_.is_empty())
            && self.state_.binding_revision.get() <= u64::from(u32::MAX)
        {
            self.share_argument(begin, end, flags, hide_set)
        } else if replace_hide_set && !self.shared_tokens_.is_empty() {
            self.copy_argument::<true, FROM_EXPANDED>(begin, end, flags, hide_set, true, paste)
        } else {
            self.copy_argument::<false, FROM_EXPANDED>(
                begin,
                end,
                flags,
                hide_set,
                replace_hide_set,
                paste,
            )
        }
    }

    fn copy_argument<const HAS_SHARED: bool, const FROM_EXPANDED: bool>(
        &mut self,
        begin: u32,
        end: u32,
        flags: u8,
        hide_set: u32,
        replace_hide_set: bool,
        paste: &mut bool,
    ) -> Result<(), ExpansionFailure> {
        for i in begin..end {
            let source = if FROM_EXPANDED {
                &self.expanded_tokens_
            } else {
                &self.argument_tokens_
            };
            let Some(&mut_token) = source.get(i as usize) else {
                break;
            };
            let mut token = mut_token;
            if HAS_SHARED && token.kind() == PPTokenKind::SharedExpansion {
                token.set_hide_set(hide_set);
                *token.flags_mut() &= !kStartOfLine;
                if i == begin {
                    token.set_flags((token.flags() & !kLeadingSpace) | (flags & kLeadingSpace));
                }
                if *paste {
                    self.materialized_tokens_.clear();
                    Self::append_shared(
                        &mut self.materialized_tokens_,
                        &token,
                        &self.shared_tokens_,
                        &mut self.shared_reads_,
                    )?;
                    for j in 0..self.materialized_tokens_.len() {
                        let Some(&materialized) = self.materialized_tokens_.get(j) else {
                            break;
                        };
                        self.emit(&materialized, paste)?;
                    }
                } else {
                    Self::append_shared(
                        &mut self.context_tokens_,
                        &token,
                        &self.shared_tokens_,
                        &mut self.shared_reads_,
                    )?;
                }
                continue;
            }
            if replace_hide_set {
                token.set_hide_set(hide_set);
                token.set_origin(0);
            } else if (token.flags() & kReplacedArgument) != 0 {
                token.set_hide_set(self.hide_sets_.without_last(token.hide_set()));
            }
            token.set_flags(
                (token.flags()
                    & !(kStartOfLine | kReplacedArgument | kFollowsInContext | kFromArgument))
                    | kArgument
                    | if replace_hide_set {
                        kReplacedArgument
                    } else {
                        0
                    },
            );
            if i == begin {
                token.set_flags((token.flags() & !kLeadingSpace) | (flags & kLeadingSpace));
            }
            crate::compat::cpp_try!(self.emit(&token, paste));
        }
        Ok(())
    }

    fn share_argument(
        &mut self,
        begin: u32,
        end: u32,
        flags: u8,
        hide_set: u32,
    ) -> Result<(), ExpansionFailure> {
        let mut paste = false;
        let mut i = begin;
        while i < end {
            let first = i;
            let mut length = 0u64;
            let mut existing = false;
            while i < end {
                let token = self.expanded_tokens_[i as usize];
                if token.kind() == PPTokenKind::SharedExpansion {
                    if u64::from(token.origin()) != self.state_.binding_revision.get() {
                        break;
                    }
                    existing = true;
                    length += u64::from(token.len());
                } else {
                    if token.kind() == PPTokenKind::Identifier
                        && (token.flags() & kPainted) == 0
                        && token.identifier().is_some_and(|id| !id.r#macro.is_null())
                    {
                        break;
                    }
                    length += 1;
                }
                i += 1;
            }
            let count = i - first;
            let spacing = if first == begin {
                flags
            } else {
                self.expanded_tokens_[first as usize].flags()
            };
            if (existing || count >= 32)
                && length <= u64::from(u32::MAX)
                && count as usize <= u32::MAX as usize - self.shared_tokens_.len()
            {
                self.emit_shared(first, i, length as u32, spacing, hide_set)?;
            } else {
                self.copy_argument::<true, true>(first, i, spacing, hide_set, true, &mut paste)?;
            }
            if i == end {
                break;
            }
            let boundary = if i == begin {
                flags
            } else {
                self.expanded_tokens_[i as usize].flags()
            };
            self.copy_argument::<true, true>(i, i + 1, boundary, hide_set, true, &mut paste)?;
            i += 1;
        }
        Ok(())
    }

    fn emit_shared(
        &mut self,
        begin: u32,
        end: u32,
        length: u32,
        flags: u8,
        hide_set: u32,
    ) -> Result<(), ExpansionFailure> {
        let first = self.expanded_tokens_[begin as usize];
        let mut shared = first;
        if end - begin != 1 || first.kind() != PPTokenKind::SharedExpansion {
            let start = self.shared_tokens_.len() as u32;
            shared = StablePPToken::shared_expansion(
                first.punctuator(),
                start,
                start + (end - begin),
                length,
                self.state_.binding_revision.get() as u32,
            );
            vector::insert_copy(
                &mut self.shared_tokens_,
                &self.expanded_tokens_[begin as usize..end as usize],
            )?;
        }
        shared.set_flags(flags & kLeadingSpace);
        shared.set_hide_set(hide_set);
        vector::push(&mut self.context_tokens_, shared)?;
        self.building_has_shared_ = true;
        Ok(())
    }

    fn append_shared(
        output: &mut Vec<StablePPToken<'a>>,
        root: &StablePPToken<'a>,
        shared_tokens: &[StablePPToken<'a>],
        shared_reads: &mut Vec<SharedRead>,
    ) -> Result<(), ExpansionFailure> {
        let spacing = kLeadingSpace | kStartOfLine;
        let reset = spacing | kReplacedArgument | kFollowsInContext | kFromArgument;
        shared_reads.clear();
        vector::push(
            shared_reads,
            SharedRead {
                cursor: root.begin(),
                end: root.end(),
                first_spacing: root.flags() & spacing,
                first: true,
            },
        )?;
        while let Some(frame) = shared_reads.last_mut() {
            if frame.cursor == frame.end {
                shared_reads.pop();
                continue;
            }
            let Some(&entry) = shared_tokens.get(frame.cursor as usize) else {
                shared_reads.pop();
                continue;
            };
            frame.cursor += 1;
            let leading = if frame.first {
                frame.first_spacing
            } else {
                entry.flags() & kLeadingSpace
            };
            frame.first = false;
            if entry.kind() == PPTokenKind::SharedExpansion {
                vector::push(
                    shared_reads,
                    SharedRead {
                        cursor: entry.begin(),
                        end: entry.end(),
                        first_spacing: leading,
                        first: true,
                    },
                )?;
                continue;
            }
            let mut token = entry;
            token.set_flags((token.flags() & !reset) | leading | kArgument | kReplacedArgument);
            token.set_hide_set(root.hide_set());
            token.set_origin(0);
            vector::push(output, token)?;
        }
        Ok(())
    }

    fn materialize_context(&mut self, index: usize) -> Result<(), ExpansionFailure> {
        let Some(&context) = self.contexts_.get(index) else {
            return Ok(());
        };
        self.materialized_tokens_.clear();
        for &token in self
            .context_tokens_
            .get(context.cursor as usize..context.end as usize)
            .unwrap_or(&[])
        {
            if token.kind() == PPTokenKind::SharedExpansion {
                Self::append_shared(
                    &mut self.materialized_tokens_,
                    &token,
                    &self.shared_tokens_,
                    &mut self.shared_reads_,
                )?;
            } else {
                vector::push(&mut self.materialized_tokens_, token)?;
            }
        }
        self.context_tokens_.truncate(context.cursor as usize);
        vector::insert_copy(&mut self.context_tokens_, &self.materialized_tokens_)?;
        if let Some(ctx) = self.contexts_.get_mut(index) {
            ctx.end = self.context_tokens_.len() as u32;
            ctx.has_shared = false;
        }
        Ok(())
    }

    #[inline(always)]
    fn emit(
        &mut self,
        token: &StablePPToken<'a>,
        paste: &mut bool,
    ) -> Result<(), ExpansionFailure> {
        if !*paste {
            return vector::push(&mut self.context_tokens_, *token)
                .map_err(ExpansionFailure::Allocation);
        }
        self.emit_pasted(token, paste)
    }

    #[inline(never)]
    fn emit_pasted(
        &mut self,
        token: &StablePPToken<'a>,
        paste: &mut bool,
    ) -> Result<(), ExpansionFailure> {
        *paste = false;
        let Some(&last_token) = self.context_tokens_.last() else {
            return Ok(());
        };
        let mut left = last_token;
        let mut right = *token;
        if self.paste_tokens(&mut left, &mut right)? {
            if let Some(last) = self.context_tokens_.last_mut() {
                *last = left;
            }
        } else {
            vector::push(&mut self.context_tokens_, right)?;
        }
        Ok(())
    }

    fn stringize<const HAS_PLACEMARKERS: bool>(
        &mut self,
        begin: u32,
        end: u32,
        operator_flags: u8,
        head: &StablePPToken<'a>,
    ) -> Result<StablePPToken<'a>, ExpansionFailure> {
        count!(self.state_.counters.stringizes, 1u64);
        crate::compat::cpp_try!(
            self.scratch_
                .assign(b"\"")
                .map_err(ExpansionFailure::String)
        );
        let tokens = if HAS_PLACEMARKERS {
            &self.context_tokens_
        } else {
            &self.argument_tokens_
        };
        for (offset, &token) in tokens
            .get(begin as usize..end as usize)
            .unwrap_or(&[])
            .iter()
            .enumerate()
        {
            if HAS_PLACEMARKERS && token.kind() == PPTokenKind::Placemarker {
                continue;
            }
            let after_first = if HAS_PLACEMARKERS {
                self.scratch_.len() > 1
            } else {
                offset != 0
            };
            if after_first && (token.flags() & kLeadingSpace) != 0 {
                crate::compat::cpp_try!(
                    self.scratch_
                        .push_back(b' ')
                        .map_err(ExpansionFailure::String)
                );
            }
            let spelling = token.spelling();
            if !IsTextLiteral(token.kind()) {
                crate::compat::cpp_try!(
                    self.scratch_
                        .append(spelling)
                        .map_err(ExpansionFailure::String)
                );
                continue;
            }
            for &c in spelling {
                if c == b'"' || c == b'\\' {
                    crate::compat::cpp_try!(
                        self.scratch_
                            .push_back(b'\\')
                            .map_err(ExpansionFailure::String)
                    );
                }
                crate::compat::cpp_try!(
                    self.scratch_.push_back(c).map_err(ExpansionFailure::String)
                );
            }
        }
        crate::compat::cpp_try!(
            self.scratch_
                .push_back(b'"')
                .map_err(ExpansionFailure::String)
        );
        let spelling = crate::compat::cpp_try!(
            self.arena_
                .copy_bytes_slice(self.scratch_.as_bytes())
                .map_err(ExpansionFailure::Allocation)
        );
        Ok(StablePPToken::new(
            PPTokenHead {
                kind: PPTokenKind::StringLiteral,
                flags: operator_flags & kLeadingSpace,
                punctuator: 0,
                spelling_flags: 0,
                begin: head.begin(),
                end: head.end(),
            },
            spelling,
            None,
            0,
            0,
        ))
    }

    fn paste_tokens(
        &mut self,
        left: &mut StablePPToken<'a>,
        right: &mut StablePPToken<'a>,
    ) -> Result<bool, ExpansionFailure> {
        let head = self.building_head_;
        if left.kind() == PPTokenKind::Placemarker || right.kind() == PPTokenKind::Placemarker {
            let mut result = if left.kind() == PPTokenKind::Placemarker {
                *right
            } else {
                *left
            };
            *result.flags_mut() |= left.flags() & kLeadingSpace;
            *result.flags_mut() &=
                !(kArgument | kReplacedArgument | kFollowsInContext | kFromArgument);
            if result.kind() != PPTokenKind::Placemarker {
                result.set_hide_set(crate::compat::cpp_try!(
                    self.hide_sets_
                        .merge(self.building_chain_, result.hide_set())
                        .map_err(ExpansionFailure::Allocation)
                ));
            }
            result.set_origin(self.building_serial_);
            *left = result;
            return Ok(true);
        }
        count!(self.state_.counters.pastes, 1u64);
        crate::compat::cpp_try!(
            self.scratch_
                .assign(left.spelling())
                .map_err(ExpansionFailure::String)
        );
        crate::compat::cpp_try!(
            self.scratch_
                .append(right.spelling())
                .map_err(ExpansionFailure::String)
        );
        // C++ ForTokenText takes string by value: preserve that copy boundary.
        let text = crate::compat::cpp_try!(
            SourceBuffer::ForTokenText(crate::compat::cpp_try!(
                ByteString::from_bytes(self.scratch_.as_bytes()).map_err(ExpansionFailure::String)
            ))
            .map_err(ExpansionFailure::Source)
        );
        let c_source =
            self.identifiers_.language() == super::super::source_language_h::SourceLanguage::C;
        let options = PPLexerOptions {
            header_names_on_request: true,
            token_text: true,
            binary_exponents: self.binary_exponents_,
            cxx_edition: self.cxx_edition_,
            c_source,
            unicode_literal_prefixes: self.unicode_literal_prefixes_,
            c_edition: self.c_edition_,
            digraphs: self.digraphs_,
            conditional_escapes: self.conditional_escapes_,
            gnu_escapes: c_source || self.binary_exponents_,
            keyword_macros: self.hosted_recursion_,
            dollar_identifiers: self.hosted_recursion_ && !self.assembler_,
            digit_separators: self.digit_separators_,
            ..PPLexerOptions::default()
        };
        let mut lexer = crate::compat::cpp_try!(
            PPLexer::new(&text, &options).map_err(ExpansionFailure::Source)
        );
        let mut result = EndToken();
        // SourceError is caught only around this original try scope. Other
        // SourceFailure variants preserve their type and propagate unchanged.
        let invalid = |right: &mut StablePPToken<'a>, message| {
            if !self.assembler_ {
                return Err(error!(head.begin(), message));
            }
            *right.flags_mut() &= !(kLeadingSpace | kStartOfLine);
            Ok(false)
        };
        let pasted = (|| -> Result<bool, ExpansionFailure> {
            let token =
                crate::compat::cpp_try!(lexer.next_lexed().map_err(ExpansionFailure::Source));
            if token.kind == PPTokenKind::WhitespaceSequence
                || token.kind == PPTokenKind::NewLine
                || token.end as usize != self.scratch_.len()
            {
                return invalid(
                    right,
                    c"token pasting does not form one preprocessing token",
                );
            }
            result.set_kind(token.kind);
            result.set_punctuator(token.punctuator);
            result.set_spelling_flags(token.spelling_flags);
            let bytes = token.bytes();
            if token.kind == PPTokenKind::Identifier {
                let identifier = crate::compat::cpp_try!(
                    self.identifiers_
                        .intern_borrowed(bytes)
                        .map_err(ExpansionFailure::Intern)
                );
                result.set_identifier(Some(identifier));
                result.set_spelling(identifier.spelling_bytes());
                if VariadicMacroName(identifier) {
                    return Err(error!(
                        head.begin(),
                        if std::ptr::eq(identifier, self.names_.va_args.as_ref()) {
                            c"__VA_ARGS__ formed by token pasting"
                        } else {
                            c"__VA_OPT__ formed by token pasting"
                        }
                    ));
                }
            } else {
                let spelling = crate::compat::cpp_try!(
                    self.arena_
                        .copy_bytes_slice(bytes)
                        .map_err(ExpansionFailure::Allocation)
                );
                result.set_spelling(spelling);
            }
            Ok(true)
        })();
        match pasted {
            // The handler takes the caught object out of its slot before
            // invalid raises the replacement; it is destroyed after that call.
            Err(error) => match error.into_kind() {
                ExpansionFailureKind::Source(source) => match source.into_kind() {
                    SourceFailureKind::Lexical(_caught) => {
                        return invalid(
                            right,
                            c"token pasting does not form a valid preprocessing token",
                        );
                    }
                    other => {
                        return Err(ExpansionFailure::Source(SourceFailure::throw(other)));
                    }
                },
                other => return Err(ExpansionFailure::throw(other)),
            },
            Ok(false) => return Ok(false),
            Ok(true) => {}
        }
        result.set_flags(
            (left.flags() & (kLeadingSpace | kStartOfLine))
                | (left.flags() & right.flags() & kQuietSystemMacro),
        );
        result.set_begin(head.begin());
        result.set_end(head.end());
        result.set_hide_set(self.building_chain_);
        result.set_origin(self.building_serial_);
        *left = result;
        Ok(true)
    }

    fn remove_placemarkers(&mut self, begin: u32) {
        let mut out = begin;
        while (out as usize) < self.context_tokens_.len()
            && self.context_tokens_[out as usize].kind() != PPTokenKind::Placemarker
        {
            out = out.wrapping_add(1);
        }
        if out as usize == self.context_tokens_.len() {
            return;
        }
        let mut space = self.context_tokens_[out as usize].flags() & kLeadingSpace;
        let mut i = out.wrapping_add(1);
        while (i as usize) < self.context_tokens_.len() {
            let token = self.context_tokens_[i as usize];
            if token.kind() == PPTokenKind::Placemarker {
                space |= token.flags() & kLeadingSpace;
            } else {
                self.context_tokens_[out as usize] = token;
                *self.context_tokens_[out as usize].flags_mut() |= space;
                out = out.wrapping_add(1);
                space = 0;
            }
            i = i.wrapping_add(1);
        }
        self.context_tokens_.truncate(out as usize);
    }

    fn replace_builtin(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
        m: &'a MacroDefinition,
    ) -> Result<(), ExpansionFailure> {
        let builtin = m.meta3.builtin;
        match builtin {
            BuiltinMacro::Line => {
                let line =
                    crate::compat::cpp_try!(self.environment_.presumed_line(self.current_.begin()));
                let mut buffer = [0u8; 32];
                let digits = format_u64(line, &mut buffer);
                let spelling = crate::compat::cpp_try!(
                    self.arena_
                        .copy_bytes_slice(digits)
                        .map_err(ExpansionFailure::Allocation)
                );
                self.set_number(spelling);
                return Ok(());
            }
            BuiltinMacro::Counter => {
                let value = self.state_.counter.get();
                self.state_.counter.set(value.wrapping_add(1));
                let mut buffer = [0u8; 32];
                let digits = format_u64(value, &mut buffer);
                let spelling = crate::compat::cpp_try!(
                    self.arena_
                        .copy_bytes_slice(digits)
                        .map_err(ExpansionFailure::Allocation)
                );
                self.set_number(spelling);
                return Ok(());
            }
            BuiltinMacro::File | BuiltinMacro::BaseFile => {
                let literal = if builtin == BuiltinMacro::File {
                    self.environment_
                        .presumed_file_literal(self.current_.begin())?
                } else {
                    self.environment_.base_file_literal()?
                };
                self.current_.set_kind(PPTokenKind::StringLiteral);
                self.current_.set_identifier(None);
                self.current_.set_spelling(literal);
                self.current_.set_hide_set(0);
                return Ok(());
            }
            BuiltinMacro::HasCppAttribute => {
                if self.controlling_expression_ {
                    self.replace_has_attribute(input, builtin)?;
                }
            }
            BuiltinMacro::HasAttribute => self.replace_has_attribute(input, builtin)?,
            BuiltinMacro::HasCAttribute => {
                if !self.controlling_expression_ {
                    return Err(error!(
                        self.current_.begin(),
                        c"__has_c_attribute is only allowed in a preprocessing condition"
                    ));
                }
                self.replace_has_attribute(input, builtin)?;
            }
            BuiltinMacro::HasInclude | BuiltinMacro::HasIncludeNext => {
                if self.controlling_expression_ {
                    crate::compat::cpp_try!(
                        self.replace_has_include(input, builtin == BuiltinMacro::HasIncludeNext)
                    );
                }
            }
            BuiltinMacro::HasEmbed => {
                if !self.controlling_expression_ {
                    return Err(error!(
                        self.current_.begin(),
                        c"__has_embed is only allowed in a preprocessing condition"
                    ));
                }
                self.replace_has_embed(input)?;
            }
            BuiltinMacro::HasBuiltin => {
                if self.controlling_expression_ {
                    crate::compat::cpp_try!(self.replace_has_builtin(input));
                }
            }
            BuiltinMacro::HasFeature
            | BuiltinMacro::HasExtension
            | BuiltinMacro::HasDeclspecAttribute
            | BuiltinMacro::HasConstexprBuiltin
            | BuiltinMacro::HasRmwBuiltin
            | BuiltinMacro::BuildingModule
            | BuiltinMacro::IsIdentifier => {
                if self.controlling_expression_ {
                    crate::compat::cpp_try!(self.replace_identifier_probe(input, builtin));
                }
            }
            BuiltinMacro::HasWarning if self.controlling_expression_ => {
                crate::compat::cpp_try!(self.replace_has_warning(input));
            }
            _ => {}
        }
        Ok(())
    }

    fn replace_defined(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
    ) -> Result<(), ExpansionFailure> {
        let defined = self.current_;
        let mut operand = EndToken();
        crate::compat::cpp_try!(self.read::<false, false>(input, Some(&mut operand)));
        let parenthesized = IsPunctuatorToken(&operand, TokenKind::OP_LPAREN);
        if parenthesized {
            crate::compat::cpp_try!(self.read::<false, false>(input, Some(&mut operand)));
        }
        let mut is_defined = false;
        if operand.kind() == PPTokenKind::Identifier {
            is_defined = operand.identifier().is_some_and(|id| !id.r#macro.is_null());
        } else if !IsIdentifierLikeOperator(&operand) {
            return Err(error!(defined.begin(), c"`defined` requires an identifier"));
        }
        if parenthesized {
            let mut close = EndToken();
            crate::compat::cpp_try!(self.read::<false, false>(input, Some(&mut close)));
            if !IsPunctuatorToken(&close, TokenKind::OP_RPAREN) {
                return Err(error!(defined.begin(), c"missing `)` after `defined`"));
            }
        }
        self.current_ = defined;
        self.set_number(if is_defined { c"1" } else { c"0" }.to_bytes());
        Ok(())
    }

    fn replace_has_attribute(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
        probe: BuiltinMacro,
    ) -> Result<(), ExpansionFailure> {
        let c = probe == BuiltinMacro::HasCAttribute;
        let gnu = probe == BuiltinMacro::HasAttribute;
        let operator_token = self.current_;
        let mut token = EndToken();
        self.read::<false, false>(input, Some(&mut token))?;
        if !IsPunctuatorToken(&token, TokenKind::OP_LPAREN) {
            return Err(error!(
                operator_token.begin(),
                if c {
                    c"expected `(` after __has_c_attribute"
                } else if gnu {
                    c"expected `(` after __has_attribute"
                } else {
                    c"expected `(` after __has_cpp_attribute"
                }
            ));
        }
        let next_operand = |this: &mut Self,
                            input: &mut dyn ExpansionInput<'a>,
                            token: &mut StablePPToken<'a>|
         -> Result<(), ExpansionFailure> {
            this.read::<false, false>(input, Some(token))?;
            if c {
                *token = this.expand_probe_token(input, *token)?;
            }
            Ok(())
        };
        next_operand(self, input, &mut token)?;
        if token.kind() != PPTokenKind::Identifier && !IsIdentifierLikeOperator(&token) {
            return Err(error!(
                operator_token.begin(),
                c"expected an attribute name"
            ));
        }
        let cleanup_supported = |this: &Self, name: &[u8]| {
            (this.identifiers_.language() == super::super::source_language_h::SourceLanguage::C)
                && matches!(name, b"cleanup" | b"__cleanup__")
        };
        let target_attribute = |this: &mut Self, name: &[u8], length| {
            this.environment_.has_target_attribute(name, length)
        };
        let spelling = token.spelling();
        let gnu_namespace = matches!(spelling, b"gnu" | b"__gnu__");
        let clang_namespace = spelling == b"clang";
        let mut answer = c"0";
        if c {
            if matches!(
                spelling,
                b"noreturn" | b"__noreturn__" | b"_Noreturn" | b"___Noreturn__"
            ) {
                answer = c"202311L";
            }
        } else if IsReportedAttribute(spelling, token.len(), gnu)
            || (gnu
                && (cleanup_supported(self, spelling)
                    || target_attribute(self, spelling, token.len())?))
        {
            let no_unique = matches!(spelling, b"no_unique_address" | b"__no_unique_address__");
            answer = if gnu {
                c"1"
            } else if no_unique {
                c"201803"
            } else {
                c"200809"
            };
        }
        next_operand(self, input, &mut token)?;
        if IsPunctuatorToken(&token, TokenKind::OP_COLON2) {
            next_operand(self, input, &mut token)?;
            if token.kind() != PPTokenKind::Identifier && !IsIdentifierLikeOperator(&token) {
                return Err(error!(
                    operator_token.begin(),
                    c"expected an attribute name"
                ));
            }
            let spelling = token.spelling();
            let reported = !gnu
                && ((gnu_namespace
                    && (IsReportedAttribute(spelling, token.len(), true)
                        || cleanup_supported(self, spelling)))
                    || ((gnu_namespace || clang_namespace)
                        && target_attribute(self, spelling, token.len())?));
            answer = if reported { c"1" } else { c"0" };
            next_operand(self, input, &mut token)?;
        }
        if !IsPunctuatorToken(&token, TokenKind::OP_RPAREN) {
            return Err(error!(
                operator_token.begin(),
                c"expected `)` after the attribute name"
            ));
        }
        self.current_ = operator_token;
        self.set_number(answer.to_bytes());
        Ok(())
    }

    fn replace_has_include(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
        next: bool,
    ) -> Result<(), ExpansionFailure> {
        let operator_token = self.current_;
        let mut token = EndToken();
        crate::compat::cpp_try!(self.read::<false, false>(input, Some(&mut token)));
        if !IsPunctuatorToken(&token, TokenKind::OP_LPAREN) {
            return Err(error!(
                operator_token.begin(),
                c"expected `(` after __has_include"
            ));
        }
        let c_source =
            self.identifiers_.language() == super::super::source_language_h::SourceLanguage::C;
        if c_source {
            self.read::<true, false>(input, Some(&mut token))?;
        } else {
            self.read::<false, false>(input, Some(&mut token))?;
        }
        let expand = if c_source {
            token.kind() != PPTokenKind::HeaderName
        } else {
            token.kind() != PPTokenKind::StringLiteral
                && !IsPunctuatorToken(&token, TokenKind::OP_LT)
        };
        if expand {
            token = crate::compat::cpp_try!(self.expand_probe_token(input, token));
        }
        let mut name = ByteString::new();
        let mut angle = false;
        let mut parts = TextLiteralParts {
            prefix: EncodingPrefix::None,
            raw: false,
            quote: 0,
            body_begin: 0,
            body_end: 0,
            suffix_begin: 0,
        };
        let spelling = token.spelling();
        if token.kind() == PPTokenKind::HeaderName {
            name.assign(&spelling[1..spelling.len() - 1])
                .map_err(ExpansionFailure::String)?;
            angle = spelling[0] == b'<';
        } else if token.kind() == PPTokenKind::StringLiteral
            && SplitTextLiteral(spelling, token.len(), &mut parts)
            && parts.prefix == EncodingPrefix::None
            && !parts.raw
        {
            crate::compat::cpp_try!(
                name.assign(&spelling[parts.body_begin as usize..parts.body_end as usize])
                    .map_err(ExpansionFailure::String)
            );
        } else if IsPunctuatorToken(&token, TokenKind::OP_LT) {
            angle = true;
            let mut first = true;
            crate::compat::cpp_try!(self.read::<false, false>(input, Some(&mut token)));
            loop {
                if expand {
                    token = crate::compat::cpp_try!(self.expand_probe_token(input, token));
                }
                if IsPunctuatorToken(&token, TokenKind::OP_GT) {
                    break;
                }
                if token.kind() == PPTokenKind::EndOfFile || token.kind() == PPTokenKind::NewLine {
                    return Err(error!(
                        operator_token.begin(),
                        c"missing `>` in __has_include"
                    ));
                }
                if (c_source || !first) && (token.flags() & kLeadingSpace) != 0 {
                    crate::compat::cpp_try!(name.push_back(b' ').map_err(ExpansionFailure::String));
                }
                crate::compat::cpp_try!(
                    name.append(token.spelling())
                        .map_err(ExpansionFailure::String)
                );
                crate::compat::cpp_try!(self.read::<false, false>(input, Some(&mut token)));
                first = false;
            }
            if c_source && name.as_bytes().contains(&b'>') {
                return Err(error!(
                    operator_token.begin(),
                    c"invalid angle header name in __has_include"
                ));
            }
        } else {
            return Err(error!(
                operator_token.begin(),
                c"expected a header name after __has_include"
            ));
        }
        if c_source && name.is_empty() {
            return Err(error!(
                operator_token.begin(),
                c"empty header name in __has_include"
            ));
        }
        self.read::<false, false>(input, Some(&mut token))?;
        if c_source || expand {
            token = self.expand_probe_token(input, token)?;
        }
        if !IsPunctuatorToken(&token, TokenKind::OP_RPAREN) {
            return Err(error!(
                operator_token.begin(),
                c"expected `)` after the header name"
            ));
        }
        let found = crate::compat::cpp_try!(self.environment_.can_include(&name, angle, next));
        self.current_ = operator_token;
        self.set_number(if found { c"1" } else { c"0" }.to_bytes());
        Ok(())
    }

    fn replace_has_embed(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
    ) -> Result<(), ExpansionFailure> {
        let query = self.current_;
        let mut token = EndToken();
        self.read::<false, false>(input, Some(&mut token))?;
        if !IsPunctuatorToken(&token, TokenKind::OP_LPAREN) {
            return Err(error!(query.begin(), c"expected `(` after __has_embed"));
        }
        let previous = self.set_embed_operand(true);
        self.read::<true, false>(input, Some(&mut token))?;
        let mut operand = Vec::new();
        let mut depth = 0usize;
        let mut angle_name = false;
        loop {
            token = self.expand_probe_token(input, token)?;
            if token.kind() == PPTokenKind::EndOfFile || token.kind() == PPTokenKind::NewLine {
                return Err(error!(
                    query.begin(),
                    c"expected `)` after the __has_embed operand"
                ));
            }
            if angle_name {
                angle_name = !IsPunctuatorToken(&token, TokenKind::OP_GT);
            } else if operand.is_empty() && IsPunctuatorToken(&token, TokenKind::OP_LT) {
                angle_name = true;
            } else if IsPunctuatorToken(&token, TokenKind::OP_RPAREN) {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            } else if IsPunctuatorToken(&token, TokenKind::OP_LPAREN) {
                depth += 1;
            }
            vector::push(&mut operand, token)?;
            self.read::<false, false>(input, Some(&mut token))?;
        }
        self.set_embed_operand(previous);
        let answer = self
            .environment_
            .has_embed(StableEmbedTokens::from_records(&operand), query.begin())?;
        self.current_ = query;
        let spelling = if answer == 2 {
            c"2"
        } else if answer == 1 {
            c"1"
        } else {
            c"0"
        };
        self.set_number(spelling.to_bytes());
        Ok(())
    }

    fn expand_probe_token(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
        mut token: StablePPToken<'a>,
    ) -> Result<StablePPToken<'a>, ExpansionFailure> {
        let depth = self.invocations_.len();
        loop {
            self.current_ = token;
            if self.current_.kind() == PPTokenKind::Identifier
                && crate::compat::cpp_try!(self.start_expansion(input))
            {
                // Continue rescanning the expansion it opened.
            } else if self.invocations_.len() == depth {
                return Ok(self.current_);
            } else {
                crate::compat::cpp_try!(
                    vector::push(&mut self.expanded_tokens_, self.current_)
                        .map_err(ExpansionFailure::Allocation)
                );
            }
            while !crate::compat::cpp_try!(self.read::<false, false>(input, Some(&mut token))) {
                if self.invocations_.len() == depth {
                    return Ok(token);
                }
                crate::compat::cpp_try!(self.finish_argument());
            }
        }
    }

    fn replace_has_builtin(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
    ) -> Result<(), ExpansionFailure> {
        let operator_token = self.current_;
        let operand = crate::compat::cpp_try!(self.read_probe_operand(input, &operator_token));
        if operand.kind() != PPTokenKind::Identifier && !IsIdentifierLikeOperator(&operand) {
            return Err(error!(
                operator_token.begin(),
                c"expected an identifier after __has_builtin"
            ));
        }
        let provided = if operand.kind() == PPTokenKind::Identifier {
            crate::compat::cpp_try!(self.environment_.builtin_version(
                operand.spelling(),
                operand.len(),
                operator_token.begin(),
            ))
        } else {
            0
        };
        self.current_ = operator_token;
        self.set_number(
            if provided == 201802 {
                c"201802"
            } else if provided != 0 {
                c"1"
            } else {
                c"0"
            }
            .to_bytes(),
        );
        Ok(())
    }

    fn replace_identifier_probe(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
        probe: BuiltinMacro,
    ) -> Result<(), ExpansionFailure> {
        let operator_token = self.current_;
        let operand = crate::compat::cpp_try!(self.read_probe_operand(input, &operator_token));
        let mut answer = false;
        if probe == BuiltinMacro::IsIdentifier {
            let mut trait_ = GnuTrait(0);
            let spelling = operand.spelling();
            answer = operand.kind() == PPTokenKind::Identifier
                && operand.identifier().is_some_and(|id| id.keyword() == 0)
                && !IsGnuKeyword(spelling, operand.len())
                && !FindGnuTrait(spelling, operand.len(), &mut trait_);
        } else {
            if operand.kind() != PPTokenKind::Identifier && !IsIdentifierLikeOperator(&operand) {
                return Err(error!(
                    operator_token.begin(),
                    c"expected an identifier operand"
                ));
            }
            if probe == BuiltinMacro::HasFeature || probe == BuiltinMacro::HasExtension {
                answer = crate::compat::cpp_try!(self.environment_.has_feature(
                    operand.spelling(),
                    operand.len(),
                    probe == BuiltinMacro::HasExtension,
                ));
            }
        }
        self.current_ = operator_token;
        self.set_number(if answer { c"1" } else { c"0" }.to_bytes());
        Ok(())
    }

    fn replace_has_warning(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
    ) -> Result<(), ExpansionFailure> {
        let operator_token = self.current_;
        let operand = crate::compat::cpp_try!(self.read_probe_operand(input, &operator_token));
        if operand.kind() != PPTokenKind::StringLiteral {
            return Err(error!(
                operator_token.begin(),
                c"expected a string literal after __has_warning"
            ));
        }
        self.current_ = operator_token;
        self.set_number(c"0".to_bytes());
        Ok(())
    }

    fn read_probe_operand(
        &mut self,
        input: &mut dyn ExpansionInput<'a>,
        probe: &StablePPToken<'a>,
    ) -> Result<StablePPToken<'a>, ExpansionFailure> {
        let mut token = EndToken();
        crate::compat::cpp_try!(self.read::<false, false>(input, Some(&mut token)));
        if !IsPunctuatorToken(&token, TokenKind::OP_LPAREN) {
            return Err(error!(probe.begin(), c"expected `(` after the probe"));
        }
        let mut operand = EndToken();
        crate::compat::cpp_try!(self.read::<false, false>(input, Some(&mut operand)));
        if operand.kind() == PPTokenKind::EndOfFile || operand.kind() == PPTokenKind::NewLine {
            return Err(error!(probe.begin(), c"expected an operand of the probe"));
        }
        crate::compat::cpp_try!(self.read::<false, false>(input, Some(&mut token)));
        if !IsPunctuatorToken(&token, TokenKind::OP_RPAREN) {
            return Err(error!(
                probe.begin(),
                c"expected `)` after the probe's operand"
            ));
        }
        Ok(operand)
    }

    fn set_number(&mut self, spelling: &'a [u8]) {
        self.current_.set_kind(PPTokenKind::PPNumber);
        self.current_.set_identifier(None);
        self.current_.set_punctuator(kNoPunctuator);
        self.current_.set_spelling(spelling);
        self.current_.set_hide_set(0);
        *self.current_.flags_mut() &= kLeadingSpace | kStartOfLine;
    }
}

// The source non-inline default virtual body retains its implementation mapping.
pub fn ExpansionEnvironment_builtin_version(spelling: &[u8], length: u32, _location: u32) -> u32 {
    ProvidedBuiltinVersion(spelling, length, false, false, false, false)
}
