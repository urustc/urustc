//! Expressions: precedence climbing over binary operators, prefix and
//! postfix operators, and the primary forms.
//!
//! Binary operators of one precedence level are parsed in a loop, so a
//! flat left chain costs no recursion. Restrictions follow rustc 1.98:
//! statement position ends at an expression with a block, conditions and
//! scrutinees exclude struct literals, and only the operands of a
//! condition's top-level `&&` chain may be `let`. A block statement that
//! continues after a leading macro invocation sees the restrictions of
//! the expression holding the block ([`Outer`]).

use super::attrs::Attrs;
use super::cursor::Tok;
use super::error::ErrorKind;
use super::parser::{PResult, Parser, is_canonical_index};
use super::path::PathStyle;
use super::{BinOp, BlockFlavor, Kind, MethodCall, NodeId, OptSpan, UnOp};
use crate::lexer::{Keyword, Punct, Span, TokenKind};
use crate::tree::Delim;

/// Binary operator precedence, lowest first.
type Prec = u8;
const PREC_ASSIGN: Prec = 1;
const PREC_RANGE: Prec = 2;
const PREC_OR: Prec = 3;
const PREC_AND: Prec = 4;
const PREC_COMPARE: Prec = 5;
const PREC_BIT_OR: Prec = 6;
const PREC_BIT_XOR: Prec = 7;
const PREC_BIT_AND: Prec = 8;
const PREC_SHIFT: Prec = 9;
const PREC_SUM: Prec = 10;
const PREC_PRODUCT: Prec = 11;
const PREC_CAST: Prec = 12;

/// Where `let` may appear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lets {
    /// `let` is not an expression here; it is parsed as a path segment.
    Off,
    /// An operand of a condition's top-level `&&` chain.
    Chain,
    /// Another operand inside a condition: `let` is recognized and rejected.
    Rejected,
}

/// Parsing restrictions, passed down by value.
#[derive(Clone, Copy, Debug)]
pub struct Res {
    /// Statement position: an expression with a block ends the expression
    /// unless `.` or `?` follows.
    pub stmt: bool,
    /// Condition or scrutinee: `path {` starts a block, not a struct.
    pub no_struct: bool,
    pub lets: Lets,
    /// The start of the enclosing statement; a brace-delimited macro
    /// invocation there ends the statement.
    pub head: u32,
    /// An enclosing operator loop continues after this expression, so a
    /// range operator left after a range here starts its next operand,
    /// as in rustc: `x = a..b..c` is `(x = a..b)..c`, and `|x| a..b..c`
    /// is `(|x| a..b)..c`. Without one, that operator is a chain error.
    pub range_after: bool,
}

impl Res {
    pub const NONE: Res = Res {
        stmt: false,
        no_struct: false,
        lets: Lets::Off,
        head: u32::MAX,
        range_after: false,
    };

    /// A statement starting at `head`.
    pub fn statement(head: u32) -> Res {
        Res {
            stmt: true,
            head,
            ..Res::NONE
        }
    }

    /// An `if`/`while` condition.
    const CONDITION: Res = Res {
        no_struct: true,
        lets: Lets::Chain,
        ..Res::NONE
    };

    /// A `match`/`for` scrutinee.
    const SCRUTINEE: Res = Res {
        no_struct: true,
        ..Res::NONE
    };

    /// What a block parsed in an expression under these restrictions
    /// inherits.
    pub fn outer(self) -> Outer {
        Outer {
            stmt: self.stmt,
            no_struct: self.no_struct,
        }
    }

    /// The restrictions of an operand parsed inside an operator loop with
    /// minimum precedence `min`: that loop continues after the operand and
    /// takes a range operator when `min` admits ranges.
    fn continued(self, min: Prec) -> Res {
        Res {
            range_after: self.range_after || min <= PREC_RANGE,
            ..self
        }
    }

    /// An operand nested in the current expression.
    fn operand(self, lets: Lets) -> Res {
        Res {
            stmt: false,
            lets,
            ..self
        }
    }
}

/// The restrictions a block's statements inherit from the expression that
/// contains the block, which rustc keeps while it parses them: statement
/// position and the struct literal restriction. Only a statement that
/// continues after a leading macro invocation observes them, and `let` is
/// never an operand there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outer {
    stmt: bool,
    no_struct: bool,
}

impl Outer {
    pub const NONE: Outer = Outer {
        stmt: false,
        no_struct: false,
    };

    fn res(self) -> Res {
        Res {
            stmt: self.stmt,
            no_struct: self.no_struct,
            ..Res::NONE
        }
    }
}

/// A parsed expression and, when it is a `let` or a `&&` chain containing
/// one, the offset of its first `let`. Every recursive grammar call
/// returns one, so it stays 12 bytes.
#[derive(Clone, Copy, Debug)]
pub struct Expr {
    pub id: NodeId,
    chain_let: Option<u32>,
}

impl Expr {
    fn plain(id: NodeId) -> Expr {
        Expr {
            id,
            chain_let: None,
        }
    }
}

/// An associative operator at the current token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Binary(BinOp),
    Range { inclusive: bool },
    Cast,
}

impl Op {
    fn at(tok: &Tok) -> Option<Op> {
        use BinOp::*;
        let punct = match tok.kind {
            Some(TokenKind::Punct(punct)) => punct,
            Some(TokenKind::Ident) if tok.kw == Some(Keyword::As) => return Some(Op::Cast),
            _ => return None,
        };
        Some(Op::Binary(match punct {
            Punct::Plus => Add,
            Punct::Minus => Sub,
            Punct::Star => Mul,
            Punct::Slash => Div,
            Punct::Percent => Rem,
            Punct::AndAnd => And,
            Punct::OrOr => Or,
            Punct::Caret => BitXor,
            Punct::And => BitAnd,
            Punct::Or => BitOr,
            Punct::Shl => Shl,
            Punct::Shr => Shr,
            Punct::EqEq => BinOp::Eq,
            Punct::Lt => Lt,
            Punct::Le => Le,
            Punct::Ne => Ne,
            Punct::Ge => Ge,
            Punct::Gt => Gt,
            Punct::Eq => Assign,
            Punct::PlusEq => AddAssign,
            Punct::MinusEq => SubAssign,
            Punct::StarEq => MulAssign,
            Punct::SlashEq => DivAssign,
            Punct::PercentEq => RemAssign,
            Punct::CaretEq => BitXorAssign,
            Punct::AndEq => BitAndAssign,
            Punct::OrEq => BitOrAssign,
            Punct::ShlEq => ShlAssign,
            Punct::ShrEq => ShrAssign,
            Punct::DotDot => return Some(Op::Range { inclusive: false }),
            Punct::DotDotEq => return Some(Op::Range { inclusive: true }),
            _ => return None,
        }))
    }

