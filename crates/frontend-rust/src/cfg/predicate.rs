//! Configuration predicates over token-forest nodes.
//!
//! ```text
//! predicate = name | name "=" string | ("all" | "any" | "not") "(" list ")"
//!           | "true" | "false"
//! list      = [predicate ("," predicate)* [","]]
//! ```
//!
//! Every operand is validated and evaluated, even when the result is
//! already known. Nesting is bounded by [`NESTING_LIMIT`], so the
//! recursion is bounded too.

use std::ops::Range;

use super::{CfgError, CfgErrorKind as E, Config, NESTING_LIMIT, error};
use crate::lexer::{Keyword, Punct, Token, TokenKind, keyword};
use crate::literal::{self, Literal, LiteralErrorKind};
use crate::syntax::generated::{OpaqueRef, OpaqueRoot};
use crate::syntax::{Ast, Fragment, Kind, NodeId};
use crate::tree::{Delim, Forest, Node, NodeKind, ident_name};

/// Whether the macro context at a unit offset allows a feature.
pub type Allowance<'a> = &'a dyn Fn(u32, &str) -> bool;

/// Evaluates predicates of one forest against a configuration. One string
/// scratch buffer is reused for values with escapes.
pub struct Evaluator<'a> {
    forest: &'a Forest,
    src: &'a str,
    config: &'a Config,
    scratch: Vec<u8>,
    ext: Ext<'a>,
    /// A `doc(cfg(..))` predicate (PA41): one predicate whose top-level
    /// commas are not separators, its gated names recorded in `gated`.
    single: bool,
    /// A fragment's evaluator, whose gates its parent reports.
    nested: bool,
    /// The first gate violation, reported once the whole predicate is
    /// valid: the reference parses a predicate before it gates it.
    pending: Option<CfgError>,
    /// A documentation predicate's gated names and their features, in
    /// order.
    pub gated: Vec<(u32, &'static str)>,
    /// The options demanded, when asked for ([`Evaluator::demanding`]).
    pub demanded: Option<Vec<Demand>>,
}

/// One option a predicate demands (PA46).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Demand {
    /// The offset of its name.
    pub at: u32,
    pub name: String,
    pub value: Option<String>,
}

/// The cfg names a documentation predicate may only query with a feature
/// or a macro allowance of it (PA41), as the reference's `doc(cfg)` gate.
const DOC_GATES: [(&str, &str); 10] = [
    ("sanitize", "cfg_sanitize"),
    ("ub_checks", "cfg_ub_checks"),
    (
        "target_has_reliable_f16",
        "cfg_target_has_reliable_f16_f128",
    ),
    (
        "target_has_reliable_f16_math",
        "cfg_target_has_reliable_f16_f128",
    ),
    (
        "target_has_reliable_f128",
        "cfg_target_has_reliable_f16_f128",
    ),
    (
        "target_has_reliable_f128_math",
        "cfg_target_has_reliable_f16_f128",
    ),
    ("target_thread_local", "cfg_target_thread_local"),
    ("sanitizer_cfi_generalize_pointers", "cfg_sanitizer_cfi"),
    ("sanitizer_cfi_normalize_integers", "cfg_sanitizer_cfi"),
    ("target_has_atomic_load_store", "cfg_target_has_atomic"),
];

/// What generated syntax (PA8) adds to predicate evaluation.
#[derive(Clone, Copy, Default)]
pub struct Ext<'a> {
    /// The opaque fragments of the unit being configured.
    pub captured: Option<Captured<'a>>,
    /// Whether the macro context of the token at a unit offset allows a
    /// gated option's feature (`cfg_target_has_atomic`,
    /// `cfg_target_has_reliable_f16_f128`).
    pub allowance: Option<Allowance<'a>>,
}

/// The opaque fragments a predicate may consume: literal roots as values
/// and `meta` fragments as predicates.
#[derive(Clone, Copy)]
pub struct Captured<'a> {
    /// Sorted by image offset.
    pub refs: &'a [OpaqueRef],
    /// The parsed fragments, spelled in the unit text.
    pub fragments: &'a Ast,
    /// The unit, whose invocation inputs hold `meta` fragment tokens;
    /// configuration of the unit supplies it.
    pub unit: Option<&'a Ast>,
    /// Where a captured literal that fails to decode is reported: the
    /// invocation being expanded.
    pub literal_error_at: u32,
}

impl Captured<'_> {
    fn find(&self, lo: u32) -> Option<&OpaqueRef> {
        let at = self.refs.partition_point(|r| r.lo < lo);
        self.refs.get(at).filter(|r| r.lo == lo)
    }
}

