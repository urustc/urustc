//! Macro matching (PA7): `macro_rules!` definitions, textual scope, rule
//! matching and one transcription step.
//!
//! The configured crate is walked once in grammar order on an explicit
//! stack. A definition is compiled when the walk reaches it ([`def`]): its
//! rules become flat matcher locations (rustc's `MatcherLoc` layout) and
//! flat template pieces over shared arenas, with dense variable IDs per
//! rule. It is then published in the innermost textual scope, which a
//! module or block ends by undoing its log. An invocation flattens its
//! captured forest into classified tokens ([`input`]), tries the rules in
//! order with a deduplicated NFA frontier ([`matcher`]), memoizing
//! fragment parses by kind and position, rebuilds the winning trace's
//! bindings as flat repetition instances, and transcribes the template
//! once ([`transcribe`]). Everything is typed; the text view ([`text`])
//! only renders it.

mod def;
mod input;
mod matcher;
mod text;
mod transcribe;

#[cfg(test)]
mod tests;

use std::io::Write;

use crate::cfg::Config;
use crate::diag::SourceError;
use crate::lexer::{Span, TokenKind};
use crate::names::intern::{Interner, NameId};
use crate::names::walk;
use crate::records::{EmitError, Records};
use crate::syntax::config::Configured;
use crate::syntax::{self, Ast, FragmentArena, FragmentRoot, ItemKind, Kind, NodeId};

/// A fragment specifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Frag {
    Block,
    Expr,
    Expr2021,
    Ident,
    Item,
    Lifetime,
    Literal,
    Meta,
    Pat,
    PatParam,
    Path,
    Stmt,
    Tt,
    Ty,
    Vis,
    /// `pat` before edition 2021: a `pat_param` (rustc's `PatParam {
    /// inferred: true }`; PA34).
    PatInferred,
    /// `expr` before edition 2024: an `expr_2021` (rustc's `Expr2021 {
    /// inferred: true }`; PA34).
    ExprInferred,
}

impl Frag {
    /// The fragment specifier `name` in a matcher of `edition`.
    pub fn from_name(name: &[u8], edition: crate::edition::Edition) -> Option<Frag> {
        Some(match name {
            b"block" => Frag::Block,
            b"expr" if !edition.at_least_2024() => Frag::ExprInferred,
            b"pat" if !edition.at_least_2021() => Frag::PatInferred,
            b"expr" => Frag::Expr,
            b"expr_2021" => Frag::Expr2021,
            b"ident" => Frag::Ident,
            b"item" => Frag::Item,
            b"lifetime" => Frag::Lifetime,
            b"literal" => Frag::Literal,
            b"meta" => Frag::Meta,
            b"pat" => Frag::Pat,
            b"pat_param" => Frag::PatParam,
            b"path" => Frag::Path,
            b"stmt" => Frag::Stmt,
            b"tt" => Frag::Tt,
            b"ty" => Frag::Ty,
            b"vis" => Frag::Vis,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Frag::Block => "block",
            Frag::Expr => "expr",
            Frag::Expr2021 => "expr_2021",
            Frag::Ident => "ident",
            Frag::Item => "item",
            Frag::Lifetime => "lifetime",
            Frag::Literal => "literal",
            Frag::Meta => "meta",
            Frag::Pat => "pat",
            Frag::PatParam => "pat_param",
            Frag::Path => "path",
            Frag::Stmt => "stmt",
            Frag::Tt => "tt",
            Frag::Ty => "ty",
            Frag::Vis => "vis",
            Frag::PatInferred => "pat",
            Frag::ExprInferred => "expr",
        }
    }

    /// The ordinary grammar fragment, or `None` for the transparent
    /// token-level fragments.
    pub fn grammar(self) -> Option<syntax::Fragment> {
        use syntax::Fragment as G;
        Some(match self {
            Frag::Block => G::Block,
            Frag::Expr | Frag::Expr2021 | Frag::ExprInferred => G::Expr,
            Frag::Item => G::Item,
            Frag::Literal => G::Literal,
            Frag::Meta => G::Meta,
            Frag::Pat => G::Pat,
            Frag::PatParam | Frag::PatInferred => G::PatParam,
            Frag::Path => G::Path,
            Frag::Stmt => G::Stmt,
            Frag::Ty => G::Ty,
            Frag::Vis => G::Vis,
            Frag::Ident | Frag::Lifetime | Frag::Tt => return None,
        })
    }

    /// Whether a substituted capture stays a token sequence rather than an
    /// opaque parsed fragment.
    pub fn is_transparent(self) -> bool {
        matches!(self, Frag::Ident | Frag::Lifetime | Frag::Tt)
    }
}

/// A repetition operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// `*`
    ZeroOrMore,
    /// `+`
    OneOrMore,
    /// `?`
    ZeroOrOne,
}

