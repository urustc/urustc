//! The definition compiler: a `macro_rules!` body to flat matcher
//! locations and template pieces.
//!
//! Each rule's matcher is parsed from the captured token forest into a
//! small scratch tree (reused across definitions), checked as rustc checks
//! it (`check_matcher_core` follow sets, then `check_lhs_no_empty_seq`),
//! and flattened into rustc's `MatcherLoc` layout. The template is
//! flattened directly into pieces whose metavariables are resolved to the
//! rule's dense variable IDs; a repetition records the distinct bound
//! variables anywhere inside it for the lockstep check. Nesting is bounded
//! (128 groups), so the checks recurse.

use super::{DefTok, Definition, Frag, Loc, Macros, Op, Rule, TPiece, Var};
use crate::diag::SourceError;
use crate::lexer::{Keyword, Punct, Span, TokenKind, keyword};
use crate::names::intern::NameId;
use crate::syntax::Capture;
use crate::tree::{self, Delim, Forest, NodeKind, Style};

/// The deepest group nesting inside one matcher or template.
pub(super) const NESTING_LIMIT: usize = 128;

const NONE: u32 = u32::MAX;

/// Records definition `name` over the rules from `rules_start`.
fn push_definition(macros: &mut Macros, span: Span, name: NameId, rules_start: u32) -> u32 {
    let def = macros.defs.len() as u32;
    macros.defs.push(Definition {
        span,
        name,
        rules: (rules_start, macros.rules.len() as u32),
    });
    def
}

mod msg {
    pub const NO_RULES: &str = "macro definition requires at least one rule";
    pub const MATCHER_GROUP: &str = "macro rule requires a delimited matcher";
    pub const ARROW: &str = "macro rule requires =>";
    pub const TEMPLATE_GROUP: &str = "macro rule requires a delimited template";
    pub const SEMICOLON: &str = "macro rules require semicolon separation";
    pub const COMMA: &str = "scoped macro rules require comma separation";
    pub const DECL_GROUP: &str = "expected macro delimiter group";
    pub const FOLLOW: &str = "token is forbidden after this macro fragment";
    pub const DUPLICATE: &str = "duplicate macro matcher variable";
    pub const EMPTY_REPEAT: &str = "empty macro repetition";
    pub const OPERATOR: &str = "expected macro repetition operator";
    pub const MISSING_FRAGMENT: &str = "matcher metavariable requires a fragment specifier";
    pub const NULLABLE: &str = "macro repetition can match empty input";
    pub const OPTIONAL_SEPARATOR: &str = "optional macro repetition cannot have a separator";
    pub const UNKNOWN_FRAGMENT: &str = "unknown macro fragment specifier";
    pub const DOLLAR: &str = "expected macro metavariable or repetition after $";
    pub const NESTING: &str = "macro definition nesting exceeds its limit";
    pub const EXPRESSION: &str = "invalid macro metavariable expression";
    pub const UNKNOWN_VAR: &str = "unknown macro metavariable in expression";
}

/// A matcher tree node (scratch).
#[derive(Clone, Copy, Debug)]
enum MNode {
    Token(DefTok),
    /// `$crate`.
    Crate,
    /// A fragment variable: its absolute index in [`Macros::vars`].
    Var {
        var: u32,
        frag: Frag,
        dollar: u32,
    },
    Group {
        open: DefTok,
        close: DefTok,
        items: (u32, u32),
    },
    /// A repetition; `vars` are absolute variable indices.
    Seq {
        items: (u32, u32),
        sep: Option<DefTok>,
        op: Op,
        dollar: u32,
        vars: (u32, u32),
    },
}

/// An open group while parsing a matcher or template.
struct Frame {
    /// The forest node where the group's children end.
    end: u32,
    /// The forest node where the enclosing group continues.
    resume: u32,
    /// The child stack base (matcher) or the repetition piece (template).
    base: u32,
    kind: FrameKind,
}

#[derive(Clone, Copy)]
enum FrameKind {
    Root,
    Group {
        open: DefTok,
        close: DefTok,
    },
    Seq {
        sep: Option<DefTok>,
        op: Op,
        dollar: u32,
        first_var: u32,
    },
}

/// A member of a FIRST or FOLLOW set: a matcher node, or an implicit
/// token (a delimiter or separator).
#[derive(Clone, Copy, Debug)]
enum Handle {
    Node(u32),
    Tok(DefTok),
}

#[derive(Clone, Debug, Default)]
struct TokenSet {
    tokens: Vec<Handle>,
    maybe_empty: bool,
}

impl TokenSet {
    fn empty() -> TokenSet {
        TokenSet {
            tokens: Vec::new(),
            maybe_empty: true,
        }
    }

    fn replace_with(&mut self, handle: Handle) {
        self.tokens.clear();
        self.tokens.push(handle);
        self.maybe_empty = false;
    }

    fn replace_with_irrelevant(&mut self) {
        self.tokens.clear();
        self.maybe_empty = false;
    }

    // rustc deduplicates these sets. A repeated member is only checked
    // again after its first occurrence, so the first diagnosed fragment is
    // the same without the quadratic membership test.
    fn add_one(&mut self, handle: Handle) {
        self.tokens.push(handle);
        self.maybe_empty = false;
    }

    fn add_one_maybe(&mut self, handle: Handle) {
        self.tokens.push(handle);
    }

    fn add_all(&mut self, other: &TokenSet) {
        self.tokens.extend_from_slice(&other.tokens);
        if !other.maybe_empty {
            self.maybe_empty = false;
        }
    }
}

