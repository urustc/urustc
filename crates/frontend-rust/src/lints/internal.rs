//! Attribute permissions: a builtin attribute rustc 1.98 declares
//! unstable (`rustc_attr_parsing`'s `AttributeStability`) needs its
//! feature, requested by the crate that spells it or allowed by the
//! macro whose expansion does (rustc's `Span::allows_unstable`; a
//! builtin macro's output is allowed, as rustc marks
//! `#[global_allocator]`'s shims). The internal (`rustc_attrs`) and
//! library stability (`staged_api`) attributes are among them.
//!
//! The check runs after the specific attribute contracts, whose own
//! permission messages (the reference's) come first, and reports the
//! first gated attribute by unit and source order with rustc's
//! `feature_err` explanation.

use super::{LResult, LintError, Linter, docattrs, linkage};
use crate::attr::{AttrInput, AttrKind, Safety};
use crate::expand::State;
use crate::expand::values::{DIAGNOSTIC, DIAGNOSTIC_GATE};
use crate::names::{Crate, walk};
use crate::syntax::{Ast, ItemKind, Kind, NodeId};

/// Each gated builtin attribute and its feature, by name (`coroutine`'s
/// gate is its own contract, [`super::coroutines`]).
pub(super) const GATED: [(&str, &str); 145] = [
    ("allow_internal_unsafe", "allow_internal_unsafe"),
    ("allow_internal_unstable", "allow_internal_unstable"),
    ("cfi_encoding", "cfi_encoding"),
    ("compiler_builtins", "compiler_builtins"),
    ("const_continue", "loop_match"),
    ("coverage", "coverage_attribute"),
    ("custom_mir", "custom_mir"),
    ("default_lib_allocator", "allocator_internals"),
    ("export_stable", "export_stable"),
    ("ffi_const", "ffi_const"),
    ("ffi_pure", "ffi_pure"),
    ("force_target_feature", "effective_target_features"),
    ("fundamental", "fundamental"),
    ("instrument_fn", "instrument_fn"),
    ("lang", "lang_items"),
    ("linkage", "linkage"),
    ("loop_match", "loop_match"),
    ("marker", "marker_trait_attr"),
    ("may_dangle", "dropck_eyepatch"),
    ("move_size_limit", "large_assignments"),
    ("must_not_suspend", "must_not_suspend"),
    ("needs_allocator", "allocator_internals"),
    ("needs_panic_runtime", "needs_panic_runtime"),
    ("no_core", "no_core"),
    ("optimize", "optimize_attribute"),
    ("panic_runtime", "panic_runtime"),
    ("patchable_function_entry", "patchable_function_entry"),
    ("pattern_complexity_limit", "rustc_attrs"),
    ("pin_v2", "pin_ergonomics"),
    ("prelude_import", "prelude_import"),
    ("profiler_runtime", "profiler_runtime"),
    ("reexport_test_harness_main", "custom_test_frameworks"),
    ("register_tool", "register_tool"),
    ("rustc_abi", "rustc_attrs"),
    ("rustc_align", "fn_align"),
    ("rustc_align_static", "static_align"),
    ("rustc_allocator", "rustc_attrs"),
    ("rustc_allocator_zeroed", "rustc_attrs"),
    ("rustc_allocator_zeroed_variant", "rustc_attrs"),
    ("rustc_allow_const_fn_unstable", "rustc_attrs"),
    ("rustc_allow_incoherent_impl", "rustc_attrs"),
    ("rustc_allowed_through_unstable_modules", "staged_api"),
    ("rustc_as_ptr", "rustc_attrs"),
    ("rustc_autodiff", "rustc_attrs"),
    ("rustc_builtin_macro", "rustc_attrs"),
    ("rustc_capture_analysis", "rustc_attrs"),
    ("rustc_clean", "rustc_attrs"),
    ("rustc_coherence_is_core", "rustc_attrs"),
    ("rustc_coinductive", "rustc_attrs"),
    ("rustc_comptime", "rustc_attrs"),
    ("rustc_confusables", "rustc_attrs"),
    ("rustc_const_stable", "staged_api"),
    ("rustc_const_stable_indirect", "rustc_attrs"),
    ("rustc_const_unstable", "staged_api"),
    ("rustc_conversion_suggestion", "rustc_attrs"),
    ("rustc_deallocator", "rustc_attrs"),
    ("rustc_default_body_unstable", "staged_api"),
    ("rustc_delayed_bug_from_inside_query", "rustc_attrs"),
    ("rustc_deny_explicit_impl", "rustc_attrs"),
    ("rustc_deprecated_safe_2024", "rustc_attrs"),
    ("rustc_diagnostic_item", "rustc_attrs"),
    ("rustc_do_not_const_check", "rustc_attrs"),
    ("rustc_doc_primitive", "rustc_attrs"),
    ("rustc_dummy", "rustc_attrs"),
    ("rustc_dump_def_parents", "rustc_attrs"),
    ("rustc_dump_def_path", "rustc_attrs"),
    ("rustc_dump_generics", "rustc_attrs"),
    ("rustc_dump_hidden_type_of_opaques", "rustc_attrs"),
    ("rustc_dump_inferred_outlives", "rustc_attrs"),
    ("rustc_dump_item_bounds", "rustc_attrs"),
    ("rustc_dump_layout", "rustc_attrs"),
    ("rustc_dump_object_lifetime_defaults", "rustc_attrs"),
    ("rustc_dump_predicates", "rustc_attrs"),
    ("rustc_dump_symbol_name", "rustc_attrs"),
    ("rustc_dump_user_args", "rustc_attrs"),
    ("rustc_dump_variances", "rustc_attrs"),
    ("rustc_dump_variances_of_opaques", "rustc_attrs"),
    ("rustc_dump_vtable", "rustc_attrs"),
    ("rustc_dyn_incompatible_trait", "rustc_attrs"),
    ("rustc_effective_visibility", "rustc_attrs"),
    ("rustc_eii_foreign_item", "eii_internals"),
    ("rustc_evaluate_where_clauses", "rustc_attrs"),
    ("rustc_expected_cgu_reuse", "rustc_attrs"),
    ("rustc_force_inline", "rustc_attrs"),
    ("rustc_has_incoherent_inherent_impls", "rustc_attrs"),
    ("rustc_if_this_changed", "rustc_attrs"),
    ("rustc_inherit_overflow_checks", "rustc_attrs"),
    ("rustc_insignificant_dtor", "rustc_attrs"),
    ("rustc_intrinsic", "intrinsics"),
    ("rustc_intrinsic_const_stable_indirect", "rustc_attrs"),
    ("rustc_legacy_const_generics", "rustc_attrs"),
    ("rustc_lint_opt_deny_field_access", "rustc_attrs"),
    ("rustc_lint_opt_ty", "rustc_attrs"),
    ("rustc_lint_query_instability", "rustc_attrs"),
    ("rustc_lint_untracked_query_information", "rustc_attrs"),
    ("rustc_macro_transparency", "rustc_attrs"),
    ("rustc_main", "rustc_attrs"),
    ("rustc_mir", "rustc_attrs"),
    ("rustc_must_implement_one_of", "rustc_attrs"),
    ("rustc_must_match_exhaustively", "rustc_attrs"),
    ("rustc_never_returns_null_ptr", "rustc_attrs"),
    ("rustc_never_type_options", "rustc_attrs"),
    ("rustc_no_implicit_autorefs", "rustc_attrs"),
    ("rustc_no_implicit_bounds", "rustc_attrs"),
    ("rustc_no_mir_inline", "rustc_attrs"),
    ("rustc_no_writable", "rustc_attrs"),
    ("rustc_non_const_trait_method", "rustc_attrs"),
    ("rustc_nonnull_optimization_guaranteed", "rustc_attrs"),
    ("rustc_nounwind", "rustc_attrs"),
    ("rustc_objc_class", "rustc_attrs"),
    ("rustc_objc_selector", "rustc_attrs"),
    ("rustc_offload_kernel", "rustc_attrs"),
    ("rustc_on_unimplemented", "rustc_attrs"),
    ("rustc_paren_sugar", "rustc_attrs"),
    ("rustc_partition_codegened", "rustc_attrs"),
    ("rustc_partition_reused", "rustc_attrs"),
    ("rustc_pass_by_value", "rustc_attrs"),
    ("rustc_pass_indirectly_in_non_rustic_abis", "rustc_attrs"),
    ("rustc_preserve_ub_checks", "rustc_attrs"),
    ("rustc_proc_macro_decls", "rustc_attrs"),
    ("rustc_promotable", "staged_api"),
    ("rustc_pub_transparent", "rustc_attrs"),
    ("rustc_reallocator", "rustc_attrs"),
    ("rustc_regions", "rustc_attrs"),
    ("rustc_reservation_impl", "rustc_attrs"),
    ("rustc_scalable_vector", "rustc_attrs"),
    ("rustc_should_not_be_called_on_const_items", "rustc_attrs"),
    ("rustc_simd_monomorphize_lane_limit", "rustc_attrs"),
    ("rustc_skip_during_method_dispatch", "rustc_attrs"),
    ("rustc_specialization_trait", "rustc_attrs"),
    ("rustc_splat", "splat"),
    ("rustc_std_internal_symbol", "rustc_attrs"),
    ("rustc_strict_coherence", "rustc_attrs"),
    ("rustc_test_marker", "rustc_attrs"),
    ("rustc_then_this_would_need", "rustc_attrs"),
    ("rustc_trivial_field_reads", "rustc_attrs"),
    ("rustc_unroll", "loop_hints"),
    ("rustc_unsafe_specialization_marker", "rustc_attrs"),
    ("sanitize", "sanitize"),
    ("stable", "staged_api"),
    ("test_runner", "custom_test_frameworks"),
    ("thread_local", "thread_local"),
    ("unstable", "staged_api"),
    ("unstable_feature_bound", "staged_api"),
    ("unstable_removed", "staged_api"),
];

