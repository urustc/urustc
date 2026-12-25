//! Source-declared derives: `#[derive(PATH, ...)]` in a source core,
//! where `derive` resolves to the core's `#[rustc_builtin_macro] macro
//! derive` and each path to a declared derive macro
//! ([`super::declared`]): `Copy` and `Clone`, and `Debug`, `PartialEq`,
//! `Eq`, `Hash`, `Default`, `PartialOrd`, `Ord` and `ConstParamTy`
//! (spelled as rustc's `deriving` shapes).
//!
//! The attribute is an attribute-macro candidate (a `no_core` crate has
//! no prelude `derive`), so collection removed its item before the item
//! took any definition ([`super::attrs`]). Applying it appends the
//! derived impls, then the item's own text without the attribute, and
//! collects both in the item's place. That is the reference's numbering:
//! derived items after every written one, in worklist order; within one
//! attribute each `Copy` impl before the `Clone` ones, whatever the list
//! order or the macros' definition order, the other derives after them in
//! list order, then the item (`num/`). The impls are rustc's
//! (`rustc_builtin_macros::deriving`): each type parameter gains the
//! trait as a bound, and `clone` clones each field through `match self`,
//! the shape whose procedure the reference emits (`ds/varC.rs`); a
//! union's `clone` is rustc's `let _: AssertParamIsCopy<Self>; *self`
//! (the reference accepts union derives). Each derive is an invocation at
//! its path in the list: its impls report at the path's last character,
//! in a frame for the derive macro and those of whatever wrote the path;
//! the item's copy keeps its own offsets. A copied `$crate` keeps the
//! crate the item's names ([`Dollar`]).

use std::rc::Rc;

use super::attrs::{AttrWork, Want};
use super::declared::Declared;
use super::imported::Dollar;
use super::procedural::interface::EntryKind;
use super::{
    ExpandError, INHERIT, InvPos, InvRec, MacroKind, OriginRec, Pending, Session, State,
    syntax_context,
};
use crate::attr::{AttrInput, AttrKind};
use crate::lexer::{Lexer, Punct, Span, Token, TokenKind};
use crate::names::{NONE, NameError, walk};
use crate::syntax::generated::{Grammar, ItemContext, OpaqueRef};
use crate::syntax::{Ast, ItemKind, Kind, NodeId, Shape, Tok, TyFlavor, classify};
use crate::tree::{NodeKind, ident_name};

const PATH_LIST: &str = "derive requires a parenthesized path list";
pub(super) const TARGET: &str = "this source derive requires a struct or enum";
const DERIVE_TARGET: &str = "builtin derive requires a struct or enum";
const UNION: &str = "this derive does not support unions";
const UNRESOLVED: &str = "unresolved attribute macro is not in path scope";
/// A source core's derive list names no derive macro there.
const NOT_A_DERIVE: &str = "unresolved derive macro";
/// The derives of rustc's prelude a course crate's derive list may name
/// beside a procedural entry (the type checker refuses all but four).
pub(super) const LIBRARY_DERIVES: [&str; 9] = [
    "Clone",
    "Copy",
    "Debug",
    "Default",
    "Eq",
    "Hash",
    "Ord",
    "PartialEq",
    "PartialOrd",
];
const NO_DEFAULT: &str = "Default derive on an enum requires a default variant";
const DEFAULTS: &str = "Default derive requires exactly one default variant";
const DEFAULT_UNIT: &str = "Default derive requires a unit default variant with exhaustive fields";

/// A derive macro this profile expands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Derivable {
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Default,
    PartialOrd,
    Ord,
    ConstParamTy,
}

impl Derivable {
    /// The derive a `#[rustc_builtin_macro]` named `name` expands.
    pub fn of(name: &str) -> Option<Derivable> {
        Some(match name {
            "Copy" => Derivable::Copy,
            "Clone" => Derivable::Clone,
            "Debug" => Derivable::Debug,
            "PartialEq" => Derivable::PartialEq,
            "Eq" => Derivable::Eq,
            "Hash" => Derivable::Hash,
            "Default" => Derivable::Default,
            "PartialOrd" => Derivable::PartialOrd,
            "Ord" => Derivable::Ord,
            "ConstParamTy" => Derivable::ConstParamTy,
            _ => return None,
        })
    }

    fn trait_path(self) -> &'static str {
        match self {
            Derivable::Copy => "::core::marker::Copy",
            Derivable::Clone => "::core::clone::Clone",
            Derivable::Debug => "::core::fmt::Debug",
            Derivable::PartialEq => "::core::cmp::PartialEq",
            Derivable::Eq => "::core::cmp::Eq",
            Derivable::Hash => "::core::hash::Hash",
            Derivable::Default => "::core::default::Default",
            Derivable::PartialOrd => "::core::cmp::PartialOrd",
            Derivable::Ord => "::core::cmp::Ord",
            Derivable::ConstParamTy => "::core::marker::ConstParamTy_",
        }
    }

    /// The reference's impl order within one attribute: each `Copy`,
    /// then each `Clone`, then the others in list order.
    fn rank(self) -> u8 {
        match self {
            Derivable::Copy => 0,
            Derivable::Clone => 1,
            _ => 2,
        }
    }

    /// rustc's `needs_copy_as_bound_if_packed`.
    fn needs_copy_if_packed(self) -> bool {
        !matches!(
            self,
            Derivable::Copy | Derivable::Default | Derivable::ConstParamTy
        )
    }

    /// rustc's `supports_unions`.
    fn supports_unions(self) -> bool {
        matches!(self, Derivable::Copy | Derivable::Clone | Derivable::Eq)
    }
}

/// Source text copied from the derived item together with the byte ranges
/// `(local_lo, local_hi, original_span)` that came directly from the item's
/// unit, so built-in derive expansions preserve the item's token editions.
#[derive(Clone, Default)]
struct Snippet {
    text: String,
    spans: Vec<(u32, u32, Span)>,
}

impl Snippet {
    fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    fn push_str(&mut self, s: &str) {
        self.text.push_str(s);
    }

    fn push_snippet(&mut self, other: &Snippet) {
        let base = self.text.len() as u32;
        self.text.push_str(&other.text);
        self.spans.extend(
            other
                .spans
                .iter()
                .map(|&(a, b, span)| (base + a, base + b, span)),
        );
    }

    /// Appends `src[span]` directly without allocating a temporary `Snippet`,
    /// annotating any `$crate` tokens and recording verbatim source ranges.
    fn push_copied(&mut self, src: &str, span: Span) {
        let text = &src[span.range()];
        if !text.contains("$crate") {
            if !text.is_empty() {
                let lo = self.text.len() as u32;
                self.text.push_str(text);
                self.spans.push((lo, self.text.len() as u32, span));
            }
            return;
        }
        self.text.reserve(text.len() + 16);
        let mut from = span.lo as usize;
        let mut lexer = Lexer::at(src, from);
        while let Some(Ok(token)) = lexer.next_token() {
            if token.span.lo >= span.hi {
                break;
            }
            if is_dollar_crate(src, &token) {
                let hi = token.span.hi as usize + CRATE.len();
                let lo_in = self.text.len() as u32;
                self.text.push_str(&src[from..hi]);
                if hi > from {
                    self.spans.push((
                        lo_in,
                        self.text.len() as u32,
                        Span {
                            lo: from as u32,
                            hi: hi as u32,
                        },
                    ));
                }
                use std::fmt::Write;
                let _ = write!(self.text, "/*{}*/", token.span.lo);
                from = hi;
            }
        }
        let lo_in = self.text.len() as u32;
        self.text.push_str(&src[from..span.hi as usize]);
        if (span.hi as usize) > from {
            self.spans.push((
                lo_in,
                self.text.len() as u32,
                Span {
                    lo: from as u32,
                    hi: span.hi,
                },
            ));
        }
    }
}

/// Output buffer for a derived impl, tracking user-copied spans separately
/// from derive-generated text.
struct Out {
    text: String,
    spans: Vec<(u32, u32, Span)>,
    foreign_core: Option<u32>,
}

impl Out {
    fn new(foreign_core: Option<u32>) -> Out {
        Out {
            text: String::new(),
            spans: Vec::new(),
            foreign_core,
        }
    }

    fn lit(&mut self, s: &str) {
        match self.foreign_core {
            Some(c) if s.contains("::core::") => {
                self.text
                    .push_str(&s.replace("::core::", &format!("$crate/*@{c}*/::")));
            }
            _ => self.text.push_str(s),
        }
    }

    fn snippet(&mut self, s: &Snippet) {
        let base = self.text.len() as u32;
        self.text.push_str(&s.text);
        self.spans.extend(
            s.spans
                .iter()
                .map(|&(a, b, span)| (base + a, base + b, span)),
        );
    }

    fn finish(self) -> Snippet {
        Snippet {
            text: self.text,
            spans: self.spans,
        }
    }
}

/// A field the derived methods visit.
struct Field {
    /// Its name as written (empty for a tuple field's).
    name: String,
    /// Its type's source text and original spans.
    ty: Snippet,
    /// rustc's `is_simple_path`: a one-segment path without arguments.
    simple: Option<String>,
    /// rustc's `maybe_scalar` after `peel_refs` (compared first by `==`).
    scalar: bool,
}

/// A variant (or the struct) the derived methods match.
struct Case {
    /// Its path from the item (`NAME` or `NAME::VARIANT`).
    path: String,
    /// Its own name (the struct's or the variant's), unraw.
    name: String,
    shape: Shape,
    fields: Vec<Field>,
    /// The variant carries `#[default]`.
    default: bool,
}

