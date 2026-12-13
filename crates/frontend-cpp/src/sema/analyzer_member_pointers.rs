#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_member_pointers.cpp.
//! Member access/casts, base paths and composite pointer types.
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::analyzer_keys_h::EntityPair;
use super::entity_records_h::ClassEntity;
use super::pointer_map_h::PointerMap;
use super::small_list_h::SmallList;
use crate::compat::BadAlloc;
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftView, Node};
use crate::compat::reentrant::Slot;
use std::ptr;

const kCountedVirtualBase: u32 = 16;

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn simple_hierarchy(&self, cls: &'a ClassEntity) -> Result<bool, BadAlloc> {
        let mut chain = SmallList::<&'a ClassEntity, 16>::new();
        let mut current = cls;
        let mut simple = true;
        let mut known = false;
        loop {
            let fact = self.simple_hierarchies_.find(ptr::from_ref(current).cast());
            if fact != PointerMap::kMissing {
                simple = fact == 1;
                known = true;
                break;
            }
            let Some(node) = current.bases.get() else {
                break;
            };
            if node.next.is_null() {
                if node.is_virtual.get() {
                    simple = false;
                    break;
                }
                crate::compat::cpp_try!(chain.push(current));
                current = node.class();
                continue;
            }
            self.base_path_memo_.clear();
            let mut stack = SmallList::<&'a ClassEntity, 16>::new();
            crate::compat::cpp_try!(stack.push(current));
            while simple && let Some(next) = stack.pop() {
                let mut edge = next.bases.get();
                while let Some(edge_ref) = edge {
                    let inner = edge_ref.class();
                    if edge_ref.is_virtual.get()
                        || self.base_path_memo_.find(ptr::from_ref(inner).cast())
                            != PointerMap::kMissing
                    {
                        simple = false;
                        break;
                    }
                    crate::compat::cpp_try!(
                        self.base_path_memo_.set(ptr::from_ref(inner).cast(), 1)
                    );
                    crate::compat::cpp_try!(stack.push(inner));
                    edge = edge_ref.next.get();
                }
            }
            break;
        }
        if !known && current.complete.get() {
            crate::compat::cpp_try!(
                self.simple_hierarchies_
                    .set(ptr::from_ref(current).cast(), if simple { 1 } else { 2 })
            );
        }
        for &item in chain.as_slice() {
            if item.complete.get() {
                crate::compat::cpp_try!(
                    self.simple_hierarchies_
                        .set(ptr::from_ref(item).cast(), if simple { 1 } else { 2 })
                );
            }
        }
        Ok(simple)
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn base_path_facts(
        &self,
        base: &'a ClassEntity,
        derived: &'a ClassEntity,
        location: u32,
    ) -> Result<u32, AnalyzerFailure> {
        let one = 1 | Self::kNonVirtualBasePath;
        if ptr::eq(base, derived) || crate::compat::cpp_try!(self.simple_hierarchy(derived)) {
            return Ok(one);
        }
        let bottom = crate::compat::cpp_try!(self.chain_bottom(derived));
        if ptr::eq(base, bottom) {
            return Ok(one);
        }
        let fact = crate::compat::cpp_try!(self.base_table_fact(bottom, base, location));
        if fact >= 0 {
            return Ok(if fact != 0 {
                fact as u32
            } else if !ptr::eq(bottom, derived) {
                one
            } else {
                0
            });
        }
        let mut virtual_chain = false;
        let mut cls = derived;
        while !ptr::eq(cls, base) {
            let Some(node) = cls.bases.get() else {
                return Ok(0);
            };
            if !node.next.is_null() {
                self.base_path_memo_.clear();
                let mut shared = 0;
                let below = crate::compat::cpp_try!(self.base_paths(
                    base,
                    cls,
                    &self.base_path_memo_,
                    &mut shared,
                    location,
                ));
                if below == 0 {
                    return Ok(0);
                }
                let paths = (below & Self::kBasePathCount).wrapping_add(shared);
                return Ok((if paths < 2 { paths } else { 2 })
                    | if virtual_chain {
                        Self::kVirtualBasePath
                    } else {
                        below & (Self::kVirtualBasePath | Self::kNonVirtualBasePath)
                    });
            }
            virtual_chain = virtual_chain || node.is_virtual.get();
            cls = node.class();
        }
        Ok(if virtual_chain {
            1 | Self::kVirtualBasePath
        } else {
            one
        })
    }

    pub(super) fn chain_bottom(&self, cls: &'a ClassEntity) -> Result<&'a ClassEntity, BadAlloc> {
        let mut chain = SmallList::<&'a ClassEntity, 16>::new();
        let mut current = cls;
        let bottom;
        loop {
            let known = self.chain_bottoms_.find(ptr::from_ref(current).cast());
            if known != PointerMap::kMissing {
                bottom = self.chain_bottom_list_.at(known as usize);
                break;
            }
            let Some(node) = current.bases.get() else {
                bottom = current;
                break;
            };
            if !node.next.is_null() || node.is_virtual.get() {
                bottom = current;
                break;
            }
            crate::compat::cpp_try!(chain.push(current));
            current = node.class();
        }
        let index = self.chain_bottom_list_.len() as u32;
        let mut kept = false;
        for &item in chain.as_slice() {
            if item.complete.get() {
                crate::compat::cpp_try!(self.chain_bottoms_.set(ptr::from_ref(item).cast(), index));
                kept = true;
            }
        }
        if kept {
            crate::compat::cpp_try!(self.chain_bottom_list_.push(bottom));
        }
        Ok(bottom)
    }

    pub(super) fn base_table_fact(
        &self,
        cls: &'a ClassEntity,
        base: &'a ClassEntity,
        location: u32,
    ) -> Result<i32, AnalyzerFailure> {
        if !cls.complete.get() {
            return Ok(-1);
        }
        let state = self.base_tables_.find(ptr::from_ref(cls).cast());
        if state == 2
            || (state == PointerMap::kMissing
                && !crate::compat::cpp_try!(self.build_base_table(cls, location)))
        {
            return Ok(-1);
        }
        let fact = self.base_table_.find(&EntityPair {
            first: ptr::from_ref(&cls.base),
            second: ptr::from_ref(&base.base),
        });
        Ok(fact.map_or(0, |v| v as i32))
    }

    pub(super) fn build_base_table(
        &self,
        cls: &'a ClassEntity,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        crate::compat::cpp_try!(self.check_stack(location));
        self.base_path_memo_.clear();
        self.table_order_.clear();
        self.table_stack_.clear();
        crate::compat::cpp_try!(self.table_stack_.push((cls, cls.bases.get())));
        crate::compat::cpp_try!(self.base_path_memo_.set(ptr::from_ref(cls).cast(), 0));
        while !self.table_stack_.is_empty() {
            let last = self.table_stack_.len() - 1;
            let (top, edge) = self.table_stack_.at(last);
            let Some(edge) = edge else {
                crate::compat::cpp_try!(self.table_order_.push(top));
                self.table_stack_.pop();
                continue;
            };
            self.table_stack_.set_at(last, (top, edge.next.get()));
            let next = edge.class();
            if self.base_path_memo_.find(ptr::from_ref(next).cast()) != PointerMap::kMissing {
                continue;
            }
            crate::compat::cpp_try!(self.base_path_memo_.set(ptr::from_ref(next).cast(), 0));
            crate::compat::cpp_try!(self.table_stack_.push((next, next.bases.get())));
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_.base_steps.set(
                self.graph_
                    .base_steps
                    .get()
                    .wrapping_add(self.table_order_.len() as u64),
            );
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .base_steps
                .update(|mut counter| *counter.add_value(self.table_order_.len() as u64));
        }
        const kBudget: usize = 1 << 18;
        if self
            .base_table_
            .size()
            .wrapping_add(self.table_order_.len())
            > kBudget
        {
            crate::compat::cpp_try!(self.base_tables_.set(ptr::from_ref(cls).cast(), 2));
            return Ok(false);
        }
        let count = self.table_order_.len();
        for k in 0..count {
            let item = self.table_order_.at(k);
            crate::compat::cpp_try!(
                self.base_path_memo_
                    .set(ptr::from_ref(item).cast(), (count - 1 - k) as u32)
            );
        }
        crate::compat::cpp_try!(self.table_facts_.assign(count, 0));
        self.table_facts_
            .set_at(0, (1 | Self::kNonVirtualBasePath) as u8);
        let mut k = count;
        while k > 0 {
            k -= 1;
            let above = self.table_facts_.at(count - 1 - k);
            let mut next_edge = self.table_order_.at(k).bases.get();
            while let Some(edge) = next_edge {
                let index = self
                    .base_path_memo_
                    .find(ptr::from_ref(edge.class()).cast()) as usize;
                let below = self.table_facts_.at(index);
                let mut paths = below as u32 & Self::kBasePathCount;
                let mut flags = below as u32 & !Self::kBasePathCount;
                if edge.is_virtual.get() {
                    paths = paths.wrapping_add(if flags & kCountedVirtualBase != 0 {
                        0
                    } else {
                        1
                    });
                    flags |= Self::kVirtualBasePath | kCountedVirtualBase;
                } else {
                    paths = paths.wrapping_add(above as u32 & Self::kBasePathCount);
                    flags |= above as u32 & (Self::kVirtualBasePath | Self::kNonVirtualBasePath);
                }
                self.table_facts_
                    .set_at(index, ((if paths < 2 { paths } else { 2 }) | flags) as u8);
                next_edge = edge.next.get();
            }
        }
        let mut k = 0;
        while k + 1 < count {
            crate::compat::cpp_try!(self.base_table_.insert(
                &EntityPair {
                    first: ptr::from_ref(&cls.base),
                    second: ptr::from_ref(&self.table_order_.at(k).base),
                },
                &(self.table_facts_.at(count - 1 - k) & !(kCountedVirtualBase as u8)),
            ));
            k += 1;
        }
        crate::compat::cpp_try!(self.base_tables_.set(ptr::from_ref(cls).cast(), 1));
        Ok(true)
    }

    pub(super) fn base_paths(
        &self,
        base: &'a ClassEntity,
        cls: &'a ClassEntity,
        memo: &Slot<PointerMap>,
        shared: &mut u32,
        location: u32,
    ) -> Result<u32, AnalyzerFailure> {
        let known = memo.find(ptr::from_ref(cls).cast());
        if known != PointerMap::kMissing {
            return Ok(known & !kCountedVirtualBase);
        }
        crate::compat::cpp_try!(self.check_stack(location));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .base_steps
                .set(self.graph_.base_steps.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .base_steps
                .update(|mut counter| *counter.pre_increment());
        }
        let mut count = 0u32;
        let mut facts = 0u32;
        let mut next_node = cls.bases.get();
        while let Some(node) = next_node {
            let next = node.class();
            let below = if ptr::eq(next, base) {
                1 | Self::kNonVirtualBasePath
            } else {
                crate::compat::cpp_try!(self.base_paths(base, next, memo, shared, location))
            };
            if !node.is_virtual.get() {
                count = count.wrapping_add(below & Self::kBasePathCount);
                facts |= below & (Self::kVirtualBasePath | Self::kNonVirtualBasePath);
                next_node = node.next.get();
                continue;
            }
            if below == 0 {
                next_node = node.next.get();
                continue;
            }
            facts |= Self::kVirtualBasePath;
            let mark = memo.find(ptr::from_ref(next).cast());
            if mark != PointerMap::kMissing && mark & kCountedVirtualBase != 0 {
                next_node = node.next.get();
                continue;
            }
            *shared = shared.wrapping_add(below & Self::kBasePathCount);
            *shared = if *shared < 2 { *shared } else { 2 };
            crate::compat::cpp_try!(
                memo.set(ptr::from_ref(next).cast(), below | kCountedVirtualBase)
            );
            next_node = node.next.get();
        }
        facts |= if count < 2 { count } else { 2 };
        crate::compat::cpp_try!(memo.set(ptr::from_ref(cls).cast(), facts));
        Ok(facts)
    }
}

use super::ast_expressions_h::{BinaryExpr, Expr};
use super::conversions_h::{ClassOfRef, ConversionRules, IsVoid, MemberClassOf, Operand};
use super::entity_records_h::Entity;
use super::expression_facts_h::{
    ConversionDraft, ConversionRank, ExprFacts, ValueCategory, ValueConversion, kBaseCast,
    kBoundMember, kNullLiteral, kReferenceCast,
};
use super::fundamental_type_h::FundamentalType;
use super::semantic_types_h::{Type, TypeKind, kConst};
use super::token_kind_h::TokenKind;

fn IsPointer(ty: &Type) -> bool {
    ty.unqualified_type().kind == TypeKind::Pointer
}
fn IsMemberPointer(ty: &Type) -> bool {
    ty.unqualified_type().kind == TypeKind::MemberPointer
}
fn IsNullptrType(mut ty: &Type) -> bool {
    ty = ty.unqualified_type();
    ty.kind == TypeKind::Fundamental && ty.fundamental == FundamentalType::NullptrT
}

impl<'a> Analyzer<'a> {
    fn decayed_operand(&self, operand: Operand<'a>) -> Result<&'a Type, BadAlloc> {
        let r#type = operand.r#type.must();
        if r#type.kind == TypeKind::Array {
            return if self.conversions().array_decays(operand.category) {
                self.types_.pointer(r#type.element_type().must())
            } else {
                Ok(r#type)
            };
        }
        if r#type.kind == TypeKind::Function {
            return self.types_.pointer(r#type);
        }
        Ok(r#type.unqualified_type())
    }

    #[inline(never)]
    pub(super) fn member_pointer_access(
        &self,
        expr: Node<'a, BinaryExpr>,
        left: &'a ExprFacts,
        right: &'a ExprFacts,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let left_expr = expr.get().left.get().must();
        let right_expr = expr.get().right.get().must();
        if !crate::compat::cpp_try!(self.check_resolved(left_expr)) {
            return Ok(None);
        }
        let member_pointer = crate::compat::cpp_try!(self.decayed(right));
        if !IsMemberPointer(member_pointer) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.base_.location,
                Message::new(c"right operand of .* or ->* is not a pointer to member"),
                false,
            ));
            return Ok(None);
        }
        crate::compat::cpp_try!(self.convert_operand(right_expr, member_pointer));
        let mut object = left.r#type.get().must();
        let mut category = left.category();
        if expr.op == TokenKind::OP_ARROWSTAR {
            let pointer = crate::compat::cpp_try!(self.decayed(left));
            if !IsPointer(pointer) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr.base_.location,
                    Message::new(c"left operand of ->* is not a pointer"),
                    false,
                ));
                return Ok(None);
            }
            crate::compat::cpp_try!(self.convert_operand(left_expr, pointer));
            object = pointer.element_type().must();
            category = ValueCategory::LValue;
        }
        let (Some(cls), Some(owner)) = (
            ClassOfRef(object),
            ClassOfRef(member_pointer.owner_type().must()),
        ) else {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.base_.location,
                Message::new(c"object and pointer to member classes do not match"),
                false,
            ));
            return Ok(None);
        };
        if !ptr::eq(cls, owner)
            && !crate::compat::cpp_try!(self.conversions().is_base_of(Some(owner), Some(cls)))
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.base_.location,
                Message::new(c"object and pointer to member classes do not match"),
                false,
            ));
            return Ok(None);
        }
        if !ptr::eq(cls, owner) {
            if crate::compat::cpp_try!(self.base_path_facts(owner, cls, expr.base_.location))
                & Self::kBasePathCount
                > 1
            {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr.base_.location,
                    Message::new(c"a pointer to member of an ambiguous base class of the object"),
                    false,
                ));
                return Ok(None);
            }
            crate::compat::cpp_try!(self.check_base_access(
                Some(cls),
                Some(owner),
                self.expression_scope_.get().map(ArenaNode::as_ref),
                expr.base_.location,
            ));
            if self.failed() {
                return Ok(None);
            }
        }
        let member = member_pointer.element_type().must();
        if member.kind == TypeKind::Function {
            crate::compat::cpp_try!(self.potential_use(left_expr, None, false));
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(member),
                ValueCategory::PRValue,
            ));
            facts.or_flags(kBoundMember);
            return Ok(Some(facts.as_ref()));
        }
        let qualified = crate::compat::cpp_try!(self.types_.qualified(member, object.cv));
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(qualified),
            if category == ValueCategory::LValue {
                ValueCategory::LValue
            } else {
                ValueCategory::XValue
            },
        ));
        facts.set_potential_result(expr.op == TokenKind::OP_DOTSTAR && left.potential_result());
        Ok(Some(facts.as_ref()))
    }

    #[inline(never)]
    pub(super) fn member_pointer_cast(
        &self,
        expr: Node<'a, Expr>,
        source: &'a ExprFacts,
        from: &'a Type,
        goal: &'a Type,
        c_style: bool,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let mut conversion = ConversionDraft::zeroed();
        let mut hierarchy = 0;
        let kept = if c_style && IsMemberPointer(from) {
            crate::compat::cpp_try!(
                self.types_
                    .member_pointer(goal.owner_type().must(), from.element_type().must(),)
            )
        } else {
            goal
        };
        if crate::compat::cpp_try!(self.conversions().implicit(
            &Self::operand_of(source),
            goal,
            true,
            &mut conversion,
        )) {
            crate::compat::cpp_try!(self.check_conversion_access(
                DraftView::from_ref(source),
                &conversion,
                expr.location,
                !c_style,
            ));
        } else if !ptr::eq(kept, goal)
            && crate::compat::cpp_try!(self.conversions().implicit(
                &Self::operand_of(source),
                kept,
                true,
                &mut conversion,
            ))
        {
            crate::compat::cpp_try!(self.check_conversion_access(
                DraftView::from_ref(source),
                &conversion,
                expr.location,
                false,
            ));
            conversion.target = Some(goal.canonical_type());
            conversion.result = Some(goal.canonical_type());
        } else {
            let derived = if IsMemberPointer(from) {
                ClassOfRef(from.owner_type().must())
            } else {
                None
            };
            let base = ClassOfRef(goal.owner_type().must());
            let (Some(derived), Some(base)) = (derived, base) else {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr.location,
                    Message::new(c"invalid conversion to a pointer to member"),
                    false,
                ));
                return Ok(None);
            };
            if !crate::compat::cpp_try!(self.conversions().is_base_of(Some(base), Some(derived)))
                || !ptr::eq(
                    from.element_type().must().unqualified_type(),
                    goal.element_type().must().unqualified_type(),
                )
                || (!c_style
                    && (from.element_type().must().cv & !goal.element_type().must().cv) != 0)
            {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr.location,
                    Message::new(c"invalid conversion to a pointer to member"),
                    false,
                ));
                return Ok(None);
            }
            if !crate::compat::cpp_try!(self.require_complete(Some(derived))) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr.location,
                    Message::new(c"a member-pointer conversion with an incomplete derived class"),
                    false,
                ));
                return Ok(None);
            }
            let paths = crate::compat::cpp_try!(self.base_path_facts(base, derived, expr.location));
            if (paths & Self::kBasePathCount) != 1 || (paths & Self::kVirtualBasePath) != 0 {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr.location,
                    Message::new(
                        c"a cast to a pointer to member of an ambiguous or virtual base class"
                    ),
                    false,
                ));
                return Ok(None);
            }
            if !c_style {
                crate::compat::cpp_try!(self.check_base_access(
                    Some(derived),
                    Some(base),
                    self.expression_scope_.get().map(ArenaNode::as_ref),
                    expr.location,
                ));
            }
            conversion.target = Some(goal);
            conversion.result = Some(goal);
            conversion.rank = ConversionRank::Conversion;
            hierarchy = kBaseCast;
        }
        if self.failed() {
            return Ok(None);
        }
        crate::compat::cpp_try!(self.record_conversion(source, &conversion));
        let facts =
            crate::compat::cpp_try!(self.new_facts_node(expr, Some(goal), ValueCategory::PRValue,));
        facts.or_flags(kReferenceCast | hierarchy);
        facts.set_tagged_p2(|f| &f.data, Some(goal));
        Ok(Some(facts.as_ref()))
    }

    pub(super) fn static_member_pointer_cast(
        &self,
        source: &'a ExprFacts,
        from: &'a Type,
        goal: &'a Type,
    ) -> Result<bool, AnalyzerFailure> {
        let mut conversion = ConversionDraft::zeroed();
        if !IsMemberPointer(from)
            || crate::compat::cpp_try!(self.conversions().implicit(
                &Self::operand_of(source),
                goal,
                true,
                &mut conversion,
            ))
        {
            return Ok(true);
        }
        if ConversionRules::<AnalyzerFailure>::const_castable(from, goal) {
            return Ok(false);
        }
        let derived = ClassOfRef(from.owner_type().must());
        let base = ClassOfRef(goal.owner_type().must());
        let (Some(derived), Some(base)) = (derived, base) else {
            return Ok(false);
        };
        Ok(ptr::eq(
            from.element_type().must().unqualified_type(),
            goal.element_type().must().unqualified_type(),
        ) && (ptr::eq(derived, base)
            || crate::compat::cpp_try!(self.conversions().is_base_of(Some(base), Some(derived)))
            || crate::compat::cpp_try!(self.conversions().is_base_of(Some(derived), Some(base)))))
    }

    #[inline(never)]
    pub(super) fn member_subobject(
        &self,
        expr: Node<'a, Expr>,
        member: GraphRef<'a, Entity>,
        cls: &'a ClassEntity,
        naming: Option<&'a ClassEntity>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(naming) = naming else {
            return Ok(true);
        };
        let home = MemberClassOf(member.get());
        let ambiguous = (!ptr::eq(naming, cls)
            && crate::compat::cpp_try!(self.base_path_facts(naming, cls, location))
                & Self::kBasePathCount
                > 1)
            || match home {
                Some(home) if !ptr::eq(home, naming) => {
                    crate::compat::cpp_try!(self.base_path_facts(home, naming, location))
                        & Self::kBasePathCount
                        > 1
                }
                _ => false,
            };
        if ambiguous {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"a non-static member of an ambiguous base class subobject"),
                false,
            ));
            return Ok(false);
        }
        if !ptr::eq(naming, cls) {
            crate::compat::cpp_try!(self.check_base_access(
                Some(cls),
                Some(naming),
                self.expression_scope_.get().map(ArenaNode::as_ref),
                location,
            ));
            if self.failed() {
                return Ok(false);
            }
        }
        if !ptr::eq(naming, cls)
            && home.is_none_or(|home| !ptr::eq(naming, home))
            && self.naming_index_.find(expr.as_ptr().cast()) == PointerMap::kMissing
        {
            crate::compat::cpp_try!(
                self.naming_index_
                    .set(expr.as_ptr().cast(), self.namings_.len() as u32)
            );
            crate::compat::cpp_try!(self.namings_.push(naming));
        }
        Ok(true)
    }

    pub(super) fn check_conversion_access(
        &self,
        from: &DraftView<'a, ExprFacts>,
        conversion: &ConversionDraft<'a>,
        location: u32,
        access: bool,
    ) -> Result<(), AnalyzerFailure> {
        if conversion.ambiguous {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"the selected argument conversion is ambiguous"),
                false,
            ));
            return Ok(());
        }
        let Some(result_type) = conversion.result else {
            return Ok(());
        };
        if conversion.second != ValueConversion::DerivedToBase
            && conversion.second != ValueConversion::MemberToDerived
        {
            return Ok(());
        }
        let mut source = from.link_ref(|f| &f.r#type).must().unqualified_type();
        let mut target = result_type.unqualified_type();
        let member = conversion.second == ValueConversion::MemberToDerived;
        if member {
            std::mem::swap(&mut source, &mut target);
            source = source.owner_type().must();
            target = target.owner_type().must();
        } else if (source.kind == TypeKind::Pointer || source.kind == TypeKind::Array)
            && target.kind == TypeKind::Pointer
        {
            source = source.element_type().must();
            target = target.element_type().must();
        }
        let (Some(derived), Some(base)) = (ClassOfRef(source), ClassOfRef(target)) else {
            return Ok(());
        };
        if ptr::eq(derived, base) {
            return Ok(());
        }
        if !member {
            crate::compat::cpp_try!(self.upcast_base(derived, base, access, location));
            return Ok(());
        }
        let paths = crate::compat::cpp_try!(self.base_path_facts(base, derived, location));
        if paths & Self::kBasePathCount > 1 {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"conversion to an ambiguous base class"),
                false,
            ));
            return Ok(());
        }
        if paths & Self::kVirtualBasePath != 0 {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(
                    c"a pointer to member of a virtual base class converted to a derived class's"
                ),
                false,
            ));
            return Ok(());
        }
        if access {
            crate::compat::cpp_try!(self.check_base_access(
                Some(derived),
                Some(base),
                self.expression_scope_.get().map(ArenaNode::as_ref),
                location,
            ));
        }
        Ok(())
    }

    pub(super) fn upcast_base(
        &self,
        derived: &'a ClassEntity,
        base: &'a ClassEntity,
        access: bool,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if ptr::eq(derived, base) {
            return Ok(true);
        }
        if crate::compat::cpp_try!(self.base_path_facts(base, derived, location))
            & Self::kBasePathCount
            > 1
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"conversion to an ambiguous base class"),
                false,
            ));
            return Ok(false);
        }
        if access {
            crate::compat::cpp_try!(self.check_base_access(
                Some(derived),
                Some(base),
                self.expression_scope_.get().map(ArenaNode::as_ref),
                location,
            ));
        }
        Ok(!self.failed())
    }

    pub(super) fn downcast_base(
        &self,
        base: &'a ClassEntity,
        derived: &'a ClassEntity,
        access: bool,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let facts = crate::compat::cpp_try!(self.base_path_facts(base, derived, location));
        if facts & Self::kVirtualBasePath == 0 && facts & Self::kBasePathCount <= 1 {
            if access {
                crate::compat::cpp_try!(self.check_base_access(
                    Some(derived),
                    Some(base),
                    self.expression_scope_.get().map(ArenaNode::as_ref),
                    location,
                ));
            }
            return Ok(!self.failed());
        }
        crate::compat::cpp_try!(Self::substitution_error(
            self,
            location,
            Message::new(if facts & Self::kVirtualBasePath != 0 {
                c"a cast from a virtual base class to its derived class"
            } else {
                c"a cast from an ambiguous base class to its derived class"
            }),
            false,
        ));
        Ok(false)
    }

    pub(super) fn cv_combined(
        &self,
        mut left: &'a Type,
        mut right: &'a Type,
    ) -> Result<Option<&'a Type>, BadAlloc> {
        let mut levels = SmallList::<&'a Type, 8>::new();
        let mut qualifiers = SmallList::<u8, 8>::new();
        left = left.unqualified_type();
        right = right.unqualified_type();
        while (left.kind == TypeKind::Pointer || left.kind == TypeKind::MemberPointer)
            && left.kind == right.kind
        {
            if left.kind == TypeKind::MemberPointer
                && !ptr::eq(left.owner_type().must(), right.owner_type().must())
            {
                return Ok(None);
            }
            let left_elem = left.element_type().must();
            let right_elem = right.element_type().must();
            let united = left_elem.cv | right_elem.cv;
            if united != left_elem.cv || united != right_elem.cv {
                for k in 0..qualifiers.len() {
                    qualifiers[k] |= kConst;
                }
            }
            crate::compat::cpp_try!(levels.push(left));
            crate::compat::cpp_try!(qualifiers.push(united));
            left = left_elem.unqualified_type();
            right = right_elem.unqualified_type();
        }
        if levels.is_empty() || !ptr::eq(left, right) || left.kind == TypeKind::Array {
            return Ok(None);
        }
        let mut result = left;
        let mut k = levels.len();
        while k > 0 {
            k -= 1;
            let element = crate::compat::cpp_try!(self.types_.qualified(result, qualifiers[k]));
            let level = levels[k];
            result = if level.kind == TypeKind::Pointer {
                crate::compat::cpp_try!(self.types_.pointer(element))
            } else {
                crate::compat::cpp_try!(
                    self.types_
                        .member_pointer(level.owner_type().must(), element)
                )
            };
        }
        Ok(Some(result))
    }

    #[inline(always)]
    pub(super) fn composite_pointer_views(
        &self,
        left: &DraftView<'a, ExprFacts>,
        right: &DraftView<'a, ExprFacts>,
        comparison: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        self.composite_pointer(
            Operand {
                r#type: left.link_ref(|f| &f.r#type),
                category: left.category(),
                flags: left.flags() as u16,
            },
            Operand {
                r#type: right.link_ref(|f| &f.r#type),
                category: right.category(),
                flags: right.flags() as u16,
            },
            comparison,
        )
    }

    #[inline(never)]
    pub(super) fn composite_pointer(
        &self,
        left: Operand<'a>,
        right: Operand<'a>,
        comparison: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let mut ta = self.decayed_operand(left)?;
        let mut tb = self.decayed_operand(right)?;
        let a_nullptr = IsNullptrType(ta);
        let b_nullptr = IsNullptrType(tb);
        let a_null_constant = u32::from(left.flags) & kNullLiteral != 0;
        let b_null_constant = u32::from(right.flags) & kNullLiteral != 0;
        if self.c_source_.get() && (a_nullptr || b_nullptr) {
            let other = if a_nullptr { tb } else { ta };
            if IsPointer(other) {
                return Ok(Some(other));
            }
            return Ok(
                if (a_nullptr && b_nullptr)
                    || (comparison
                        && if a_nullptr {
                            b_null_constant
                        } else {
                            a_null_constant
                        })
                {
                    self.types_.fundamental_ref(FundamentalType::NullptrT)
                } else {
                    None
                },
            );
        }
        let a_null = a_null_constant || a_nullptr;
        let b_null = b_null_constant || b_nullptr;
        if a_null && b_null {
            if self.c_source_.get() && IsPointer(ta) && !IsPointer(tb) {
                return Ok(Some(ta));
            }
            return Ok(Some(if IsNullptrType(ta) { ta } else { tb }));
        }
        if a_null {
            return Ok((IsPointer(tb) || IsMemberPointer(tb)).then_some(tb));
        }
        if b_null {
            return Ok((IsPointer(ta) || IsMemberPointer(ta)).then_some(ta));
        }
        if ptr::eq(ta, tb) {
            return Ok(Some(ta));
        }
        if IsMemberPointer(ta) && IsMemberPointer(tb) {
            let ca = ClassOfRef(ta.owner_type().must());
            let cb = ClassOfRef(tb.owner_type().must());
            if let (Some(ca), Some(cb)) = (ca, cb)
                && !ptr::eq(ca, cb)
            {
                if crate::compat::cpp_try!(self.conversions().is_base_of(Some(ca), Some(cb))) {
                    ta = crate::compat::cpp_try!(
                        self.types_
                            .member_pointer(tb.owner_type().must(), ta.element_type().must(),)
                    );
                } else if crate::compat::cpp_try!(self.conversions().is_base_of(Some(cb), Some(ca)))
                {
                    tb = crate::compat::cpp_try!(
                        self.types_
                            .member_pointer(ta.owner_type().must(), tb.element_type().must(),)
                    );
                } else {
                    return Ok(None);
                }
                if ptr::eq(ta, tb) {
                    return Ok(Some(ta));
                }
            }
            if crate::compat::cpp_try!(
                self.conversions()
                    .function_conversion(ta.element_type().must(), tb.element_type().must(),)
            ) {
                return Ok(Some(tb));
            }
            if crate::compat::cpp_try!(
                self.conversions()
                    .function_conversion(tb.element_type().must(), ta.element_type().must(),)
            ) {
                return Ok(Some(ta));
            }
            if ConversionRules::<AnalyzerFailure>::qualification_convertible(ta, tb) {
                return Ok(Some(tb));
            }
            if ConversionRules::<AnalyzerFailure>::qualification_convertible(tb, ta) {
                return Ok(Some(ta));
            }
            return Ok(if comparison {
                crate::compat::cpp_try!(self.cv_combined(ta, tb))
            } else {
                None
            });
        }
        if !IsPointer(ta) || !IsPointer(tb) {
            return Ok(None);
        }
        let a = ta.element_type().must();
        let b = tb.element_type().must();
        let rules = self.conversions();
        if self.c_source_.get() && (a.kind == TypeKind::Array || b.kind == TypeKind::Array) {
            return rules.c_array_pointer_composite(a, b);
        }
        let cv = a.cv | b.cv;
        if self.c_source_.get()
            && rules.c_type_compatible(a.unqualified_type(), b.unqualified_type(), false)?
        {
            let composite = rules.c_composite_type(a.unqualified_type(), b.unqualified_type())?;
            let qualified = self.types_.qualified(composite, cv)?;
            return Ok(Some(self.types_.pointer(qualified)?));
        }
        if crate::compat::cpp_try!(self.conversions().function_conversion(a, b)) {
            return Ok(Some(tb));
        }
        if crate::compat::cpp_try!(self.conversions().function_conversion(b, a)) {
            return Ok(Some(ta));
        }
        if IsVoid(a) || IsVoid(b) {
            if self.c_source_.get()
                || ((IsVoid(a) || a.kind != TypeKind::Function)
                    && (IsVoid(b) || b.kind != TypeKind::Function))
            {
                let void = self.types_.fundamental_ref(FundamentalType::Void).must();
                let qualified = crate::compat::cpp_try!(self.types_.qualified(void, cv));
                return Ok(Some(crate::compat::cpp_try!(
                    self.types_.pointer(qualified)
                )));
            }
            return Ok(None);
        }
        if ptr::eq(a.unqualified_type(), b.unqualified_type()) {
            let qualified =
                crate::compat::cpp_try!(self.types_.qualified(a.unqualified_type(), cv));
            return Ok(Some(crate::compat::cpp_try!(
                self.types_.pointer(qualified)
            )));
        }
        if self.c_source_.get() {
            if !ConversionRules::<AnalyzerFailure>::c_pointer_extension(a, b) {
                return Ok(None);
            }
            let void = self.types_.fundamental_ref(FundamentalType::Void).must();
            let qualified = crate::compat::cpp_try!(self.types_.qualified(void, cv));
            return Ok(Some(crate::compat::cpp_try!(
                self.types_.pointer(qualified)
            )));
        }
        if ConversionRules::<AnalyzerFailure>::qualification_convertible(ta, tb) {
            return Ok(Some(tb));
        }
        if ConversionRules::<AnalyzerFailure>::qualification_convertible(tb, ta) {
            return Ok(Some(ta));
        }
        if let (Some(ca), Some(cb)) = (ClassOfRef(a), ClassOfRef(b)) {
            if crate::compat::cpp_try!(self.conversions().is_base_of(Some(ca), Some(cb))) {
                let qualified =
                    crate::compat::cpp_try!(self.types_.qualified(a.unqualified_type(), cv));
                return Ok(Some(crate::compat::cpp_try!(
                    self.types_.pointer(qualified)
                )));
            }
            if crate::compat::cpp_try!(self.conversions().is_base_of(Some(cb), Some(ca))) {
                let qualified =
                    crate::compat::cpp_try!(self.types_.qualified(b.unqualified_type(), cv));
                return Ok(Some(crate::compat::cpp_try!(
                    self.types_.pointer(qualified)
                )));
            }
        }
        Ok(crate::compat::cpp_try!(self.cv_combined(ta, tb)))
    }
}