/// What may follow a submatcher: rustc's eager FOLLOW set, kept as a
/// chain so that a repetition costs nothing until a fragment with a
/// restricted follow set needs the tokens.
#[derive(Clone, Copy)]
enum Follow<'a> {
    Empty,
    Close(DefTok),
    /// FIRST of the rest of an enclosing matcher (then its own follow),
    /// plus the separator of the repetition being checked.
    Suffix {
        items: &'a [u32],
        outer: &'a Follow<'a>,
        sep: Option<DefTok>,
    },
}

/// Scratch state reused for every definition of a crate.
#[derive(Default)]
pub(super) struct Compiler {
    nodes: Vec<MNode>,
    items: Vec<u32>,
    stack: Vec<u32>,
    frames: Vec<Frame>,
    /// The FIRST set of each repetition's contents, by node.
    seq_first: Vec<TokenSet>,
    /// Per name: the rule stamp and the absolute variable bound to it.
    bound: Vec<(u32, u32)>,
    stamp: u32,
    /// Per rule-local variable: the repetition stamp that listed it.
    listed: Vec<u32>,
    list_stamp: u32,
    /// The edition of the definitions being compiled (PA34).
    pub edition: crate::edition::Edition,
    /// The `$` of each pre-2021 `pat` variable a `|` may follow, in
    /// check order (rustc's `rust_2021_incompatible_or_patterns`).
    pub or_patterns: Vec<u32>,
}

impl Compiler {
    /// Compiles and checks the definition `name` at `span` whose body is
    /// `capture`, returning its ID.
    pub fn compile(
        &mut self,
        macros: &mut Macros,
        span: Span,
        name: NameId,
        capture: &Capture,
    ) -> Result<u32, SourceError> {
        let forest = &capture.forest;
        let body = forest.children(0);
        let rules_start = macros.rules.len() as u32;
        let mut id = body.start;
        if id == body.end {
            return Err(SourceError::new(span.lo, msg::NO_RULES));
        }
        loop {
            let matcher = id;
            if forest.node(matcher).group().is_none() {
                return Err(SourceError::new(forest.offset(matcher), msg::MATCHER_GROUP));
            }
            let (rule_vars, duplicate) = self.rule_matcher(macros, forest, matcher)?;
            id = forest.node(matcher).after;
            if !forest.is_punct_in(id, &body, Punct::FatArrow) {
                return Err(SourceError::new(forest.offset(id), msg::ARROW));
            }
            id += 1;
            if id >= body.end || forest.node(id).group().is_none() {
                return Err(SourceError::new(forest.offset(id), msg::TEMPLATE_GROUP));
            }
            self.rule_template(macros, forest, id, rule_vars, duplicate)?;
            id = forest.node(id).after;
            if id == body.end {
                break;
            }
            if !forest.node(id).is_punct(Punct::Semi) {
                return Err(SourceError::new(forest.offset(id), msg::SEMICOLON));
            }
            id += 1;
            if id == body.end {
                break;
            }
        }
        Ok(push_definition(macros, span, name, rules_start))
    }

    /// Compiles a `macro` item (PA31 `decl_macro`): the single rule
    /// `params` and `body`, or `body`'s comma-separated rules (the
    /// reference's messages; an empty rule list reports at offset 0, as
    /// the reference's separate definition unit does).
    pub fn compile_decl(
        &mut self,
        macros: &mut Macros,
        span: Span,
        name: NameId,
        params: Option<&Capture>,
        body: &Capture,
    ) -> Result<u32, SourceError> {
        let rules_start = macros.rules.len() as u32;
        if let Some(params) = params {
            let (rule_vars, duplicate) = self.rule_matcher(macros, &params.forest, 0)?;
            self.rule_template(macros, &body.forest, 0, rule_vars, duplicate)?;
            return Ok(push_definition(macros, span, name, rules_start));
        }
        let forest = &body.forest;
        let rules = forest.children(0);
        // A missing part at the end reports past the closing brace.
        let at = |id: u32| {
            if id >= rules.end {
                body.span.hi
            } else {
                forest.offset(id)
            }
        };
        let mut id = rules.start;
        if id == rules.end {
            return Err(SourceError::new(0, msg::NO_RULES));
        }
        while id != rules.end {
            if forest.node(id).group().is_none() {
                return Err(SourceError::new(at(id), msg::DECL_GROUP));
            }
            let (rule_vars, duplicate) = self.rule_matcher(macros, forest, id)?;
            id = forest.node(id).after;
            if !forest.is_punct_in(id, &rules, Punct::FatArrow) {
                return Err(SourceError::new(at(id), msg::ARROW));
            }
            id += 1;
            if id >= rules.end || forest.node(id).group().is_none() {
                return Err(SourceError::new(at(id), msg::DECL_GROUP));
            }
            self.rule_template(macros, forest, id, rule_vars, duplicate)?;
            id = forest.node(id).after;
            if id != rules.end {
                if !forest.node(id).is_punct(Punct::Comma) {
                    return Err(SourceError::new(forest.offset(id), msg::COMMA));
                }
                id += 1;
            }
        }
        Ok(push_definition(macros, span, name, rules_start))
    }

    /// Parses and checks rule matcher `matcher`: its first variable and
    /// the offset of its first duplicate variable name, or `NONE`.
    fn rule_matcher(
        &mut self,
        macros: &mut Macros,
        forest: &Forest,
        matcher: u32,
    ) -> Result<(u32, u32), SourceError> {
        self.stamp += 1;
        let rule_vars = macros.vars.len() as u32;
        let duplicate = self.parse_matcher(macros, forest, matcher)?;
        self.check_follow(&macros.text)?;
        self.check_nullable()?;
        Ok((rule_vars, duplicate))
    }

