//! Source language and diagnostic items: each `#[lang = "..."]` and
//! `#[rustc_diagnostic_item = "..."]` attribute of a `no_core` crate is
//! validated once, on every enabled attribute owner, and its
//! declarations bound before typing.
//!
//! The language items are rustc 1.98.0's `language_item_table!`
//! (`rustc_hir::lang_items`): each name's declaration target and generic
//! requirement. In order ([`bind`]):
//!
//! - every `lang` attribute, in source order, needs a string literal
//!   naming an item in the table (not rustc's experimental
//!   `default_trait1..4`), at the attribute;
//! - a claim needs its crate's `lang_items` request;
//! - a declaring owner's first name already claimed is a duplicate, and
//!   a second name on one declaration is an error, at the item (rustc's
//!   E0152);
//! - an owner the roles do not index (a module, field, statement,
//!   parameter, `use`, extern block or block) claims nothing;
//! - a declaration of another kind or owner than the item's target, or
//!   with another generic parameter count, is an error at the item
//!   (rustc's E0718). Associated items count their block's parameters,
//!   and every parameter counts, lifetimes included, as rustc counts;
//! - an impl block or `macro_rules!` item names no trait.
//!
//! A diagnostic item names one declaration: a second is a duplicate at
//! its item. The unwind-safety roles (`unwind_safe_trait`,
//! `ref_unwind_safe_trait`) require a safe auto trait, and `Send` an
//! unsafe auto trait, as the source library declares them.
//!
//! A trait item of the operator and cloning-marker family on another kind
//! has its own message.

use crate::attr::{AttrInput, AttrKind};
use crate::lints::{LResult, LintError, Linter};
use crate::names::{DefKind, NONE, Ns, ScopeKind};
use crate::syntax::{ItemKind, Kind, NodeId};

/// A language item's declaration target (rustc's `Target`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Trait,
    Fn,
    Struct,
    Enum,
    Union,
    Variant,
    AssocTy,
    AssocConst,
    /// A required trait method (rustc's `MethodKind::Trait { body: false }`).
    TraitMethod,
    /// A method of an inherent impl.
    InherentMethod,
}

/// A language item's generic requirement (rustc's `GenericRequirement`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Generics {
    Any,
    Exact(u8),
    Minimum(u8),
}

use Generics as G;
use Target as T;

