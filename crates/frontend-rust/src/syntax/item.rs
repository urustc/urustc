//! Items: the crate root, item dispatch, visibility, functions and
//! parameters, structs, enums, unions, traits, implementations, constants,
//! statics, type aliases, modules, use trees, extern crates and blocks,
//! and macro definitions and invocations.
//!
//! Item kinds follow rustc 1.98's `parse_item_kind`. Qualifiers are read
//! incrementally, so the three-token cursor decides `unsafe extern "C" {`
//! against `unsafe extern "C" fn` after consuming `unsafe`. The owner of
//! an item list decides which kinds it admits and whether a definition is
//! required, allowed or forbidden. A kind it does not admit is an error at
//! the token after the item; a definition it requires or forbids is one
//! only where configuration keeps the item ([`Unfit`]).

use super::attrs::Attrs;
use super::cursor::{Cursor, Tok};
use super::error::{ErrorKind, ParseError};
use super::expr::Outer;
use super::parser::{PResult, Parser};
use super::path::PathStyle;
use super::{
    Ast, BlockFlavor, FieldDef, FnSig, Item, ItemKind, ItemModifier, Kind, ListId, ModifierKind,
    NodeId, OptSpan, Safety, Shape, Unfit, UseTree, VariantDef, Vis,
};
use crate::lexer::{Keyword, Punct, Span, TokenKind};

/// The syntax that owns an item list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemOwner {
    /// The crate root or an inline module.
    Module,
    /// A block's statements.
    Block,
    Trait,
    Impl,
    /// An external block.
    Extern,
    /// An `item` macro fragment. rustc checks the owner once the
    /// fragment is installed, so the position that installs it does.
    Fragment,
}

/// What starts a function parameter.
enum SelfParam {
    /// A self parameter.
    Receiver(NodeId),
    /// A pattern that began like one, `&mut self::X`.
    Pattern(NodeId),
    /// Neither; the parameter is a pattern.
    No,
}

/// The qualifiers before `fn`.
#[derive(Clone, Copy, Debug, Default)]
struct FnFront {
    is_const: bool,
    is_async: bool,
    safety: Option<Safety>,
    is_extern: bool,
    abi: Option<NodeId>,
}

impl<'src> Parser<'src> {
    /// The crate of the input's inner attributes alone, without an item.
    pub(super) fn crate_head(mut self) -> PResult<Ast> {
        let inner = self.inner_attributes()?;
        let mark = self.mark();
        Ok(self.finish_crate(inner, mark))
    }

    /// Goes on in the text that was appended to the input, if any: whether
    /// there is some.
    fn next_part(&mut self) -> bool {
        let Some((whole, edition)) = self.appended.take() else {
            return false;
        };
        self.cursor = Cursor::at(whole, self.src.len());
        self.cursor.set_edition(edition);
        self.src = whole;
        true
    }

    /// Parses the whole input as a crate: inner attributes, then items.
    pub fn crate_root(mut self) -> PResult<Ast> {
        let inner = self.inner_attributes()?;
        let mark = self.mark();
        loop {
            let attrs = self.outer_attributes()?;
            let tok = self.tok()?;
            if tok.is_eof() {
                if !attrs.is_empty() {
                    return Err(self.error_at(tok, ErrorKind::ExpectedItem));
                }
                if self.next_part() {
                    continue;
                }
                break;
            }
            let item = self.item(ItemOwner::Module, attrs)?;
            self.push_item(item);
        }
        Ok(self.finish_crate(inner, mark))
    }

    /// The crate of inner attributes `inner` and the items since `mark`.
    fn finish_crate(mut self, inner: Attrs, mark: usize) -> Ast {
        let items = self.finish_list(mark);
        let hi = self.prev_hi();
        let krate = self.node_span(Span { lo: 0, hi }, Kind::Crate(items));
        let root = self.attributed(inner, 0, krate);
        self.finish_attributes();
        self.ast.root = Some(root);
        self.ast
    }

    /// The items of a `{ ... }` body after its inner attributes, through
    /// the closing brace.
    fn item_body(&mut self, owner: ItemOwner) -> PResult<ListId> {
        let mark = self.mark();
        loop {
            let attrs = self.outer_attributes()?;
            let tok = self.tok()?;
            if tok.is(Punct::CloseBrace) || tok.is_eof() {
                if !attrs.is_empty() {
                    return Err(self.error_at(tok, ErrorKind::ExpectedItem));
                }
                self.expect(Punct::CloseBrace)?;
                break;
            }
            let item = self.item(owner, attrs)?;
            self.push_item(item);
        }
        Ok(self.finish_list(mark))
    }

    /// One item owned by `owner`, after its outer attributes.
    pub(super) fn item(&mut self, owner: ItemOwner, attrs: Attrs) -> PResult<NodeId> {
        let tok = self.tok()?;
        if tok.kind == Some(TokenKind::Opaque)
            && self
                .opaque_at(tok)
                .is_some_and(|found| found.fragment == super::Fragment::Item)
        {
            return self.opaque_item(owner, attrs, tok);
        }
        self.enter()?;
        let start = self.next_id();
        let lo = self.tok()?.span.lo;
        let vis = self.visibility(false)?;
        let modifier = self.item_modifier()?;
        let mut inner = Attrs::NONE;
        self.trait_item = owner == ItemOwner::Trait;
        let item = self.item_kind(owner, vis, &mut inner)?;
        self.check_item(lo, &item, modifier)?;
        let unfit = self.check_owner(owner, &item, attrs)?;
        let id = self.ast.push_item(item);
        if let Some((kind, keyword)) = modifier {
            self.ast.item_modifiers.push(ItemModifier {
                item: id,
                kind,
                keyword,
            });
        }
        let node = self.node(lo, Kind::Item(id));
        if let Some(kind) = unfit {
            let offset = self.tok()?.span.lo;
            self.ast.unfit.push(Unfit {
                node: node.index(),
                offset,
                kind,
                late: false,
            });
        }
        let node = self.attributed_both(attrs, inner, start, node);
        self.leave();
        Ok(node)
    }

    /// The checks rustc's parser makes once an item's kind is parsed, in
    /// its order: a macro takes no visibility (reported at the visibility,
    /// which starts the item at `lo`), an inherent impl takes no `unsafe`,
    /// `!` or `default` (at its type), and only functions, impls,
    /// constants and type aliases consume a `default` or `final` modifier
    /// (at the keyword).
    #[inline(always)]
    fn check_item(
        &self,
        lo: u32,
        item: &Item,
        modifier: Option<(ModifierKind, Span)>,
    ) -> PResult<()> {
        let plain = modifier.is_none()
            && !matches!(
                item.kind,
                ItemKind::MacroInvocation(_) | ItemKind::MacroRules(_) | ItemKind::Impl { .. }
            );
        if plain {
            return Ok(());
        }
        self.check_item_rules(lo, item, modifier)
    }