    fn prec(self) -> Prec {
        use BinOp::*;
        match self {
            Op::Cast => PREC_CAST,
            Op::Range { .. } => PREC_RANGE,
            Op::Binary(op) => match op {
                Mul | Div | Rem => PREC_PRODUCT,
                Add | Sub => PREC_SUM,
                Shl | Shr => PREC_SHIFT,
                BitAnd => PREC_BIT_AND,
                BitXor => PREC_BIT_XOR,
                BitOr => PREC_BIT_OR,
                BinOp::Eq | Lt | Le | Ne | Ge | Gt => PREC_COMPARE,
                And => PREC_AND,
                Or => PREC_OR,
                _ => PREC_ASSIGN,
            },
        }
    }
}

fn is_range_op(tok: &Tok) -> bool {
    tok.is(Punct::DotDot) || tok.is(Punct::DotDotEq)
}

/// Whether the token can begin an expression (rustc's `can_begin_expr`).
pub fn can_begin_expr(tok: &Tok) -> bool {
    use Keyword::*;
    match tok.kind {
        None => false,
        Some(TokenKind::Opaque) => true,
        Some(TokenKind::Ident) => match tok.kw {
            None => true,
            Some(kw) => {
                kw.is_path_segment()
                    || matches!(
                        kw,
                        Async
                            | Do
                            | Box
                            | Break
                            | Const
                            | Continue
                            | False
                            | For
                            | Gen
                            | If
                            | Let
                            | Loop
                            | Match
                            | Move
                            | Return
                            | True
                            | Try
                            | Unsafe
                            | While
                            | Yield
                            | Static
                    )
            }
        },
        Some(TokenKind::RawIdent | TokenKind::Lifetime | TokenKind::RawLifetime) => true,
        Some(TokenKind::Punct(punct)) => matches!(
            punct,
            Punct::OpenParen
                | Punct::OpenBrace
                | Punct::OpenBracket
                | Punct::Not
                | Punct::Minus
                | Punct::Star
                | Punct::Or
                | Punct::OrOr
                | Punct::And
                | Punct::AndAnd
                | Punct::DotDot
                | Punct::DotDotDot
                | Punct::DotDotEq
                | Punct::Lt
                | Punct::Shl
                | Punct::PathSep
                | Punct::Pound
        ),
        Some(_) => tok.is_literal(),
    }
}

