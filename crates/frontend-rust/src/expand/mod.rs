//! Crate expansion: a dependency worklist that expands configured crate
//! syntax to a fixed point, then resolves ordinary names.
//!
//! The name resolution collector walks the crate root once and reports
//! every macro definition and invocation it reaches ([`State`]).
//! Definitions are compiled by the macro matching engine as the walk
//! reaches them and published in a textual scope chain; item and statement
//! invocations are nodes of that chain too, so a lookup that would pass an
//! unexpanded one is indeterminate, as in rustc's
//! `MacroRulesScope::Invocation`. Invocations wait in a first-in-first-out
//! worklist: each expansion appends its spelling image to its unit's text,
//! parses with the ordinary parser into the unit's arena, replaces the
//! invocation's slot node with the output's root and collects the output in
//! the invocation's scope, which queues the invocations it holds.
//! Indeterminate invocations retry when the worklist empties, and a round
//! without progress forces their resolution. Eager builtins parse their
//! argument list once, wait for the invocations inside it and resume when
//! the last one finishes. A definition is matched and spelled from its own
//! unit's text, wherever it is invoked.

pub mod allocator;
mod asmargs;
pub(crate) mod attrs;
mod builtins;
mod crateroot;
pub mod declared;
mod derive;
pub mod editions;
mod effects;
mod format;
pub mod gates;
pub mod harness;
mod image;
pub(crate) mod imported;
mod inject;
pub mod location;
mod modules;
mod numbering;
pub mod order;
pub mod procedural;
pub mod reads;
mod search;
pub mod text;
pub mod unexpected;
mod unmatched;
pub(crate) mod values;

#[cfg(test)]
pub(crate) mod tests;

use std::borrow::Cow;
use std::cell::RefCell;

use crate::configuration::{Config, Effect};
use crate::diagnostics::SourceError;
use crate::lexer::{Span, TokenKind};
use crate::macros::{self, Engine, Piece, Spelling};
use crate::names::collect::{self, Collector, Ctx};
use crate::names::intern::NameId;
use crate::names::{self, Crate, FxMap, NONE, NameError, Ns, PUBLIC, SourceProvider, walk};
use crate::session::Entrance;
use crate::syntax::config;
use crate::syntax::generated::{
    Grammar, IncludeGrammar, ItemContext, OpaqueRef, OpaqueRoot, Opaques, parse_generated,
};
use crate::syntax::{FragmentRoot, ItemKind, Kind, NodeId, Tok, classify, classify_bytes};

pub use allocator::check_graph as check_allocators;
pub use attrs::AttrMacro;
pub use builtins::Builtin;

use attrs::AttrWork;
use crateroot::{file_name_stem, resolve_crate_name, root_attributes};
pub use inject::injected_prelude;
use inject::{
    NO_STD_BUILTINS, declares_prelude_import, imports_prelude, no_std_injection, std_injection,
};
use search::Asked;

/// `OriginRec::context` of syntax that keeps its parent's context.
pub const INHERIT: u32 = u32::MAX;

/// Where an invocation's output goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvPos {
    Items(ItemContext),
    Stmts,
    Expr,
    Ty,
    Pat,
}

impl InvPos {
    fn grammar(self) -> Grammar {
        match self {
            InvPos::Items(owner) => Grammar::Items(owner),
            InvPos::Stmts => Grammar::Stmts,
            InvPos::Expr => Grammar::Expr,
            InvPos::Ty => Grammar::Ty,
            InvPos::Pat => Grammar::Pat,
        }
    }