/// The evaluated operands of a predicate list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct List {
    pub count: u32,
    /// Whether every operand is true (true for an empty list).
    pub all: bool,
    /// Whether some operand is true (false for an empty list).
    pub any: bool,
}

#[derive(Clone, Copy)]
enum Operator {
    All,
    Any,
    Not,
}

impl<'a> Evaluator<'a> {
    pub fn new(forest: &'a Forest, src: &'a str, config: &'a Config) -> Evaluator<'a> {
        Evaluator {
            forest,
            src,
            config,
            scratch: Vec::new(),
            ext: Ext::default(),
            single: false,
            nested: false,
            pending: None,
            gated: Vec::new(),
            demanded: None,
        }
    }

    /// An evaluator that records the options demanded when `records`.
    pub fn demanding(mut self, records: bool) -> Evaluator<'a> {
        self.demanded = records.then(Vec::new);
        self
    }

    /// An evaluator of one `doc(cfg(..))` predicate (PA41), which records
    /// its gated names in [`Evaluator::gated`] instead of gating them.
    pub fn documentation(mut self) -> Evaluator<'a> {
        self.single = true;
        self
    }

    /// An evaluator that also consumes opaque fragments and enforces the
    /// gated options' features with macro allowances (PA8, PA42).
    pub fn with_ext(mut self, ext: Ext<'a>) -> Evaluator<'a> {
        self.ext = ext;
        self
    }

    /// Evaluates the comma-separated predicates filling the sibling nodes
    /// `range`, which are at nesting level `level` (1 for the operand of
    /// `cfg` or `cfg_attr`).
    pub fn list(&mut self, range: Range<u32>, level: u32) -> Result<List, CfgError> {
        let mut list = List {
            count: 0,
            all: true,
            any: false,
        };
        let mut at = range.start;
        while at < range.end {
            let (value, after) = self.predicate(at, range.end, level)?;
            list.count += 1;
            list.all &= value;
            list.any |= value;
            // `after` is the end or a comma.
            at = (after + 1).min(range.end);
        }
        Ok(list)
    }

    /// Evaluates the predicate at sibling `at` of a list ending at `end`.
    /// Returns its value and the sibling after it, which is `end` or a
    /// comma.
    pub fn predicate(&mut self, at: u32, end: u32, level: u32) -> Result<(bool, u32), CfgError> {
        let forest = self.forest;
        if level > NESTING_LIMIT {
            return Err(error(forest.offset(at), E::PredicateNesting));
        }
        // A documentation predicate's top level has no separators.
        let single = self.single && level == 1;
        let separator = |id: u32| !single && forest.node(id).is_punct(Punct::Comma);
        if at >= end || separator(at) {
            return Err(error(forest.offset(at), E::ExpectedPredicate));
        }
        let node = forest.node(at);
        let start = node.span.lo;
        if node.kind == NodeKind::Token(TokenKind::Opaque) {
            let value = self.meta(node)?;
            let after = at + 1;
            if after < end && !separator(after) {
                return Err(error(start, E::ExpectedArguments));
            }
            return self.settled((value, after), level);
        }
        let Some((name, raw)) = predicate_name(self.src, node, self.config.edition) else {
            // A keyword is no option name; any other token no predicate.
            return Err(error(
                start,
                match ident_name(self.src, node) {
                    Some(_) => E::ExpectedOptionIdentifier,
                    None => E::ExpectedPredicateName,
                },
            ));
        };
        let next = at + 1;
        let sequence = at..end;
        // Non-raw `true` and `false` are boolean literals, complete
        // predicates that take no arguments or value (as in rustc, where
        // `true = "x"` and `true(x)` leave `=` or `(` unexpected).
        let (value, after) = if !raw && matches!(name, "true" | "false") {
            if sequence.contains(&next) && !separator(next) {
                return Err(error(start, E::BoolArguments));
            }
            (name == "true", next)
        } else if sequence.contains(&next) && forest.node(next).group().is_some() {
            let group = forest.node(next);
            if group.group() != Some(Delim::Paren) {
                return Err(error(start, E::ExpectedArguments));
            }
            let operator = match name {
                "all" => Operator::All,
                "any" => Operator::Any,
                "not" => Operator::Not,
                _ => return Err(error(start, E::UnknownOperator)),
            };
            let list = self.list(forest.children(next), level + 1)?;
            let value = match operator {
                Operator::All => list.all,
                Operator::Any => list.any,
                Operator::Not if list.count == 1 => !list.all,
                Operator::Not => return Err(error(start, E::NotArity)),
            };
            (value, group.after)
        } else if forest.is_punct_in(next, &sequence, Punct::Eq) {
            // The value is exactly one token before the comma or the end
            // (the reference's meta-item reading), then a string.
            let value_at = next + 1;
            let one = sequence.contains(&value_at)
                && forest.node(value_at).group().is_none()
                && !separator(value_at)
                && (value_at + 1 >= end || separator(value_at + 1));
            if !one {
                return Err(error(start, E::ExpectedOneString));
            }
            let value_node = forest.node(value_at);
            let config = self.config;
            let text = if value_node.kind == NodeKind::Token(TokenKind::Opaque) {
                let captured = self.ext.captured;
                let scratch = &mut self.scratch;
                captured_string(self.src, captured, value_node, scratch, self.single)?
            } else {
                string(self.src, value_node, &mut self.scratch)?
            };
            let value = config.has_value(name, text);
            if let Some(demanded) = &mut self.demanded {
                demanded.push(Demand {
                    at: start,
                    name: name.to_owned(),
                    value: Some(text.to_owned()),
                });
            }
            self.gate(name, start)?;
            (value, value_at + 1)
        } else {
            self.gate(name, start)?;
            if let Some(demanded) = &mut self.demanded {
                demanded.push(Demand {
                    at: start,
                    name: name.to_owned(),
                    value: None,
                });
            }
            (self.config.has_flag(name), next)
        };
        if after < end && !separator(after) {
            return Err(error(start, E::ExpectedArguments));
        }
        self.settled((value, after), level)
    }

    /// A valid predicate at `level`: a whole one reports its first gate
    /// violation.
    fn settled(&mut self, result: (bool, u32), level: u32) -> Result<(bool, u32), CfgError> {
        match self.pending.take() {
            Some(violation) if level == 1 && !self.nested => Err(violation),
            pending => {
                self.pending = pending;
                Ok(result)
            }
        }
    }
}

