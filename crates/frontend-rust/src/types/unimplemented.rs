//! A failed trait goal's custom diagnostic: the failing trait's
//! `on_unimplemented` directive ([`crate::lints::unimplemented`]) formatted
//! with the goal's `Self` and trait arguments, rendered as rustc prints
//! types. The lint phase already reported the attribute's problems.

use super::body::Body;
use super::features::Feature;
use super::infer::T;
use super::solve::UNPROVED;
use super::ty::{TyId, TyKind};
use super::{Cx, TypeError, Typed};
use crate::attr::{AttrInput, AttrKind};
use crate::lints::unimplemented::{self, Directive};
use crate::names::{Crate, DefKind, NONE, PRIMITIVES, node_key};
use crate::syntax::NodeId;
use crate::tree::Forest;

impl Cx<'_> {
    /// Trait `def`'s merged `on_unimplemented` directive, if it has one:
    /// its source's, or an imported trait's.
    fn unimplemented_directive(&self, def: u32) -> Option<Directive> {
        let imported;
        let written;
        let attributes = match self.k.imported.decl(def) {
            Some((_, crate::metadata::Decl::Trait { directives, .. })) => {
                imported = directives;
                &imported
            }
            _ => {
                written = self.written_directives(def);
                &written
            }
        };
        let mut first: Option<Directive> = None;
        let mut ignored = Vec::new();
        for (rustc, text) in attributes {
            let Some(parsed) = Forest::build(text).ok().and_then(|forest| {
                let input = AttrInput::Group(0);
                unimplemented::parse(&forest, text, input, *rustc, &mut ignored)
            }) else {
                continue;
            };
            match &mut first {
                Some(first) => {
                    unimplemented::merge(first, parsed, &mut ignored);
                }
                None => first = Some(parsed),
            }
        }
        first
    }

    /// The `on_unimplemented` attributes trait `def` writes: whether each
    /// is the internal form, and the text of its option list.
    fn written_directives(&self, def: u32) -> Vec<(bool, String)> {
        // A library trait (the callable traits) has no source item.
        let Some((source, attrs)) = self.item_attributes(def) else {
            return Vec::new();
        };
        let (forest, src) = (source.ast.attr_forest(), source.text.as_str());
        let mut out = Vec::new();
        for effect in attrs.iter() {
            let AttrKind::Normal(item) = effect.attr.kind else {
                continue;
            };
            let mut segments = item.path.segments(forest, src);
            let rustc = match (segments.next(), segments.next(), segments.next()) {
                (Some("rustc_on_unimplemented"), None, _) => true,
                (Some("diagnostic"), Some("on_unimplemented"), None) => false,
                _ => continue,
            };
            if let AttrInput::Group(group) = item.input {
                out.push((rustc, src[forest.node(group).span.range()].to_owned()));
            }
        }
        out
    }

    /// Records the crate's traits' `on_unimplemented` attributes for its
    /// metadata.
    pub(super) fn record_directives(&mut self) {
        if self.semantics {
            return;
        }
        for t in 0..self.out.traits.decls.len() {
            let def = self.out.traits.decls[t].def;
            // A filtered directive (`on(crate_local, ..)`) is not published:
            // a client reports the plain obligation, as the reference does.
            let written = self.written_directives(def);
            if !written.is_empty() && !filtered(&written) {
                self.out.directives.insert(def, written);
            }
        }
    }

    /// Item `def`'s merged `#[diagnostic::NAME]` directive, if it has
    /// one.
    fn item_directive(&self, def: u32, name: &str) -> Option<Directive> {
        let (source, attrs) = self.item_attributes(def)?;
        unimplemented::directive_of(source.ast.attr_forest(), &source.text, &attrs, name)
    }

    /// The source of item `def` and its effective attributes there.
    pub(super) fn item_attributes(
        &self,
        def: u32,
    ) -> Option<(
        &crate::names::SourceFile,
        std::rc::Rc<[crate::configuration::AttrEffect]>,
    )> {
        let d = self.k.defs[def as usize];
        let source = self.k.files.get(d.file as usize)?;
        let wrapper = *self.wrappers.get(&node_key(d.file, d.node))?;
        let attrs = self
            .expansion
            .effective_attrs(&source.ast, &source.text, d.file, wrapper)
            .ok()?;
        Some((source, attrs))
    }

    /// Whether item `def` has attribute `#[name(..)]`.
    pub(super) fn item_attribute(&self, def: u32, name: &str) -> bool {
        self.item_attributes(def).is_some_and(|(source, attrs)| {
            let forest = source.ast.attr_forest();
            attrs.iter().any(|effect| {
                matches!(effect.attr.kind, AttrKind::Normal(item)
                    if item.path.is_word(forest, &source.text, name))
            })
        })
    }

    /// The error of a const context's call of trait member `callee` whose
    /// `Self: const Trait` is unproven, when the non-const impl that
    /// would apply has a `#[diagnostic::on_const]` directive and the
    /// crate requests `diagnostic_on_const`
    /// (`diagnostic-directives/const-custom-failure`; without the feature
    /// the reference ignores it): its message with `{Self}` the impl's
    /// type, label and notes.
    pub(super) fn on_const_message(&self, owner: u32, callee: TyId) -> Option<&'static str> {
        let (self_ty, imp) = super::constcall::nonconst_impl(self.k, &self.out, owner, callee)?;
        let self_def = self.out.traits.impls[imp as usize].self_def;
        if !self.feature_of(self_def, Feature::DiagnosticOnConst) {
            return None;
        }
        let directive = self.item_directive(self_def, "on_const")?;
        let rendered_self = self.render(self_ty);
        let rendered = directive.eval(&|name| (name == "Self").then(|| rendered_self.clone()));
        let text = unimplemented::custom_text(rendered, super::constcall::UNPROVEN)?;
        // The diagnostic ends type checking.
        Some(Box::leak(text.into_boxed_str()))
    }

    /// `ty` as rustc's diagnostics print it, without regions.
    pub(super) fn render(&self, ty: TyId) -> String {
        render_type(self.k, &self.out, ty)
    }

    /// Records each aggregate's `#[diagnostic::on_move]` directive when
    /// the crate requests `diagnostic_on_move`
    /// (`diagnostic-directives/move-custom-failure`): the ownership
    /// checks report a moved local's read with it.
    pub(super) fn collect_on_move(&mut self) {
        if !self.features.any(Feature::DiagnosticOnMove) {
            return;
        }
        let k = self.k;
        for def in k.own_defs() {
            let d = &k.defs[def as usize];
            if d.file != NONE
                && matches!(d.kind, DefKind::Struct | DefKind::Enum)
                && self.feature_of(def, Feature::DiagnosticOnMove)
                && let Some(directive) = self.item_directive(def, "on_move")
            {
                self.out.on_move.insert(def, directive);
            }
        }
    }
}