/// The parts of the derived item the impls spell.
struct Target {
    name: String,
    /// Each generic parameter: its text without a default, whether it is a
    /// type parameter (which gains the trait as a bound), and whether it
    /// already carries explicit bounds.
    params: Vec<(Snippet, bool, bool)>,
    args: Vec<String>,
    predicates: Snippet,
    /// Field types that are paths from a type parameter (`T::Item`):
    /// rustc bounds each by the trait too (`find_type_parameters`).
    projections: Vec<Snippet>,
    cases: Vec<Case>,
    /// A union: its `Clone` copies it (rustc's `cs_clone_simple`).
    union: bool,
    enumeration: bool,
    /// A `repr(packed)` struct or union (after `cfg_attr`, libc's
    /// `epoll_event`): its fields are copied out and the derives that
    /// read them bound each type parameter by `Copy` too (rustc's
    /// `needs_copy_as_bound_if_packed`).
    packed: bool,
}

/// What the derives of one item know of each other and of the library.
#[derive(Clone, Copy)]
struct With {
    /// The item derives `Copy`.
    copy: bool,
    /// The item derives `Ord` (`PartialOrd`'s simple form).
    ord: bool,
    /// The library has the `trivial_clone` trait.
    trivial_clone: bool,
    /// Edition 2015 reads `dyn ::core::..` as a path.
    dyn_is_path: bool,
    /// The graph crate declaring the derive macro when `core` is absent.
    foreign_core: Option<u32>,
}

const DISCRS: &str = "let __self_discr = ::core::intrinsics::discriminant_value(self); \
    let __arg1_discr = ::core::intrinsics::discriminant_value(other);";
const DYN_DEBUG: &str = "&dyn ::core::fmt::Debug";
const UNREACHABLE: &str = "unsafe { ::core::intrinsics::unreachable() }";
const SOME_EQUAL: &str = "::core::option::Option::Some(::core::cmp::Ordering::Equal)";
const EQUAL: &str = "::core::cmp::Ordering::Equal";

/// The string literal of a name (without `r#`).
fn unraw(name: &str) -> &str {
    name.strip_prefix("r#").unwrap_or(name)
}

/// Escapes an edition-dependent keyword (`async`, `await`, `dyn`, `try`, `gen`)
/// as a raw identifier when spelled inside a derived impl's library-edition
/// syntax, preserving cross-edition structs, variants and fields.
fn derived_ident(name: &str) -> String {
    if !name.starts_with("r#")
        && crate::lexer::keyword(name.as_bytes())
            .is_some_and(|kw| kw.can_be_raw() && kw.reserved_in(crate::edition::Edition::LIBRARY))
    {
        format!("r#{name}")
    } else {
        name.to_owned()
    }
}

/// Adds `[const]` to each bound component when `konst` is set.
fn bound_text(bound: &str, konst: bool) -> std::borrow::Cow<'_, str> {
    if konst && !bound.is_empty() {
        std::borrow::Cow::Owned(
            bound
                .split(" + ")
                .map(|b| format!("[const] {b}"))
                .collect::<Vec<_>>()
                .join(" + "),
        )
    } else {
        std::borrow::Cow::Borrowed(bound)
    }
}

impl Target {
    /// Writes `#[automatically_derived] impl<..> TRAIT for ITEM<..> where ..`
    /// with the bounds of [`Target::write_params`] and [`Target::write_where`].
    fn write_head(&self, out: &mut Out, trait_path: &str, bound: &str, konst: bool) {
        let constness = if konst { "const " } else { "" };
        out.lit("#[automatically_derived] impl");
        self.write_params(out, bound, konst);
        out.lit(&format!(" {constness}{trait_path} for {}", self.this()));
        self.write_where(out, bound, konst);
    }

    /// Writes the impl's `<..>` generic parameters with `bound` on each
    /// type parameter.
    fn write_params(&self, out: &mut Out, bound: &str, konst: bool) {
        if self.params.is_empty() {
            return;
        }
        let bound = bound_text(bound, konst);
        out.lit("<");
        for (index, (text, ty, has_bounds)) in self.params.iter().enumerate() {
            if index > 0 {
                out.lit(", ");
            }
            out.snippet(text);
            if *ty && !bound.is_empty() {
                out.lit(if *has_bounds { " + " } else { ": " });
                out.lit(&bound);
            }
        }
        out.lit(">");
    }

    /// Writes the impl's `where ..` clause: the item's own predicates plus
    /// each projection field type bounded by `bound`.
    fn write_where(&self, out: &mut Out, bound: &str, konst: bool) {
        let bound = bound_text(bound, konst);
        let has_proj = !bound.is_empty() && !self.projections.is_empty();
        if self.predicates.is_empty() && !has_proj {
            return;
        }
        out.lit(" where ");
        let mut first = true;
        if !self.predicates.is_empty() {
            out.snippet(&self.predicates);
            first = false;
        }
        if has_proj {
            for ty in &self.projections {
                if !first {
                    out.lit(", ");
                }
                first = false;
                out.snippet(ty);
                out.lit(": ");
                out.lit(&bound);
            }
        }
    }

    fn this(&self) -> String {
        match self.args.is_empty() {
            true => self.name.clone(),
            false => format!("{}<{}>", self.name, self.args.join(", ")),
        }
    }

    /// Whether `Clone` derived beside `Copy` (`with_copy`) copies the
    /// value. A type parameter's argument may have a `clone` of its own.
    fn clones_by_copy(&self, with_copy: bool) -> bool {
        self.union || with_copy && !self.params.iter().any(|&(_, ty, _)| ty)
    }

    /// Writes the impl that marks a type whose `clone` copies it, by which
    /// the library clones a slice in one copy.
    fn write_trivial_clone(&self, out: &mut Out, konst: bool) {
        let marker = "::core::clone::TrivialClone";
        let bound = match self.union {
            true => format!("{} + {marker}", Derivable::Copy.trait_path()),
            false => String::new(),
        };
        let constness = if konst { "const " } else { "" };
        out.lit(&format!("#[automatically_derived] {constness}unsafe impl"));
        self.write_params(out, &bound, konst);
        out.lit(&format!(" {marker} for {}", self.this()));
        self.write_where(out, &bound, konst);
        out.lit(" {} ");
    }