impl Evaluator<'_> {
    /// Notes a demanded gated option without the crate feature or an
    /// allowance of the macro that spelled it, which the whole predicate
    /// reports once valid: `target_has_atomic_load_store` (PA8) and the
    /// reliable float options (PA42, rustc's `GATED_CFGS` the course
    /// profile gates); a documentation predicate records each of its
    /// gated names for its caller instead. A raw name
    /// (`r#target_has_atomic_load_store`) is gated as its plain spelling
    /// is (the reference, rustc's E0658).
    fn gate(&mut self, name: &str, at: u32) -> Result<(), CfgError> {
        if self.single {
            if let Some(&(_, feature)) = DOC_GATES.iter().find(|gate| gate.0 == name) {
                self.gated.push((at, feature));
            }
            return Ok(());
        }
        let (feature, enabled, kind) = match name {
            "target_has_atomic_load_store" => (
                "cfg_target_has_atomic",
                self.config.atomic_feature,
                E::AtomicGate,
            ),
            "target_has_reliable_f16"
            | "target_has_reliable_f16_math"
            | "target_has_reliable_f128"
            | "target_has_reliable_f128_math" => (
                "cfg_target_has_reliable_f16_f128",
                self.config.reliable_floats_feature,
                E::ReliableFloatGate,
            ),
            _ => return Ok(()),
        };
        if !self.config.gate_cfgs
            || enabled
            || self.ext.allowance.is_some_and(|allows| allows(at, feature))
        {
            return Ok(());
        }
        self.pending.get_or_insert(error(at, kind));
        Ok(())
    }

    /// The value of a `meta` fragment in predicate position: its captured
    /// tokens, evaluated where the invocation input holds them.
    fn meta(&mut self, node: &Node) -> Result<bool, CfgError> {
        let start = node.span.lo;
        let Some(captured) = self.ext.captured else {
            return Err(error(start, E::ExpectedPredicate));
        };
        let found = captured.find(start);
        if let Some(value) = found.and_then(|found| captured_bool(self.src, &captured, found)) {
            return Ok(value);
        }
        let Some(&OpaqueRef {
            fragment: Fragment::Meta,
            root: OpaqueRoot::Meta {
                input, first, end, ..
            },
            ..
        }) = found
        else {
            return Err(error(start, E::ExpectedPredicate));
        };
        let Some(unit) = captured.unit else {
            return Err(error(start, E::ExpectedPredicate));
        };
        let forest = &unit.capture(crate::syntax::CaptureId(input)).forest;
        let mut inner = Evaluator {
            forest,
            src: self.src,
            config: self.config,
            scratch: std::mem::take(&mut self.scratch),
            ext: self.ext,
            single: self.single,
            nested: true,
            pending: self.pending.take(),
            gated: std::mem::take(&mut self.gated),
            demanded: self.demanded.take(),
        };
        let result = inner.predicate(first, end, 1);
        self.scratch = inner.scratch;
        self.pending = inner.pending;
        self.gated = inner.gated;
        self.demanded = inner.demanded;
        let (value, after) = result?;
        if after != end {
            return Err(error(forest.offset(after), E::ExpectedArguments));
        }
        Ok(value)
    }
}