    /// Whether the output may define items in the enclosing scope.
    fn in_module(self) -> bool {
        matches!(self, InvPos::Items(_) | InvPos::Stmts)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum MacroKind {
    Rules {
        /// The macro matching definition.
        pa7: u32,
        file: u32,
        node: u32,
        rules: u32,
        local_inner: bool,
        /// The features `#[allow_internal_unstable]` lists.
        allow: Allowance,
        /// The name-resolution definition.
        def: u32,
    },
    Builtin(Builtin),
    /// A prelude attribute macro.
    Attr(AttrMacro),
    /// An entry of a procedural macro crate.
    Procedural {
        krate: u32,
        entry: u32,
        kind: procedural::interface::EntryKind,
    },
}

/// The unstable features a `macro_rules!` definition's
/// `#[allow_internal_unstable]` grants to the syntax its rules produce,
/// among those the course profile gates: the `f16` and `f128` literals,
/// the written never type, `super let` and the features of gated options
/// ([`crate::configuration::CFG_GATES`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Allowance(u8);

impl Allowance {
    pub const ATOMIC: Allowance = Allowance(1);
    pub const F16: Allowance = Allowance(2);
    pub const F128: Allowance = Allowance(4);
    pub const NEVER: Allowance = Allowance(8);
    pub const INHERENT_TYPES: Allowance = Allowance(16);
    pub const SUPER_LET: Allowance = Allowance(32);
    pub const RELIABLE_FLOATS: Allowance = Allowance(64);
    pub const THREAD_LOCAL_CFG: Allowance = Allowance(128);
    const FEATURES: [(&'static str, Allowance); 8] = [
        ("cfg_target_has_atomic", Allowance::ATOMIC),
        ("f16", Allowance::F16),
        ("f128", Allowance::F128),
        ("never_type", Allowance::NEVER),
        ("inherent_associated_types", Allowance::INHERENT_TYPES),
        ("super_let", Allowance::SUPER_LET),
        (
            "cfg_target_has_reliable_f16_f128",
            Allowance::RELIABLE_FLOATS,
        ),
        ("cfg_target_thread_local", Allowance::THREAD_LOCAL_CFG),
    ];

    fn grants(self, feature: Allowance) -> bool {
        self.0 & feature.0 != 0
    }
}

/// One macro record, in creation order.
#[derive(Clone, Copy, Debug)]
pub struct MacroRec {
    pub name: NameId,
    pub module: u32,
    pub context: u32,
    pub introduction: u32,
    pub kind: MacroKind,
}

/// One expanded invocation; its context is its index + 1.
#[derive(Clone, Copy, Debug)]
pub struct InvRec {
    pub parent: u32,
    pub mac: u32,
    pub file: u32,
    pub slot: u32,
    pub original: Span,
    pub generated: Span,
    /// The selected rule, or [`NONE`] for a builtin.
    pub rule: u32,
    pub parser_calls: u32,
    /// The lint chain link it expands under.
    pub lint: u32,
}

/// Maps the generated range `lo..hi` of a unit's image to its parent
/// syntax `src_lo..src_hi` of unit `file`.
#[derive(Clone, Copy, Debug)]
pub struct OriginRec {
    pub lo: u32,
    pub hi: u32,
    pub file: u32,
    pub src_lo: u32,
    pub src_hi: u32,
    /// The hygiene context, or [`INHERIT`].
    pub context: u32,
}

/// The expansion facts of one unit.
#[derive(Default)]
pub struct FileInfo {
    /// The length of the unit's own normalized source.
    pub src_len: u32,
    pub origins: Vec<OriginRec>,
    /// For a cached include source, the grammar it was parsed for.
    pub template: Option<&'static str>,
    /// The opaque tokens of the image, by offset.
    pub opaques: Vec<OpaqueRef>,
    /// The requested path `file!` reports.
    pub path: String,
    /// The offsets where lines of the unit's own source start, computed
    /// when `line!` or `column!` first asks.
    pub line_starts: Vec<u32>,
    /// Node ranges expansion retired: expanded invocation paths, output
    /// roots copied into their slots and eager argument lists.
    pub retired: Vec<std::ops::Range<u32>>,
    /// The installed included sources, by offset. Included syntax is
    /// unhygienic, but its diagnostics keep the include's ancestry.
    pub includes: Vec<IncludeRange>,
    /// The metavariable each substituted fragment, identifier and
    /// lifetime of an image stands for, by the fragment's offset.
    pub metavars: Vec<MetaVar>,
    /// The offsets of the image tokens a procedural macro spelled with
    /// def-site spans: items they name are hidden from paths.
    pub def_site: Vec<u32>,
    /// The image tokens, by offset, that a procedural macro resolved as
    /// other syntax than they are located at, and where the rules of
    /// their context's macro wrote that syntax ([`State::mark_at`]).
    pub apart: Vec<(u32, u32, (u32, u32))>,
    /// The image tokens a procedural macro spelled with its own sites'
    /// spans, in ranges by offset, and its crate's edition ([`editions`]).
    pub made: Vec<(std::ops::Range<u32>, crate::edition::Edition)>,
    /// The offset and spacing of each token a procedural macro spelled:
    /// the spacing its output gave it, which `stringify!` and a later
    /// macro's input read, and whether it is a `$x:ident` identifier
    /// the macro returned unrebuilt (rustc's `NtIdent`).
    pub spelled: Vec<(u32, procedural::tokens::Spacing, bool)>,
    /// The `tt` substitutions of the image, by offset.
    pub forwards: Vec<Forward>,
    /// A macro output is empty or ends in an expression statement without
    /// `;`, and may end a block ([`Ast::settle_tails`]).
    pub open_output: bool,
}

/// A `tt` substitution of an image token, delimited group or fragment
/// and its outcome in rustc's `maybe_use_metavar_location`.
#[derive(Clone, Copy, Debug)]
pub struct Forward {
    /// The token's image range; a group's open delimiter's.
    pub lo: u32,
    pub hi: u32,
    /// A delimited group or a fragment rather than a token.
    pub group: bool,
    /// The unit and span of the `$t` in its transcriber.
    pub unit: u32,
    pub site: Span,
    /// Whether the substitution moved the span to the `$t`.
    pub moved: bool,
}

/// A substituted fragment, identifier or lifetime of an image and the
/// metavariable it stands for.
#[derive(Clone, Copy, Debug)]
pub struct MetaVar {
    /// The substitution's image range.
    pub lo: u32,
    pub hi: u32,
    /// The unit, span and context of its `$x` in the transcriber.
    pub unit: u32,
    pub site: Span,
    pub context: u32,
    /// A parsed fragment, which rustc delimits invisibly, rather than a
    /// substituted identifier or lifetime token.
    pub fragment: bool,
}

impl MetaVar {
    /// Advances `cursor` through `sites` to transcription piece `at`,
    /// returning the metavariable record when piece `at` substitutes one.
    #[inline]
    fn next_at(
        sites: &[(u32, Span)],
        cursor: &mut usize,
        at: u32,
        (lo, hi): (u32, u32),
        (unit, context): (u32, u32),
        fragment: bool,
    ) -> Option<MetaVar> {
        let mut i = *cursor;
        while i < sites.len() && sites[i].0 < at {
            i += 1;
        }
        *cursor = i;
        if i < sites.len() && sites[i].0 == at {
            let site = sites[i].1;
            *cursor = i + 1;
            Some(MetaVar {
                lo,
                hi,
                unit,
                site,
                context,
                fragment,
            })
        } else {
            None
        }
    }
}

/// One installed copy of an included source.
#[derive(Clone, Debug)]
pub struct IncludeRange {
    /// The image range `lo..=hi` of the copy.
    pub lo: u32,
    pub hi: u32,
    /// The context of its `include!` invocation.
    pub cause: u32,
    /// The requested path of this include, which `file!` reports and
    /// relative paths start from; aliases of one cached source differ.
    pub path: String,
}

/// A source error with its expansion ancestry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpandError {
    pub file: u32,
    pub offset: u32,
    pub message: Cow<'static, str>,
    /// `in macro ...` lines, innermost first.
    pub notes: Vec<String>,
}

/// A lint expansion found at `expect`: its lint chain, unit offset and
/// message.
#[derive(Clone, Debug)]
pub struct ExpectedLint {
    pub lint: crate::lints::Lint,
    pub link: u32,
    pub file: u32,
    pub offset: u32,
    pub message: Cow<'static, str>,
}

/// Supplies sources, raw resources and environment variables.
pub trait ExpandProvider: SourceProvider {
    /// The variable's value: `None` when unset, `Some(Err(()))` when it is
    /// not Unicode.
    fn env(&mut self, name: &str) -> Option<Result<String, ()>>;
    /// The raw bytes of a resource.
    fn read_raw(&mut self, path: &std::path::Path) -> Result<Vec<u8>, String>;
    /// The crate's own environment gave variable `name`, which was read.
    fn own_variable(&mut self, _name: &str, _value: &str) {}
    /// What was read since the last call, when the provider records it.
    fn take_reads(&mut self) -> reads::Reads {
        reads::Reads::default()
    }
    /// Starts the macro crate host at `path`, which must greet as
    /// `identity` within `timeout`.
    fn start(
        &mut self,
        path: &std::path::Path,
        identity: &str,
        timeout: std::time::Duration,
    ) -> Result<Box<dyn procedural::host::MacroHost>, procedural::host::Failure>;
}

/// One textual scope entry.
#[derive(Clone, Copy, Debug)]
enum TextNode {
    Root,
    Def {
        name: NameId,
        mac: u32,
        parent: u32,
    },
    /// An item or statement invocation; `output` is the scope after its
    /// expansion once it is expanded.
    Inv {
        parent: u32,
        output: u32,
    },
}

/// The first textual node from `at` that is not an expanded invocation:
/// an expanded invocation only redirects to the scope after its output.
/// The redirects walked are compressed to point there, so a long run of
/// expanded invocations (one per item invocation) is walked once.
fn redirect(textual: &mut [TextNode], at: u32) -> u32 {
    let mut target = at;
    while let TextNode::Inv { output, .. } = textual[target as usize]
        && output != NONE
    {
        target = output;
    }
    let mut node = at;
    while let TextNode::Inv { output, .. } = &mut textual[node as usize]
        && *output != NONE
        && *output != target
    {
        node = std::mem::replace(output, target);
    }
    target
}

/// A collected invocation waiting for expansion.
#[derive(Clone, Copy, Debug)]
struct Pending {
    ctx: Ctx,
    node: NodeId,
    pos: InvPos,
    /// The textual scope at the invocation.
    textual: u32,
    /// The invocation's own textual node, for item and statement position.
    text_node: u32,
    /// The context of the syntax that holds the invocation.
    parent: u32,
    depth: u32,
    /// The eager builtin waiting for this invocation, or [`NONE`].
    waiter: u32,
    found: order::Mark,
}

/// One item of the expansion worklist.
enum Work {
    Invocation(Pending),
    /// An eager builtin whose arguments are expanded.
    Finish(u32),
    /// An item's attribute-macro candidate.
    Attr(AttrWork),
}

/// What the invocations in a syntax are expanded for.
#[derive(Clone, Copy)]
enum Awaited {
    Builtin(Builtin),
    /// A `format_args!` family template a macro call writes (with a
    /// newline when set), whose first argument alone expands eagerly.
    Format(bool),
    /// An attribute's value ([`values`]), its own expression.
    Value,
}

/// An eager builtin waiting for the invocations in its arguments.
struct Eager {
    pending: Pending,
    id: u32,
    awaited: Awaited,
    args: NodeId,
    remaining: u32,
    /// The first argument's offset as written, before the invocations in
    /// it expand (0 without arguments): where a non-literal argument is
    /// reported (the reference's `option_env!(m!())` names `m!()`'s site
    /// with the builtin's frames alone).
    first_lo: u32,
}

/// The expansion state the collector reports to.
pub struct State {
    pub config: Config,
    pub engine: Engine,
    textual: Vec<TextNode>,
    pub macros: Vec<MacroRec>,
    builtin_macro: [u32; 13],
    pub invocations: Vec<InvRec>,
    /// The `macro` items whose bodies are opaque (rustc's default
    /// transparency of a `macro` without `#[rustc_macro_transparency]`):
    /// the paths their tokens start resolve at the definition.
    pub opaque_macros: crate::names::FxSet<u32>,
    /// The `rust_2021_incompatible_or_patterns` sites of the crate's own
    /// definitions, `(unit, offset)` in compile order: the lint is
    /// reported after expansion at the crate root's levels.
    pub or_patterns: Vec<(u32, u32)>,
    found: Vec<Pending>,
    /// The outputs a listed crate collected, and the current one.
    outputs: Vec<order::Output>,
    output: u32,
    /// The functions `#[proc_macro]` and its kin mark, when a session
    /// compiles the crate ([`procedural::root`]).
    pub(crate) marked: Vec<(Ctx, NodeId)>,
    /// Whether the crate can name a procedural macro.
    procedural: bool,
    /// The attribute-macro candidates the current collection finds.
    found_attrs: Vec<AttrWork>,
    /// The attribute values to expand the current collection finds, and
    /// every such value's expression, by unit and first token node.
    found_values: Vec<values::ValueWork>,
    /// Kept attributes whose feature the crate must enable.
    gated: Vec<gates::GatedAttr>,
    attribute_values: FxMap<u64, NodeId>,
    /// Macros whose deprecation note comes from an attribute value not yet
    /// parsed, keyed by `node_key(file, first_token) -> mac`.
    late_notes: FxMap<u64, u32>,
    /// Macros whose deprecation note is a parsed attribute value awaiting
    /// settlement, keyed by `node_key(file, expr_node) -> mac`.
    late_note_nodes: FxMap<u64, u32>,
    /// The derive helper attributes in scope, per unit.
    pub(crate) helper_scopes: FxMap<u32, Vec<derive::HelperScope>>,
    /// The names of the loaded procedural derive entries, and the course
    /// crate derive attributes already applied, `(unit, offset)` (a
    /// course crate's derive list naming an entry runs it).
    pub(crate) derive_entries: Vec<Box<str>>,
    pub(crate) course_derived: Vec<(u32, u32)>,
    /// Those an attribute macro's output then replaced with their item,
    /// which the type checker refuses before its declarations.
    pub(crate) course_consumed: Vec<(u32, u32)>,
    /// The `test` attribute macro's record, once a lookup finds it.
    test_macro: u32,
    /// Whether collection removed a directly written `#[test]` item, which
    /// demands the builtin `test` macro's definition.
    pub(crate) direct_test: bool,
    /// The lints expansion found at `expect`, which the linter reports to
    /// fulfill their expectations.
    pub expected_lints: Vec<ExpectedLint>,
    /// The constants [`crate::lints::longeval`] has warned of: the checker
    /// and the lowering may each evaluate one.
    pub long_constants: RefCell<FxMap<(u32, u32), ()>>,
    /// The expansion lints held until the crate resolves
    /// ([`State::finish_lints`]).
    held_lints: Vec<ExpectedLint>,
    /// Where an unexpected option is reported, and how.
    unexpected: std::collections::HashSet<(u32, u32, String)>,
    effects: effects::Kept,
    pub files: Vec<FileInfo>,
    /// The depth, parent override, waiter and introducing context of the
    /// invocations the current collection finds.
    depth: u32,
    parent_override: u32,
    waiter: u32,
    intro: u32,
    /// The `#[macro_use]` modules, ascending.
    pub(crate) open_modules: Vec<u32>,
    /// Unexpanded item and statement invocations per module.
    unexpanded: Vec<u32>,
    /// The macro record of each `macro_rules!` name-resolution definition.
    rec_of_def: FxMap<u32, u32>,
    /// The builtin-macro definitions 1..=[`BUILTIN_COUNT`] by name.
    builtin_names: [NameId; BUILTIN_COUNT as usize],
    /// How many names the root's syntax and the builtin prelude have.
    prelude_names: u32,
    /// The macro record of each `macro_rules!` item by `(unit, node)`.
    pub rules_at: FxMap<u64, u32>,
    /// The files whose parse names are interned.
    reached: Vec<bool>,
    /// What each guest with a dep-info path read, by that path.
    pub guest_reads: Vec<(std::path::PathBuf, reads::Reads)>,
    /// A macro crate's entries, which its metadata states.
    pub entries: Vec<procedural::interface::Entry>,
    /// The canonical identity of each include path the crate being
    /// expanded requested so far.
    include_identity: FxMap<std::path::PathBuf, std::path::PathBuf>,
    /// Cached include sources by canonical identity and grammar context.
    include_cache: FxMap<(std::path::PathBuf, IncludeGrammar), u32>,
    /// The textual scope at each single-segment `use` leaf, where it may
    /// name a `macro_rules!` macro (rustc's uniform import paths).
    import_textual: FxMap<u32, u32>,
    /// Single `use` leaves by binding key, and glob leaves by scope: the
    /// first and last import ID of a chain linked by `import_next`.
    single_imports: FxMap<u64, (u32, u32)>,
    /// 1-bit-per-scope bitset of scopes that have at least one single import.
    has_single_import: Vec<u64>,
    /// Dense per-scope `(first, last)` glob import chains (`NONE` when empty).
    glob_imports: Vec<(u32, u32)>,
    import_next: Vec<u32>,
    /// How many `macro_rules!` definitions each name has had; textual
    /// lookups are cached by `(start node, name)` with that count.
    def_epoch: FxMap<NameId, u32>,
    textual_cache: FxMap<u64, (u32, u32)>,
    /// The lint chain ([`imported::LintLink`]).
    lint_chain: Vec<imported::LintLink>,
    /// The deprecated macros in effect, by record: their notes and whether
    /// the note came from a deferred attribute value (a macro call), which
    /// only other crates see.
    deprecated: FxMap<u32, DeprecatedMacro>,
    /// `#![feature(staged_api)]`.
    pub staged: bool,
    /// `#![feature(deprecated_suggestion)]`.
    pub deprecated_suggestion: bool,
    /// `#![feature(decl_macro)]`: `macro` items.
    decl_macro: bool,
    /// The first local macro's `#[deprecated]` attribute, by unit and
    /// offset.
    pub deprecated_attr: Option<(u32, u32)>,
    /// The macros of the `#[macro_use] extern crate` items, by name.
    macro_use_prelude: FxMap<NameId, u32>,
    /// The `#[macro_export]` macros of a whole-graph build by crate, name
    /// and record, which `#[macro_use] extern crate` imports.
    exported: Vec<(u32, NameId, u32)>,
    /// The graph crate and the macro of each imported macro's unit
    /// ([`Session::compile_imported`]).
    imported_units: FxMap<u32, (u32, u32)>,
    /// The crate a derived impl's `$crate` names, by unit and offset.
    dollar_sites: FxMap<(u32, u32), imported::Dollar>,
    /// The builtin each source-declared builtin macro is bound to, and
    /// the bound name ([`declared`]).
    declared: FxMap<u32, (declared::Declared, Box<str>)>,
    /// Per derive target (its scope and name), whether a derive attribute
    /// applied so far derived `Copy` (bit 0) or `Ord` (bit 1): rustc's
    /// containers deriving them, which a later attribute inherits.
    derived_with: FxMap<(u32, String), u8>,
    /// The library features each macro's `#[allow_internal_unstable]`
    /// grants to its expansions, by record (core's derives and `panic!`
    /// family, local or imported).
    internal_unstable: FxMap<u32, Box<[Box<str>]>>,
    /// Each `#[global_allocator]` static by crate, unit and item offset,
    /// and whether a whole-graph crate root declares
    /// `#![needs_allocator]` (bit 0) or `#![default_lib_allocator]` (bit
    /// 1): rustc's allocator checks of the graph
    /// ([`allocator::check_graph`]).
    pub allocators: Vec<(u32, u32, u32)>,
    pub allocator_roots: u8,
    /// Whether a crate defines `#[alloc_error_handler]` (`__rg_oom`).
    pub alloc_error_handler: bool,
    /// Each whole-graph guest's configuration, which its `#[link(..,
    /// cfg(..))]` predicates read after expansion.
    pub guest_configs: Vec<Config>,
}

/// The features a macro definition's `#[allow_internal_unstable]` lists,
/// with `super let` for the format builtins (`bound`), whose expansion
/// here spells the one rustc lowers them to.
fn allowance(
    ast: &crate::syntax::Ast,
    text: &str,
    attrs: &[crate::configuration::AttrEffect],
    bound: Option<&str>,
) -> Allowance {
    let mut allow = match bound.map(declared::Declared::of) {
        Some(declared::Declared::Format(_)) => Allowance::SUPER_LET,
        _ => Allowance::default(),
    };
    for (word, feature) in Allowance::FEATURES {
        if walk::lists_word(ast, text, attrs, "allow_internal_unstable", word) {
            allow.0 |= feature.0;
        }
    }
    allow
}

/// The library features a macro definition's `#[allow_internal_unstable]`
/// lists.
fn library_allowance(
    ast: &crate::syntax::Ast,
    text: &str,
    attrs: &[crate::configuration::AttrEffect],
) -> Box<[Box<str>]> {
    walk::listed_words(ast, text, attrs, "allow_internal_unstable")
        .into_iter()
        .map(Into::into)
        .collect()
}

/// A deprecated macro's note and whether it came from a deferred macro call.
struct DeprecatedMacro {
    note: Option<Box<str>>,
    late: bool,
}

/// Everything expansion produced.
pub struct Expanded {
    pub krate: Crate,
    pub state: Box<State>,
}

impl State {
    /// A `macro_rules!` item reached by collection: compiles it, records
    /// the macro and publishes it after `textual`.
    pub(crate) fn rules(
        &mut self,
        k: &mut Crate,
        ctx: Ctx,
        outer: NodeId,
        node: NodeId,
        def: u32,
        textual: u32,
    ) -> Result<u32, NameError> {
        let file = ctx.file;
        let lo = k.files[file as usize].ast.node(node).span.lo;
        let edition = self.edition_at(k, file, lo);
        let names = &mut k.names;
        let source = &mut k.files[file as usize];
        let span = source.ast.node(node).span;
        let Kind::Item(id) = source.ast.node(node).kind else {
            unreachable!("a definition is an item");
        };
        let ItemKind::MacroRules(capture) = source.ast.item(id).kind else {
            unreachable!("a macro_rules! item");
        };
        let attrs = self
            .effective_attrs(&source.ast, &source.text, file, outer)
            .map_err(|error| NameError::new(file, error.offset, error.message))?;
        let (exported, local_inner) = macro_export(&source.ast, &source.text, &attrs);
        let own = names.get(k.defs[def as usize].name);
        let bound = declared::claim(
            &source.ast,
            &source.text,
            &attrs,
            own,
            self.config.source_core,
        )
        .map_err(|(offset, message)| NameError::new(file, offset, message))?;
        let deprecation =
            crate::sysroot::deprecation::of_attrs(self, (&source.ast, &source.text), file, &attrs);
        let allow = allowance(&source.ast, &source.text, &attrs, bound.as_deref());
        let features = library_allowance(&source.ast, &source.text, &attrs);
        let name = k.defs[def as usize].name;
        let ast = &source.ast;
        let pa7 = self
            .engine
            .with_text(&mut source.text, |engine| {
                engine.compile(names, span, name, ast.capture(capture), edition)
            })
            .map_err(|error| NameError::new(file, error.offset, error.message))?;
        let sites = self.engine.take_or_patterns();
        self.or_patterns
            .extend(sites.into_iter().map(|at| (file, at)));
        let (first, last) = self.engine.macros.defs[pa7 as usize].rules;
        let context = syntax_context(&self.files, file, span.lo);
        let mac = self.macros.len() as u32;
        self.macros.push(MacroRec {
            name,
            module: ctx.module,
            context,
            introduction: self.intro,
            kind: MacroKind::Rules {
                pa7,
                file,
                node: node.index(),
                rules: last - first,
                local_inner,
                allow,
                def,
            },
        });
        self.rec_of_def.insert(def, mac);
        if let Some(name) = bound {
            self.declared
                .insert(mac, (declared::Declared::of(&name), name.into()));
        }
        self.note_features(mac, features);
        self.note_deprecation(file, mac, deprecation);
        self.rules_at
            .insert(names::node_key(file, node.index()), mac);
        if exported {
            k.defs[def as usize].access = PUBLIC;
            // At its crate's root (a whole-graph guest's own).
            let root = k.crate_root(ctx.module);
            k.bind_direct(k.modules[root as usize].scope, def, false);
            self.exported
                .push((k.modules[ctx.module as usize].krate, name, mac));
        }
        *self.def_epoch.entry(name).or_insert(0) += 1;
        self.textual.push(TextNode::Def {
            name,
            mac,
            parent: textual,
        });
        Ok(self.textual.len() as u32 - 1)
    }

    /// Records the library features macro `mac`'s
    /// `#[allow_internal_unstable]` grants, if any.
    pub(super) fn note_features(&mut self, mac: u32, features: Box<[Box<str>]>) {
        if !features.is_empty() {
            self.internal_unstable.insert(mac, features);
        }
    }

    /// The library features macro `mac`'s `#[allow_internal_unstable]`
    /// grants.
    pub(super) fn features_of(&self, mac: u32) -> &[Box<str>] {
        self.internal_unstable
            .get(&mac)
            .map_or(&[], |features| features)
    }

    /// Whether the expansion that produced the syntax at `offset` of unit
    /// `file` allows library feature `feature`: its macro's
    /// `#[allow_internal_unstable]` lists it. As rustc's
    /// `Span::allows_unstable`, only the innermost expansion counts.
    pub fn allows_library(&self, file: u32, offset: u32, feature: &str) -> bool {
        let context = syntax_context(&self.files, file, offset);
        if context == 0 || context == INHERIT {
            return false;
        }
        let inv = &self.invocations[context as usize - 1];
        self.features_of(inv.mac).iter().any(|f| &**f == feature)
    }

    /// Whether the syntax at `offset` of unit `file` may use the internal
    /// attributes of `feature` without its crate's request: its innermost
    /// expansion's macro allows the feature, or is a builtin, whose
    /// output rustc marks allowed (`#[global_allocator]`'s shims).
    pub fn allows_internal(&self, file: u32, offset: u32, feature: &str) -> bool {
        let context = syntax_context(&self.files, file, offset);
        if context == 0 || context == INHERIT {
            return false;
        }
        let mac = self.invocations[context as usize - 1].mac;
        matches!(
            self.macros[mac as usize].kind,
            MacroKind::Builtin(_) | MacroKind::Attr(_)
        ) || self.features_of(mac).iter().any(|f| &**f == feature)
    }

    /// The note of macro definition `def`'s `#[deprecated]` in effect,
    /// `Some(None)` without one (its imports).
    pub fn macro_deprecation(&self, def: u32) -> Option<Option<&str>> {
        let mac = self.rec_of_def.get(&def)?;
        self.deprecated.get(mac).map(|dep| dep.note.as_deref())
    }

    /// Whether any macro is deprecated in effect.
    pub fn any_deprecated_macro(&self) -> bool {
        !self.deprecated.is_empty()
    }

    /// Records local macro `mac`'s `#[deprecated]` attribute in unit
    /// `file`: the first such attribute's position, and its note when
    /// in effect.
    fn note_deprecation(
        &mut self,
        file: u32,
        mac: u32,
        deprecation: Option<crate::sysroot::deprecation::Deprecation>,
    ) {
        if let Some(deprecation) = deprecation {
            let at = (file, deprecation.at);
            self.deprecated_attr = Some(self.deprecated_attr.map_or(at, |first| first.min(at)));
            if deprecation.in_effect {
                match deprecation.late {
                    Some((first, _)) => {
                        let key = names::node_key(file, first);
                        if let Some(&node) = self.attribute_values.get(&key) {
                            self.late_note_nodes
                                .insert(names::node_key(file, node.index()), mac);
                        } else {
                            self.late_notes.insert(key, mac);
                        }
                    }
                    None => {
                        self.deprecated.insert(
                            mac,
                            DeprecatedMacro {
                                note: deprecation.note,
                                late: false,
                            },
                        );
                    }
                }
            }
        }
    }

    /// A `macro` item reached by collection (`decl_macro`): gated, then
    /// compiled and recorded as a `macro_rules!` definition is, but
    /// module-scoped: the collector binds it as an item, and it takes no
    /// place in the textual chain. (Macros 2.0 hygiene is not modeled:
    /// its expansions are `macro_rules!` ones.)
    pub(crate) fn decl_rules(
        &mut self,
        k: &mut Crate,
        ctx: Ctx,
        outer: NodeId,
        node: NodeId,
        def: u32,
    ) -> Result<(), NameError> {
        let file = ctx.file;
        let lo = k.files[file as usize].ast.node(node).span.lo;
        let edition = self.edition_at(k, file, lo);
        let source = &mut k.files[file as usize];
        let span = source.ast.node(node).span;
        if !self.decl_macro {
            return Err(NameError::new(
                file,
                span.lo,
                "scoped macros require decl_macro",
            ));
        }
        let Kind::Item(id) = source.ast.node(node).kind else {
            unreachable!("a definition is an item");
        };
        let ItemKind::MacroDef { params, body } = source.ast.item(id).kind else {
            unreachable!("a macro item");
        };
        let attrs = self
            .effective_attrs(&source.ast, &source.text, file, outer)
            .map_err(|error| NameError::new(file, error.offset, error.message))?;
        let names = &mut k.names;
        let name = k.defs[def as usize].name;
        let bound = declared::claim(
            &source.ast,
            &source.text,
            &attrs,
            names.get(name),
            self.config.source_core,
        )
        .map_err(|(offset, message)| NameError::new(file, offset, message))?;
        let allow = allowance(&source.ast, &source.text, &attrs, bound.as_deref());
        let features = library_allowance(&source.ast, &source.text, &attrs);
        let deprecation =
            crate::sysroot::deprecation::of_attrs(self, (&source.ast, &source.text), file, &attrs);
        let ast = &source.ast;
        let pa7 = self
            .engine
            .with_text(&mut source.text, |engine| {
                engine.compile_decl(
                    names,
                    span,
                    name,
                    params.map(|c| ast.capture(c)),
                    ast.capture(body),
                    edition,
                )
            })
            .map_err(|error| NameError::new(file, error.offset, error.message))?;
        let sites = self.engine.take_or_patterns();
        self.or_patterns
            .extend(sites.into_iter().map(|at| (file, at)));
        let (first, last) = self.engine.macros.defs[pa7 as usize].rules;
        let context = syntax_context(&self.files, file, span.lo);
        let mac = self.macros.len() as u32;
        self.macros.push(MacroRec {
            name,
            module: ctx.module,
            context,
            introduction: self.intro,
            kind: MacroKind::Rules {
                pa7,
                file,
                node: node.index(),
                rules: last - first,
                local_inner: false,
                allow,
                def,
            },
        });
        // A builtin's expansion spells its own paths (call-site ones).
        if bound.is_none() && !transparent(&source.ast, &source.text, &attrs) {
            self.opaque_macros.insert(mac);
        }
        self.rec_of_def.insert(def, mac);
        if let Some(name) = bound {
            self.declared
                .insert(mac, (declared::Declared::of(&name), name.into()));
        }
        self.note_features(mac, features);
        // Its deprecation, as a `macro_rules!` definition's (its
        // clients' invocations report it).
        self.note_deprecation(file, mac, deprecation);
        Ok(())
    }

    /// An invocation reached by collection.
    pub(crate) fn invocation(
        &mut self,
        k: &mut Crate,
        ctx: Ctx,
        node: NodeId,
        pos: InvPos,
        textual: u32,
    ) -> u32 {
        let text_node = if pos.in_module() {
            self.textual.push(TextNode::Inv {
                parent: textual,
                output: NONE,
            });
            let module = ctx.module as usize;
            if self.unexpanded.len() <= module {
                self.unexpanded.resize(module + 1, 0);
            }
            self.unexpanded[module] += 1;
            self.textual.len() as u32 - 1
        } else {
            NONE
        };
        let lo = k.files[ctx.file as usize].ast.node(node).span.lo;
        let parent = if self.parent_override != NONE {
            self.parent_override
        } else {
            cause_context(&self.files, ctx.file, lo)
        };
        self.found.push(Pending {
            ctx,
            node,
            pos,
            textual,
            text_node,
            parent,
            depth: self.depth,
            waiter: self.waiter,
            found: self.mark(k),
        });
        if text_node == NONE {
            textual
        } else {
            text_node
        }
    }

    /// A `use` leaf reached by collection at textual scope `textual`:
    /// indexes it for macro lookups during expansion.
    pub(crate) fn import(&mut self, k: &Crate, id: u32, textual: u32) {
        use names::imports::ImportKind;
        let import = &k.imports[id as usize];
        let scope = import.scope as usize;
        match import.kind {
            ImportKind::Single if import.underscore => return,
            ImportKind::SelfImport if import.underscore => return,
            ImportKind::Glob => {
                if self.import_next.len() <= id as usize {
                    self.import_next.resize(id as usize + 1, NONE);
                }
                if scope >= self.glob_imports.len() {
                    self.glob_imports.resize(scope + 1, (NONE, NONE));
                }
                let entry = &mut self.glob_imports[scope];
                if entry.0 != NONE {
                    self.import_next[entry.1 as usize] = id;
                    entry.1 = id;
                } else {
                    *entry = (id, id);
                }
                return;
            }
            ImportKind::Single => {
                if import.segs.1 == 1 && !import.absolute {
                    self.import_textual.insert(id, textual);
                }
            }
            // `use path::{self};` names a module a macro path may pass
            // through (`use crate::mem::{self, ..}`).
            ImportKind::SelfImport => {}
        }
        if self.import_next.len() <= id as usize {
            self.import_next.resize(id as usize + 1, NONE);
        }
        let word = scope >> 6;
        if word >= self.has_single_import.len() {
            self.has_single_import.resize(word + 1, 0);
        }
        self.has_single_import[word] |= 1u64 << (scope & 63);
        let key = names::binding_key(import.scope, Ns::Macro, import.name);
        match self.single_imports.get_mut(&key) {
            Some((_, last)) => {
                self.import_next[*last as usize] = id;
                *last = id;
            }
            None => {
                self.single_imports.insert(key, (id, id));
            }
        }
    }

    #[inline]
    pub(super) fn single_import_head(&self, scope: u32, name: NameId) -> u32 {
        let word = (scope as usize) >> 6;
        if self
            .has_single_import
            .get(word)
            .is_none_or(|&w| (w & (1u64 << (scope & 63))) == 0)
        {
            return NONE;
        }
        let key = names::binding_key(scope, Ns::Macro, name);
        self.single_imports.get(&key).map_or(NONE, |c| c.0)
    }

    #[inline]
    pub(super) fn glob_import_head(&self, scope: u32) -> u32 {
        self.glob_imports
            .get(scope as usize)
            .map_or(NONE, |&(first, _)| first)
    }

    /// Interns the parse names of a module file when collection first
    /// reaches it.
    pub(crate) fn reach_file(&mut self, k: &mut Crate, file: u32) {
        if self.reached.len() <= file as usize {
            self.reached.resize(file as usize + 1, false);
        }
        if !std::mem::replace(&mut self.reached[file as usize], true) {
            let source = &k.files[file as usize];
            names::load::intern_parse_names(&mut k.names, &source.ast, &source.text);
        }
    }

    /// Whether the module item `outer` has `#[macro_use]`.
    pub(crate) fn macro_use(&mut self, k: &Crate, file: u32, outer: NodeId) -> bool {
        let source = &k.files[file as usize];
        self.effective_attrs(&source.ast, &source.text, file, outer)
            .is_ok_and(|attrs| walk::has_word_attr(&source.ast, &source.text, &attrs, "macro_use"))
    }

    /// Whether the macro whose syntax is at `offset` of unit `file` allows
    /// gated cfg option feature `feature`.
    fn allows_cfg(&self, file: u32, offset: u32, feature: &str) -> bool {
        Allowance::FEATURES
            .iter()
            .find(|&&(name, _)| name == feature)
            .is_some_and(|&(_, allowance)| self.allows(file, offset, allowance))
    }

    /// Whether the syntax at `offset` of unit `file` was produced by a
    /// `macro_rules!` expansion whose definition allows `feature`: the
    /// expansion of the syntax's own hygiene context, as rustc's
    /// `Span::allows_unstable`. Syntax forwarded from a call site keeps
    /// the call site's context.
    pub fn allows(&self, file: u32, offset: u32, feature: Allowance) -> bool {
        let context = syntax_context(&self.files, file, offset);
        if context == 0 || context == INHERIT {
            return false;
        }
        let inv = &self.invocations[context as usize - 1];
        matches!(
            self.macros[inv.mac as usize].kind,
            MacroKind::Rules { allow, .. } if allow.grants(feature)
        )
    }

    /// The last expansion mark of the syntax at `offset` of unit `file`
    /// (its [`syntax_context`]), if any, and where the macro's rules spell
    /// the token; a procedural or builtin macro's output has no marks
    /// below its expansion's.
    pub(crate) fn mark_at(&self, file: u32, offset: u32) -> Option<(u32, Option<(u32, u32)>)> {
        let mut f = file;
        let mut off = offset;
        let origin = loop {
            let info = &self.files[f as usize];
            if off < info.src_len {
                return None;
            }
            let origin = find_origin(info, off)?;
            if origin.context != INHERIT {
                if origin.context == 0 {
                    return None;
                }
                break origin;
            }
            f = origin.file;
            off = origin.src_lo + (off - origin.lo).min(origin.src_hi - origin.src_lo);
        };
        let mac = self.invocations[origin.context as usize - 1].mac;
        let info = &self.files[f as usize];
        let apart = info.apart.partition_point(|a| a.0 <= off);
        let apart = apart.checked_sub(1).map(|at| info.apart[at]);
        let written = match self.macros[mac as usize].kind {
            MacroKind::Rules { .. } if apart.is_some_and(|a| off < a.1) => apart.map(|a| a.2),
            MacroKind::Rules { file, .. } if file == origin.file => {
                let len = origin.src_hi - origin.src_lo;
                let src_off = if len == 0 {
                    origin.src_lo
                } else {
                    origin.src_lo + (off - origin.lo).min(len - 1)
                };
                Some((origin.file, src_off))
            }
            _ => None,
        };
        Some((origin.context, written))
    }

    /// The defining module of the opaque `macro` whose body wrote the
    /// token at `offset` of unit `file`, if one did: where its paths
    /// resolve (rustc's def-site hygiene of macros 2.0).
    pub(crate) fn def_site_module(&self, file: u32, offset: u32) -> Option<u32> {
        if self.opaque_macros.is_empty() {
            return None;
        }
        let context = syntax_context(&self.files, file, offset);
        if context == 0 || context == INHERIT {
            return None;
        }
        let mac = self.invocations[context as usize - 1].mac;
        self.opaque_macros
            .contains(&mac)
            .then(|| self.macros[mac as usize].module)
    }

    /// Whether a derive that expansion implements wrote the token at
    /// `offset` of unit `file`.
    pub(crate) fn derived(&self, file: u32, offset: u32) -> bool {
        let context = syntax_context(&self.files, file, offset);
        (context as usize)
            .checked_sub(1)
            .and_then(|at| self.declared.get(&self.invocations.get(at)?.mac))
            .is_some_and(|(declared, _)| matches!(declared, declared::Declared::Derivable(_)))
    }

    /// The macro crate and expansion context of the token at `offset` of
    /// unit `file`, when a procedural macro spelled it with a def-site
    /// span.
    pub(crate) fn procedural_def_site(&self, file: u32, offset: u32) -> Option<(u32, u32)> {
        self.files
            .get(file as usize)?
            .def_site
            .binary_search(&offset)
            .ok()?;
        let context = syntax_context(&self.files, file, offset);
        let inv = self.invocations.get((context as usize).checked_sub(1)?)?;
        match self.macros[inv.mac as usize].kind {
            MacroKind::Procedural { krate, .. } => Some((krate, context)),
            _ => None,
        }
    }

    /// The value of attribute token `node` of unit `file` (spelled in
    /// `src`) when it is a captured string literal.
    pub(crate) fn captured_str(
        &self,
        file: u32,
        src: &str,
        node: &crate::tree::Node,
    ) -> Option<String> {
        let allowance = |_, _: &str| true;
        let captured = self.cfg_ext(file, 0, &allowance).captured?;
        crate::configuration::captured_str(src, captured, node)
    }

    /// The one token of the fragment that stands at opaque attribute node
    /// `node` of unit `file` (spelled in `src`), if it has just one.
    pub(crate) fn captured_token(
        &self,
        file: u32,
        src: &str,
        node: &crate::tree::Node,
    ) -> Option<crate::tree::Node> {
        let opaques = &self.files[file as usize].opaques;
        let at = opaques
            .binary_search_by_key(&node.span.lo, |found| found.lo)
            .ok()?;
        let OpaqueRoot::Nodes { last, .. } = opaques[at].root else {
            return None;
        };
        let fragments = self.engine.macros.fragments.source().ast;
        let span = fragments.node(NodeId::from_index(last)).span;
        let token = crate::lexer::Lexer::new(&src[span.range()]).next_token()?;
        let token = token
            .ok()
            .filter(|token| token.span.hi == span.hi - span.lo)?;
        Some(crate::tree::Node {
            kind: crate::tree::NodeKind::Token(token.kind),
            span,
            ..*node
        })
    }

    pub(crate) fn cfg_ext<'a>(
        &'a self,
        file: u32,
        slot_lo: u32,
        allowance: &'a dyn Fn(u32, &str) -> bool,
    ) -> crate::configuration::Ext<'a> {
        crate::configuration::Ext {
            captured: Some(crate::configuration::Captured {
                refs: &self.files[file as usize].opaques,
                fragments: self.engine.macros.fragments.source().ast,
                unit: None,
                literal_error_at: slot_lo,
            }),
            allowance: Some(allowance),
        }
    }

