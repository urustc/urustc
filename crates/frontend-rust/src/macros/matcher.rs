//! Rule matching: rustc's `macro_parser` over a deduplicated frontier.
//!
//! A rule's flat locations are run as an NFA over the invocation tokens.
//! Each step first closes the frontier over the epsilon locations
//! (repetition entry, exit and loop), deduplicating states by location;
//! a state keeps how many matcher positions reach it, saturating at two,
//! which is all rustc's decisions observe: one token-matching or
//! fragment-waiting position proceeds, two fragment positions or a
//! fragment beside a token are a local ambiguity, two finished positions
//! are an ambiguous match. A step therefore costs at most two visits per
//! location, whatever the nesting. Every state points into a shared trace
//! of repetition entries and fragment bindings, so the winning position's
//! bindings are rebuilt once, from its trace, as flat repetition
//! instances.
//!
//! Fragments are demanded only when exactly one position waits for one.
//! Captures are memoized per invocation by fragment kind and position, so
//! failed rules share them; a grammar fragment's parse error is fatal, as
//! is an ambiguity.

use super::input::Input;
use super::{Capture, Frag, Loc, Macros, Op, Pos, Spelling, msg};
use crate::diagnostics::SourceError;
use crate::lexer::{Keyword, Lexer, Punct, Span, TokenKind};
use crate::syntax::{self, FragmentRoot, Tok, can_begin_expr, classify};

const NONE: u32 = u32::MAX;

/// The matcher work of one invocation (frontier state visits plus tokens
/// consumed by fragment parses): this base plus a share per token.
const WORK_BASE: u64 = 1_000_000;
const WORK_PER_TOKEN: u64 = 128;

#[derive(Clone, Copy)]
enum Event {
    /// A repetition location was visited: its variables start a new
    /// (possibly empty) sequence.
    Seq { loc: u32 },
    /// A variable bound a capture (invocation-local ID).
    Bind { var: u32, capture: u32 },
}

#[derive(Clone, Copy)]
struct TraceNode {
    prev: u32,
    event: Event,
}

/// A frontier state: a location, the positions reaching it (at most 2)
/// and its trace.
#[derive(Clone, Copy)]
struct State {
    loc: u32,
    count: u8,
    trace: u32,
}

/// One matched binding instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Binding {
    /// A repetition's instances: `bindings[first..first + len]`.
    Seq { first: u32, len: u32 },
    /// A capture (invocation-local ID).
    Single(u32),
}

enum Outcome {
    Matched(u32),
    Failed,
}

#[derive(Default)]
pub(super) struct Matcher {
    /// States of the current step, deduplicated through `slot`.
    states: Vec<State>,
    /// Pending propagation: a state index and the count to propagate.
    work: Vec<(u32, u8)>,
    slot: Vec<(u32, u32)>,
    stamp: u32,
    /// States for the next token, deduplicated through `next_slot`.
    next: Vec<State>,
    next_slot: Vec<(u32, u32)>,
    next_stamp: u32,
    trace: Vec<TraceNode>,
    /// Per token index: the first memoized capture there (local ID + 1).
    memo_head: Vec<u32>,
    /// Per local capture: the next capture at the same index (+ 1).
    memo_next: Vec<u32>,
    /// The winning rule's bindings; variable `v`'s root is `bindings[v]`.
    pub bindings: Vec<Binding>,
    events: Vec<Event>,
    tree_parent: Vec<u32>,
    tree_index: Vec<u32>,
    tree_count: Vec<u32>,
    tree_capture: Vec<u32>,
    tree_block: Vec<u32>,
    /// Per rule variable: its root instance; per instance: the variable it
    /// is the root of.
    roots: Vec<u32>,
    root_of: Vec<u32>,
    spine: Vec<u32>,
    spine_base: Vec<u32>,
    work_done: u64,
    budget: u64,
    pub parser_calls: u32,
    /// The first capture of the invocation in [`Macros::captures`].
    captures_start: u32,
}