/// rustc 1.98.0's language items: name, target and generic requirement.
pub const LANG_ITEMS: &[(&str, Target, Generics)] = &[
    ("sized", T::Trait, G::Exact(0)),
    ("meta_sized", T::Trait, G::Exact(0)),
    ("pointee_sized", T::Trait, G::Exact(0)),
    ("unsize", T::Trait, G::Minimum(1)),
    ("mem_align_const", T::AssocConst, G::Exact(0)),
    ("mem_size_const", T::AssocConst, G::Exact(0)),
    ("offset_of", T::Fn, G::Exact(1)),
    ("structural_peq", T::Trait, G::Any),
    ("copy", T::Trait, G::Exact(0)),
    ("clone", T::Trait, G::Any),
    ("clone_fn", T::TraitMethod, G::Any),
    ("use_cloned", T::Trait, G::Any),
    ("trivial_clone", T::Trait, G::Any),
    ("sync", T::Trait, G::Exact(0)),
    ("discriminant_kind", T::Trait, G::Any),
    ("discriminant_type", T::AssocTy, G::Any),
    ("pointee_trait", T::Trait, G::Any),
    ("metadata_type", T::AssocTy, G::Any),
    ("dyn_metadata", T::Struct, G::Any),
    ("freeze", T::Trait, G::Exact(0)),
    ("unsafe_unpin", T::Trait, G::Exact(0)),
    ("fn_ptr_trait", T::Trait, G::Exact(0)),
    ("fn_ptr_addr", T::TraitMethod, G::Any),
    ("drop", T::Trait, G::Any),
    ("destruct", T::Trait, G::Any),
    ("async_drop", T::Trait, G::Any),
    ("async_drop_in_place", T::Fn, G::Exact(1)),
    ("coerce_unsized", T::Trait, G::Minimum(1)),
    ("dispatch_from_dyn", T::Trait, G::Minimum(1)),
    ("transmute_opts", T::Struct, G::Exact(0)),
    ("transmute_trait", T::Trait, G::Exact(2)),
    ("add", T::Trait, G::Exact(1)),
    ("sub", T::Trait, G::Exact(1)),
    ("mul", T::Trait, G::Exact(1)),
    ("div", T::Trait, G::Exact(1)),
    ("rem", T::Trait, G::Exact(1)),
    ("neg", T::Trait, G::Exact(0)),
    ("not", T::Trait, G::Exact(0)),
    ("bitxor", T::Trait, G::Exact(1)),
    ("bitand", T::Trait, G::Exact(1)),
    ("bitor", T::Trait, G::Exact(1)),
    ("shl", T::Trait, G::Exact(1)),
    ("shr", T::Trait, G::Exact(1)),
    ("add_assign", T::Trait, G::Exact(1)),
    ("sub_assign", T::Trait, G::Exact(1)),
    ("mul_assign", T::Trait, G::Exact(1)),
    ("div_assign", T::Trait, G::Exact(1)),
    ("rem_assign", T::Trait, G::Exact(1)),
    ("bitxor_assign", T::Trait, G::Exact(1)),
    ("bitand_assign", T::Trait, G::Exact(1)),
    ("bitor_assign", T::Trait, G::Exact(1)),
    ("shl_assign", T::Trait, G::Exact(1)),
    ("shr_assign", T::Trait, G::Exact(1)),
    ("index", T::Trait, G::Exact(1)),
    ("index_mut", T::Trait, G::Exact(1)),
    ("unsafe_cell", T::Struct, G::Any),
    ("unsafe_pinned", T::Struct, G::Any),
    ("va_arg_safe", T::Trait, G::Any),
    ("va_list", T::Struct, G::Any),
    ("deref", T::Trait, G::Exact(0)),
    ("deref_mut", T::Trait, G::Exact(0)),
    ("deref_pure", T::Trait, G::Exact(0)),
    ("deref_target", T::AssocTy, G::Any),
    ("receiver", T::Trait, G::Any),
    ("receiver_target", T::AssocTy, G::Any),
    ("legacy_receiver", T::Trait, G::Any),
    ("fn", T::Trait, G::Exact(1)),
    ("fn_mut", T::Trait, G::Exact(1)),
    ("fn_once", T::Trait, G::Exact(1)),
    ("async_fn", T::Trait, G::Exact(1)),
    ("async_fn_mut", T::Trait, G::Exact(1)),
    ("async_fn_once", T::Trait, G::Exact(1)),
    ("async_fn_once_output", T::AssocTy, G::Exact(1)),
    ("call_once_future", T::AssocTy, G::Exact(1)),
    ("call_ref_future", T::AssocTy, G::Exact(2)),
    ("async_fn_kind_helper", T::Trait, G::Exact(1)),
    ("async_fn_kind_upvars", T::AssocTy, G::Exact(5)),
    ("fn_once_output", T::AssocTy, G::Any),
    ("iterator", T::Trait, G::Exact(0)),
    ("fused_iterator", T::Trait, G::Exact(0)),
    ("future_trait", T::Trait, G::Exact(0)),
    ("future_output", T::AssocTy, G::Exact(0)),
    ("async_iterator", T::Trait, G::Exact(0)),
    ("coroutine_state", T::Enum, G::Any),
    ("coroutine", T::Trait, G::Exact(1)),
    ("coroutine_return", T::AssocTy, G::Exact(1)),
    ("coroutine_yield", T::AssocTy, G::Exact(1)),
    ("coroutine_resume", T::TraitMethod, G::Any),
    ("unpin", T::Trait, G::Any),
    ("pin", T::Struct, G::Any),
    ("Ordering", T::Enum, G::Exact(0)),
    ("eq", T::Trait, G::Exact(1)),
    ("partial_ord", T::Trait, G::Exact(1)),
    ("c_void", T::Enum, G::Any),
    ("type_info", T::Struct, G::Any),
    ("type_id", T::Struct, G::Any),
    ("panic", T::Fn, G::Exact(0)),
    ("panic_nounwind", T::Fn, G::Exact(0)),
    ("panic_fmt", T::Fn, G::Any),
    ("panic_display", T::Fn, G::Any),
    ("const_panic_fmt", T::Fn, G::Any),
    ("panic_bounds_check", T::Fn, G::Exact(0)),
    ("panic_misaligned_pointer_dereference", T::Fn, G::Exact(0)),
    ("panic_info", T::Struct, G::Any),
    ("panic_location", T::Struct, G::Any),
    ("panic_impl", T::Fn, G::Any),
    ("panic_cannot_unwind", T::Fn, G::Exact(0)),
    ("panic_in_cleanup", T::Fn, G::Exact(0)),
    ("panic_const_add_overflow", T::Fn, G::Any),
    ("panic_const_sub_overflow", T::Fn, G::Any),
    ("panic_const_mul_overflow", T::Fn, G::Any),
    ("panic_const_div_overflow", T::Fn, G::Any),
    ("panic_const_rem_overflow", T::Fn, G::Any),
    ("panic_const_neg_overflow", T::Fn, G::Any),
    ("panic_const_shr_overflow", T::Fn, G::Any),
    ("panic_const_shl_overflow", T::Fn, G::Any),
    ("panic_const_div_by_zero", T::Fn, G::Any),
    ("panic_const_rem_by_zero", T::Fn, G::Any),
    ("panic_const_coroutine_resumed", T::Fn, G::Any),
    ("panic_const_async_fn_resumed", T::Fn, G::Any),
    ("panic_const_async_gen_fn_resumed", T::Fn, G::Any),
    ("panic_const_gen_fn_none", T::Fn, G::Any),
    ("panic_const_coroutine_resumed_panic", T::Fn, G::Any),
    ("panic_const_async_fn_resumed_panic", T::Fn, G::Any),
    ("panic_const_async_gen_fn_resumed_panic", T::Fn, G::Any),
    ("panic_const_gen_fn_none_panic", T::Fn, G::Any),
    ("panic_null_pointer_dereference", T::Fn, G::Any),
    ("panic_invalid_enum_construction", T::Fn, G::Any),
    ("panic_const_coroutine_resumed_drop", T::Fn, G::Any),
    ("panic_const_async_fn_resumed_drop", T::Fn, G::Any),
    ("panic_const_async_gen_fn_resumed_drop", T::Fn, G::Any),
    ("panic_const_gen_fn_none_drop", T::Fn, G::Any),
    ("begin_panic", T::Fn, G::Any),
    ("format_argument", T::Struct, G::Any),
    ("format_arguments", T::Struct, G::Any),
    ("drop_glue", T::Fn, G::Exact(1)),
    ("alloc_layout", T::Struct, G::Any),
    ("start", T::Fn, G::Exact(1)),
    ("eh_personality", T::Fn, G::Any),
    ("compiler_move", T::Fn, G::Exact(2)),
    ("compiler_copy", T::Fn, G::Exact(2)),
    ("owned_box", T::Struct, G::Minimum(1)),
    ("global_alloc_ty", T::Struct, G::Any),
    ("phantom_data", T::Struct, G::Exact(1)),
    ("manually_drop", T::Struct, G::Exact(1)),
    ("maybe_dangling", T::Struct, G::Exact(1)),
    ("bikeshed_guaranteed_no_drop", T::Trait, G::Exact(0)),
    ("maybe_uninit", T::Union, G::Any),
    ("termination", T::Trait, G::Any),
    ("Try", T::Trait, G::Any),
    ("tuple_trait", T::Trait, G::Exact(0)),
    ("slice_len_fn", T::InherentMethod, G::Any),
    ("from_residual", T::TraitMethod, G::Any),
    ("from_output", T::TraitMethod, G::Any),
    ("branch", T::TraitMethod, G::Any),
    ("from_yeet", T::Fn, G::Any),
    ("into_try_type", T::Fn, G::Any),
    ("coerce_pointee_validated", T::Trait, G::Exact(0)),
    ("const_param_ty", T::Trait, G::Exact(0)),
    ("Poll", T::Enum, G::Any),
    ("Ready", T::Variant, G::Any),
    ("Pending", T::Variant, G::Any),
    ("AsyncGenReady", T::InherentMethod, G::Exact(1)),
    ("AsyncGenPending", T::AssocConst, G::Exact(1)),
    ("AsyncGenFinished", T::AssocConst, G::Exact(1)),
    ("ResumeTy", T::Struct, G::Any),
    ("get_context", T::Fn, G::Any),
    ("Context", T::Struct, G::Any),
    ("poll", T::TraitMethod, G::Any),
    ("async_iterator_poll_next", T::TraitMethod, G::Exact(0)),
    ("into_async_iter_into_iter", T::TraitMethod, G::Exact(0)),
    ("Option", T::Enum, G::Any),
    ("Some", T::Variant, G::Any),
    ("None", T::Variant, G::Any),
    ("Ok", T::Variant, G::Any),
    ("Err", T::Variant, G::Any),
    ("Continue", T::Variant, G::Any),
    ("Break", T::Variant, G::Any),
    ("into_future", T::TraitMethod, G::Any),
    ("into_iter", T::TraitMethod, G::Any),
    ("next", T::TraitMethod, G::Any),
    ("new_unchecked", T::InherentMethod, G::Any),
    ("RangeFrom", T::Struct, G::Any),
    ("RangeFull", T::Struct, G::Any),
    ("RangeInclusive", T::Struct, G::Any),
    ("range_inclusive_new", T::InherentMethod, G::Any),
    ("Range", T::Struct, G::Any),
    ("RangeToInclusive", T::Struct, G::Any),
    ("RangeTo", T::Struct, G::Any),
    ("RangeMax", T::AssocConst, G::Exact(0)),
    ("RangeMin", T::AssocConst, G::Exact(0)),
    ("RangeSub", T::TraitMethod, G::Exact(0)),
    ("RangeFromCopy", T::Struct, G::Any),
    ("RangeCopy", T::Struct, G::Any),
    ("RangeInclusiveCopy", T::Struct, G::Any),
    ("RangeToInclusiveCopy", T::Struct, G::Any),
    ("String", T::Struct, G::Any),
    ("CStr", T::Struct, G::Any),
    ("contract_build_check_ensures", T::Fn, G::Any),
    ("contract_check_requires", T::Fn, G::Any),
    ("contract_check_ensures", T::Fn, G::Any),
    ("reborrow", T::Trait, G::Exact(0)),
    ("coerce_shared", T::Trait, G::Exact(1)),
    ("field_representing_type", T::Struct, G::Exact(3)),
    ("field", T::Trait, G::Exact(0)),
    ("field_base", T::AssocTy, G::Exact(0)),
    ("field_type", T::AssocTy, G::Exact(0)),
    ("field_offset", T::AssocConst, G::Exact(0)),
    ("From", T::Trait, G::Exact(1)),
    ("memcpy_fn", T::Fn, G::Any),
    ("memmove_fn", T::Fn, G::Any),
    ("memset_fn", T::Fn, G::Any),
    ("memcmp_fn", T::Fn, G::Any),
    ("bcmp_fn", T::Fn, G::Any),
    ("strlen_fn", T::Fn, G::Any),
];