    /// Flattens the parsed matcher, parses template group `template` and
    /// records the rule.
    fn rule_template(
        &mut self,
        macros: &mut Macros,
        forest: &Forest,
        template: u32,
        rule_vars: u32,
        duplicate: u32,
    ) -> Result<(), SourceError> {
        let locs_start = macros.locs.len() as u32;
        self.flatten_matcher(macros, rule_vars);
        let template_start = macros.template.len() as u32;
        self.parse_template(macros, forest, template, rule_vars)?;
        if duplicate != NONE {
            return Err(SourceError::new(duplicate, msg::DUPLICATE));
        }
        macros.rules.push(Rule {
            matcher: (locs_start, macros.locs.len() as u32),
            vars: (rule_vars, macros.vars.len() as u32),
            template: (template_start, macros.template.len() as u32),
        });
        Ok(())
    }

    /// Parses the matcher group `group` into the scratch tree (the last
    /// node is the root group) and declares its variables. Returns the
    /// offset of the first duplicate variable name, or `NONE`.
    fn parse_matcher(
        &mut self,
        macros: &mut Macros,
        forest: &Forest,
        group: u32,
    ) -> Result<u32, SourceError> {
        self.nodes.clear();
        self.items.clear();
        self.stack.clear();
        self.frames.clear();
        let mut duplicate = NONE;
        let children = forest.children(group);
        self.frames.push(Frame {
            end: children.end,
            resume: children.end,
            base: 0,
            kind: FrameKind::Root,
        });
        let mut id = children.start;
        let mut seq_depth = 0u32;
        loop {
            let end = self.frames.last().expect("an open matcher group").end;
            if id == end {
                let frame = self.frames.pop().expect("an open matcher group");
                let base = frame.base as usize;
                let lo = self.items.len() as u32;
                self.items.extend_from_slice(&self.stack[base..]);
                self.stack.truncate(base);
                let items = (lo, self.items.len() as u32);
                let node = match frame.kind {
                    FrameKind::Root => MNode::Group {
                        open: delim_tok(forest, group, true),
                        close: delim_tok(forest, group, false),
                        items,
                    },
                    FrameKind::Group { open, close } => MNode::Group { open, close, items },
                    FrameKind::Seq {
                        sep,
                        op,
                        dollar,
                        first_var,
                    } => {
                        seq_depth -= 1;
                        MNode::Seq {
                            items,
                            sep,
                            op,
                            dollar,
                            vars: (first_var, macros.vars.len() as u32),
                        }
                    }
                };
                self.push_node(node);
                if self.frames.is_empty() {
                    return Ok(duplicate);
                }
                id = frame.resume;
                continue;
            }
            let node = *forest.node(id);
            match node.kind {
                NodeKind::Group(_) => {
                    let kind = FrameKind::Group {
                        open: delim_tok(forest, id, true),
                        close: delim_tok(forest, id, false),
                    };
                    self.open_frame(forest, id, node.after, node.after, kind)?;
                    id += 1;
                }
                NodeKind::Token(TokenKind::Punct(Punct::Dollar)) if id + 1 < end => {
                    let next = *forest.node(id + 1);
                    match next.kind {
                        NodeKind::Group(Delim::Paren) => {
                            let (sep, op, resume) =
                                repetition_op(forest, next.after, end, node.span.lo)?;
                            let kind = FrameKind::Seq {
                                sep,
                                op,
                                dollar: node.span.lo,
                                first_var: macros.vars.len() as u32,
                            };
                            self.open_frame(forest, id, next.after, resume, kind)?;
                            seq_depth += 1;
                            id += 2;
                        }
                        NodeKind::Token(TokenKind::Ident) if is_crate(&macros.text, next.span) => {
                            self.push_node(MNode::Crate);
                            id += 2;
                        }
                        NodeKind::Token(TokenKind::Ident | TokenKind::RawIdent) => {
                            let frag =
                                fragment_spec(forest, &macros.text, id + 1, end, self.edition)?;
                            let name = macros.names.intern_ident(&macros.text[next.span.range()]);
                            let var = macros.vars.len() as u32;
                            macros.vars.push(Var {
                                name,
                                frag,
                                depth: seq_depth,
                            });
                            if self.bind(name, var) && duplicate == NONE {
                                duplicate = next.span.lo;
                            }
                            self.push_node(MNode::Var {
                                var,
                                frag,
                                dollar: node.span.lo,
                            });
                            id += 4;
                        }
                        _ => return Err(SourceError::new(next.span.lo, msg::DOLLAR)),
                    }
                }
                NodeKind::Token(kind) => {
                    self.push_node(MNode::Token(DefTok {
                        kind,
                        span: node.span,
                    }));
                    id += 1;
                }
            }
        }
    }

    fn open_frame(
        &mut self,
        forest: &Forest,
        id: u32,
        end: u32,
        resume: u32,
        kind: FrameKind,
    ) -> Result<(), SourceError> {
        if self.frames.len() > NESTING_LIMIT {
            return Err(SourceError::new(forest.offset(id), msg::NESTING));
        }
        self.frames.push(Frame {
            end,
            resume,
            base: self.stack.len() as u32,
            kind,
        });
        Ok(())
    }

    fn push_node(&mut self, node: MNode) {
        self.stack.push(self.nodes.len() as u32);
        self.nodes.push(node);
    }