const THREAD_LOCAL: &str = "thread_local";
const THREAD_LOCAL_OWNER: &str = "`#[thread_local]` requires a static";
const THREAD_LOCAL_FORM: &str = "`#[thread_local]` takes no argument and no `unsafe`";
const THREAD_LOCAL_TWICE: &str = "duplicate thread_local attribute";

const PAREN_SUGAR: &str = "the `#[rustc_paren_sugar]` attribute is a temporary means of \
     controlling which traits can use parenthetical notation";

/// The feature that builtin attribute `name` needs, if it is gated.
fn gate_of(name: &str) -> Option<&'static str> {
    let at = GATED.binary_search_by(|&(gated, _)| gated.cmp(name)).ok()?;
    Some(GATED[at].1)
}

/// rustc's explanation of a missing `feature` for attribute `name`
/// (`check_attribute_stability`).
fn explain(name: &str, feature: &str) -> String {
    let fixed = match feature {
        "rustc_attrs" => "use of an internal attribute",
        "staged_api" => "stability attributes may not be used outside of the standard library",
        "custom_mir" => "the `#[custom_mir]` attribute is just used for the Rust test suite",
        "allow_internal_unsafe" => "allow_internal_unsafe side-steps the unsafe_code lint",
        "allow_internal_unstable" => {
            "allow_internal_unstable side-steps feature gating and stability checks"
        }
        "compiler_builtins" => {
            "the `#[compiler_builtins]` attribute is used to identify the `compiler_builtins` \
             crate which contains compiler-rt intrinsics and will never be stable"
        }
        "custom_test_frameworks" => "custom test frameworks are an unstable feature",
        "linkage" => "the `linkage` attribute is experimental and not portable across platforms",
        "dropck_eyepatch" => "`may_dangle` has unstable semantics and may be removed in the future",
        "intrinsics" => {
            "the `#[rustc_intrinsic]` attribute is used to declare intrinsics as function items"
        }
        "lang_items" => "lang items are subject to change",
        "prelude_import" => "`#[prelude_import]` is for use by rustc only",
        "profiler_runtime" => {
            "the `#[profiler_runtime]` attribute is used to identify the `profiler_builtins` \
             crate which contains the profiler runtime and will never be stable"
        }
        "thread_local" => {
            "`#[thread_local]` is an experimental feature, and does not currently handle destructors"
        }
        _ => return format!("the `#[{name}]` attribute is an experimental feature"),
    };
    fixed.to_owned()
}