impl Matcher {
    /// Tries the rules of definition `def` in order against `input`.
    /// Returns the matching rule index; its bindings are left in
    /// [`Matcher::bindings`].
    pub fn match_rules(
        &mut self,
        macros: &mut Macros,
        input: &Input,
        def: u32,
        at: u32,
    ) -> Result<(u32, u32), SourceError> {
        self.captures_start = macros.captures.len() as u32;
        self.memo_head.clear();
        self.memo_head.resize(input.toks.len() + 1, 0);
        self.memo_next.clear();
        self.parser_calls = 0;
        self.work_done = 0;
        self.budget = WORK_BASE + WORK_PER_TOKEN * input.toks.len() as u64;
        let rules = macros.defs[def as usize].rules;
        for (index, rule) in (rules.0..rules.1).enumerate() {
            let rule = macros.rules[rule as usize].clone();
            match self.run(macros, input, rule.matcher, rule.vars.0, at)? {
                Outcome::Matched(trace) => {
                    self.rebuild(macros, rule.matcher.0, rule.vars, trace);
                    return Ok((index as u32, self.parser_calls));
                }
                Outcome::Failed => {}
            }
        }
        Err(SourceError::new(input.first_offset, msg::NO_RULE))
    }

    /// Runs one rule's locations `matcher` over the input.
    fn run(
        &mut self,
        macros: &mut Macros,
        input: &Input,
        matcher: (u32, u32),
        vars_base: u32,
        at: u32,
    ) -> Result<Outcome, SourceError> {
        let len = (matcher.1 - matcher.0) as usize;
        if self.slot.len() < len {
            self.slot.resize(len, (0, 0));
            self.next_slot.resize(len, (0, 0));
        }
        self.trace.clear();
        self.next.clear();
        self.next_stamp += 1;
        let mut pos = Pos {
            index: 0,
            offset: 0,
        };
        let mut tok = token_at(input, 0);
        // The initial position, then the positions each step leaves.
        self.begin_step();
        self.add(0, 1, NONE);
        loop {
            let at_eof = tok.is_eof();
            let mut eof = (0u8, NONE);
            let mut bb = (0u8, NONE, NONE);
            while let Some((state, delta)) = self.work.pop() {
                self.spend(at)?;
                let State { loc, trace, .. } = self.states[state as usize];
                match macros.locs[(matcher.0 + loc) as usize] {
                    Loc::Token(t) => {
                        if !at_eof && token_eq(macros, t.kind, t.span, &tok) {
                            self.add_next(loc + 1, delta, trace);
                        }
                    }
                    Loc::Crate => {}
                    Loc::Doc => self.add(loc + 1, delta, trace),
                    Loc::Seq { op, after, .. } => {
                        let trace = self.event(trace, Event::Seq { loc });
                        if op != Op::OneOrMore {
                            self.add(after, delta, trace);
                        }
                        self.add(loc + 1, delta, trace);
                    }
                    Loc::EndNoSep { op, first } => {
                        self.add(loc + 1, delta, trace);
                        if op != Op::ZeroOrOne {
                            self.add(first, delta, trace);
                        }
                    }
                    Loc::Sep(sep) => {
                        self.add(loc + 2, delta, trace);
                        if !at_eof && token_eq(macros, sep.kind, sep.span, &tok) {
                            self.add_next(loc + 1, delta, trace);
                        }
                    }
                    Loc::AfterSep { first } => self.add(first, delta, trace),
                    Loc::Var(var) => {
                        let frag = macros.vars[(vars_base + var) as usize].frag;
                        if !at_eof && may_begin(macros, frag, &tok) {
                            if bb.0 == 0 {
                                bb.1 = loc;
                                bb.2 = trace;
                            }
                            bb.0 = (bb.0 + delta).min(2);
                        }
                    }
                    Loc::Eof => {
                        if at_eof {
                            if eof.0 == 0 {
                                eof.1 = trace;
                            }
                            eof.0 = (eof.0 + delta).min(2);
                        }
                    }
                }
            }
            if at_eof {
                return match eof.0 {
                    0 => Ok(Outcome::Failed),
                    1 => Ok(Outcome::Matched(eof.1)),
                    _ => Err(SourceError::new(
                        input.origin(tok.span.lo, macros.src_len),
                        msg::AMBIGUITY,
                    )),
                };
            }
            let next: u8 = self
                .next
                .iter()
                .fold(0u8, |sum, state| (sum + state.count).min(2));
            match (next, bb.0) {
                (0, 0) => return Ok(Outcome::Failed),
                (_, 0) => {
                    pos = Pos {
                        index: pos.index + 1,
                        offset: 0,
                    };
                    tok = token_at(input, pos.index);
                    self.begin_step();
                    let mut next = std::mem::take(&mut self.next);
                    for state in next.drain(..) {
                        self.add(state.loc, state.count, state.trace);
                    }
                    self.next = next;
                    self.next_stamp += 1;
                }
                (0, 1) => {
                    let (loc, trace) = (bb.1, bb.2);
                    let Loc::Var(var) = macros.locs[(matcher.0 + loc) as usize] else {
                        unreachable!("a fragment position waits at a variable");
                    };
                    let frag = macros.vars[(vars_base + var) as usize].frag;
                    let capture = self.demand(macros, input, frag, pos, tok, at)?;
                    pos = macros.captures[(self.captures_start + capture) as usize].end;
                    tok = token_at_pos(&macros.text, input, pos);
                    let trace = self.event(trace, Event::Bind { var, capture });
                    self.begin_step();
                    self.add(loc + 1, 1, trace);
                }
                _ => {
                    return Err(SourceError::new(
                        input.origin(tok.span.lo, macros.src_len),
                        msg::AMBIGUITY,
                    ));
                }
            }
        }
    }