/// A literal token of a definition: its kind and source span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefTok {
    pub kind: TokenKind,
    pub span: Span,
}

/// One matcher location, as in rustc's flattened `MatcherLoc` matcher.
/// Location indices are relative to the rule's matcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loc {
    /// A literal token, including the delimiters of an inner group.
    Token(DefTok),
    /// `$crate`, which no source token matches.
    Crate,
    /// A documentation comment, which matching skips.
    Doc,
    /// The start of a repetition: `after` is the location past its end;
    /// `vars` are the rule-local variables declared inside it; `depth` is
    /// the number of repetitions around it.
    Seq {
        op: Op,
        after: u32,
        vars: (u32, u32),
        depth: u32,
    },
    /// The end of a repetition without a separator.
    EndNoSep { op: Op, first: u32 },
    /// The end of a repetition with a separator: the separator.
    Sep(DefTok),
    /// After a separator: the next iteration.
    AfterSep { first: u32 },
    /// A fragment variable (rule-local ID).
    Var(u32),
    /// The end of the matcher.
    Eof,
}

/// A matcher variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Var {
    pub name: NameId,
    pub frag: Frag,
    /// The number of repetitions around the declaration.
    pub depth: u32,
}

/// One template piece. Piece indices are absolute in the template arena.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TPiece {
    Token(DefTok),
    Doc {
        inner: bool,
        body: Span,
    },
    /// `$crate`, spelled at the span.
    Crate(Span),
    /// A bound variable (rule-local ID), written at `span` (`$x`).
    Var {
        var: u32,
        span: Span,
    },
    /// `${ignore($x)}`: the variable constrains its repetition and
    /// transcribes nothing.
    Ignore(u32),
    /// `${index(depth)}`, or `${len(depth)}` when `len`: the current
    /// iteration or iteration count of the repetition `depth` levels out,
    /// an integer spelled at `span`.
    Index {
        depth: u32,
        len: bool,
        span: Span,
    },
    /// `${count($x, depth)}`: the number of matches of a variable.
    Count {
        var: u32,
        depth: u32,
        span: Span,
    },
    /// `${concat(..)}`: one identifier of the elements
    /// [`Macros::concat`]`[elems.0..elems.1]`.
    Concat {
        elems: (u32, u32),
        span: Span,
    },
    /// A repetition whose body is the pieces up to `end`; `vars` is the
    /// range of [`Macros::seq_vars`] naming the distinct bound variables
    /// anywhere inside it.
    Seq {
        end: u32,
        sep: Option<DefTok>,
        op: Op,
        vars: (u32, u32),
    },
}

/// One element of a `${concat(..)}` metavariable expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConcatElem {
    /// An identifier, spelled at the span.
    Ident(Span),
    /// A string literal, whose value is its contents at the span.
    Str(Span),
    /// A bound variable (rule-local ID).
    Var(u32),
}

/// One rule: ranges of the matcher, variable and template arenas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub matcher: (u32, u32),
    pub vars: (u32, u32),
    pub template: (u32, u32),
}

/// A compiled definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    pub span: Span,
    pub name: NameId,
    pub rules: (u32, u32),
}