/// The trait items whose other-kind declaration the reference reports
/// as an operator or cloning marker (evidence: lang probes).
const OPERATOR_MARKERS: &[&str] = &[
    "structural_peq",
    "trivial_clone",
    "sync",
    "unsafe_unpin",
    "dispatch_from_dyn",
    "transmute_trait",
    "add",
    "sub",
    "div",
    "neg",
    "not",
    "bitor",
    "shl",
    "unpin",
    "eq",
    "partial_ord",
    "const_param_ty",
    "From",
];

const UNSUPPORTED: &str = "unsupported source language item";
const DUPLICATE: &str = "duplicate source language item";
const OPERATOR_TARGET: &str = "source language operator or cloning marker requires an actual trait";
const TARGET: &str = "source language item differs from its required declaration target or owner";
const ARITY: &str = "source language item differs from its required generic arity";
const NO_DROP_ARITY: &str = "source NoDrop requires zero written generic parameters";
const DIAGNOSTIC_DUPLICATE: &str = "duplicate diagnostic item";
const UNWIND_ROLE: &str =
    "unwind safety diagnostic identity requires its actual safe module auto trait";
const SEND_ROLE: &str = "Send requires its actual unsafe module auto trait";

/// rustc 1.98's weak language items (`weak_lang_items!`). A foreign
/// declaration of one names the definition another crate provides and
/// binds nothing (rustc's `CollectWeak::Ignore`: core declares
/// `panic_impl` in two functions' extern blocks).
const WEAK: [&str; 2] = ["panic_impl", "eh_personality"];