    /// The impl (or, for `PartialEq` and a `Clone` that copies, the two
    /// impls) of `which`. `Err` is a message for the attribute.
    fn spell(&self, which: Derivable, konst: bool, with: With) -> Result<Snippet, &'static str> {
        let trait_path = which.trait_path();
        let mut out = Out::new(with.foreign_core);
        let write_head = |out: &mut Out, bound: &str| {
            if self.packed && which.needs_copy_if_packed() && bound == trait_path {
                let bound = format!("{bound} + {}", Derivable::Copy.trait_path());
                self.write_head(out, trait_path, &bound, konst);
            } else {
                self.write_head(out, trait_path, bound, konst);
            }
        };
        if which == Derivable::Clone && with.trivial_clone && self.clones_by_copy(with.copy) {
            self.write_trivial_clone(&mut out, konst);
        }
        match which {
            Derivable::Copy => {
                write_head(&mut out, trait_path);
                out.lit(" {}");
            }
            Derivable::Clone if self.union => {
                let bound = format!("{} + {trait_path}", Derivable::Copy.trait_path());
                write_head(&mut out, &bound);
                out.lit(&format!(
                    " {{ #[inline] fn clone(&self) -> {} {{ let _: ::core::clone::AssertParamIsCopy<Self>; *self }} }}",
                    self.this()
                ));
            }
            // rustc's `cs_clone_simple`: a `Copy` target without type
            // parameters asserts its field types `Clone` and copies.
            Derivable::Clone if self.clones_by_copy(with.copy) => {
                write_head(&mut out, trait_path);
                out.lit(&format!(
                    " {{ #[inline] fn clone(&self) -> {} {{ ",
                    self.this()
                ));
                self.write_assert_fields(&mut out, "::core::clone::AssertParamIsClone");
                out.lit("*self } }");
            }
            Derivable::Clone => {
                let arms: Vec<String> = self.cases.iter().map(Case::clone_arm).collect();
                // (Without variants the value itself has no case; a
                // reference to it would.)
                let value = if arms.is_empty() { "*self" } else { "self" };
                write_head(&mut out, trait_path);
                out.lit(&format!(
                    " {{ #[inline] fn clone(&self) -> {} {{ match {value} {{ {} }} }} }}",
                    self.this(),
                    arms.join(" ")
                ));
            }
            Derivable::Debug => {
                let mut body = self.debug_body();
                if with.dyn_is_path {
                    body = body.replace(DYN_DEBUG, "&dyn (::core::fmt::Debug)");
                }
                write_head(&mut out, trait_path);
                out.lit(&format!(
                    " {{ #[inline] fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {{ {body} }} }}"
                ));
            }
            Derivable::PartialEq => {
                self.write_head(
                    &mut out,
                    "::core::marker::StructuralPartialEq",
                    trait_path,
                    false,
                );
                out.lit(" {} ");
                write_head(&mut out, trait_path);
                out.lit(&format!(
                    " {{ #[inline] fn eq(&self, other: &Self) -> bool {{ {} }} }}",
                    self.eq_body()
                ));
            }
            Derivable::Eq => {
                write_head(&mut out, trait_path);
                out.lit(" { #[inline] #[doc(hidden)] fn assert_fields_are_eq(&self) { ");
                self.write_assert_fields(&mut out, "::core::cmp::AssertParamIsEq");
                out.lit("} }");
            }
            Derivable::Hash => {
                write_head(&mut out, trait_path);
                out.lit(&format!(
                    " {{ #[inline] fn hash<{hasher}: ::core::hash::Hasher>(&self, state: &mut {hasher}) {{ {} }} }}",
                    self.hash_body(),
                    hasher = self.hasher()
                ));
            }
            Derivable::Default => {
                let has_default = self.cases.iter().any(|case| case.default);
                let bound = if self.enumeration && has_default {
                    ""
                } else {
                    trait_path
                };
                let body = self.default_body()?;
                write_head(&mut out, bound);
                out.lit(&format!(
                    " {{ #[inline] fn default() -> Self {{ {body} }} }}"
                ));
            }
            Derivable::PartialOrd => {
                write_head(&mut out, trait_path);
                out.lit(&format!(
                    " {{ #[inline] fn partial_cmp(&self, other: &Self) -> ::core::option::Option<::core::cmp::Ordering> {{ {} }} }}",
                    self.ord_body(true, with.ord)
                ));
            }
            Derivable::Ord => {
                write_head(&mut out, trait_path);
                out.lit(&format!(
                    " {{ #[inline] fn cmp(&self, other: &Self) -> ::core::cmp::Ordering {{ {} }} }}",
                    self.ord_body(false, false)
                ));
            }
            Derivable::ConstParamTy => {
                write_head(&mut out, &format!("::core::cmp::Eq + {trait_path}"));
                out.lit(" {}");
            }
        }
        Ok(out.finish())
    }

    /// The name of `hash`'s own type parameter: one no parameter of the
    /// item has, since a method may not repeat a parameter of its impl.
    fn hasher(&self) -> String {
        let mut name = "__H".to_owned();
        while self
            .args
            .iter()
            .any(|arg| unraw(arg.trim_matches(['{', '}'])) == name)
        {
            name.push('_');
        }
        name
    }

    /// The variants' arms of a `match` over `self` (`pair`: over
    /// `(self, other)`), skipping fieldless ones when `unify`; each
    /// arm's body from its case.
    fn arms(&self, pair: bool, unify: bool, body: impl Fn(&Case) -> String) -> Vec<String> {
        (self.cases.iter())
            .filter(|case| !(unify && case.fields.is_empty()))
            .map(|case| match pair {
                true => format!(
                    "({}, {}) => {},",
                    case.pattern("__self"),
                    case.pattern("__arg1"),
                    body(case)
                ),
                false => format!("{} => {},", case.pattern("__self"), body(case)),
            })
            .collect()
    }

    /// rustc's `show_substructure` (`fmt_debug` full).
    fn debug_body(&self) -> String {
        if !self.enumeration {
            let case = &self.cases[0];
            return case.debug(&case.accesses("&self", self.packed));
        }
        match self.cases.as_slice() {
            [] => "match *self {}".to_owned(),
            [case] if case.fields.is_empty() => case.debug(&[]),
            cases if cases.iter().all(|case| case.fields.is_empty()) => {
                let arms: Vec<String> = cases
                    .iter()
                    .map(|case| format!("{} => \"{}\",", case.pattern("__self"), case.name))
                    .collect();
                format!(
                    "::core::fmt::Formatter::write_str(f, match self {{ {} }})",
                    arms.join(" ")
                )
            }
            _ => format!(
                "match self {{ {} }}",
                self.arms(false, false, |case| case.debug(&case.binds("__self")))
                    .join(" ")
            ),
        }
    }

    /// rustc's `get_substructure_equality_expr` under the `Unify`
    /// fieldless strategy.
    fn eq_body(&self) -> String {
        if !self.enumeration {
            let case = &self.cases[0];
            return case.equality(
                &case.accesses("self", self.packed),
                &case.accesses("other", self.packed),
            );
        }
        let all_fieldless = self.cases.iter().all(|case| case.fields.is_empty());
        match self.cases.as_slice() {
            [] => return "match *self {}".to_owned(),
            [case] if case.fields.is_empty() => return "true".to_owned(),
            _ if all_fieldless => return format!("{DISCRS} __self_discr == __arg1_discr"),
            _ => {}
        }
        let mut arms = self.arms(true, true, |case| {
            case.equality(&case.binds("__self"), &case.binds("__arg1"))
        });
        self.push_default_arm(&mut arms, "true");
        let matched = format!("match (self, other) {{ {} }}", arms.join(" "));
        match self.cases.len() {
            1 => matched,
            _ => format!("{DISCRS} __self_discr == __arg1_discr && {matched}"),
        }
    }

    /// The `Unify` default arm: the first fieldless variant's body, or
    /// (several variants, two operands) an unreachable one.
    fn push_default_arm(&self, arms: &mut Vec<String>, fieldless: &str) {
        if self.cases.iter().any(|case| case.fields.is_empty()) {
            arms.push(format!("_ => {fieldless},"));
        } else if self.cases.len() > 1 {
            arms.push(format!("_ => {UNREACHABLE},"));
        }
    }

    /// One `let _: ASSERT<FieldTy>;` per field type, a simple path type
    /// once (rustc's `assert_ty_bounds` redundancy check).
    fn write_assert_fields(&self, out: &mut Out, assert: &str) {
        let mut seen: Vec<&str> = Vec::new();
        for field in self.cases.iter().flat_map(|case| &case.fields) {
            if let Some(name) = field.simple.as_deref() {
                if seen.contains(&name) {
                    continue;
                }
                seen.push(name);
            }
            out.lit("let _: ");
            out.lit(assert);
            out.lit("<");
            out.snippet(&field.ty);
            out.lit(">; ");
        }
    }

    /// rustc's `hash_substructure`.
    fn hash_body(&self) -> String {
        let hashes = |exprs: &[String]| -> String {
            exprs
                .iter()
                .map(|e| format!("::core::hash::Hash::hash({e}, state);"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        if !self.enumeration {
            return hashes(&self.cases[0].accesses("&self", self.packed));
        }
        let all_fieldless = self.cases.iter().all(|case| case.fields.is_empty());
        let discr = "let __self_discr = ::core::intrinsics::discriminant_value(self); ::core::hash::Hash::hash(&__self_discr, state);";
        match self.cases.as_slice() {
            [] => return "match *self {}".to_owned(),
            [case] if case.fields.is_empty() => return String::new(),
            _ if all_fieldless => return discr.to_owned(),
            _ => {}
        }
        let mut arms = self.arms(false, true, |case| {
            format!("{{ {} }}", hashes(&case.binds("__self")))
        });
        if self.cases.iter().any(|case| case.fields.is_empty()) {
            arms.push("_ => {}".to_owned());
        }
        let matched = format!("match self {{ {} }}", arms.join(" "));
        match self.cases.len() {
            1 => matched,
            _ => format!("{discr} {matched}"),
        }
    }

    /// rustc's `default_struct_substructure` and
    /// `default_enum_substructure`.
    fn default_body(&self) -> Result<String, &'static str> {
        let call = "::core::default::Default::default()";
        if !self.enumeration {
            let case = &self.cases[0];
            let values: Vec<String> = (case.fields.iter())
                .map(|field| match case.shape {
                    Shape::Record => format!("{}: {call}", field.name),
                    _ => call.to_owned(),
                })
                .collect();
            return Ok(match case.shape {
                Shape::Unit => case.path.clone(),
                Shape::Tuple => format!("{}({})", case.path, values.join(", ")),
                Shape::Record => format!("{} {{ {} }}", case.path, values.join(", ")),
            });
        }
        let mut defaults = self.cases.iter().filter(|case| case.default);
        match (defaults.next(), defaults.next()) {
            (Some(case), None) if case.shape == Shape::Unit => Ok(format!(
                "Self::{}",
                case.path.rsplit("::").next().unwrap_or_default()
            )),
            (Some(_), None) => Err(DEFAULT_UNIT),
            (Some(_), Some(_)) => Err(DEFAULTS),
            (None, _) => Err(NO_DEFAULT),
        }
    }

    /// rustc's `cs_partial_cmp` (`partial`) or `cs_cmp`, folded from the
    /// last field; `simple`: `PartialOrd` beside `Ord` on an item
    /// without type parameters is `Some(Ord::cmp(self, other))`.
    fn ord_body(&self, partial: bool, simple: bool) -> String {
        let trivial = match self.cases.as_slice() {
            [] => true,
            [case] => case.shape == Shape::Unit,
            _ => false,
        };
        if partial && simple && !trivial && !self.params.iter().any(|&(_, ty, _)| ty) {
            return "::core::option::Option::Some(::core::cmp::Ord::cmp(self, other))".to_owned();
        }
        let (call, equal) = match partial {
            true => ("::core::cmp::PartialOrd::partial_cmp", SOME_EQUAL),
            false => ("::core::cmp::Ord::cmp", EQUAL),
        };
        let combine = |first: String, rest: String| {
            format!("match {first} {{ {equal} => {rest}, cmp => cmp, }}")
        };
        let fold = |selves: &[String], others: &[String]| -> String {
            let mut pairs = selves
                .iter()
                .zip(others)
                .map(|(a, b)| format!("{call}({a}, {b})"))
                .rev();
            let Some(last) = pairs.next() else {
                return if partial {
                    SOME_EQUAL.to_owned()
                } else {
                    EQUAL.to_owned()
                };
            };
            pairs.fold(last, |rest, first| combine(first, rest))
        };
        if !self.enumeration {
            let case = &self.cases[0];
            return fold(
                &case.accesses("&self", self.packed),
                &case.accesses("&other", self.packed),
            );
        }
        let discr = format!("{call}(&__self_discr, &__arg1_discr)");
        let all_fieldless = self.cases.iter().all(|case| case.fields.is_empty());
        match self.cases.as_slice() {
            [] => return "match *self {}".to_owned(),
            [case] if case.fields.is_empty() => return fold(&[], &[]),
            _ if all_fieldless => return format!("{DISCRS} {discr}"),
            _ => {}
        }
        let mut arms = self.arms(true, true, |case| {
            fold(&case.binds("__self"), &case.binds("__arg1"))
        });
        if self.cases.len() == 1 {
            return format!("match (self, other) {{ {} }}", arms.join(" "));
        }
        // `PartialOrd` with one or two dataful variants (or dataful
        // variants never two fieldless apart) compares discriminants in
        // the default arm (rustc's `discr_then_data`).
        if partial && !self.discr_then_data() {
            arms.push(format!("_ => {discr},"));
            return format!("{DISCRS} match (self, other) {{ {} }}", arms.join(" "));
        }
        self.push_default_arm(&mut arms, &fold(&[], &[]));
        format!(
            "{DISCRS} {}",
            combine(
                discr,
                format!("match (self, other) {{ {} }}", arms.join(" "))
            )
        )
    }

    /// rustc's `discr_then_data` for an enum's `PartialOrd`.
    fn discr_then_data(&self) -> bool {
        let dataful: Vec<bool> = self
            .cases
            .iter()
            .map(|case| !case.fields.is_empty())
            .collect();
        match dataful.iter().filter(|&&b| b).count() {
            0 => true,
            1 | 2 => false,
            _ => (0..dataful.len() - 1).any(|i| {
                dataful[i]
                    && dataful[i + 1..]
                        .iter()
                        .position(|&v| v)
                        .is_some_and(|idx| idx >= 2)
            }),
        }
    }
}

impl Case {
    /// `PATTERN => VALUE,` cloning each field.
    fn clone_arm(&self) -> String {
        let clone = |i: usize| format!("::core::clone::Clone::clone(__self_{i})");
        let path = &self.path;
        match self.shape {
            Shape::Unit => format!("{path} => {path},"),
            Shape::Tuple => {
                let n = self.fields.len();
                let binds: Vec<String> = (0..n).map(|i| format!("__self_{i}")).collect();
                let values: Vec<String> = (0..n).map(clone).collect();
                format!(
                    "{path}({}) => {path}({}),",
                    binds.join(", "),
                    values.join(", ")
                )
            }
            Shape::Record => {
                let binds: Vec<String> = self
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(i, f)| format!("{}: __self_{i}", f.name))
                    .collect();
                let values: Vec<String> = self
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(i, f)| format!("{}: {}", f.name, clone(i)))
                    .collect();
                format!(
                    "{path} {{ {} }} => {path} {{ {} }},",
                    binds.join(", "),
                    values.join(", ")
                )
            }
        }
    }

    /// The case's pattern binding field `i` to `PREFIX_i`.
    fn pattern(&self, prefix: &str) -> String {
        let path = &self.path;
        match self.shape {
            Shape::Unit => path.clone(),
            Shape::Tuple => format!("{path}({})", self.binds(prefix).join(", ")),
            Shape::Record => {
                let fields: Vec<String> = self
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(i, f)| format!("{}: {prefix}_{i}", f.name))
                    .collect();
                format!("{path} {{ {} }}", fields.join(", "))
            }
        }
    }

    fn binds(&self, prefix: &str) -> Vec<String> {
        (0..self.fields.len())
            .map(|i| format!("{prefix}_{i}"))
            .collect()
    }

    /// `BASE.FIELD` for each field (`base` may start with `&`); a
    /// packed struct's is copied out, `&{ self.FIELD }` (rustc's
    /// `create_struct_field_access_fields`: no misaligned reference).
    fn accesses(&self, base: &str, packed: bool) -> Vec<String> {
        let (amp, receiver) = base.strip_prefix('&').map_or(("", base), |r| ("&", r));
        (self.fields.iter().enumerate())
            .map(|(i, f)| {
                let field = match f.name.is_empty() {
                    true => format!("{receiver}.{i}"),
                    false => format!("{receiver}.{}", f.name),
                };
                // An operand without `&` (`PartialEq`'s) is parenthesized,
                // rustc's `wrap_block_expr`.
                match (packed, amp) {
                    (true, "") => format!("({{ {field} }})"),
                    (true, _) => format!("{amp}{{ {field} }}"),
                    (false, _) => format!("{amp}{field}"),
                }
            })
            .collect()
    }

    /// The `Debug` body over the field expressions `exprs` (rustc's
    /// `show_substructure`: the last one borrowed once more; past five
    /// fields, `names`/`values` slices).
    fn debug(&self, exprs: &[String]) -> String {
        let name = &self.name;
        let n = exprs.len();
        let record = self.shape == Shape::Record;
        if n == 0 {
            return format!("::core::fmt::Formatter::write_str(f, \"{name}\")");
        }
        let values: Vec<String> = (exprs.iter().enumerate())
            .map(|(i, e)| {
                if i + 1 < n {
                    e.clone()
                } else {
                    format!("&{e}")
                }
            })
            .collect();
        let names: Vec<String> = self
            .fields
            .iter()
            .map(|f| format!("\"{}\"", unraw(&f.name)))
            .collect();
        let kind = if record { "struct" } else { "tuple" };
        if n <= 5 {
            let args: Vec<String> = match record {
                true => names
                    .iter()
                    .zip(&values)
                    .map(|(n, v)| format!("{n}, {v}"))
                    .collect(),
                false => values,
            };
            return format!(
                "::core::fmt::Formatter::debug_{kind}_field{n}_finish(f, \"{name}\", {})",
                args.join(", ")
            );
        }
        let values = format!("let values: &[{DYN_DEBUG}] = &[{}];", values.join(", "));
        match record {
            true => format!(
                "{{ let names: &'static _ = &[{}]; {values} ::core::fmt::Formatter::debug_struct_fields_finish(f, \"{name}\", names, values) }}",
                names.join(", ")
            ),
            false => format!(
                "{{ {values} ::core::fmt::Formatter::debug_tuple_fields_finish(f, \"{name}\", values) }}"
            ),
        }
    }

    /// rustc's field equality: scalar fields first, each `A == B`
    /// (references peeled), joined by `&&`; `true` without fields.
    fn equality(&self, selves: &[String], others: &[String]) -> String {
        let order = (self.fields.iter().enumerate().filter(|(_, f)| f.scalar))
            .chain(self.fields.iter().enumerate().filter(|(_, f)| !f.scalar));
        let terms: Vec<String> = order
            .map(|(i, _)| format!("{} == {}", selves[i], others[i]))
            .collect();
        match terms.is_empty() {
            true => "true".to_owned(),
            false => terms.join(" && "),
        }
    }
}