    /// Whether a `panic!`, `unreachable!` or `assert!` written at `offset`
    /// of unit `file` takes the 2021 edition's form (rustc's
    /// `use_panic_2021`): by the edition of the first syntax up its
    /// expansions that no macro granting `edition_panic` wrote
    /// (`debug_assert!`'s is its caller's).
    fn panics_2021(&self, k: &Crate, mut file: u32, mut offset: u32) -> bool {
        loop {
            let context = syntax_context(&self.files, file, offset);
            if context == 0 || context == INHERIT {
                break;
            }
            let inv = &self.invocations[context as usize - 1];
            let granted = self.features_of(inv.mac);
            if !granted.iter().any(|f| &**f == "edition_panic") {
                break;
            }
            (file, offset) = (inv.file, inv.original.lo);
        }
        self.edition_at(k, file, offset).at_least_2021()
    }

    /// The physical location of `offset` in unit `file`.
    pub fn physical(&self, file: u32, offset: u32) -> (u32, u32) {
        physical(&self.files, file, offset)
    }

    /// The syntax that physically caused the expansion of the invocation
    /// at `offset` of unit `file`: the outermost call site along the
    /// hygiene contexts of its syntax, as rustc's `expansion_cause`.
    /// Included syntax is unhygienic, so it is its own cause.
    fn cause_site(&self, mut file: u32, mut offset: u32) -> (u32, u32) {
        loop {
            let context = syntax_context(&self.files, file, offset);
            if context == 0 || context == INHERIT {
                return (file, offset);
            }
            let inv = &self.invocations[context as usize - 1];
            file = inv.file;
            offset = inv.original.lo;
        }
    }