impl Body<'_, '_> {
    /// The error of goal `Self: def<targs..>` that nothing proves at
    /// `node`: the trait's custom message, label and notes when it
    /// declares them (one diagnostic, so its text is built once).
    pub(super) fn unproved(&mut self, node: NodeId, def: u32, targs: &[T]) -> TypeError {
        // A source core's `sized` goal is the argument sizedness check,
        // whatever its trait declares (the reference's;
        // `derived-sizing/reject-slice`).
        if self.cx.out.traits.lang_of(def) == Some(super::traits::Lang::Sized) {
            return self.error(node, super::assume::ARGUMENT_SIZED);
        }
        let base = self.error(node, UNPROVED);
        // What a future holds fails its auto trait, not the future itself.
        if self.cx.out.traits.is_auto(def)
            && let Some(ty) = targs.first().and_then(|&t| self.resolve(t))
            && let TyKind::Closure { id, .. } = self.cx.out.types.kind(ty)
            && generated_body(self.cx.k, &self.cx.out, id)
        {
            return base;
        }
        match self.unimplemented_text(def, targs, UNPROVED) {
            // The diagnostic ends type checking; its text lives as long as
            // the process.
            Some(text) => TypeError {
                message: Box::leak(text.into_boxed_str()),
                ..base
            },
            None => base,
        }
    }