    fn spend(&mut self, at: u32) -> Result<(), SourceError> {
        self.work_done += 1;
        if self.work_done > self.budget {
            return Err(SourceError::new(at, msg::MATCH_BUDGET));
        }
        Ok(())
    }

    fn begin_step(&mut self) {
        self.states.clear();
        self.work.clear();
        self.stamp += 1;
    }

    /// Adds `count` positions at `loc` to the current step.
    fn add(&mut self, loc: u32, count: u8, trace: u32) {
        let slot = &mut self.slot[loc as usize];
        if slot.0 == self.stamp {
            let state = &mut self.states[slot.1 as usize];
            let merged = (state.count + count).min(2);
            let delta = merged - state.count;
            if delta > 0 {
                state.count = merged;
                self.work.push((slot.1, delta));
            }
            return;
        }
        *slot = (self.stamp, self.states.len() as u32);
        self.work.push((self.states.len() as u32, count));
        self.states.push(State { loc, count, trace });
    }

    /// Adds `count` positions at `loc` after the current token.
    fn add_next(&mut self, loc: u32, count: u8, trace: u32) {
        let slot = &mut self.next_slot[loc as usize];
        if slot.0 == self.next_stamp {
            let state = &mut self.next[slot.1 as usize];
            state.count = (state.count + count).min(2);
            return;
        }
        *slot = (self.next_stamp, self.next.len() as u32);
        self.next.push(State { loc, count, trace });
    }

    fn event(&mut self, prev: u32, event: Event) -> u32 {
        self.trace.push(TraceNode { prev, event });
        (self.trace.len() - 1) as u32
    }

