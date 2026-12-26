//! Literal typing: a literal's type from its suffix or the expectation,
//! and its bits in the final type once typing ends, with the range
//! checks (moved from `body.rs`).

use super::body::{Body, Expect, PFact};
use super::infer::{T, VarKind, View};
use super::ty::{self, TyId, TyKind};
use super::{Bits, INCOMPATIBLE, Scalar, TResult, UNSUPPORTED};
use crate::literal::IntTy;
use crate::syntax::{Kind, LitId, LitValue, NodeId, UnOp};

const INT_RANGE: &str = "integer literal is out of range for its type";
const FLOAT_RANGE: &str = "floating literal is out of range for its type";
pub(super) const WIDE_FLOAT: &str =
    "wide floating type requires its feature or actual literal macro allowance";

impl Body<'_, '_> {
    pub(super) fn literal(&mut self, node: NodeId, lit: LitId, expect: Expect) -> TResult<T> {
        let hint = match expect {
            Expect::Has(t) | Expect::Cast(t) => self.inf.shallow(t).as_canon(),
            Expect::None => None,
        };
        let ptr_cast =
            matches!(expect, Expect::Cast(t) if matches!(self.view(t), View::Pointer(..)));
        let t = match *self.ast.literal(lit) {
            LitValue::Int(int) => match int.ty {
                Some(int) => T::canon(ty::int_ty(int)),
                None => match hint {
                    Some(h) if ty::as_int(h).is_some() => T::canon(h),
                    Some(ty::CHAR) => T::canon(ty::U8),
                    _ if ptr_cast => T::canon(ty::USIZE),
                    _ => self.inf.new_var(VarKind::Int),
                },
            },
            LitValue::Float {
                ty: Some(float), ..
            } => T::canon(ty::float_ty(float)),
            LitValue::Float { ty: None, .. } => match hint {
                Some(h) if ty::as_float(h).is_some() => T::canon(h),
                _ => self.inf.new_var(VarKind::Float),
            },
            LitValue::Bool(_) => T::canon(ty::BOOL),
            LitValue::Char(_) => T::canon(ty::CHAR),
            LitValue::Byte(_) => T::canon(ty::U8),
            // Text is static data: a string is `&'static str`, a byte
            // string `&'static [u8; N]`.
            LitValue::Str(_) => return Ok(T::canon(self.static_ref(ty::STR))),
            LitValue::ByteStr(text) => {
                let file = &self.cx.k.files[self.file as usize];
                let len = file.ast.text(&file.text, text).len() as u64;
                let array = self.cx.out.types.intern(TyKind::array(ty::U8, len));
                return Ok(T::canon(self.static_ref(array)));
            }
            // A C string is `&'static CStr`, its provider's.
            LitValue::CStr(_) => {
                return self
                    .cx
                    .source_cstr()
                    .map(|c| T::canon(self.static_ref(c)))
                    .map_err(|m| self.error(node, m));
            }
        };
        self.fact(
            node,
            PFact::Literal {
                lit,
                ty: t,
                negated: false,
            },
        );
        Ok(t)
    }

    /// Whether the type of value `node` waits for an unsuffixed literal
    /// that is it, its operand or its element. Decides when a listed
    /// borrow's types intern ([`Body::borrow`]).
    pub(super) fn literal_typed(&self, mut node: NodeId) -> bool {
        loop {
            node = match self.ast.node(node).kind {
                Kind::Group(inner)
                | Kind::Unary {
                    op: UnOp::Negate | UnOp::Not,
                    operand: inner,
                }
                | Kind::Repeat { value: inner, .. }
                | Kind::Block {
                    tail: Some(inner), ..
                } => inner,
                Kind::Binary { op, left, .. } if !op.is_comparison() => left,
                Kind::If { then, .. } => then,
                Kind::Tuple(items) | Kind::Array(items) => {
                    let mut items = self.active_list(items).into_iter();
                    return items.any(|item| self.literal_typed(item));
                }
                Kind::Literal(lit) => {
                    return match *self.ast.literal(lit) {
                        LitValue::Int(int) => int.ty.is_none(),
                        LitValue::Float { ty, .. } => ty.is_none(),
                        _ => false,
                    };
                }
                _ => return false,
            }
        }
    }

    /// Whether `node` borrows such a value ([`Body::literal_typed`]).
    pub(super) fn literal_borrow(&self, node: NodeId) -> bool {
        match self.ast.node(self.ungrouped(node)).kind {
            Kind::Unary {
                op: UnOp::Borrow | UnOp::BorrowMut,
                operand,
            } => match self.ast.node(self.ungrouped(operand)).kind {
                // An array's first typed element is its element type.
                Kind::Array(items) => {
                    let mut items = self.active_list(items).into_iter();
                    items.all(|item| self.literal_typed(item))
                }
                _ => self.literal_typed(operand),
            },
            _ => false,
        }
    }