    /// How many expansions produced the syntax at `offset` of unit `file`.
    fn depth_at(&self, file: u32, mut offset: u32) -> u32 {
        let mut depth = 0;
        while let Some(inv) = (self.invocations.iter())
            .find(|inv| inv.file == file && inv.generated.lo <= offset && offset < inv.generated.hi)
        {
            depth += 1;
            offset = inv.original.lo;
        }
        depth
    }

    fn frame(&self, k: &Crate, inv: &InvRec) -> String {
        let (file, offset) = self.physical(inv.file, inv.original.lo);
        let rec = &self.macros[inv.mac as usize];
        self.frame_of(k, rec, file, offset)
    }

    fn frame_of(&self, k: &Crate, rec: &MacroRec, file: u32, offset: u32) -> String {
        let name = k.name(rec.name);
        match rec.kind {
            MacroKind::Builtin(_) | MacroKind::Attr(_) => {
                format!("  in macro {name} at file {file}: {offset}; builtin")
            }
            MacroKind::Procedural { .. } => {
                format!("  in macro {name} at file {file}: {offset}; procedural")
            }
            MacroKind::Rules {
                file: def_file,
                node,
                def,
                ..
            } => {
                // An imported macro names its crate, by its place among the
                // graph's identities.
                if node == NONE {
                    let c = k.imported.macro_origin(def);
                    let c = c.map_or(0, |(c, _)| k.imported.graph.place(c));
                    return format!(
                        "  in macro {name} at file {file}: {offset}; from crate metadata {c}"
                    );
                }
                let node = k.files[def_file as usize]
                    .ast
                    .node(NodeId::from_index(node));
                let (def_file, def_offset) = self.physical(def_file, node.span.lo);
                format!(
                    "  in macro {name} at file {file}: {offset}; defined at file {def_file}: {def_offset}"
                )
            }
        }
    }

    /// Where the unit's own crate caused the syntax at `at` in expansion
    /// context `context`: the innermost call site in that crate's files,
    /// as rustc moves a span inside another crate's macro. `None` when
    /// that crate has no part in it.
    fn use_site(&self, k: &Crate, at: (u32, u32), mut context: u32) -> Option<(u32, u32)> {
        let own = self.config.session.as_ref().map_or(0, |s| s.krate);
        let foreign =
            |file: u32| self.imported_unit(file).is_some() || k.crate_of_file(file) != own;
        let mut site = self.physical(at.0, at.1);
        while foreign(site.0) && context != 0 && context != INHERIT {
            let inv = &self.invocations[context as usize - 1];
            site = self.physical(inv.file, inv.original.lo);
            context = inv.parent;
        }
        (!foreign(site.0)).then_some(site)
    }

    /// `message` at unit offset `at` under expansion context `context`:
    /// its physical location, which the report then knows, and ancestry.
    fn error_at(
        &self,
        k: &Crate,
        at: (u32, u32),
        context: u32,
        message: Cow<'static, str>,
    ) -> ExpandError {
        let mut notes = Vec::new();
        self.frames(k, context, &mut notes);
        let (file, offset) = self.told(k, at, context);
        ExpandError {
            file,
            offset,
            message,
            notes,
        }
    }

    /// The physical location of `at` under expansion context `context`,
    /// told to the report with where the unit's own crate caused it.
    fn told(&self, k: &Crate, at: (u32, u32), context: u32) -> (u32, u32) {
        let physical = self.physical(at.0, at.1);
        self.tell(k, physical, at, context);
        physical
    }

    /// Tells the report that the error stated at `stated` is caused at
    /// `at` under expansion context `context`.
    fn tell(&self, k: &Crate, stated: (u32, u32), at: (u32, u32), context: u32) {
        if crate::diagnostics::active() {
            let site = self.use_site(k, at, context);
            crate::diagnostics::locate(&self.files, stated, site);
        }
    }

    /// The ancestry lines of context `context`, innermost first.
    fn frames(&self, k: &Crate, mut context: u32, out: &mut Vec<String>) {
        while context != 0 && context != INHERIT {
            let inv = &self.invocations[context as usize - 1];
            out.push(self.frame(k, inv));
            context = inv.parent;
        }
    }
}

/// Whether `#[rustc_macro_transparency = "semitransparent"]` (or
/// `"transparent"`) makes a `macro` item's body resolve like a
/// `macro_rules!` body.
fn transparent(
    ast: &crate::syntax::Ast,
    src: &str,
    attrs: &[crate::configuration::AttrEffect],
) -> bool {
    use crate::attr::{AttrInput, AttrKind};
    let forest = ast.attr_forest();
    attrs.iter().any(|effect| match effect.attr.kind {
        AttrKind::Normal(item) => {
            item.path.is_word(forest, src, "rustc_macro_transparency")
                && matches!(item.input, AttrInput::Value { .. })
                && !src[effect.attr.span.range()].contains("\"opaque\"")
        }
        AttrKind::Doc(_) => false,
    })
}

/// Reads `#[macro_export]` and its `local_inner_macros` argument.
fn macro_export(
    ast: &crate::syntax::Ast,
    src: &str,
    attrs: &[crate::configuration::AttrEffect],
) -> (bool, bool) {
    use crate::attr::{AttrInput, AttrKind};
    let forest = ast.attr_forest();
    for effect in attrs {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        if !item.path.is_word(forest, src, "macro_export") {
            continue;
        }
        let local_inner = match item.input {
            AttrInput::Group(group) => forest.children(group).any(|id| {
                let node = forest.node(id);
                matches!(node.kind, crate::tree::NodeKind::Token(TokenKind::Ident))
                    && &src[node.span.range()] == "local_inner_macros"
            }),
            _ => false,
        };
        return (true, local_inner);
    }
    (false, false)
}

/// The hygiene context of the syntax at `offset` of unit `file`.
pub fn syntax_context(files: &[FileInfo], file: u32, offset: u32) -> u32 {
    marked_origin(files, file, offset).map_or(0, |origin| origin.context)
}

/// The origin that gives the syntax at `offset` of unit `file` its hygiene
/// context, if any does: source text's is the root.
fn marked_origin(files: &[FileInfo], mut file: u32, mut offset: u32) -> Option<&OriginRec> {
    loop {
        let info = &files[file as usize];
        if offset < info.src_len {
            return None;
        }
        let origin = find_origin(info, offset)?;
        if origin.context != INHERIT {
            return (origin.context != 0).then_some(origin);
        }
        file = origin.file;
        offset = origin.src_lo + (offset - origin.lo).min(origin.src_hi - origin.src_lo);
    }
}

/// The expansion that caused the syntax at `offset` of unit `file`: its
/// hygiene context, except that included syntax, which is unhygienic,
/// keeps its `include!` as the cause of invocations and diagnostics.
pub fn cause_context(files: &[FileInfo], mut file: u32, mut offset: u32) -> u32 {
    loop {
        let info = &files[file as usize];
        if offset < info.src_len {
            return 0;
        }
        if let Some(include) = include_at(info, offset) {
            return include.cause;
        }
        let Some(origin) = find_origin(info, offset) else {
            return 0;
        };
        if origin.context != INHERIT {
            return origin.context;
        }
        file = origin.file;
        offset = origin.src_lo + (offset - origin.lo).min(origin.src_hi - origin.src_lo);
    }
}

/// The installed include whose copy holds `offset`.
fn include_at(info: &FileInfo, offset: u32) -> Option<&IncludeRange> {
    let at = info.includes.partition_point(|r| r.lo <= offset);
    info.includes[..at]
        .last()
        .filter(|include| offset <= include.hi)
}

/// The requested path of the source that physically holds `offset` of
/// unit `file`: a unit's own path, or the path an included copy was
/// requested by.
pub fn requested_path(files: &[FileInfo], mut file: u32, mut offset: u32) -> &str {
    loop {
        let info = &files[file as usize];
        if offset < info.src_len {
            return &info.path;
        }
        if let Some(include) = include_at(info, offset) {
            return &include.path;
        }
        let Some(origin) = find_origin(info, offset) else {
            return &info.path;
        };
        file = origin.file;
        offset = origin.src_lo + (offset - origin.lo).min(origin.src_hi - origin.src_lo);
    }
}

/// A requested path with redundant interior `.` components removed; a
/// leading `./`, `..` and symlink aliases stay as requested.
pub fn normalize_requested(path: &std::path::Path) -> String {
    path.components()
        .collect::<std::path::PathBuf>()
        .to_string_lossy()
        .into_owned()
}

/// The physical source location of `offset` of unit `file`.
pub fn physical(files: &[FileInfo], mut file: u32, mut offset: u32) -> (u32, u32) {
    loop {
        let info = &files[file as usize];
        if offset < info.src_len {
            return (file, offset);
        }
        let Some(origin) = find_origin(info, offset) else {
            return (file, offset.min(info.src_len));
        };
        file = origin.file;
        let len = origin.src_hi - origin.src_lo;
        offset = origin.src_lo + (offset - origin.lo).min(len.saturating_sub(1));
        if len == 0 {
            offset = origin.src_lo;
        }
    }
}

fn find_origin(info: &FileInfo, offset: u32) -> Option<&OriginRec> {
    let at = info.origins.partition_point(|origin| origin.lo <= offset);
    if at == 0 {
        return None;
    }
    let origin = &info.origins[at - 1];
    // The space after a generated token belongs to it.
    (offset <= origin.hi).then_some(origin)
}

/// Two distinct units: `a` mutably and `b` for reading.
fn two_files(
    files: &mut [names::SourceFile],
    a: u32,
    b: u32,
) -> (&mut names::SourceFile, &mut names::SourceFile) {
    debug_assert_ne!(a, b);
    if a < b {
        let (low, high) = files.split_at_mut(b as usize);
        (&mut low[a as usize], &mut high[0])
    } else {
        let (low, high) = files.split_at_mut(a as usize);
        (&mut high[0], &mut low[b as usize])
    }
}

/// The lowest node ID in the subtree of `node`.
fn subtree_first(ast: &crate::syntax::Ast, node: NodeId) -> u32 {
    let mut first = node.index();
    let mut stack = vec![node];
    let mut children = Vec::new();
    while let Some(at) = stack.pop() {
        first = first.min(at.index());
        children.clear();
        walk::children(ast, at, &mut children);
        stack.extend(children.iter().copied());
    }
    first
}

/// The builtin macros a crate with the library prelude defines first.
pub const BUILTIN_COUNT: u32 = builtins::NAMES.len() as u32;

/// The expansion session.
struct Session<'p> {
    c: Collector,
    provider: &'p mut dyn ExpandProvider,
    /// The expansion worklist, first in first out: invocations, and eager
    /// builtins whose arguments are ready.
    queue: std::collections::VecDeque<Work>,
    undetermined: Vec<Work>,
    eagers: Vec<Eager>,
    recursion_limit: u32,
    crate_name: String,
    toks: Vec<Tok>,
    image: String,
    origins: Vec<OriginRec>,
    opaque_refs: Vec<OpaqueRef>,
    /// Reusable scratch buffer for `build_image`.
    build_meta_new: Vec<(Span, TokenKind)>,
    /// The `use` leaves being resolved for a macro lookup.
    importing: Vec<u32>,
    macro_search: search::MacroSearch,
    module_search: modules::ModuleSearch,
    /// The module each `use` leaf's whole path names, when every
    /// segment named it through a binding of the scope searched first
    /// (`direct`, set by [`Session::rooted_path_module`]): the same until
    /// a binding is replaced (`import_modules_at`, [`Crate::rebound`]).
    import_modules: FxMap<u32, (u32, u32)>,
    import_modules_at: u32,
    direct: bool,
    /// The sub-namespace of the macro namespace lookups search.
    want: attrs::Want,
    /// Environment lookups and resource reads by name and normalized
    /// requested path, each requested from the provider once.
    env_cache: FxMap<String, Option<Result<String, ()>>>,
    resources: FxMap<String, Option<Vec<u8>>>,
    /// The whole-graph crate being expanded: 0 for the root crate, `1 +
    /// i` for guest `i`.
    krate_now: u32,
    /// That crate's own environment: a guest's `--source-guest-env`
    /// variables, which its `env!` and `option_env!` read before the
    /// process environment.
    env_now: Vec<(String, String)>,
    /// The procedural macro crates and their hosts.
    procedural: procedural::server::Runtime,
    /// The tests of a `--test` crate.
    harness: harness::Harness,
    /// rustc's metavariable span table: the `$x` (unit, range and
    /// context) each span (physical range and context) recorded first.
    metavar_spans: FxMap<[u32; 4], [u32; 4]>,
    /// The first attribute no macro is declared for, reported once the
    /// crate's imports are resolved.
    missing_attr: Option<ExpandError>,
}

/// What a crate compiled as on the stable release channel is refused for
/// (rustc's E0554).
pub const STABLE_CHANNEL: &str = "`#![feature]` may not be used on the stable release channel";