    /// The error `e` of the right operand `right` of operator `node` of
    /// trait `def` with a left operand of type `tl`: when the operand is
    /// right on its own and only its type is not the one that the left
    /// operand's implementation takes, the trait says which two types those
    /// are.
    #[cold]
    pub(super) fn refused_operand(
        &mut self,
        e: TypeError,
        (node, def): (NodeId, u32),
        tl: T,
        right: NodeId,
    ) -> TypeError {
        // (The operator's, whose goal decided the type: `decided_error`.)
        let own = e == self.error(node, UNPROVED);
        if !own && e.message != super::INCOMPATIBLE {
            return e;
        }
        let Ok(tr) = self.expr(right, super::body::Expect::None) else {
            return e;
        };
        match own {
            true => self.unproved(node, def, &[tl, tr]),
            false => self.with_operands(e, def, &[tl, tr]),
        }
    }

    /// The mismatch `e` of operands `targs` of an operator of trait `def`,
    /// with what the trait says of their types.
    #[cold]
    pub(super) fn with_operands(&mut self, e: TypeError, def: u32, targs: &[T]) -> TypeError {
        match self.unimplemented_text(def, targs, "") {
            Some(text) if !text.is_empty() => TypeError {
                message: Box::leak(format!("{}: {text}", e.message).into_boxed_str()),
                ..e
            },
            _ => e,
        }
    }

    /// `t` as rustc's diagnostics print it: a number whose type nothing
    /// decided yet as its default type, another open type as `_`.
    fn shown(&mut self, t: T) -> String {
        let mut open = Vec::new();
        self.unbound_vars(t, &mut open);
        if !open.is_empty() {
            let unknown = TyKind::Foreign { def: NONE };
            let unknown = self.cx.out.types.intern(unknown);
            self.inf.probe();
            for &var in &open {
                self.inf.stand_in_var(var, unknown);
            }
        }
        let ty = self.resolve(t);
        if !open.is_empty() {
            self.inf.rollback();
        }
        ty.map_or_else(|| "_".to_owned(), |ty| self.cx.render(ty))
    }

    /// The text of trait `def`'s `on_unimplemented` directive for its
    /// arguments `targs`, `base` standing for a message it does not give;
    /// `None` when it says nothing.
    fn unimplemented_text(&mut self, def: u32, targs: &[T], base: &str) -> Option<String> {
        let directive = self.cx.unimplemented_directive(def)?;
        let args: Vec<String> = targs.iter().map(|&t| self.shown(t)).collect();
        let k = self.cx.k;
        let params: Vec<&str> = match k.imported.contains(def) {
            true => (self.cx.params_of(def).iter().skip(1))
                .map(|p| k.name(k.defs[p.def as usize].name))
                .collect(),
            false => crate::lints::attrs::trait_params(k, def),
        };
        // A pinned trait's `{This}` is its name, as rustc's trimmed path
        // prints it (`box-not-display.rs`: "`NotDisplay` doesn't
        // implement `Display`").
        let this = directive
            .rustc
            .then(|| self.cx.k.name(self.cx.k.defs[def as usize].name).to_owned());
        let arg = |name: &str| match name {
            "Self" => args.first().cloned(),
            "This" => this.clone(),
            name => params
                .iter()
                .position(|p| *p == name)
                .and_then(|at| args.get(at + 1).cloned()),
        };
        unimplemented::custom_text(directive.eval(&arg), base)
    }
}

