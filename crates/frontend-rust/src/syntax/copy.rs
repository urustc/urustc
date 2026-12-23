//! Installing typed syntax into another unit (PA8).
//!
//! A forwarded opaque macro fragment and an included source are already
//! parsed. Installing one copies its contiguous postorder node range
//! `first..=last` into the receiving unit: nodes, child lists, payloads,
//! macro captures, attribute captures and their tokens, owners and
//! literal values, with every node, list and payload ID remapped and every
//! span moved by the offset of the copied spelling in the receiving image.
//! The spelling is a verbatim copy, so moved spans and source-backed
//! literal text stay valid there. Nothing is reparsed or re-lexed.

use super::{
    Ast, AttrCapture, Capture, FieldDef, FnSig, FnType, GenericParam, Item, ItemKind, ItemModifier,
    Kind, LetStmt, ListId, LitValue, MethodCall, NodeId, OptSpan, Owner, Text, UseTree, VariantDef,
    Vis,
};
use crate::lexer::Span;
use crate::tree::{self, Forest, TreeBuilder};

/// Where a copy comes from: a unit's arena and the tokens of its
/// attribute captures (a finished forest, or a builder's nodes for the
/// shared fragment arena).
pub struct CopySource<'a> {
    pub ast: &'a Ast,
    pub attr_nodes: &'a [tree::Node],
}

/// How a copy moves positions.
#[derive(Clone, Copy, Debug)]
pub enum Shift<'a> {
    /// Every position moves by the delta.
    By(i64),
    /// A re-spelled capture (an image of its tokens joined by spaces): a
    /// piece `(lo, hi, to)`, sorted by `lo`, moves the token spelled at
    /// `lo..hi` to `to`. A start moves with the token it starts, an end
    /// with the token it ends.
    Pieces(&'a [(u32, u32, u32)]),
}

impl Shift<'_> {
    /// The moved start position `offset`.
    pub fn lo(self, offset: u32) -> u32 {
        match self {
            Shift::By(delta) => (i64::from(offset) + delta) as u32,
            Shift::Pieces(pieces) => {
                let at = pieces
                    .partition_point(|&(lo, _, _)| lo <= offset)
                    .saturating_sub(1);
                let (lo, _, to) = pieces[at];
                to + offset.saturating_sub(lo)
            }
        }
    }

    /// The moved end position `offset`.
    pub fn hi(self, offset: u32) -> u32 {
        match self {
            Shift::By(delta) => (i64::from(offset) + delta) as u32,
            Shift::Pieces(pieces) => {
                let at = pieces
                    .partition_point(|&(lo, _, _)| lo < offset)
                    .saturating_sub(1);
                let (lo, _, to) = pieces[at];
                to + offset.saturating_sub(lo)
            }
        }
    }
}

/// Copies nodes `first..=last` of `from` into `to`, moving spans by
/// `shift`, and returns the copy of `last`. `attrs` receives the copied
/// attribute tokens of `to`.
pub fn copy_range(
    from: &CopySource<'_>,
    first: u32,
    last: u32,
    to: &mut Ast,
    attrs: &mut TreeBuilder,
    shift: Shift<'_>,
) -> NodeId {
    let mut c = Copier {
        from: from.ast,
        attr_nodes: from.attr_nodes,
        first,
        base: to.nodes.len() as u32,
        shift,
        scratch: Vec::new(),
        attr_map: Vec::new(),
    };
    for index in first..=last {
        let node = from.ast.nodes[index as usize];
        let kind = c.kind(to, attrs, node.kind);
        let id = to.push(c.span(node.span), kind);
        if let Kind::DeferredLiteral(_) = kind {
            to.deferred.push(id.index());
        }
    }
    let at = from.ast.macro_pos.partition_point(|&(id, _)| id < first);
    for &(id, pos) in &from.ast.macro_pos[at..] {
        if id > last {
            break;
        }
        to.macro_pos
            .push((c.node(NodeId::from_index(id)).index(), pos));
    }
    let at = from.ast.ellipsis_ranges.partition_point(|&id| id < first);
    for &id in &from.ast.ellipsis_ranges[at..] {
        if id > last {
            break;
        }
        to.ellipsis_ranges
            .push(c.node(NodeId::from_index(id)).index());
    }
    let at = from
        .ast
        .qualified_patterns
        .partition_point(|&id| id < first);
    for &id in &from.ast.qualified_patterns[at..] {
        if id > last {
            break;
        }
        to.qualified_patterns
            .push(c.node(NodeId::from_index(id)).index());
    }
    for &unfit in from.ast.unfit_from(first) {
        if unfit.node > last {
            break;
        }
        to.unfit.push(super::Unfit {
            node: c.node(NodeId::from_index(unfit.node)).index(),
            offset: c.shift.lo(unfit.offset),
            ..unfit
        });
    }
    let at = from.ast.anonymous_params.partition_point(|&id| id < first);
    for &id in &from.ast.anonymous_params[at..] {
        if id > last {
            break;
        }
        to.anonymous_params
            .push(c.node(NodeId::from_index(id)).index());
    }
    let at = from.ast.bare_objects.partition_point(|&id| id < first);
    for &id in &from.ast.bare_objects[at..] {
        if id > last {
            break;
        }
        to.bare_objects.push(c.node(NodeId::from_index(id)).index());
    }
    // Owners of the range, in construction order, for configuration.
    let at = from
        .ast
        .owners
        .partition_point(|owner| owner.node.index() < first);
    for owner in &from.ast.owners[at..] {
        if owner.node.index() > last {
            break;
        }
        to.owners.push(Owner {
            start: owner.start.max(first) - first + c.base,
            node: c.node(owner.node),
        });
    }
    c.node(NodeId::from_index(last))
}