/// A whole-graph guest crate (`--source-guest KEY@EDITION=PATH`):
/// expanded after the root crate and the guests before it, with its own
/// cfg options when `--source-guest-cfg` names it, else the root's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guest {
    /// What the command line and the graph know it by.
    pub key: String,
    /// Its crate name, its key unless `--source-guest-crate-name` gives
    /// another.
    pub name: String,
    pub path: std::path::PathBuf,
    pub cfg: Option<Vec<crate::configuration::CfgOption>>,
    /// Its own build-script environment (`--source-guest-env`), one
    /// value per variable, over the process environment.
    pub env: Vec<(String, String)>,
    /// Its own extern list (`--source-guest-extern`), in place of every
    /// earlier crate: names and the numbers of their crates.
    pub externs: Option<Vec<(String, u32)>>,
    /// Where its dep-info is written.
    pub dep_info: Option<std::path::PathBuf>,
    /// Whether it is compiled as on the stable release channel, where
    /// `#![feature]` is an error.
    pub stable: bool,
    /// Its `KEY@EDITION`.
    pub edition: crate::edition::Edition,
}

/// Expands and resolves the crate rooted at `root`.
pub fn expand_crate(
    mut root: names::RootSource,
    file_name: String,
    provider: &mut dyn ExpandProvider,
    config: &Config,
    crate_name: Option<String>,
    mut graph: crate::metadata::Graph,
    guests: &[Guest],
) -> Result<Expanded, ExpandError> {
    let stem = file_name_stem(&file_name);
    let mut config = config.clone();
    config.gate_cfgs = true;
    let source_core = graph.crates.iter().any(|a| a.is_source_core());
    let links_std = source_core && graph.crates.iter().any(|a| a.name == "std");
    let mut head = match source_core {
        true => names::load::RootHead::read(&root.text, &config),
        false => None,
    };
    // A crate its own `#![cfg]` removes is an empty one: neither its items
    // nor its attributes count, and the injection is any crate's. Its
    // syntax is checked all the same.
    if head.as_ref().is_some_and(|head| head.removed) {
        let removed = names::RootSource {
            text: std::mem::take(&mut root.text),
            path: root.path.clone(),
            identity: root.identity.clone(),
        };
        names::load::load(removed, None, provider, &config, true).map_err(plain)?;
        head = Some(names::load::RootHead::default());
    }
    if let Some(head) = &head {
        graph.decline(head.no_std, head.no_core);
    }
    // A `no_std` client of a source core (the consumers) gets rustc's
    // injection (`rustc_builtin_macros::standard_library_imports`): the
    // core's `macro_use`, its edition prelude as `#[prelude_import]` and
    // `compiler_builtins`, appended so the root's offsets stay; it is then
    // a `no_core` source client with that source prelude. A root that
    // links std gets its prelude and `macro_use`; one that declares its
    // own `#[prelude_import]`, std, keeps it.
    let mut own = None;
    if let Some(head) = head
        && (head.no_std || links_std)
        && !head.no_core
    {
        let inject = !imports_prelude(&root.text, &config);
        let mut injection = match head.no_std {
            true if head.compiler_builtins => no_std_injection(config.edition, inject),
            true => no_std_injection(config.edition, inject) + NO_STD_BUILTINS,
            false => std_injection(config.edition, inject),
        };
        if harness::entrance(&config, 0) != Entrance::Main {
            let library = if head.no_std { "core" } else { "std" };
            injection.push_str(&harness::injection(library));
        }
        own = Some(root.text.len());
        root.text.push_str(&injection);
        config.no_prelude = true;
    }
    let mut loaded = names::load::load(root, own, provider, &config, true).map_err(plain)?;
    loaded.no_core |= own.is_some();
    config.cfg_features = loaded.cfg_features;
    config.no_prelude = loaded.no_core;
    // Names follow the walk: the crate, the root's parse names, the builtin
    // prelude, then what collection reaches (module names and module files'
    // parse names included).
    loaded.names = names::intern::Interner::new();
    loaded.names.intern("crate");
    names::load::intern_parse_names(
        &mut loaded.names,
        &loaded.files[0].ast,
        &loaded.files[0].text,
    );
    loaded.children.clear();
    let mut builtin_names = [NameId(0); BUILTIN_COUNT as usize];
    for (i, name) in builtins::NAMES.iter().enumerate() {
        builtin_names[i] = loaded.names.intern(name);
    }
    let prelude_names = loaded.names.count() as u32;
    let mut reached = vec![false; loaded.files.len()];
    reached[0] = true;
    let mut files = Vec::with_capacity(loaded.files.len());
    for (i, file) in loaded.files.iter().enumerate() {
        files.push(FileInfo {
            src_len: file.text.len() as u32,
            path: if i == 0 {
                normalize_requested(std::path::Path::new(&file_name))
            } else {
                loaded
                    .resume
                    .paths
                    .get(i)
                    .map_or_else(String::new, |path| normalize_requested(path))
            },
            ..FileInfo::default()
        });
    }
    crate::diagnostics::learn(&files);
    let mut engine = Engine::new();
    engine.macros.fragments.whole_statements = config.lists_definitions;
    let state = Box::new(State {
        config,
        engine,
        textual: vec![TextNode::Root],
        macros: Vec::new(),
        builtin_macro: [NONE; 13],
        invocations: Vec::new(),
        found: Vec::new(),
        outputs: Vec::new(),
        output: 0,
        marked: Vec::new(),
        procedural: false,
        found_attrs: Vec::new(),
        found_values: Vec::new(),
        gated: Vec::new(),
        attribute_values: FxMap::default(),
        late_notes: FxMap::default(),
        late_note_nodes: FxMap::default(),
        helper_scopes: FxMap::default(),
        derive_entries: Vec::new(),
        course_derived: Vec::new(),
        course_consumed: Vec::new(),
        test_macro: NONE,
        direct_test: false,
        expected_lints: Vec::new(),
        long_constants: RefCell::default(),
        held_lints: Vec::new(),
        unexpected: Default::default(),
        effects: Default::default(),
        files,
        depth: 1,
        parent_override: NONE,
        waiter: NONE,
        intro: 0,
        open_modules: Vec::new(),
        unexpanded: Vec::new(),
        rec_of_def: FxMap::default(),
        builtin_names,
        prelude_names,
        rules_at: FxMap::default(),
        reached,
        guest_reads: Vec::new(),
        entries: Vec::new(),
        include_identity: FxMap::default(),
        include_cache: FxMap::default(),
        import_textual: FxMap::default(),
        single_imports: FxMap::default(),
        has_single_import: Vec::new(),
        glob_imports: Vec::new(),
        opaque_macros: Default::default(),
        or_patterns: Vec::new(),
        import_next: Vec::new(),
        def_epoch: FxMap::default(),
        textual_cache: FxMap::default(),
        lint_chain: Vec::new(),
        deprecated: FxMap::default(),
        staged: false,
        deprecated_suggestion: false,
        decl_macro: false,
        macro_use_prelude: FxMap::default(),
        exported: Vec::new(),
        deprecated_attr: None,
        imported_units: FxMap::default(),
        dollar_sites: FxMap::default(),
        declared: FxMap::default(),
        derived_with: FxMap::default(),
        internal_unstable: FxMap::default(),
        allocators: Vec::new(),
        allocator_roots: 0,
        alloc_error_handler: false,
        guest_configs: Vec::new(),
    });
    let (recursion_limit, attr_name, (staged, suggestion, decl_macro)) =
        root_attributes(0, &loaded.files[0], &state.config)?;
    let mut state = state;
    state.staged = staged;
    state.deprecated_suggestion = suggestion;
    state.decl_macro = decl_macro;
    let crate_name = resolve_crate_name(crate_name, attr_name, stem)?;
    // A `no_core` crate has no builtin macro prelude.
    let builtins: &[NameId] = if loaded.no_core { &[] } else { &builtin_names };
    let mut c = collect::expansion_collector(loaded, state, builtins);
    // The imported crates' definitions follow the builtin macros and
    // precede the crate's own.
    crate::metadata::import::publish(&mut c.krate, graph);
    let mut session = Session {
        c,
        provider,
        queue: std::collections::VecDeque::new(),
        undetermined: Vec::new(),
        eagers: Vec::new(),
        recursion_limit,
        crate_name,
        toks: Vec::new(),
        image: String::new(),
        origins: Vec::new(),
        opaque_refs: Vec::new(),
        build_meta_new: Vec::new(),
        importing: Vec::new(),
        macro_search: Default::default(),
        module_search: Default::default(),
        import_modules: FxMap::default(),
        import_modules_at: 0,
        direct: false,
        want: attrs::Want::Bang,
        env_cache: FxMap::default(),
        resources: FxMap::default(),
        krate_now: 0,
        env_now: Vec::new(),
        procedural: Default::default(),
        harness: Default::default(),
        metavar_spans: Default::default(),
        missing_attr: None,
    };
    let completed = session.complete(guests);
    crate::diagnostics::learn(&session.state().files);
    completed?;
    let mut state = session.c.pa8.take().expect("expansion state");
    let mut krate = std::mem::replace(&mut session.c.krate, Crate::empty());
    krate.root_name = session.crate_name;
    krate.index_lang_structs();
    names::resolve::resolve_expanded(&mut krate, &state)
        .map_err(|error| error_with_token(&krate, &state, error))?;
    state.finish_lints(&krate)?;
    state.settle();
    Ok(Expanded { krate, state })
}

impl Expanded {
    /// Releases expansion-only tables, macro transcription arenas, and unused
    /// token-tree captures once expansion is complete (before typing).
    pub fn release_post_expand(&mut self, keep_macros: bool) {
        self.state.engine.release_post_expand();
        self.state.textual = Vec::new();
        self.state.textual_cache = FxMap::default();
        self.state.single_imports = FxMap::default();
        self.state.has_single_import = Vec::new();
        self.state.glob_imports = Vec::new();
        self.state.import_next = Vec::new();
        self.state.def_epoch = FxMap::default();
        self.state.found = Vec::new();
        self.state.found_attrs = Vec::new();
        self.state.unexpanded = Vec::new();
        self.state.reached = Vec::new();
        self.state.include_identity = FxMap::default();
        self.state.include_cache = FxMap::default();
        self.state.import_textual = FxMap::default();
        self.state.derived_with = FxMap::default();
        self.state.exported = Vec::new();
        self.state.macro_use_prelude = FxMap::default();
        self.state.helper_scopes = FxMap::default();
        for info in &mut self.state.files {
            info.metavars = Vec::new();
            info.def_site = Vec::new();
            info.spelled = Vec::new();
            info.forwards = Vec::new();
            info.retired = Vec::new();
            image::join_origins(&mut info.origins);
        }
        for (file, info) in self.krate.files.iter_mut().zip(&self.state.files) {
            // A `#[cfg($m)]` attribute reads its `meta` fragment where the
            // invocation holds it.
            let metas = info.opaques.iter().filter_map(|r| match r.root {
                OpaqueRoot::Meta {
                    input, first, end, ..
                } if first < end => Some(crate::syntax::CaptureId(input)),
                _ => None,
            });
            file.ast.release_post_expand(keep_macros, metas);
            if file.text.capacity() > file.text.len() + (file.text.len() >> 2) + 4096 {
                file.text.shrink_to_fit();
            }
        }
    }

    /// A later phase's error at `offset` of unit `file`: its physical
    /// location and the expansion ancestry of the syntax there.
    pub fn locate(&self, file: u32, offset: u32, message: &'static str) -> ExpandError {
        error_with_token(
            &self.krate,
            &self.state,
            NameError::new(file, offset, message),
        )
    }
}

fn plain(error: NameError) -> ExpandError {
    ExpandError {
        file: error.file,
        offset: error.offset,
        message: error.message,
        notes: Vec::new(),
    }
}

/// An error at `error.offset` of an image: its physical location and the
/// ancestry of the syntax there. A guest's file that failed before it
/// entered the registry is no image yet.
fn error_with_token(k: &Crate, state: &State, error: NameError) -> ExpandError {
    if error.unit || error.file as usize >= state.files.len() {
        let (file, offset, message) = (error.file, error.offset, error.message);
        let notes = Vec::new();
        return ExpandError {
            file,
            offset,
            message,
            notes,
        };
    }
    let context = cause_context(&state.files, error.file, error.offset);
    state.error_at(k, (error.file, error.offset), context, error.message)
}

/// The outcome of resolving an invocation's macro.
enum Resolved {
    Macro(u32),
    Undetermined,
    /// An attribute macro nothing declares ([`Session::missing_attr`]).
    Missing,
}

