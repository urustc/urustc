//! `#[rustc_on_unimplemented]` and `#[diagnostic::on_unimplemented]` on
//! traits (PA19): the custom message, label and notes of a trait goal that
//! no assumption or implementation proves.
//!
//! The attribute takes a parenthesized list of `message`, `label` and
//! `note` options (and, in the internal form, `parent_label` and one level
//! of `on(FILTER, OPTIONS..)` clauses), each a string literal template
//! whose `{Name}` arguments name `Self` or a trait parameter. Following
//! `rustc_attr_parsing`'s `parse_directive_items`, a bad form or option is
//! a `malformed_diagnostic_attributes` warning that ignores only that
//! option, a repeated `message` or `label` keeps the first, and a later
//! attribute on the same trait merges into the first (both internal ones
//! are an error). The warnings sit at the attribute. Matching filters
//! apply before the root directive; notes accumulate.

use crate::attr::AttrInput;
use crate::lexer::{Punct, Token, TokenKind};
use crate::literal::{self, Literal};
use crate::tree::{Forest, NodeKind, ident_name};

/// A problem the lint phase reports at the attribute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    Malformed,
    Duplicate,
    UnknownParameter,
}

impl Problem {
    pub fn message(self) -> &'static str {
        match self {
            Problem::Malformed => "malformed on_unimplemented attribute",
            Problem::Duplicate => "duplicate on_unimplemented option",
            Problem::UnknownParameter => {
                "on_unimplemented template names an unknown trait parameter"
            }
        }
    }
}

/// An `on(..)` filter.
#[derive(Clone, Debug)]
enum Filter {
    /// `name = "template"`.
    Match(String, String),
    Flag(String),
    Not(Box<Filter>),
    All(Vec<Filter>),
    Any(Vec<Filter>),
}

/// One trait's parsed options; templates are kept unformatted.
#[derive(Clone, Debug, Default)]
pub struct Directive {
    pub rustc: bool,
    message: Option<String>,
    label: Option<String>,
    notes: Vec<String>,
    filters: Vec<(Filter, Directive)>,
}

/// A formatted custom diagnostic.
#[derive(Debug, Default)]
pub struct Rendered {
    pub message: Option<String>,
    pub label: Option<String>,
    pub notes: Vec<String>,
}

/// The comma-separated elements of a group, as node ranges.
fn elements(forest: &Forest, group: u32) -> Vec<(u32, u32)> {
    let range = forest.children(group);
    let mut out = Vec::new();
    let mut start = range.start;
    let mut id = range.start;
    while id < range.end {
        let node = forest.node(id);
        if node.is_punct(Punct::Comma) {
            out.push((start, id));
            start = node.after;
        }
        id = node.after;
    }
    if start < range.end {
        out.push((start, range.end));
    }
    out
}

/// The value of one string literal token node.
fn string_at(forest: &Forest, src: &str, id: u32) -> Option<String> {
    let node = forest.node(id);
    let NodeKind::Token(kind @ (TokenKind::Str | TokenKind::RawStr)) = node.kind else {
        return None;
    };
    let token = Token {
        span: node.span,
        kind,
    };
    let mut scratch = Vec::new();
    match literal::decode(src, token, &mut scratch) {
        Ok(Some(Literal::Str(value))) => Some(value.to_owned()),
        _ => None,
    }
}

/// A meta item: `name`, `name = "value"` or `name(..)`.
enum Meta<'s> {
    Word(&'s str),
    Value(&'s str, Option<String>),
    List(&'s str, u32),
}

fn meta<'s>(forest: &Forest, src: &'s str, (start, end): (u32, u32)) -> Option<Meta<'s>> {
    let (name, _) = ident_name(src, forest.node(start))?;
    let next = forest.node(start).after;
    if next == end {
        return Some(Meta::Word(name));
    }
    let node = forest.node(next);
    if node.is_punct(Punct::Eq) {
        let value = node.after;
        let single = value < end && forest.node(value).after == end;
        return Some(Meta::Value(
            name,
            single.then(|| string_at(forest, src, value)).flatten(),
        ));
    }
    (node.group() == Some(crate::tree::Delim::Paren) && node.after == end)
        .then_some(Meta::List(name, next))
}

