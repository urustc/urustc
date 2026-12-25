//! Syntax access shared by the name phases: configuration-aware
//! unwrapping, child enumeration and attribute queries.

use crate::attr::{self, AttrInput, AttrKind};
use crate::configuration::{AttrEffect, Captured, Config, Configurer, Effect, captured_str};
use crate::lexer::{Token, TokenKind};
use crate::literal::{self, Literal};
use crate::syntax::config::Configured;
use crate::syntax::{Ast, ItemKind, Kind, ListId, NodeId, UnOp};
use crate::tree::NodeKind;

/// Whether a node lies in a disabled subtree.
#[inline]
pub fn is_disabled(configured: &Configured, node: NodeId) -> bool {
    configured.is_disabled(node.index())
}

/// The syntax an attributed node owns, or `None` when configuration
/// disabled it. A macro's output stands in its invocation's node, which
/// follows no order of the output's: there the owned syntax alone is in
/// the disabled range (`warn!(..)` that is `#[cfg(feature = "log")] {
/// .. }` as a block's tail).
pub fn active(ast: &Ast, configured: &Configured, mut node: NodeId) -> Option<NodeId> {
    loop {
        match ast.node(node).kind {
            Kind::Attributed { owned, .. } => {
                if is_disabled(configured, node) || is_disabled(configured, owned) {
                    return None;
                }
                node = owned;
            }
            _ => return Some(node),
        }
    }
}

/// The initializers configuration left in list `fields` of a struct
/// expression, each with its value. One may own attributes in the list
/// (`P { #[cfg(unix)] fd: open(), name }`).
pub fn field_inits<'a>(
    ast: &'a Ast,
    configured: &'a Configured,
    fields: ListId,
) -> impl DoubleEndedIterator<Item = (NodeId, NodeId)> + 'a {
    (ast.list(fields).iter()).filter_map(move |&raw| {
        let init = active(ast, configured, node_id(raw))?;
        match ast.node(init).kind {
            Kind::FieldInit { value, .. } => Some((init, value)),
            _ => None,
        }
    })
}

pub fn node_id(raw: u32) -> NodeId {
    // Node IDs come from the parser's own records.
    NodeId::from_index(raw)
}

/// The left operand of a left-recursive expression chain, if `node` is
/// one: binary operators, casts, calls, method calls, fields, indexing
/// and postfix `?`/`.await`.
pub fn chain_head(ast: &Ast, node: NodeId) -> Option<NodeId> {
    match ast.node(node).kind {
        Kind::Binary { left, .. } => Some(left),
        Kind::Cast { value, .. } => Some(value),
        Kind::Call { callee, .. } => Some(callee),
        Kind::MethodCall(id) => Some(ast.method(id).receiver),
        Kind::GenericMethodCall { receiver, .. } => Some(receiver),
        Kind::Field { value, .. } => Some(value),
        Kind::Index { value, .. } => Some(value),
        Kind::Unary {
            op: UnOp::Try | UnOp::Await,
            operand,
        } => Some(operand),
        _ => None,
    }
}