/// The bound source roles, in binding (definition) order.
#[derive(Debug, Default)]
pub struct Roles {
    /// Each language item's [`LANG_ITEMS`] index and declaration.
    pub lang: Vec<(u16, u32)>,
    /// Each diagnostic item's name and declaration.
    pub diagnostic: Vec<(String, u32)>,
}

impl Roles {
    /// The declarations that are bound to any.
    pub fn bound(&self) -> Vec<u32> {
        let diagnostic = self.diagnostic.iter().map(|&(_, def)| def);
        self.lang
            .iter()
            .map(|&(_, def)| def)
            .chain(diagnostic)
            .collect()
    }

    /// The declaration bound to language item `name`, if any.
    pub fn lang_item(&self, name: &str) -> Option<u32> {
        self.lang
            .iter()
            .find(|&&(at, _)| LANG_ITEMS[usize::from(at)].0 == name)
            .map(|&(_, def)| def)
    }
}

/// One attribute owner's role attributes: each `lang` attribute in
/// source order, with its offset, and each diagnostic item name.
struct Claims {
    file: u32,
    /// The attributed node, under every attribute layer.
    item: NodeId,
    lang: Vec<(u32, Lang)>,
    diagnostic: Vec<String>,
    /// The role-bearing definition the owner declares, if any.
    def: Option<u32>,
}

/// One `lang` attribute's value.
enum Lang {
    /// A word, a group or a single non-string literal.
    Form,
    Name(String),
    /// Another value (a macro call), which binds nothing.
    Unbound,
}

/// How an owner's language item claims bind.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Binding {
    /// A declaration the roles index.
    Declaration,
    /// An impl block or a `macro_rules!` item: claims take part in the
    /// duplicate checks but name no trait.
    Unidentified,
    /// Any other owner (a module, a field, a statement, a parameter, a
    /// `use` or an extern block, a block's inner attributes).
    Unindexed,
}