    /// Binds `name` to the variable `var`; returns whether the rule
    /// already bound it.
    fn bind(&mut self, name: NameId, var: u32) -> bool {
        let slot = name.0 as usize;
        if self.bound.len() <= slot {
            self.bound.resize(slot + 1, (0, 0));
        }
        if self.bound[slot].0 == self.stamp {
            return true;
        }
        self.bound[slot] = (self.stamp, var);
        false
    }

    /// The absolute variable bound to `name` by the current rule.
    fn lookup(&self, name: NameId) -> Option<u32> {
        match self.bound.get(name.0 as usize) {
            Some(&(stamp, var)) if stamp == self.stamp => Some(var),
            _ => None,
        }
    }

    fn root_items(&self) -> (u32, u32) {
        match self.nodes.last() {
            Some(&MNode::Group { items, .. }) => items,
            _ => unreachable!("the matcher root is a group"),
        }
    }

    fn list(&self, items: (u32, u32)) -> &[u32] {
        &self.items[items.0 as usize..items.1 as usize]
    }

    // ----- follow sets (rustc `check_matcher`) -----

    fn check_follow(&mut self, text: &str) -> Result<(), SourceError> {
        self.seq_first.clear();
        self.seq_first
            .resize_with(self.nodes.len(), TokenSet::default);
        let root = self.root_items();
        self.build_first(root);
        let mut or_patterns = std::mem::take(&mut self.or_patterns);
        let checked = self.check_core(text, self.list(root), &Follow::Empty, &mut or_patterns);
        self.or_patterns = or_patterns;
        checked.map(|_| ())
    }

    /// rustc `FirstSets::build_recur`: the FIRST set of `items`, recording
    /// every repetition's contents on the way.
    fn build_first(&mut self, items: (u32, u32)) -> TokenSet {
        let mut first = TokenSet::empty();
        for at in (items.0..items.1).rev() {
            let n = self.items[at as usize];
            match self.nodes[n as usize] {
                MNode::Token(_) | MNode::Crate | MNode::Var { .. } => {
                    first.replace_with(Handle::Node(n));
                }
                MNode::Group { open, items, .. } => {
                    self.build_first(items);
                    first.replace_with(Handle::Tok(open));
                }
                MNode::Seq { items, sep, op, .. } => {
                    let sub = self.build_first(items);
                    if let (Some(sep), true) = (sep, sub.maybe_empty) {
                        first.add_one_maybe(Handle::Tok(sep));
                    }
                    if sub.maybe_empty || op != Op::OneOrMore {
                        first.tokens.extend_from_slice(&sub.tokens);
                        first.maybe_empty = true;
                    } else {
                        first = sub.clone();
                    }
                    self.seq_first[n as usize] = sub;
                }
            }
        }
        first
    }

    /// rustc `FirstSets::first`: scans forward until a member cannot be
    /// empty.
    fn first(&self, items: &[u32]) -> TokenSet {
        let mut first = TokenSet::empty();
        for &n in items {
            match self.nodes[n as usize] {
                MNode::Token(_) | MNode::Crate | MNode::Var { .. } => {
                    first.add_one(Handle::Node(n));
                    return first;
                }
                MNode::Group { open, .. } => {
                    first.add_one(Handle::Tok(open));
                    return first;
                }
                MNode::Seq { sep, op, .. } => {
                    let sub = &self.seq_first[n as usize];
                    if let (Some(sep), true) = (sep, sub.maybe_empty) {
                        first.add_one_maybe(Handle::Tok(sep));
                    }
                    first.add_all(sub);
                    if sub.maybe_empty || op != Op::OneOrMore {
                        first.maybe_empty = true;
                    } else {
                        return first;
                    }
                }
            }
        }
        first
    }

    fn materialize(&self, follow: &Follow<'_>) -> TokenSet {
        match *follow {
            Follow::Empty => TokenSet::empty(),
            Follow::Close(tok) => TokenSet {
                tokens: vec![Handle::Tok(tok)],
                maybe_empty: false,
            },
            Follow::Suffix { items, outer, sep } => {
                let mut set = self.suffix_first(items, outer);
                if let Some(sep) = sep {
                    set.add_one_maybe(Handle::Tok(sep));
                }
                set
            }
        }
    }

    fn suffix_first(&self, suffix: &[u32], follow: &Follow<'_>) -> TokenSet {
        let mut set = self.first(suffix);
        if set.maybe_empty {
            set.add_all(&self.materialize(follow));
        }
        set
    }

    /// rustc `check_matcher_core`: checks that every fragment in `items`
    /// may be followed by what follows it; returns the fragments that may
    /// end `items`. Records the [`Compiler::or_patterns`] sites in
    /// `or_patterns`.
    fn check_core(
        &self,
        text: &str,
        items: &[u32],
        follow: &Follow<'_>,
        or_patterns: &mut Vec<u32>,
    ) -> Result<TokenSet, SourceError> {
        let mut last = TokenSet::empty();
        for (i, &n) in items.iter().enumerate() {
            let suffix = &items[i + 1..];
            match self.nodes[n as usize] {
                MNode::Token(_) | MNode::Crate => {
                    last.replace_with_irrelevant();
                    continue;
                }
                MNode::Var { frag, .. } => {
                    if followed_by_any(frag) {
                        last.replace_with_irrelevant();
                        continue;
                    }
                    last.replace_with(Handle::Node(n));
                }
                MNode::Group { close, items, .. } => {
                    self.check_core(text, self.list(items), &Follow::Close(close), or_patterns)?;
                    last.replace_with_irrelevant();
                    continue;
                }
                MNode::Seq { items, sep, .. } => {
                    let inner = Follow::Suffix {
                        items: suffix,
                        outer: follow,
                        sep,
                    };
                    let next = self.check_core(text, self.list(items), &inner, or_patterns)?;
                    if next.maybe_empty {
                        last.add_all(&next);
                    } else {
                        last = next;
                    }
                    continue;
                }
            }
            let suffix_first = self.suffix_first(suffix, follow);
            for &handle in &last.tokens {
                let Handle::Node(n) = handle else { continue };
                let MNode::Var { frag, dollar, .. } = self.nodes[n as usize] else {
                    continue;
                };
                // rustc lints the pre-2021 `pat` a `|` may follow
                // before checking its follow set, once per pair.
                if frag == Frag::PatInferred {
                    for &next in &suffix_first.tokens {
                        if self.is_or(next) {
                            or_patterns.push(dollar);
                        }
                    }
                }
                if !suffix_first
                    .tokens
                    .iter()
                    .all(|&next| self.is_in_follow(text, next, frag))
                {
                    return Err(SourceError::new(dollar, msg::FOLLOW));
                }
            }
        }
        Ok(last)
    }