/// The node a list entry `node` holds under its attribute wrappers, if
/// configuration keeps it.
pub(super) fn unwrapped(
    ast: &Ast,
    configured: &crate::syntax::config::Configured,
    node: NodeId,
) -> Option<NodeId> {
    let mut node = walk::active(ast, configured, node)?;
    while let Kind::Attributed { owned, .. } = ast.node(node).kind {
        node = walk::active(ast, configured, owned)?;
    }
    Some(node)
}

/// The fields of a struct or variant, each with its type (`params`: the
/// item's type parameter names; a field type path from one is pushed to
/// `projections`, rustc's `find_type_parameters`).
fn fields_of(
    cx: &Cx<'_>,
    fields: crate::syntax::ListId,
    projections: &mut Vec<Snippet>,
) -> Vec<Field> {
    let ast = cx.ast;
    (ast.list(fields).iter())
        .filter_map(|&raw| unwrapped(ast, cx.configured, NodeId::from_index(raw)))
        .filter_map(|node| match ast.node(node).kind {
            Kind::FieldDef(id) => {
                let field = *ast.field(id);
                cx.projections(field.ty, projections);
                let simple = (ast.node(field.ty).kind == Kind::Name).then(|| cx.text(ast.node(field.ty).span));
                let mut peeled = field.ty;
                while let Kind::Type { flavor: TyFlavor::Ref | TyFlavor::RefMut | TyFlavor::PointerConst | TyFlavor::PointerMut, children } = ast.node(peeled).kind {
                    let Some(&last) = ast.list(children).last() else {
                        break;
                    };
                    peeled = NodeId::from_index(last);
                }
                let scalar = match ast.node(peeled).kind {
                    Kind::Name => SCALARS.contains(&&cx.src[ast.node(peeled).span.range()]),
                    Kind::Type { flavor: TyFlavor::Tuple, children } => ast.list(children).is_empty(),
                    _ => false,
                };
                Some(Field {
                    name: field
                        .name
                        .get()
                        .map_or(String::new(), |name| derived_ident(&cx.text(name))),
                    ty: cx.snippet(ast.node(field.ty).span),
                    simple,
                    scalar,
                })
            }
            _ => None,
        })
        .collect()
}