impl Claims {
    /// The supported or weak language item names it claims.
    fn names(&self) -> impl Iterator<Item = &str> {
        self.lang.iter().filter_map(|(_, lang)| match lang {
            Lang::Name(name) => Some(name.as_str()),
            _ => None,
        })
    }

    /// Its item's start.
    fn at(&self, linter: &Linter<'_>) -> u32 {
        linter.k.files[self.file as usize]
            .ast
            .node(self.item)
            .span
            .lo
    }

    fn binding(&self, linter: &Linter<'_>, first: &str) -> Binding {
        if let Some(def) = self.def {
            // A variant indexes variant items only (reference probes).
            let variant = linter.k.defs[def as usize].kind == DefKind::Variant;
            let item = LANG_ITEMS.iter().find(|item| item.0 == first);
            if !variant || item.is_some_and(|item| item.1 == Target::Variant) {
                return Binding::Declaration;
            }
            return Binding::Unindexed;
        }
        let ast = &linter.k.files[self.file as usize].ast;
        match ast.node(self.item).kind {
            Kind::Item(id) => match ast.item(id).kind {
                ItemKind::Impl { .. } | ItemKind::MacroRules(_) => Binding::Unidentified,
                _ => Binding::Unindexed,
            },
            _ => Binding::Unindexed,
        }
    }
}

const MULTIPLE: &str = "multiple lang attributes on one declaration";
const UNINDEXED: &str = "source binding requires an indexed declaration owner";
const IDENTITY: &str = "source trait identity does not match its actual declaration";

/// Validates and binds the source roles of a `no_core` crate into
/// `linter.roles`. Every `lang` attribute of every enabled owner, in
/// unit and source order, needs a string literal naming a supported
/// language item; then a claim needs its crate's `lang_items` request;
/// then each declaring owner's first claim must be new and its only
/// one; then an owner the roles do not index claims nothing; then each
/// declaration's target and arity bind, in definition order; and an
/// impl block or `macro_rules!` item claims no trait (probes of the
/// reference compiler).
pub fn bind(linter: &mut Linter<'_>) -> LResult<()> {
    let k = linter.k;
    if !k.no_core {
        return Ok(());
    }
    let owners = claimed(linter)?;
    for claims in &owners {
        for (at, lang) in &claims.lang {
            let unsupported = match lang {
                Lang::Form => return Err(LintError::new(claims.file, *at, LANG_FORM)),
                Lang::Name(name) => {
                    !LANG_ITEMS.iter().any(|item| item.0 == name)
                        && !claims.def.is_some_and(|def| weak(linter, def, name))
                }
                Lang::Unbound => false,
            };
            if unsupported {
                return Err(LintError::new(claims.file, *at, UNSUPPORTED));
            }
        }
    }
    gate(linter, &owners)?;
    // Duplicate checks are one probe each (a source core binds hundreds).
    // A client's items are its providers' too.
    let mut lang_seen = vec![false; LANG_ITEMS.len()];
    if !k.imported.is_empty() && owners.iter().any(|claims| claims.names().next().is_some()) {
        for (seen, item) in lang_seen.iter_mut().zip(LANG_ITEMS) {
            *seen = (k.imported.source_role(crate::metadata::LANG_ROLE, item.0)).is_some();
        }
    }
    let mut declared = Vec::new();
    for claims in &owners {
        let mut names = claims.names();
        let Some(first) = names.next() else {
            if let Some(def) = claims.def {
                declared.push((def, None, claims));
            }
            continue;
        };
        let binding = claims.binding(linter, first);
        if binding == Binding::Unindexed || claims.def.is_some_and(|def| weak(linter, def, first)) {
            continue;
        }
        let index = (LANG_ITEMS.iter().position(|item| item.0 == first))
            .expect("claimed language items are supported");
        let error = |message| LintError::new(claims.file, claims.at(linter), message);
        if lang_seen[index] {
            return Err(error(DUPLICATE));
        }
        lang_seen[index] = true;
        if names.next().is_some() {
            return Err(error(MULTIPLE));
        }
        if let Some(def) = claims.def {
            declared.push((def, Some(index), claims));
        }
    }
    // An owner that declares nothing the roles index (a module, a `use`)
    // is no auto trait either.
    for claims in owners.iter().filter(|claims| claims.def.is_none()) {
        if claims.diagnostic.iter().any(|name| name == "Send") {
            return Err(LintError::new(claims.file, claims.at(linter), SEND_ROLE));
        }
    }
    for claims in &owners {
        if let Some(first) = claims.names().next()
            && claims.binding(linter, first) == Binding::Unindexed
        {
            let root = k.modules[k.root_of_crate(k.crate_of_file(claims.file)) as usize].file;
            return Err(LintError::new(root, 0, UNINDEXED));
        }
    }
    declared.sort_unstable_by_key(|&(def, ..)| def);
    linter.roles = bind_declared(linter, &declared)?;
    for claims in &owners {
        if let Some(first) = claims.names().next()
            && claims.binding(linter, first) == Binding::Unidentified
        {
            return Err(LintError::new(claims.file, claims.at(linter), IDENTITY));
        }
    }
    Ok(())
}