    #[cold]
    #[inline(never)]
    fn check_item_rules(
        &self,
        lo: u32,
        item: &Item,
        modifier: Option<(ModifierKind, Span)>,
    ) -> PResult<()> {
        use ItemKind::*;
        if matches!(item.kind, MacroInvocation(_) | MacroRules(_)) && item.vis != Vis::PRIVATE {
            return Err(ParseError::new(lo, ErrorKind::MacroVisibility));
        }
        // An `unsafe` or negative inherent impl is trait selection's
        // header rule (the course reference rejects it at the impl, not
        // here).
        if let Impl {
            trait_path: None,
            ty,
            ..
        } = item.kind
            && matches!(modifier, Some((ModifierKind::Default, _)))
        {
            return Err(ParseError::new(
                self.lo(ty),
                ErrorKind::InherentImplModifier,
            ));
        }
        if let Some((_, keyword)) = modifier
            && !matches!(
                item.kind,
                Function(_) | Impl { .. } | Const { .. } | TypeAlias { .. } | ForeignType { .. }
            )
        {
            return Err(ParseError::new(keyword.lo, ErrorKind::ModifierNotPermitted));
        }
        Ok(())
    }

    /// The opaque `item` fragment at `tok`, installed in `owner` after the
    /// outer attributes `attrs`, which rustc prepends to the fragment's.
    #[cold]
    #[inline(never)]
    fn opaque_item(
        &mut self,
        owner: ItemOwner,
        attrs: Attrs,
        tok: super::cursor::Tok,
    ) -> PResult<NodeId> {
        let start = self.next_id();
        let id = self.install_opaque(tok)?;
        let mut node = id;
        while let Kind::Attributed { owned, .. } = self.kind(node) {
            node = owned;
        }
        if let Kind::Item(item) = self.kind(node) {
            let item = *self.ast.item(item);
            if let Some(kind) = self.check_owner(owner, &item, attrs)? {
                self.ast.unfit.push(Unfit {
                    node: node.index(),
                    offset: self.lo(node),
                    kind,
                    late: true,
                });
            }
        }
        Ok(self.attributed(attrs, start, id))
    }

    /// Checks that `owner` admits the item, an error at the token after
    /// it, and returns what `owner`'s definition rule refuses about it,
    /// which is an error only where configuration keeps the item. A
    /// module's function whose outer attributes name `rustc_intrinsic`
    /// (directly or in a `cfg_attr`) may omit its body: an intrinsic
    /// declaration ([`crate::sysroot::intrinsics`] binds it).
    fn check_owner(
        &mut self,
        owner: ItemOwner,
        item: &Item,
        attrs: Attrs,
    ) -> PResult<Option<ErrorKind>> {
        use ItemKind::*;
        let permitted = match owner {
            ItemOwner::Fragment => return Ok(None),
            ItemOwner::Module | ItemOwner::Block => !matches!(item.kind, ForeignType { .. }),
            ItemOwner::Trait | ItemOwner::Impl => {
                matches!(
                    item.kind,
                    Function(_) | Const { .. } | TypeAlias { .. } | MacroInvocation(_)
                )
            }
            ItemOwner::Extern => matches!(
                item.kind,
                Function(_) | Static { .. } | ForeignType { .. } | MacroInvocation(_)
            ),
        };
        if !permitted {
            let tok = self.tok()?;
            return Err(self.error_at(tok, ErrorKind::ItemNotPermitted));
        }
        let defined = match item.kind {
            Function(sig) => sig.body.is_some(),
            Const { value, .. } | Static { value, .. } => value.is_some(),
            TypeAlias { ty, .. } => ty.is_some(),
            ForeignType { .. } => return Ok(self.foreign_type.take()),
            _ => return Ok(None),
        };
        Ok(match owner {
            ItemOwner::Extern if defined => Some(ErrorKind::ExternalDefinition),
            ItemOwner::Module if matches!(item.kind, Function(_)) => (!defined
                && !self.names_intrinsic(attrs))
            .then_some(ErrorKind::ItemRequiresDefinition),
            ItemOwner::Module | ItemOwner::Block | ItemOwner::Impl if !defined => {
                Some(ErrorKind::ItemRequiresDefinition)
            }
            _ => None,
        })
    }

    /// `default` (before another non-raw identifier other than `as`) or
    /// `final`, with its keyword span.
    fn item_modifier(&mut self) -> PResult<Option<(ModifierKind, Span)>> {
        let tok = self.tok()?;
        if tok.is_kw(Keyword::Final) {
            self.bump()?;
            return Ok(Some((ModifierKind::Final, tok.span)));
        }
        if tok.kind == Some(TokenKind::Ident)
            && tok.kw.is_none()
            && self.spelling(tok) == b"default"
        {
            let next = self.peek(1)?;
            if next.kind == Some(TokenKind::Ident) && !next.is_kw(Keyword::As) {
                self.bump()?;
                return Ok(Some((ModifierKind::Default, tok.span)));
            }
        }
        Ok(None)
    }

    /// Whether one of the outer attribute captures `attrs` is the word
    /// attribute `rustc_intrinsic`, written directly or as a `cfg_attr`
    /// item (not a documentation comment, a string or a lint name).
    #[cold]
    fn names_intrinsic(&self, attrs: Attrs) -> bool {
        const WORD: &str = "rustc_intrinsic";
        (attrs.first..attrs.end).any(|at| {
            let span = self.ast.attr_captures[at as usize].span;
            let text = &self.src[span.lo as usize..span.hi as usize];
            let Some(body) = text
                .strip_prefix('#')
                .map(|t| t.trim_start().trim_start_matches('[').trim_start())
            else {
                return false;
            };
            let conditional = body.starts_with("cfg_attr");
            text.match_indices(WORD).any(|(i, _)| {
                let before = text[..i].trim_end().as_bytes().last().copied();
                let after = text[i + WORD.len()..]
                    .trim_start()
                    .as_bytes()
                    .first()
                    .copied();
                let first = before == Some(b'[') && after == Some(b']');
                first || (conditional && before == Some(b',') && matches!(after, Some(b',' | b')')))
            })
        })
    }

    /// Whether `tok` is the contextual keyword `word`.
    pub(super) fn is_word(&self, tok: Tok, word: &[u8]) -> bool {
        tok.kind == Some(TokenKind::Ident) && tok.kw.is_none() && self.spelling(tok) == word
    }

    /// A name, or "expected identifier".
    pub(super) fn ident(&mut self) -> PResult<Span> {
        let tok = self.tok()?;
        if !tok.is_name() {
            return Err(self.error_at(tok, ErrorKind::ExpectedIdentifier));
        }
        self.bump()?;
        Ok(tok.span)
    }