    /// The capture of `frag` at `pos` (whose token is `tok`), parsed on
    /// first demand; the tokens a parse consumes count against the budget
    /// of the invocation at `at`.
    fn demand(
        &mut self,
        macros: &mut Macros,
        input: &Input,
        frag: Frag,
        pos: Pos,
        tok: Tok,
        at: u32,
    ) -> Result<u32, SourceError> {
        let mut link = self.memo_head[pos.index as usize];
        while link != 0 {
            let id = link - 1;
            let capture = &macros.captures[(self.captures_start + id) as usize];
            if capture.frag == frag && capture.start == pos {
                return Ok(id);
            }
            link = self.memo_next[id as usize];
        }
        let index = pos.index as usize;
        if tok.kind == Some(TokenKind::Opaque)
            && pos.offset == 0
            && let Some(grammar) = frag.grammar()
            && let Some(found) = opaque_at(macros, tok.span.lo)
            && (forwards(grammar, found.fragment) || literal_expr(macros, grammar, &found))
            && ends_fragment(grammar, input.toks.get(index + 1))
        {
            // A forwarded opaque fragment binds without another parse.
            let original = macros.captures[found.capture as usize];
            let id = macros.captures.len() as u32 - self.captures_start;
            macros.captures.push(Capture {
                frag,
                start: pos,
                end: Pos {
                    index: pos.index + 1,
                    offset: 0,
                },
                spelling: Spelling::Source(tok.span.lo, tok.span.hi),
                nodes: original.nodes,
                root: original.root,
                base: original.base,
                forwarded: true,
            });
            self.memo_next.push(self.memo_head[index]);
            self.memo_head[index] = id + 1;
            return Ok(id);
        }
        let (end, rest, nodes, root) = match frag.grammar() {
            None => {
                let end = match frag {
                    Frag::Tt if pos.offset == 0 => input.close[index] as usize + 1,
                    _ => index + 1,
                };
                (end, token_at(input, end as u32), 0, FragmentRoot::None)
            }
            Some(grammar) => {
                self.parser_calls += 1;
                let parsed = syntax::parse_fragment(
                    &macros.text,
                    &input.toks,
                    index,
                    tok,
                    input.eof,
                    grammar,
                    &mut macros.fragments,
                    &macros.opaques,
                    &macros.meta_toks,
                    input.edition,
                )
                .map_err(|error| {
                    let error = SourceError::from(error);
                    SourceError::new(input.origin(error.offset, macros.src_len), error.message)
                })?;
                // A parse is work too: rules that parse at different
                // positions are bounded by the same budget as the frontier.
                self.work_done += (parsed.end - index) as u64;
                if self.work_done > self.budget {
                    return Err(SourceError::new(at, msg::MATCH_BUDGET));
                }
                (parsed.end, parsed.rest, parsed.nodes, parsed.root)
            }
        };
        let end_pos = Pos {
            index: end as u32,
            offset: match input.toks.get(end) {
                Some(full) if !rest.is_eof() => rest.span.lo - full.span.lo,
                _ => 0,
            },
        };
        debug_assert_eq!(token_at_pos(&macros.text, input, pos), tok);
        debug_assert!(end_pos.offset == 0 || token_at_pos(&macros.text, input, end_pos) == rest);
        let mut pieces = Vec::new();
        let spelling = self.spelling(macros, input, pos, tok, end_pos, rest, &mut pieces);
        // A re-spelled capture's syntax moves to its image, piece by
        // piece, so it installs by one delta like a source spelling.
        let root = match root {
            FragmentRoot::Node(last) if !pieces.is_empty() && nodes > 0 => {
                pieces.sort_unstable_by_key(|&(lo, _, _)| lo);
                let first = last.index() + 1 - nodes;
                FragmentRoot::Node(macros.fragments.respell(first, last.index(), &pieces))
            }
            root => root,
        };
        let id = macros.captures.len() as u32 - self.captures_start;
        macros.captures.push(Capture {
            frag,
            start: pos,
            end: end_pos,
            spelling,
            nodes,
            root,
            base: tok.span.lo,
            forwarded: false,
        });
        self.memo_next.push(self.memo_head[index]);
        self.memo_head[index] = id + 1;
        Ok(id)
    }

    /// A capture's spelling: its source text, or an image of its tokens
    /// separated by spaces when it holds generated documentation tokens.
    /// An image lists each token's `(lo, hi, image position)` in
    /// `pieces`, its image positions counted from the first token's
    /// start.
    #[allow(clippy::too_many_arguments)]
    fn spelling(
        &self,
        macros: &mut Macros,
        input: &Input,
        start: Pos,
        first: Tok,
        end: Pos,
        rest: Tok,
        pieces: &mut Vec<(u32, u32, u32)>,
    ) -> Spelling {
        let split_end = end.offset > 0;
        let last = if split_end { end.index + 1 } else { end.index };
        if !input.has_docs(start.index, last) {
            let lo = first.span.lo;
            let hi = if split_end {
                rest.span.lo
            } else if end.index > start.index {
                input.toks[end.index as usize - 1].span.hi
            } else {
                lo
            };
            return Spelling::Source(lo, hi);
        }
        let lo = macros.images.len() as u32;
        let base = first.span.lo;
        let mut part = |macros: &mut Macros, span: Span| {
            if macros.images.len() as u32 > lo {
                macros.images.push(' ');
            }
            pieces.push((span.lo, span.hi, base + macros.images.len() as u32 - lo));
            let Macros {
                text,
                images,
                image_spans,
                ..
            } = macros;
            image_spans.push((images.len() as u32, span));
            images.push_str(&text[span.range()]);
        };
        if end.index > start.index {
            part(macros, first.span);
            for tok in &input.toks[start.index as usize + 1..end.index as usize] {
                part(macros, tok.span);
            }
        }
        if split_end {
            let full = input.toks[end.index as usize].span;
            let lo = if end.index == start.index {
                first.span.lo
            } else {
                full.lo
            };
            part(
                macros,
                Span {
                    lo,
                    hi: rest.span.lo,
                },
            );
        }
        Spelling::Image(lo, macros.images.len() as u32)
    }

