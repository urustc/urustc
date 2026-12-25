//! Attribute-macro invocations on items.
//!
//! rustc expands the first attribute of an item that is neither a builtin
//! attribute (`rustc_feature::BUILTIN_ATTRIBUTES`) nor under a tool
//! namespace as an attribute macro. It resolves that path in the
//! attribute sub-namespace of the macro namespace, where bang macros are
//! invisible (`rustc_resolve`'s `sub_namespace_match`). The only attribute
//! macro this profile reaches is the prelude's `test`
//! (`rustc_builtin_macros::test`). Without `--test` it removes the free
//! function it marks before the function's names are collected; on any
//! other item, or written `#[test(...)]` or `#[unsafe(test)]`, it fails.
//!
//! - A directly written `#[test]` is the prelude macro, since no other
//!   attribute macro can shadow it. Collection removes its item at once,
//!   and the item takes no definition.
//! - Any other candidate, `#[alias]` or `#[holder::alias]`, can only
//!   reach `test` through imports. It waits in the expansion worklist
//!   until those imports can be followed, retrying while a lookup is
//!   indeterminate. Its free function takes a definition ID where
//!   collection reached it, but is never bound or walked.
//!
//! A free macro-call item keeps its invocation under `#[test]` (rustc
//! only warns). Otherwise, because `test` is the only attribute macro, a
//! candidate either removes its item or fails. Collection therefore
//! disables the item's subtree at once, as configuration disables a false
//! `cfg`, and every later phase skips it. The prelude attribute macros
//! later assignments implement (`derive`, `global_allocator`, ...) stay
//! inert until then.

use std::sync::OnceLock;

use super::values::{expanding, expands_value};
use super::{ExpandError, MacroKind, MacroRec, Resolved, Session, State};
use crate::attr::{Attr, AttrInput, AttrKind, Safety};
use crate::diagnostics::SourceError;
use crate::lexer::{Punct, Span};
use crate::names::collect::Ctx;
use crate::names::intern::NameId;
use crate::names::{FxMap, NONE, NameError, PUBLIC};
use crate::syntax::{Ast, Kind, NodeId};
use crate::tree::{Forest, Style, ident_name};

const TEST_UNSAFE: &str = "test is not an unsafe attribute";
const TEST_FORM: &str = "test attribute requires word syntax";
const TEST_OWNER: &str = "test attribute requires a free function";
const UNRESOLVED: &str = "unresolved attribute macro is not in path scope";
const INNER: &str = "an attribute macro must be an outer attribute";
const NOT_ITEM: &str = "an attribute macro applies only to an item";