    /// The kind and header of the item at the current token, after its
    /// visibility and modifier. Inner attributes of a module, trait, impl
    /// or external block body are recorded in `inner`.
    fn item_kind(&mut self, owner: ItemOwner, vis: Vis, inner: &mut Attrs) -> PResult<Item> {
        let tok = self.tok()?;
        let next = self.peek(1)?;
        let mut item = Item {
            name: OptSpan::NONE,
            vis,
            generics: ListId::EMPTY,
            where_clause: ListId::EMPTY,
            kind: ItemKind::Module { items: None },
        };
        if tok.is_kw(Keyword::Use) {
            self.bump()?;
            let tree = self.use_tree()?;
            self.expect(Punct::Semi)?;
            item.kind = ItemKind::Use(tree);
            return Ok(item);
        }
        if tok.is_kw(Keyword::Unsafe) && next.is_kw(Keyword::Extern) {
            self.bump()?;
            if self.at_foreign_block()? {
                return self.extern_block(item, true, inner);
            }
            let front = FnFront {
                safety: Some(Safety::Unsafe),
                ..FnFront::default()
            };
            return self.function(item, front);
        }
        // `impl(crate|self|super|in PATH) [const] [unsafe] [auto] trait`
        // (rustc's `check_trait_front_matter`, `impl_restriction`).
        if tok.is_kw(Keyword::Impl) && next.is(Punct::OpenParen) && self.at_impl_restriction()? {
            return self.trait_item(item, inner);
        }
        // `const [unsafe] [auto] trait` and `const [unsafe] impl` (rustc's
        // `check_trait_front_matter` and `check_impl_frontmatter`, which
        // precede the function front matter).
        if tok.is_kw(Keyword::Const) {
            let mut at = 1;
            if self.peek(at)?.is_kw(Keyword::Unsafe) {
                at += 1;
            }
            let after = self.peek(at)?;
            if after.is_kw(Keyword::Impl) {
                return self.impl_item(item, inner);
            }
            if self.is_word(after, b"auto") {
                at += 1;
            }
            if self.peek(at)?.is_kw(Keyword::Trait) {
                return self.trait_item(item, inner);
            }
        }
        if self.at_fn_front()? {
            return self.function(item, FnFront::default());
        }
        if tok.is_kw(Keyword::Extern) {
            if next.is_kw(Keyword::Crate) {
                return self.extern_crate(item);
            }
            return self.extern_block(item, false, inner);
        }
        // Only an external block accepts a static's qualifier, which
        // typing checks.
        let safety_word = tok.is_kw(Keyword::Unsafe) || self.is_word(tok, b"safe");
        if tok.is_kw(Keyword::Static) || (safety_word && next.is_kw(Keyword::Static)) {
            let safety = if tok.is_kw(Keyword::Unsafe) {
                Safety::Unsafe
            } else if tok.is_kw(Keyword::Static) {
                Safety::Default
            } else {
                Safety::Safe
            };
            if safety != Safety::Default {
                self.bump()?;
            }
            return self.static_item(item, safety);
        }
        if tok.is_kw(Keyword::Const) {
            return self.const_item(item);
        }
        let auto = self.is_word(tok, b"auto") && next.is_kw(Keyword::Trait);
        if tok.is_kw(Keyword::Trait)
            || auto
            || (tok.is_kw(Keyword::Unsafe)
                && (next.is_kw(Keyword::Trait)
                    || (self.is_word(next, b"auto") && self.peek(2)?.is_kw(Keyword::Trait))))
        {
            return self.trait_item(item, inner);
        }
        if tok.is_kw(Keyword::Impl) || (tok.is_kw(Keyword::Unsafe) && next.is_kw(Keyword::Impl)) {
            return self.impl_item(item, inner);
        }
        if tok.is_kw(Keyword::Type) {
            return self.type_item(item, owner);
        }
        if tok.is_kw(Keyword::Enum) {
            return self.enum_item(item);
        }
        if tok.is_kw(Keyword::Struct) {
            return self.struct_item(item);
        }
        if self.is_word(tok, b"union") && next.is_name() {
            return self.union_item(item);
        }
        if tok.is_kw(Keyword::Mod) {
            return self.module(item, inner);
        }
        if self.is_word(tok, b"macro_rules") && next.is(Punct::Not) {
            return self.macro_rules(item);
        }
        if tok.is_kw(Keyword::Macro) && next.is_name() {
            return self.macro_def(item);
        }
        if tok.is_kw(Keyword::Unsafe) || tok.is_kw(Keyword::Async) {
            return Err(self.error_at(next, ErrorKind::ItemQualifier));
        }
        // Anything else must be a macro invocation.
        let lo = tok.span.lo;
        let path = self.path_with(PathStyle::Mod)?;
        let bang = self.tok()?;
        if !bang.is(Punct::Not) {
            return Err(self.error_at(bang, ErrorKind::ExpectedPunctuation));
        }
        let call = self.macro_after_path(lo, path)?;
        let capture = match self.kind(call) {
            Kind::Macro { capture, .. } => capture,
            _ => unreachable!("a macro invocation node"),
        };
        if self.ast.capture(capture).delim() != crate::tree::Delim::Brace {
            self.expect(Punct::Semi)?;
        }
        item.kind = ItemKind::MacroInvocation(call);
        Ok(item)
    }

    /// Whether a function starts at the current token: `fn`, or a
    /// qualifier followed by `fn` or another reserved qualifier, or
    /// `extern "ABI" fn` (rustc's `check_fn_front_matter`).
    fn at_fn_front(&mut self) -> PResult<bool> {
        let tok = self.tok()?;
        if tok.is_kw(Keyword::Fn) {
            return Ok(true);
        }
        let qualifier = |t: &Tok| {
            t.is_kw(Keyword::Const)
                || t.is_kw(Keyword::Async)
                || t.is_kw(Keyword::Unsafe)
                || t.is_kw(Keyword::Extern)
        };
        let next = self.peek(1)?;
        if tok.is_kw(Keyword::Extern) && self.at_abi_ahead(&next) {
            return Ok(self.peek(2)?.is_kw(Keyword::Fn));
        }
        if !(qualifier(&tok) || self.is_word(tok, b"safe")) {
            return Ok(false);
        }
        if next.is_kw(Keyword::Fn) {
            return Ok(true);
        }
        if !qualifier(&next) {
            return Ok(false);
        }
        // `async gen {` and `unsafe extern {` are not functions; the
        // latter is decided after consuming `unsafe`.
        Ok(true)
    }

    fn at_abi_ahead(&self, tok: &Tok) -> bool {
        matches!(tok.kind, Some(TokenKind::Str | TokenKind::RawStr))
    }

    /// At `extern` after `unsafe`: whether an external block follows
    /// (`extern {` or `extern "ABI" {`).
    fn at_foreign_block(&mut self) -> PResult<bool> {
        let next = self.peek(1)?;
        if next.is(Punct::OpenBrace) {
            return Ok(true);
        }
        Ok(self.at_abi_ahead(&next) && self.peek(2)?.is(Punct::OpenBrace))
    }