/// A position in an invocation's flat tokens: a token index and a byte
/// offset inside a compound token that a fragment split.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pos {
    pub index: u32,
    pub offset: u32,
}

/// Where a capture's spelling lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spelling {
    /// A slice of the source text.
    Source(u32, u32),
    /// A slice of [`Macros::images`]: the capture's tokens separated by
    /// spaces, allocated only when it holds generated documentation
    /// tokens.
    Image(u32, u32),
}

/// One memoized fragment capture. Its boundary tokens, which may be the
/// rest of a split compound token, follow from its positions while its
/// invocation's tokens exist, so the retained record does not store them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capture {
    pub frag: Frag,
    pub start: Pos,
    pub end: Pos,
    pub spelling: Spelling,
    pub nodes: u32,
    /// The parsed syntax in [`Macros::fragments`]; transparent fragments
    /// have none.
    pub root: FragmentRoot,
    /// Where the parsed syntax's spans start: the spelling of the parse
    /// that produced it.
    pub base: u32,
    /// A forwarded opaque fragment (PA8): it shares an earlier capture's
    /// syntax instead of parsing.
    pub forwarded: bool,
}

/// Whose syntax a transcribed token is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Definition,
    Invocation,
}

/// One transcription piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A token; its spelling is `span` of [`Macros::text`].
    Token {
        origin: Origin,
        kind: TokenKind,
        span: Span,
    },
    /// An opaque parsed fragment, by invocation-local capture ID.
    Opaque(u32),
    /// `$crate` of the invocation's definition, spelled at the span.
    Crate(Span),
    /// A template documentation comment awaiting expansion.
    Doc { inner: bool, body: Span },
    /// A token a metavariable expression (or a synthesized builtin)
    /// generated: its [`Macros::generated`] record. The side table keeps
    /// the piece at 12 bytes; generated tokens are rare.
    Generated { kind: TokenKind, token: u32 },
}

/// A generated token's spelling, `image` of [`Macros::images`], and the
/// span of the expression (or definition) that wrote it. An invocation
/// token is written at `span` of the invocation's file, in that site's
/// hygiene context (a `format_args!` capture, PA32).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GenToken {
    pub image: (u32, u32),
    pub span: Span,
    pub invocation: bool,
}

impl Macros {
    /// Appends a generated token spelled `text`, written at `span`.
    pub fn push_generated(&mut self, kind: TokenKind, span: Span, text: &str) {
        self.push_spelled(kind, span, text, false);
    }

    /// Appends a generated token spelled `text`, written at `span` of the
    /// definition or (with `invocation`) of the invocation.
    pub fn push_spelled(&mut self, kind: TokenKind, span: Span, text: &str, invocation: bool) {
        let lo = self.images.len() as u32;
        self.images.push_str(text);
        let token = self.generated.len() as u32;
        self.generated.push(GenToken {
            image: (lo, self.images.len() as u32),
            span,
            invocation,
        });
        self.pieces.push(Piece::Generated { kind, token });
    }
}

/// One matched invocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation {
    pub span: Span,
    pub def: u32,
    /// The rule index within the definition.
    pub rule: u32,
    /// Its captures in [`Macros::captures`], by first demand.
    pub captures: (u32, u32),
    pub pieces: (u32, u32),
    pub parser_calls: u32,
}