/// rustc 1.98's builtin attribute names, sorted by byte.
const BUILTIN_ATTRS: [&str; 197] = [
    "allow",
    "allow_internal_unsafe",
    "allow_internal_unstable",
    "automatically_derived",
    "cfg",
    "cfg_attr",
    "cfg_attr_trace",
    "cfg_trace",
    "cfi_encoding",
    "cold",
    "collapse_debuginfo",
    "compiler_builtins",
    "const_continue",
    "coroutine",
    "coverage",
    "crate_name",
    "crate_type",
    "custom_mir",
    "debugger_visualizer",
    "default_lib_allocator",
    "deny",
    "deprecated",
    "doc",
    "expect",
    "export_name",
    "export_stable",
    "feature",
    "ffi_const",
    "ffi_pure",
    "forbid",
    "force_target_feature",
    "fundamental",
    "ignore",
    "inline",
    "instruction_set",
    "instrument_fn",
    "lang",
    "link",
    "link_name",
    "link_ordinal",
    "link_section",
    "linkage",
    "loop_match",
    "macro_escape",
    "macro_export",
    "macro_use",
    "marker",
    "may_dangle",
    "move_size_limit",
    "must_not_suspend",
    "must_use",
    "naked",
    "needs_allocator",
    "needs_panic_runtime",
    "no_builtins",
    "no_core",
    "no_implicit_prelude",
    "no_link",
    "no_main",
    "no_mangle",
    "no_std",
    "non_exhaustive",
    "optimize",
    "panic_handler",
    "panic_runtime",
    "patchable_function_entry",
    "path",
    "pattern_complexity_limit",
    "pin_v2",
    "prelude_import",
    "proc_macro",
    "proc_macro_attribute",
    "proc_macro_derive",
    "profiler_runtime",
    "recursion_limit",
    "reexport_test_harness_main",
    "register_tool",
    "repr",
    "rustc_abi",
    "rustc_align",
    "rustc_align_static",
    "rustc_allocator",
    "rustc_allocator_zeroed",
    "rustc_allocator_zeroed_variant",
    "rustc_allow_const_fn_unstable",
    "rustc_allow_incoherent_impl",
    "rustc_allowed_through_unstable_modules",
    "rustc_as_ptr",
    "rustc_autodiff",
    "rustc_builtin_macro",
    "rustc_capture_analysis",
    "rustc_clean",
    "rustc_coherence_is_core",
    "rustc_coinductive",
    "rustc_comptime",
    "rustc_confusables",
    "rustc_const_stable",
    "rustc_const_stable_indirect",
    "rustc_const_unstable",
    "rustc_conversion_suggestion",
    "rustc_deallocator",
    "rustc_default_body_unstable",
    "rustc_delayed_bug_from_inside_query",
    "rustc_deny_explicit_impl",
    "rustc_deprecated_safe_2024",
    "rustc_diagnostic_item",
    "rustc_do_not_const_check",
    "rustc_doc_primitive",
    "rustc_dummy",
    "rustc_dump_def_parents",
    "rustc_dump_def_path",
    "rustc_dump_generics",
    "rustc_dump_hidden_type_of_opaques",
    "rustc_dump_inferred_outlives",
    "rustc_dump_item_bounds",
    "rustc_dump_layout",
    "rustc_dump_object_lifetime_defaults",
    "rustc_dump_predicates",
    "rustc_dump_symbol_name",
    "rustc_dump_user_args",
    "rustc_dump_variances",
    "rustc_dump_variances_of_opaques",
    "rustc_dump_vtable",
    "rustc_dyn_incompatible_trait",
    "rustc_effective_visibility",
    "rustc_eii_foreign_item",
    "rustc_evaluate_where_clauses",
    "rustc_expected_cgu_reuse",
    "rustc_force_inline",
    "rustc_has_incoherent_inherent_impls",
    "rustc_if_this_changed",
    "rustc_inherit_overflow_checks",
    "rustc_insignificant_dtor",
    "rustc_intrinsic",
    "rustc_intrinsic_const_stable_indirect",
    "rustc_legacy_const_generics",
    "rustc_lint_opt_deny_field_access",
    "rustc_lint_opt_ty",
    "rustc_lint_query_instability",
    "rustc_lint_untracked_query_information",
    "rustc_macro_transparency",
    "rustc_main",
    "rustc_mir",
    "rustc_must_implement_one_of",
    "rustc_must_match_exhaustively",
    "rustc_never_returns_null_ptr",
    "rustc_never_type_options",
    "rustc_no_implicit_autorefs",
    "rustc_no_implicit_bounds",
    "rustc_no_mir_inline",
    "rustc_no_writable",
    "rustc_non_const_trait_method",
    "rustc_nonnull_optimization_guaranteed",
    "rustc_nounwind",
    "rustc_objc_class",
    "rustc_objc_selector",
    "rustc_offload_kernel",
    "rustc_on_unimplemented",
    "rustc_paren_sugar",
    "rustc_partition_codegened",
    "rustc_partition_reused",
    "rustc_pass_by_value",
    "rustc_pass_indirectly_in_non_rustic_abis",
    "rustc_preserve_ub_checks",
    "rustc_proc_macro_decls",
    "rustc_promotable",
    "rustc_pub_transparent",
    "rustc_reallocator",
    "rustc_regions",
    "rustc_reservation_impl",
    "rustc_scalable_vector",
    "rustc_should_not_be_called_on_const_items",
    "rustc_simd_monomorphize_lane_limit",
    "rustc_skip_during_method_dispatch",
    "rustc_specialization_trait",
    "rustc_splat",
    "rustc_std_internal_symbol",
    "rustc_strict_coherence",
    "rustc_test_marker",
    "rustc_then_this_would_need",
    "rustc_trivial_field_reads",
    "rustc_unroll",
    "rustc_unsafe_specialization_marker",
    "sanitize",
    "should_panic",
    "stable",
    "target_feature",
    "test_runner",
    "thread_local",
    "track_caller",
    "type_length_limit",
    "unstable",
    "unstable_feature_bound",
    "unstable_removed",
    "used",
    "warn",
    "windows_subsystem",
];