    /// `pub`, `pub(crate)`, `pub(self)`, `pub(super)` or `pub(in PATH)`.
    /// In a tuple field, `pub` before another parenthesis leaves it as the
    /// field's type.
    pub(super) fn visibility(&mut self, tuple_field: bool) -> PResult<Vis> {
        let tok = self.tok()?;
        if tok.kind == Some(TokenKind::Opaque)
            && self
                .opaque_at(tok)
                .is_some_and(|found| found.fragment == super::Fragment::Vis)
        {
            return self.install_opaque_vis(tok);
        }
        if !self.tok()?.is_kw(Keyword::Pub) {
            return Ok(Vis::PRIVATE);
        }
        self.bump()?;
        if !self.at(Punct::OpenParen)? {
            return Ok(Vis::PUBLIC);
        }
        let next = self.peek(1)?;
        if next.is_kw(Keyword::In) {
            self.bump()?;
            self.bump()?;
            let path = self.path_with(PathStyle::Mod)?;
            self.expect(Punct::CloseParen)?;
            return Ok(Vis::restricted(path));
        }
        if (next.is_kw(Keyword::Crate)
            || next.is_kw(Keyword::SelfLower)
            || next.is_kw(Keyword::Super))
            && self.peek(2)?.is(Punct::CloseParen)
        {
            self.bump()?;
            self.bump()?;
            let name = self.node_span(next.span, Kind::Name);
            self.bump()?;
            return Ok(Vis::restricted(name));
        }
        if tuple_field {
            return Ok(Vis::PUBLIC);
        }
        self.bump()?;
        if !(next.is_path_segment() || next.is(Punct::PathSep)) {
            return Err(self.error_at(next, ErrorKind::VisibilityRestriction));
        }
        self.path_with(PathStyle::Mod)?;
        let tok = self.tok()?;
        Err(self.error_at(tok, ErrorKind::VisibilityIn))
    }

    // ----- functions --------------------------------------------------------

    /// `[const] [async] [unsafe|safe] [extern [ABI]] fn NAME ...`; `front`
    /// holds qualifiers already consumed.
    fn function(&mut self, mut item: Item, mut front: FnFront) -> PResult<Item> {
        // Edition 2015 trait functions take anonymous parameters (rustc's
        // `parse_fn_params` with `req_name` false before 2018).
        let anonymous = self.trait_item && self.cursor.idents_2015();
        if front.safety.is_none() {
            front.is_const = self.eat_kw(Keyword::Const)?;
            front.is_async = self.eat_kw(Keyword::Async)?;
            if self.eat_kw(Keyword::Unsafe)? {
                front.safety = Some(Safety::Unsafe);
            } else {
                let tok = self.tok()?;
                if self.is_word(tok, b"safe") {
                    self.bump()?;
                    front.safety = Some(Safety::Safe);
                }
            }
        }
        if self.eat_kw(Keyword::Extern)? {
            front.is_extern = true;
            if self.at_abi()? {
                front.abi = Some(self.literal()?);
            }
        }
        let tok = self.tok()?;
        if !tok.is_kw(Keyword::Fn) {
            return Err(self.error_at(tok, ErrorKind::ItemQualifier));
        }
        self.bump()?;
        item.name = OptSpan::some(self.ident()?);
        item.generics = self.opt_generic_params()?;
        let params = self.fn_params(anonymous)?;
        let result = if self.eat(Punct::RArrow)? {
            Some(self.ty()?)
        } else {
            None
        };
        item.where_clause = self.opt_where_clause()?;
        let tok = self.tok()?;
        let body = if tok.is(Punct::Semi) {
            self.bump()?;
            None
        } else if tok.is(Punct::OpenBrace) || self.is_opaque_block(&tok) {
            Some(self.block(tok.span.lo, BlockFlavor::Plain, Outer::NONE)?)
        } else {
            let kind = match tok.kind {
                Some(TokenKind::Opaque) => ErrorKind::OpaqueFragment,
                _ => ErrorKind::ExpectedPunctuation,
            };
            return Err(self.error_at(tok, kind));
        };
        item.kind = ItemKind::Function(FnSig {
            is_const: front.is_const,
            is_async: front.is_async,
            safety: front.safety.unwrap_or(Safety::Default),
            is_extern: front.is_extern,
            abi: front.abi,
            params,
            result,
            body,
        });
        Ok(item)
    }

    /// `(PARAM, ...)`: patterns with types, self parameters and a final
    /// C-variadic `...`; with `anonymous`, also bare types.
    fn fn_params(&mut self, anonymous: bool) -> PResult<ListId> {
        self.expect(Punct::OpenParen)?;
        let mark = self.mark();
        let mut first = true;
        let mut attributed = false;
        loop {
            if self.eat(Punct::CloseParen)? {
                break;
            }
            let attrs = self.outer_attributes()?;
            attributed |= attrs.has_captures();
            let start = self.next_id();
            let (param, variadic) = self.fn_param(first, anonymous)?;
            first = false;
            let param = self.attributed(attrs, start, param);
            self.push_item(param);
            if variadic {
                self.eat(Punct::Comma)?;
                self.expect(Punct::CloseParen)?;
                break;
            }
            if !self.eat(Punct::Comma)? {
                self.expect(Punct::CloseParen)?;
                break;
            }
        }
        let list = self.finish_list(mark);
        if attributed {
            self.ast.note_attributed_params(list);
        }
        Ok(list)
    }

    /// One parameter, and whether it is variadic. A self parameter must
    /// be `first` (rustc's `recover_bad_self_param`).
    fn fn_param(&mut self, first: bool, anonymous: bool) -> PResult<(NodeId, bool)> {
        let tok = self.tok()?;
        let lo = tok.span.lo;
        if tok.is(Punct::DotDotDot) {
            self.bump()?;
            return Ok((self.node(lo, Kind::Variadic), true));
        }
        if anonymous && !self.at_self_param()? && !self.is_named_param()? {
            return self.anonymous_param(lo);
        }
        let pat = match self.self_param()? {
            SelfParam::Receiver(param) => {
                if !first {
                    return Err(ParseError::new(lo, ErrorKind::SelfParamNotFirst));
                }
                return Ok((param, false));
            }
            SelfParam::Pattern(pat) => pat,
            SelfParam::No => self.pattern_single()?,
        };
        if !self.eat(Punct::Colon)? {
            let tok = self.tok()?;
            return Err(self.error_at(tok, ErrorKind::ParamRequiresType));
        }
        if self.at(Punct::DotDotDot)? {
            self.bump()?;
            let variadic = self.node(lo, Kind::Variadic);
            let param = self.node(
                lo,
                Kind::Parameter {
                    pat,
                    ty: Some(variadic),
                },
            );
            return Ok((param, true));
        }
        let ty = self.ty()?;
        Ok((self.node(lo, Kind::Parameter { pat, ty: Some(ty) }), false))
    }