/// Binds the declarations `declared`, in definition order: each with
/// its language item's [`LANG_ITEMS`] index, checked against its target
/// and arity, and its diagnostic item.
fn bind_declared(
    linter: &Linter<'_>,
    declared: &[(u32, Option<usize>, &Claims)],
) -> LResult<Roles> {
    let k = linter.k;
    let mut roles = Roles::default();
    for &(def, index, claims) in declared {
        let d = k.defs[def as usize];
        let error = |message| LintError::new(d.file, item_at(linter, def), message);
        if let Some(index) = index {
            let (name, target, generics) = LANG_ITEMS[index];
            let (actual, count) = actual_target(linter, def);
            if actual != Some(target) {
                let operator = target == Target::Trait && OPERATOR_MARKERS.contains(&name);
                return Err(error(if operator { OPERATOR_TARGET } else { TARGET }));
            }
            let arity = match generics {
                Generics::Any => true,
                Generics::Exact(n) => count == u32::from(n),
                Generics::Minimum(n) => count >= u32::from(n),
            };
            if !arity {
                return Err(error(if name == "bikeshed_guaranteed_no_drop" {
                    NO_DROP_ARITY
                } else {
                    ARITY
                }));
            }
            roles.lang.push((index as u16, def));
        }
        for name in &claims.diagnostic {
            let auto = auto_trait(linter, def);
            match name.as_str() {
                "unwind_safe_trait" | "ref_unwind_safe_trait" if auto != Some(false) => {
                    return Err(error(UNWIND_ROLE));
                }
                "Send" if auto != Some(true) => return Err(error(SEND_ROLE)),
                _ => {}
            }
            roles.diagnostic.push((name.clone(), def));
        }
    }
    Ok(roles)
}

/// Each enabled owner with role attributes, in unit and source order,
/// with the role-bearing definition it declares.
fn claimed(linter: &Linter<'_>) -> LResult<Vec<Claims>> {
    let k = linter.k;
    let mut owners: Vec<Claims> = Vec::new();
    let mut by_item: crate::names::FxMap<u64, usize> = crate::names::FxMap::default();
    crate::lints::docattrs::for_indexed_layers(
        linter,
        crate::lints::docattrs::LayerKind::Roles,
        |file, owner, attrs| {
            let source = &k.files[file as usize];
            let mut item = owner;
            while let Kind::Attributed { owned, .. } = source.ast.node(item).kind {
                item = owned;
            }
            let at = *by_item
                .entry(crate::names::node_key(file, item.index()))
                .or_insert_with(|| {
                    owners.push(Claims {
                        file,
                        item,
                        lang: Vec::new(),
                        diagnostic: Vec::new(),
                        def: None,
                    });
                    owners.len() - 1
                });
            claim(linter, &source.text, attrs, &mut owners[at]);
            Ok(())
        },
    )?;
    // One crate names each diagnostic item once, whatever item declares
    // it (rustc collects them from items alone, not fields).
    let mut seen: crate::names::FxSet<(u32, &str)> = crate::names::FxSet::default();
    for claims in owners.iter().filter(|claims| !claims.diagnostic.is_empty()) {
        if !matches!(
            k.files[claims.file as usize].ast.node(claims.item).kind,
            Kind::Item(_)
        ) {
            continue;
        }
        let krate = k.crate_of_file(claims.file);
        for name in &claims.diagnostic {
            if !seen.insert((krate, name)) {
                let at = claims.at(linter);
                return Err(LintError::new(claims.file, at, DIAGNOSTIC_DUPLICATE));
            }
        }
    }
    if owners.is_empty() {
        return Ok(owners);
    }
    for def in k.own_defs() {
        let d = k.defs[def as usize];
        let roled = matches!(
            d.kind,
            DefKind::Function
                | DefKind::Struct
                | DefKind::Enum
                | DefKind::Trait
                | DefKind::TraitAlias
                | DefKind::Alias
                | DefKind::Const
                | DefKind::Static
        ) || (d.kind == DefKind::Variant && d.ns == Ns::Type);
        if !roled || d.file == NONE || def == k.root_def {
            continue;
        }
        if let Some(&at) = by_item.get(&crate::names::node_key(d.file, d.node)) {
            owners[at].def.get_or_insert(def);
        }
    }
    Ok(owners)
}