    /// Whether FOLLOW member `next` is the `|` token.
    fn is_or(&self, next: Handle) -> bool {
        let tok = match next {
            Handle::Tok(tok) => tok,
            Handle::Node(n) => match self.nodes[n as usize] {
                MNode::Token(tok) => tok,
                _ => return false,
            },
        };
        tok.kind == TokenKind::Punct(Punct::Or)
    }

    /// rustc `is_in_follow`.
    fn is_in_follow(&self, text: &str, next: Handle, frag: Frag) -> bool {
        let tok = match next {
            Handle::Tok(tok) => FollowTok::Token(tok),
            Handle::Node(n) => match self.nodes[n as usize] {
                MNode::Token(tok) => FollowTok::Token(tok),
                MNode::Crate => FollowTok::Crate,
                MNode::Var { frag, .. } => FollowTok::Var(frag),
                MNode::Group { .. } | MNode::Seq { .. } => {
                    unreachable!("groups enter follow sets as delimiters")
                }
            },
        };
        let (punct, kw) = match tok {
            FollowTok::Token(tok) => match tok.kind {
                TokenKind::Punct(punct) => (Some(punct), None),
                TokenKind::Ident => (None, keyword(text[tok.span.range()].as_bytes())),
                _ => (None, None),
            },
            _ => (None, None),
        };
        if matches!(
            punct,
            Some(Punct::CloseParen | Punct::CloseBracket | Punct::CloseBrace)
        ) {
            return true;
        }
        match frag {
            Frag::Item
            | Frag::Block
            | Frag::Ident
            | Frag::Lifetime
            | Frag::Literal
            | Frag::Meta
            | Frag::Tt => true,
            Frag::Stmt | Frag::Expr | Frag::Expr2021 | Frag::ExprInferred => {
                matches!(punct, Some(Punct::FatArrow | Punct::Comma | Punct::Semi))
            }
            Frag::PatParam | Frag::PatInferred => {
                matches!(
                    punct,
                    Some(Punct::FatArrow | Punct::Comma | Punct::Eq | Punct::Or)
                ) || matches!(kw, Some(Keyword::If | Keyword::In))
            }
            Frag::Pat => {
                matches!(punct, Some(Punct::FatArrow | Punct::Comma | Punct::Eq))
                    || matches!(kw, Some(Keyword::If | Keyword::In))
            }
            Frag::Path | Frag::Ty => {
                matches!(
                    punct,
                    Some(
                        Punct::OpenBrace
                            | Punct::OpenBracket
                            | Punct::Comma
                            | Punct::FatArrow
                            | Punct::Colon
                            | Punct::Eq
                            | Punct::Gt
                            | Punct::Shr
                            | Punct::Semi
                            | Punct::Or
                    )
                ) || matches!(kw, Some(Keyword::As | Keyword::Where))
                    || matches!(tok, FollowTok::Var(Frag::Block))
            }
            Frag::Vis => match tok {
                FollowTok::Var(frag) => matches!(frag, Frag::Ident | Frag::Ty | Frag::Path),
                // `$crate` is an identifier other than `priv`.
                FollowTok::Crate => true,
                FollowTok::Token(tok) => match tok.kind {
                    TokenKind::Punct(Punct::Comma) | TokenKind::RawIdent => true,
                    TokenKind::Ident => kw != Some(Keyword::Priv),
                    TokenKind::Lifetime | TokenKind::RawLifetime => true,
                    TokenKind::Punct(punct) => punct_can_begin_type(punct),
                    _ => false,
                },
            },
        }
    }

    // ----- empty repetitions (rustc `check_lhs_no_empty_seq`) -----

    fn check_nullable(&self) -> Result<(), SourceError> {
        self.check_nullable_in(self.root_items())
    }