    /// Whether a parameter is `[&|&&|mut] NAME:` (rustc's
    /// `is_named_param`): a keyword is a name.
    fn is_named_param(&mut self) -> PResult<bool> {
        let tok = self.tok()?;
        let at =
            usize::from(tok.is(Punct::And) || tok.is(Punct::AndAnd) || tok.is_kw(Keyword::Mut));
        let name = self.peek(at)?;
        let named = matches!(name.kind, Some(TokenKind::Ident | TokenKind::RawIdent));
        Ok(named && self.peek(at + 1)?.is(Punct::Colon))
    }

    /// Whether a self parameter starts here: `self`, `mut self`, `&self`,
    /// `&mut self`, `&'a self` or `&'a mut self`.
    fn at_self_param(&mut self) -> PResult<bool> {
        let is_self = |t: &Tok| t.is_kw(Keyword::SelfLower);
        let tok = self.tok()?;
        let mut at = usize::from(tok.is(Punct::And));
        if at == 1 && self.peek(1)?.is_lifetime() {
            at = 2;
        }
        if self.peek(at)?.is_kw(Keyword::Mut) {
            at += 1;
        }
        let name = self.peek(at)?;
        Ok(is_self(&name) && !self.peek(at + 1)?.is(Punct::PathSep))
    }

    /// An anonymous parameter: its type, under a `_` pattern that
    /// [`super::Ast::anonymous_params`] records.
    fn anonymous_param(&mut self, lo: u32) -> PResult<(NodeId, bool)> {
        if self.at(Punct::DotDotDot)? {
            self.bump()?;
            return Ok((self.node(lo, Kind::Variadic), true));
        }
        let ty = self.ty()?;
        let pat = self.node(lo, Kind::Wildcard);
        let param = self.node(lo, Kind::Parameter { pat, ty: Some(ty) });
        self.ast.anonymous_params.push(param.index());
        Ok((param, false))
    }

    /// `self`, `mut self`, `self: TYPE`, `&self`, `&mut self`, `&'a self`
    /// and `&'a mut self`, when one starts here (rustc's
    /// `parse_self_param`). Telling `&mut self` from the pattern
    /// `&mut self::X` takes a fourth token, so `&` is consumed first and
    /// such a pattern is parsed here.
    fn self_param(&mut self) -> PResult<SelfParam> {
        let tok = self.tok()?;
        let lo = tok.span.lo;
        let is_self = |t: &Tok| t.is_kw(Keyword::SelfLower);
        let next = self.peek(1)?;
        let typed = (is_self(&tok) && !next.is(Punct::PathSep))
            || (tok.is_kw(Keyword::Mut) && is_self(&next) && !self.peek(2)?.is(Punct::PathSep));
        let pat = if typed {
            let mutable = tok.is_kw(Keyword::Mut);
            if mutable {
                self.bump()?;
            }
            let name = self.bump()?.span;
            self.binding_node(lo, mutable, name)
        } else if tok.is(Punct::And) {
            let after = self.peek(2)?;
            if is_self(&next) && !after.is(Punct::PathSep) {
                self.bump()?;
                self.bump()?;
                let binding = self.binding_node(next.span.lo, false, next.span);
                self.node(
                    lo,
                    Kind::ReferencePattern {
                        mutable: false,
                        pat: binding,
                    },
                )
            } else if next.is_kw(Keyword::Mut) && is_self(&after) {
                self.bump()?;
                if self.peek(2)?.is(Punct::PathSep) {
                    self.bump()?;
                    return Ok(SelfParam::Pattern(self.reference_pattern_after(lo, true)?));
                }
                self.bump()?;
                self.bump()?;
                let binding = self.binding_node(after.span.lo, false, after.span);
                self.node(
                    lo,
                    Kind::ReferencePattern {
                        mutable: true,
                        pat: binding,
                    },
                )
            } else if next.is_lifetime() {
                self.bump()?;
                self.check_lifetime(next, false)?;
                self.bump()?;
                let mutable = self.eat_kw(Keyword::Mut)?;
                let name = self.tok()?;
                if !is_self(&name) {
                    return Err(self.error_at(name, ErrorKind::ExpectedPathSegment));
                }
                self.bump()?;
                self.node(
                    lo,
                    Kind::Receiver {
                        mutable,
                        lifetime: next.span,
                    },
                )
            } else {
                return Ok(SelfParam::No);
            }
        } else {
            return Ok(SelfParam::No);
        };
        let ty = if self.eat(Punct::Colon)? {
            let ty_lo = self.tok()?.span.lo;
            let ty = self.ty()?;
            if !typed {
                // rustc's `IncorrectTypeOnSelf`, at the type.
                return Err(ParseError::new(ty_lo, ErrorKind::ReceiverType));
            }
            Some(ty)
        } else {
            None
        };
        Ok(SelfParam::Receiver(
            self.node(lo, Kind::Parameter { pat, ty }),
        ))
    }

    fn binding_node(&mut self, lo: u32, mutable: bool, name: Span) -> NodeId {
        self.node(
            lo,
            Kind::Binding {
                mutable,
                by_ref: false,
                name,
                sub: None,
            },
        )
    }

    // ----- data types -------------------------------------------------------

    /// `struct NAME [<..>] (; | [where] { fields } | (fields) [where];)`.
    fn struct_item(&mut self, mut item: Item) -> PResult<Item> {
        self.bump()?;
        item.name = OptSpan::some(self.ident()?);
        item.generics = self.opt_generic_params()?;
        let tok = self.tok()?;
        let (shape, fields) = if tok.is(Punct::Semi) {
            self.bump()?;
            (Shape::Unit, ListId::EMPTY)
        } else if tok.is_kw(Keyword::Where) {
            item.where_clause = self.opt_where_clause()?;
            if self.eat(Punct::Semi)? {
                (Shape::Unit, ListId::EMPTY)
            } else {
                (Shape::Record, self.record_fields()?)
            }
        } else if tok.is(Punct::OpenBrace) {
            (Shape::Record, self.record_fields()?)
        } else if tok.is(Punct::OpenParen) {
            let fields = self.tuple_fields()?;
            item.where_clause = self.opt_where_clause()?;
            self.expect(Punct::Semi)?;
            (Shape::Tuple, fields)
        } else {
            return Err(self.error_at(tok, ErrorKind::ExpectedPunctuation));
        };
        item.kind = ItemKind::Struct { shape, fields };
        Ok(item)
    }