    /// Rebuilds the bindings of the trace ending at `trace` for the rule
    /// whose locations start at `locs` and whose variables are `vars`.
    fn rebuild(&mut self, macros: &Macros, locs: u32, vars: (u32, u32), trace: u32) {
        self.events.clear();
        let mut at = trace;
        while at != NONE {
            let node = self.trace[at as usize];
            self.events.push(node.event);
            at = node.prev;
        }
        self.events.reverse();
        let var_count = (vars.1 - vars.0) as usize;
        let rule_vars = &macros.vars[vars.0 as usize..vars.1 as usize];
        // The current spine (last sequence at each depth) of every
        // variable, in one flat array.
        self.spine_base.clear();
        let mut total = 0u32;
        for var in rule_vars {
            self.spine_base.push(total);
            total += var.depth + 1;
        }
        self.spine.clear();
        self.spine.resize(total as usize, NONE);
        // The scratch tree in creation order: roots are recorded per
        // variable, children by parent and sibling index.
        self.tree_parent.clear();
        self.tree_index.clear();
        self.tree_count.clear();
        self.tree_capture.clear();
        let mut roots = std::mem::take(&mut self.roots);
        roots.clear();
        roots.resize(var_count, NONE);
        for e in 0..self.events.len() {
            match self.events[e] {
                Event::Seq { loc } => {
                    let Loc::Seq { vars, depth, .. } = macros.locs[(locs + loc) as usize] else {
                        unreachable!("a repetition event names a repetition");
                    };
                    for var in vars.0..vars.1 {
                        let node = self.new_node(var, depth, NONE, &mut roots);
                        self.spine[(self.spine_base[var as usize] + depth) as usize] = node;
                    }
                }
                Event::Bind { var, capture } => {
                    let depth = rule_vars[var as usize].depth;
                    self.new_node(var, depth, capture, &mut roots);
                }
            }
        }
        // Lay the instances out so that each sequence's are contiguous:
        // the roots first, then each sequence's block in creation order.
        let count = self.tree_parent.len();
        self.tree_block.clear();
        self.tree_block.resize(count, 0);
        self.bindings.clear();
        self.bindings
            .resize(var_count, Binding::Seq { first: 0, len: 0 });
        self.root_of.clear();
        self.root_of.resize(count, NONE);
        for (var, &root) in roots.iter().enumerate() {
            if root != NONE {
                self.root_of[root as usize] = var as u32;
            }
        }
        self.roots = roots;
        for node in 0..count {
            let parent = self.tree_parent[node];
            let index = if parent == NONE {
                self.root_of[node]
            } else {
                self.tree_block[parent as usize] + self.tree_index[node]
            };
            let binding = if self.tree_capture[node] == NONE {
                let first = self.bindings.len() as u32;
                let len = self.tree_count[node];
                self.tree_block[node] = first;
                self.bindings
                    .resize(self.bindings.len() + len as usize, Binding::Single(0));
                Binding::Seq { first, len }
            } else {
                Binding::Single(self.tree_capture[node])
            };
            if index != NONE {
                self.bindings[index as usize] = binding;
            }
        }
    }