/// The macro facts of a crate.
pub struct Macros {
    /// The normalized source followed by the spelling image of generated
    /// documentation tokens; `src_len` bytes are source.
    pub text: String,
    pub src_len: usize,
    pub names: Interner,
    pub defs: Vec<Definition>,
    pub rules: Vec<Rule>,
    pub locs: Vec<Loc>,
    pub vars: Vec<Var>,
    pub template: Vec<TPiece>,
    /// The elements of the templates' `${concat(..)}` expressions.
    pub concat: Vec<ConcatElem>,
    pub seq_vars: Vec<u32>,
    pub invocations: Vec<Invocation>,
    pub captures: Vec<Capture>,
    pub pieces: Vec<Piece>,
    pub images: String,
    /// The source span of each token an image spelling copies, by its
    /// offset in [`Macros::images`]: where the image's tokens came from.
    pub image_spans: Vec<(u32, Span)>,
    /// The generated tokens' records ([`Piece::Generated`]).
    pub generated: Vec<GenToken>,
    /// The syntax of every parsed fragment.
    pub fragments: FragmentArena,
    /// The opaque tokens of the text being matched (PA8), by offset.
    pub opaques: Vec<syntax::generated::OpaqueRef>,
    /// The text of the unit that defines the macro being expanded, while
    /// it differs from the invocation's unit (PA8): definition spans index
    /// this text, invocation spans index [`Macros::text`].
    pub def_text: Option<String>,
    /// The tokens of substituted `meta` fragments (PA8), relative to each
    /// fragment's spelling: what an attribute that holds one reads.
    pub meta_toks: Vec<(Span, TokenKind)>,
    /// The metavariable (`$e`) each [`Piece::Opaque`] substitutes for, by
    /// piece index: the delimiters of the fragment a procedural macro
    /// sees (PA38).
    pub opaque_sites: Vec<(u32, Span)>,
    /// The `$t` each `tt` substitution transcribes, by the piece indexes
    /// of its first and last token (PA38): rustc's metavariable span
    /// records, except inside undelimited `$($t)*` sequences.
    pub tt_sites: Vec<(u32, Span, u32)>,
}

/// Source error messages of this phase.
pub(crate) mod msg {
    pub const NOT_IN_SCOPE: &str = "macro is not in textual scope";
    pub const NO_RULE: &str = "no macro rule matches this invocation";
    pub const AMBIGUITY: &str = "local ambiguity in macro matcher";
    pub const MATCH_BUDGET: &str = "macro matching exceeds its work budget";
    pub const NO_REPEAT: &str = "template repetition has no repeating metavariable";
    pub const STILL_REPEATING: &str = "metavariable is still repeating at this depth";
    pub const MISMATCH: &str = "metavariables repeat different numbers of times";
    pub const AT_LEAST_ONCE: &str = "macro transcription must repeat at least once";
    pub const TRANSCRIBE_BUDGET: &str = "macro transcription exceeds its work budget";
    pub const DEPTH: &str = "metavariable expression depth is out of bounds";
    pub const COUNT_PLACE: &str = "count requires a repeating metavariable";
    pub const CONCAT_IDENT: &str = "${concat(..)} is not generating a valid identifier";
    pub const CONCAT_ELEM: &str =
        "${concat(..)} requires identifier or string literal metavariables";
}

/// The `--emit-expanded` view: analyzes the whole crate, then writes its
/// records. A source error leaves the output empty.
pub fn emit_expanded(text: String, config: &Config, out: &mut impl Write) -> Result<(), EmitError> {
    let macros = match_crate(text, config).map_err(|error| EmitError::Source {
        offset: error.offset,
        message: error.message,
        written: Ok(()),
    })?;
    let mut records = Records::new(out);
    text::write_records(&macros, &mut records)?;
    Ok(())
}

/// Parses and configures `text`, then checks every enabled definition and
/// matches every invocation in grammar order.
pub fn match_crate(text: String, config: &Config) -> Result<Macros, SourceError> {
    let mut ast = syntax::parse_crate_in(&text, config.edition).map_err(SourceError::from)?;
    let configured = syntax::config::configure(&mut ast, &text, config)?;
    let mut session = Session::new(text);
    session.compiler.edition = config.edition;
    session.walk(&ast, &configured)?;
    Ok(session.macros)
}

/// The textual scope: the visible definition per name, with an undo log
/// that a module or block unwinds when it ends.
#[derive(Default)]
struct Scope {
    /// Definition ID + 1 per name ID, 0 when none is visible.
    visible: Vec<u32>,
    log: Vec<(NameId, u32)>,
}

impl Scope {
    fn mark(&self) -> u32 {
        self.log.len() as u32
    }