/// The attribute macros of rustc 1.98's `core::prelude::v1` other than
/// `test`, sorted: later assignments implement them, so they stay inert.
const INERT_MACROS: [&str; 14] = [
    "alloc_error_handler",
    "bench",
    "cfg_accessible",
    "cfg_eval",
    "define_opaque",
    "deref",
    "derive",
    "derive_const",
    "eii",
    "eii_declaration",
    "global_allocator",
    "test_case",
    "type_ascribe",
    "unsafe_eii",
];

/// The inert attribute macros a crate must ask for, with their features.
pub(super) const GATED_MACROS: [(&str, &str); 2] =
    [("bench", "test"), ("test_case", "custom_test_frameworks")];

/// The tool namespaces rustc predefines (`registered_tools`).
const TOOLS: [&str; 5] = ["clippy", "diagnostic", "miri", "rust_analyzer", "rustfmt"];

/// The attribute macros this profile expands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrMacro {
    Test,
}

impl AttrMacro {
    pub fn name(self) -> &'static str {
        match self {
            AttrMacro::Test => "test",
        }
    }
}

/// What an attribute macro is applied to, as `expand_test_or_bench`
/// distinguishes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Owner {
    /// A free function, which `#[test]` removes.
    Function,
    /// A free macro-call item, which `#[test]` keeps.
    Invocation,
    /// Any other item, which `#[test]` rejects.
    Other,
    /// A statement or expression, which no attribute macro accepts
    /// (rustc's `custom_inner_attributes`/`stmt_expr_attributes` gates
    /// for a procedural one).
    Syntax,
}

/// The sub-namespace of the macro namespace a lookup searches (rustc's
/// `MacroKind`): bang macros, attribute macros, or derives (a derive
/// entry is neither an attribute nor a bang macro).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Want {
    Bang,
    Attr,
    Derive,
}

/// An attribute-macro candidate waiting for resolution.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AttrWork {
    pub(crate) ctx: Ctx,
    pub(crate) attr: Attr,
    pub(crate) owner: Owner,
    /// The attributed entry the candidate removed, and the textual scope
    /// there (a source derive's output slot).
    pub(crate) outer: NodeId,
    pub(crate) textual: u32,
    /// The attribute macro's placeholder in the textual scope chain, or
    /// [`NONE`] when it cannot introduce textual macros.
    pub(crate) text_node: u32,
    /// The context of the syntax holding the entry, and the expansion
    /// depth there.
    pub(crate) parent: u32,
    pub(crate) depth: u32,
}

/// How an attribute's path classifies it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    /// A builtin or tool attribute, a doc comment, or an inert prelude
    /// attribute macro.
    Inert,
    /// A `cfg_attr`, whose expansion may produce a candidate.
    CfgAttr,
    /// An attribute rustc would expand as an attribute macro.
    Candidate,
    /// An inert attribute that needs a feature ([`GATED_MACROS`]).
    Gated,
}

/// The single-segment names that are never candidates, hashed once.
fn inert_words() -> &'static FxMap<&'static str, Class> {
    static WORDS: OnceLock<FxMap<&'static str, Class>> = OnceLock::new();
    WORDS.get_or_init(|| {
        let inert = BUILTIN_ATTRS.iter().chain(&INERT_MACROS);
        let mut words: FxMap<_, _> = inert.map(|&name| (name, Class::Inert)).collect();
        words.extend(GATED_MACROS.map(|(name, _)| (name, Class::Gated)));
        words
    })
}