/// rustc's `maybe_scalar` names.
const SCALARS: [&str; 16] = [
    "i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128", "f16", "f32", "f64",
    "f128", "char", "bool",
];

/// The item's source the derived impls read.
struct Cx<'a> {
    ast: &'a Ast,
    configured: &'a crate::syntax::config::Configured,
    src: &'a str,
    /// The item's type parameter names.
    type_params: Vec<String>,
}

impl Cx<'_> {
    fn text(&self, span: Span) -> String {
        copied(self.src, span).into_owned()
    }

    fn snippet(&self, span: Span) -> Snippet {
        copied_snippet(self.src, span)
    }

    /// Pushes each path type under `ty` whose first segment is a type
    /// parameter, other than the parameter itself, once, under the
    /// lifetimes its enclosing binders declare (`x: for<'a> fn(T::S<'a>)`
    /// is bounded `for<'a> T::S<'a>: Clone`).
    fn projections(&self, ty: NodeId, out: &mut Vec<Snippet>) {
        if self.type_params.is_empty() {
            return;
        }
        let ast = self.ast;
        let mut stack: Vec<(NodeId, Rc<[String]>)> = vec![(ty, Rc::new([]))];
        let mut children = Vec::new();
        while let Some((node, mut bound)) = stack.pop() {
            let kind = ast.node(node).kind;
            let binders = match kind {
                Kind::FunctionType(id) => Some(ast.fn_type(id).binders),
                Kind::Bound { binders, .. } => Some(binders),
                _ => None,
            };
            if let Some(binders) = binders.map(|list| ast.list(list)).filter(|l| !l.is_empty()) {
                let own =
                    (binders.iter()).map(|&raw| self.text(ast.node(NodeId::from_index(raw)).span));
                bound = bound.iter().cloned().chain(own).collect();
            }
            if let Kind::Path {
                absolute: false,
                segments,
            } = kind
                && let Some(&first) = ast.list(segments).first()
                && ast.list(segments).len() > 1
                && ast.node(NodeId::from_index(first)).kind == Kind::Name
                && self
                    .type_params
                    .iter()
                    .any(|p| *p == self.src[ast.node(NodeId::from_index(first)).span.range()])
            {
                let mut snippet = Snippet::default();
                if !bound.is_empty() {
                    snippet.push_str(&format!("for<{}> ", bound.join(", ")));
                }
                snippet.push_snippet(&self.snippet(ast.node(node).span));
                if !out.iter().any(|existing| existing.text == snippet.text) {
                    out.push(snippet);
                }
            }
            children.clear();
            walk::children(ast, node, &mut children);
            stack.extend(children.iter().rev().map(|&child| (child, bound.clone())));
        }
    }
}

/// The graph crate declaring derive macro `mac`, when no crate is named
/// `core` for its impls' paths to start at.
fn foreign_core(k: &crate::names::Crate, state: &super::State, mac: u32) -> Option<u32> {
    // Every other crate has a `core` of its own.
    if !k.no_core {
        return None;
    }
    let MacroKind::Rules { def, .. } = state.macros[mac as usize].kind else {
        return None;
    };
    let (c, _) = k.imported.macro_origin(def)?;
    k.imported.extern_crate("core").is_none().then_some(c)
}

const CRATE: &str = "crate";

/// Whether `token` of `src` starts a transcribed `$crate`.
fn is_dollar_crate(src: &str, token: &Token) -> bool {
    token.kind == TokenKind::Punct(Punct::Dollar)
        && src[token.span.hi as usize..].starts_with(CRATE)
        && Lexer::at(src, token.span.hi as usize)
            .next_token()
            .is_some_and(|next| next.is_ok_and(|t| t.span.hi - t.span.lo == CRATE.len() as u32))
}

/// The text `span` of the item, for a derived impl. A `$crate` in it names
/// the crate of the macro that wrote it, so a comment after the copy says
/// where the original is (`$crate/*LO*/`), which [`Session::append_derived`]
/// records ([`super::State::dollar_sites`]). Borrows untouched slices.
fn copied<'a>(src: &'a str, span: Span) -> std::borrow::Cow<'a, str> {
    let text = &src[span.range()];
    if !text.contains("$crate") {
        return std::borrow::Cow::Borrowed(text);
    }
    std::borrow::Cow::Owned(copied_snippet(src, span).text)
}

/// [`copied`], keeping the byte ranges of each verbatim source slice so
/// built-in derives preserve the original token editions of copied types
/// and bounds.
fn copied_snippet(src: &str, span: Span) -> Snippet {
    let mut s = Snippet::default();
    s.push_copied(src, span);
    s
}

/// The crate noted after a `$crate`, whose spelling `rest` follows:
/// [`copied`]'s offset, or the graph crate `@C` of the derive macro.
fn read_site(rest: &str) -> Option<Dollar> {
    let (site, _) = rest.strip_prefix("/*")?.split_once("*/")?;
    match site.strip_prefix('@') {
        Some(c) => c.parse().ok().map(Dollar::Crate),
        None => site.parse().ok().map(Dollar::Copied),
    }
}

/// Whether list entry `raw` carries a `#[default]` attribute, which a
/// `cfg_attr` may select.
fn marked_default(ast: &Ast, src: &str, (state, file): (&State, u32), raw: u32) -> bool {
    let entry = NodeId::from_index(raw);
    super::attrs::mentions(ast, src, entry, "default")
        && (state.effective_attrs(ast, src, file, entry))
            .is_ok_and(|attrs| walk::has_word_attr(ast, src, &attrs, "default"))
}

/// The syntax an attribute's own expansion reports at: its start.
pub(super) fn at_attribute(w: &AttrWork) -> Span {
    Span {
        lo: w.attr.span.lo,
        hi: w.attr.span.lo + 1,
    }
}

/// What the derived impls need of item `node`, or `None` for an item
/// that is neither a struct, an enum nor a union.
fn target(
    ast: &Ast,
    configured: &crate::syntax::config::Configured,
    src: &str,
    unit: (&State, u32),
    node: NodeId,
) -> Option<Target> {
    let Kind::Item(id) = ast.node(node).kind else {
        return None;
    };
    let item = *ast.item(id);
    let name = derived_ident(&src[item.name.get()?.range()]);
    let text = |span: Span| copied(src, span);
    let span_of = |list: crate::syntax::ListId| {
        let nodes = ast.list(list);
        let (&first, &last) = (nodes.first()?, nodes.last()?);
        Some(Span {
            lo: ast.node(NodeId::from_index(first)).span.lo,
            hi: ast.node(NodeId::from_index(last)).span.hi,
        })
    };
    let mut params = Vec::new();
    let mut args = Vec::new();
    let mut type_params = Vec::new();
    for &raw in ast.list(item.generics) {
        let Some(param) = unwrapped(ast, configured, NodeId::from_index(raw)) else {
            continue;
        };
        let Kind::Generic(g) = ast.node(param).kind else {
            continue;
        };
        let g = *ast.generic(g);
        let name = text(g.name);
        let bounds = span_of(g.bounds);
        let (spelled, ty, has_bounds) = match (g.kind, g.ty) {
            (crate::syntax::GenericKind::Const, Some(ty)) => {
                let mut s = Snippet::default();
                s.push_str("const ");
                s.push_str(&name);
                s.push_str(": ");
                s.push_copied(src, ast.node(ty).span);
                (s, false, false)
            }
            (crate::syntax::GenericKind::Type, _) => {
                let mut s = Snippet::default();
                s.push_str(&name);
                if let Some(bounds) = bounds {
                    s.push_str(": ");
                    s.push_copied(src, bounds);
                }
                (s, true, bounds.is_some())
            }
            _ => {
                let mut s = Snippet::default();
                s.push_str(&name);
                if let Some(bounds) = bounds {
                    s.push_str(": ");
                    s.push_copied(src, bounds);
                }
                (s, false, bounds.is_some())
            }
        };
        if ty {
            type_params.push(name.clone().into_owned());
        }
        params.push((spelled, ty, has_bounds));
        // (A constant's name alone would be a type's of that name.)
        args.push(match g.kind {
            crate::syntax::GenericKind::Const => format!("{{{name}}}"),
            _ => name.into_owned(),
        });
    }
    let cx = Cx {
        ast,
        configured,
        src,
        type_params,
    };
    let mut projections = Vec::new();
    let predicates =
        span_of(item.where_clause).map_or_else(Snippet::default, |span| copied_snippet(src, span));
    let unraw_name = unraw(&name).to_owned();
    let cases = match item.kind {
        ItemKind::Struct { shape, fields } => vec![Case {
            path: name.clone(),
            name: unraw_name,
            shape,
            fields: fields_of(&cx, fields, &mut projections),
            default: false,
        }],
        ItemKind::Union { fields } => vec![Case {
            path: name.clone(),
            name: unraw_name,
            shape: Shape::Record,
            fields: fields_of(&cx, fields, &mut projections),
            default: false,
        }],
        ItemKind::Enum { variants } => (ast.list(variants).iter())
            .filter_map(|&raw| Some((raw, unwrapped(ast, configured, NodeId::from_index(raw))?)))
            .filter_map(|(raw, node)| match ast.node(node).kind {
                Kind::Variant(v) => {
                    let v = *ast.variant(v);
                    let variant = derived_ident(&text(v.name));
                    Some(Case {
                        path: format!("{name}::{variant}"),
                        name: unraw(&variant).to_owned(),
                        shape: v.shape,
                        fields: fields_of(&cx, v.fields, &mut projections),
                        default: marked_default(ast, src, unit, raw),
                    })
                }
                _ => None,
            })
            .collect(),
        _ => return None,
    };
    let union = matches!(item.kind, ItemKind::Union { .. });
    let enumeration = matches!(item.kind, ItemKind::Enum { .. });
    Some(Target {
        name,
        params,
        args,
        predicates,
        projections,
        cases,
        union,
        enumeration,
        packed: false,
    })
}