    /// `union NAME [<..>] [where] { fields }`.
    fn union_item(&mut self, mut item: Item) -> PResult<Item> {
        self.bump()?;
        item.name = OptSpan::some(self.ident()?);
        item.generics = self.opt_generic_params()?;
        item.where_clause = self.opt_where_clause()?;
        let fields = self.record_fields()?;
        item.kind = ItemKind::Union { fields };
        Ok(item)
    }

    /// `{ [attrs] [vis] NAME: TYPE, ... }`.
    fn record_fields(&mut self) -> PResult<ListId> {
        self.expect(Punct::OpenBrace)?;
        let mark = self.mark();
        loop {
            let attrs = self.outer_attributes()?;
            // Attributes need a field after them.
            if attrs.is_empty() && self.eat(Punct::CloseBrace)? {
                break;
            }
            let start = self.next_id();
            let lo = self.tok()?.span.lo;
            let vis = self.visibility(false)?;
            let name = self.ident()?;
            self.expect(Punct::Colon)?;
            let ty = self.ty()?;
            let field = self.ast.push_field(FieldDef {
                name: OptSpan::some(name),
                vis,
                ty,
            });
            let field = self.node(lo, Kind::FieldDef(field));
            let field = self.attributed(attrs, start, field);
            self.push_item(field);
            if !self.eat(Punct::Comma)? {
                self.expect(Punct::CloseBrace)?;
                break;
            }
        }
        Ok(self.finish_list(mark))
    }

    /// `( [attrs] [vis] TYPE, ... )`.
    fn tuple_fields(&mut self) -> PResult<ListId> {
        self.expect(Punct::OpenParen)?;
        let mark = self.mark();
        loop {
            let attrs = self.outer_attributes()?;
            if attrs.is_empty() && self.eat(Punct::CloseParen)? {
                break;
            }
            let start = self.next_id();
            let lo = self.tok()?.span.lo;
            let vis = self.visibility(true)?;
            let ty = self.ty()?;
            let field = self.ast.push_field(FieldDef {
                name: OptSpan::NONE,
                vis,
                ty,
            });
            let field = self.node(lo, Kind::FieldDef(field));
            let field = self.attributed(attrs, start, field);
            self.push_item(field);
            if !self.eat(Punct::Comma)? {
                self.expect(Punct::CloseParen)?;
                break;
            }
        }
        Ok(self.finish_list(mark))
    }

    /// `enum NAME [<..>] [where] { VARIANT, ... }`.
    fn enum_item(&mut self, mut item: Item) -> PResult<Item> {
        self.bump()?;
        item.name = OptSpan::some(self.ident()?);
        item.generics = self.opt_generic_params()?;
        item.where_clause = self.opt_where_clause()?;
        self.expect(Punct::OpenBrace)?;
        let mark = self.mark();
        loop {
            let attrs = self.outer_attributes()?;
            if attrs.is_empty() && self.eat(Punct::CloseBrace)? {
                break;
            }
            let start = self.next_id();
            let lo = self.tok()?.span.lo;
            let vis = self.visibility(false)?;
            let name = self.ident()?;
            let tok = self.tok()?;
            let (shape, fields) = if tok.is(Punct::OpenBrace) {
                (Shape::Record, self.record_fields()?)
            } else if tok.is(Punct::OpenParen) {
                (Shape::Tuple, self.tuple_fields()?)
            } else {
                (Shape::Unit, ListId::EMPTY)
            };
            let discriminant = if self.eat(Punct::Eq)? {
                Some(self.expr()?)
            } else {
                None
            };
            let variant = self.ast.push_variant(VariantDef {
                name,
                vis,
                shape,
                fields,
                discriminant,
            });
            let variant = self.node(lo, Kind::Variant(variant));
            let variant = self.attributed(attrs, start, variant);
            self.push_item(variant);
            if !self.eat(Punct::Comma)? {
                self.expect(Punct::CloseBrace)?;
                break;
            }
        }
        let variants = self.finish_list(mark);
        item.kind = ItemKind::Enum { variants };
        Ok(item)
    }

    // ----- traits and implementations ---------------------------------------

    /// `[const] [unsafe] [auto] trait NAME [<..>] [: BOUNDS] [where] {
    /// items }`, or the alias `[const] trait NAME [<..>] = BOUNDS [where];`.
    fn trait_item(&mut self, mut item: Item, inner: &mut Attrs) -> PResult<Item> {
        let start = self.tok()?.span.lo;
        if self.at_kw(Keyword::Impl)? {
            // The restriction `impl(..)`, which `at_impl_restriction`
            // checked; only the restricting module's impls may name the
            // trait.
            self.bump()?;
            self.bump()?;
            if self.eat_kw(Keyword::In)? {
                self.path_with(PathStyle::Mod)?;
            } else {
                self.bump()?;
            }
            self.expect(Punct::CloseParen)?;
        }
        let is_const = self.eat_kw(Keyword::Const)?;
        let is_unsafe = self.eat_kw(Keyword::Unsafe)?;
        let tok = self.tok()?;
        let is_auto = self.is_word(tok, b"auto");
        if is_auto {
            self.bump()?;
        }
        // `trait`, which `item_kind` checked.
        self.bump()?;
        item.name = OptSpan::some(self.ident()?);
        item.generics = self.opt_generic_params()?;
        if self.eat(Punct::Eq)? {
            if is_unsafe || is_auto {
                return Err(super::ParseError::new(
                    start,
                    ErrorKind::TraitAliasQualifier,
                ));
            }
            let bounds = self.bounds(true)?;
            item.where_clause = self.opt_where_clause()?;
            self.expect(Punct::Semi)?;
            item.kind = ItemKind::Trait {
                is_const,
                is_unsafe,
                is_auto,
                is_alias: true,
                bounds,
                items: ListId::EMPTY,
            };
            return Ok(item);
        }
        let bounds = if self.eat(Punct::Colon)? {
            self.bounds(true)?
        } else {
            ListId::EMPTY
        };
        item.where_clause = self.opt_where_clause()?;
        self.expect(Punct::OpenBrace)?;
        *inner = self.inner_attributes()?;
        let items = self.item_body(ItemOwner::Trait)?;
        item.kind = ItemKind::Trait {
            is_const,
            is_unsafe,
            is_auto,
            is_alias: false,
            bounds,
            items,
        };
        Ok(item)
    }