    fn restore(&mut self, mark: u32) {
        while self.log.len() > mark as usize {
            let (name, old) = self.log.pop().expect("a logged definition");
            self.visible[name.0 as usize] = old;
        }
    }

    fn define(&mut self, name: NameId, def: u32) {
        let slot = name.0 as usize;
        if self.visible.len() <= slot {
            self.visible.resize(slot + 1, 0);
        }
        self.log.push((name, self.visible[slot]));
        self.visible[slot] = def + 1;
    }

    fn lookup(&self, name: NameId) -> Option<u32> {
        match self.visible.get(name.0 as usize) {
            Some(&def) if def > 0 => Some(def - 1),
            _ => None,
        }
    }
}

enum Task {
    Node(NodeId),
    /// The end of a module or block: restore the scope to the mark.
    Leave(u32),
}

struct Session {
    macros: Macros,
    scope: Scope,
    compiler: def::Compiler,
    input: input::Input,
    matcher: matcher::Matcher,
    transcriber: transcribe::Transcriber,
}

impl Session {
    fn new(text: String) -> Session {
        let src_len = text.len();
        Session {
            macros: Macros {
                text,
                src_len,
                names: Interner::new(),
                defs: Vec::new(),
                rules: Vec::new(),
                locs: Vec::new(),
                vars: Vec::new(),
                template: Vec::new(),
                concat: Vec::new(),
                seq_vars: Vec::new(),
                invocations: Vec::new(),
                captures: Vec::new(),
                pieces: Vec::new(),
                images: String::new(),
                image_spans: Vec::new(),
                generated: Vec::new(),
                fragments: FragmentArena::new(),
                opaques: Vec::new(),
                def_text: None,
                meta_toks: Vec::new(),
                opaque_sites: Vec::new(),
                tt_sites: Vec::new(),
            },
            scope: Scope::default(),
            compiler: def::Compiler::default(),
            input: input::Input::default(),
            matcher: matcher::Matcher::default(),
            transcriber: transcribe::Transcriber::default(),
        }
    }

    /// Visits the active syntax in source order.
    fn walk(&mut self, ast: &Ast, configured: &Configured) -> Result<(), SourceError> {
        let mut stack = vec![Task::Node(ast.root())];
        let mut children = Vec::new();
        while let Some(task) = stack.pop() {
            let node = match task {
                Task::Leave(mark) => {
                    self.scope.restore(mark);
                    continue;
                }
                Task::Node(node) => node,
            };
            let Some(node) = walk::active(ast, configured, node) else {
                continue;
            };
            let scoped = match ast.node(node).kind {
                Kind::Item(id) => match ast.item(id).kind {
                    ItemKind::MacroRules(capture) => {
                        self.define(ast, node, capture)?;
                        continue;
                    }
                    ItemKind::Module { items: None } => continue,
                    ItemKind::Module { items: Some(_) } => true,
                    _ => false,
                },
                Kind::Block { .. } => true,
                Kind::Macro { path, capture } => {
                    self.invoke(ast, node, path, capture)?;
                    continue;
                }
                _ => false,
            };
            if scoped {
                stack.push(Task::Leave(self.scope.mark()));
            }
            children.clear();
            walk::children(ast, node, &mut children);
            stack.extend(children.iter().rev().map(|&child| Task::Node(child)));
        }
        Ok(())
    }

    fn define(
        &mut self,
        ast: &Ast,
        node: NodeId,
        capture: syntax::CaptureId,
    ) -> Result<(), SourceError> {
        let Kind::Item(id) = ast.node(node).kind else {
            unreachable!("a definition is an item");
        };
        let span = ast.node(node).span;
        let name_span = ast.item(id).name.get().expect("macro_rules! has a name");
        let macros = &mut self.macros;
        let name = macros.names.intern_ident(&macros.text[name_span.range()]);
        let def = self
            .compiler
            .compile(macros, span, name, ast.capture(capture))?;
        self.scope.define(name, def);
        Ok(())
    }