/// The first gated builtin attribute whose feature is neither requested
/// nor allowed where it is spelled.
pub fn check(linter: &Linter<'_>) -> LResult<()> {
    let k = linter.k;
    let state = &linter.expanded.state;
    docattrs::for_indexed_layers(linter, docattrs::LayerKind::Gated, |file, owner, attrs| {
        let source = &k.files[file as usize];
        let forest = source.ast.attr_forest();
        let src = source.text.as_str();
        let mut thread_local = false;
        for effect in attrs {
            let AttrKind::Normal(item) = effect.attr.kind else {
                continue;
            };
            let mut segments = item.path.segments(forest, src);
            let (Some(name), None) = (segments.next(), segments.next()) else {
                continue;
            };
            let Some(feature) = gate_of(name) else {
                continue;
            };
            let mut at = effect.attr.span.lo;
            // A diagnostic item is refused at its name.
            let diagnostic = match item.input {
                AttrInput::Value { first, .. } if name == DIAGNOSTIC => {
                    at = forest.node(first).span.lo;
                    true
                }
                _ => false,
            };
            let injected =
                name == "prelude_import" && crate::expand::injected_prelude(src, at as usize);
            if !linter.requests(file, feature)
                && !injected
                && !state.allows_internal(file, at, feature)
            {
                return Err(match diagnostic {
                    true => LintError::new(file, at, DIAGNOSTIC_GATE),
                    false => LintError::new(file, at, explain(name, feature)),
                });
            }
            if name == THREAD_LOCAL {
                let message = if !owns_static(&source.ast, owner) {
                    THREAD_LOCAL_OWNER
                } else if item.safety == Safety::Unsafe || item.input != AttrInput::Word {
                    THREAD_LOCAL_FORM
                } else if std::mem::replace(&mut thread_local, true) {
                    THREAD_LOCAL_TWICE
                } else {
                    continue;
                };
                return Err(LintError::new(file, at, message));
            }
            // rustc's trait collection also needs the crate's
            // `unboxed_closures` for parenthesized sugar, at the item.
            if name == "rustc_paren_sugar" && !linter.requests(file, "unboxed_closures") {
                let mut item = owner;
                while let Kind::Attributed { owned, .. } = source.ast.node(item).kind {
                    item = owned;
                }
                let at = source.ast.node(item).span.lo;
                return Err(LintError::new(file, at, PAREN_SUGAR));
            }
        }
        Ok(())
    })
}

/// Whether the attributed node `owner` is a static, defined or foreign.
fn owns_static(ast: &Ast, mut owner: NodeId) -> bool {
    while let Kind::Attributed { owned, .. } = ast.node(owner).kind {
        owner = owned;
    }
    matches!(ast.node(owner).kind, Kind::Item(id) if matches!(ast.item(id).kind, ItemKind::Static { .. }))
}

/// The features crate `krate` requests ([`Linter::requests`]).
pub(crate) fn requested(k: &Crate, state: &State, krate: u32) -> Vec<String> {
    let root = k.root_of_crate(krate);
    let source = &k.files[k.modules[root as usize].file as usize];
    let config = linkage::crate_config(state, krate);
    let attrs = walk::effective_attrs(&source.ast, &source.text, config, source.ast.root())
        .unwrap_or_default();
    walk::listed_words(&source.ast, &source.text, &attrs, "feature")
        .into_iter()
        .map(str::to_owned)
        .collect()
}