/// Classifies an attribute path from its first node `lo`; `multi` tells
/// whether a `::` follows it. Without a prelude (`no_core`), a prelude
/// attribute macro's name is a candidate that must resolve.
fn classify_path(forest: &Forest, src: &str, lo: u32, multi: bool, no_prelude: bool) -> Class {
    let first = forest.node(lo);
    if first.is_punct(Punct::PathSep) {
        return Class::Candidate;
    }
    let Some((name, _)) = ident_name(src, first) else {
        return Class::Inert;
    };
    if multi {
        return if TOOLS.contains(&name) {
            Class::Inert
        } else {
            Class::Candidate
        };
    }
    match name {
        "cfg_attr" => Class::CfgAttr,
        // rustc's `define_opaque` expansion moves its paths onto the
        // function; the attribute stays on it for the type checker
        // (std's type-alias `impl Trait`s).
        "define_opaque" => Class::Inert,
        _ if no_prelude && INERT_MACROS.binary_search(&name).is_ok() => Class::Candidate,
        _ => (inert_words().get(name).copied()).unwrap_or(Class::Candidate),
    }
}

fn classify(forest: &Forest, src: &str, attr: &Attr, no_prelude: bool) -> Class {
    match attr.kind {
        AttrKind::Normal(item) => classify_path(
            forest,
            src,
            item.path.lo,
            item.path.hi > item.path.lo + 1,
            no_prelude,
        ),
        AttrKind::Doc(_) => Class::Inert,
    }
}

/// The first path node of the attribute captured at `first..after`, and
/// whether a `::` follows it; `None` for a doc comment. Configuration has
/// already validated the capture.
fn peek_path(forest: &Forest, src: &str, first: u32, after: u32) -> Option<(u32, bool)> {
    if !forest.node(first).is_punct(Punct::Pound) {
        return None;
    }
    let tokens = first..after;
    let bracket = first + 1 + u32::from(forest.is_punct_in(first + 1, &tokens, Punct::Not));
    let mut item = forest.children(bracket);
    let wrapper = forest.node(item.start);
    if ident_name(src, wrapper) == Some(("unsafe", false)) {
        item = forest.children(item.start + 1);
    }
    let multi = forest.is_punct_in(item.start + 1, &item, Punct::PathSep);
    Some((item.start, multi))
}

/// The first path segment of the attribute captured at `first..after`
/// and whether more follow, read from its validated tokens; `None` for a
/// doc comment or an absolute path.
pub(crate) fn peek_name<'a>(
    forest: &Forest,
    src: &'a str,
    first: u32,
    after: u32,
) -> Option<(&'a str, bool)> {
    let (lo, multi) = peek_path(forest, src, first, after)?;
    ident_name(src, forest.node(lo)).map(|(name, _)| (name, multi))
}

/// Whether attributed node `node` lists an attribute named `word`, or a
/// `cfg_attr` that may expand to one: a peek at the attribute names.
pub(crate) fn mentions(ast: &crate::syntax::Ast, src: &str, node: NodeId, word: &str) -> bool {
    let Kind::Attributed { first, end, .. } = ast.node(node).kind else {
        return false;
    };
    let forest = ast.attr_forest();
    ast.attr_captures()[first as usize..end as usize]
        .iter()
        .any(
            |capture| match peek_name(forest, src, capture.first, capture.after) {
                Some((name, false)) => name == word || name == "cfg_attr",
                _ => false,
            },
        )
}

/// Whether configured attributes `effects` hold one rustc would expand as
/// an attribute macro, so collection removes their item: the loader then
/// leaves a `mod` item's module to the macro's output. A course crate's
/// procedural derive needs the expansion state and is collection's
/// ([`demands`]).
pub(crate) fn has_candidate(
    forest: &Forest,
    src: &str,
    effects: &[crate::configuration::AttrEffect],
    no_prelude: bool,
) -> bool {
    effects
        .iter()
        .any(|effect| classify(forest, src, &effect.attr, no_prelude) == Class::Candidate)
}

/// Whether `name` is one of rustc's builtin attributes.
pub(crate) fn is_builtin_attr(name: &str) -> bool {
    BUILTIN_ATTRS.binary_search(&name).is_ok()
}

/// What the attributes of an item ask expansion for.
pub(crate) struct Demands {
    /// The first attribute rustc would expand as an attribute macro.
    pub(crate) macro_attr: Option<Attr>,
    /// Whether one has a value that expands ([`State::attribute_values`]).
    pub(crate) values: bool,
    /// Whether one marks an entry of a macro crate.
    pub(crate) entry: bool,
    /// The first attribute that needs a feature, unless a macro takes the
    /// item.
    pub(crate) gated: Option<Attr>,
}