impl Parser<'_> {
    /// A full expression without restrictions.
    pub(super) fn expr(&mut self) -> PResult<NodeId> {
        Ok(self.expr_with(Res::NONE)?.id)
    }

    pub(super) fn expr_with(&mut self, res: Res) -> PResult<Expr> {
        self.expr_bp(0, res)
    }

    /// An expression whose binary operators all have precedence of at
    /// least `min`.
    fn expr_bp(&mut self, min: Prec, res: Res) -> PResult<Expr> {
        self.enter()?;
        // A prefix range ends the call, as rustc's `parse_expr_assoc_with`
        // returns after `parse_expr_prefix_range`.
        let expr = if self.at_outer_attr()? {
            self.attributed_operand(min, res)?
        } else if is_range_op(&self.tok()?) {
            self.prefix_range(res)?
        } else {
            let lhs = self.prefix(res.continued(min))?;
            self.binary_rest(min, lhs, res)?
        };
        self.leave();
        Ok(expr)
    }

    /// [`Parser::expr_bp`] after outer attributes (crates only), which
    /// belong to the operand's prefix expression, as in rustc's
    /// `parse_expr_assoc_with`. Kept out of line so that ordinary
    /// operands pay one token test.
    #[cold]
    #[inline(never)]
    fn attributed_operand(&mut self, min: Prec, res: Res) -> PResult<Expr> {
        let attrs = self.outer_attributes()?;
        let start = self.next_id();
        self.check_attributed_range()?;
        let mut lhs = self.prefix(res.continued(min))?;
        lhs.id = self.attributed(attrs, start, lhs.id);
        self.binary_rest(min, lhs, res)
    }

    /// The expression of a block statement starting at `res.head`:
    /// [`Parser::expr_bp`] at precedence 0, except that a leading macro
    /// invocation that does not end the statement continues as rustc's
    /// `parse_stmt_mac` does. It is a separate entry so that the hot
    /// recursive path does not test for it. Inlined into its two callers
    /// (blocks and `stmt` macro fragments) so the block loop keeps its copy.
    #[inline(always)]
    pub(super) fn statement_expr(&mut self, res: Res, attrs: Attrs) -> PResult<Expr> {
        debug_assert!(res.stmt);
        self.enter()?;
        let start = self.next_id();
        let expr = if is_range_op(&self.tok()?) {
            if !attrs.is_empty() {
                self.check_attributed_range()?;
            }
            self.prefix_range(res)?
        } else {
            let mut lhs = self.prefix(res.continued(0))?;
            lhs.id = self.attributed(attrs, start, lhs.id);
            if self.starts_with_macro(lhs.id, res) && self.continues_after_macro(lhs.id) {
                self.macro_statement_rest(lhs, res)?
            } else {
                self.binary_rest(0, lhs, res)?
            }
        };
        self.leave();
        Ok(expr)
    }

    /// Whether the statement expression `id` may start with a macro
    /// invocation: it starts at the statement head and is a macro or a
    /// postfix expression.
    #[inline]
    fn starts_with_macro(&self, id: NodeId, res: Res) -> bool {
        let node = self.ast.node(id);
        node.span.lo == res.head
            && matches!(
                node.kind,
                Kind::Macro { .. }
                    | Kind::Field { .. }
                    | Kind::Index { .. }
                    | Kind::Call { .. }
                    | Kind::MethodCall(_)
                    | Kind::Unary {
                        op: UnOp::Try | UnOp::Await,
                        ..
                    }
            )
    }

    /// Whether the statement expression `id` is a leading macro invocation
    /// with its postfix chain that does not end the statement. As in
    /// rustc's `parse_stmt_mac`, the macro ends it only when it is
    /// brace-delimited and not followed by `.` or `?`, so only the bare
    /// macro can be complete. Postfix parsing is the same either way,
    /// since no postfix expression is complete.
    #[cold]
    #[inline(never)]
    fn continues_after_macro(&self, id: NodeId) -> bool {
        let mut base = id;
        loop {
            base = match self.kind(base) {
                Kind::Field { value, .. } | Kind::Index { value, .. } => value,
                Kind::Call { callee, .. } => callee,
                Kind::MethodCall(method) => self.ast.method(method).receiver,
                Kind::Unary {
                    op: UnOp::Try | UnOp::Await,
                    operand,
                } => operand,
                Kind::Macro { capture, .. } => {
                    return base != id || self.ast.capture(capture).delim() != Delim::Brace;
                }
                _ => return false,
            };
        }
    }

    /// The operators of a statement that continues after its leading
    /// macro invocation, `res` being the statement's restrictions. rustc's
    /// `parse_stmt_mac` runs one operator loop under the enclosing block's
    /// restrictions, and `parse_stmt_path_start` then runs another in
    /// statement position, which continues only after a range ended the
    /// first: `{ m!()..a..b }` is `(m!()..a)..b`.
    #[cold]
    #[inline(never)]
    fn macro_statement_rest(&mut self, mut lhs: Expr, res: Res) -> PResult<Expr> {
        let outer = Res {
            range_after: true,
            ..self.outer.res()
        };
        // One call site for both loops, since `binary_rest` is inlined.
        for res in [outer, res] {
            lhs = self.binary_rest(0, lhs, res)?;
        }
        Ok(lhs)
    }

    /// Always inlined, so that [`Parser::expr_bp`], its hot caller, keeps
    /// it inline although statements and macro statements call it too.
    #[inline(always)]
    fn binary_rest(&mut self, min: Prec, mut lhs: Expr, res: Res) -> PResult<Expr> {
        if res.stmt && self.is_complete(lhs.id, res) {
            return Ok(lhs);
        }
        loop {
            let tok = self.tok()?;
            let Some(op) = Op::at(&tok) else {
                return Ok(lhs);
            };
            let prec = op.prec();
            if prec < min {
                return Ok(lhs);
            }
            self.bump()?;
            if op != Op::Binary(BinOp::And)
                && res.lets != Lets::Off
                && let Some(offset) = lhs.chain_let
            {
                return Err(super::ParseError::new(
                    offset,
                    ErrorKind::LetOutsideConjunction,
                ));
            }
            let lo = self.lo(lhs.id);
            let op = match op {
                Op::Cast => {
                    lhs = Expr::plain(self.cast(lhs.id)?);
                    continue;
                }
                Op::Range { inclusive } => return self.infix_range(lhs.id, inclusive, tok, res),
                Op::Binary(op) => op,
            };
            if op.is_comparison()
                && let Kind::Binary { op: left, .. } = self.kind(lhs.id)
                && left.is_comparison()
            {
                return Err(self.error_at(tok, ErrorKind::ChainedOperator));
            }
            let (rhs_min, lets) = match op {
                BinOp::And => (prec + 1, res.lets),
                BinOp::Or => (prec + 1, rejected(res.lets)),
                _ if prec == PREC_ASSIGN => (prec, Lets::Off),
                _ => (prec + 1, rejected(res.lets)),
            };
            let rhs = self.expr_bp(rhs_min, res.continued(min).operand(lets))?;
            let id = self.node(
                lo,
                Kind::Binary {
                    op,
                    left: lhs.id,
                    right: rhs.id,
                },
            );
            let chain_let = if op == BinOp::And {
                lhs.chain_let.or(rhs.chain_let)
            } else {
                None
            };
            lhs = Expr { id, chain_let };
        }
    }

    /// `value as TYPE`, after `as`.
    fn cast(&mut self, value: NodeId) -> PResult<NodeId> {
        let lo = self.lo(value);
        let (ty, ends_in_path) = self.cast_ty()?;
        let id = self.node(lo, Kind::Cast { value, ty });
        let next = self.tok()?;
        if next.is(Punct::Dot)
            || next.is(Punct::OpenParen)
            || next.is(Punct::OpenBracket)
            || next.is(Punct::Question)
        {
            return Err(self.error_at(next, ErrorKind::CastPostfix));
        }
        if ends_in_path && (next.is(Punct::Lt) || next.is(Punct::Shl)) {
            return Err(self.error_at(next, ErrorKind::CastLess));
        }
        Ok(id)
    }

    /// Whether a range end can start at the current token.
    fn at_range_end(&mut self, res: Res) -> PResult<bool> {
        let tok = self.tok()?;
        Ok(can_begin_expr(&tok) && !(tok.is(Punct::OpenBrace) && res.no_struct))
    }

    /// `start..end`, `start..=end` and `start..`, after the operator.
    fn infix_range(&mut self, start: NodeId, inclusive: bool, op: Tok, res: Res) -> PResult<Expr> {
        let lo = self.lo(start);
        // A range end keeps statement position, as rustc's
        // `parse_expr_range` keeps `STMT_EXPR`: `a..loop {} [1]` ends the
        // end at the loop.
        let end = if self.at_range_end(res)? {
            let end = Res {
                lets: rejected(res.lets),
                ..res
            };
            Some(self.expr_bp(PREC_RANGE + 1, end)?.id)
        } else {
            None
        };
        self.finish_range(lo, Some(start), end, inclusive, op, res)
    }

    /// `..end`, `..=end` and `..`.
    fn prefix_range(&mut self, res: Res) -> PResult<Expr> {
        let op = self.bump()?;
        let inclusive = op.is(Punct::DotDotEq);
        let end = if self.at_range_end(res)? {
            let end = Res {
                lets: Lets::Off,
                ..res
            };
            Some(self.expr_bp(PREC_RANGE + 1, end)?.id)
        } else {
            None
        };
        self.finish_range(op.span.lo, None, end, inclusive, op, res)
    }

    fn finish_range(
        &mut self,
        lo: u32,
        start: Option<NodeId>,
        end: Option<NodeId>,
        inclusive: bool,
        op: Tok,
        res: Res,
    ) -> PResult<Expr> {
        if inclusive && end.is_none() {
            return Err(self.error_at(op, ErrorKind::InclusiveRangeEnd));
        }
        let id = self.node(
            lo,
            Kind::Range {
                inclusive,
                start,
                end,
            },
        );
        let next = self.tok()?;
        if is_range_op(&next) && !res.range_after {
            return Err(self.error_at(next, ErrorKind::ChainedOperator));
        }
        Ok(Expr::plain(id))
    }

    /// Unary prefix operators, then a postfix expression.
    fn prefix(&mut self, res: Res) -> PResult<Expr> {
        let tok = self.tok()?;
        let op = match tok.kind {
            Some(TokenKind::Punct(Punct::Not)) => UnOp::Not,
            Some(TokenKind::Punct(Punct::Minus)) => UnOp::Negate,
            Some(TokenKind::Punct(Punct::Star)) => UnOp::Deref,
            Some(TokenKind::Punct(Punct::And | Punct::AndAnd)) => {
                self.bump_and()?;
                let op = self.borrow_op()?;
                let operand = self.prefix_operand(res)?;
                return Ok(Expr::plain(
                    self.node(tok.span.lo, Kind::Unary { op, operand }),
                ));
            }
            _ => {
                let primary = self.primary(res)?;
                return self.postfix(primary, res);
            }
        };
        self.bump()?;
        let operand = self.prefix_operand(res)?;
        Ok(Expr::plain(
            self.node(tok.span.lo, Kind::Unary { op, operand }),
        ))
    }

    /// The modifiers after `&`: `mut`, `raw const`, `raw mut` or none.
    fn borrow_op(&mut self) -> PResult<UnOp> {
        let tok = self.tok()?;
        if tok.kind == Some(TokenKind::Ident) && tok.kw.is_none() && self.spelling(tok) == b"raw" {
            let next = self.peek(1)?;
            if next.is_kw(Keyword::Const) || next.is_kw(Keyword::Mut) {
                self.bump()?;
                self.bump()?;
                return Ok(if next.is_kw(Keyword::Const) {
                    UnOp::RawConst
                } else {
                    UnOp::RawMut
                });
            }
        }
        Ok(if self.eat_kw(Keyword::Mut)? {
            UnOp::BorrowMut
        } else {
            UnOp::Borrow
        })
    }

    /// The operand of a prefix operator: a prefix range or another prefix
    /// expression. `let` is not an operand.
    fn prefix_operand(&mut self, res: Res) -> PResult<NodeId> {
        self.enter()?;
        let res = Res {
            lets: Lets::Off,
            ..res
        };
        let operand = if self.at_outer_attr()? {
            self.attributed_prefix_operand(res)?
        } else if is_range_op(&self.tok()?) {
            self.prefix_range(res)?.id
        } else {
            self.prefix(res)?.id
        };
        self.leave();
        Ok(operand)
    }

    /// A prefix operator's operand after outer attributes (crates only).
    #[cold]
    #[inline(never)]
    fn attributed_prefix_operand(&mut self, res: Res) -> PResult<NodeId> {
        let attrs = self.outer_attributes()?;
        let start = self.next_id();
        self.check_attributed_range()?;
        let operand = self.prefix(res)?.id;
        Ok(self.attributed(attrs, start, operand))
    }

    /// After outer attributes: a range starting with `..` or `..=` cannot
    /// take them (rustc's `DotDotRangeAttribute`, at the operator).
    fn check_attributed_range(&mut self) -> PResult<()> {
        let tok = self.tok()?;
        if is_range_op(&tok) {
            return Err(self.error_at(tok, ErrorKind::RangeAttribute));
        }
        Ok(())
    }

    /// Postfix `?`, `.field`, `.method(...)`, `.await`, calls and indexing.
    fn postfix(&mut self, mut expr: Expr, res: Res) -> PResult<Expr> {
        let lo = self.lo(expr.id);
        loop {
            let tok = self.tok()?;
            if tok.is(Punct::Question) {
                self.bump()?;
                expr = Expr::plain(self.node(
                    lo,
                    Kind::Unary {
                        op: UnOp::Try,
                        operand: expr.id,
                    },
                ));
                continue;
            }
            if tok.is(Punct::Dot) {
                self.bump()?;
                expr = Expr::plain(self.dot_suffix(expr.id, lo)?);
                continue;
            }
            if res.stmt && self.is_complete(expr.id, res) {
                return Ok(expr);
            }
            if tok.is(Punct::OpenParen) {
                let args = self.call_args()?;
                expr = Expr::plain(self.node(
                    lo,
                    Kind::Call {
                        callee: expr.id,
                        args,
                    },
                ));
            } else if tok.is(Punct::OpenBracket) {
                self.bump()?;
                let index = self.expr()?;
                self.expect(Punct::CloseBracket)?;
                expr = Expr::plain(self.node(
                    lo,
                    Kind::Index {
                        value: expr.id,
                        index,
                    },
                ));
            } else {
                return Ok(expr);
            }
        }
    }

    /// The suffix after `.`.
    fn dot_suffix(&mut self, value: NodeId, lo: u32) -> PResult<NodeId> {
        let tok = self.tok()?;
        if tok.is_kw(Keyword::Await) {
            self.bump()?;
            // rustc reports `x.await()` as a misuse of `await`; arguments
            // make it a call of the awaited value.
            let open = self.tok()?;
            if open.is(Punct::OpenParen) && self.peek(1)?.is(Punct::CloseParen) {
                return Err(self.error_at(open, ErrorKind::AwaitCall));
            }
            return Ok(self.node(
                lo,
                Kind::Unary {
                    op: UnOp::Await,
                    operand: value,
                },
            ));
        }
        if tok.is_path_segment() {
            self.bump()?;
            if self.at(Punct::PathSep)? {
                return self.generic_method_call(value, lo, tok);
            }
            if self.at(Punct::OpenParen)? {
                let args = self.call_args()?;
                let method = self.ast.push_method(MethodCall {
                    receiver: value,
                    name: tok.span,
                    args,
                });
                return Ok(self.node(lo, Kind::MethodCall(method)));
            }
            return Ok(self.node(
                lo,
                Kind::Field {
                    value,
                    name: tok.span,
                },
            ));
        }
        let spelling = self.spelling(tok);
        match tok.kind {
            Some(TokenKind::Integer) if is_canonical_index(spelling) => {
                if self.peek(1)?.is(Punct::PathSep) {
                    return Err(self.error_at(tok, ErrorKind::GenericMethodIdent));
                }
                self.bump()?;
                Ok(self.node(
                    lo,
                    Kind::Field {
                        value,
                        name: tok.span,
                    },
                ))
            }
            Some(TokenKind::Float) => self.float_fields(value, lo, tok),
            _ => Err(self.error_at(tok, ErrorKind::FieldName)),
        }
    }

    /// `receiver.name::<ARGS>(call args)`, at the `::` after `name`. The
    /// method's name node spans the `::` too, as the reference records.
    fn generic_method_call(&mut self, receiver: NodeId, lo: u32, name: Tok) -> PResult<NodeId> {
        self.bump()?;
        let base = self.node(name.span.lo, Kind::MethodName { name: name.span });
        let open = self.tok()?;
        if !(open.is(Punct::Lt) || open.is(Punct::Shl) || open.is(Punct::LArrow)) {
            return Err(self.error_at(open, ErrorKind::ExpectedPunctuation));
        }
        self.eat_lt()?;
        let args = self.generic_args()?;
        let method = self.node(
            name.span.lo,
            Kind::Applied {
                base,
                args,
                output: None,
                paren: false,
            },
        );
        if !self.at(Punct::OpenParen)? {
            let tok = self.tok()?;
            return Err(self.error_at(tok, ErrorKind::ExpectedPunctuation));
        }
        let args = self.call_args()?;
        Ok(self.node(
            lo,
            Kind::GenericMethodCall {
                receiver,
                method,
                args,
            },
        ))
    }

    /// Splits a float-shaped token after `.` into tuple indices: `x.0.1`
    /// is two field accesses, and `x.0.` one access followed by a `.`.
    fn float_fields(&mut self, value: NodeId, lo: u32, tok: Tok) -> PResult<NodeId> {
        let spelling = self.spelling(tok);
        let dot = spelling.iter().position(|&b| b == b'.');
        let Some(dot) = dot.filter(|&dot| is_canonical_index(&spelling[..dot])) else {
            return Err(self.error_at(tok, ErrorKind::FieldName));
        };
        let dot_at = tok.span.lo + dot as u32;
        let first = Span {
            lo: tok.span.lo,
            hi: dot_at,
        };
        if dot + 1 == spelling.len() {
            let id = self.node_span(Span { lo, hi: dot_at }, Kind::Field { value, name: first });
            self.cursor.split(dot_at, TokenKind::Punct(Punct::Dot));
            return Ok(id);
        }
        if !is_canonical_index(&spelling[dot + 1..]) {
            return Err(super::ParseError::new(dot_at + 1, ErrorKind::FieldName));
        }
        self.bump()?;
        let inner = self.node_span(Span { lo, hi: dot_at }, Kind::Field { value, name: first });
        let second = Span {
            lo: dot_at + 1,
            hi: tok.span.hi,
        };
        Ok(self.node(
            lo,
            Kind::Field {
                value: inner,
                name: second,
            },
        ))
    }

    /// `( expr, ... )` call arguments, a trailing comma allowed.
    fn call_args(&mut self) -> PResult<super::ListId> {
        self.expect(Punct::OpenParen)?;
        let mark = self.mark();
        let mut attributed = false;
        loop {
            if self.eat(Punct::CloseParen)? {
                break;
            }
            let arg = self.expr()?;
            attributed |= matches!(self.ast.node(arg).kind, Kind::Attributed { .. });
            self.push_item(arg);
            if !self.eat(Punct::Comma)? {
                self.expect(Punct::CloseParen)?;
                break;
            }
        }
        let args = self.finish_list(mark);
        if attributed {
            self.ast.note_attributed_args(args);
        }
        Ok(args)
    }

    /// Whether `id` ends a statement that it starts: an expression with a
    /// block, or a brace-delimited macro invocation at the statement head.
    pub(super) fn is_complete(&self, id: NodeId, res: Res) -> bool {
        let node = self.ast.node(id);
        match node.kind {
            Kind::If { .. }
            | Kind::Match { .. }
            | Kind::While { .. }
            | Kind::Loop(_)
            | Kind::For { .. }
            | Kind::TryBlock(_)
            | Kind::Label { .. } => true,
            Kind::Block { flavor, .. } => !flavor.is_coroutine(),
            Kind::Macro { capture, .. } => {
                node.span.lo == res.head && self.ast.capture(capture).delim() == Delim::Brace
            }
            Kind::Attributed { owned, .. } => self.is_complete_owned(owned, res),
            _ => false,
        }
    }

    /// [`Parser::is_complete`] of the syntax an attribute owner owns.
    #[cold]
    #[inline(never)]
    fn is_complete_owned(&self, owned: NodeId, res: Res) -> bool {
        self.is_complete(owned, res)
    }

    // ----- primary expressions ----------------------------------------------

    fn primary(&mut self, res: Res) -> PResult<Expr> {
        let tok = self.tok()?;
        let lo = tok.span.lo;
        if tok.is_literal() {
            return Ok(Expr::plain(self.literal()?));
        }
        if tok.kind == Some(TokenKind::Opaque) {
            use super::Fragment as F;
            // At a statement start a path fragment continues as a macro
            // call or struct expression (rustc's `parse_stmt_path_start`).
            if res.stmt && lo == res.head && self.is_opaque_path(&tok) {
                return Ok(Expr::plain(self.path_expr(res)?));
            }
            let kinds = [F::Expr, F::Literal, F::Path, F::Block];
            return Ok(Expr::plain(self.opaque_of(
                tok,
                &kinds,
                ErrorKind::OpaqueFragment,
            )?));
        }
        let id = match tok.kind {
            Some(TokenKind::Punct(punct)) => match punct {
                Punct::OpenParen => self.paren()?,
                Punct::OpenBrace => self.block(lo, BlockFlavor::Plain, res.outer())?,
                Punct::OpenBracket => self.array()?,
                Punct::Or | Punct::OrOr => self.closure(res)?,
                Punct::PathSep => self.path_expr(res)?,
                Punct::Lt | Punct::Shl => {
                    let path = self.qualified_path(PathStyle::Expr)?;
                    if self.at(Punct::OpenBrace)? && !res.no_struct {
                        self.struct_expr(path, lo)?
                    } else {
                        path
                    }
                }
                _ => return Err(self.error_at(tok, ErrorKind::ExpectedExpression)),
            },
            Some(TokenKind::Lifetime | TokenKind::RawLifetime) => self.labeled(res.outer())?,
            Some(TokenKind::Ident)
                if tok.kw.is_none()
                    && self.spelling(tok) == b"builtin"
                    && self.peek(1)?.is(Punct::Pound) =>
            {
                self.builtin_expr(tok)?
            }
            Some(TokenKind::Ident) => match tok.kw {
                None => self.path_expr(res)?,
                Some(kw) => return self.keyword_expr(kw, tok, res),
            },
            Some(TokenKind::RawIdent) if tok.kw.is_none() => self.path_expr(res)?,
            Some(TokenKind::RawIdent) => {
                return Err(self.error_at(tok, ErrorKind::ExpectedPathSegment));
            }
            _ => return Err(self.error_at(tok, ErrorKind::ExpectedExpression)),
        };
        Ok(Expr::plain(id))
    }

    fn keyword_expr(&mut self, kw: Keyword, tok: Tok, res: Res) -> PResult<Expr> {
        let lo = tok.span.lo;
        let id = match kw {
            Keyword::If => self.if_expr(res.outer())?,
            Keyword::While => self.while_expr(res.outer())?,
            Keyword::For => self.for_expr(res.outer())?,
            Keyword::Loop => self.loop_expr(res.outer())?,
            Keyword::Match => self.match_expr()?,
            Keyword::Unsafe => {
                self.bump()?;
                self.block(lo, BlockFlavor::Unsafe, res.outer())?
            }
            Keyword::Try => {
                self.bump()?;
                let block_lo = self.tok()?.span.lo;
                let block = self.block(block_lo, BlockFlavor::Plain, res.outer())?;
                let next = self.tok()?;
                if next.kind == Some(TokenKind::Ident) && self.spelling(next) == b"catch" {
                    return Err(self.error_at(next, ErrorKind::CatchAfterTry));
                }
                self.node(lo, Kind::TryBlock(block))
            }
            Keyword::Const => {
                let next = self.peek(1)?;
                if next.is(Punct::OpenBrace) || self.is_opaque_block(&next) {
                    self.bump()?;
                    self.block(lo, BlockFlavor::Const, res.outer())?
                } else if next.is(Punct::Or) || next.is(Punct::OrOr) || next.is_kw(Keyword::Move) {
                    self.bump()?;
                    let closure = self.closure(res)?;
                    self.node(lo, Kind::ConstClosure(closure))
                } else {
                    return Err(self.error_at(next, ErrorKind::ExpectedPunctuation));
                }
            }
            Keyword::Async => {
                let mut next = self.peek(1)?;
                let mut flavor = BlockFlavor::Async;
                if next.is_kw(Keyword::Move) {
                    next = self.peek(2)?;
                    flavor = BlockFlavor::AsyncMove;
                }
                if next.is(Punct::OpenBrace) || self.is_opaque_block(&next) {
                    self.bump()?;
                    if flavor == BlockFlavor::AsyncMove {
                        self.bump()?;
                    }
                    self.block(lo, flavor, res.outer())?
                } else if next.is(Punct::Or) || next.is(Punct::OrOr) {
                    self.closure(res)?
                } else {
                    return Err(self.error_at(next, ErrorKind::ExpectedPunctuation));
                }
            }
            Keyword::Gen if self.at_gen_block()? => {
                self.bump()?;
                let flavor = match self.eat_kw(Keyword::Move)? {
                    true => BlockFlavor::GenMove,
                    false => BlockFlavor::Gen,
                };
                self.block(lo, flavor, res.outer())?
            }
            Keyword::Move | Keyword::Static => {
                let next = self.peek(1)?;
                let modifier = kw == Keyword::Static
                    && (next.is_kw(Keyword::Async) || next.is_kw(Keyword::Move));
                if modifier || next.is(Punct::Or) || next.is(Punct::OrOr) {
                    self.closure(res)?
                } else {
                    return Err(self.error_at(next, ErrorKind::ExpectedPunctuation));
                }
            }
            Keyword::Return => {
                self.bump()?;
                let value = self.opt_value(res)?;
                self.node(lo, Kind::Return(value))
            }
            Keyword::Yield => {
                self.bump()?;
                let value = self.opt_value(res)?;
                self.node(lo, Kind::Yield(value))
            }
            Keyword::Break => self.break_expr(res)?,
            Keyword::Continue => {
                self.bump()?;
                let label = self.opt_label()?;
                // rustc recovers `continue name` as a misspelled label and
                // reports it, keywords (`continue as u8`) included.
                let next = self.tok()?;
                if label.get().is_none()
                    && matches!(next.kind, Some(TokenKind::Ident | TokenKind::RawIdent))
                {
                    return Err(self.error_at(next, ErrorKind::ContinueIdent));
                }
                self.node(lo, Kind::Continue(label))
            }
            Keyword::Let if res.lets != Lets::Off => return self.let_condition(tok, res),
            Keyword::Underscore => {
                self.bump()?;
                self.node(lo, Kind::Wildcard)
            }
            kw if kw.is_path_segment() => self.path_expr(res)?,
            _ => return Err(self.error_at(tok, ErrorKind::ExpectedPathSegment)),
        };
        Ok(Expr::plain(id))
    }

    /// A path, then a macro invocation, struct expression or the path
    /// itself.
    fn path_expr(&mut self, res: Res) -> PResult<NodeId> {
        let first = self.tok()?;
        let lo = first.span.lo;
        let path = self.path()?;
        let next = self.tok()?;
        if next.is(Punct::Not) {
            if first.kind == Some(TokenKind::Opaque) {
                self.check_plain_path(first, path)?;
            }
            return self.macro_after_path(lo, path);
        }
        if next.is(Punct::OpenBrace) && !res.no_struct {
            return self.struct_expr(path, lo);
        }
        Ok(path)
    }

    /// `Path { field: value, shorthand, 0: value, ..base }`, at `{`. The
    /// base may be a bare `..` (a destructuring assignee's, which type
    /// checking requires).
    fn struct_expr(&mut self, path: NodeId, lo: u32) -> PResult<NodeId> {
        self.bump()?;
        let mark = self.mark();
        let mut base = None;
        loop {
            let tok = self.tok()?;
            if tok.is(Punct::CloseBrace) {
                self.bump()?;
                break;
            }
            if tok.is(Punct::DotDot) {
                let lo = self.bump()?.span.lo;
                if self.eat(Punct::CloseBrace)? {
                    base = Some(self.node(lo, Kind::RestPattern));
                    break;
                }
                base = Some(self.expr()?);
                let comma = self.tok()?;
                if comma.is(Punct::Comma) {
                    self.bump()?;
                    if self.at(Punct::CloseBrace)? {
                        return Err(self.error_at(comma, ErrorKind::StructBaseComma));
                    }
                }
                self.expect(Punct::CloseBrace)?;
                break;
            }
            let attrs = self.outer_attributes()?;
            let start = self.next_id();
            let tok = self.tok()?;
            let field = self.field_init(tok)?;
            let field = self.attributed(attrs, start, field);
            self.push_item(field);
            if !self.eat(Punct::Comma)? && !self.at(Punct::CloseBrace)? {
                let tok = self.tok()?;
                return Err(self.error_at(tok, ErrorKind::ExpectedPunctuation));
            }
        }
        let fields = self.finish_list(mark);
        Ok(self.node(lo, Kind::Struct { path, fields, base }))
    }

    /// `name: value`, `name` or `0: value`.
    fn field_init(&mut self, tok: Tok) -> PResult<NodeId> {
        let numeric = tok.kind == Some(TokenKind::Integer);
        if numeric {
            if !is_canonical_index(self.spelling(tok)) {
                return Err(self.error_at(tok, ErrorKind::StructField));
            }
        } else if !tok.is_name() {
            return Err(self.error_at(tok, ErrorKind::StructField));
        }
        self.bump()?;
        let value = if self.eat(Punct::Colon)? {
            self.expr()?
        } else if numeric {
            return Err(self.error_at(tok, ErrorKind::NumericShorthand));
        } else {
            self.node_span(tok.span, Kind::Name)
        };
        Ok(self.node(
            tok.span.lo,
            Kind::FieldInit {
                name: tok.span,
                value,
            },
        ))
    }

    /// `()`, `(expr)`, `(expr,)` and `(a, b, ...)`.
    fn paren(&mut self) -> PResult<NodeId> {
        let lo = self.bump()?.span.lo;
        if self.eat(Punct::CloseParen)? {
            return Ok(self.node(lo, Kind::Tuple(super::ListId::EMPTY)));
        }
        let first = self.expr()?;
        if self.eat(Punct::CloseParen)? {
            return Ok(self.node(lo, Kind::Group(first)));
        }
        self.expect(Punct::Comma)?;
        let mark = self.mark();
        self.push_item(first);
        while !self.eat(Punct::CloseParen)? {
            let item = self.expr()?;
            self.push_item(item);
            if !self.eat(Punct::Comma)? {
                self.expect(Punct::CloseParen)?;
                break;
            }
        }
        let items = self.finish_list(mark);
        Ok(self.node(lo, Kind::Tuple(items)))
    }

    /// `[]`, `[a, b, ...]` and `[value; count]`.
    fn array(&mut self) -> PResult<NodeId> {
        let lo = self.bump()?.span.lo;
        if self.eat(Punct::CloseBracket)? {
            return Ok(self.node(lo, Kind::Array(super::ListId::EMPTY)));
        }
        let first = self.expr()?;
        if self.eat(Punct::Semi)? {
            let count = self.expr()?;
            self.expect(Punct::CloseBracket)?;
            return Ok(self.node(
                lo,
                Kind::Repeat {
                    value: first,
                    count,
                },
            ));
        }
        let mark = self.mark();
        self.push_item(first);
        if self.eat(Punct::Comma)? {
            while !self.eat(Punct::CloseBracket)? {
                let item = self.expr()?;
                self.push_item(item);
                if !self.eat(Punct::Comma)? {
                    self.expect(Punct::CloseBracket)?;
                    break;
                }
            }
        } else {
            self.expect(Punct::CloseBracket)?;
        }
        let items = self.finish_list(mark);
        Ok(self.node(lo, Kind::Array(items)))
    }

    /// Whether the current `gen` starts a generator block (rustc's
    /// `is_gen_block`).
    fn at_gen_block(&mut self) -> PResult<bool> {
        let mut next = self.peek(1)?;
        if next.is_kw(Keyword::Move) {
            next = self.peek(2)?;
        }
        Ok(next.is(Punct::OpenBrace) || self.is_opaque_block(&next))
    }

    /// `[static] [async] [move] |params| body` or `|params| -> TYPE { ...
    /// }`.
    fn closure(&mut self, res: Res) -> PResult<NodeId> {
        let lo = self.tok()?.span.lo;
        let is_static = self.eat_kw(Keyword::Static)?;
        let is_async = self.eat_kw(Keyword::Async)?;
        let is_move = self.eat_kw(Keyword::Move)?;
        let mark = self.mark();
        let mut attributed = false;
        if !self.eat(Punct::OrOr)? {
            self.expect(Punct::Or)?;
            loop {
                if self.close_params()? {
                    break;
                }
                let param = self.closure_param()?;
                attributed |= matches!(self.ast.node(param).kind, Kind::Attributed { .. });
                self.push_item(param);
                if !self.eat(Punct::Comma)? {
                    if self.close_params()? {
                        break;
                    }
                    let tok = self.tok()?;
                    return Err(self.error_at(tok, ErrorKind::ExpectedPunctuation));
                }
            }
        }
        let params = self.finish_list(mark);
        if attributed {
            self.ast.note_attributed_params(params);
        }
        let (ret, body) = if self.eat(Punct::RArrow)? {
            let ret = self.ty()?;
            let tok = self.tok()?;
            // rustc's `parse_expr_block` rejects a `block` fragment here.
            if tok.kind == Some(TokenKind::Opaque) {
                return Err(self.error_at(tok, ErrorKind::OpaqueFragment));
            }
            (
                Some(ret),
                self.block(tok.span.lo, BlockFlavor::Plain, res.outer())?,
            )
        } else {
            let body = Res {
                stmt: false,
                lets: Lets::Off,
                ..res
            };
            (None, self.expr_with(body)?.id)
        };
        Ok(self.node(
            lo,
            Kind::Closure {
                is_move,
                is_async,
                is_static,
                params,
                ret,
                body,
            },
        ))
    }

    /// Consumes the closing `|` of closure parameters; a `||` there is
    /// split and its second `|` left as the current token.
    fn close_params(&mut self) -> PResult<bool> {
        let tok = self.tok()?;
        if tok.is(Punct::Or) {
            self.bump()?;
            Ok(true)
        } else if tok.is(Punct::OrOr) {
            self.cursor
                .split(tok.span.lo + 1, TokenKind::Punct(Punct::Or));
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn closure_param(&mut self) -> PResult<NodeId> {
        let attrs = self.outer_attributes()?;
        let start = self.next_id();
        let pat = self.pattern_single()?;
        let lo = self.lo(pat);
        let ty = if self.eat(Punct::Colon)? {
            Some(self.ty()?)
        } else {
            None
        };
        let param = self.node(lo, Kind::Parameter { pat, ty });
        Ok(self.attributed(attrs, start, param))
    }

    /// A value after `return` or `break`, when one can start here. It is
    /// unrestricted, and the operator loop around the jump continues
    /// after it.
    fn opt_value(&mut self, res: Res) -> PResult<Option<NodeId>> {
        let tok = self.tok()?;
        Ok(if can_begin_expr(&tok) {
            let value = Res {
                range_after: res.range_after,
                ..Res::NONE
            };
            Some(self.expr_with(value)?.id)
        } else {
            None
        })
    }

    fn opt_label(&mut self) -> PResult<OptSpan> {
        let tok = self.tok()?;
        Ok(if tok.is_lifetime() {
            self.check_lifetime(tok, true)?;
            self.bump()?;
            OptSpan::some(tok.span)
        } else {
            OptSpan::NONE
        })
    }

    /// `break ['label] [value]`.
    fn break_expr(&mut self, res: Res) -> PResult<NodeId> {
        let lo = self.bump()?.span.lo;
        let tok = self.tok()?;
        if tok.is_lifetime() && self.peek(1)?.is(Punct::Colon) {
            // rustc parses the labeled value, then rejects it as easily
            // read as `break 'a` (`LabeledLoopInBreak`).
            self.labeled(res.outer())?;
            return Err(self.error_at(tok, ErrorKind::BreakLabeledValue));
        }
        let label = self.opt_label()?;
        let value = if self.at(Punct::OpenBrace)? && res.no_struct {
            None
        } else {
            self.opt_value(res)?
        };
        Ok(self.node(lo, Kind::Break { label, value }))
    }

    /// `'label: loop/while/for/{ ... }`; its block inherits `outer`.
    fn labeled(&mut self, outer: Outer) -> PResult<NodeId> {
        let label = self.tok()?;
        self.check_lifetime(label, true)?;
        self.bump()?;
        self.expect(Punct::Colon)?;
        let tok = self.tok()?;
        let body = if tok.is_kw(Keyword::Loop) {
            self.loop_expr(outer)?
        } else if tok.is_kw(Keyword::While) {
            self.while_expr(outer)?
        } else if tok.is_kw(Keyword::For) {
            self.for_expr(outer)?
        } else if tok.is(Punct::OpenBrace) {
            self.block(tok.span.lo, BlockFlavor::Plain, outer)?
        } else {
            return Err(self.error_at(tok, ErrorKind::LabelTarget));
        };
        Ok(self.node(
            label.span.lo,
            Kind::Label {
                label: label.span,
                body,
            },
        ))
    }

    /// `let PAT = VALUE` in a condition; `VALUE` binds tighter than `&&`.
    fn let_condition(&mut self, tok: Tok, res: Res) -> PResult<Expr> {
        if res.lets == Lets::Rejected {
            return Err(self.error_at(tok, ErrorKind::LetOutsideConjunction));
        }
        self.bump()?;
        let pat = self.pattern_top()?;
        self.expect(Punct::Eq)?;
        let value = self.expr_bp(PREC_AND + 1, res.operand(Lets::Off))?;
        let id = self.node(
            tok.span.lo,
            Kind::LetCondition {
                pat,
                value: value.id,
            },
        );
        Ok(Expr {
            id,
            chain_let: Some(tok.span.lo),
        })
    }

    // ----- control flow -----------------------------------------------------

    fn condition(&mut self) -> PResult<NodeId> {
        Ok(self.expr_with(Res::CONDITION)?.id)
    }

    /// `if cond { } else if cond { } ... else { }`. The `else if` chain is
    /// parsed in a loop and its nodes built innermost first afterwards, so
    /// a long chain costs no recursion.
    fn if_expr(&mut self, outer: Outer) -> PResult<NodeId> {
        let base = self.if_chain.len();
        let mut els = None;
        loop {
            let lo = self.bump()?.span.lo;
            let cond = self.condition()?;
            let then_lo = self.tok()?.span.lo;
            let then = self.branch_block(then_lo, outer)?;
            self.if_chain.push((lo, cond, then));
            if !self.eat_kw(Keyword::Else)? {
                break;
            }
            let tok = self.tok()?;
            if tok.is_kw(Keyword::If) {
                continue;
            }
            if !tok.is(Punct::OpenBrace) && !self.is_opaque_block(&tok) {
                return Err(self.error_at(tok, ErrorKind::ExpectedPunctuation));
            }
            els = Some(self.branch_block(tok.span.lo, outer)?);
            break;
        }
        let hi = self.prev_hi();
        while self.if_chain.len() > base {
            let (lo, cond, then) = self.if_chain.pop().expect("chain entry");
            els = Some(self.node_span(Span { lo, hi }, Kind::If { cond, then, els }));
        }
        Ok(els.expect("an if expression"))
    }

    fn while_expr(&mut self, outer: Outer) -> PResult<NodeId> {
        let lo = self.bump()?.span.lo;
        let cond = self.condition()?;
        let body_lo = self.tok()?.span.lo;
        let body = self.block(body_lo, BlockFlavor::Plain, outer)?;
        Ok(self.node(lo, Kind::While { cond, body }))
    }

    fn loop_expr(&mut self, outer: Outer) -> PResult<NodeId> {
        let lo = self.bump()?.span.lo;
        let body_lo = self.tok()?.span.lo;
        let body = self.block(body_lo, BlockFlavor::Plain, outer)?;
        Ok(self.node(lo, Kind::Loop(body)))
    }

    fn for_expr(&mut self, outer: Outer) -> PResult<NodeId> {
        let lo = self.bump()?.span.lo;
        let pat = self.pattern_top()?;
        let tok = self.tok()?;
        if !tok.is_kw(Keyword::In) {
            return Err(self.error_at(tok, ErrorKind::ForIn));
        }
        self.bump()?;
        let iter = self.expr_with(Res::SCRUTINEE)?.id;
        let body_lo = self.tok()?.span.lo;
        let body = self.block(body_lo, BlockFlavor::Plain, outer)?;
        Ok(self.node(lo, Kind::For { pat, iter, body }))
    }

    /// `match scrutinee { PAT [if GUARD] => BODY, ... }`. In a crate, inner
    /// attributes after the brace make the match expression their owner,
    /// as in rustc's `parse_match_block`.
    fn match_expr(&mut self) -> PResult<NodeId> {
        let start = self.next_id();
        let lo = self.bump()?.span.lo;
        let scrutinee = self.expr_with(Res::SCRUTINEE)?.id;
        self.expect(Punct::OpenBrace)?;
        let inner = self.inner_attributes()?;
        let mark = self.mark();
        while !self.eat(Punct::CloseBrace)? {
            let arm = self.arm()?;
            self.push_item(arm);
        }
        let arms = self.finish_list(mark);
        let id = self.node(lo, Kind::Match { scrutinee, arms });
        Ok(self.attributed(inner, start, id))
    }

    fn arm(&mut self) -> PResult<NodeId> {
        let attrs = self.outer_attributes()?;
        let start = self.next_id();
        let pat = self.pattern_top()?;
        let lo = self.lo(pat);
        let guard = if self.eat_kw(Keyword::If)? {
            Some(
                self.expr_with(Res {
                    lets: Lets::Chain,
                    ..Res::NONE
                })?
                .id,
            )
        } else {
            None
        };
        self.expect(Punct::FatArrow)?;
        let body_res = Res {
            stmt: true,
            ..Res::NONE
        };
        let body = self.expr_with(body_res)?.id;
        let next = self.tok()?;
        if self.is_complete(body, body_res) || next.is(Punct::CloseBrace) {
            self.eat(Punct::Comma)?;
        } else if !self.eat(Punct::Comma)? {
            return Err(self.error_at(next, ErrorKind::MatchArmComma));
        }
        let arm = self.node_span(
            Span {
                lo,
                hi: self.hi(body),
            },
            Kind::Arm { pat, guard, body },
        );
        Ok(self.attributed(attrs, start, arm))
    }
}

/// The `let` permission of an operand under an operator other than `&&`.
fn rejected(lets: Lets) -> Lets {
    match lets {
        Lets::Off => Lets::Off,
        Lets::Chain | Lets::Rejected => Lets::Rejected,
    }
}