struct Copier<'a> {
    from: &'a Ast,
    attr_nodes: &'a [tree::Node],
    first: u32,
    base: u32,
    shift: Shift<'a>,
    scratch: Vec<u32>,
    /// Source attribute capture ID to copied ID, by first use.
    attr_map: Vec<(u32, u32)>,
}

impl Copier<'_> {
    fn node(&self, id: NodeId) -> NodeId {
        let index = id.index();
        debug_assert!(index >= self.first, "a copied node refers inside its range");
        NodeId::from_index(index - self.first + self.base)
    }

    fn opt(&self, id: Option<NodeId>) -> Option<NodeId> {
        id.map(|id| self.node(id))
    }

    fn at(&self, offset: u32) -> u32 {
        self.shift.lo(offset)
    }

    fn span(&self, span: Span) -> Span {
        Span {
            lo: self.shift.lo(span.lo),
            hi: self.shift.hi(span.hi),
        }
    }

    fn opt_span(&self, span: OptSpan) -> OptSpan {
        match span.get() {
            Some(span) => OptSpan::some(self.span(span)),
            None => OptSpan::NONE,
        }
    }

    fn list(&mut self, to: &mut Ast, list: ListId) -> ListId {
        if list == ListId::EMPTY {
            return list;
        }
        self.scratch.clear();
        for &raw in self.from.list(list) {
            let id = self.node(NodeId::from_index(raw)).index();
            self.scratch.push(id);
        }
        let copied = to.push_list(&self.scratch);
        if self.from.has_attributed_params(list) {
            to.note_attributed_params(copied);
        }
        if self.from.has_attributed_args(list) {
            to.note_attributed_args(copied);
        }
        copied
    }

    fn vis(&self, vis: Vis) -> Vis {
        match vis.get() {
            Some(Some(path)) => Vis::restricted(self.node(path)),
            _ => vis,
        }
    }

    fn text(&self, to: &mut Ast, text: Text) -> Text {
        if text.in_source {
            Text {
                start: self.at(text.start),
                ..text
            }
        } else {
            let range = text.start as usize..(text.start + text.len) as usize;
            let start = to.text.len() as u32;
            to.text.extend_from_slice(&self.from.text[range]);
            Text { start, ..text }
        }
    }

    fn literal(&self, to: &mut Ast, value: LitValue) -> LitValue {
        match value {
            LitValue::Float { decimal, ty } => LitValue::Float {
                decimal: self.text(to, decimal),
                ty,
            },
            LitValue::Str(text) => LitValue::Str(self.text(to, text)),
            LitValue::ByteStr(text) => LitValue::ByteStr(self.text(to, text)),
            LitValue::CStr(text) => LitValue::CStr(self.text(to, text)),
            other => other,
        }
    }

    fn capture(&self, capture: &Capture) -> Capture {
        let mut forest = capture.forest.clone();
        forest.shift(self.shift);
        Capture {
            span: self.span(capture.span),
            forest,
        }
    }

    /// The copied ID of attribute capture `id`, copying it and its tokens
    /// on first use.
    fn attr_capture(&mut self, to: &mut Ast, attrs: &mut TreeBuilder, id: u32) -> u32 {
        if let Some(&(_, copied)) = self.attr_map.iter().find(|&&(from, _)| from == id) {
            return copied;
        }
        let capture = self.from.attr_captures[id as usize];
        let first = attrs.len();
        for node in &self.attr_nodes[capture.first as usize..capture.after as usize] {
            attrs.push_node(tree::Node {
                span: self.span(node.span),
                after: node.after - capture.first + first,
                kind: node.kind,
            });
        }
        let after = attrs.len();
        attrs.push_boundary(self.shift.hi(capture.span.hi));
        let copied = to.attr_captures.len() as u32;
        to.attr_captures.push(AttrCapture {
            span: self.span(capture.span),
            style: capture.style,
            first,
            after,
        });
        self.attr_map.push((id, copied));
        copied
    }

    /// A copied path segment or base type with generic arguments.
    fn applied(&mut self, to: &mut Ast, kind: Kind) -> Kind {
        let Kind::Applied {
            base,
            args,
            output,
            paren,
        } = kind
        else {
            unreachable!("an applied segment");
        };
        Kind::Applied {
            base: self.node(base),
            args: self.list(to, args),
            output: self.opt(output),
            paren,
        }
    }

    /// The builtin expression forms of [`Self::kind`].
    fn builtin_kind(&mut self, to: &mut Ast, kind: Kind) -> Kind {
        match kind {
            Kind::OffsetOf { ty, fields } => Kind::OffsetOf {
                ty: self.node(ty),
                fields: self.list(to, fields),
            },
            Kind::InlineAsm {
                templates,
                operands,
                options,
                flag,
            } => Kind::InlineAsm {
                templates: self.list(to, templates),
                operands: self.list(to, operands),
                options,
                flag,
            },
            Kind::AsmOperand {
                dir,
                split,
                reg,
                value,
                out,
            } => Kind::AsmOperand {
                dir,
                split,
                reg: self.opt(reg),
                value: self.opt(value),
                out: self.opt(out),
            },
            _ => unreachable!("a builtin expression form"),
        }
    }

    /// A declaration form's copy: an item, a generic parameter, bound or
    /// where clause, a field, variant or use tree ([`Copier::kind`]).
    fn declaration_kind(&mut self, to: &mut Ast, kind: Kind) -> Kind {
        match kind {
            Kind::Item(id) => {
                let item = self.item(to, *self.from.item(id));
                let copied = to.push_item(item);
                if let Some(modifier) = self.from.item_modifier(id) {
                    to.item_modifiers.push(ItemModifier {
                        item: copied,
                        kind: modifier.kind,
                        keyword: self.span(modifier.keyword),
                    });
                }
                Kind::Item(copied)
            }
            Kind::Constraint { target, eq, bounds } => Kind::Constraint {
                target: self.node(target),
                eq: self.opt(eq),
                bounds: self.list(to, bounds),
            },
            Kind::Bound {
                maybe,
                has_binder,
                constness,
                binders,
                value,
            } => Kind::Bound {
                maybe,
                has_binder,
                constness,
                binders: self.list(to, binders),
                value: self.node(value),
            },
            Kind::Generic(id) => {
                let param = *self.from.generic(id);
                let param = GenericParam {
                    kind: param.kind,
                    name: self.span(param.name),
                    ty: self.opt(param.ty),
                    bounds: self.list(to, param.bounds),
                    default: self.opt(param.default),
                };
                Kind::Generic(to.push_generic(param))
            }
            Kind::Where {
                has_binder,
                binders,
                subject,
                bounds,
            } => Kind::Where {
                has_binder,
                binders: self.list(to, binders),
                subject: self.node(subject),
                bounds: self.list(to, bounds),
            },
            Kind::FieldDef(id) => {
                let field = *self.from.field(id);
                let field = FieldDef {
                    name: self.opt_span(field.name),
                    vis: self.vis(field.vis),
                    ty: self.node(field.ty),
                };
                Kind::FieldDef(to.push_field(field))
            }
            Kind::Variant(id) => {
                let variant = *self.from.variant(id);
                let variant = VariantDef {
                    name: self.span(variant.name),
                    vis: self.vis(variant.vis),
                    shape: variant.shape,
                    fields: self.list(to, variant.fields),
                    discriminant: self.opt(variant.discriminant),
                };
                Kind::Variant(to.push_variant(variant))
            }
            Kind::UseTree(id) => {
                let tree = *self.from.use_tree(id);
                let tree = UseTree {
                    prefix: self.opt(tree.prefix),
                    children: self.list(to, tree.children),
                    glob: tree.glob,
                    nested: tree.nested,
                    alias: self.opt_span(tree.alias),
                };
                Kind::UseTree(to.push_use_tree(tree))
            }
            _ => unreachable!("a declaration form"),
        }
    }

    fn kind(&mut self, to: &mut Ast, attrs: &mut TreeBuilder, kind: Kind) -> Kind {
        match kind {
            Kind::Literal(lit) => {
                let value = self.literal(to, *self.from.literal(lit));
                Kind::Literal(to.push_literal(value))
            }
            Kind::Name
            | Kind::EmptyStatement
            | Kind::Wildcard
            | Kind::RestPattern
            | Kind::InferType
            | Kind::NeverType
            | Kind::DeferredLiteral(_)
            | Kind::Variadic => kind,
            Kind::Path { absolute, segments } => Kind::Path {
                absolute,
                segments: self.list(to, segments),
            },
            Kind::Group(inner) => Kind::Group(self.node(inner)),
            Kind::Tuple(items) => Kind::Tuple(self.list(to, items)),
            Kind::Array(items) => Kind::Array(self.list(to, items)),
            Kind::Repeat { value, count } => Kind::Repeat {
                value: self.node(value),
                count: self.node(count),
            },
            Kind::Unary { op, operand } => Kind::Unary {
                op,
                operand: self.node(operand),
            },
            Kind::Binary { op, left, right } => Kind::Binary {
                op,
                left: self.node(left),
                right: self.node(right),
            },
            Kind::Range {
                inclusive,
                start,
                end,
            } => Kind::Range {
                inclusive,
                start: self.opt(start),
                end: self.opt(end),
            },
            Kind::Cast { value, ty } => Kind::Cast {
                value: self.node(value),
                ty: self.node(ty),
            },
            Kind::OffsetOf { .. } | Kind::InlineAsm { .. } | Kind::AsmOperand { .. } => {
                self.builtin_kind(to, kind)
            }
            Kind::Call { callee, args } => Kind::Call {
                callee: self.node(callee),
                args: self.list(to, args),
            },
            Kind::MethodCall(id) => {
                let call = *self.from.method(id);
                let call = MethodCall {
                    receiver: self.node(call.receiver),
                    name: self.span(call.name),
                    args: self.list(to, call.args),
                };
                Kind::MethodCall(to.push_method(call))
            }
            Kind::Index { value, index } => Kind::Index {
                value: self.node(value),
                index: self.node(index),
            },
            Kind::Field { value, name } => Kind::Field {
                value: self.node(value),
                name: self.span(name),
            },
            Kind::Struct { path, fields, base } => Kind::Struct {
                path: self.node(path),
                fields: self.list(to, fields),
                base: self.opt(base),
            },
            Kind::FieldInit { name, value } => Kind::FieldInit {
                name: self.span(name),
                value: self.node(value),
            },
            Kind::Block {
                flavor,
                stmts,
                tail,
            } => Kind::Block {
                flavor,
                stmts: self.list(to, stmts),
                tail: self.opt(tail),
            },
            Kind::TryBlock(inner) => Kind::TryBlock(self.node(inner)),
            Kind::Statement { expr, semi } => Kind::Statement {
                expr: self.node(expr),
                semi,
            },
            Kind::Let(id) => {
                let stmt = *self.from.let_stmt(id);
                let stmt = LetStmt {
                    pat: self.node(stmt.pat),
                    ty: self.opt(stmt.ty),
                    init: self.opt(stmt.init),
                    els: self.opt(stmt.els),
                    super_let: stmt.super_let,
                };
                Kind::Let(to.push_let(stmt))
            }
            Kind::LetCondition { pat, value } => Kind::LetCondition {
                pat: self.node(pat),
                value: self.node(value),
            },
            Kind::If { cond, then, els } => Kind::If {
                cond: self.node(cond),
                then: self.node(then),
                els: self.opt(els),
            },
            Kind::Loop(body) => Kind::Loop(self.node(body)),
            Kind::While { cond, body } => Kind::While {
                cond: self.node(cond),
                body: self.node(body),
            },
            Kind::For { pat, iter, body } => Kind::For {
                pat: self.node(pat),
                iter: self.node(iter),
                body: self.node(body),
            },
            Kind::Label { label, body } => Kind::Label {
                label: self.span(label),
                body: self.node(body),
            },
            Kind::Return(value) => Kind::Return(self.opt(value)),
            Kind::Yield(value) => Kind::Yield(self.opt(value)),
            Kind::Break { label, value } => Kind::Break {
                label: self.opt_span(label),
                value: self.opt(value),
            },
            Kind::Continue(label) => Kind::Continue(self.opt_span(label)),
            Kind::Match { scrutinee, arms } => Kind::Match {
                scrutinee: self.node(scrutinee),
                arms: self.list(to, arms),
            },
            Kind::Arm { pat, guard, body } => Kind::Arm {
                pat: self.node(pat),
                guard: self.opt(guard),
                body: self.node(body),
            },
            Kind::Closure {
                is_move,
                is_async,
                is_static,
                params,
                ret,
                body,
            } => Kind::Closure {
                is_move,
                is_async,
                is_static,
                params: self.list(to, params),
                ret: self.opt(ret),
                body: self.node(body),
            },
            Kind::ConstClosure(inner) => Kind::ConstClosure(self.node(inner)),
            Kind::Parameter { pat, ty } => Kind::Parameter {
                pat: self.node(pat),
                ty: self.opt(ty),
            },
            Kind::Macro { path, capture } => {
                let capture = self.capture(self.from.capture(capture));
                Kind::Macro {
                    path: self.node(path),
                    capture: to.push_capture(capture),
                }
            }
            Kind::Binding {
                mutable,
                by_ref,
                name,
                sub,
            } => Kind::Binding {
                mutable,
                by_ref,
                name: self.span(name),
                sub: self.opt(sub),
            },
            Kind::Pattern {
                flavor,
                path,
                children,
            } => Kind::Pattern {
                flavor,
                path: self.opt(path),
                children: self.list(to, children),
            },
            Kind::ReferencePattern { mutable, pat } => Kind::ReferencePattern {
                mutable,
                pat: self.node(pat),
            },
            Kind::Type { flavor, children } => Kind::Type {
                flavor,
                children: self.list(to, children),
            },
            Kind::Crate(items) => Kind::Crate(self.list(to, items)),
            Kind::Item(_)
            | Kind::Constraint { .. }
            | Kind::Bound { .. }
            | Kind::Generic(_)
            | Kind::Where { .. }
            | Kind::FieldDef(_)
            | Kind::Variant(_)
            | Kind::UseTree(_) => self.declaration_kind(to, kind),
            Kind::Attributed { first, end, owned } => {
                let copied_first = to.attr_captures.len() as u32;
                for id in first..end {
                    self.attr_capture(to, attrs, id);
                }
                Kind::Attributed {
                    first: copied_first,
                    end: to.attr_captures.len() as u32,
                    owned: self.node(owned),
                }
            }
            Kind::Applied { .. } => self.applied(to, kind),
            Kind::Qualified {
                ty,
                trait_path,
                rest,
            } => Kind::Qualified {
                ty: self.node(ty),
                trait_path: self.opt(trait_path),
                rest: self.node(rest),
            },
            Kind::FunctionType(id) => {
                let ty = *self.from.fn_type(id);
                let ty = FnType {
                    abi: self.opt(ty.abi),
                    binders: self.list(to, ty.binders),
                    params: self.list(to, ty.params),
                    result: self.opt(ty.result),
                    ..ty
                };
                Kind::FunctionType(to.push_fn_type(ty))
            }
            Kind::TraitType { is_impl, bounds } => Kind::TraitType {
                is_impl,
                bounds: self.list(to, bounds),
            },
            Kind::PreciseCapture(names) => Kind::PreciseCapture(self.list(to, names)),
            Kind::StructPattern { path, fields, rest } => Kind::StructPattern {
                path: self.node(path),
                fields: self.list(to, fields),
                rest,
            },
            Kind::PatternField { name, pat } => Kind::PatternField {
                name: self.span(name),
                pat: self.node(pat),
            },
            Kind::PatternRange {
                start,
                end,
                inclusive,
            } => Kind::PatternRange {
                start: self.opt(start),
                end: self.opt(end),
                inclusive,
            },
            Kind::Receiver { mutable, lifetime } => Kind::Receiver {
                mutable,
                lifetime: if lifetime.lo < lifetime.hi {
                    self.span(lifetime)
                } else {
                    lifetime
                },
            },
            Kind::MethodName { name } => Kind::MethodName {
                name: self.span(name),
            },
            Kind::GenericMethodCall {
                receiver,
                method,
                args,
            } => Kind::GenericMethodCall {
                receiver: self.node(receiver),
                method: self.node(method),
                args: self.list(to, args),
            },
            Kind::Expansion { items, tail } => Kind::Expansion {
                items: self.list(to, items),
                tail: self.opt(tail),
            },
        }
    }

    fn item(&mut self, to: &mut Ast, item: Item) -> Item {
        let kind = match item.kind {
            ItemKind::Function(sig) => ItemKind::Function(FnSig {
                abi: self.opt(sig.abi),
                params: self.list(to, sig.params),
                result: self.opt(sig.result),
                body: self.opt(sig.body),
                ..sig
            }),
            ItemKind::Struct { shape, fields } => ItemKind::Struct {
                shape,
                fields: self.list(to, fields),
            },
            ItemKind::Enum { variants } => ItemKind::Enum {
                variants: self.list(to, variants),
            },
            ItemKind::Union { fields } => ItemKind::Union {
                fields: self.list(to, fields),
            },
            ItemKind::Trait {
                is_const,
                is_unsafe,
                is_auto,
                is_alias,
                bounds,
                items,
            } => ItemKind::Trait {
                is_const,
                is_unsafe,
                is_auto,
                is_alias,
                bounds: self.list(to, bounds),
                items: self.list(to, items),
            },
            ItemKind::Impl {
                is_const,
                is_unsafe,
                negative,
                trait_path,
                ty,
                items,
            } => ItemKind::Impl {
                is_const,
                is_unsafe,
                negative,
                trait_path: self.opt(trait_path),
                ty: self.node(ty),
                items: self.list(to, items),
            },
            ItemKind::Const { ty, value } => ItemKind::Const {
                ty: self.node(ty),
                value: self.opt(value),
            },
            ItemKind::Static {
                mutable,
                safety,
                ty,
                value,
            } => ItemKind::Static {
                mutable,
                safety,
                ty: self.node(ty),
                value: self.opt(value),
            },
            ItemKind::TypeAlias { bounds, ty } => ItemKind::TypeAlias {
                bounds: self.list(to, bounds),
                ty: self.opt(ty),
            },
            ItemKind::Module { items } => ItemKind::Module {
                items: items.map(|items| self.list(to, items)),
            },
            ItemKind::Use(tree) => ItemKind::Use(self.node(tree)),
            ItemKind::ExternCrate { alias } => ItemKind::ExternCrate {
                alias: self.opt_span(alias),
            },
            ItemKind::ExternBlock {
                is_unsafe,
                abi,
                items,
            } => ItemKind::ExternBlock {
                is_unsafe,
                abi: self.opt(abi),
                items: self.list(to, items),
            },
            ItemKind::MacroRules(capture) => {
                let capture = self.capture(self.from.capture(capture));
                ItemKind::MacroRules(to.push_capture(capture))
            }
            ItemKind::MacroDef { params, body } => {
                let params = params.map(|c| {
                    let capture = self.capture(self.from.capture(c));
                    to.push_capture(capture)
                });
                let body = self.capture(self.from.capture(body));
                ItemKind::MacroDef {
                    params,
                    body: to.push_capture(body),
                }
            }
            ItemKind::MacroInvocation(node) => ItemKind::MacroInvocation(self.node(node)),
            ItemKind::ForeignType { keyword } => ItemKind::ForeignType {
                keyword: self.span(keyword),
            },
        };
        Item {
            name: self.opt_span(item.name),
            vis: self.vis(item.vis),
            generics: self.list(to, item.generics),
            where_clause: self.list(to, item.where_clause),
            kind,
        }
    }
}

impl Forest {
    /// Moves every span by `shift` (a copied capture's tokens).
    pub fn shift(&mut self, shift: Shift<'_>) {
        for node in self.nodes_mut() {
            node.span = Span {
                lo: shift.lo(node.span.lo),
                hi: shift.hi(node.span.hi),
            };
        }
        self.set_eof(shift.hi(self.eof()));
    }
}