/// The merged `#[diagnostic::NAME(..)]` directive among `attrs`, if any
/// (PA41: `on_unmatched_args` on a macro, `on_const` on an impl,
/// `on_move` on an aggregate); the lint phase reported its problems.
pub fn directive_of(
    forest: &Forest,
    src: &str,
    attrs: &[crate::cfg::AttrEffect],
    name: &str,
) -> Option<Directive> {
    let mut first: Option<Directive> = None;
    let mut ignored = Vec::new();
    for effect in attrs {
        let crate::attr::AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let mut segments = item.path.segments(forest, src);
        if (segments.next(), segments.next(), segments.next())
            != (Some("diagnostic"), Some(name), None)
        {
            continue;
        }
        let Some(parsed) = parse(forest, src, item.input, false, &mut ignored) else {
            continue;
        };
        match &mut first {
            Some(first) => {
                merge(first, parsed, &mut ignored);
            }
            None => first = Some(parsed),
        }
    }
    first
}

/// The error text of a rendered custom diagnostic over `base`: its message
/// (or `base`), then its label and notes, each on its own line; `None`
/// when it renders nothing.
pub fn custom_text(rendered: Rendered, base: &str) -> Option<String> {
    if rendered.message.is_none() && rendered.label.is_none() && rendered.notes.is_empty() {
        return None;
    }
    let mut text = rendered.message.unwrap_or_else(|| base.to_owned());
    if let Some(label) = rendered.label {
        text.push_str("\nlabel: ");
        text.push_str(&label);
    }
    for note in rendered.notes {
        text.push_str("\nnote: ");
        text.push_str(&note);
    }
    Some(text)
}

/// Parses one attribute's input; `None` when it has no option list.
pub fn parse(
    forest: &Forest,
    src: &str,
    input: AttrInput,
    rustc: bool,
    problems: &mut Vec<Problem>,
) -> Option<Directive> {
    let group = match input {
        AttrInput::Group(group)
            if crate::lints::is_paren(forest, group) && !elements(forest, group).is_empty() =>
        {
            group
        }
        _ => {
            problems.push(Problem::Malformed);
            return None;
        }
    };
    let mut directive = Directive {
        rustc,
        ..Directive::default()
    };
    items(
        forest,
        src,
        &elements(forest, group),
        true,
        &mut directive,
        problems,
    );
    Some(directive)
}

fn items(
    forest: &Forest,
    src: &str,
    list: &[(u32, u32)],
    root: bool,
    out: &mut Directive,
    problems: &mut Vec<Problem>,
) {
    for &element in list {
        match meta(forest, src, element) {
            Some(Meta::Value("message", Some(v))) => set(&mut out.message, v, problems),
            Some(Meta::Value("label", Some(v))) => set(&mut out.label, v, problems),
            Some(Meta::Value("note", Some(v))) => out.notes.push(v),
            Some(Meta::Value("parent_label", Some(_))) if out.rustc => {}
            Some(Meta::List("on", group)) if out.rustc && root => {
                let inner = elements(forest, group);
                let filter = inner.first().and_then(|&f| filter(forest, src, f));
                match filter {
                    Some(filter) if inner.len() >= 2 => {
                        let mut nested = Directive {
                            rustc: true,
                            ..Directive::default()
                        };
                        items(forest, src, &inner[1..], false, &mut nested, problems);
                        out.filters.push((filter, nested));
                    }
                    _ => problems.push(Problem::Malformed),
                }
            }
            _ => problems.push(Problem::Malformed),
        }
    }
}

fn set(slot: &mut Option<String>, value: String, problems: &mut Vec<Problem>) {
    if slot.is_some() {
        problems.push(Problem::Duplicate);
    } else {
        *slot = Some(value);
    }
}

fn filter(forest: &Forest, src: &str, element: (u32, u32)) -> Option<Filter> {
    match meta(forest, src, element)? {
        Meta::Word(flag) => Some(Filter::Flag(flag.to_owned())),
        Meta::Value(name, value) => Some(Filter::Match(name.to_owned(), value?)),
        Meta::List(name, group) => {
            let parts: Option<Vec<Filter>> = elements(forest, group)
                .into_iter()
                .map(|e| filter(forest, src, e))
                .collect();
            let mut parts = parts?;
            match name {
                "any" => Some(Filter::Any(parts)),
                "all" => Some(Filter::All(parts)),
                "not" if parts.len() == 1 => Some(Filter::Not(Box::new(parts.pop()?))),
                _ => None,
            }
        }
    }
}