/// Adds the role attributes among effective attributes `attrs` to
/// `claims`.
fn claim(
    linter: &Linter<'_>,
    src: &str,
    attrs: &[crate::configuration::AttrEffect],
    claims: &mut Claims,
) {
    let ast = &linter.k.files[claims.file as usize].ast;
    let forest = ast.attr_forest();
    let string = |first, after| {
        let state = &linter.expanded.state;
        state.attr_string(ast, src, claims.file, (first, after))
    };
    for effect in attrs {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let lang = item.path.is_word(forest, src, "lang");
        if !lang && !item.path.is_word(forest, src, "rustc_diagnostic_item") {
            continue;
        }
        let AttrInput::Value { first, after } = item.input else {
            if lang {
                claims.lang.push((effect.attr.span.lo, Lang::Form));
            }
            continue;
        };
        if !lang {
            if let Some(name) = string(first, after) {
                claims.diagnostic.push(name);
            }
            continue;
        }
        // A word, a group or a single non-string literal is not a
        // language item name (probes).
        let value = if after == first + 1 && non_string_literal(forest.node(first).kind) {
            Lang::Form
        } else {
            string(first, after).map_or(Lang::Unbound, Lang::Name)
        };
        claims.lang.push((effect.attr.span.lo, value));
    }
}

const LANG_FEATURE: &str = "lang requires its explicit source feature";
const LANG_FORM: &str = "lang requires a string literal";

/// A language item needs its crate's `lang_items` request: the first
/// owner claiming one in a crate without it is an error at its item,
/// weak foreign declarations included.
fn gate(linter: &Linter<'_>, owners: &[Claims]) -> LResult<()> {
    let k = linter.k;
    let mut gated: crate::names::FxMap<u32, bool> = crate::names::FxMap::default();
    for claims in owners {
        if claims.names().next().is_none() {
            continue;
        }
        let root = k.root_of_crate(k.crate_of_file(claims.file));
        let requested = match gated.get(&root) {
            Some(&requested) => requested,
            None => {
                let requests = super::stability::requested_in(linter, root)?;
                let requested = requests.iter().any(|name| name == "lang_items");
                *gated.entry(root).or_insert(requested)
            }
        };
        if !requested {
            return Err(LintError::new(claims.file, claims.at(linter), LANG_FEATURE));
        }
    }
    Ok(())
}

/// Whether token node `kind` is a literal other than a string.
fn non_string_literal(kind: crate::tree::NodeKind) -> bool {
    use crate::lexer::TokenKind as T;
    matches!(
        kind,
        crate::tree::NodeKind::Token(
            T::Integer
                | T::Float
                | T::Char
                | T::Byte
                | T::ByteStr
                | T::CStr
                | T::RawByteStr
                | T::RawCStr
        )
    )
}

/// Whether `def` is a foreign declaration of weak language item `name`.
fn weak(linter: &Linter<'_>, def: u32, name: &str) -> bool {
    linter.k.foreign.contains_key(&def) && WEAK.contains(&name)
}

/// Declaration `def`'s position: its item's start.
fn item_at(linter: &Linter<'_>, def: u32) -> u32 {
    let d = linter.k.defs[def as usize];
    let ast = &linter.k.files[d.file as usize].ast;
    ast.node(NodeId::from_index(d.node)).span.lo
}

/// Whether attributed node `node` may declare a language item: an
/// attribute named `lang` or `cfg_attr` (a cheap test before its
/// effective attributes are read).
pub fn mentions_lang(ast: &crate::syntax::Ast, src: &str, node: NodeId) -> bool {
    let Kind::Attributed { first, end, .. } = ast.node(node).kind else {
        return false;
    };
    let forest = ast.attr_forest();
    ast.attr_captures()[first as usize..end as usize]
        .iter()
        .any(|capture| {
            matches!(
                crate::expand::attrs::peek_name(forest, src, capture.first, capture.after),
                Some(("lang" | "cfg_attr", false))
            )
        })
}

/// The first `#[lang = "..."]` value among effective attributes `attrs`.
pub fn lang_value(
    ast: &crate::syntax::Ast,
    src: &str,
    attrs: &[crate::configuration::AttrEffect],
) -> Option<String> {
    let forest = ast.attr_forest();
    attrs.iter().find_map(|effect| match effect.attr.kind {
        AttrKind::Normal(item) if item.path.is_word(forest, src, "lang") => match item.input {
            AttrInput::Value { first, after } => lang_string(forest, src, first, after),
            _ => None,
        },
        _ => None,
    })
}