    /// The bits of a literal in its inferred type, rejecting values out of
    /// the type's range and unauthorized wide floats.
    pub(super) fn scalar(
        &mut self,
        node: NodeId,
        lit: LitId,
        ty: TyId,
        negated: bool,
    ) -> TResult<Scalar> {
        let src = &self.cx.k.files[self.file as usize].text;
        Ok(match self.ast.literal_value(src, lit) {
            crate::literal::Literal::Int(int) => {
                let Some(int_ty) = ty::as_int(ty) else {
                    return Err(self.error(node, INCOMPATIBLE));
                };
                let bits = self.int_bits(node, int.magnitude, int_ty, negated)?;
                Scalar::Integer(Bits::new(bits))
            }
            crate::literal::Literal::Float(float) => {
                let Some(float_ty) = ty::as_float(ty) else {
                    return Err(self.error(node, INCOMPATIBLE));
                };
                if !self.cx.allows_float(self.file, node, float_ty) {
                    return Err(self.error(node, WIDE_FLOAT));
                }
                let bits = float.bits(float_ty);
                if ty::float_is_infinite(bits, float_ty) {
                    self.overflows(node, FLOAT_RANGE)?;
                }
                Scalar::Float(float_ty, Bits::new(bits))
            }
            crate::literal::Literal::Bool(value) => Scalar::Bool(value),
            crate::literal::Literal::Char(c) => Scalar::Char(c),
            crate::literal::Literal::Byte(b) => Scalar::Integer(Bits::new(u128::from(b))),
            _ => return Err(self.error(node, UNSUPPORTED)),
        })
    }

    fn int_bits(
        &mut self,
        node: NodeId,
        magnitude: u128,
        ty: IntTy,
        negated: bool,
    ) -> TResult<u128> {
        let mask = u128::MAX >> (128 - ty.bits(self.cx.platform()));
        let limit = match (ty.is_signed(), negated) {
            (true, false) => mask >> 1,
            (true, true) => (mask >> 1) + 1,
            (false, _) => mask,
        };
        // rustc's `overflowing_literals` is a deny-by-default lint: under
        // `--cap-lints=allow` (the whole graph: libc's `EPOLLET: c_int =
        // 0x80000000`) the literal wraps to the type, as the reference's
        // does.
        if magnitude > limit {
            self.overflows(node, INT_RANGE)?;
        }
        Ok(magnitude & mask)
    }

    /// Reports literal `node` beyond its type's range: a lint of the
    /// crate a rustc command line compiles, an error in a course mode
    /// unless its lints are capped.
    fn overflows(&mut self, node: NodeId, message: &'static str) -> TResult<()> {
        let session = self.cx.expansion.config.session.as_ref();
        if session.is_some_and(|s| s.krate == self.cx.k.crate_of_file(self.file)) {
            let site = super::foreign::UnsafeLint {
                file: self.file,
                def: self.def,
                root: self.root.index(),
                node: node.index(),
                offset: self.ast.node(node).span.lo,
            };
            let lint = super::SiteLint::OverflowingLiteral(message);
            return self.cx.site_lint(site, lint);
        }
        match message == INT_RANGE && self.cx.caps_lints() {
            true => Ok(()),
            false => Err(self.error(node, message)),
        }
    }

    /// Whether a negation's operand is a literal (through groups); the
    /// literal is then range-checked as negative.
    ///
    /// rustc's overflowing-literals lint (`TypeLimits::check_expr`)
    /// negates a negation's operand unless that negation is itself the
    /// operand of one, so a literal under a chain of negations (through
    /// groups) is negative only for an odd chain: `-(-128i8)` checks
    /// `128i8` as positive and is rejected (`promotion/cases-013`),
    /// `-(-127i8)` and `-(128i8)` are accepted. Each negation of the
    /// chain toggles the literal, innermost first.
    pub fn negate_literal(&mut self, operand: NodeId) -> bool {
        let mut node = operand;
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        let literal = matches!(self.ast.node(node).kind, Kind::Literal(_));
        while let Kind::Unary {
            op: UnOp::Negate,
            operand,
        } = self.ast.node(node).kind
        {
            node = operand;
            while let Kind::Group(inner) = self.ast.node(node).kind {
                node = inner;
            }
        }
        if !matches!(self.ast.node(node).kind, Kind::Literal(_)) {
            return false;
        }
        for (at, fact) in self.facts.iter_mut().rev() {
            if *at == node.index()
                && let PFact::Literal { negated, .. } = fact
            {
                *negated = !*negated;
                break;
            }
        }
        literal
    }
}