/// Whether an attribute of `attributes` has an `on(..)` filter.
fn filtered(attributes: &[(bool, String)]) -> bool {
    attributes.iter().any(|(rustc, text)| {
        Forest::build(text).is_ok_and(|forest| {
            let input = AttrInput::Group(0);
            let parsed = unimplemented::parse(&forest, text, input, *rustc, &mut Vec::new());
            parsed.is_some_and(|d| d.has_filters())
        })
    })
}

/// `ty` as rustc's diagnostics print it, without regions.
pub fn render_type(k: &Crate, typed: &Typed, ty: TyId) -> String {
    let types = &typed.types;
    let list = |items: super::ty::List| -> Vec<String> {
        types
            .list(items)
            .iter()
            .map(|&t| render_type(k, typed, t))
            .collect()
    };
    match types.kind(ty) {
        TyKind::Never => "!".to_owned(),
        TyKind::Prim(p) => PRIMITIVES[p as usize].to_owned(),
        TyKind::Tuple(items) => match list(items).as_slice() {
            [one] => format!("({one},)"),
            items => format!("({})", items.join(", ")),
        },
        TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } => {
            format!(
                "[{}; {}]",
                render_type(k, typed, elem),
                (len_hi as u64) << 32 | len_lo as u64
            )
        }
        TyKind::Slice(elem) => format!("[{}]", render_type(k, typed, elem)),
        TyKind::Pointer { mutable, pointee } => {
            format!(
                "*{} {}",
                if mutable { "mut" } else { "const" },
                render_type(k, typed, pointee)
            )
        }
        TyKind::Reference {
            mutable, referent, ..
        } => {
            format!(
                "&{}{}",
                if mutable { "mut " } else { "" },
                render_type(k, typed, referent)
            )
        }
        TyKind::Function {
            is_unsafe,
            params,
            result,
            ..
        } => {
            let prefix = if is_unsafe { "unsafe " } else { "" };
            let result = match types.kind(result) {
                TyKind::Tuple(items) if types.list(items).is_empty() => String::new(),
                _ => format!(" -> {}", render_type(k, typed, result)),
            };
            format!("{prefix}fn({}){result}", list(params).join(", "))
        }
        TyKind::FnItem { def, sig, .. } => {
            format!(
                "{} {{{}}}",
                render_type(k, typed, sig),
                k.name(k.defs[def as usize].name)
            )
        }
        TyKind::Adt { def, targs, .. } => {
            let name = k.name(k.defs[def as usize].name);
            match list(targs).as_slice() {
                [] => name.to_owned(),
                args => format!("{name}<{}>", args.join(", ")),
            }
        }
        TyKind::Param { def, .. } | TyKind::ConstParam { def, .. } => {
            k.name(k.defs[def as usize].name).to_owned()
        }
        TyKind::ConstValue { value, .. } => types.value(value).to_string(),
        TyKind::Opaque { id, .. } => {
            let owner = typed.opaques.decls[id as usize].owner;
            format!("opaque return of {}", k.name(k.defs[owner as usize].name))
        }
        TyKind::Closure { id, .. } => match generated_body(k, typed, id) {
            true => "future".to_owned(),
            false => "closure".to_owned(),
        },
        TyKind::Dynamic { shape, .. } => match types.list(shape).first() {
            Some(&def) if def != NONE => {
                format!("dyn {}", k.name(k.defs[def as usize].name))
            }
            _ => "dyn".to_owned(),
        },
        _ => "_".to_owned(),
    }
}

/// Whether closure `id` is an async or `gen` block's body.
fn generated_body(k: &Crate, typed: &Typed, id: u32) -> bool {
    let rec = &typed.closures.recs[id as usize];
    k.files.get(rec.file as usize).is_some_and(|source| {
        let kind = source.ast.node(NodeId::from_index(rec.node)).kind;
        !matches!(kind, crate::syntax::Kind::Closure { .. })
    })
}