/// A `lang` attribute's value tokens `first..after`: a string, or
/// `stringify!(NAME)` (core's `panic_const!` items: `#[lang =
/// stringify!($lang)]`).
fn lang_string(forest: &crate::tree::Forest, src: &str, first: u32, after: u32) -> Option<String> {
    use crate::lexer::{Punct, TokenKind};
    use crate::tree::NodeKind;
    if let Some(value) = crate::lints::attrs::string_value(forest, src, first, after) {
        return Some(value);
    }
    if after < first + 3 {
        return None;
    }
    let name = forest.node(first);
    let group = forest.node(first + 2);
    let stringify = name.kind == NodeKind::Token(TokenKind::Ident)
        && crate::tree::ident_name(src, name) == Some(("stringify", false))
        && forest.node(first + 1).is_punct(Punct::Not)
        && group.group() == Some(crate::tree::Delim::Paren)
        && group.after == after;
    let inner = forest.children(first + 2);
    if !stringify || inner.end != inner.start + 1 {
        return None;
    }
    let ident = forest.node(inner.start);
    match ident.kind {
        NodeKind::Token(TokenKind::Ident) => {
            crate::tree::ident_name(src, ident).map(|(name, _)| name.to_owned())
        }
        _ => None,
    }
}

/// Whether `def` is an auto trait, and then whether it is unsafe.
fn auto_trait(linter: &Linter<'_>, def: u32) -> Option<bool> {
    match item_kind(linter, def)? {
        ItemKind::Trait {
            is_auto: true,
            is_unsafe,
            is_alias: false,
            ..
        } => Some(is_unsafe),
        _ => None,
    }
}

fn item_kind(linter: &Linter<'_>, def: u32) -> Option<ItemKind> {
    let d = linter.k.defs[def as usize];
    let ast = &linter.k.files[d.file as usize].ast;
    match ast.node(NodeId::from_index(d.node)).kind {
        Kind::Item(id) => Some(ast.item(id).kind),
        _ => None,
    }
}

/// Definition `def`'s declaration target and its generic parameter
/// count, with its block's for an associated item.
fn actual_target(linter: &Linter<'_>, def: u32) -> (Option<Target>, u32) {
    let k = linter.k;
    let d = k.defs[def as usize];
    let ast = &k.files[d.file as usize].ast;
    if d.kind == DefKind::Variant {
        return (Some(Target::Variant), 0);
    }
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return (None, 0);
    };
    let item = ast.item(id);
    let own = ast.list(item.generics).len() as u32;
    // An associated item's block: whether it is a trait, an inherent
    // impl or a trait impl, and its parameter count.
    let block = (d.scope != NONE
        && matches!(
            k.scopes[d.scope as usize].kind,
            ScopeKind::Impl | ScopeKind::Trait
        ))
    .then(|| linter.block_self(d.scope))
    .flatten()
    .and_then(|block| {
        let b = k.defs[block as usize];
        let ast = &k.files[b.file as usize].ast;
        match ast.node(NodeId::from_index(b.node)).kind {
            Kind::Item(id) => Some(ast.item(id)),
            _ => None,
        }
    });
    let (owner, inherited) = match block {
        Some(b) => {
            let owner = match b.kind {
                ItemKind::Trait { .. } => Owner::Trait,
                ItemKind::Impl {
                    trait_path: None, ..
                } => Owner::Inherent,
                _ => Owner::TraitImpl,
            };
            (owner, ast.list(b.generics).len() as u32)
        }
        None => (Owner::Module, 0),
    };
    let target = match (item.kind, owner) {
        (
            ItemKind::Trait {
                is_alias: false, ..
            },
            Owner::Module,
        ) => Some(Target::Trait),
        (ItemKind::Function(_), Owner::Module) => Some(Target::Fn),
        (ItemKind::Function(sig), Owner::Trait) if sig.body.is_none() => Some(Target::TraitMethod),
        (ItemKind::Function(_), Owner::Inherent) => Some(Target::InherentMethod),
        (ItemKind::Struct { .. }, Owner::Module) => Some(Target::Struct),
        (ItemKind::Enum { .. }, Owner::Module) => Some(Target::Enum),
        (ItemKind::Union { .. }, Owner::Module) => Some(Target::Union),
        (ItemKind::TypeAlias { .. }, Owner::Trait) => Some(Target::AssocTy),
        (ItemKind::Const { .. }, Owner::Trait | Owner::Inherent | Owner::TraitImpl) => {
            Some(Target::AssocConst)
        }
        _ => None,
    };
    (
        target,
        own + if owner == Owner::Module { 0 } else { inherited },
    )
}

/// An item's owner.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    Module,
    Trait,
    Inherent,
    TraitImpl,
}