impl Session<'_> {
    /// Applies `#[derive(..)]`, bound to source-declared `derive` macro
    /// `mac`, to the entry candidate `w` removed.
    pub(super) fn apply_derive(&mut self, w: &AttrWork, mac: u32) -> Result<(), ExpandError> {
        let file = w.ctx.file;
        let at = w.attr.span.lo;
        let error =
            |s: &Self, message: &'static str| s.name_error(NameError::new(file, at, message));
        let source = &self.c.krate.files[file as usize];
        let item = unwrapped_entry(&source.ast, w.outer);
        let unit = (self.c.pa8.as_deref().expect("expansion state"), file);
        let target = target(&source.ast, &source.configured, &source.text, unit, item);
        let paths = self.derive_paths(w).ok_or_else(|| error(self, PATH_LIST))?;
        // Each derive with its macro and its path.
        let mut derives: Vec<(Derivable, u32, Span)> = Vec::with_capacity(paths.len());
        // Procedural derive entries, each with its path.
        let mut entries: Vec<(u32, Span)> = Vec::new();
        for (absolute, segments) in paths {
            let found = self
                .derive_macro(w, absolute, &segments)
                .filter(|&(_, access)| self.c.krate.accessible(access, w.ctx.module));
            let path = Span {
                lo: segments[0].lo,
                hi: segments[segments.len() - 1].hi,
            };
            match found.map(|(m, _)| (m, self.state().declared.get(&m).map(|d| d.0))) {
                Some((m, Some(Declared::Derivable(d)))) => {
                    let refused = match &target {
                        None => Some(DERIVE_TARGET),
                        Some(t) if t.union && !d.supports_unions() => Some(UNION),
                        Some(_) => None,
                    };
                    if let Some(message) = refused {
                        return Err(self.name_error(NameError::new(file, path.lo, message)));
                    }
                    derives.push((d, m, path));
                }
                Some((m, None)) if self.is_derive_entry(m) => entries.push((m, path)),
                _ => return Err(self.name_error(NameError::new(file, path.lo, NOT_A_DERIVE))),
            }
        }
        let mut target = target.ok_or_else(|| error(self, TARGET))?;
        let source = &self.c.krate.files[file as usize];
        let (ast, src) = (&source.ast, source.text.as_str());
        if !target.enumeration {
            let state = self.c.pa8.as_deref().expect("expansion state");
            let attrs = state
                .effective_attrs(ast, src, file, w.outer)
                .map_err(|error| {
                    self.name_error(NameError::new(file, error.offset, error.message))
                })?;
            target.packed = walk::lists_word(ast, src, &attrs, "repr", "packed");
        }
        // The reference's order: each `Copy`, each `Clone`, then the
        // rest in list order ([`Derivable::rank`]; the sort is stable).
        derives.sort_by_key(|&(d, ..)| d.rank());
        let derive_id = self.record_derive(w, mac, NONE);
        let konst = matches!(
            self.state().declared.get(&mac),
            Some(&(Declared::DeriveConst, _))
        );
        // rustc's containers deriving `Copy` or `Ord`: this attribute or an
        // earlier one on the item (`has_derive_copy` of the parent
        // expansion: core's `#[derive(Copy, ..)] #[derive_const(Clone)]
        // struct TypeId` clones simply). The item is the type its scope
        // names so; its node and offset change as each attribute applies.
        let own = u8::from(derives.iter().any(|&(d, ..)| d == Derivable::Copy))
            | u8::from(derives.iter().any(|&(d, ..)| d == Derivable::Ord)) << 1;
        let key = (w.ctx.scope, target.name.clone());
        let with = own | self.state().derived_with.get(&key).copied().unwrap_or(0);
        if with != 0 {
            self.state().derived_with.insert(key, with);
        }
        let dyn_is_path = self.c.krate.edition_of(file) == crate::edition::Edition::E2015;
        let beside = With {
            copy: with & 1 != 0,
            ord: with & 2 != 0,
            trivial_clone: derives.iter().any(|&(d, ..)| d == Derivable::Clone)
                && self.c.krate.lang_struct("trivial_clone").is_some(),
            dyn_is_path,
            foreign_core: None,
        };
        let mut impls: Vec<(Snippet, u32, Span)> = Vec::with_capacity(derives.len());
        for &(d, m, path) in &derives {
            let core = foreign_core(
                &self.c.krate,
                self.c.pa8.as_deref().expect("expansion state"),
                m,
            );
            let spelled = target
                .spell(
                    d,
                    konst,
                    With {
                        foreign_core: core,
                        ..beside
                    },
                )
                .map_err(|message| self.name_error(NameError::new(file, path.lo, message)))?;
            // The derive expands where its path is written: the macro that
            // wrote the path is its parent, not the attribute's.
            let id = self.record_derive(w, m, NONE);
            let context = syntax_context(&self.state().files, file, path.lo);
            let record = &mut self.state().invocations[id as usize];
            record.parent = context;
            record.original = path;
            impls.push((spelled, id, path));
        }
        let copy = self.append_derived_spelled(w, item, (&impls, false));
        let default = derives.iter().any(|&(d, ..)| d == Derivable::Default);
        self.scope_helpers(w, (&entries, default), copy);
        self.run_procedural_derives(w, derive_id, &entries)?;
        let p = Pending {
            ctx: w.ctx,
            node: w.outer,
            pos: InvPos::Items(ItemContext::Module),
            textual: w.textual,
            text_node: w.text_node,
            parent: w.parent,
            depth: w.depth,
            waiter: NONE,
            found: Default::default(),
        };
        self.c.krate.files[file as usize]
            .configured
            .keep_slot(w.outer.index());
        self.install(&p, derive_id, Grammar::Items(ItemContext::Module))
    }

    /// Applies course crate derive `w`, whose list names a procedural
    /// derive entry. A course crate has no library derive expansion, so
    /// the item keeps the attribute for the type checker, which refuses
    /// any name but `Copy`, `Clone`, `PartialEq` and `Eq`; the entries
    /// run as over the std graph, so the crate expansion view shows their
    /// output. As in rustc, every name but a library derive's must
    /// resolve.
    pub(super) fn apply_course_derive(&mut self, w: &AttrWork) -> Result<(), ExpandError> {
        let file = w.ctx.file;
        let at = w.attr.span.lo;
        let error =
            |s: &Self, message: &'static str| s.name_error(NameError::new(file, at, message));
        // The target first, as rustc's `report_bad_target`.
        let source = &self.c.krate.files[file as usize];
        let item = unwrapped_entry(&source.ast, w.outer);
        let adt = match source.ast.node(item).kind {
            Kind::Item(id) => matches!(
                source.ast.item(id).kind,
                ItemKind::Struct { .. } | ItemKind::Enum { .. } | ItemKind::Union { .. }
            ),
            _ => false,
        };
        if !adt {
            return Err(error(self, TARGET));
        }
        let paths = self.derive_paths(w).ok_or_else(|| error(self, PATH_LIST))?;
        let mut entries: Vec<(u32, Span)> = Vec::new();
        for (absolute, segments) in paths {
            let found = self
                .derive_macro(w, absolute, &segments)
                .filter(|&(_, access)| self.c.krate.accessible(access, w.ctx.module));
            let path = Span {
                lo: segments[0].lo,
                hi: segments[segments.len() - 1].hi,
            };
            match found {
                Some((m, _)) if self.is_derive_entry(m) => entries.push((m, path)),
                _ if !absolute && segments.len() == 1 => {
                    let name = &self.c.krate.files[file as usize].text[path.range()];
                    if !LIBRARY_DERIVES.contains(&name) {
                        return Err(error(self, UNRESOLVED));
                    }
                }
                _ => return Err(error(self, UNRESOLVED)),
            }
        }
        let Some(&(first, _)) = entries.first() else {
            return Err(error(self, TARGET));
        };
        let entry_lo = self.c.krate.files[file as usize].ast.node(w.outer).span.lo;
        // The derive record stands for the attribute (rustc's `derive`).
        let derive_id = self.record_derive(w, first, NONE);
        let copy = self.append_derived(w, item, (&[], true));
        let kept = copy.0 + (at - entry_lo);
        self.state().course_derived.push((file, kept));
        self.scope_helpers(w, (&entries, false), copy);
        self.run_procedural_derives(w, derive_id, &entries)?;
        let p = Pending {
            ctx: w.ctx,
            node: w.outer,
            pos: InvPos::Items(ItemContext::Module),
            textual: w.textual,
            text_node: w.text_node,
            parent: w.parent,
            depth: w.depth,
            waiter: NONE,
            found: Default::default(),
        };
        self.c.krate.files[file as usize]
            .configured
            .keep_slot(w.outer.index());
        self.install(&p, derive_id, Grammar::Items(ItemContext::Module))
    }

    /// The macro and access derive path `segments` (`absolute`: rooted)
    /// names in the derive sub-namespace at derive `w`.
    fn derive_macro(
        &mut self,
        w: &AttrWork,
        absolute: bool,
        segments: &[Span],
    ) -> Option<(u32, u32)> {
        let file = w.ctx.file;
        let mut blocked = false;
        self.want = Want::Derive;
        let found = match segments {
            _ if absolute => {
                let segments: Vec<(Span, bool)> = segments.iter().map(|&s| (s, false)).collect();
                let at = (w.ctx.module, w.ctx.scope);
                self.rooted_path_macro(file, at, true, &segments, &mut blocked)
            }
            [single] => {
                let name = self.intern_span(file, *single);
                // A `no_core` crate's source prelude names its derives,
                // `#[macro_use]` a procedural crate's.
                self.lexical_macro(w.ctx.scope, name, &mut blocked)
                    .or_else(|| {
                        let mac = self.prelude_macro(name, w.ctx.module, (file, single.lo))?;
                        Some((mac, crate::names::PUBLIC))
                    })
            }
            _ => {
                let segments: Vec<(Span, bool)> = segments.iter().map(|&s| (s, false)).collect();
                self.module_path_macro(file, w.ctx.module, w.ctx.scope, &segments, &mut blocked)
            }
        };
        self.want = Want::Bang;
        found
    }

    /// Whether candidate `w` is a course crate's derive, which only a
    /// list naming a procedural derive entry makes a candidate.
    pub(super) fn is_course_derive(&mut self, w: &AttrWork) -> bool {
        let AttrKind::Normal(item) = w.attr.kind else {
            return false;
        };
        let source = &self.c.krate.files[w.ctx.file as usize];
        let derive = item
            .path
            .is_word(source.ast.attr_forest(), &source.text, "derive");
        derive && !self.state().config.no_prelude
    }

    /// Whether `mac` is a procedural macro crate's derive entry.
    fn is_derive_entry(&mut self, mac: u32) -> bool {
        matches!(
            self.state().macros[mac as usize].kind,
            MacroKind::Procedural {
                kind: EntryKind::Derive,
                ..
            }
        )
    }

    /// Puts the helper attributes of derive entries `entries`, `default`
    /// with a library `Default` derive, and those already in scope at
    /// derive `w`, in scope over the item's copy at `copy` (inert inside
    /// the item, unresolved elsewhere).
    fn scope_helpers(
        &mut self,
        w: &AttrWork,
        (entries, default): (&[(u32, Span)], bool),
        copy: (u32, u32),
    ) {
        let mut names: Vec<Box<str>> = Vec::new();
        if default {
            names.push("default".into());
        }
        for &(mac, _) in entries {
            let MacroKind::Procedural { krate, entry, .. } = self.state().macros[mac as usize].kind
            else {
                continue;
            };
            let interface = &self.procedural.crates[krate as usize].interface;
            names.extend(
                interface.entries[entry as usize]
                    .helpers
                    .iter()
                    .map(|h| h.as_str().into()),
            );
        }
        let state = self.state();
        if let Some(scope) = state.helpers_at(w.ctx.file, w.attr.span.lo) {
            names.extend(scope.names.iter().cloned());
        }
        state.push_helpers(w.ctx.file, copy, names);
    }

    /// The paths a `derive` attribute lists, each as its segments, or
    /// `None` unless it is a parenthesized list of paths.
    /// The comma-separated paths of a `derive` attribute, each with
    /// whether it is `::`-rooted.
    fn derive_paths(&self, w: &AttrWork) -> Option<Vec<(bool, Vec<Span>)>> {
        let AttrKind::Normal(item) = w.attr.kind else {
            return None;
        };
        let AttrInput::Group(group) = item.input else {
            return None;
        };
        let source = &self.c.krate.files[w.ctx.file as usize];
        let forest = source.ast.attr_forest();
        let range = forest.children(group);
        let mut paths = vec![(false, Vec::new())];
        let mut id = range.start;
        while id < range.end {
            let node = forest.node(id);
            let path = paths.last_mut()?;
            match node.kind {
                NodeKind::Token(TokenKind::Punct(crate::lexer::Punct::Comma)) => {
                    paths.push((false, Vec::new()))
                }
                NodeKind::Token(TokenKind::Punct(crate::lexer::Punct::PathSep)) => {
                    path.0 |= path.1.is_empty()
                }
                NodeKind::Token(_) if ident_name(&source.text, node).is_some() => {
                    path.1.push(node.span)
                }
                _ => return None,
            }
            id = node.after;
        }
        if paths
            .last()
            .is_some_and(|path| !path.0 && path.1.is_empty())
        {
            paths.pop();
        }
        (!paths.iter().any(|path| path.1.is_empty())).then_some(paths)
    }

    /// Records an expansion of `mac` at derive `w`'s attribute, inside
    /// expansion `inside` (or the attribute's own context): its ID.
    pub(super) fn record_derive(&mut self, w: &AttrWork, mac: u32, inside: u32) -> u32 {
        let state = self.state();
        state.invocations.push(InvRec {
            parent: if inside == NONE { w.parent } else { inside + 1 },
            mac,
            file: w.ctx.file,
            slot: w.outer.index(),
            original: w.attr.span,
            generated: Span { lo: 0, hi: 0 },
            rule: NONE,
            parser_calls: 0,
            lint: w.ctx.lint,
        });
        state.invocations.len() as u32 - 1
    }

    /// Appends the derived `impls` (each with its expansion and the
    /// syntax it reports at), then item `item`'s text without the
    /// attribute, at its own offsets, and lexes them for installation:
    /// the image range of the item's copy.
    pub(super) fn append_derived(
        &mut self,
        w: &AttrWork,
        item: NodeId,
        (impls, keep): (&[(String, u32, Span)], bool),
    ) -> (u32, u32) {
        let spelled: Vec<(Snippet, u32, Span)> = impls
            .iter()
            .map(|&(ref text, id, site)| {
                (
                    Snippet {
                        text: text.clone(),
                        spans: Vec::new(),
                    },
                    id,
                    site,
                )
            })
            .collect();
        self.append_derived_spelled(w, item, (&spelled, keep))
    }

    /// [`Session::append_derived`] over spelled impls that record which
    /// byte ranges were copied from the item's unit, preserving each copied
    /// token's edition in [`super::FileInfo::made`].
    fn append_derived_spelled(
        &mut self,
        w: &AttrWork,
        item: NodeId,
        (impls, keep): (&[(Snippet, u32, Span)], bool),
    ) -> (u32, u32) {
        let file = w.ctx.file;
        let mut scratch = std::mem::take(&mut self.image);
        let (k, state) = self.parts();
        let mut made: Vec<(u32, u32, crate::edition::Edition)> = Vec::new();
        let mut copied_ranges: Vec<(u32, u32, u32)> = Vec::new();
        // Precompute copied edition runs from existing `made`/`origins` tables
        // (without re-lexing) before appending mutates `text` and `origins`.
        let mut impl_lo = k.files[file as usize].text.len() as u32;
        for (spelling, _, _) in impls {
            impl_lo += 1; // '\n'
            for &(rel_lo, _rel_hi, orig_span) in &spelling.spans {
                let abs_lo = impl_lo + rel_lo;
                if orig_span.lo < orig_span.hi {
                    copied_ranges.push((abs_lo, orig_span.lo, orig_span.hi));
                    state.edition_runs(k, file, orig_span.lo..orig_span.hi, abs_lo, &mut made);
                }
            }
            impl_lo += spelling.text.len() as u32;
        }
        let info = &mut state.files[file as usize];
        for (lo, hi, ed) in made {
            info.note_made_range(lo, hi, ed);
        }
        let source = &mut k.files[file as usize];
        let entry = source.ast.node(w.outer).span;
        let item_hi = source.ast.node(item).span.hi.max(entry.hi);
        // A kept attribute stays in the copy (a course crate's derive).
        let attr = match keep {
            true => Span {
                lo: entry.lo,
                hi: entry.lo,
            },
            false => derive_cut(&source.ast, w),
        };
        let origins = &mut state.files[file as usize].origins;
        let text = &mut source.text;
        let start = text.len() as u32 + 1;
        for (spelling, id, site) in impls {
            text.push('\n');
            let lo = text.len() as u32;
            text.push_str(&spelling.text);
            let hi = text.len() as u32;
            origins.push(OriginRec {
                lo,
                hi,
                file,
                src_lo: site.lo,
                src_hi: site.hi,
                context: id + 1,
            });
        }
        let mut range = (text.len() as u32 + 1, text.len() as u32 + 1);
        for (from, to) in [(entry.lo, attr.lo), (attr.hi, item_hi)] {
            if from >= to {
                continue;
            }
            text.push('\n');
            let lo = text.len() as u32;
            range.0 = range.0.min(lo);
            scratch.clear();
            scratch.push_str(&text[from as usize..to as usize]);
            text.push_str(&scratch);
            let hi = text.len() as u32;
            range.1 = hi;
            origins.push(OriginRec {
                lo,
                hi,
                file,
                src_lo: from,
                src_hi: to,
                context: INHERIT,
            });
            copied_ranges.push((lo, from, to));
        }
        self.image = scratch;
        let opaque_spans = self.copy_derived_opaques(file, &copied_ranges);
        self.toks.clear();
        let text = &self.c.krate.files[file as usize].text;
        let dollars = lex_derived(text, start, range.0, &opaque_spans, &mut self.toks);
        let (k, state) = (
            &self.c.krate,
            self.c.pa8.as_deref().expect("expansion state"),
        );
        for tok in &mut self.toks {
            if let Some(kw) = tok.kw
                && !kw.reserved_in(crate::edition::Edition::E2015)
                && !kw.reserved_in(state.edition_at(k, file, tok.span.lo))
            {
                tok.kw = None;
            }
        }
        for (lo, site) in dollars {
            self.state().dollar_sites.insert((file, lo), site);
        }
        range
    }

    /// Copies and remaps opaque fragment references from `copied_ranges`
    /// (`(dest_lo, orig_lo, orig_hi)`, already in destination order) into
    /// `self.opaque_refs` and `state.files[file].opaques`, returning `(lo, hi)`
    /// byte spans in destination order without re-sorting.
    fn copy_derived_opaques(
        &mut self,
        file: u32,
        copied_ranges: &[(u32, u32, u32)],
    ) -> Vec<(u32, u32)> {
        self.opaque_refs.clear();
        let mut refs = std::mem::take(&mut self.opaque_refs);
        let state = self.state();
        let info = &mut state.files[file as usize];
        if info.opaques.is_empty() || copied_ranges.is_empty() {
            self.opaque_refs = refs;
            return Vec::new();
        }
        let captures = &state.engine.macros.captures;
        let capture_len = |id: u32| match captures[id as usize].spelling {
            crate::macros::Spelling::Source(a, b) | crate::macros::Spelling::Image(a, b) => b - a,
        };
        let mut spans: Vec<(u32, u32)> = Vec::new();
        for &(dest_lo, orig_lo, orig_hi) in copied_ranges {
            let from = info.opaques.partition_point(|r| r.lo < orig_lo);
            let to = info.opaques.partition_point(|r| r.lo < orig_hi).max(from);
            for r in &info.opaques[from..to] {
                let len = capture_len(r.capture);
                if r.lo + len <= orig_hi {
                    let lo = r.lo - orig_lo + dest_lo;
                    debug_assert!(
                        refs.last().is_none_or(|prev| prev.lo <= lo),
                        "remapped opaque refs must be emitted in destination order"
                    );
                    refs.push(OpaqueRef { lo, ..*r });
                    spans.push((lo, lo + len));
                }
            }
        }
        if !refs.is_empty() {
            info.opaques.extend_from_slice(&refs);
        }
        self.opaque_refs = refs;
        spans
    }
}