    /// `[const] [unsafe] impl [<..>] [const] [!]TYPE [for TYPE] [where] {
    /// items }`.
    fn impl_item(&mut self, mut item: Item, inner: &mut Attrs) -> PResult<Item> {
        let mut is_const = self.eat_kw(Keyword::Const)?;
        let is_unsafe = self.eat_kw(Keyword::Unsafe)?;
        self.bump()?;
        if self.generics_over_qpath()? {
            item.generics = self.generic_params()?;
        }
        let tok = self.tok()?;
        if tok.is_kw(Keyword::Const) && !self.peek(1)?.is(Punct::OpenBrace) {
            self.bump()?;
            is_const = true;
        }
        // `!` before a type is a negative impl; `impl ! {}` is the never
        // type's (rustc's `can_begin_type` look-ahead).
        let negative =
            self.at(Punct::Not)? && !self.peek(1)?.is(Punct::OpenBrace) && self.eat(Punct::Not)?;
        let first = self.ty()?;
        let (trait_path, ty) = if self.at_kw(Keyword::For)? {
            if !matches!(self.kind(first), Kind::Name | Kind::Path { .. }) {
                let lo = self.lo(first);
                return Err(super::ParseError::new(lo, ErrorKind::ImplTrait));
            }
            self.bump()?;
            (Some(first), self.ty()?)
        } else {
            (None, first)
        };
        item.where_clause = self.opt_where_clause()?;
        self.expect(Punct::OpenBrace)?;
        *inner = self.inner_attributes()?;
        let items = self.item_body(ItemOwner::Impl)?;
        item.kind = ItemKind::Impl {
            is_const,
            is_unsafe,
            negative,
            trait_path,
            ty,
            items,
        };
        Ok(item)
    }

    /// At `impl (`, whether a trait's impl restriction follows: `impl(in`,
    /// or `impl(crate|self|super)` before `[const] [unsafe] [auto]
    /// trait`.
    fn at_impl_restriction(&mut self) -> PResult<bool> {
        let word = self.peek(2)?;
        if word.is_kw(Keyword::In) {
            return Ok(true);
        }
        if !(word.is_kw(Keyword::Crate)
            || word.is_kw(Keyword::SelfLower)
            || word.is_kw(Keyword::Super))
            || !self.peek(3)?.is(Punct::CloseParen)
        {
            return Ok(false);
        }
        let mut at = 4;
        for keyword in [Keyword::Const, Keyword::Unsafe] {
            if self.peek(at)?.is_kw(keyword) {
                at += 1;
            }
        }
        let tok = self.peek(at)?;
        if self.is_word(tok, b"auto") {
            at += 1;
        }
        Ok(self.peek(at)?.is_kw(Keyword::Trait))
    }

    /// After `impl`, whether `<` starts generic parameters rather than a
    /// qualified path (rustc's `choose_generics_over_qpath`).
    fn generics_over_qpath(&mut self) -> PResult<bool> {
        if !self.at(Punct::Lt)? {
            return Ok(false);
        }
        let next = self.peek(1)?;
        if next.is(Punct::Pound) || next.is(Punct::Gt) || next.is_kw(Keyword::Const) {
            return Ok(true);
        }
        if !(next.is_lifetime()
            || matches!(next.kind, Some(TokenKind::Ident | TokenKind::RawIdent)))
        {
            return Ok(false);
        }
        let after = self.peek(2)?;
        Ok(after.is(Punct::Gt)
            || after.is(Punct::Comma)
            || after.is(Punct::Colon)
            || after.is(Punct::Eq)
            || after.is(Punct::Question))
    }

    // ----- values and aliases -----------------------------------------------

    /// `const NAME|_: TYPE [= VALUE];`.
    fn const_item(&mut self, mut item: Item) -> PResult<Item> {
        self.bump()?;
        let tok = self.tok()?;
        if tok.is_kw(Keyword::Underscore) {
            self.bump()?;
            item.name = OptSpan::some(tok.span);
        } else {
            item.name = OptSpan::some(self.ident()?);
        }
        self.expect(Punct::Colon)?;
        let ty = self.ty()?;
        let value = if self.eat(Punct::Eq)? {
            Some(self.expr()?)
        } else {
            None
        };
        self.expect(Punct::Semi)?;
        item.kind = ItemKind::Const { ty, value };
        Ok(item)
    }

    /// `static [mut] NAME: TYPE [= VALUE];` at `static`.
    fn static_item(&mut self, mut item: Item, safety: Safety) -> PResult<Item> {
        self.bump()?;
        let mutable = self.eat_kw(Keyword::Mut)?;
        item.name = OptSpan::some(self.ident()?);
        self.expect(Punct::Colon)?;
        let ty = self.ty()?;
        let value = if self.eat(Punct::Eq)? {
            Some(self.expr()?)
        } else {
            None
        };
        self.expect(Punct::Semi)?;
        item.kind = ItemKind::Static {
            mutable,
            safety,
            ty,
            value,
        };
        Ok(item)
    }

    /// `type NAME [<..>] [: BOUNDS] [where] [= TYPE] [where];`. As in
    /// rustc's `parse_type_alias`, both where clauses may be written;
    /// their predicates form one list in source order (AST validation and
    /// lints judge the location later). In an external block, a bare
    /// `type NAME;` is an opaque foreign type.
    fn type_item(&mut self, mut item: Item, owner: ItemOwner) -> PResult<Item> {
        let keyword = self.bump()?.span;
        item.name = OptSpan::some(self.ident()?);
        item.generics = self.opt_generic_params()?;
        let bounds = if self.eat(Punct::Colon)? {
            self.bounds(true)?
        } else {
            ListId::EMPTY
        };
        let mark = self.mark();
        self.where_predicates()?;
        let ty = if self.eat(Punct::Eq)? {
            Some(self.ty()?)
        } else {
            None
        };
        self.where_predicates()?;
        item.where_clause = self.finish_list(mark);
        self.expect(Punct::Semi)?;
        // An external type is bare (rustc's AST validation, in its order).
        let opaque = owner == ItemOwner::Extern;
        if opaque {
            self.foreign_type = if ty.is_some() {
                Some(ErrorKind::ExternalDefinition)
            } else if bounds != ListId::EMPTY {
                Some(ErrorKind::ExternTypeBounds)
            } else if item.generics != ListId::EMPTY {
                Some(ErrorKind::ExternTypeGenerics)
            } else {
                (item.where_clause != ListId::EMPTY).then_some(ErrorKind::ExternTypeWhere)
            };
        }
        item.kind = if opaque {
            ItemKind::ForeignType { keyword }
        } else {
            ItemKind::TypeAlias { bounds, ty }
        };
        Ok(item)
    }

    // ----- modules and imports ----------------------------------------------

    /// `mod NAME;` or `mod NAME { inner attributes, items }`.
    fn module(&mut self, mut item: Item, inner: &mut Attrs) -> PResult<Item> {
        self.bump()?;
        item.name = OptSpan::some(self.ident()?);
        let tok = self.tok()?;
        let items = if tok.is(Punct::Semi) {
            self.bump()?;
            None
        } else if tok.is(Punct::OpenBrace) {
            self.bump()?;
            *inner = self.inner_attributes()?;
            Some(self.item_body(ItemOwner::Module)?)
        } else {
            return Err(self.error_at(tok, ErrorKind::ExpectedPunctuation));
        };
        item.kind = ItemKind::Module { items };
        Ok(item)
    }