    /// Records a new instance of `var` at `depth`: a sequence when
    /// `capture` is `NONE`, else a capture.
    fn new_node(&mut self, var: u32, depth: u32, capture: u32, roots: &mut [u32]) -> u32 {
        let node = self.tree_parent.len() as u32;
        let parent = if depth == 0 {
            roots[var as usize] = node;
            NONE
        } else {
            self.spine[(self.spine_base[var as usize] + depth - 1) as usize]
        };
        self.tree_parent.push(parent);
        let index = if parent == NONE {
            0
        } else {
            let count = &mut self.tree_count[parent as usize];
            *count += 1;
            *count - 1
        };
        self.tree_index.push(index);
        self.tree_count.push(0);
        self.tree_capture.push(capture);
        node
    }

    /// The instance of rule-local variable `var` at the repetition
    /// indices `repeats`, stopping at an outer scalar.
    /// `${count($var, depth_user)}` at `repeats` (rustc's
    /// `count_repetitions`): the matches of the variable's subtree at
    /// the current iterations, counted `depth_user` levels down.
    pub fn count(
        &self,
        var: u32,
        repeats: &[(u32, u32)],
        depth_user: u32,
    ) -> Result<u32, &'static str> {
        let mut depth = 0u32;
        let mut binding = self.bindings[var as usize];
        while let Binding::Seq { first, len } = binding {
            depth += 1;
            if len == 0 {
                break;
            }
            binding = self.bindings[first as usize];
        }
        let depth_max = depth
            .checked_sub(1)
            .and_then(|depth| depth.checked_sub(repeats.len() as u32))
            .unwrap_or(0);
        if depth_user > depth_max {
            return Err(super::msg::DEPTH);
        }
        let mut matched = self.bindings[var as usize];
        for &(index, _) in repeats {
            if let Binding::Seq { first, .. } = matched {
                matched = self.bindings[(first + index) as usize];
            }
        }
        if let Binding::Single(_) = matched {
            return Err(super::msg::COUNT_PLACE);
        }
        // An explicit stack over the subtree.
        let mut total = 0u32;
        let mut stack = vec![(matched, depth_user)];
        while let Some((binding, depth)) = stack.pop() {
            match binding {
                Binding::Single(_) => total += 1,
                Binding::Seq { len, .. } if depth == depth_max => total += len,
                Binding::Seq { first, len } => {
                    stack.extend(
                        (first..first + len).map(|at| (self.bindings[at as usize], depth + 1)),
                    );
                }
            }
        }
        Ok(total)
    }

    pub fn lookup(&self, var: u32, repeats: &[(u32, u32)]) -> Binding {
        let mut binding = self.bindings[var as usize];
        for &(index, _) in repeats {
            match binding {
                Binding::Single(_) => break,
                Binding::Seq { first, len } => {
                    if index >= len {
                        break;
                    }
                    binding = self.bindings[(first + index) as usize];
                }
            }
        }
        binding
    }
}

/// The token at list index `index`, or the end of input.
fn token_at(input: &Input, index: u32) -> Tok {
    match input.toks.get(index as usize) {
        Some(&tok) => tok,
        None => Tok {
            span: Span {
                lo: input.eof,
                hi: input.eof,
            },
            kind: None,
            kw: None,
        },
    }
}

/// The token at `pos` of `input`, whose spellings are in `text`: a listed
/// token, the end of input, or the rest of a compound token that a
/// fragment split (`>` of `>>`, `=` of `>=`, `.` of `0.`). A split rest is
/// always punctuation spelled by the rest of the source token, so it is
/// recovered from the position instead of being stored with the capture.
#[inline(always)]
pub(super) fn token_at_pos(text: &str, input: &Input, pos: Pos) -> Tok {
    if pos.offset == 0 {
        token_at(input, pos.index)
    } else {
        split_rest(text, input, pos)
    }
}

#[cold]
#[inline(never)]
fn split_rest(text: &str, input: &Input, pos: Pos) -> Tok {
    let full = input.toks[pos.index as usize].span;
    let lo = (full.lo + pos.offset) as usize;
    let kind = match Lexer::at(&text[..full.hi as usize], lo).next_token() {
        Some(Ok(token)) => token.kind,
        _ => unreachable!("a split rest is punctuation"),
    };
    classify(
        text,
        Span {
            lo: lo as u32,
            hi: full.hi,
        },
        kind,
    )
}

