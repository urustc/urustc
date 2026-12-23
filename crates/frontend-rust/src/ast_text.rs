//! Text adapters for `--emit-ast`, the postorder construction log of
//! one parsed expression fragment, and `--emit-crate-ast`, the
//! configuration facts and construction log of a crate.
//!
//! ```text
//! configured OWNER_ID true|false                    (crates)
//! attribute-effect OWNER EFFECT CAPTURE root|PARENT EFFECT
//! active [NODE_IDS]
//! node ID START END TAG FIELDS
//! value LITERAL_ID LITERAL_RECORD        (after each literal node)
//! item ID [final|default START END] NAME VIS GENERICS WHERE KIND FIELDS
//! capture ID START END TREE_COUNT "SOURCE"
//! attribute-capture ID outer|inner START END "SOURCE"
//! root ID
//! eof NORMALIZED_BYTE_LENGTH
//! ```
//!
//! The whole input is parsed (and a crate configured) before any record
//! is written, so a source error leaves the output empty.

use std::io::{self, Write};

use crate::configuration::Config;
use crate::diagnostics::SourceError;
use crate::literals;
use crate::records::{EmitError, Records};
use crate::syntax::{self, Ast, ItemKind, Kind, ListId, NodeId, OptSpan, Vis};

/// Writes the syntax records of `src` (normalized source text) to `out`,
/// which needs no buffering of its own.
pub fn emit_ast(src: &str, out: &mut impl Write) -> Result<(), EmitError> {
    let ast = syntax::parse_expression(src).map_err(|error| source_error(error.into()))?;
    let mut records = Records::new(out);
    write_syntax(&mut records, src, &ast)?;
    records.push(b"root");
    records.field_u32(ast.root().index());
    records.end()?;
    records.finish(src.len() as u32)?;
    Ok(())
}

fn source_error(error: SourceError) -> EmitError {
    EmitError::Source {
        offset: error.offset,
        message: error.message,
        written: Ok(()),
    }
}

/// Writes the crate records of `src` (normalized source text) under
/// `config` to `out`.
pub fn emit_crate_ast(src: &str, config: &Config, out: &mut impl Write) -> Result<(), EmitError> {
    let mut ast =
        syntax::parse_crate_in(src, config.edition).map_err(|error| source_error(error.into()))?;
    let configured = syntax::config::configure(&mut ast, src, config).map_err(source_error)?;
    let mut records = Records::new(out);
    write_configuration(&mut records, &configured)?;
    write_active(&mut records, configured.active(ast.nodes().len() as u32))?;
    write_nodes(&mut records, src, &ast)?;
    write_attribute_captures(&mut records, src, &ast)?;
    write_captures(&mut records, src, &ast)?;
    records.push(b"root");
    records.field_u32(ast.root().index());
    records.end()?;
    records.finish(src.len() as u32)?;
    Ok(())
}

/// The `configured` and `attribute-effect` records.
pub(crate) fn write_configuration<W: Write>(
    records: &mut Records<'_, W>,
    configured: &syntax::config::Configured,
) -> io::Result<()> {
    for owner in &configured.owners {
        records.push(b"configured");
        records.field_u32(owner.node.index());
        records.push(if owner.enabled { b" true" } else { b" false" });
        records.end()?;
        for id in owner.effects.0..owner.effects.1 {
            let effect = configured.effects[id as usize];
            records.push(b"attribute-effect");
            records.field_u32(owner.node.index());
            records.field_u32(id);
            records.field_u32(effect.capture);
            match effect.parent() {
                Some(parent) => records.field_u32(parent),
                None => records.push(b" root"),
            }
            records.push(b" ");
            records.push(effect.effect.name().as_bytes());
            records.end()?;
        }
    }
    Ok(())
}