/// Merges a later attribute of the same trait into `first`: a repeated
/// `message` or `label` keeps the first; notes accumulate. Returns
/// whether either is the internal form (which allows only one).
pub fn merge(first: &mut Directive, later: Directive, problems: &mut Vec<Problem>) -> bool {
    let internal = first.rustc || later.rustc;
    for (slot, value) in [
        (&mut first.message, later.message),
        (&mut first.label, later.label),
    ] {
        if let Some(value) = value {
            set(slot, value, problems);
        }
    }
    first.notes.extend(later.notes);
    first.filters.extend(later.filters);
    internal
}

/// The `{Name}` arguments of a template.
fn arguments(template: &str) -> impl Iterator<Item = &str> {
    let mut rest = template;
    std::iter::from_fn(move || {
        loop {
            let open = rest.find('{')?;
            let after = &rest[open + 1..];
            if let Some(stripped) = after.strip_prefix('{') {
                rest = stripped;
                continue;
            }
            let close = after.find('}')?;
            let name = &after[..close];
            rest = &after[close + 1..];
            let name = name.split(':').next().unwrap_or(name);
            if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                return Some(name);
            }
        }
    })
}

impl Directive {
    /// Whether it says anything for some uses alone (`on(..)`).
    pub fn has_filters(&self) -> bool {
        !self.filters.is_empty()
    }

    fn templates(&self) -> impl Iterator<Item = &String> {
        self.message
            .iter()
            .chain(self.label.iter())
            .chain(self.notes.iter())
    }

    /// Whether a template names something other than `Self` or one of
    /// the trait's parameters (`ItemContext` and `This` in the internal
    /// form).
    pub fn names_unknown(&self, params: &[&str]) -> bool {
        let known = |name: &str| {
            name == "Self"
                || params.contains(&name)
                || (self.rustc && matches!(name, "This" | "ItemContext"))
        };
        let own = self
            .templates()
            .flat_map(|t| arguments(t))
            .any(|name| !known(name) && !name.chars().all(|c| c.is_ascii_digit()));
        own || self.filters.iter().any(|(_, d)| d.names_unknown(params))
    }

    /// The custom diagnostic: matching filters first, then the root;
    /// `arg` renders `Self` or a trait parameter by name.
    pub fn eval(&self, arg: &dyn Fn(&str) -> Option<String>) -> Rendered {
        let mut out = Rendered::default();
        for (filter, directive) in &self.filters {
            if matches(filter, arg) {
                directive.apply(&mut out, arg);
            }
        }
        self.apply(&mut out, arg);
        out
    }

    fn apply(&self, out: &mut Rendered, arg: &dyn Fn(&str) -> Option<String>) {
        if out.message.is_none() {
            out.message = self.message.as_deref().map(|t| format(t, arg));
        }
        if out.label.is_none() {
            out.label = self.label.as_deref().map(|t| format(t, arg));
        }
        out.notes.extend(self.notes.iter().map(|t| format(t, arg)));
    }
}

fn matches(filter: &Filter, arg: &dyn Fn(&str) -> Option<String>) -> bool {
    match filter {
        Filter::Match(name, value) => arg(name).is_some_and(|actual| actual == format(value, arg)),
        Filter::Flag(flag) => matches!(flag.as_str(), "crate_local" | "direct"),
        Filter::Not(inner) => !matches(inner, arg),
        Filter::All(parts) => parts.iter().all(|p| matches(p, arg)),
        Filter::Any(parts) => parts.iter().any(|p| matches(p, arg)),
    }
}

/// A template with its `{Name}` arguments rendered (`{{`/`}}` escapes;
/// an unknown name stays as written).
fn format(template: &str, arg: &dyn Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(at) = rest.find(['{', '}']) {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        if tail.starts_with("{{") || tail.starts_with("}}") {
            out.push_str(&tail[..1]);
            rest = &tail[2..];
            continue;
        }
        if let Some(stripped) = tail.strip_prefix('{')
            && let Some(close) = stripped.find('}')
        {
            let name = stripped[..close].split(':').next().unwrap_or("");
            match arg(name) {
                Some(value) => out.push_str(&value),
                None => out.push_str(&tail[..close + 2]),
            }
            rest = &stripped[close + 1..];
            continue;
        }
        out.push_str(&tail[..1]);
        rest = &tail[1..];
    }
    out.push_str(rest);
    out
}