/// The value of a boolean literal fragment in predicate position, as
/// rustc's meta-item parser reads a `literal` fragment (std's
/// `#[cfg($writer)]` with `$writer:literal` set to `true`).
fn captured_bool(src: &str, captured: &Captured<'_>, found: &OpaqueRef) -> Option<bool> {
    let (Fragment::Literal | Fragment::Expr, OpaqueRoot::Nodes { last, .. }) =
        (found.fragment, found.root)
    else {
        return None;
    };
    let root = captured.fragments.node(NodeId::from_index(last));
    match root.kind {
        Kind::Literal(lit) => match captured.fragments.literal_value(src, lit) {
            Literal::Bool(value) => Some(value),
            _ => None,
        },
        Kind::DeferredLiteral(TokenKind::Ident) => match &src[root.span.range()] {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

/// The value of captured string literal token `node` outside a predicate
/// (PA42's `#[target_feature(enable = $f)]`), as [`captured_string`]
/// reads it.
pub fn captured_str(src: &str, captured: Captured<'_>, node: &Node) -> Option<String> {
    let mut scratch = Vec::new();
    captured_string(src, Some(captured), node, &mut scratch, false)
        .ok()
        .map(str::to_owned)
}

/// The value of an opaque fragment in value position: only a string
/// literal root, from a `literal` or `expr` fragment, is a value. A
/// documentation predicate (`doc`, PA41) reports another fragment, a
/// suffixed string included, as a missing string and a string's escape
/// error at the fragment.
fn captured_string<'s>(
    src: &'s str,
    captured: Option<Captured<'s>>,
    node: &Node,
    scratch: &'s mut Vec<u8>,
    doc: bool,
) -> Result<&'s str, CfgError> {
    let start = node.span.lo;
    let Some(captured) = captured else {
        return Err(error(start, E::ExpectedString));
    };
    let not_string = error(
        start,
        match doc {
            true => E::MissingCapturedString,
            false => E::ExpectedCapturedString,
        },
    );
    let Some(found) = captured.find(start) else {
        return Err(not_string);
    };
    let (Fragment::Literal | Fragment::Expr, OpaqueRoot::Nodes { last, .. }) =
        (found.fragment, found.root)
    else {
        return Err(not_string);
    };
    let root = captured.fragments.node(NodeId::from_index(last));
    match root.kind {
        Kind::DeferredLiteral(kind @ (TokenKind::Str | TokenKind::RawStr)) => {
            let token = Token {
                span: root.span,
                kind,
            };
            match literal::decode(src, token, scratch) {
                Ok(Some(Literal::Str(value))) => Ok(value),
                Ok(_) => unreachable!("string tokens decode to strings"),
                Err(literal) if doc && literal.kind == LiteralErrorKind::NonNumericSuffix => {
                    Err(not_string)
                }
                Err(literal) if doc => Err(error(start, E::Literal(literal.kind))),
                Err(literal) => Err(error(captured.literal_error_at, E::Literal(literal.kind))),
            }
        }
        Kind::Literal(lit) => match captured.fragments.literal_value(src, lit) {
            Literal::Str(value) => Ok(value),
            _ => Err(not_string),
        },
        _ => Err(not_string),
    }
}

/// The name of a predicate: an identifier that is not a keyword of
/// `edition` (except the literals `true` and `false`), or a raw
/// identifier.
fn predicate_name<'a>(
    src: &'a str,
    node: &Node,
    edition: crate::edition::Edition,
) -> Option<(&'a str, bool)> {
    let (name, raw) = ident_name(src, node)?;
    let usable = match keyword(name.as_bytes()) {
        None => true,
        Some(kw) if raw => kw.can_be_raw(),
        Some(kw) => matches!(kw, Keyword::True | Keyword::False) || !kw.reserved_in(edition),
    };
    usable.then_some((name, raw))
}

/// The value of a string literal node: an ordinary or raw string without
/// a suffix, decoded by PA2.
fn string<'a>(src: &'a str, node: &Node, scratch: &'a mut Vec<u8>) -> Result<&'a str, CfgError> {
    let kind = match node.kind {
        NodeKind::Token(kind @ (TokenKind::Str | TokenKind::RawStr)) => kind,
        _ => return Err(error(node.span.lo, E::ExpectedString)),
    };
    let token = Token {
        span: node.span,
        kind,
    };
    match literal::decode(src, token, scratch) {
        Ok(Some(Literal::Str(value))) => Ok(value),
        Ok(_) => unreachable!("string tokens decode to strings"),
        Err(literal) => Err(error(literal.offset, E::Literal(literal.kind))),
    }
}