/// What the attributed owners from `node` ask for. Owners whose source
/// attributes are all inert are decided from their tokens, without
/// configuring them again.
pub(crate) fn demands(
    ast: &Ast,
    src: &str,
    (state, file): (&State, u32),
    mut node: NodeId,
) -> Result<Demands, SourceError> {
    let config = &state.config;
    let forest = ast.attr_forest();
    // A course crate's `derive` is inert unless a procedural derive entry
    // is loaded.
    let course = !config.no_prelude && !state.derive_entries.is_empty();
    let mut values = false;
    let mut entry = false;
    let mut gated = None;
    let marks = |id: u32| {
        let name = ident_name(src, forest.node(id));
        name.is_some_and(|(name, _)| super::procedural::root::marks(name))
    };
    while let Kind::Attributed { first, end, owned } = ast.node(node).kind {
        let mut expands = false;
        for c in &ast.attr_captures()[first as usize..end as usize] {
            let Some((lo, multi)) = peek_path(forest, src, c.first, c.after) else {
                continue;
            };
            let class = classify_path(forest, src, lo, multi, config.no_prelude);
            entry |= !multi && marks(lo);
            expands |= class != Class::Inert
                || course && !multi && ident_name(src, forest.node(lo)) == Some(("derive", false));
            // `NAME = VALUE` ends its capture.
            values |= !multi && expands_value(forest, src, lo, lo + 2, c.after);
        }
        if expands {
            // Predicates may read substituted fragments (serde_core's
            // `#[cfg(target_has_atomic = $size)]` beside a `cfg_attr`).
            let effects = state.effective_attrs(ast, src, file, node)?;
            values |= (effects.iter()).any(|e| expanding(forest, src, &e.attr).is_some());
            entry |= (effects.iter()).any(|e| {
                matches!(e.attr.kind, AttrKind::Normal(item)
                    if item.path.hi == item.path.lo + 1 && marks(item.path.lo))
            });
            let candidate = |attr: &Attr| {
                (classify(forest, src, attr, config.no_prelude) == Class::Candidate
                    || course && state.course_derive(forest, src, file, attr))
                    && !state.is_helper(forest, src, file, attr)
            };
            if let Some(effect) = effects.iter().find(|effect| candidate(&effect.attr)) {
                return Ok(Demands {
                    macro_attr: Some(effect.attr),
                    values,
                    entry: false,
                    gated: None,
                });
            }
            let gates = |attr: &Attr| classify(forest, src, attr, false) == Class::Gated;
            gated = gated.or_else(|| {
                let kept = effects.iter().map(|effect| effect.attr);
                kept.into_iter().find(gates)
            });
        }
        node = owned;
    }
    Ok(Demands {
        macro_attr: None,
        values,
        entry,
        gated,
    })
}

/// An inner candidate fails whatever it names: rustc rejects inner
/// attribute macros (`custom_inner_attributes`) and unresolved ones.
pub(crate) fn inner_contract(file: u32, attr: &Attr) -> Result<(), NameError> {
    match attr.style {
        Style::Inner => Err(NameError::new(file, attr.span.lo, INNER)),
        Style::Outer => Ok(()),
    }
}

/// The error of derive `attr` of unit `file` on an item other than a
/// struct, enum or union.
pub(crate) fn derive_target(file: u32, attr: &Attr) -> NameError {
    NameError::new(file, attr.span.lo, super::derive::TARGET)
}

/// Whether a candidate is the directly written word `test`.
pub(crate) fn is_test(forest: &Forest, src: &str, attr: &Attr) -> bool {
    matches!(attr.kind, AttrKind::Normal(item) if item.path.is_word(forest, src, "test"))
}

/// rustc's `duplicate_macro_attributes` message.
pub(crate) const DUPLICATE_TEST: &str = "duplicated test attribute";

/// The offset of the second directly written `#[test]` of attributed node
/// `outer` of unit `file`, if any: rustc's `duplicate_macro_attributes`
/// lint reports it once.
pub(crate) fn duplicate_test(
    ast: &Ast,
    src: &str,
    (state, file): (&State, u32),
    outer: NodeId,
) -> Option<u32> {
    let forest = ast.attr_forest();
    let effects = state.effective_attrs(ast, src, file, outer).ok()?;
    let mut tests = effects
        .iter()
        .filter(|effect| is_test(forest, src, &effect.attr));
    tests.nth(1).map(|effect| effect.attr.span.lo)
}