/// The `active [...]` record.
pub(crate) fn write_active<W: Write>(
    records: &mut Records<'_, W>,
    active: impl Iterator<Item = u32>,
) -> io::Result<()> {
    records.push(b"active [");
    for (i, id) in active.enumerate() {
        if i > 0 {
            records.push(b",");
        }
        records.push_u32(id);
        if records.buf.len() >= crate::records::CHUNK {
            records.flush()?;
        }
    }
    records.push(b"]");
    records.end()
}

/// The `attribute-capture` records.
pub(crate) fn write_attribute_captures<W: Write>(
    records: &mut Records<'_, W>,
    src: &str,
    ast: &Ast,
) -> io::Result<()> {
    for (id, capture) in ast.attr_captures().iter().enumerate() {
        records.push(b"attribute-capture");
        records.field_u32(id as u32);
        records.push(b" ");
        records.push(capture.style.name().as_bytes());
        records.field_u32(capture.span.lo);
        records.field_u32(capture.span.hi);
        records.field_quoted(&src.as_bytes()[capture.span.range()])?;
        records.end()?;
    }
    Ok(())
}

/// The node log (with value and item records) of a unit.
pub(crate) fn write_nodes<W: Write>(
    records: &mut Records<'_, W>,
    src: &str,
    ast: &Ast,
) -> io::Result<()> {
    for (index, node) in ast.nodes().iter().enumerate() {
        write_node(records, src, ast, index as u32, node)?;
    }
    Ok(())
}

/// The macro `capture` records of a unit.
pub(crate) fn write_captures<W: Write>(
    records: &mut Records<'_, W>,
    src: &str,
    ast: &Ast,
) -> io::Result<()> {
    for (id, capture) in ast.captures().iter().enumerate() {
        records.push(b"capture");
        records.field_u32(id as u32);
        records.field_u32(capture.span.lo);
        records.field_u32(capture.span.hi);
        records.field_u32(capture.forest.len());
        records.field_quoted(&src.as_bytes()[capture.span.range()])?;
        records.end()?;
    }
    Ok(())
}

/// The node log and macro captures shared by both views.
fn write_syntax<W: Write>(records: &mut Records<'_, W>, src: &str, ast: &Ast) -> io::Result<()> {
    for (index, node) in ast.nodes().iter().enumerate() {
        write_node(records, src, ast, index as u32, node)?;
    }
    for (id, capture) in ast.captures().iter().enumerate() {
        records.push(b"capture");
        records.field_u32(id as u32);
        records.field_u32(capture.span.lo);
        records.field_u32(capture.span.hi);
        records.field_u32(capture.forest.len());
        records.field_quoted(&src.as_bytes()[capture.span.range()])?;
        records.end()?;
    }
    Ok(())
}

struct Writer<'r, 'out, 'a, W: Write> {
    records: &'r mut Records<'out, W>,
    src: &'a str,
    ast: &'a Ast,
}

impl<W: Write> Writer<'_, '_, '_, W> {
    #[inline(always)]
    fn tag(&mut self, tag: &str) {
        self.records.push(b" ");
        self.records.push(tag.as_bytes());
    }

    #[inline(always)]
    fn word(&mut self, word: &str) {
        self.records.push(b" ");
        self.records.push(word.as_bytes());
    }

    #[inline(always)]
    fn id(&mut self, id: NodeId) {
        self.records.field_u32(id.index());
    }

    #[inline(always)]
    fn opt(&mut self, id: Option<NodeId>) {
        match id {
            Some(id) => self.id(id),
            None => self.records.push(b" -"),
        }
    }

    #[inline(always)]
    fn flag(&mut self, value: bool) {
        self.word(if value { "true" } else { "false" });
    }

    #[inline]
    fn list(&mut self, list: ListId) {
        self.records.push(b" [");
        for (i, &item) in self.ast.list(list).iter().enumerate() {
            if i > 0 {
                self.records.push(b",");
            }
            self.records.push_u32(item);
        }
        self.records.push(b"]");
    }

    #[inline]
    fn quoted(&mut self, span: crate::lexer::Span) -> io::Result<()> {
        self.records
            .field_quoted(&self.src.as_bytes()[span.range()])
    }

    #[inline]
    fn vis(&mut self, vis: Vis) {
        match vis.get() {
            None => self.word("private"),
            Some(None) => self.word("public"),
            Some(Some(path)) => {
                self.records.push(b" restricted:");
                self.records.push_u32(path.index());
            }
        }
    }

    #[inline]
    fn opt_quoted(&mut self, span: OptSpan) -> io::Result<()> {
        match span.get() {
            Some(span) => self.quoted(span),
            None => {
                self.records.push(b" -");
                Ok(())
            }
        }
    }
}

