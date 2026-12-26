//! Builtin expression syntax: `builtin # offset_of(..)` and the
//! `builtin # asm(..)` that `asm!` expands to.

use super::cursor::Tok;
use super::error::ErrorKind;
use super::expr::Outer;
use super::parser::{PResult, Parser};
use super::{AsmDir, BlockFlavor, Kind, ListId, LitValue, NodeId, asm_option};
use crate::configuration::Platform;
use crate::lexer::{Keyword, Punct, Span, TokenKind};
use crate::literal::IntLit;

impl Parser<'_> {
    /// `builtin # NAME ( .. )` (rustc's `parse_expr_builtin`):
    /// `offset_of(TYPE, FIELDS)` and the generated `asm(ARGS)`.
    pub(super) fn builtin_expr(&mut self, tok: Tok) -> PResult<NodeId> {
        let lo = tok.span.lo;
        self.bump()?;
        self.bump()?;
        let name = self.tok()?;
        if self.is_word(name, b"offset_of") {
            self.bump()?;
            return self.offset_of(lo);
        }
        // Only the assembly macros' expansions write `asm`,
        // `global_asm` and `naked_asm` (rustc has no such builtin
        // syntax).
        let kinds: [(&[u8], u16); 3] = [
            (b"asm", 0),
            (b"global_asm", asm_option::GLOBAL),
            (b"naked_asm", asm_option::NAKED),
        ];
        if self.opaques.is_some()
            && let Some(&(_, kind)) = kinds.iter().find(|(word, _)| self.is_word(name, word))
        {
            self.bump()?;
            return self.inline_asm(lo, kind);
        }
        Err(self.error_at(name, ErrorKind::ExpectedExpression))
    }

    /// `offset_of(TYPE, FIELDS)`, whose fields rustc reads from
    /// expressions (`parse_floating_field_access`): a field access
    /// chain, a path of one segment and a tuple index, splitting a
    /// float-shaped index.
    fn offset_of(&mut self, lo: u32) -> PResult<NodeId> {
        self.expect(Punct::OpenParen)?;
        let ty = self.ty()?;
        self.expect(Punct::Comma)?;
        let mut names: Vec<Span> = Vec::new();
        loop {
            let expr = self.expr()?;
            // The chain is read outermost first: its names are pushed in
            // reverse, then the run is turned (linear in the path).
            let start = names.len();
            let mut current = expr;
            loop {
                let node = *self.ast.node(current);
                match node.kind {
                    Kind::Field { value, name } => {
                        names.push(name);
                        current = value;
                    }
                    Kind::Name => {
                        names.push(node.span);
                        break;
                    }
                    Kind::Literal(_) | Kind::DeferredLiteral(_) => {
                        let text =
                            &self.src.as_bytes()[node.span.lo as usize..node.span.hi as usize];
                        match text.iter().position(|&b| b == b'.') {
                            Some(dot) => {
                                let at = node.span.lo + dot as u32;
                                names.push(Span {
                                    lo: at + 1,
                                    hi: node.span.hi,
                                });
                                names.push(Span {
                                    lo: node.span.lo,
                                    hi: at,
                                });
                            }
                            None => names.push(node.span),
                        }
                        break;
                    }
                    _ => return Err(super::ParseError::new(node.span.lo, ErrorKind::FieldName)),
                }
            }
            names[start..].reverse();
            if self.eat(Punct::Dot)? {
                continue;
            }
            break;
        }
        self.eat(Punct::Comma)?;
        self.expect(Punct::CloseParen)?;
        let mark = self.mark();
        for span in names {
            let id = self.node_span(span, Kind::Name);
            self.push_item(id);
        }
        let fields = self.finish_list(mark);
        Ok(self.node(lo, Kind::OffsetOf { ty, fields }))
    }

    /// `asm(TEMPLATE, .. OPERAND, .. options(..), clobber_abi(..))`
    /// (rustc's `parse_asm_args`): templates (string literals or macro
    /// calls) come first; any operand, `options` or `clobber_abi` ends
    /// them. Their attributes are applied as they expand
    /// ([`crate::expand`]'s `asmargs`). `kind` marks a `global_asm!` or
    /// `naked_asm!` block. One with label operands is the scrutinee of a
    /// `match` over its exits ([`Self::asm_exits`]).
    fn inline_asm(&mut self, lo: u32, kind: u16) -> PResult<NodeId> {
        self.expect(Punct::OpenParen)?;
        if self.at(Punct::CloseParen)? {
            let tok = self.tok()?;
            return Err(self.error_at(tok, ErrorKind::ExpectedExpression));
        }
        let templates = self.mark();
        let first = self.asm_template()?;
        self.push_item(first);
        let mut options = kind;
        let mut flag = 0u32;
        let mut operands: Vec<NodeId> = Vec::new();
        let mut labels: Vec<NodeId> = Vec::new();
        let mut allow_templates = true;
        while !self.at(Punct::CloseParen)? {
            self.expect(Punct::Comma)?;
            if self.at(Punct::CloseParen)? {
                break;
            }
            let tok = self.tok()?;
            if tok.is(Punct::Pound) {
                return Err(self.error_at(tok, ErrorKind::ExpectedExpression));
            }
            if self.is_word(tok, b"clobber_abi") {
                self.bump()?;
                let abis = self.asm_clobber_abi()?;
                let flagged = asm_option::FLAGS | asm_option::FLAG_CLOBBER;
                if options & abis != 0 && options & flagged == 0 {
                    options |= asm_option::FLAG_CLOBBER;
                    flag = tok.span.lo;
                }
                options |= abis;
                allow_templates = false;
                continue;
            }
            if self.is_word(tok, b"options") {
                self.bump()?;
                options = self.asm_options(options, tok.span.lo, &mut flag)?;
                allow_templates = false;
                continue;
            }
            // A name may be a keyword (`in = in(reg) x`, rustc's
            // `token.is_ident()`; `asm/tp/t31`).
            let named = (tok.is_name() || tok.kw.is_some()) && self.peek(1)?.is(Punct::Eq);
            if named {
                self.bump()?;
                self.bump()?;
                allow_templates = false;
            }
            if let Some(operand) = self.asm_operand(tok.span.lo, &mut labels)? {
                operands.push(operand);
                allow_templates = false;
            } else if allow_templates {
                let template = self.asm_template()?;
                self.push_item(template);
            } else {
                let tok = self.tok()?;
                return Err(self.error_at(tok, ErrorKind::ExpectedPunctuation));
            }
        }
        self.expect(Punct::CloseParen)?;
        let templates = self.finish_list(templates);
        let mark = self.mark();
        for operand in operands {
            self.push_item(operand);
        }
        let operands = self.finish_list(mark);
        let asm = self.node(
            lo,
            Kind::InlineAsm {
                templates,
                operands,
                options,
                flag,
            },
        );
        Ok(match labels.is_empty() {
            true => asm,
            false => self.asm_exits(lo, asm, &labels, options & asm_option::NORETURN == 0),
        })
    }

    /// `match asm { 1 => LABEL1, 2 => LABEL2, .., _ => () }` over the exits
    /// of block `asm`. One that does not return has no way to its end, so
    /// that its last label is the last arm.
    fn asm_exits(&mut self, lo: u32, asm: NodeId, labels: &[NodeId], returns: bool) -> NodeId {
        let mut arms = Vec::with_capacity(labels.len() + 1);
        for (number, &label) in (1u128..).zip(labels) {
            arms.push((Some(number), label));
        }
        if returns {
            let unit = self.node(lo, Kind::Tuple(ListId::EMPTY));
            arms.push((None, unit));
        } else if let Some((number, _)) = arms.last_mut() {
            *number = None;
        }
        let mut nodes = Vec::with_capacity(arms.len());
        for (number, body) in arms {
            let pat = match number {
                Some(magnitude) => {
                    let value = LitValue::Int(IntLit {
                        magnitude,
                        ty: None,
                    });
                    let literal = self.ast.push_literal(value);
                    self.node(lo, Kind::Literal(literal))
                }
                None => self.node(lo, Kind::Wildcard),
            };
            nodes.push(self.node(
                lo,
                Kind::Arm {
                    pat,
                    guard: None,
                    body,
                },
            ));
        }
        let mark = self.mark();
        for arm in nodes {
            self.push_item(arm);
        }
        let arms = self.finish_list(mark);
        self.node(
            lo,
            Kind::Match {
                scrutinee: asm,
                arms,
            },
        )
    }

    /// A template: a string literal or a macro call expanding to one.
    fn asm_template(&mut self) -> PResult<NodeId> {
        let template = self.expr()?;
        match self.ast.node(template).kind {
            Kind::Literal(_) | Kind::DeferredLiteral(_) | Kind::Macro { .. } => Ok(template),
            _ => Err(super::ParseError::new(
                self.ast.node(template).span.lo,
                ErrorKind::ExpectedExpression,
            )),
        }
    }

    /// The operand after its optional `NAME =` (rustc's
    /// `parse_asm_operand`), or `None` before a template. The block of a
    /// label operand goes to `labels`.
    fn asm_operand(&mut self, lo: u32, labels: &mut Vec<NodeId>) -> PResult<Option<NodeId>> {
        let tok = self.tok()?;
        let dir = if tok.is_kw(Keyword::In) {
            AsmDir::In
        } else if tok.is_kw(Keyword::Const) {
            AsmDir::Const
        } else {
            let words: [(&[u8], AsmDir); 6] = [
                (b"out", AsmDir::Out),
                (b"lateout", AsmDir::LateOut),
                (b"inout", AsmDir::InOut),
                (b"inlateout", AsmDir::InLateOut),
                (b"label", AsmDir::Label),
                (b"sym", AsmDir::Sym),
            ];
            match words.iter().find(|(word, _)| self.is_word(tok, word)) {
                Some(&(_, dir)) => dir,
                None => return Ok(None),
            }
        };
        self.bump()?;
        let (reg, value, out, split) = match dir {
            AsmDir::Label => {
                let at = self.tok()?;
                if !at.is(Punct::OpenBrace) {
                    return Err(self.error_at(at, ErrorKind::ExpectedPunctuation));
                }
                labels.push(self.block(at.span.lo, BlockFlavor::Label, Outer::NONE)?);
                (None, None, None, false)
            }
            AsmDir::Const | AsmDir::Sym => {
                let value = self.expr()?;
                // A `sym` operand is a path, qualified ones included
                // (`sym <A>::m`, rustc's `parse_expr_path`).
                if dir == AsmDir::Sym
                    && !matches!(
                        self.ast.node(value).kind,
                        Kind::Path { .. } | Kind::Name | Kind::Qualified { .. }
                    )
                {
                    return Err(super::ParseError::new(
                        self.ast.node(value).span.lo,
                        ErrorKind::ExpectedExpression,
                    ));
                }
                // A `const` operand is an inline constant from its word
                // (rustc's `lower_const_block`: a non-const call in it
                // is reported at `const`).
                let value = match dir {
                    AsmDir::Const => self.node(
                        tok.span.lo,
                        Kind::Block {
                            flavor: BlockFlavor::Const,
                            stmts: ListId::EMPTY,
                            tail: Some(value),
                        },
                    ),
                    _ => value,
                };
                (None, Some(value), None, false)
            }
            _ => {
                let reg = self.asm_reg()?;
                let input = matches!(dir, AsmDir::In | AsmDir::InOut | AsmDir::InLateOut);
                let underscore = self.tok()?;
                if underscore.is_kw(Keyword::Underscore) {
                    if input {
                        return Err(self.error_at(underscore, ErrorKind::ExpectedExpression));
                    }
                    self.bump()?;
                    (Some(reg), None, None, false)
                } else {
                    let value = self.expr()?;
                    if matches!(dir, AsmDir::InOut | AsmDir::InLateOut)
                        && self.eat(Punct::FatArrow)?
                    {
                        let out = if self.eat_kw(Keyword::Underscore)? {
                            None
                        } else {
                            Some(self.expr()?)
                        };
                        (Some(reg), Some(value), out, true)
                    } else {
                        (Some(reg), Some(value), None, false)
                    }
                }
            }
        };
        Ok(Some(self.node(
            lo,
            Kind::AsmOperand {
                dir,
                split,
                reg,
                value,
                out,
            },
        )))
    }

    /// `( CLASS )` or `( "REGISTER" )`: a `Name` or string `Literal`.
    fn asm_reg(&mut self) -> PResult<NodeId> {
        self.expect(Punct::OpenParen)?;
        let tok = self.tok()?;
        let reg = if tok.kind == Some(TokenKind::Ident) {
            self.bump()?;
            self.node_span(tok.span, Kind::Name)
        } else if tok.kind == Some(TokenKind::Str) {
            self.literal()?
        } else {
            return Err(self.error_at(tok, ErrorKind::ExpectedIdentifier));
        };
        self.expect(Punct::CloseParen)?;
        Ok(reg)
    }

    /// `( OPTION, .. )` (rustc's `parse_options`): `bits` with the named
    /// bits, the first repeated or `may_unwind` word flagged at `flag` (a
    /// word an earlier group of the block named, at its group's `options`
    /// word `group`: the reference's position).
    fn asm_options(&mut self, mut bits: u16, group: u32, flag: &mut u32) -> PResult<u16> {
        let earlier = bits;
        self.expect(Punct::OpenParen)?;
        while !self.eat(Punct::CloseParen)? {
            let tok = self.tok()?;
            let Some(&(_, bit)) = asm_option::NAMES
                .iter()
                .find(|(word, _)| self.is_word(tok, word.as_bytes()))
            else {
                return Err(self.error_at(tok, ErrorKind::ExpectedIdentifier));
            };
            self.bump()?;
            let marked = match bit {
                _ if bits & bit != 0 => asm_option::FLAG_DUPLICATE,
                asm_option::MAY_UNWIND => asm_option::FLAG_UNSUPPORTED,
                _ => 0,
            };
            if marked != 0 && bits & asm_option::FLAGS == 0 {
                bits |= marked;
                *flag = if earlier & bit != 0 {
                    group
                } else {
                    tok.span.lo
                };
            }
            bits |= bit;
            if self.eat(Punct::CloseParen)? {
                break;
            }
            self.expect(Punct::Comma)?;
        }
        Ok(bits)
    }

    /// `( "ABI", .. )` (rustc's `parse_clobber_abi`): at least one ABI
    /// string, its [`asm_option::CLOBBERS`] bits. An unknown ABI or one
    /// the list named before is an error at its string.
    fn asm_clobber_abi(&mut self) -> PResult<u16> {
        self.expect(Punct::OpenParen)?;
        if self.at(Punct::CloseParen)? {
            let tok = self.tok()?;
            return Err(self.error_at(tok, ErrorKind::ExpectedExpression));
        }
        let mut abis = 0;
        while !self.eat(Punct::CloseParen)? {
            let tok = self.tok()?;
            let spelling = self.spelling(tok);
            let name = match tok.kind {
                Some(TokenKind::Str) => spelling
                    .strip_prefix(b"\"")
                    .and_then(|s| s.strip_suffix(b"\"")),
                Some(TokenKind::RawStr) => spelling
                    .strip_prefix(b"r")
                    .map(|s| s.trim_ascii_start())
                    .and_then(|s| {
                        let hashes = s.iter().take_while(|&&b| b == b'#').count();
                        s.get(hashes + 1..s.len().checked_sub(hashes + 1)?)
                    }),
                _ => return Err(self.error_at(tok, ErrorKind::ExpectedExpression)),
            };
            let platform = self.opaques.map(|o| o.platform).unwrap_or_default();
            let abi = match name {
                Some(b"C" | b"system") => asm_option::CLOBBER_SYSV,
                // (AArch64 has one ABI.)
                Some(b"efiapi") if platform == Platform::AArch64Linux => asm_option::CLOBBER_SYSV,
                Some(b"sysv64") if platform == Platform::X86_64Linux => asm_option::CLOBBER_SYSV,
                Some(b"win64" | b"efiapi") if platform == Platform::X86_64Linux => {
                    asm_option::CLOBBER_WIN64
                }
                _ => return Err(self.error_at(tok, ErrorKind::ClobberAbi)),
            };
            if abis & abi != 0 {
                return Err(self.error_at(tok, ErrorKind::DuplicateClobberAbi));
            }
            abis |= abi;
            self.bump()?;
            if self.eat(Punct::CloseParen)? {
                break;
            }
            self.expect(Punct::Comma)?;
        }
        Ok(abis)
    }
}