    fn invoke(
        &mut self,
        ast: &Ast,
        node: NodeId,
        path: NodeId,
        capture: syntax::CaptureId,
    ) -> Result<(), SourceError> {
        let span = ast.node(node).span;
        let not_in_scope = SourceError::new(span.lo, msg::NOT_IN_SCOPE);
        if ast.node(path).kind != Kind::Name {
            return Err(not_in_scope);
        }
        let path_span = ast.node(path).span;
        let macros = &mut self.macros;
        let name = macros.names.intern_ident(&macros.text[path_span.range()]);
        let def = self.scope.lookup(name).ok_or(not_in_scope)?;
        self.input.build(macros, ast.capture(capture));
        self.input.edition = self.compiler.edition;
        let captures_start = macros.captures.len() as u32;
        let (rule, parser_calls) = self
            .matcher
            .match_rules(macros, &self.input, def, span.lo)?;
        let pieces_start = macros.pieces.len() as u32;
        self.transcriber
            .transcribe(
                macros,
                &self.input,
                &self.matcher,
                def,
                rule,
                captures_start,
            )
            .map_err(|message| SourceError::new(span.lo, message))?;
        let macros = &mut self.macros;
        macros.invocations.push(Invocation {
            span,
            def,
            rule,
            captures: (captures_start, macros.captures.len() as u32),
            pieces: (pieces_start, macros.pieces.len() as u32),
            parser_calls,
        });
        Ok(())
    }
}

/// The result of expanding one invocation with [`Engine::expand`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expansion {
    pub rule: u32,
    pub parser_calls: u32,
    /// The transcription in [`Macros::pieces`].
    pub pieces: (u32, u32),
    /// The invocation's captures in [`Macros::captures`].
    pub captures: (u32, u32),
}

/// The PA7 machinery as a service for crate expansion (PA8): compiling
/// definitions, matching invocations and transcribing one step. The
/// caller lends the text the spans index (a unit's expansion image) for
/// each call, so one engine serves every unit.
pub struct Engine {
    pub macros: Macros,
    compiler: def::Compiler,
    input: input::Input,
    matcher: matcher::Matcher,
    transcriber: transcribe::Transcriber,
}

impl Default for Engine {
    fn default() -> Self {
        Engine::new()
    }
}

impl Engine {
    pub fn new() -> Engine {
        let session = Session::new(String::new());
        Engine {
            macros: session.macros,
            compiler: session.compiler,
            input: session.input,
            matcher: session.matcher,
            transcriber: session.transcriber,
        }
    }

    /// Releases macro engine scratch and transcription arenas once expansion
    /// finishes. Keeps `macros.fragments` (read by `cfg_ext` for `meta`
    /// captures during lints).
    pub fn release_post_expand(&mut self) {
        let m = &mut self.macros;
        m.text = String::new();
        m.names = Interner::new();
        m.defs = Vec::new();
        m.rules = Vec::new();
        m.locs = Vec::new();
        m.vars = Vec::new();
        m.template = Vec::new();
        m.concat = Vec::new();
        m.seq_vars = Vec::new();
        m.invocations = Vec::new();
        m.captures = Vec::new();
        m.pieces = Vec::new();
        m.images = String::new();
        m.image_spans = Vec::new();
        m.generated = Vec::new();
        m.opaques = Vec::new();
        m.def_text = None;
        m.meta_toks = Vec::new();
        m.opaque_sites = Vec::new();
        m.tt_sites = Vec::new();
        self.compiler = def::Compiler::default();
        self.input = input::Input::default();
        self.matcher = matcher::Matcher::default();
        self.transcriber = transcribe::Transcriber::default();
    }

    /// Runs `f` with `text` as the engine's text.
    pub fn with_text<R>(&mut self, text: &mut String, f: impl FnOnce(&mut Engine) -> R) -> R {
        std::mem::swap(&mut self.macros.text, text);
        self.macros.src_len = self.macros.text.len();
        let result = f(self);
        std::mem::swap(&mut self.macros.text, text);
        result
    }