/// The contract of `#[test]` at `attr` of unit `file`, as rustc's
/// `check_builtin_macro_attribute` and `expand_test_or_bench` check it.
pub(crate) fn test_contract(file: u32, attr: &Attr, owner: Owner) -> Result<(), NameError> {
    let AttrKind::Normal(item) = attr.kind else {
        unreachable!("a candidate is a normal attribute");
    };
    let error = |message| Err(NameError::new(file, attr.span.lo, message));
    if item.safety == Safety::Unsafe {
        return error(TEST_UNSAFE);
    }
    if !matches!(item.input, AttrInput::Word) {
        return error(TEST_FORM);
    }
    if matches!(owner, Owner::Other | Owner::Syntax) {
        return error(TEST_OWNER);
    }
    Ok(())
}

impl State {
    /// Whether `attr` of unit `file` is a course crate's `derive` not yet
    /// applied whose list names a loaded procedural derive entry, by a
    /// name no library derive has: it runs the entries, and its other
    /// names stay the type checker's.
    fn course_derive(&self, forest: &Forest, src: &str, file: u32, attr: &Attr) -> bool {
        let AttrKind::Normal(item) = attr.kind else {
            return false;
        };
        let AttrInput::Group(group) = item.input else {
            return false;
        };
        !self.is_course_derived(forest, src, file, attr)
            && item.path.is_word(forest, src, "derive")
            && forest.children(group).any(|id| {
                ident_name(src, forest.node(id)).is_some_and(|(name, _)| {
                    !super::derive::LIBRARY_DERIVES.contains(&name)
                        && self.derive_entries.iter().any(|e| **e == *name)
                })
            })
    }

    /// Whether `attr` of unit `file` is a course crate's derive already
    /// applied, kept on its item for the type checker: rustc's later
    /// attribute macros and derives no longer see it.
    pub(crate) fn is_course_derived(
        &self,
        forest: &Forest,
        src: &str,
        file: u32,
        attr: &Attr,
    ) -> bool {
        !self.course_derived.is_empty()
            && self.course_derived.contains(&(file, attr.span.lo))
            && matches!(attr.kind, AttrKind::Normal(item) if item.path.is_word(forest, src, "derive"))
    }

    /// Whether `attr` of unit `file` names a derive helper attribute in
    /// scope there, which is inert.
    fn is_helper(&self, forest: &Forest, src: &str, file: u32, attr: &Attr) -> bool {
        if self.helper_scopes.is_empty() {
            return false;
        }
        let AttrKind::Normal(item) = attr.kind else {
            return false;
        };
        if item.path.hi != item.path.lo + 1 {
            return false;
        }
        let Some((name, _)) = ident_name(src, forest.node(item.path.lo)) else {
            return false;
        };
        self.helpers_at(file, attr.span.lo)
            .is_some_and(|scope| scope.names.iter().any(|n| **n == *name))
    }

    /// A candidate collection found that waits for resolution; returns the
    /// placeholder textual node pushed for an item attribute macro, or
    /// [`NONE`].
    pub(crate) fn attribute(&mut self, mut work: AttrWork) -> u32 {
        let text_node = if !matches!(work.owner, Owner::Syntax | Owner::Invocation) {
            self.textual.push(super::TextNode::Inv {
                parent: work.textual,
                output: NONE,
            });
            let module = work.ctx.module as usize;
            if self.unexpanded.len() <= module {
                self.unexpanded.resize(module + 1, 0);
            }
            self.unexpanded[module] += 1;
            self.textual.len() as u32 - 1
        } else {
            NONE
        };
        work.text_node = text_node;
        work.parent = match self.parent_override {
            NONE => super::cause_context(&self.files, work.ctx.file, work.attr.span.lo),
            parent => parent,
        };
        work.depth = self.depth;
        self.found_attrs.push(work);
        text_node
    }
}