    fn check_nullable_in(&self, items: (u32, u32)) -> Result<(), SourceError> {
        for &n in self.list(items) {
            match self.nodes[n as usize] {
                MNode::Group { items, .. } => self.check_nullable_in(items)?,
                MNode::Seq {
                    items, sep, dollar, ..
                } => {
                    if sep.is_none() && self.is_empty_tree(items) {
                        let message = if items.0 == items.1 {
                            msg::EMPTY_REPEAT
                        } else {
                            msg::NULLABLE
                        };
                        return Err(SourceError::new(dollar, message));
                    }
                    self.check_nullable_in(items)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// rustc `is_empty_token_tree` for a repetition without separator.
    fn is_empty_tree(&self, items: (u32, u32)) -> bool {
        self.list(items)
            .iter()
            .all(|&n| match self.nodes[n as usize] {
                MNode::Var { frag, .. } => frag == Frag::Vis,
                MNode::Token(tok) => is_doc(tok.kind),
                MNode::Seq { op, .. } => op != Op::OneOrMore,
                _ => false,
            })
    }

    // ----- flat layouts -----

    /// rustc `compute_locs`, with rule-relative location indices.
    fn flatten_matcher(&self, macros: &mut Macros, rule_vars: u32) {
        let start = macros.locs.len();
        self.flatten_items(macros, start, rule_vars, self.root_items(), 0);
        macros.locs.push(Loc::Eof);
    }

    fn flatten_items(
        &self,
        macros: &mut Macros,
        start: usize,
        rule_vars: u32,
        items: (u32, u32),
        depth: u32,
    ) {
        for &n in self.list(items) {
            match self.nodes[n as usize] {
                MNode::Token(tok) => macros.locs.push(if is_doc(tok.kind) {
                    Loc::Doc
                } else {
                    Loc::Token(tok)
                }),
                MNode::Crate => macros.locs.push(Loc::Crate),
                MNode::Var { var, .. } => macros.locs.push(Loc::Var(var - rule_vars)),
                MNode::Group { open, close, items } => {
                    macros.locs.push(Loc::Token(open));
                    self.flatten_items(macros, start, rule_vars, items, depth);
                    macros.locs.push(Loc::Token(close));
                }
                MNode::Seq {
                    items,
                    sep,
                    op,
                    vars,
                    ..
                } => {
                    let at = macros.locs.len();
                    macros.locs.push(Loc::Eof);
                    let first = (at + 1 - start) as u32;
                    self.flatten_items(macros, start, rule_vars, items, depth + 1);
                    match sep {
                        Some(sep) => {
                            macros.locs.push(Loc::Sep(sep));
                            macros.locs.push(Loc::AfterSep { first });
                        }
                        None => macros.locs.push(Loc::EndNoSep { op, first }),
                    }
                    macros.locs[at] = Loc::Seq {
                        op,
                        after: (macros.locs.len() - start) as u32,
                        vars: (vars.0 - rule_vars, vars.1 - rule_vars),
                        depth,
                    };
                }
            }
        }
    }

    /// Flattens the template group `group` into pieces, resolving
    /// metavariables against the current rule.
    fn parse_template(
        &mut self,
        macros: &mut Macros,
        forest: &Forest,
        group: u32,
        rule_vars: u32,
    ) -> Result<(), SourceError> {
        self.frames.clear();
        let children = forest.children(group);
        self.frames.push(Frame {
            end: children.end,
            resume: children.end,
            base: NONE,
            kind: FrameKind::Root,
        });
        let mut id = children.start;
        loop {
            let end = self.frames.last().expect("an open template group").end;
            if id == end {
                let frame = self.frames.pop().expect("an open template group");
                match frame.kind {
                    FrameKind::Root => return Ok(()),
                    FrameKind::Group { close, .. } => macros.template.push(TPiece::Token(close)),
                    FrameKind::Seq { sep, op, .. } => {
                        let at = frame.base as usize;
                        let vars = self.list_vars(macros, at + 1, rule_vars);
                        macros.template[at] = TPiece::Seq {
                            end: macros.template.len() as u32,
                            sep,
                            op,
                            vars,
                        };
                    }
                }
                id = frame.resume;
                continue;
            }
            let node = *forest.node(id);
            match node.kind {
                NodeKind::Group(_) => {
                    let open = delim_tok(forest, id, true);
                    let close = delim_tok(forest, id, false);
                    macros.template.push(TPiece::Token(open));
                    self.open_frame(
                        forest,
                        id,
                        node.after,
                        node.after,
                        FrameKind::Group { open, close },
                    )?;
                    id += 1;
                }
                NodeKind::Token(TokenKind::Punct(Punct::Dollar)) if id + 1 < end => {
                    let next = *forest.node(id + 1);
                    match next.kind {
                        NodeKind::Group(Delim::Paren) => {
                            let (sep, op, resume) =
                                repetition_op(forest, next.after, end, node.span.lo)?;
                            let kind = FrameKind::Seq {
                                sep,
                                op,
                                dollar: node.span.lo,
                                first_var: 0,
                            };
                            self.open_frame(forest, id, next.after, resume, kind)?;
                            self.frames.last_mut().expect("the open repetition").base =
                                macros.template.len() as u32;
                            macros.template.push(TPiece::Crate(Span { lo: 0, hi: 0 }));
                            id += 2;
                        }
                        NodeKind::Group(Delim::Brace) => {
                            let span = Span {
                                lo: node.span.lo,
                                hi: next.span.hi,
                            };
                            let piece =
                                self.metavar_expr(macros, forest, id + 1, rule_vars, span)?;
                            macros.template.push(piece);
                            id = next.after;
                        }
                        NodeKind::Token(TokenKind::Ident) if is_crate(&macros.text, next.span) => {
                            macros.template.push(TPiece::Crate(Span {
                                lo: node.span.lo,
                                hi: next.span.hi,
                            }));
                            id += 2;
                        }
                        NodeKind::Token(kind @ (TokenKind::Ident | TokenKind::RawIdent)) => {
                            let name = macros.names.intern_ident(&macros.text[next.span.range()]);
                            match self.lookup(name) {
                                Some(var) => macros.template.push(TPiece::Var {
                                    var: var - rule_vars,
                                    span: Span {
                                        lo: node.span.lo,
                                        hi: next.span.hi,
                                    },
                                }),
                                None => {
                                    macros.template.push(TPiece::Token(DefTok {
                                        kind: TokenKind::Punct(Punct::Dollar),
                                        span: node.span,
                                    }));
                                    macros.template.push(TPiece::Token(DefTok {
                                        kind,
                                        span: next.span,
                                    }));
                                }
                            }
                            id += 2;
                        }
                        _ => return Err(SourceError::new(next.span.lo, msg::DOLLAR)),
                    }
                }
                NodeKind::Token(kind) => {
                    macros
                        .template
                        .push(match tree::doc_comment(kind, node.span) {
                            Some((style, body)) => TPiece::Doc {
                                inner: style == Style::Inner,
                                body,
                            },
                            None => TPiece::Token(DefTok {
                                kind,
                                span: node.span,
                            }),
                        });
                    id += 1;
                }
            }
        }
    }

    /// The metavariable expression of brace group `group` (`${..}`,
    /// rustc's `MetaVarExpr::parse`): `concat`, `count`, `ignore`,
    /// `index` or `len` with its parenthesized arguments.
    fn metavar_expr(
        &mut self,
        macros: &mut Macros,
        forest: &Forest,
        group: u32,
        rule_vars: u32,
        span: Span,
    ) -> Result<TPiece, SourceError> {
        let invalid = |at: u32| SourceError::new(forest.offset(at), msg::EXPRESSION);
        let children = forest.children(group);
        let name = children.start;
        let args = name + 1;
        let ident = match forest.node(name).kind {
            NodeKind::Token(TokenKind::Ident) if name < children.end => {
                &macros.text[forest.node(name).span.range()]
            }
            _ => return Err(invalid(name)),
        };
        if args >= children.end
            || forest.node(args).kind != NodeKind::Group(Delim::Paren)
            || forest.node(args).after != children.end
        {
            return Err(invalid(args));
        }
        let inner = forest.children(args);
        // `$NAME` at `at`: its variable and the node after it.
        let var_at =
            |this: &Self, macros: &mut Macros, at: u32| -> Result<(u32, u32), SourceError> {
                if at + 1 >= inner.end || !forest.node(at).is_punct(Punct::Dollar) {
                    return Err(invalid(at));
                }
                let node = forest.node(at + 1);
                if !matches!(
                    node.kind,
                    NodeKind::Token(TokenKind::Ident | TokenKind::RawIdent)
                ) {
                    return Err(invalid(at + 1));
                }
                let name = macros.names.intern_ident(&macros.text[node.span.range()]);
                match this.lookup(name) {
                    Some(var) => Ok((var - rule_vars, at + 2)),
                    None => Err(SourceError::new(node.span.lo, msg::UNKNOWN_VAR)),
                }
            };
        // An optional literal depth from `at` to the group's end.
        let depth_at = |macros: &Macros, at: u32| -> Result<u32, SourceError> {
            if at == inner.end {
                return Ok(0);
            }
            let node = forest.node(at);
            match node.kind {
                NodeKind::Token(TokenKind::Integer) if at + 1 == inner.end => macros.text
                    [node.span.range()]
                .parse::<u32>()
                .map_err(|_| invalid(at)),
                _ => Err(invalid(at)),
            }
        };
        match ident {
            "ignore" => {
                let (var, after) = var_at(self, macros, inner.start)?;
                if after != inner.end {
                    return Err(invalid(after));
                }
                Ok(TPiece::Ignore(var))
            }
            "index" | "len" => Ok(TPiece::Index {
                depth: depth_at(macros, inner.start)?,
                len: ident == "len",
                span,
            }),
            "count" => {
                let (var, after) = var_at(self, macros, inner.start)?;
                let depth = if after == inner.end {
                    0
                } else if forest.node(after).is_punct(Punct::Comma) {
                    depth_at(macros, after + 1)?
                } else {
                    return Err(invalid(after));
                };
                Ok(TPiece::Count { var, depth, span })
            }
            "concat" => {
                let first = macros.concat.len() as u32;
                let mut at = inner.start;
                while at < inner.end {
                    let node = *forest.node(at);
                    let elem = match node.kind {
                        NodeKind::Token(TokenKind::Punct(Punct::Dollar)) => {
                            let (var, after) = var_at(self, macros, at)?;
                            at = after;
                            super::ConcatElem::Var(var)
                        }
                        NodeKind::Token(TokenKind::Ident) => {
                            at += 1;
                            super::ConcatElem::Ident(node.span)
                        }
                        NodeKind::Token(TokenKind::Str) => {
                            at += 1;
                            super::ConcatElem::Str(node.span)
                        }
                        _ => return Err(invalid(at)),
                    };
                    macros.concat.push(elem);
                    if at < inner.end {
                        if !forest.node(at).is_punct(Punct::Comma) {
                            return Err(invalid(at));
                        }
                        at += 1;
                    }
                }
                if macros.concat.len() as u32 - first < 2 {
                    return Err(invalid(inner.start));
                }
                Ok(TPiece::Concat {
                    elems: (first, macros.concat.len() as u32),
                    span,
                })
            }
            _ => Err(invalid(name)),
        }
    }

    /// The distinct variables substituted anywhere in the pieces from
    /// `from` on, as a range of [`Macros::seq_vars`].
    fn list_vars(&mut self, macros: &mut Macros, from: usize, rule_vars: u32) -> (u32, u32) {
        self.list_stamp += 1;
        let count = (macros.vars.len() as u32 - rule_vars) as usize;
        if self.listed.len() < count {
            self.listed.resize(count, 0);
        }
        let Macros {
            template,
            seq_vars,
            concat,
            ..
        } = macros;
        let start = seq_vars.len() as u32;
        let mut list = |var: u32| {
            if self.listed[var as usize] != self.list_stamp {
                self.listed[var as usize] = self.list_stamp;
                seq_vars.push(var);
            }
        };
        // Metavariable expressions' variables constrain the repetition
        // too (rustc's `for_each_metavar`).
        for piece in &template[from..] {
            match *piece {
                TPiece::Var { var, .. } | TPiece::Ignore(var) | TPiece::Count { var, .. } => {
                    list(var)
                }
                TPiece::Concat { elems, .. } => {
                    for elem in &concat[elems.0 as usize..elems.1 as usize] {
                        if let super::ConcatElem::Var(var) = *elem {
                            list(var);
                        }
                    }
                }
                _ => {}
            }
        }
        (start, seq_vars.len() as u32)
    }
}

/// A member of a follow set, as `is_in_follow` sees it.
#[derive(Clone, Copy)]
enum FollowTok {
    Token(DefTok),
    Var(Frag),
    Crate,
}

fn is_doc(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::OuterLineDoc
            | TokenKind::InnerLineDoc
            | TokenKind::OuterBlockDoc
            | TokenKind::InnerBlockDoc
    )
}

/// rustc `can_begin_type` for punctuation.
pub(super) fn punct_can_begin_type(punct: Punct) -> bool {
    matches!(
        punct,
        Punct::OpenParen
            | Punct::OpenBracket
            | Punct::Not
            | Punct::Star
            | Punct::And
            | Punct::AndAnd
            | Punct::Question
            | Punct::Lt
            | Punct::Shl
            | Punct::PathSep
    )
}

/// The delimiter token at the start (`open`) or end of group `id`.
fn delim_tok(forest: &Forest, id: u32, open: bool) -> DefTok {
    let node = forest.node(id);
    let delim = node.group().expect("a delimited group");
    let punct = match (delim, open) {
        (Delim::Paren, true) => Punct::OpenParen,
        (Delim::Paren, false) => Punct::CloseParen,
        (Delim::Bracket, true) => Punct::OpenBracket,
        (Delim::Bracket, false) => Punct::CloseBracket,
        (Delim::Brace, true) => Punct::OpenBrace,
        (Delim::Brace, false) => Punct::CloseBrace,
    };
    let lo = if open { node.span.lo } else { node.span.hi - 1 };
    DefTok {
        kind: TokenKind::Punct(punct),
        span: Span { lo, hi: lo + 1 },
    }
}

fn is_crate(text: &str, span: Span) -> bool {
    &text[span.range()] == "crate"
}

fn op_of(node: &tree::Node) -> Option<Op> {
    match node.kind {
        NodeKind::Token(TokenKind::Punct(Punct::Star)) => Some(Op::ZeroOrMore),
        NodeKind::Token(TokenKind::Punct(Punct::Plus)) => Some(Op::OneOrMore),
        NodeKind::Token(TokenKind::Punct(Punct::Question)) => Some(Op::ZeroOrOne),
        _ => None,
    }
}

/// rustc `parse_sep_and_kleene_op` after a repetition group: the
/// separator, the operator and the node after them. `k` is the node after
/// the group and `end` ends the enclosing group. The operator is read
/// before the repetition's contents.
fn repetition_op(
    forest: &Forest,
    k: u32,
    end: u32,
    dollar: u32,
) -> Result<(Option<DefTok>, Op, u32), SourceError> {
    let op_at = |id: u32| (id < end).then(|| op_of(forest.node(id))).flatten();
    if let Some(op) = op_at(k) {
        return Ok((None, op, k + 1));
    }
    if k < end
        && let NodeKind::Token(kind) = forest.node(k).kind
    {
        let sep = DefTok {
            kind,
            span: forest.node(k).span,
        };
        return match op_at(k + 1) {
            Some(Op::ZeroOrOne) => Err(SourceError::new(dollar, msg::OPTIONAL_SEPARATOR)),
            Some(op) => Ok((Some(sep), op, k + 2)),
            None => Err(SourceError::new(forest.offset(k + 1), msg::OPERATOR)),
        };
    }
    Err(SourceError::new(forest.offset(k), msg::OPERATOR))
}

/// The fragment specifier of the metavariable whose name is node `name`
/// (`$NAME:FRAG`); `end` ends the enclosing group.
fn fragment_spec(
    forest: &Forest,
    text: &str,
    name: u32,
    end: u32,
    edition: crate::edition::Edition,
) -> Result<Frag, SourceError> {
    let missing = SourceError::new(forest.offset(name), msg::MISSING_FRAGMENT);
    let spec = name + 2;
    if spec >= end || !forest.node(name + 1).is_punct(Punct::Colon) {
        return Err(missing);
    }
    let node = forest.node(spec);
    let spelling = match node.kind {
        NodeKind::Token(TokenKind::Ident) => &text[node.span.range()],
        NodeKind::Token(TokenKind::RawIdent) => {
            &text[node.span.lo as usize + 2..node.span.hi as usize]
        }
        _ => return Err(missing),
    };
    Frag::from_name(spelling.as_bytes(), edition)
        .ok_or(SourceError::new(node.span.lo, msg::UNKNOWN_FRAGMENT))
}

/// rustc `frag_can_be_followed_by_any`.
fn followed_by_any(frag: Frag) -> bool {
    matches!(
        frag,
        Frag::Item
            | Frag::Block
            | Frag::Ident
            | Frag::Literal
            | Frag::Meta
            | Frag::Lifetime
            | Frag::Tt
    )
}