    /// The input tokens `start..end` of the invocation expanded last, when
    /// both are token boundaries.
    /// The desugared documentation comments of the last input: each
    /// generated token's span and its comment's source span (PA38).
    pub fn doc_tokens(&self) -> impl Iterator<Item = (Span, Span)> + '_ {
        self.input.docs.iter().flat_map(|doc| {
            self.input.toks[doc.tokens.0 as usize..doc.tokens.1 as usize]
                .iter()
                .map(|tok| (tok.span, doc.origin))
        })
    }

    pub fn input_tokens(&self, start: Pos, end: Pos) -> Option<&[syntax::Tok]> {
        (start.offset == 0 && end.offset == 0 && start.index <= end.index)
            .then(|| &self.input.toks[start.index as usize..end.index as usize])
    }

    /// Runs `f` with `text` as the engine's text and, when the definition
    /// being expanded lives in another unit, `def_text` as its text.
    pub fn with_texts<R>(
        &mut self,
        text: &mut String,
        def_text: Option<&mut String>,
        f: impl FnOnce(&mut Engine) -> R,
    ) -> R {
        let Some(def_text) = def_text else {
            return self.with_text(text, f);
        };
        self.macros.def_text = Some(std::mem::take(def_text));
        let result = self.with_text(text, f);
        *def_text = self.macros.def_text.take().expect("the definition text");
        result
    }

    /// Compiles the definition `name` at `span` with body `capture`,
    /// interning its variable names in `names`.
    pub fn compile(
        &mut self,
        names: &mut Interner,
        span: Span,
        name: NameId,
        capture: &syntax::Capture,
        edition: crate::edition::Edition,
    ) -> Result<u32, SourceError> {
        self.compiler.edition = edition;
        self.compiler.or_patterns.clear();
        std::mem::swap(&mut self.macros.names, names);
        let result = self.compiler.compile(&mut self.macros, span, name, capture);
        std::mem::swap(&mut self.macros.names, names);
        result
    }

    /// Compiles a `macro` item's rules (PA31 `decl_macro`).
    pub fn compile_decl(
        &mut self,
        names: &mut Interner,
        span: Span,
        name: NameId,
        params: Option<&syntax::Capture>,
        body: &syntax::Capture,
        edition: crate::edition::Edition,
    ) -> Result<u32, SourceError> {
        self.compiler.edition = edition;
        self.compiler.or_patterns.clear();
        std::mem::swap(&mut self.macros.names, names);
        let result = self
            .compiler
            .compile_decl(&mut self.macros, span, name, params, body);
        std::mem::swap(&mut self.macros.names, names);
        result
    }

    /// The `$NAME:pat` sites the last compiled definition's matchers may
    /// follow with `|` before edition 2021 (rustc's
    /// `rust_2021_incompatible_or_patterns`, PA34), by `$` offset.
    pub fn take_or_patterns(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.compiler.or_patterns)
    }

    /// Matches the invocation input `capture` (at offset `at`) against
    /// definition `def` and transcribes the selected rule.
    pub fn expand(
        &mut self,
        def: u32,
        capture: &syntax::Capture,
        at: u32,
        edition: crate::edition::Edition,
    ) -> Result<Expansion, SourceError> {
        let macros = &mut self.macros;
        self.input.build(macros, capture);
        self.input.edition = edition;
        let captures_start = macros.captures.len() as u32;
        let (rule, parser_calls) = self.matcher.match_rules(macros, &self.input, def, at)?;
        let pieces_start = macros.pieces.len() as u32;
        self.transcriber
            .transcribe(
                macros,
                &self.input,
                &self.matcher,
                def,
                rule,
                captures_start,
            )
            .map_err(|message| SourceError::new(at, message))?;
        Ok(Expansion {
            rule,
            parser_calls,
            pieces: (pieces_start, macros.pieces.len() as u32),
            captures: (captures_start, macros.captures.len() as u32),
        })
    }
}