/// Pushes the children of `node` in source order. Attributed nodes yield
/// their owned node; the caller checks configuration.
pub fn children(ast: &Ast, node: NodeId, out: &mut Vec<NodeId>) {
    let list = |out: &mut Vec<NodeId>, list| {
        out.extend(ast.list(list).iter().map(|&raw| node_id(raw)));
    };
    match ast.node(node).kind {
        Kind::Literal(_)
        | Kind::Name
        | Kind::Wildcard
        | Kind::RestPattern
        | Kind::InferType
        | Kind::NeverType
        | Kind::DeferredLiteral(_)
        | Kind::EmptyStatement
        | Kind::Variadic
        | Kind::MethodName { .. }
        | Kind::Receiver { .. }
        | Kind::Continue(_) => {}
        Kind::Path { segments, .. } => list(out, segments),
        Kind::Group(inner)
        | Kind::TryBlock(inner)
        | Kind::Statement { expr: inner, .. }
        | Kind::Loop(inner)
        | Kind::ConstClosure(inner) => out.push(inner),
        Kind::Tuple(items) | Kind::Array(items) | Kind::Crate(items) => list(out, items),
        Kind::Expansion { items, tail } => {
            list(out, items);
            out.extend(tail);
        }
        Kind::PreciseCapture(items) => list(out, items),
        Kind::Repeat { value, count } => out.extend([value, count]),
        Kind::Unary { operand, .. } => out.push(operand),
        Kind::Binary { left, right, .. } => out.extend([left, right]),
        Kind::Range { start, end, .. } | Kind::PatternRange { start, end, .. } => {
            out.extend(start);
            out.extend(end);
        }
        Kind::Cast { value, ty } => out.extend([value, ty]),
        // The field path names fields, not values.
        Kind::OffsetOf { ty, .. } => out.push(ty),
        Kind::InlineAsm {
            templates,
            operands,
            ..
        } => {
            list(out, templates);
            list(out, operands);
        }
        // The register names a class or register, not a value.
        Kind::AsmOperand {
            value, out: output, ..
        } => {
            out.extend(value);
            out.extend(output);
        }
        Kind::Call { callee, args } => {
            out.push(callee);
            list(out, args);
        }
        Kind::MethodCall(id) => {
            let call = ast.method(id);
            out.push(call.receiver);
            list(out, call.args);
        }
        Kind::GenericMethodCall {
            receiver,
            method,
            args,
        } => {
            out.extend([receiver, method]);
            list(out, args);
        }
        Kind::Index { value, index } => out.extend([value, index]),
        Kind::Field { value, .. } => out.push(value),
        Kind::Struct { path, fields, base } => {
            out.push(path);
            list(out, fields);
            out.extend(base);
        }
        Kind::FieldInit { value, .. } => out.push(value),
        Kind::Block { stmts, tail, .. } => {
            list(out, stmts);
            out.extend(tail);
        }
        Kind::Let(id) => {
            let stmt = ast.let_stmt(id);
            out.push(stmt.pat);
            out.extend(stmt.ty);
            out.extend(stmt.init);
            out.extend(stmt.els);
        }
        Kind::LetCondition { pat, value } => out.extend([pat, value]),
        Kind::If { cond, then, els } => {
            out.extend([cond, then]);
            out.extend(els);
        }
        Kind::While { cond, body } => out.extend([cond, body]),
        Kind::For { pat, iter, body } => out.extend([pat, iter, body]),
        Kind::Label { body, .. } => out.push(body),
        Kind::Return(value) | Kind::Yield(value) => out.extend(value),
        Kind::Break { value, .. } => out.extend(value),
        Kind::Match { scrutinee, arms } => {
            out.push(scrutinee);
            list(out, arms);
        }
        Kind::Arm { pat, guard, body } => {
            out.push(pat);
            out.extend(guard);
            out.push(body);
        }
        Kind::Closure {
            params, ret, body, ..
        } => {
            list(out, params);
            out.extend(ret);
            out.push(body);
        }
        Kind::Parameter { pat, ty } => {
            out.push(pat);
            out.extend(ty);
        }
        Kind::Macro { path, .. } => out.push(path),
        Kind::Binding { sub, .. } => out.extend(sub),
        Kind::Pattern { path, children, .. } => {
            out.extend(path);
            list(out, children);
        }
        Kind::ReferencePattern { pat, .. } => out.push(pat),
        Kind::Type { children, .. } => list(out, children),
        Kind::Item(id) => {
            let item = ast.item(id);
            if let Some(Some(path)) = item.vis.get() {
                out.push(path);
            }
            let generics = item.generics;
            match item.kind {
                ItemKind::Function(sig) => {
                    list(out, generics);
                    list(out, sig.params);
                    out.extend(sig.result);
                    list(out, item.where_clause);
                    out.extend(sig.body);
                }
                ItemKind::Struct { fields, .. } | ItemKind::Union { fields } => {
                    list(out, generics);
                    list(out, item.where_clause);
                    list(out, fields);
                }
                ItemKind::Enum { variants } => {
                    list(out, generics);
                    list(out, item.where_clause);
                    list(out, variants);
                }
                ItemKind::Trait { bounds, items, .. } => {
                    list(out, generics);
                    list(out, bounds);
                    list(out, item.where_clause);
                    list(out, items);
                }
                ItemKind::Impl {
                    trait_path,
                    ty,
                    items,
                    ..
                } => {
                    list(out, generics);
                    out.extend(trait_path);
                    out.push(ty);
                    list(out, item.where_clause);
                    list(out, items);
                }
                ItemKind::Const { ty, value } | ItemKind::Static { ty, value, .. } => {
                    list(out, generics);
                    out.push(ty);
                    out.extend(value);
                }
                ItemKind::TypeAlias { bounds, ty } => {
                    list(out, generics);
                    list(out, bounds);
                    out.extend(ty);
                    list(out, item.where_clause);
                }
                ItemKind::Module { items } => {
                    if let Some(items) = items {
                        list(out, items);
                    }
                }
                ItemKind::Use(tree) => out.push(tree),
                ItemKind::ExternBlock { items, .. } => list(out, items),
                ItemKind::MacroInvocation(mac) => out.push(mac),
                ItemKind::ExternCrate { .. }
                | ItemKind::MacroRules(_)
                | ItemKind::MacroDef { .. }
                | ItemKind::ForeignType { .. } => {}
            }
        }
        Kind::Attributed { owned, .. } => out.push(owned),
        Kind::Applied {
            base, args, output, ..
        } => {
            out.push(base);
            list(out, args);
            out.extend(output);
        }
        Kind::Qualified {
            ty,
            trait_path,
            rest,
        } => {
            out.push(ty);
            out.extend(trait_path);
            out.push(rest);
        }
        Kind::Constraint { target, eq, bounds } => {
            out.push(target);
            out.extend(eq);
            list(out, bounds);
        }
        Kind::Bound { binders, value, .. } => {
            list(out, binders);
            out.push(value);
        }
        Kind::Generic(id) => {
            let param = ast.generic(id);
            list(out, param.bounds);
            out.extend(param.ty);
            out.extend(param.default);
        }
        Kind::Where {
            binders,
            subject,
            bounds,
            ..
        } => {
            list(out, binders);
            out.push(subject);
            list(out, bounds);
        }
        Kind::FunctionType(id) => {
            let ty = ast.fn_type(id);
            list(out, ty.binders);
            list(out, ty.params);
            out.extend(ty.result);
        }
        Kind::TraitType { bounds, .. } => list(out, bounds),
        Kind::FieldDef(id) => {
            let field = ast.field(id);
            if let Some(Some(path)) = field.vis.get() {
                out.push(path);
            }
            out.push(field.ty);
        }
        Kind::Variant(id) => {
            let variant = ast.variant(id);
            list(out, variant.fields);
            out.extend(variant.discriminant);
        }
        Kind::UseTree(id) => {
            let tree = ast.use_tree(id);
            out.extend(tree.prefix);
            list(out, tree.children);
        }
        Kind::StructPattern { path, fields, .. } => {
            out.push(path);
            list(out, fields);
        }
        Kind::PatternField { pat, .. } => out.push(pat),
    }
}