/// Lexes appended derived text from `start`, emitting `TokenKind::Opaque` for
/// remapped opaque fragments in `opaque_spans` (sorted by `lo`) and recording
/// `$crate` sites before `copy_start`.
fn lex_derived(
    text: &str,
    start: u32,
    copy_start: u32,
    opaque_spans: &[(u32, u32)],
    toks: &mut Vec<Tok>,
) -> Vec<(u32, Dollar)> {
    let mut dollars = Vec::new();
    let mut ref_idx = 0usize;
    let mut lexer = Lexer::at(text, start as usize);
    while let Some(Ok(mut token)) = lexer.next_token() {
        if matches!(
            token.kind,
            TokenKind::Whitespace | TokenKind::LineComment | TokenKind::BlockComment
        ) {
            continue;
        }
        let mut consumed_by_opaque = false;
        while let Some(&(op_lo, op_hi)) = opaque_spans.get(ref_idx) {
            if op_lo > token.span.lo {
                break;
            }
            toks.push(Tok {
                span: Span {
                    lo: op_lo,
                    hi: op_hi,
                },
                kind: Some(TokenKind::Opaque),
                kw: None,
            });
            ref_idx += 1;
            if op_lo < op_hi {
                while opaque_spans.get(ref_idx).is_some_and(|&(lo, _)| lo < op_hi) {
                    ref_idx += 1;
                }
                if op_hi > token.span.lo {
                    lexer = Lexer::at(text, op_hi as usize);
                    consumed_by_opaque = true;
                    break;
                }
            }
        }
        if consumed_by_opaque {
            continue;
        }
        if is_dollar_crate(text, &token) {
            // One `$crate` token, as its macro transcribed it.
            lexer.next_token();
            token.kind = TokenKind::Ident;
            token.span.hi += CRATE.len() as u32;
            if token.span.lo < copy_start
                && let Some(site) = read_site(&text[token.span.hi as usize..])
            {
                dollars.push((token.span.lo, site));
            }
        }
        toks.push(classify(text, token.span, token.kind));
    }
    while let Some(&(op_lo, op_hi)) = opaque_spans.get(ref_idx) {
        if op_lo == op_hi {
            toks.push(Tok {
                span: Span {
                    lo: op_lo,
                    hi: op_hi,
                },
                kind: Some(TokenKind::Opaque),
                kw: None,
            });
        }
        ref_idx += 1;
    }
    dollars
}