    /// A use tree: `path`, `path as NAME`, `[path]::*`, `[path]::{trees}`,
    /// `*` or `{trees}`.
    fn use_tree(&mut self) -> PResult<NodeId> {
        self.enter()?;
        let tok = self.tok()?;
        let lo = tok.span.lo;
        let mut prefix = None;
        let at_group = |t: &Tok| t.is(Punct::OpenBrace) || t.is(Punct::Star);
        let suffix = if at_group(&tok) {
            true
        } else if tok.is(Punct::PathSep) && at_group(&self.peek(1)?) {
            self.bump()?;
            prefix = Some(self.node(
                lo,
                Kind::Path {
                    absolute: true,
                    segments: ListId::EMPTY,
                },
            ));
            true
        } else {
            prefix = Some(self.use_path()?);
            let sep = self.tok()?;
            if sep.is(Punct::PathSep) && at_group(&self.peek(1)?) {
                self.bump()?;
                true
            } else if sep.is(Punct::PathSep) {
                // Only a macro fragment's path stops before another `::`.
                let next = self.peek(1)?;
                return Err(self.error_at(next, ErrorKind::UseSuffix));
            } else if at_group(&sep) {
                return Err(self.error_at(sep, ErrorKind::UseSeparator));
            } else {
                false
            }
        };
        let mut children = ListId::EMPTY;
        let mut glob = false;
        let mut alias = OptSpan::NONE;
        if suffix {
            if self.eat(Punct::Star)? {
                glob = true;
            } else {
                self.expect(Punct::OpenBrace)?;
                let mark = self.mark();
                loop {
                    if self.eat(Punct::CloseBrace)? {
                        break;
                    }
                    let child = self.use_tree()?;
                    self.push_item(child);
                    if !self.eat(Punct::Comma)? {
                        self.expect(Punct::CloseBrace)?;
                        break;
                    }
                }
                children = self.finish_list(mark);
            }
            if self.tok()?.is_kw(Keyword::As) {
                let after = self.peek(1)?;
                return Err(self.error_at(after, ErrorKind::UseRename));
            }
        } else if self.eat_kw(Keyword::As)? {
            let name = self.tok()?;
            if !(name.is_name() || name.is_kw(Keyword::Underscore)) {
                return Err(self.error_at(name, ErrorKind::ExpectedIdentifier));
            }
            self.bump()?;
            self.node_span(name.span, Kind::Name);
            alias = OptSpan::some(name.span);
        }
        let tree = self.ast.push_use_tree(UseTree {
            prefix,
            children,
            glob,
            nested: suffix && !glob,
            alias,
        });
        let id = self.node(lo, Kind::UseTree(tree));
        self.leave();
        Ok(id)
    }

    /// The path of a use tree, stopping before `::{` or `::*`.
    fn use_path(&mut self) -> PResult<NodeId> {
        let tok = self.tok()?;
        if tok.kind == Some(TokenKind::Opaque) {
            return self.opaque_module_path(tok, ErrorKind::UsePath);
        }
        let lo = tok.span.lo;
        let absolute = self.eat(Punct::PathSep)?;
        let mark = self.mark();
        loop {
            let tok = self.tok()?;
            if !tok.is_path_segment() {
                return Err(self.error_at(tok, ErrorKind::UsePath));
            }
            self.bump()?;
            let name = self.node_span(tok.span, Kind::Name);
            self.push_item(name);
            if !self.at(Punct::PathSep)? {
                break;
            }
            let next = self.peek(1)?;
            if next.is(Punct::OpenBrace) || next.is(Punct::Star) {
                break;
            }
            self.bump()?;
        }
        Ok(self.finish_path(lo, absolute, mark, true))
    }

    /// `extern crate NAME [as ALIAS];`.
    fn extern_crate(&mut self, mut item: Item) -> PResult<Item> {
        self.bump()?;
        self.bump()?;
        let name = self.tok()?;
        if !(name.is_name() || name.is_kw(Keyword::SelfLower)) {
            return Err(self.error_at(name, ErrorKind::ExpectedIdentifier));
        }
        self.bump()?;
        item.name = OptSpan::some(name.span);
        let alias = if self.eat_kw(Keyword::As)? {
            let alias = self.tok()?;
            if !(alias.is_name() || alias.is_kw(Keyword::Underscore)) {
                return Err(self.error_at(alias, ErrorKind::ExpectedIdentifier));
            }
            self.bump()?;
            OptSpan::some(alias.span)
        } else {
            OptSpan::NONE
        };
        self.expect(Punct::Semi)?;
        item.kind = ItemKind::ExternCrate { alias };
        Ok(item)
    }

    /// `extern [ABI] { inner attributes, declarations }` at `extern`.
    fn extern_block(
        &mut self,
        mut item: Item,
        is_unsafe: bool,
        inner: &mut Attrs,
    ) -> PResult<Item> {
        self.bump()?;
        let abi = if self.at_abi()? {
            Some(self.literal()?)
        } else {
            None
        };
        let open = self.tok()?;
        if !open.is(Punct::OpenBrace) {
            return Err(self.error_at(open, ErrorKind::ItemQualifier));
        }
        self.bump()?;
        *inner = self.inner_attributes()?;
        let items = self.item_body(ItemOwner::Extern)?;
        item.kind = ItemKind::ExternBlock {
            is_unsafe,
            abi,
            items,
        };
        Ok(item)
    }

    /// `macro_rules! NAME { ... }`, or with parentheses or brackets and a
    /// `;`. The body stays a captured forest.
    fn macro_rules(&mut self, mut item: Item) -> PResult<Item> {
        self.bump()?;
        self.bump()?;
        item.name = OptSpan::some(self.ident()?);
        let delim = self.tok()?;
        if !(delim.is(Punct::OpenParen)
            || delim.is(Punct::OpenBracket)
            || delim.is(Punct::OpenBrace))
        {
            return Err(self.error_at(delim, ErrorKind::MacroDelimiter));
        }
        let capture = self.capture()?;
        if !delim.is(Punct::OpenBrace) {
            self.expect(Punct::Semi)?;
        }
        item.kind = ItemKind::MacroRules(capture);
        Ok(item)
    }

    /// `macro NAME(MATCHER) { BODY }` or `macro NAME { RULES }`
    /// (`decl_macro`): each delimited part stays a captured forest.
    fn macro_def(&mut self, mut item: Item) -> PResult<Item> {
        self.bump()?;
        item.name = OptSpan::some(self.ident()?);
        let params = match self.tok()?.is(Punct::OpenParen) {
            true => Some(self.capture()?),
            false => None,
        };
        let body = self.tok()?;
        if !body.is(Punct::OpenBrace) {
            return Err(self.error_at(body, ErrorKind::ScopedMacroBody));
        }
        let body = self.capture()?;
        item.kind = ItemKind::MacroDef { params, body };
        Ok(item)
    }
}