impl Session<'_> {
    fn state(&mut self) -> &mut State {
        self.c.pa8.as_deref_mut().expect("expansion state")
    }

    fn parts(&mut self) -> (&mut Crate, &mut State) {
        let state = self.c.pa8.as_deref_mut().expect("expansion state");
        (&mut self.c.krate, state)
    }

    /// Collects and expands the crate and its `guests` and resolves its
    /// imports, macro gates and definitions.
    fn complete(&mut self, guests: &[Guest]) -> Result<(), ExpandError> {
        self.import_macros();
        self.publish_procedural(guests)?;
        self.c
            .collect_root()
            .map_err(|error| self.name_error(error))?;
        let (k, state) = self.parts();
        state.source_collected(k);
        self.take_found()?;
        self.run()?;
        self.finish_harness()?;
        let (k, state) = self.parts();
        state.check_attribute_options(k, 0);
        if !guests.is_empty() {
            self.expand_guests(guests)?;
        }
        if let Some(error) = self.c.withheld.take() {
            return Err(self.name_error(error));
        }
        self.check_late_items()?;
        self.textual_imports();
        let (k, state) = self.parts();
        for (file, info) in k.files.iter_mut().zip(&state.files) {
            let configured = &file.configured;
            file.ast
                .settle_params(|ast, node| walk::active(ast, configured, node));
            if info.open_output || !configured.disabled.is_empty() {
                let mut retired: Vec<u32> = info.retired.iter().map(|r| r.end - 1).collect();
                retired.sort_unstable();
                retired.dedup();
                file.ast.settle_tails(retired, |ast, node| {
                    walk::active(ast, configured, node).is_none()
                });
            }
        }
        // The builtin `test` macro a direct `#[test]` demanded is defined
        // after every collected definition, before the primitives, unless a
        // path or alias reached it first; that one's import defines it later
        // (the reference's def numbers).
        if let Some(state) = self.c.pa8.as_deref()
            && state.direct_test
            && state.test_macro == NONE
            && self.c.krate.test_macro == NONE
        {
            let name = self.c.krate.names.intern("test");
            self.c.krate.prelude_macro(name);
        }
        self.c.finish_primitives();
        self.resolve_imports()?;
        self.check_gates()?;
        if let Some(error) = self.missing_attr.take() {
            return Err(error);
        }
        Ok(())
    }

    fn name_error(&self, error: NameError) -> ExpandError {
        let state = self.c.pa8.as_deref().expect("expansion state");
        error_with_token(&self.c.krate, state, error)
    }

    /// Queues the invocations the last collection found, in order.
    /// Expands each whole-graph guest after the crates before it: its
    /// root gets rustc's `no_std` injection (core's prelude and
    /// `#[macro_use] extern crate core`), its own textual scope and
    /// macro-use prelude, and its cfg options while it expands.
    fn expand_guests(&mut self, guests: &[Guest]) -> Result<(), ExpandError> {
        let root_name = self.c.krate.names.intern(&self.crate_name);
        self.c.krate.graph_root_name = Some(root_name);
        let root_config = self.state().config.clone();
        let root_limit = self.recursion_limit;
        let root_flags = (
            self.state().staged,
            self.state().deprecated_suggestion,
            self.state().decl_macro,
        );
        for (i, guest) in guests.iter().enumerate() {
            let error = |message: String| ExpandError {
                file: 0,
                offset: 0,
                message: message.into(),
                notes: Vec::new(),
            };
            let mut config = match &guest.cfg {
                Some(cfg) => root_config.with_options(cfg),
                None => root_config.clone(),
            };
            config.edition = guest.edition;
            let procedural = config.procedural.as_ref();
            if procedural.and_then(|p| p.crate_name.as_deref()) == Some(guest.key.as_str()) {
                config.set_proc_macro();
            }
            // Its reads are its own (its dep-info), and so are the
            // copies of what it includes, parsed in its edition.
            self.provider.take_reads();
            self.env_cache.clear();
            self.resources.clear();
            let state = self.state();
            state.include_identity.clear();
            state.include_cache.clear();
            let provided = self
                .provider
                .load(&guest.path)
                .map_err(|e| error(format!("cannot read guest {}: {e}", guest.path.display())))?;
            let mut text = crate::source::normalize(provided.bytes)
                .map_err(|_| error(format!("guest {} is not UTF-8", guest.key)))?;
            // The guest root's errors are at the unit it would take (a
            // parse error keeps its offset, as the reference's).
            let unit = self.c.krate.files.len() as u32;
            let parse = |text: &str| {
                let ast =
                    crate::syntax::parse_crate_with_docs(text, guest.edition, config.skip_docs);
                ast.map_err(|e| {
                    let e: crate::diagnostics::SourceError = e.into();
                    ExpandError {
                        file: unit,
                        offset: e.offset,
                        message: e.message.into(),
                        notes: Vec::new(),
                    }
                })
            };
            let mut ast = parse(&text)?;
            let mut attrs = walk::attr_effects_with(&ast, &text, &config, ast.root(), None)
                .map_err(|e| error(e.message.into()))?;
            // A crate its own `#![cfg]` removes is an empty one.
            if attrs.iter().any(|a| a.effect == Effect::Cfg(false)) {
                text.clear();
                attrs.clear();
                ast = parse(&text)?;
            }
            attrs.retain(|a| a.effect == Effect::Keep);
            if guest.stable
                && let Some(span) = walk::named_attrs(&ast, &text, &attrs, "feature").next()
            {
                return Err(ExpandError {
                    file: unit,
                    offset: span.lo,
                    message: STABLE_CHANNEL.into(),
                    notes: Vec::new(),
                });
            }
            let gates = crate::configuration::cfg_features(|feature| {
                walk::lists_word(&ast, &text, &attrs, "feature", feature)
            });
            let no_std = walk::has_word_attr(&ast, &text, &attrs, "no_std");
            let no_core = walk::has_word_attr(&ast, &text, &attrs, "no_core");
            for (bit, name) in [(1, "needs_allocator"), (2, "default_lib_allocator")] {
                if walk::has_word_attr(&ast, &text, &attrs, name) {
                    self.state().allocator_roots |= bit;
                }
            }
            let prelude = !declares_prelude_import(&ast, &text, &config);
            drop(ast);
            config.cfg_features = gates;
            let std_before = self
                .c
                .krate
                .guests
                .iter()
                .any(|g| self.c.krate.name(g.key) == "std");
            if no_std && !no_core {
                text.push_str(&no_std_injection(guest.edition, prelude));
            } else if !no_core && std_before {
                text.push_str(&std_injection(guest.edition, prelude));
            } else if !no_core {
                // rustc's injected `extern crate std` finds no crate
                // (E0463); the reference names the missing earlier crate
                // (probe `std-injection/a.rs`).
                let message = format!(
                    "guest crate `{}` needs a `std` crate before it: none of the session's earlier crates has that name",
                    guest.key
                );
                return Err(ExpandError {
                    file: unit,
                    offset: 0,
                    message: message.into(),
                    notes: Vec::new(),
                });
            }
            self.krate_now = i as u32 + 1;
            if self.builds_harness() {
                let library = if no_std { "core" } else { "std" };
                text.push_str(&harness::injection(library));
            }
            let root = names::RootSource {
                text,
                path: guest.path.clone(),
                identity: Some(provided.identity),
            };
            let files_before = self.c.krate.files.len();
            let plan = self.c.load_guest(&mut *self.provider, &config, root);
            for id in files_before..self.c.krate.files.len() {
                let path = if id == files_before {
                    normalize_requested(&guest.path)
                } else {
                    self.c
                        .resume
                        .paths
                        .get(id)
                        .map_or_else(String::new, |path| normalize_requested(path))
                };
                let src_len = self.c.krate.files[id].text.len() as u32;
                self.state().files.push(FileInfo {
                    src_len,
                    path,
                    ..FileInfo::default()
                });
            }
            let plan = plan.map_err(|e| self.name_error(e))?;
            let k = &mut self.c.krate;
            for (alias, target) in guest.externs.iter().flatten() {
                let alias = k.names.intern(alias);
                k.graph_externs.insert((self.krate_now, alias), *target);
            }
            let (name, key) = (k.names.intern(&guest.name), k.names.intern(&guest.key));
            k.guests.push(names::GuestRoot {
                name,
                key,
                lists_externs: guest.externs.is_some(),
                module: NONE,
                def: NONE,
                first_file: files_before as u32,
                edition: guest.edition,
                extern_prelude: NONE,
                prelude_import: NONE,
                source_prelude: NONE,
            });
            let krate = self.krate_now;
            self.env_now.clone_from(&guest.env);
            let root_file = &self.c.krate.files[files_before];
            // Its recursion limit is its own root's.
            let (limit, _, flags) = root_attributes(files_before as u32, root_file, &config)?;
            self.recursion_limit = limit;
            let state = self.state();
            state.guest_configs.push(config.clone());
            state.config = config;
            (state.staged, state.deprecated_suggestion, state.decl_macro) = flags;
            state.macro_use_prelude.clear();
            // A guest's root invocations start at the root depth, not at the
            // last expansion of the crate before it (`proc_macro`'s nested
            // `minimal_quote!` after std's deepest expansion).
            state.depth = 1;
            state.parent_override = NONE;
            state.waiter = NONE;
            state.intro = 0;
            state.textual.push(TextNode::Root);
            let textual = state.textual.len() as u32 - 1;
            self.c
                .collect_guest_root(plan, krate, textual)
                .map_err(|e| self.name_error(e))?;
            self.take_found()?;
            self.run()?;
            self.finish_harness()?;
            let (k, state) = self.parts();
            state.check_attribute_options(k, i as u32 + 1);
            if let Some(path) = &guest.dep_info {
                let reads = self.provider.take_reads();
                self.state().guest_reads.push((path.clone(), reads));
            }
        }
        self.env_now.clear();
        self.recursion_limit = root_limit;
        let state = self.state();
        state.config = root_config;
        (state.staged, state.deprecated_suggestion, state.decl_macro) = root_flags;
        Ok(())
    }

    fn take_found(&mut self) -> Result<(), ExpandError> {
        self.queue_found(false)
    }

    /// Queues what collection found: with `next` before everything queued,
    /// else after it.
    fn queue_found(&mut self, next: bool) -> Result<(), ExpandError> {
        let mut found = std::mem::take(&mut self.state().found);
        let mut attrs = std::mem::take(&mut self.state().found_attrs);
        let waiter = self.state().waiter;
        if waiter != NONE {
            self.eagers[waiter as usize].remaining += found.len() as u32;
        }
        if !self.state().found_values.is_empty() {
            self.parse_values()?;
            found.append(&mut self.state().found);
        }
        if next {
            for work in attrs.drain(..).rev() {
                self.queue.push_front(Work::Attr(work));
            }
            for work in found.drain(..).rev() {
                self.queue.push_front(Work::Invocation(work));
            }
        } else {
            self.queue.extend(found.drain(..).map(Work::Invocation));
            self.queue.extend(attrs.drain(..).map(Work::Attr));
        }
        self.state().found = found;
        self.state().found_attrs = attrs;
        Ok(())
    }

    fn run(&mut self) -> Result<(), ExpandError> {
        let mut progress = false;
        let mut force = false;
        loop {
            let pending = match self.queue.pop_front() {
                Some(Work::Invocation(pending)) => pending,
                Some(Work::Finish(waiter)) => {
                    progress = true;
                    self.finish_eager(waiter)?;
                    continue;
                }
                Some(Work::Attr(work)) if self.is_course_derive(&work) => {
                    progress = true;
                    self.apply_course_derive(&work)?;
                    continue;
                }
                Some(Work::Attr(work)) => {
                    match self.resolve_attr(&work, force)? {
                        Resolved::Undetermined => self.undetermined.push(Work::Attr(work)),
                        Resolved::Missing => {
                            self.finish_attr_textual(&work);
                            progress = true;
                        }
                        Resolved::Macro(mac) => {
                            progress = true;
                            self.apply_attr(&work, mac)?;
                        }
                    }
                    continue;
                }
                None if self.undetermined.is_empty() => break,
                None => {
                    self.queue.extend(self.undetermined.drain(..));
                    force = !progress;
                    progress = false;
                    continue;
                }
            };
            match self.resolve(&pending, force)? {
                Resolved::Undetermined => self.undetermined.push(Work::Invocation(pending)),
                Resolved::Missing => unreachable!("only attributes may be missing"),
                Resolved::Macro(mac) => {
                    progress = true;
                    self.check_deprecated(&pending, mac)?;
                    self.expand(pending, mac)?;
                }
            }
        }
        Ok(())
    }

    /// Reports the first active item that breaks its owner's definition
    /// rule where an `item` fragment brought it or an attribute macro might
    /// have replaced it, where it is spelled and without ancestry (rustc
    /// validates the expanded crate). The fewest expansions deep comes
    /// first.
    fn check_late_items(&mut self) -> Result<(), ExpandError> {
        let (k, state) = self.parts();
        let mut first: Option<(u32, u32, crate::syntax::Unfit)> = None;
        for (at, file) in k.files.iter_mut().enumerate() {
            file.configured.settle_removed();
            let disabled = &file.configured.disabled;
            for unfit in config::unfit_items(&file.ast, disabled, 0, true) {
                let depth = state.depth_at(at as u32, unfit.offset);
                if first.is_none_or(|(least, _, _)| depth < least) {
                    first = Some((depth, at as u32, unfit));
                }
            }
        }
        let Some((_, file, unfit)) = first else {
            return Ok(());
        };
        let (file, offset) = state.physical(file, unfit.offset);
        Err(ExpandError {
            file,
            offset,
            message: unfit.kind.message().into(),
            notes: Vec::new(),
        })
    }

    /// Hands the `macro_rules!` macros that single-segment `use` leaves
    /// name in textual scope to import resolution.
    fn textual_imports(&mut self) {
        let mut leaves: Vec<(u32, u32)> = self
            .state()
            .import_textual
            .iter()
            .map(|(&id, &textual)| (id, textual))
            .collect();
        leaves.sort_unstable();
        for (id, textual) in leaves {
            let import = self.c.krate.imports[id as usize];
            let segments = self.import_segments(id);
            let name = self.intern_span(import.file, segments[0].0);
            let Some(mac) = self.textual_lookup(textual, name) else {
                continue;
            };
            if let MacroKind::Rules { def, .. } = self.state().macros[mac as usize].kind {
                self.c.krate.macro_imports.insert(id, def);
            }
        }
    }

    // ----- resolution ---------------------------------------------------

    fn resolve(&mut self, p: &Pending, force: bool) -> Result<Resolved, ExpandError> {
        let file = p.ctx.file as usize;
        let ast = &self.c.krate.files[file].ast;
        let node = ast.node(p.node);
        let Kind::Macro { path, .. } = node.kind else {
            unreachable!("an invocation is a macro node");
        };
        let lo = node.span.lo;
        let (segments, absolute): (Vec<(Span, bool)>, bool) = match ast.node(path).kind {
            Kind::Path { segments, absolute } => (
                ast.list(segments)
                    .iter()
                    .map(|&raw| (ast.node(NodeId::from_index(raw)).span, false))
                    .collect(),
                absolute,
            ),
            _ => (vec![(ast.node(path).span, true)], false),
        };
        let mut blocked = false;
        if absolute {
            // A `::`-rooted macro path names a macro of an extern prelude
            // crate, or of the crate root before edition 2018.
            let at = (p.ctx.module, p.ctx.scope);
            return match self.rooted_path_macro(p.ctx.file, at, true, &segments, &mut blocked) {
                Some((mac, access)) if self.c.krate.accessible(access, p.ctx.module) => {
                    Ok(Resolved::Macro(mac))
                }
                None if blocked && !force => Ok(Resolved::Undetermined),
                _ => self.unresolved(p, lo),
            };
        }
        let found = if segments.len() == 1 {
            let name = self.intern_span(p.ctx.file, segments[0].0);
            // An imported `local_inner_macros` body's `name!` is
            // `$crate::name!`.
            let local_inner = match self.c.pa8.as_deref() {
                Some(state) => state.local_inner_scope(&self.c.krate, p.ctx.file, segments[0].0.lo),
                None => None,
            };
            let found = match local_inner {
                Some(scope) => self
                    .scope_macro(scope, name, p.ctx.module, &mut blocked)
                    .map(|(mac, _)| mac),
                None => self.textual_lookup(p.textual, name),
            };
            match found {
                Some(mac) => Some(mac),
                None if local_inner.is_some() => None,
                None => {
                    // A path an opaque `macro` body wrote resolves at its
                    // definition first (std's `syscall!` names `weak!`).
                    let def_site = self.state().def_site_module(p.ctx.file, segments[0].0.lo);
                    let found = def_site
                        .and_then(|module| {
                            let scope = self.c.krate.modules[module as usize].scope;
                            self.lexical_macro(scope, name, &mut blocked)
                                .map(|(mac, _)| mac)
                        })
                        .or_else(|| self.scope_lookup(p, name, &mut blocked));
                    if found.is_none() && !blocked {
                        blocked = self.textual_blocked(p.textual);
                    }
                    found
                }
            }
        } else {
            // A macro the module may not name is not there.
            (self.path_lookup(p, &segments, &mut blocked))
                .filter(|&(_, access)| self.c.krate.accessible(access, p.ctx.module))
                .map(|(mac, _)| mac)
        };
        match found {
            Some(mac) => Ok(Resolved::Macro(mac)),
            None if blocked && !force => Ok(Resolved::Undetermined),
            None => self.unresolved(p, lo),
        }
    }

    fn unresolved(&mut self, p: &Pending, lo: u32) -> Result<Resolved, ExpandError> {
        let message: Cow<'static, str> = match self.c.krate.unusable_at(p.ctx.file, lo) {
            Some(message) => message.to_owned().into(),
            None => "unresolved macro is not in textual scope or path scope".into(),
        };
        let (k, state) = self.parts();
        Err(state.error_at(k, (p.ctx.file, lo), p.parent, message))
    }

    fn intern_span(&mut self, file: u32, span: Span) -> NameId {
        let k = &mut self.c.krate;
        let text = &k.files[file as usize].text[span.range()];
        k.names.intern_ident(text)
    }

    /// The nearest `macro_rules!` macro `name` in textual scope from node
    /// `start`, walking past unexpanded invocations as rustc does while
    /// expanding. A name no definition has is absent at once. Results are
    /// cached by start node, and a walk stops at a node an earlier lookup
    /// of the name started from; a cached result holds until another
    /// definition of the name appears.
    fn textual_lookup(&mut self, start: u32, name: NameId) -> Option<u32> {
        let state = self.state();
        let &epoch = state.def_epoch.get(&name)?;
        let key = |node: u32| (u64::from(node) << 32) | u64::from(name.0);
        let mut at = start;
        let found = loop {
            if let Some(&(found, cached)) = state.textual_cache.get(&key(at))
                && cached == epoch
            {
                break found;
            }
            match state.textual[at as usize] {
                TextNode::Root => break NONE,
                TextNode::Def {
                    name: found,
                    mac,
                    parent,
                } => {
                    if found == name {
                        break mac;
                    }
                    at = parent;
                }
                TextNode::Inv { parent, output } => {
                    at = if output == NONE {
                        parent
                    } else {
                        redirect(&mut state.textual, output)
                    };
                }
            }
        };
        state.textual_cache.insert(key(start), (found, epoch));
        (found != NONE).then_some(found)
    }

    /// Whether the textual scope chain from `at` passes an unexpanded item
    /// or statement invocation, which may still define a macro there.
    fn textual_blocked(&mut self, mut at: u32) -> bool {
        let state = self.state();
        loop {
            match state.textual[at as usize] {
                TextNode::Root => return false,
                TextNode::Def { parent, .. } => at = parent,
                TextNode::Inv { output: NONE, .. } => return true,
                TextNode::Inv { output, .. } => at = redirect(&mut state.textual, output),
            }
        }
    }

    /// The macro a name-resolution binding names.
    fn macro_of_def(&mut self, def: u32) -> Option<u32> {
        let k = &self.c.krate;
        let d = k.defs[def as usize];
        match d.kind {
            names::DefKind::BuiltinMacro if def == k.test_macro => Some(self.test_macro(d.name)),
            names::DefKind::BuiltinMacro if def == k.library.option_env => {
                Some(self.builtin_macro(Builtin::OptionEnv as usize))
            }
            names::DefKind::BuiltinMacro => {
                let index = (def - 1) as usize;
                Some(self.builtin_macro(index))
            }
            names::DefKind::Macro => self.state().rec_of_def.get(&def).copied(),
            _ => None,
        }
    }

    fn builtin_macro(&mut self, index: usize) -> u32 {
        if self.state().builtin_macro[index] == NONE {
            // `option_env` is past the prelude's names (its name is its
            // library definition's).
            let name = match self.state().builtin_names.get(index) {
                Some(&name) => name,
                None => self.c.krate.names.intern(Builtin::ALL[index].name()),
            };
            let state = self.state();
            state.builtin_macro[index] = state.macros.len() as u32;
            state.macros.push(MacroRec {
                name,
                module: 0,
                context: 0,
                introduction: 0,
                kind: MacroKind::Builtin(Builtin::ALL[index]),
            });
        }
        self.state().builtin_macro[index]
    }

    fn module_blocked(&mut self, module: u32) -> bool {
        let state = self.state();
        state
            .unexpanded
            .get(module as usize)
            .is_some_and(|&count| count > 0)
    }

    /// A single-segment name in the lexical scopes, the module and the
    /// builtin prelude.
    fn scope_lookup(&mut self, p: &Pending, name: NameId, blocked: &mut bool) -> Option<u32> {
        if let Some((mac, _)) = self.lexical_macro(p.ctx.scope, name, blocked) {
            return Some(mac);
        }
        let at = (
            p.ctx.file,
            self.c.krate.files[p.ctx.file as usize]
                .ast
                .node(p.node)
                .span
                .lo,
        );
        self.prelude_macro(name, p.ctx.module, at)
    }

    /// `name` in the scopes from `scope` up to its module.
    fn lexical_macro(
        &mut self,
        mut scope: u32,
        name: NameId,
        blocked: &mut bool,
    ) -> Option<(u32, u32)> {
        loop {
            let s = self.c.krate.scopes[scope as usize];
            if let Some(found) = self.scope_macro(scope, name, s.module, blocked) {
                return Some(found);
            }
            if s.kind == names::ScopeKind::Module {
                if self.module_blocked(s.module) {
                    *blocked = true;
                }
                return None;
            }
            scope = s.parent;
        }
    }

    /// The macro and access `name` has in `scope` itself for module
    /// `viewer`: its binding, else a `use` leaf of the scope that names a
    /// macro, resolved on demand. A binding or a single leaf hides what
    /// the scope's globs give, also where `viewer` may not use it.
    fn scope_macro(
        &mut self,
        scope: u32,
        name: NameId,
        viewer: u32,
        blocked: &mut bool,
    ) -> Option<(u32, u32)> {
        if let Some(binding) = self.c.krate.binding(scope, Ns::Macro, name) {
            let (def, access) = (binding.def, binding.access);
            if let Some(mac) = self.macro_of_def(def)
                && self.kind_fits(mac)
            {
                let visible = self.c.krate.accessible(access, viewer);
                return visible.then_some((mac, access));
            }
        }
        if self.importing.is_empty() {
            self.macro_search.begin();
        }
        let mut at = self.state().single_import_head(scope, name);
        while at != NONE {
            let id = at;
            at = self.state().import_next[id as usize];
            let mark = self.macro_search.mark();
            if let Some(mac) = self.single_import(id, blocked)
                && self.kind_fits(mac)
            {
                if !self.imports_for(id, viewer) {
                    self.macro_search.forget_partial(mark);
                    return None;
                }
                let access = self.c.krate.imports[id as usize].access;
                return Some((mac, access));
            }
        }
        let mut at = self.state().glob_import_head(scope);
        while at != NONE {
            let id = at;
            at = self.state().import_next[id as usize];
            // The `#[prelude_import]` binds nothing in its scope.
            if id == self.c.krate.prelude_import || !self.imports_for(id, viewer) {
                continue;
            }
            if let Some(found) = self.glob_import(id, name, viewer, blocked) {
                return Some(found);
            }
        }
        None
    }

    /// The macro single `use` leaf `id` imports. A one-segment path names
    /// a `macro_rules!` macro in textual scope at the leaf, else a name in
    /// the leaf's lexical scopes, else the builtin macro prelude. An
    /// import already being resolved is a cycle and names nothing.
    fn single_import(&mut self, id: u32, blocked: &mut bool) -> Option<u32> {
        // A `self` leaf names a module, never a macro.
        if self.c.krate.imports[id as usize].kind == names::imports::ImportKind::SelfImport {
            return None;
        }
        if self.importing.contains(&id) {
            self.macro_search.meet_open();
            return None;
        }
        let import = self.c.krate.imports[id as usize];
        let segments = self.import_segments(id);
        self.importing.push(id);
        let textual = self.state().import_textual.get(&id).copied();
        let found = match textual {
            Some(textual) => {
                let name = self.intern_span(import.file, segments[0].0);
                let at = (import.file, segments[0].0.lo);
                match self.textual_lookup(textual, name) {
                    Some(mac) if self.kind_fits(mac) => Some(mac),
                    _ => {
                        let found = self.lexical_macro(import.scope, name, blocked);
                        if found.is_none() && !*blocked {
                            *blocked = self.textual_blocked(textual);
                        }
                        found
                            .map(|(mac, _)| mac)
                            .or_else(|| self.prelude_macro(name, import.module, at))
                    }
                }
            }
            None => {
                let start = (import.module, import.scope);
                let absolute = import.starts_at_root();
                self.rooted_path_macro(import.file, start, absolute, &segments, blocked)
                    .map(|(mac, _)| mac)
            }
        };
        self.importing.pop();
        found
    }

    /// The macro and access `name` has through glob `use` leaf `id` for
    /// module `viewer`: the name in the glob's module when the importing
    /// module can see it too ([`search`]).
    pub(super) fn glob_import(
        &mut self,
        id: u32,
        name: NameId,
        viewer: u32,
        blocked: &mut bool,
    ) -> Option<(u32, u32)> {
        if self.importing.contains(&id) {
            self.macro_search.meet_open();
            return None;
        }
        let import = self.c.krate.imports[id as usize];
        let (scope, target) = self.import_module(id, blocked)?;
        if scope == import.scope {
            return None;
        }
        let viewer = self.c.krate.enclosing_both(viewer, import.module);
        let found = match self.macro_search.ask(&self.c.krate, scope, name, viewer) {
            Asked::Known(found) => found,
            Asked::New(ticket) => {
                self.importing.push(id);
                let found = self.scope_macro(scope, name, viewer, blocked);
                self.importing.pop();
                self.macro_search.answer(ticket, viewer, found);
                if found.is_none() && target != NONE && self.module_blocked(target) {
                    *blocked = true;
                }
                found
            }
        };
        found.map(|(mac, access)| (mac, self.c.krate.narrower(import.access, access)))
    }

    /// Resolves `segments` (all but the last a module) from `module` and
    /// returns the macro the last one names there, with its access.
    fn module_path_macro(
        &mut self,
        file: u32,
        module: u32,
        scope: u32,
        segments: &[(Span, bool)],
        blocked: &mut bool,
    ) -> Option<(u32, u32)> {
        self.rooted_path_macro(file, (module, scope), false, segments, blocked)
    }

    /// [`Self::module_path_macro`] of a path that may be `absolute`; an
    /// absolute path names no macro without a crate segment from edition
    /// 2018 on.
    pub(super) fn rooted_path_macro(
        &mut self,
        file: u32,
        (module, scope): (u32, u32),
        absolute: bool,
        segments: &[(Span, bool)],
        blocked: &mut bool,
    ) -> Option<(u32, u32)> {
        let (last, prefix) = segments.split_last()?;
        let external = absolute && !self.c.legacy_at(file, segments[0].0.lo);
        if external && prefix.is_empty() {
            return None;
        }
        let start = (module, scope);
        if let Some(found) = self.library_path_macro(file, start, external, segments) {
            return Some(found);
        }
        let (scope, target) = self.rooted_path_module(file, start, absolute, prefix, blocked)?;
        let name = self.intern_span(file, last.0);
        if let Some(found) = self.scope_macro(scope, name, module, blocked) {
            return Some(found);
        }
        if target != NONE && self.module_blocked(target) {
            *blocked = true;
        }
        // The import of a macro that is private there says so.
        if *blocked || target == NONE || self.importing.is_empty() {
            return None;
        }
        self.scope_macro(scope, name, target, blocked)
    }

    /// The core library macro a two-segment path through an extern
    /// prelude or `extern crate` name of the library root names:
    /// `core::option_env`, or `external`ly `::core::option_env`.
    fn library_path_macro(
        &mut self,
        file: u32,
        (module, scope): (u32, u32),
        external: bool,
        segments: &[(Span, bool)],
    ) -> Option<(u32, u32)> {
        let [(first, _), (last, _)] = *segments else {
            return None;
        };
        if &self.c.krate.files[file as usize].text[last.range()] != "option_env" {
            return None;
        }
        let name = self.intern_span(file, first);
        let k = &mut self.c.krate;
        let def = match external {
            true => k.extern_crate_binding(module, name)?.def,
            false => k.lexical(scope, Ns::Type, name)?.def,
        };
        let root = k.library.core_root;
        let d = k.defs[def as usize];
        if root == NONE
            || !matches!(d.kind, names::DefKind::Module | names::DefKind::ExternCrate)
            || d.members != root
        {
            return None;
        }
        let def = k.ensure_option_env();
        Some((self.macro_of_def(def)?, names::PUBLIC))
    }

    fn path_lookup(
        &mut self,
        p: &Pending,
        segments: &[(Span, bool)],
        blocked: &mut bool,
    ) -> Option<(u32, u32)> {
        self.module_path_macro(p.ctx.file, p.ctx.module, p.ctx.scope, segments, blocked)
    }

    // ----- expansion ----------------------------------------------------

    fn expand(&mut self, p: Pending, mac: u32) -> Result<(), ExpandError> {
        if p.depth > self.recursion_limit {
            let lo = self.c.krate.files[p.ctx.file as usize]
                .ast
                .node(p.node)
                .span
                .lo;
            let limit = self.recursion_limit;
            let message = format!("macro expansion recursion exceeds {limit}").into();
            let (k, state) = self.parts();
            return Err(state.error_at(k, (p.ctx.file, lo), p.parent, message));
        }
        self.compile_imported(mac)?;
        if let Some(&(bound, _)) = self.state().declared.get(&mac) {
            return self.expand_declared(p, mac, bound);
        }
        match self.state().macros[mac as usize].kind {
            MacroKind::Rules { pa7, file, .. } => self.expand_rules(p, mac, pa7, file),
            MacroKind::Builtin(builtin) => self.expand_builtin(p, mac, builtin),
            MacroKind::Attr(_) => unreachable!("bang lookups skip attribute macros"),
            MacroKind::Procedural { krate, entry, .. } => {
                self.expand_procedural(p, mac, krate, entry)
            }
        }
    }

    /// Commits invocation `p` of `mac` and returns its ID.
    fn commit(&mut self, p: &Pending, mac: u32, rule: u32, parser_calls: u32) -> u32 {
        let original = self.c.krate.files[p.ctx.file as usize]
            .ast
            .node(p.node)
            .span;
        let state = self.state();
        state.invocations.push(InvRec {
            parent: p.parent,
            mac,
            file: p.ctx.file,
            slot: p.node.index(),
            original,
            generated: Span { lo: 0, hi: 0 },
            rule,
            parser_calls,
            lint: p.ctx.lint,
        });
        state.invocations.len() as u32 - 1
    }

    /// An error in expansion `id` at `offset` of unit `file`: the
    /// expansion's ancestry, then the error syntax's when it differs.
    fn expansion_error(
        &mut self,
        id: u32,
        file: u32,
        offset: u32,
        message: Cow<'static, str>,
    ) -> ExpandError {
        let (k, state) = self.parts();
        let mut notes = Vec::new();
        state.frames(k, id + 1, &mut notes);
        // The offset's own context adds its frames unless they are the
        // invocation's ancestry already (an error at a builtin's own site,
        // or its arguments' as written, inside a `macro_rules!` output:
        // the reference names the enclosing macro once).
        let context = syntax_context(&state.files, file, offset);
        let mut at = id + 1;
        while at != 0 && at != INHERIT && at != context {
            at = state.invocations[at as usize - 1].parent;
        }
        if at != context {
            state.frames(k, context, &mut notes);
        }
        let from = if context == INHERIT { id + 1 } else { context };
        let (file, offset) = state.told(k, (file, offset), from);
        ExpandError {
            file,
            offset,
            message,
            notes,
        }
    }

    /// A configuration error of expansion `id`'s output. A demanded gated
    /// option without authority is reported where it is spelled, without
    /// ancestry (a `cfg!` predicate's keeps it).
    fn config_error(&mut self, id: u32, file: u32, error: SourceError) -> ExpandError {
        let gates = &crate::configuration::CFG_GATES;
        if gates.iter().any(|gate| error.message == gate.message) {
            return ExpandError {
                file,
                offset: error.offset,
                message: error.message.into(),
                notes: Vec::new(),
            };
        }
        self.expansion_error(id, file, error.offset, error.message.into())
    }

    /// An error before expansion `p` of `mac` is committed.
    fn uncommitted_error(
        &mut self,
        p: &Pending,
        mac: u32,
        offset: u32,
        message: Cow<'static, str>,
    ) -> ExpandError {
        let lo = self.c.krate.files[p.ctx.file as usize]
            .ast
            .node(p.node)
            .span
            .lo;
        let (k, state) = self.parts();
        let (at_file, at_offset) = state.physical(p.ctx.file, lo);
        let rec = state.macros[mac as usize];
        let mut notes = vec![state.frame_of(k, &rec, at_file, at_offset)];
        state.frames(k, p.parent, &mut notes);
        let context = syntax_context(&state.files, p.ctx.file, offset);
        if context != 0 && context != p.parent {
            state.frames(k, context, &mut notes);
        }
        let from = if context == INHERIT {
            p.parent
        } else {
            context
        };
        let (file, offset) = state.told(k, (p.ctx.file, offset), from);
        ExpandError {
            file,
            offset,
            message,
            notes,
        }
    }

    fn expand_rules(
        &mut self,
        p: Pending,
        mac: u32,
        pa7: u32,
        def_file: u32,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let (k, state) = self.parts();
        let edition = k.edition_of(file);
        // A definition in another unit matches with its own text.
        let (source, def_text) = if def_file == file {
            (&mut k.files[file as usize], None)
        } else {
            let (source, def) = two_files(&mut k.files, file, def_file);
            (source, Some(&mut def.text))
        };
        let node = *source.ast.node(p.node);
        let Kind::Macro { capture, .. } = node.kind else {
            unreachable!("an invocation is a macro node");
        };
        let ast = &source.ast;
        std::mem::swap(
            &mut state.engine.macros.opaques,
            &mut state.files[file as usize].opaques,
        );
        let result = state
            .engine
            .with_texts(&mut source.text, def_text, |engine| {
                engine.expand(pa7, ast.capture(capture), node.span.lo, edition)
            });
        std::mem::swap(
            &mut state.engine.macros.opaques,
            &mut state.files[file as usize].opaques,
        );
        let expansion = match result {
            Ok(expansion) => expansion,
            Err(error) => {
                let message = match error.message == crate::macros::msg::NO_RULE {
                    true => self
                        .unmatched_message(mac)
                        .map_or(error.message.into(), Cow::Owned),
                    false => error.message.into(),
                };
                return Err(self.uncommitted_error(&p, mac, error.offset, message));
            }
        };
        let id = self.commit(&p, mac, expansion.rule, expansion.parser_calls);
        let context = id + 1;
        // Each token a documentation comment of the input desugars to
        // stands for the whole comment (rustc's spans).
        let state = self.state();
        let info = &mut state.files[file as usize];
        for (span, comment) in state.engine.doc_tokens() {
            if span.lo >= info.src_len {
                info.origins.push(OriginRec {
                    lo: span.lo,
                    hi: span.hi,
                    file,
                    src_lo: comment.lo,
                    src_hi: comment.hi,
                    context: INHERIT,
                });
            }
        }
        self.build_image(&p, context, def_file, expansion)?;
        self.install(&p, id, p.pos.grammar())
    }

    /// Parses the listed tokens of expansion `id` as `grammar`, installs
    /// the output in the invocation's slot and collects it.
    fn install(&mut self, p: &Pending, id: u32, grammar: Grammar) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let toks = std::mem::take(&mut self.toks);
        let refs = std::mem::take(&mut self.opaque_refs);
        let (k, state) = self.parts();
        let edition = k.edition_of(file);
        let grammar = match (grammar, toks.last()) {
            (Grammar::Expr, Some(last))
                if last.is(crate::lexer::Punct::Semi)
                    && state.allows_trailing_semi(k, file, last.span.lo, p.ctx.lint) =>
            {
                Grammar::ExprAllowSemi
            }
            _ => grammar,
        };
        let source = &mut k.files[file as usize];
        let lo = toks
            .first()
            .map_or(source.text.len() as u32, |tok| tok.span.lo);
        let image_lo = if toks.is_empty() {
            source.text.len() as u32
        } else {
            lo
        };
        let eof = source.text.len() as u32;
        let owners_from = source.ast.owner_count();
        let first_node = source.ast.nodes().len() as u32;
        let slot_lo = source.ast.node(p.node).span.lo;
        let opaques = Opaques {
            source: Some(state.engine.macros.fragments.source()),
            refs: &refs,
            meta_toks: &state.engine.macros.meta_toks,
            whole_statements: state.engine.macros.fragments.whole_statements,
            platform: state.config.platform,
        };
        let parsed = parse_generated(
            &source.text,
            &toks,
            image_lo,
            eof,
            &mut source.ast,
            grammar,
            Some(&opaques),
            edition,
            state.config.skip_docs,
        );
        let configured = parsed.map_err(SourceError::from).and_then(|root| {
            let allowance = |offset, feature: &str| state.allows_cfg(file, offset, feature);
            let ext = state.cfg_ext(file, slot_lo, &allowance);
            config::configure_more(
                &mut source.ast,
                &source.text,
                &state.config,
                &mut source.configured,
                owners_from,
                Some(ext),
            )
            .map(|()| root)
        });
        self.toks = toks;
        self.opaque_refs = refs;
        let root = match configured {
            Ok(root) => root,
            Err(mut error) => {
                // What the output lacks, no token of it being there, is the
                // invocation's.
                let after = self.toks.partition_point(|tok| tok.span.lo <= error.offset);
                let ended = after == 0 || self.toks[after - 1].span.hi <= error.offset;
                if error.offset == eof || error.offset >= image_lo && ended {
                    error.offset = slot_lo;
                }
                return Err(self.config_error(id, file, error));
            }
        };
        let generated = Span {
            lo: if self.toks.is_empty() { eof } else { image_lo },
            hi: eof,
        };
        self.place(p, id, root, generated, first_node, None)
    }

    /// Puts the installed output `root` of expansion `id` in the
    /// invocation's slot, retires the invocation path and the appended
    /// root, and collects the output.
    fn place(
        &mut self,
        p: &Pending,
        id: u32,
        root: NodeId,
        generated: Span,
        first_node: u32,
        include: Option<std::path::PathBuf>,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let (k, state) = self.parts();
        let source = &mut k.files[file as usize];
        let slot = *source.ast.node(p.node);
        if let Kind::Macro { path, .. } = slot.kind {
            let first = subtree_first(&source.ast, path);
            state.files[file as usize]
                .retired
                .push(first..path.index() + 1);
        }
        let root_node = *source.ast.node(root);
        source.ast.set_node(p.node, root_node);
        state.files[file as usize].open_output |= source.ast.ends_open(root_node.kind);
        state.files[file as usize]
            .retired
            .push(root.index()..root.index() + 1);
        state.invocations[id as usize].generated = generated;
        self.load_modules(p, first_node, include)?;
        self.collect_output(p, id + 1)
    }

    /// Plans the modules an installed output declares and loads their
    /// files, before collection reaches them. Included sources declare
    /// theirs beside the included file (`include`, its directory).
    fn load_modules(
        &mut self,
        p: &Pending,
        first_node: u32,
        include: Option<std::path::PathBuf>,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let ast = &self.c.krate.files[file as usize].ast;
        let declares = ast.nodes()[first_node as usize..].iter().any(|node| {
            matches!(node.kind, Kind::Item(item)
                if matches!(ast.item(item).kind, ItemKind::Module { .. }))
        });
        if !declares {
            return Ok(());
        }
        let dir = match include {
            Some(dir) => names::load::ModDir {
                dir,
                relative: None,
            },
            None => self.c.module_dir(p.ctx.module),
        };
        let at = names::load::GeneratedAt {
            module: p.ctx.module,
            file,
            unit: p.ctx.unit,
            dir,
            in_block: !matches!(p.pos, InvPos::Items(_)),
        };
        let files_before = self.c.krate.files.len();
        let state = self.c.pa8.take().expect("expansion state");
        // Expansion checked the gates of the generated attributes.
        let allowance = |_, _: &str| true;
        let ext = state.cfg_ext(file, 0, &allowance);
        let loaded = self
            .c
            .load_generated(&mut *self.provider, &state.config, at, p.node, ext);
        self.c.pa8 = Some(state);
        for id in files_before..self.c.krate.files.len() {
            let path = self
                .c
                .resume
                .paths
                .get(id)
                .map_or_else(String::new, |path| normalize_requested(path));
            let src_len = self.c.krate.files[id].text.len() as u32;
            self.state().files.push(FileInfo {
                src_len,
                path,
                ..FileInfo::default()
            });
        }
        loaded.map_err(|error| {
            let (k, state) = self.parts();
            if error.file as usize >= state.files.len() {
                // The module file failed before it entered the registry.
                let lo = k.files[file as usize].ast.node(p.node).span.lo;
                let mut notes = Vec::new();
                state.frames(k, cause_context(&state.files, file, lo), &mut notes);
                return ExpandError {
                    file: error.file,
                    offset: error.offset,
                    message: error.message,
                    notes,
                };
            }
            error_with_token(k, state, error)
        })
    }

    /// Installs a copy of the cached included source `template` in the
    /// slot of expansion `id`: its spelling is appended verbatim to the
    /// receiving image, with one origin back to the template unit.
    pub(super) fn install_include(
        &mut self,
        p: &Pending,
        id: u32,
        template: u32,
        path: String,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let (k, state) = self.parts();
        debug_assert_ne!(file, template, "a template unit receives no expansion");
        let (receiving, cached) = if file < template {
            let (a, b) = k.files.split_at_mut(template as usize);
            (&mut a[file as usize], &b[0])
        } else {
            let (a, b) = k.files.split_at_mut(file as usize);
            (&mut b[0], &a[template as usize])
        };
        receiving.text.push('\n');
        let lo = receiving.text.len() as u32;
        receiving.text.push_str(&cached.text);
        let eof = receiving.text.len() as u32;
        let owners_from = receiving.ast.owner_count();
        let first_node = receiving.ast.nodes().len() as u32;
        let slot_lo = receiving.ast.node(p.node).span.lo;
        let root = crate::syntax::generated::install_template(
            &cached.ast,
            &mut receiving.ast,
            i64::from(lo),
            eof,
        );
        let info = &mut state.files[file as usize];
        info.origins.push(OriginRec {
            lo,
            hi: eof,
            file: template,
            src_lo: 0,
            src_hi: cached.text.len() as u32,
            context: INHERIT,
        });
        let dir = std::path::Path::new(&path)
            .parent()
            .map_or_else(std::path::PathBuf::new, std::path::Path::to_path_buf);
        info.includes.push(IncludeRange {
            lo,
            hi: eof,
            cause: id + 1,
            path,
        });
        let allowance = |offset, feature: &str| state.allows_cfg(file, offset, feature);
        let ext = state.cfg_ext(file, slot_lo, &allowance);
        let configured = config::configure_more(
            &mut receiving.ast,
            &receiving.text,
            &state.config,
            &mut receiving.configured,
            owners_from,
            Some(ext),
        );
        if let Err(error) = configured {
            return Err(self.config_error(id, file, error));
        }
        self.place(p, id, root, Span { lo, hi: eof }, first_node, Some(dir))
    }

    /// Collects an installed output in the invocation's scope and queues
    /// the invocations it holds.
    fn collect_output(&mut self, p: &Pending, context: u32) -> Result<(), ExpandError> {
        let state = self.state();
        state.depth = p.depth + 1;
        state.parent_override = NONE;
        state.waiter = p.waiter;
        state.intro = context;
        let (k, state) = self.parts();
        state.output_starts(k, p);
        let after = self
            .c
            .collect_fragment(p.ctx, p.node, p.textual)
            .map_err(|error| self.name_error(error));
        let after = after?;
        let (k, state) = self.parts();
        state.output_ends(k);
        if p.text_node != NONE {
            if let TextNode::Inv { output, .. } = &mut state.textual[p.text_node as usize] {
                *output = after;
            }
            state.unexpanded[p.ctx.module as usize] -= 1;
        }
        // A `macro_rules!` output's invocations are expanded next, as
        // rustc expands them; what a builtin's output holds waits.
        let mac = state.invocations[context as usize - 1].mac;
        let next = matches!(state.macros[mac as usize].kind, MacroKind::Rules { .. });
        self.queue_found(next)?;
        let state = self.state();
        state.waiter = NONE;
        self.finished(p.waiter)
    }

    /// One invocation an eager builtin waited for has finished.
    fn finished(&mut self, waiter: u32) -> Result<(), ExpandError> {
        if waiter == NONE {
            return Ok(());
        }
        let eager = &mut self.eagers[waiter as usize];
        eager.remaining -= 1;
        if eager.remaining == 0 {
            self.queue.push_front(Work::Finish(waiter));
        }
        Ok(())
    }

    /// Appends a builtin's result spelling and installs it.
    fn install_value(
        &mut self,
        p: &Pending,
        id: u32,
        spelling: &str,
        kind: TokenKind,
    ) -> Result<(), ExpandError> {
        self.install_spelling(p, id, spelling, Some(kind))
    }

    /// Appends a builtin's result spelling, attributed to the invocation,
    /// and installs it: one token of `kind`, or with `None` the tokens it
    /// lexes to (`option_env!`'s constructor path).
    fn install_spelling(
        &mut self,
        p: &Pending,
        id: u32,
        spelling: &str,
        kind: Option<TokenKind>,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let (k, state) = self.parts();
        let original = state.invocations[id as usize].original;
        let text = &mut k.files[file as usize].text;
        text.push('\n');
        let lo = text.len() as u32;
        text.push_str(spelling);
        let hi = text.len() as u32;
        state.files[file as usize].origins.push(OriginRec {
            lo,
            hi,
            file,
            src_lo: original.lo,
            src_hi: original.hi,
            context: id + 1,
        });
        self.toks.clear();
        let text = &self.c.krate.files[file as usize].text;
        match kind {
            Some(kind) => self.toks.push(classify(text, Span { lo, hi }, kind)),
            None => {
                let mut lexer = crate::lexer::Lexer::at(text, lo as usize);
                while let Some(Ok(token)) = lexer.next_token() {
                    if !matches!(token.kind, TokenKind::Whitespace) {
                        self.toks.push(classify(text, token.span, token.kind));
                    }
                }
            }
        }
        self.opaque_refs.clear();
        // Statement-position output is a statement list ending in the value.
        let grammar = match p.pos {
            InvPos::Stmts | InvPos::Pat => p.pos.grammar(),
            _ => Grammar::Expr,
        };
        self.install(p, id, grammar)
    }
}