impl Session<'_> {
    /// Whether `mac` belongs to the macro sub-namespace being searched.
    pub(super) fn kind_fits(&mut self, mac: u32) -> bool {
        use super::declared::Declared;
        use super::procedural::interface::EntryKind;
        let state = self.state();
        let kind = state.macros[mac as usize].kind;
        let declared = state.declared.get(&mac).map(|&(d, _)| d);
        // A source-declared `derive` is an attribute macro.
        let attr = matches!(
            kind,
            MacroKind::Attr(_)
                | MacroKind::Procedural {
                    kind: EntryKind::Attribute,
                    ..
                }
        ) || matches!(
            declared,
            Some(
                Declared::Derive
                    | Declared::DeriveConst
                    | Declared::GlobalAllocator
                    | Declared::AllocErrorHandler
                    | Declared::Test
            )
        );
        let entry_derive = matches!(
            kind,
            MacroKind::Procedural {
                kind: EntryKind::Derive,
                ..
            }
        );
        match self.want {
            Want::Attr => attr,
            // A source core's derives are its `#[rustc_builtin_macro]`
            // macros, which bang lookups still see.
            Want::Derive => entry_derive || matches!(declared, Some(Declared::Derivable(_))),
            Want::Bang => !attr && !entry_derive,
        }
    }

    /// `name`, spelled at offset `at.1` of unit `at.0` in `module`, in the
    /// macro preludes' sub-namespace being searched.
    pub(super) fn prelude_macro(
        &mut self,
        name: NameId,
        module: u32,
        at: (u32, u32),
    ) -> Option<u32> {
        // The macro-use prelude precedes the others, for derives and
        // attributes too. `no_implicit_prelude` hides it alone, past
        // edition 2015 (rustc's `visit_scopes`).
        if let Some(&mac) = self.state().macro_use_prelude.get(&name)
            && self.kind_fits(mac)
            && (self.c.krate.extern_prelude_enabled(module) || self.c.legacy_at(at.0, at.1))
        {
            return Some(mac);
        }
        // A `no_core` crate has no builtin macro prelude; its
        // `#[prelude_import]` names its source prelude.
        if self.state().config.no_prelude {
            return self.source_prelude_macro(name);
        }
        match self.want {
            Want::Attr => {
                return (self.c.krate.name(name) == "test").then(|| self.test_macro(name));
            }
            // A course crate has no library derive.
            Want::Derive => return None,
            Want::Bang => {}
        }
        if let Some(index) = self.state().builtin_names.iter().position(|&n| n == name) {
            return Some(self.builtin_macro(index));
        }
        // The standard prelude's `option_env`, the core root's library
        // macro.
        let k = &mut self.c.krate;
        if k.builtin_macros == 0 || k.name(name) != "option_env" {
            return None;
        }
        let def = k.ensure_option_env();
        self.macro_of_def(def)
    }

    /// `name` in the source prelude module of a `no_core` crate's
    /// `#[prelude_import]` glob, with the root's view of it.
    fn source_prelude_macro(&mut self, name: NameId) -> Option<u32> {
        // The crate being expanded's.
        let id = match self.krate_now {
            0 => self.c.krate.prelude_import,
            g => self.c.krate.guests[g as usize - 1].prelude_import,
        };
        if id == NONE {
            return None;
        }
        let mut blocked = false;
        let viewer = self.c.krate.imports[id as usize].module;
        self.macro_search.begin();
        let (mac, _) = self.glob_import(id, name, viewer, &mut blocked)?;
        self.kind_fits(mac).then_some(mac)
    }

    /// The `test` attribute macro's record, created on first use.
    pub(super) fn test_macro(&mut self, name: NameId) -> u32 {
        let state = self.state();
        if state.test_macro == NONE {
            state.test_macro = state.macros.len() as u32;
            state.macros.push(MacroRec {
                name,
                module: 0,
                context: 0,
                introduction: 0,
                kind: MacroKind::Attr(AttrMacro::Test),
            });
        }
        state.test_macro
    }

    /// Resolves a candidate in the attribute sub-namespace: a single name
    /// in the item's lexical scopes, then the prelude; a path through its
    /// modules, which must grant access.
    pub(super) fn resolve_attr(
        &mut self,
        w: &AttrWork,
        force: bool,
    ) -> Result<Resolved, ExpandError> {
        let AttrKind::Normal(item) = w.attr.kind else {
            unreachable!("a candidate is a normal attribute");
        };
        let file = w.ctx.file;
        let source = &self.c.krate.files[file as usize];
        let forest = source.ast.attr_forest();
        let absolute = item.path.is_absolute(forest);
        let segments: Vec<(Span, bool)> = (item.path.lo..item.path.hi)
            .map(|id| forest.node(id))
            .filter(|node| ident_name(&source.text, node).is_some())
            .map(|node| (node.span, false))
            .collect();
        self.want = Want::Attr;
        let mut blocked = false;
        let found = match segments.as_slice() {
            _ if absolute => {
                let at = (w.ctx.module, w.ctx.scope);
                self.rooted_path_macro(file, at, true, &segments, &mut blocked)
            }
            [single] => {
                let name = self.intern_span(file, single.0);
                let at = (file, single.0.lo);
                self.lexical_macro(w.ctx.scope, name, &mut blocked)
                    .or_else(|| {
                        let mac = self.prelude_macro(name, w.ctx.module, at)?;
                        Some((mac, PUBLIC))
                    })
            }
            _ => self.module_path_macro(file, w.ctx.module, w.ctx.scope, &segments, &mut blocked),
        };
        self.want = Want::Bang;
        // A macro the module may not name is not there.
        let found = found.filter(|&(_, access)| self.c.krate.accessible(access, w.ctx.module));
        match found {
            Some((mac, _)) => Ok(Resolved::Macro(mac)),
            None if blocked && !force => Ok(Resolved::Undetermined),
            // At the attribute (an expanded `cfg_attr`'s span is its
            // outermost source attribute's), as the reference reports it.
            // The names of the crate precede it.
            None => {
                let error = self.name_error(NameError::new(file, w.attr.span.lo, UNRESOLVED));
                self.missing_attr.get_or_insert(error);
                Ok(Resolved::Missing)
            }
        }
    }

    /// Settles an attribute candidate's textual placeholder as empty when it
    /// produces no installed expansion.
    pub(super) fn finish_attr_textual(&mut self, w: &AttrWork) {
        if w.text_node == NONE {
            return;
        }
        let state = self.state();
        if let super::TextNode::Inv { output, .. } = &mut state.textual[w.text_node as usize] {
            *output = w.textual;
        }
        state.unexpanded[w.ctx.module as usize] -= 1;
    }

    /// Applies the attribute macro a candidate resolved to.
    pub(super) fn apply_attr(&mut self, w: &AttrWork, mac: u32) -> Result<(), ExpandError> {
        match self.state().declared.get(&mac) {
            Some(&(super::declared::Declared::GlobalAllocator, _)) => {
                return self.apply_global_allocator(w, mac);
            }
            Some(&(super::declared::Declared::AllocErrorHandler, _)) => {
                return self.apply_alloc_error_handler(w, mac);
            }
            // A source core's `test` (serde_core's `#[test]`).
            Some(&(super::declared::Declared::Test, _)) => {
                return test_contract(w.ctx.file, &w.attr, w.owner)
                    .map_err(|error| self.name_error(error))
                    .and_then(|()| self.apply_test(w, mac));
            }
            _ => {}
        }
        if self.state().declared.contains_key(&mac) {
            return self.apply_derive(w, mac);
        }
        match self.state().macros[mac as usize].kind {
            MacroKind::Attr(AttrMacro::Test) => {
                test_contract(w.ctx.file, &w.attr, w.owner)
                    .map_err(|error| self.name_error(error))?;
                self.finish_attr_textual(w);
                Ok(())
            }
            MacroKind::Procedural { krate, entry, .. } => {
                if w.owner == Owner::Syntax {
                    let error = NameError::new(w.ctx.file, w.attr.span.lo, NOT_ITEM);
                    return Err(self.name_error(error));
                }
                self.apply_procedural_attr(w, mac, krate, entry)
            }
            _ => unreachable!("attribute lookups find attribute macros"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BUILTIN_ATTRS, INERT_MACROS, TOOLS};

    #[test]
    fn tables_are_sorted() {
        assert!(BUILTIN_ATTRS.is_sorted());
        assert!(INERT_MACROS.is_sorted());
        assert!(TOOLS.is_sorted());
    }
}