/// The attributes in effect on an attributed owner after `cfg_attr`
/// expansion, in order. Attributes written before a substituted fragment
/// that carries its own come first (rustc prepends them to the
/// fragment's).
pub fn effective_attrs(
    ast: &Ast,
    src: &str,
    config: &Config,
    node: NodeId,
) -> Result<Vec<AttrEffect>, crate::diagnostics::SourceError> {
    effective_attrs_with(ast, src, config, node, None)
}

/// [`effective_attrs`] of expanded syntax, whose predicates may read the
/// opaque fragments `ext` holds (substitutions).
pub fn effective_attrs_with(
    ast: &Ast,
    src: &str,
    config: &Config,
    node: NodeId,
    ext: Option<crate::configuration::Ext<'_>>,
) -> Result<Vec<AttrEffect>, crate::diagnostics::SourceError> {
    let mut out = attr_effects_with(ast, src, config, node, ext)?;
    out.retain(|effect| effect.effect == Effect::Keep);
    Ok(out)
}

/// Every effect of `node`'s attributes in source order, the `cfg` and
/// `cfg_attr` records among them: a selected configuration attribute's
/// parent is the `cfg_attr` that produced it.
pub fn attr_effects_with(
    ast: &Ast,
    src: &str,
    config: &Config,
    node: NodeId,
    ext: Option<crate::configuration::Ext<'_>>,
) -> Result<Vec<AttrEffect>, crate::diagnostics::SourceError> {
    let mut out = Vec::new();
    let Kind::Attributed { .. } = ast.node(node).kind else {
        return Ok(out);
    };
    let mut configurer = match ext {
        Some(ext) => Configurer::with_ext(ast.attr_forest(), src, config, ext),
        None => Configurer::new(ast.attr_forest(), src, config),
    };
    let mut layer = node;
    while let Kind::Attributed { first, end, owned } = ast.node(layer).kind {
        for capture_id in first..end {
            let capture = ast.attr_captures()[capture_id as usize];
            let Some((attr, _)) =
                attr::parse_attribute(ast.attr_forest(), src, capture.first, capture.after)
                    .map_err(crate::diagnostics::SourceError::from)?
            else {
                continue;
            };
            configurer
                .apply(attr, &mut out)
                .map_err(crate::diagnostics::SourceError::from)?;
        }
        layer = owned;
    }
    Ok(out)
}

/// The outcome of looking for a `#[path]` attribute.
pub enum PathAttr {
    None,
    Value(String),
    /// Not a string literal; the offset of the attribute.
    Invalid(u32),
}