/// rustc `token_name_eq` for a matcher token of `kind` spelled at `span`:
/// identifiers and lifetimes compare NFC names and rawness, other tokens
/// their kind and spelling.
fn token_eq(macros: &mut Macros, kind: TokenKind, span: Span, tok: &Tok) -> bool {
    if tok.kind != Some(kind) {
        return false;
    }
    let Macros {
        text,
        def_text,
        names,
        ..
    } = macros;
    let a = &def_text.as_deref().unwrap_or(text.as_str())[span.range()];
    let b = &text[tok.span.range()];
    if a == b {
        return true;
    }
    match kind {
        TokenKind::Ident | TokenKind::RawIdent | TokenKind::Lifetime | TokenKind::RawLifetime
            if !(a.is_ascii() && b.is_ascii()) =>
        {
            names.intern_ident(a) == names.intern_ident(b)
        }
        _ => false,
    }
}

/// The opaque token at `lo` of the matched text.
fn opaque_at(macros: &Macros, lo: u32) -> Option<syntax::generated::OpaqueRef> {
    let refs = &macros.opaques;
    let at = refs.partition_point(|r| r.lo < lo);
    refs.get(at).filter(|r| r.lo == lo).copied()
}

/// Whether an opaque fragment of kind `have` is a `want` fragment, as
/// rustc's parser accepts an interpolated nonterminal.
fn forwards(want: syntax::Fragment, have: syntax::Fragment) -> bool {
    use syntax::Fragment as F;
    want == have
        || match want {
            F::Expr => matches!(have, F::Literal | F::Path | F::Block),
            F::Pat | F::PatParam => matches!(have, F::Literal | F::Path | F::Pat | F::PatParam),
            F::Ty => have == F::Path,
            _ => false,
        }
}

/// Whether the token after an opaque fragment ends a `want` fragment
/// there, so that the fragment binds whole: an expression or top-level
/// pattern may continue (`$s.field`, `$a + 1`, `$p | q`; rustc parses its
/// invisible-delimited group and continues), unless a separator or a
/// closing delimiter follows.
fn ends_fragment(want: syntax::Fragment, next: Option<&Tok>) -> bool {
    use crate::lexer::Punct;
    use syntax::Fragment as F;
    if !matches!(want, F::Expr | F::Pat) {
        return true;
    }
    match next.and_then(|tok| tok.kind) {
        None => true,
        Some(TokenKind::Punct(p)) => matches!(
            p,
            Punct::Comma
                | Punct::Semi
                | Punct::FatArrow
                | Punct::CloseParen
                | Punct::CloseBracket
                | Punct::CloseBrace
        ),
        Some(_) => false,
    }
}

/// Whether a `literal` or pattern matcher takes the opaque `expr`
/// fragment `found` whole: rustc's grammar does when the expression is a
/// literal or a negated literal (its `can_begin_literal_maybe_minus`).
fn literal_expr(
    macros: &Macros,
    want: syntax::Fragment,
    found: &syntax::generated::OpaqueRef,
) -> bool {
    use syntax::Fragment as F;
    matches!(want, F::Literal | F::Pat | F::PatParam)
        && found.fragment == F::Expr
        && matches!(found.root, syntax::generated::OpaqueRoot::Nodes { last, .. }
            if syntax::generated::literal_root(macros.fragments.source().ast, last, true))
}