fn write_node<W: Write>(
    records: &mut Records<'_, W>,
    src: &str,
    ast: &Ast,
    index: u32,
    node: &syntax::Node,
) -> io::Result<()> {
    records.push(b"node");
    records.field_u32(index);
    records.field_u32(node.span.lo);
    records.field_u32(node.span.hi);
    let mut w = Writer { records, src, ast };
    match node.kind {
        Kind::Literal(lit) => {
            w.tag("literal");
            w.records.field_u32(lit.0);
            w.records.end()?;
            w.records.push(b"value");
            w.records.field_u32(lit.0);
            w.records.push(b" ");
            return literals::record(w.records, node.span, ast.literal_value(src, lit));
        }
        // Only a transcribed `$crate` is spelled so: the local crate's root.
        Kind::Name if &src[node.span.range()] == "$crate" => w.tag("crate-root 0"),
        Kind::Name => {
            w.tag("name");
            w.quoted(node.span)?;
        }
        Kind::Path { absolute, segments } => {
            w.tag("path");
            w.flag(absolute);
            w.list(segments);
        }
        Kind::Group(child) => {
            w.tag("group");
            w.id(child);
        }
        Kind::Tuple(items) => {
            w.tag("tuple");
            w.list(items);
        }
        Kind::Array(items) => {
            w.tag("array");
            w.list(items);
        }
        Kind::Repeat { value, count } => {
            w.tag("repeat");
            w.id(value);
            w.id(count);
        }
        Kind::Unary { op, operand } => {
            w.tag("unary");
            w.word(op.name());
            w.id(operand);
        }
        Kind::Binary { op, left, right } => {
            w.tag("binary");
            w.word(op.spelling());
            w.id(left);
            w.id(right);
        }
        Kind::Range {
            inclusive,
            start,
            end,
        } => {
            w.tag("range");
            w.flag(inclusive);
            w.opt(start);
            w.opt(end);
        }
        Kind::Cast { value, ty } => {
            w.tag("cast");
            w.id(value);
            w.id(ty);
        }
        Kind::Call { callee, args } => {
            w.tag("call");
            w.id(callee);
            w.list(args);
        }
        Kind::MethodCall(method) => {
            let method = ast.method(method);
            w.tag("method-call");
            w.id(method.receiver);
            w.quoted(method.name)?;
            w.list(method.args);
        }
        Kind::Index { value, index } => {
            w.tag("index");
            w.id(value);
            w.id(index);
        }
        Kind::Field { value, name } => {
            w.tag("field");
            w.id(value);
            w.quoted(name)?;
        }
        Kind::Struct { path, fields, base } => {
            w.tag("struct");
            w.id(path);
            w.list(fields);
            w.opt(base);
        }
        Kind::FieldInit { name, value } => {
            w.tag("field-init");
            w.quoted(name)?;
            w.id(value);
        }
        Kind::Block {
            flavor,
            stmts,
            tail,
        } => {
            w.tag("block");
            w.word(flavor.name());
            w.list(stmts);
            w.opt(tail);
        }
        Kind::TryBlock(block) => {
            w.tag("try-block");
            w.id(block);
        }
        Kind::EmptyStatement => w.tag("empty-statement"),
        Kind::Statement { expr, .. } => {
            w.tag("statement");
            w.id(expr);
        }
        Kind::Let(stmt) => {
            let stmt = ast.let_stmt(stmt);
            w.tag(if stmt.super_let { "super-let" } else { "let" });
            w.id(stmt.pat);
            w.opt(stmt.ty);
            w.opt(stmt.init);
            w.opt(stmt.els);
        }
        Kind::LetCondition { pat, value } => {
            w.tag("let-condition");
            w.id(pat);
            w.id(value);
        }
        Kind::If { cond, then, els } => {
            w.tag("if");
            w.id(cond);
            w.id(then);
            w.opt(els);
        }
        Kind::Loop(body) => {
            w.tag("loop");
            w.id(body);
        }
        Kind::While { cond, body } => {
            w.tag("while");
            w.id(cond);
            w.id(body);
        }
        Kind::For { pat, iter, body } => {
            w.tag("for");
            w.id(pat);
            w.id(iter);
            w.id(body);
        }
        Kind::Label { label, body } => {
            w.tag("label");
            w.quoted(label)?;
            w.id(body);
        }
        Kind::Return(value) => {
            w.tag("return");
            w.opt(value);
        }
        Kind::Yield(value) => {
            w.tag("yield");
            w.opt(value);
        }
        Kind::Break { label, value } => {
            w.tag("break");
            w.opt_quoted(label)?;
            w.opt(value);
        }
        Kind::Continue(label) => {
            w.tag("continue");
            w.opt_quoted(label)?;
        }
        Kind::Match { scrutinee, arms } => {
            w.tag("match");
            w.id(scrutinee);
            w.list(arms);
        }
        Kind::Arm { pat, guard, body } => {
            w.tag("arm");
            w.id(pat);
            w.opt(guard);
            w.id(body);
        }
        Kind::Closure {
            is_move,
            is_async,
            is_static,
            params,
            ret,
            body,
        } => {
            w.tag(if is_static {
                "static-closure"
            } else {
                "closure"
            });
            w.flag(is_move);
            w.flag(is_async);
            w.list(params);
            w.opt(ret);
            w.id(body);
        }
        Kind::ConstClosure(closure) => {
            w.tag("const-closure");
            w.id(closure);
        }
        Kind::Parameter { pat, ty } => {
            w.tag("parameter");
            w.id(pat);
            w.opt(ty);
        }
        Kind::Macro { path, capture } => {
            w.tag("macro");
            w.id(path);
            w.records.field_u32(capture.0);
        }
        Kind::Binding {
            mutable,
            by_ref,
            name,
            sub,
        } => {
            w.tag("binding");
            w.flag(mutable);
            w.flag(by_ref);
            w.quoted(name)?;
            w.opt(sub);
        }
        Kind::Wildcard => w.tag("wildcard"),
        Kind::RestPattern => w.tag("rest-pattern"),
        Kind::InferType => w.tag("infer-type"),
        Kind::NeverType => w.tag("never-type"),
        Kind::Pattern {
            flavor,
            path,
            children,
        } => {
            w.tag("pattern");
            w.word(flavor.name());
            w.opt(path);
            w.list(children);
        }
        Kind::ReferencePattern { mutable, pat } => {
            w.tag("reference-pattern");
            w.flag(mutable);
            w.id(pat);
        }
        Kind::Type { flavor, children } => {
            w.tag("type");
            w.word(flavor.name());
            w.list(children);
        }
        Kind::Crate(items) => {
            w.tag("crate");
            w.list(items);
        }
        Kind::Item(item) => {
            w.tag("item");
            w.records.field_u32(item.0);
            w.records.end()?;
            return write_item(&mut w, item);
        }
        Kind::Attributed { first, end, owned } => {
            w.tag("attributed");
            w.records.field_u32(first);
            w.records.field_u32(end);
            w.id(owned);
        }
        Kind::DeferredLiteral(kind) => {
            w.tag("deferred-literal");
            w.word(crate::tokens::label(kind));
            w.quoted(node.span)?;
        }
        kind => write_node_rest(&mut w, kind)?,
    }
    w.records.end()
}