/// Derive helper attributes in scope: `names` are inert inside the text
/// `lo..hi` of a unit, the item copy of a derive registering them or the
/// output of an attribute macro applied inside one (rustc's
/// `Scope::DeriveHelpers` through attribute expansions).
#[derive(Clone, Debug)]
pub(crate) struct HelperScope {
    pub lo: u32,
    pub hi: u32,
    pub names: Vec<Box<str>>,
}

impl super::State {
    /// The derive helper scope over offset `at` of unit `file`, if any.
    /// A unit's scopes cover text appended in turn, so they are disjoint
    /// and sorted.
    pub(crate) fn helpers_at(&self, file: u32, at: u32) -> Option<&HelperScope> {
        let scopes = self.helper_scopes.get(&file)?;
        let next = scopes.partition_point(|scope| scope.lo <= at);
        let scope = &scopes[next.checked_sub(1)?];
        (at < scope.hi).then_some(scope)
    }

    /// Puts helper attributes `names` in scope over text `lo..hi` of unit
    /// `file`, appended after every earlier scope's.
    pub(crate) fn push_helpers(
        &mut self,
        file: u32,
        (lo, hi): (u32, u32),
        mut names: Vec<Box<str>>,
    ) {
        if names.is_empty() || lo >= hi {
            return;
        }
        names.sort_unstable();
        names.dedup();
        let scopes = self.helper_scopes.entry(file).or_default();
        debug_assert!(scopes.last().is_none_or(|last| last.hi <= lo));
        scopes.push(HelperScope { lo, hi, names });
    }
}

/// The item an attributed list entry wraps. The text the item copy of
/// attribute `w` leaves out: the attribute, or only its entry and a
/// comma when the `cfg_attr` that selects it selects others (rustc
/// keeps those on the item).
fn derive_cut(ast: &Ast, w: &AttrWork) -> Span {
    let whole = w.attr.span;
    let AttrKind::Normal(item) = w.attr.kind else {
        return whole;
    };
    let mut node = w.outer;
    let mut capture = None;
    while let Kind::Attributed { first, end, owned } = ast.node(node).kind {
        let captures = &ast.attr_captures()[first as usize..end as usize];
        capture = capture.or_else(|| captures.iter().find(|c| c.span == whole).copied());
        node = owned;
    }
    let forest = ast.attr_forest();
    // `#`, the brackets, then the `cfg_attr` arguments holding the path.
    let Some(bracket) = capture.map(|c| c.first + 1) else {
        return whole;
    };
    let args = forest.node(forest.children(bracket).start).after;
    let hi = match item.input {
        AttrInput::Group(group) => forest.node(group).span.hi,
        _ => forest.node(item.path.hi - 1).span.hi,
    };
    cfg_attr_cut(forest, args, (item.path.lo, hi)).unwrap_or(whole)
}

/// In the `cfg_attr` arguments `args`, the text to leave out for the
/// selected attribute whose path starts at node `path` and whose text
/// ends at `hi`; `None` when it is the only one selected, so the whole
/// `cfg_attr` goes.
fn cfg_attr_cut(forest: &crate::tree::Forest, args: u32, (path, hi): (u32, u32)) -> Option<Span> {
    let list = forest.children(args);
    if forest.node(args).group().is_none() || !list.contains(&path) {
        return None;
    }
    let mut attrs = Vec::new();
    let mut start = forest.find_sibling(list.start, list.end, Punct::Comma) + 1;
    while start < list.end {
        let end = forest.find_sibling(start, list.end, Punct::Comma);
        if start < end {
            attrs.push((start, end));
        }
        start = end + 1;
    }
    let k = attrs
        .iter()
        .position(|&(lo, end)| lo <= path && path < end)?;
    let (lo, end) = attrs[k];
    let hi = match lo == path {
        true => hi,
        // A nested `cfg_attr`: its own cut, or all of it.
        false => {
            let nested = forest.node(lo).after;
            if let Some(cut) = cfg_attr_cut(forest, nested, (path, hi)) {
                return Some(cut);
            }
            forest
                .node(end - 1)
                .span
                .hi
                .max(forest.node(nested).span.hi)
        }
    };
    match attrs.get(k + 1) {
        _ if attrs.len() == 1 => None,
        Some(&(next, _)) => Some(Span {
            lo: forest.node(lo).span.lo,
            hi: forest.node(next).span.lo,
        }),
        None => Some(Span {
            lo: forest.node(lo - 1).span.lo,
            hi,
        }),
    }
}

pub(super) fn unwrapped_entry(ast: &Ast, mut node: NodeId) -> NodeId {
    while let Kind::Attributed { owned, .. } = ast.node(node).kind {
        node = owned;
    }
    node
}