/// Whether a `frag` matcher may begin at the opaque fragment `found`
/// (rustc's `nonterminal_may_begin_with` of a metavariable's group).
fn may_begin_opaque(
    macros: &Macros,
    frag: Frag,
    found: Option<syntax::generated::OpaqueRef>,
) -> bool {
    use syntax::Fragment as F;
    let Some(found) = found else {
        return !matches!(frag, Frag::Ident | Frag::Lifetime);
    };
    let is = found.fragment;
    match frag {
        Frag::Ident | Frag::Lifetime => false,
        Frag::Tt | Frag::Item | Frag::Stmt | Frag::Vis => true,
        Frag::Expr | Frag::Expr2021 | Frag::ExprInferred => {
            matches!(is, F::Block | F::Expr | F::Literal | F::Path)
        }
        Frag::Ty => matches!(is, F::Ty | F::Path),
        Frag::Literal => is == F::Literal || literal_expr(macros, F::Literal, &found),
        Frag::Block => matches!(is, F::Block | F::Stmt | F::Expr | F::Literal),
        Frag::Path | Frag::Meta => !matches!(is, F::Item | F::Block | F::Vis),
        Frag::Pat | Frag::PatParam | Frag::PatInferred => matches!(
            is,
            F::Expr | F::Literal | F::Meta | F::Pat | F::PatParam | F::Path | F::Ty
        ),
    }
}

/// rustc `nonterminal_may_begin_with`.
fn may_begin(macros: &Macros, frag: Frag, tok: &Tok) -> bool {
    let Some(kind) = tok.kind else {
        return false;
    };
    if kind == TokenKind::Opaque {
        return may_begin_opaque(macros, frag, opaque_at(macros, tok.span.lo));
    }
    let punct = match kind {
        TokenKind::Punct(punct) => Some(punct),
        _ => None,
    };
    let is_close = matches!(
        punct,
        Some(Punct::CloseParen | Punct::CloseBracket | Punct::CloseBrace)
    );
    match frag {
        Frag::Expr => {
            (can_begin_expr(tok) || tok.is_kw(Keyword::Underscore)) && !tok.is_kw(Keyword::Let)
        }
        Frag::Expr2021 | Frag::ExprInferred => {
            can_begin_expr(tok) && !tok.is_kw(Keyword::Let) && !tok.is_kw(Keyword::Const)
        }
        Frag::Ty => can_begin_type(tok),
        Frag::Ident => match kind {
            TokenKind::Ident => !tok.is_kw(Keyword::Underscore),
            TokenKind::RawIdent => true,
            _ => false,
        },
        Frag::Literal => tok.is_literal() || punct == Some(Punct::Minus),
        Frag::Vis => {
            matches!(kind, TokenKind::Ident | TokenKind::RawIdent)
                || punct == Some(Punct::Comma)
                || can_begin_type(tok)
        }
        Frag::Block => punct == Some(Punct::OpenBrace),
        Frag::Path | Frag::Meta => {
            matches!(kind, TokenKind::Ident | TokenKind::RawIdent) || punct == Some(Punct::PathSep)
        }
        Frag::Pat | Frag::PatParam | Frag::PatInferred => match kind {
            TokenKind::Ident | TokenKind::RawIdent => true,
            TokenKind::Punct(punct) => {
                matches!(
                    punct,
                    Punct::OpenParen
                        | Punct::OpenBracket
                        | Punct::And
                        | Punct::Minus
                        | Punct::AndAnd
                        | Punct::DotDot
                        | Punct::DotDotDot
                        | Punct::PathSep
                        | Punct::Lt
                        | Punct::Shl
                ) || (punct == Punct::Or && frag == Frag::Pat)
            }
            TokenKind::Lifetime | TokenKind::RawLifetime => false,
            _ => tok.is_literal(),
        },
        Frag::Lifetime => matches!(kind, TokenKind::Lifetime | TokenKind::RawLifetime),
        Frag::Tt | Frag::Item | Frag::Stmt => !is_close,
    }
}

/// rustc `can_begin_type`.
pub(super) fn can_begin_type(tok: &Tok) -> bool {
    match tok.kind {
        Some(TokenKind::Ident) => match tok.kw {
            None => true,
            Some(kw) => {
                kw.is_path_segment()
                    || matches!(
                        kw,
                        Keyword::Underscore
                            | Keyword::For
                            | Keyword::Impl
                            | Keyword::Fn
                            | Keyword::Unsafe
                            | Keyword::Extern
                            | Keyword::Typeof
                            | Keyword::Dyn
                    )
            }
        },
        Some(TokenKind::RawIdent | TokenKind::Lifetime | TokenKind::RawLifetime) => true,
        Some(TokenKind::Punct(punct)) => super::def::punct_can_begin_type(punct),
        _ => false,
    }
}
