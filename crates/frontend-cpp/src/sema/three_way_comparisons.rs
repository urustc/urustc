//! Translation of dev/src/sema/three_way_comparisons.cpp.
#![forbid(unsafe_code)]
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::analyzer_operators_cpp::comparison_boundary::{
    ComparisonBinary, ComparisonClass, ComparisonExpr, ComparisonGraph, ComparisonScope,
};
use super::conversions_h::{IsArithmetic, IsFloating, IsIntegralOrUnscopedEnum};
use super::entity_records_h::EntityKind;
use super::expression_facts_h::{ExprFacts, ValueCategory};
use super::fundamental_type_h::FundamentalType;
use super::semantic_types_h::{TypeKind, kConst};
use crate::compat::cpp_try;
use crate::compat::node::Must as _;
use std::ptr;

impl<'g, 'id> ComparisonGraph<'g, '_, 'id> {
    pub(super) fn find_category(
        &self,
        category: u32,
        location: u32,
    ) -> Result<Option<ComparisonClass<'g, 'id>>, AnalyzerFailure> {
        let spelling: &[u8] = match category {
            2 => b"partial_ordering",
            1 => b"weak_ordering",
            _ => b"strong_ordering",
        };
        let category = if let Some(namespace) = cpp_try!(self.standard_namespace()) {
            cpp_try!(self.category_member(namespace, spelling))
        } else {
            None
        };
        if category.is_none() || !cpp_try!(self.complete_category(category.must())) {
            cpp_try!(Analyzer::substitution_error(
                self.analyzer(),
                location,
                Message::new(
                    c"three-way comparison requires its complete standard comparison category"
                ),
                false,
            ));
            return Ok(None);
        }
        Ok(category)
    }

    pub(super) fn category_value(
        &self,
        category: ComparisonClass<'g, 'id>,
        value: &[u8],
        scope: ComparisonScope<'g, 'id>,
        location: u32,
    ) -> Result<Option<ComparisonExpr<'g, 'id>>, AnalyzerFailure> {
        let use_expr = cpp_try!(self.make_value_use(category, value, location));
        let Some(typed) = cpp_try!(self.type_value(use_expr, scope)) else {
            return Ok(None);
        };
        let facts = typed.facts();
        if !ptr::eq(
            facts.r#type.get().must().unqualified_type(),
            category.result_type(),
        ) || facts.category() != ValueCategory::LValue
            || facts
                .entity
                .get()
                .is_none_or(|entity| entity.kind() != EntityKind::Variable)
            || facts.r#type.get().must().cv & kConst == 0
        {
            cpp_try!(Analyzer::substitution_error(
                self.analyzer(),
                location,
                Message::new(c"invalid standard comparison category constant"),
                false,
            ));
            return Ok(None);
        }
        Ok(Some(cpp_try!(self.potential_value_use(typed))))
    }

    pub(super) fn compare_three_way(
        &self,
        expr: ComparisonBinary<'g, 'id>,
        scope: ComparisonScope<'g, 'id>,
    ) -> Result<Option<&'g ExprFacts>, AnalyzerFailure> {
        let left_type = cpp_try!(self.decayed_operand(expr.left()));
        let right_type = cpp_try!(self.decayed_operand(expr.right()));
        let location = expr.location();
        let mut common = None;
        let left = left_type.record();
        let right = right_type.record();
        if (left.kind == TypeKind::Enum
            && if right.kind == TypeKind::Enum {
                !ptr::eq(right_type.identity(), left_type.identity())
            } else {
                IsFloating(right)
            })
            || (right.kind == TypeKind::Enum && IsFloating(left))
        {
            cpp_try!(Analyzer::substitution_error(
                self.analyzer(),
                location,
                Message::new(c"three-way comparison mixes incompatible enumeration types"),
                false,
            ));
            return Ok(None);
        }
        if expr.left().facts().r#type.get().must().kind == TypeKind::Array
            && expr.right().facts().r#type.get().must().kind == TypeKind::Array
        {
            cpp_try!(Analyzer::substitution_error(
                self.analyzer(),
                location,
                Message::new(c"three-way comparison of two arrays"),
                false,
            ));
            return Ok(None);
        }
        if (IsArithmetic(left) || IsIntegralOrUnscopedEnum(left))
            && (IsArithmetic(right) || IsIntegralOrUnscopedEnum(right))
        {
            let bool_type = self
                .analyzer()
                .types_
                .fundamental_ref(FundamentalType::Bool)
                .must();
            let lb = ptr::eq(left_type.identity(), bool_type);
            let rb = ptr::eq(right_type.identity(), bool_type);
            if lb == rb {
                common =
                    cpp_try!(self.arithmetic((expr.left(), left_type), (expr.right(), right_type)));
            }
        } else if ptr::eq(left_type.identity(), right_type.identity())
            && left.kind == TypeKind::Enum
        {
            common = Some(left_type);
        } else {
            let pointer = cpp_try!(self.composite(expr.left(), expr.right()));
            if left.kind == TypeKind::Pointer && right.kind == TypeKind::Pointer {
                common = pointer.object_pointer();
            }
        }
        let Some(common) = common else {
            cpp_try!(Analyzer::substitution_error(
                self.analyzer(),
                location,
                Message::new(c"invalid operands to three-way comparison"),
                false,
            ));
            return Ok(None);
        };
        cpp_try!(self.convert(expr.left(), common));
        cpp_try!(self.convert(expr.right(), common));
        if self.analyzer().failed() {
            return Ok(None);
        }
        let common_type = common.record();
        for operand in [expr.left(), expr.right()] {
            let facts = operand.facts();
            if !(IsFloating(common_type) && IsIntegralOrUnscopedEnum(facts.r#type.get().must()))
                && !cpp_try!(self.narrowing(operand, common, scope))
            {
                return Ok(None);
            }
        }
        let floating = IsFloating(common_type);
        let Some(category) = cpp_try!(self.find_category(if floating { 2 } else { 0 }, location))
        else {
            return Ok(None);
        };
        let mut plan = cpp_try!(self.plan(common));
        let values: [&[u8]; 4] = [
            b"less",
            if floating { b"equivalent" } else { b"equal" },
            b"greater",
            b"unordered",
        ];
        for (i, &name) in values.iter().take(if floating { 4 } else { 3 }).enumerate() {
            let value = cpp_try!(self.category_value(category, name, scope, location));
            plan.store(i, value);
            if value.is_none() {
                return Ok(None);
            }
        }
        self.publish(expr, category, plan)
    }
}