/// The type, generic, definition and pattern kinds of [`write_node`],
/// split off to keep each dispatch readable; inlined back into it.
#[inline(always)]
fn write_node_rest<W: Write>(w: &mut Writer<'_, '_, '_, W>, kind: Kind) -> io::Result<()> {
    let ast = w.ast;
    match kind {
        Kind::Applied {
            base, args, output, ..
        } => {
            w.tag("applied");
            w.id(base);
            w.list(args);
            w.opt(output);
        }
        Kind::Qualified {
            ty,
            trait_path,
            rest,
        } => {
            w.tag("qualified");
            w.id(ty);
            w.opt(trait_path);
            w.id(rest);
        }
        Kind::Constraint { target, eq, bounds } => {
            w.tag("constraint");
            w.id(target);
            w.opt(eq);
            w.list(bounds);
        }
        Kind::Bound {
            maybe,
            binders,
            value,
            ..
        } => {
            w.tag("bound");
            w.flag(maybe);
            w.list(binders);
            w.id(value);
        }
        Kind::Generic(generic) => {
            let generic = ast.generic(generic);
            w.tag("generic");
            w.word(generic.kind.name());
            w.quoted(generic.name)?;
            w.opt(generic.ty);
            w.list(generic.bounds);
            w.opt(generic.default);
        }
        Kind::Where {
            binders,
            subject,
            bounds,
            ..
        } => {
            w.tag("where");
            w.list(binders);
            w.id(subject);
            w.list(bounds);
        }
        Kind::FunctionType(ty) => {
            let ty = ast.fn_type(ty);
            w.tag("function-type");
            w.flag(ty.is_unsafe);
            w.opt(ty.abi);
            w.list(ty.binders);
            w.list(ty.params);
            w.opt(ty.result);
        }
        Kind::TraitType { is_impl, bounds } => {
            w.tag("trait-type");
            w.flag(is_impl);
            w.list(bounds);
        }
        Kind::PreciseCapture(names) => {
            w.tag("precise-capture");
            w.list(names);
        }
        Kind::FieldDef(field) => {
            let field = ast.field(field);
            w.tag("field-definition");
            w.opt_quoted(field.name)?;
            w.vis(field.vis);
            w.id(field.ty);
        }
        Kind::Variant(variant) => {
            let variant = ast.variant(variant);
            w.tag("variant");
            w.quoted(variant.name)?;
            w.word(variant.shape.name());
            w.list(variant.fields);
            w.opt(variant.discriminant);
        }
        Kind::UseTree(tree) => {
            let tree = ast.use_tree(tree);
            w.tag("use-tree");
            w.opt(tree.prefix);
            w.list(tree.children);
            w.flag(tree.glob);
            w.opt_quoted(tree.alias)?;
        }
        Kind::StructPattern { path, fields, rest } => {
            w.tag("struct-pattern");
            w.id(path);
            w.list(fields);
            w.flag(rest);
        }
        Kind::PatternField { name, pat } => {
            w.tag("pattern-field");
            w.quoted(name)?;
            w.id(pat);
        }
        Kind::PatternRange {
            start,
            end,
            inclusive,
        } => {
            w.tag("pattern-range");
            w.opt(start);
            w.opt(end);
            w.flag(inclusive);
        }
        Kind::Receiver { mutable, lifetime } => {
            w.tag("receiver");
            w.flag(mutable);
            w.quoted(lifetime)?;
        }
        Kind::GenericMethodCall {
            receiver,
            method,
            args,
        } => {
            w.tag("generic-method-call");
            w.id(receiver);
            w.id(method);
            w.list(args);
        }
        Kind::MethodName { name } => {
            w.tag("name");
            w.quoted(name)?;
        }
        Kind::Variadic => w.tag("variadic"),
        Kind::Expansion { items, tail } => {
            w.tag("expansion");
            w.list(items);
            w.records.push(b" tail=");
            match tail {
                Some(tail) => w.records.push_u32(tail.index()),
                None => w.records.push(b"-"),
            }
        }
        _ => unreachable!("write_node writes the expression and statement kinds"),
    }
    Ok(())
}