/// Finds a word attribute such as `no_implicit_prelude`.
pub fn has_word_attr(ast: &Ast, src: &str, attrs: &[AttrEffect], name: &str) -> bool {
    attrs.iter().any(|effect| match effect.attr.kind {
        AttrKind::Normal(item) => {
            item.path.is_word(ast.attr_forest(), src, name) && matches!(item.input, AttrInput::Word)
        }
        AttrKind::Doc(_) => false,
    })
}

/// The span of each attribute `name` among `attrs`, whatever its input.
pub fn named_attrs<'a>(
    ast: &'a Ast,
    src: &'a str,
    attrs: &'a [AttrEffect],
    name: &'a str,
) -> impl Iterator<Item = crate::lexer::Span> + 'a {
    attrs
        .iter()
        .filter_map(move |effect| match effect.attr.kind {
            AttrKind::Normal(item) if item.path.is_word(ast.attr_forest(), src, name) => {
                Some(effect.attr.span)
            }
            _ => None,
        })
}

/// Whether an attribute `name(...)` among `attrs` lists the word `word`,
/// as `#![feature(cfg_target_has_atomic)]` does.
pub fn lists_word(ast: &Ast, src: &str, attrs: &[AttrEffect], name: &str, word: &str) -> bool {
    let forest = ast.attr_forest();
    attrs.iter().any(|effect| {
        let AttrKind::Normal(item) = effect.attr.kind else {
            return false;
        };
        let AttrInput::Group(group) = item.input else {
            return false;
        };
        item.path.is_word(forest, src, name) && group_lists(forest, src, group, word)
    })
}

/// Whether the word `word` is directly in the delimited `group`.
pub fn group_lists(forest: &crate::tree::Forest, src: &str, group: u32, word: &str) -> bool {
    forest.children(group).any(|id| {
        let node = forest.node(id);
        matches!(
            node.kind,
            crate::tree::NodeKind::Token(crate::lexer::TokenKind::Ident)
        ) && &src[node.span.range()] == word
    })
}

/// The head flags of a trait whose
/// `#[rustc_skip_during_method_dispatch(..)]` lists the words that `lists`
/// accepts.
pub fn dispatch_skips(lists: impl Fn(&str) -> bool) -> u8 {
    (u8::from(lists("array")) * crate::metadata::HEAD_SKIP_ARRAY)
        | (u8::from(lists("boxed_slice")) * crate::metadata::HEAD_SKIP_BOXED_SLICE)
}

/// The identifiers listed by every `#[name(...)]` attribute, in order
/// (`#[allow_internal_unstable(a, b)]`'s features).
pub fn listed_words<'s>(ast: &Ast, src: &'s str, attrs: &[AttrEffect], name: &str) -> Vec<&'s str> {
    let forest = ast.attr_forest();
    let mut words = Vec::new();
    for effect in attrs {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let AttrInput::Group(group) = item.input else {
            continue;
        };
        if !item.path.is_word(forest, src, name) {
            continue;
        }
        for id in forest.children(group) {
            let node = forest.node(id);
            if matches!(
                node.kind,
                crate::tree::NodeKind::Token(crate::lexer::TokenKind::Ident)
            ) {
                words.push(&src[node.span.range()]);
            }
        }
    }
    words
}

/// The first `#[path = "..."]` attribute's string value, which is written
/// or one of the fragments `captured`.
pub fn path_attr(
    ast: &Ast,
    src: &str,
    attrs: &[AttrEffect],
    captured: Option<Captured<'_>>,
) -> PathAttr {
    let forest = ast.attr_forest();
    for effect in attrs {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        if !item.path.is_word(forest, src, "path") {
            continue;
        }
        let AttrInput::Value { first, after } = item.input else {
            return PathAttr::Invalid(effect.attr.span.lo);
        };
        if after != first + 1 {
            return PathAttr::Invalid(effect.attr.span.lo);
        }
        let node = forest.node(first);
        let kind = match node.kind {
            NodeKind::Token(kind @ (TokenKind::Str | TokenKind::RawStr)) => kind,
            NodeKind::Token(TokenKind::Opaque) if captured.is_some() => {
                let value = captured.and_then(|captured| captured_str(src, captured, node));
                return value.map_or(PathAttr::Invalid(effect.attr.span.lo), PathAttr::Value);
            }
            _ => return PathAttr::Invalid(effect.attr.span.lo),
        };
        let token = Token {
            span: node.span,
            kind,
        };
        let mut scratch = Vec::new();
        return match literal::decode(src, token, &mut scratch) {
            Ok(Some(Literal::Str(value))) => PathAttr::Value(value.to_owned()),
            _ => PathAttr::Invalid(effect.attr.span.lo),
        };
    }
    PathAttr::None
}