/// The `item` record after an item node.
fn write_item<W: Write>(w: &mut Writer<'_, '_, '_, W>, id: syntax::ItemId) -> io::Result<()> {
    let ast = w.ast;
    let item = ast.item(id);
    w.records.push(b"item");
    w.records.field_u32(id.0);
    if let Some(modifier) = ast.item_modifier(id) {
        w.word(modifier.kind.name());
        w.records.field_u32(modifier.keyword.lo);
        w.records.field_u32(modifier.keyword.hi);
    }
    w.opt_quoted(item.name)?;
    w.vis(item.vis);
    w.list(item.generics);
    w.list(item.where_clause);
    match item.kind {
        ItemKind::Function(sig) => {
            w.word("function");
            w.flag(sig.is_const);
            w.flag(sig.is_async);
            w.flag(sig.safety == syntax::Safety::Unsafe);
            w.flag(sig.safety == syntax::Safety::Safe);
            w.opt(sig.abi);
            w.list(sig.params);
            w.opt(sig.result);
            w.opt(sig.body);
        }
        ItemKind::Struct { shape, fields } => {
            w.word("struct");
            w.word(shape.name());
            w.list(fields);
        }
        ItemKind::Enum { variants } => {
            w.word("enum");
            w.list(variants);
        }
        ItemKind::Union { fields } => {
            w.word("union");
            w.list(fields);
        }
        ItemKind::Trait {
            is_alias: true,
            bounds,
            ..
        } => {
            w.word("trait-alias");
            w.list(bounds);
        }
        ItemKind::Trait {
            is_unsafe,
            bounds,
            items,
            ..
        } => {
            w.word("trait");
            w.flag(is_unsafe);
            w.list(bounds);
            w.list(items);
        }
        ItemKind::Impl {
            is_unsafe,
            negative,
            trait_path,
            ty,
            items,
            ..
        } => {
            w.word("impl");
            w.flag(is_unsafe);
            w.flag(negative);
            w.opt(trait_path);
            w.id(ty);
            w.list(items);
        }
        ItemKind::Const { ty, value } => {
            w.word("const");
            w.id(ty);
            w.opt(value);
        }
        ItemKind::Static {
            mutable, ty, value, ..
        } => {
            w.word("static");
            w.flag(mutable);
            w.id(ty);
            w.opt(value);
        }
        ItemKind::TypeAlias { bounds, ty } => {
            w.word("type-alias");
            w.list(bounds);
            w.opt(ty);
        }
        ItemKind::Module { items } => {
            w.word("module");
            match items {
                Some(items) => w.list(items),
                None => w.word("external"),
            }
        }
        ItemKind::Use(tree) => {
            w.word("use");
            w.id(tree);
        }
        ItemKind::ExternCrate { alias } => {
            w.word("extern-crate");
            w.opt_quoted(alias)?;
        }
        ItemKind::ExternBlock {
            is_unsafe,
            abi,
            items,
        } => {
            w.word("extern-block");
            w.flag(is_unsafe);
            w.opt(abi);
            w.list(items);
        }
        ItemKind::MacroRules(capture) => {
            w.word("macro-rules");
            w.records.field_u32(capture.0);
        }
        ItemKind::MacroDef { params, body } => {
            w.word("macro-def");
            w.records.field_u32(params.map_or(u32::MAX, |c| c.0));
            w.records.field_u32(body.0);
        }
        ItemKind::MacroInvocation(call) => {
            w.word("macro-invocation");
            w.id(call);
        }
        ItemKind::ForeignType { .. } => w.word("foreign-type"),
    }
    w.records.end()
}
