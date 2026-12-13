//! Translation of dev/src/sema/layout.cpp. The original class layout, bit-field
//! units and empty-subobject walks share their persistent Analyzer scratch.
#![forbid(unsafe_code)]
use super::analyzer_h::{Analyzer, AnalyzerFailure, BitRun, BitRunField};
use super::ast_expressions_h::{Expr, ExprKind, ParenExpr, TypeTraitExpr, UnaryExpr};
use super::conversions_h::IsVoid;
use super::declaration_records_h::{EmptySubobject, EmptyWalk, LayoutFrame, Specifiers};
use super::entity_records_h::{
    BaseClass, ClassEntity, DataMember, Entity, EnumEntity, FactState, VariableEntity,
};
use super::expression_facts_h::{ExprFacts, ValueCategory, kBitField, kSpecializationQuery};
use super::fundamental_type_cpp::FundamentalTypeSizeForTarget;
use super::fundamental_type_h::FundamentalType;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, Scope};
use super::semantic_types_h::{Type, TypeKind, kAtomic, kVolatile};
use super::target_model_h::{Target, bit_int_alignment, bit_int_bytes, data_layout, is_i386};
use super::template_records_h::TemplateRole;
use super::token_kind_h::TokenKind;
use super::vtable_records_h::{NonVirtualAlignment, VirtualBaseCount, VirtualBaseView};
use crate::compat::arena_h::ArenaNode;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use crate::compat::vector;
use std::{ffi::c_void, ptr};

fn is_specialization_type(r#type: &Type) -> bool {
    r#type
        .unqualified_type()
        .class_entity()
        .and_then(|cls| cls.templ.get())
        .is_some_and(|templ| templ.role.get() == TemplateRole::Specialization)
}

fn RoundUp(value: u64, alignment: u64) -> u64 {
    value
        .wrapping_add(alignment)
        .wrapping_sub(1)
        .wrapping_div(alignment)
        .wrapping_mul(alignment)
}
fn BitFieldPositionAlignment(requested: u64, pack: u64, target: Target) -> u64 {
    if pack == 0 || requested <= pack {
        return requested;
    }
    if target == Target::Linux || target == Target::AArch64Linux {
        pack
    } else {
        0
    }
}

fn ElementClass<'t>(mut r#type: &'t Type, count: &mut u64) -> Option<&'t ClassEntity> {
    *count = 1;
    r#type = r#type.unqualified_type();
    while let Some(element) = r#type.array_element() {
        *count = count.wrapping_mul(r#type.bound);
        r#type = element.unqualified_type();
    }
    r#type.class_entity()
}
fn PackableElement(element: &ClassEntity) -> bool {
    !element.non_pod.get() || element.packed.get()
}

fn MemberVariable(member: &DataMember) -> &Entity {
    member.variable.get().must()
}
const kLayoutWork: u64 = 1u64 << 20;
fn FirstOutsideGap(start: u64, size: u64, i: u64, begin: u64, end: u64) -> u64 {
    let at = start.wrapping_add(i.wrapping_mul(size));
    if at < begin || (end != u64::MAX && at.wrapping_add(size) > end) {
        return i;
    }
    if end == u64::MAX {
        u64::MAX
    } else {
        end.wrapping_sub(start) / size
    }
}
fn OverlappingDataSize(cls: &ClassEntity) -> u64 {
    let mut size = cls.nvsize.get();
    for vb in VirtualBaseView(cls) {
        let base = vb.base_record();
        let base_class = base.class();
        if !base_class.empty.get() {
            size = size.max(base.offset.get().wrapping_add(base_class.nvsize.get()));
        }
    }
    size
}

struct MemberLayout {
    data_bits: u64,
    size: u64,
    alignment: u64,
    union_size: u64,
}
impl<'a> Analyzer<'a> {
    pub(super) fn object_layout(
        &self,
        r#type: &'a Type,
        size: &mut u64,
        alignment: &mut u64,
    ) -> Result<bool, AnalyzerFailure> {
        if r#type.kind == TypeKind::Function
            || IsVoid(r#type)
            || (r#type.kind == TypeKind::Array && !r#type.has_array_bound())
        {
            return Ok(false);
        }
        if let Some(entity) = r#type.unqualified_type().class_entity()
            && !crate::compat::cpp_try!(self.require_complete(Some(entity)))
        {
            return Ok(false);
        }
        self.type_size(r#type, size, alignment, 0)
    }
    pub(super) fn member_offset(
        &self,
        member: &'a VariableEntity,
        offset: &mut u64,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(data_member) = member.data_member.get() else {
            return Ok(false);
        };
        let Some(owner_type) = member
            .base
            .owner
            .get()
            .and_then(|owner| owner.entity.get())
            .and_then(|entity| entity.r#type.get())
        else {
            return Ok(false);
        };
        let mut size = 0;
        let mut alignment = 0;
        if !crate::compat::cpp_try!(self.object_layout(owner_type, &mut size, &mut alignment)) {
            return Ok(false);
        }
        *offset = data_member.offset.get() / 8;
        Ok(true)
    }
    pub(super) fn record_alias_alignment(
        &self,
        specifiers: &Specifiers<'_>,
        declared: &'a Binding,
        own: u64,
    ) -> Result<(), AnalyzerFailure> {
        let r#type = declared.r#type.ptr().cast_const();
        let aligned = if own != 0 {
            own
        } else {
            u64::from(specifiers.alias_alignment)
        };
        if declared.kind == BindingKind::TypeAlias {
            if own != 0 || r#type == specifiers.r#type.map_or(ptr::null(), ptr::from_ref) {
                crate::compat::cpp_try!(
                    self.alias_alignments_
                        .set(ptr::from_ref(declared).cast(), aligned as u32)
                );
                declared.set_aligned_alias(true);
            }
            return Ok(());
        }
        let Some(variable) = declared.entity.get_as::<VariableEntity>() else {
            return Ok(());
        };
        if r#type.is_null() {
            return Ok(());
        }
        let var_type = variable.base.r#type.get().must();
        let variable_ptr = ptr::from_ref(variable);
        let spec_type = specifiers.r#type.map_or(ptr::null(), ptr::from_ref);
        if var_type.kind == TypeKind::Pointer && var_type.element.ptr() == spec_type {
            crate::compat::cpp_try!(self.aligned_variables_.set(
                variable_ptr.cast::<u8>().wrapping_add(1).cast(),
                aligned as u32,
            ));
            return Ok(());
        }
        if ptr::from_ref(var_type) != spec_type {
            return Ok(());
        }
        crate::compat::cpp_try!(
            self.aligned_variables_
                .set(variable_ptr.cast(), aligned as u32)
        );
        let mut size = 0;
        let mut natural = 0;
        if crate::compat::cpp_try!(self.object_layout(var_type, &mut size, &mut natural))
            && aligned > natural
        {
            crate::compat::cpp_try!(self.request_alignment(variable, aligned, None));
        }
        Ok(())
    }
    pub(super) fn declared_alignment(&self, declared: *const c_void, natural: u64) -> u64 {
        let aligned = self.alias_alignments_.find(declared);
        if aligned != PointerMap::kMissing {
            u64::from(aligned)
        } else {
            natural
        }
    }
    fn declared_member_alignment(&self, member: &DataMember, natural: u64) -> u64 {
        let aligned = self.aligned_variables_.find(member.variable.ptr().cast());
        if aligned != PointerMap::kMissing {
            u64::from(aligned)
        } else {
            natural
        }
    }
    pub(super) fn alias_alignment_of(&self, expr: Option<Node<'a, Expr>>, pointee: bool) -> u32 {
        let Some(mut e) = expr else {
            return 0;
        };
        while let Some(paren) = e.downcast::<ParenExpr>() {
            e = paren.get().inner.get();
        }
        if e.kind == ExprKind::Unary {
            let unary = e.cast::<UnaryExpr>();
            if unary.op == TokenKind::OP_STAR && !pointee {
                return self.alias_alignment_of(unary.get().operand.get(), true);
            }
            if unary.op == TokenKind::OP_AMP && pointee {
                return self.alias_alignment_of(unary.get().operand.get(), false);
            }
            return 0;
        }
        if e.kind != ExprKind::Id && e.kind != ExprKind::Member {
            return 0;
        }
        let Some(variable) = e
            .get()
            .facts
            .get()
            .and_then(|facts| facts.entity.get_as::<VariableEntity>())
        else {
            return 0;
        };
        let variable_ptr = ptr::from_ref(variable);
        let aligned = self.aligned_variables_.find(if pointee {
            variable_ptr.cast::<u8>().wrapping_add(1).cast()
        } else {
            variable_ptr.cast()
        });
        if aligned != PointerMap::kMissing {
            aligned
        } else {
            0
        }
    }
    pub(super) fn alignment_element_ref(
        mut ty: &Type,
        require_complete_array: bool,
    ) -> Option<&Type> {
        while let Some(element) = ty.array_element() {
            if require_complete_array && !ty.has_array_bound() && !ty.runtime_array() {
                return None;
            }
            ty = element;
        }
        Some(ty)
    }
    pub(super) fn alignment_element(ty: &Type, require_complete_array: bool) -> *const Type {
        Self::alignment_element_ref(ty, require_complete_array).map_or(ptr::null(), ptr::from_ref)
    }

    pub(super) fn c_expression_alignment(
        &self,
        expr: Node<'a, Expr>,
    ) -> Result<u32, AnalyzerFailure> {
        let mut designator = expr;
        while let Some(paren) = designator.downcast::<ParenExpr>() {
            designator = paren.get().inner.get();
        }
        let variable = if designator.kind == ExprKind::Id || designator.kind == ExprKind::Member {
            designator
                .get()
                .facts
                .get()
                .and_then(|facts| facts.entity.get_as::<VariableEntity>())
        } else {
            None
        };
        let Some(variable) = variable else {
            return Ok(self.alias_alignment_of(Some(designator), false));
        };
        let Some(member) = variable.data_member.get() else {
            return Ok(variable
                .alignment_request
                .get()
                .max(self.alias_alignment_of(Some(designator), false)));
        };
        if member.c_alignment.get() == 0 {
            let mut size = 0;
            let mut alignment = 0;
            let owner_type = variable
                .base
                .owner
                .get()
                .must()
                .entity
                .get()
                .must()
                .r#type
                .get()
                .must();
            if !self.type_size(owner_type, &mut size, &mut alignment, designator.location)? {
                return Ok(0);
            }
        }
        Ok(member.c_alignment.get())
    }

    #[inline(never)]
    pub(super) fn alignof_expression(
        &self,
        expr: Node<'a, TypeTraitExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, ExprFacts>>, AnalyzerFailure> {
        let ty;
        let declared;
        let expr_ref = expr.get();
        if let Some(written) = expr_ref.r#type.get() {
            ty = if self.c_source_.get() {
                self.c_type_query(written.get(), scope)?
            } else {
                self.type_id(written.get(), scope)?
            };
            declared = self.type_id_alignment_.get();
        } else {
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_add(1));
            let operand = self.typed_value(expr_ref.operand.get(), scope)?;
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_sub(1));
            let Some(operand) = operand else {
                return Ok(None);
            };
            if self.c_source_.get()
                && operand.category() != ValueCategory::PRValue
                && operand.flags() & kBitField != 0
            {
                Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    super::analyzer_h::Message::new(c"alignof of a bit-field"),
                    false,
                )?;
                return Ok(None);
            }
            ty = operand.r#type.get();
            declared = if self.c_source_.get() {
                if let Some(op_expr) = expr_ref.operand.get() {
                    self.c_expression_alignment(op_expr)?
                } else {
                    0
                }
            } else {
                self.alias_alignment_of(expr_ref.operand.get(), false)
            };
        }
        let Some(ty) = ty else {
            return Ok(None);
        };
        let object = Self::alignment_element_ref(
            if ty.is_reference() {
                ty.element_type().must()
            } else {
                ty
            },
            expr_ref.c_standard_alignof && !expr_ref.r#type.is_null(),
        );
        let mut size = 0;
        let mut alignment = 0;
        let valid = match object {
            Some(object) => {
                object.kind != TypeKind::Function
                    && !IsVoid(object)
                    && self.type_size(object, &mut size, &mut alignment, expr_ref.base_.location)?
            }
            None => false,
        };
        if !valid {
            Self::substitution_error(
                self,
                expr_ref.base_.location,
                super::analyzer_h::Message::new(c"alignof of an incomplete or function type"),
                object.is_some_and(|object| object.unqualified_type().class_entity().is_some()),
            )?;
            return Ok(None);
        }
        let facts = self.new_facts_node(
            expr.upcast(),
            self.types_
                .fundamental_ref(FundamentalType::UnsignedLongInt),
            ValueCategory::PRValue,
        )?;
        facts.set_value(if declared != 0 {
            u64::from(declared)
        } else {
            alignment
        });
        if !expr_ref.r#type.is_null() && is_specialization_type(ty) {
            facts.or_flags(kSpecializationQuery);
        }
        Ok(Some(facts))
    }
    fn member_size(
        &self,
        r#type: &'a Type,
        size: &mut u64,
        alignment: &mut u64,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let (queried, flexible) = if self.hosted_.get()
            && let Some(element) = r#type.array_element()
            && !r#type.has_array_bound()
            && r#type.owner.is_null()
            && self.template_depth_.get() == 0
        {
            (element, true)
        } else {
            (r#type, false)
        };
        if !crate::compat::cpp_try!(self.type_size(queried, size, alignment, location)) {
            return Ok(false);
        }
        if flexible {
            *size = 0;
        }
        Ok(true)
    }
    #[inline(never)]
    pub(super) fn type_size(
        &self,
        r#type: &'a Type,
        size: &mut u64,
        alignment: &mut u64,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        crate::compat::cpp_try!(Self::check_stack(self, location));
        if r#type.cv & kAtomic != 0 {
            if !crate::compat::cpp_try!(self.type_size(
                r#type.unqualified_type(),
                size,
                alignment,
                location,
            )) {
                return Ok(false);
            }
            if *size <= 16 {
                let mut rounded = 1u64;
                while rounded < *size {
                    rounded = rounded.wrapping_mul(2);
                }
                *size = rounded;
                *alignment = rounded;
            }
            return Ok(true);
        }
        let r#type = r#type.unqualified_type();
        match r#type.kind {
            TypeKind::Fundamental => {
                if r#type.fundamental == FundamentalType::Void {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(c"size of void"),
                    ));
                }
                *size = u64::from(FundamentalTypeSizeForTarget(
                    r#type.fundamental,
                    r#type.layout_flags.target(),
                ));
                *alignment = if r#type.layout_flags.binary128() {
                    u64::from(data_layout(r#type.layout_flags.target()).long_double_alignment)
                } else {
                    *size
                };
                if is_i386(r#type.layout_flags.target()) && *size <= 12 {
                    *alignment = (*alignment).min(4);
                }
                return Ok(true);
            }
            TypeKind::BitInt => {
                let width = r#type.bound as u32;
                *size = u64::from(bit_int_bytes(width));
                *alignment = u64::from(bit_int_alignment(r#type.layout_flags.target(), width));
                return Ok(true);
            }
            TypeKind::Pointer | TypeKind::BlockPointer => {
                *alignment = u64::from(self.types_.layout().pointer_bytes);
                *size = *alignment;
                return Ok(true);
            }
            TypeKind::MemberPointer => {
                *alignment = u64::from(self.types_.layout().pointer_bytes);
                *size = if r#type
                    .element_type()
                    .is_some_and(|element| element.kind == TypeKind::Function)
                {
                    2 * *alignment
                } else {
                    *alignment
                };
                return Ok(true);
            }
            TypeKind::LValueReference | TypeKind::RValueReference => {
                *alignment = u64::from(self.types_.layout().pointer_bytes);
                *size = *alignment;
                return Ok(true);
            }
            TypeKind::Array => {
                if !r#type.has_array_bound() {
                    if self.template_depth_.get() != 0 {
                        return Ok(false);
                    }
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(c"size of an array of unknown bound"),
                    ));
                }
                let Some(element_type) = r#type.element_type() else {
                    return Ok(false);
                };
                let mut element = 0;
                if !crate::compat::cpp_try!(self.type_size(
                    element_type,
                    &mut element,
                    alignment,
                    location,
                )) {
                    return Ok(false);
                }
                if element != 0 && r#type.bound > u64::MAX / element {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(c"array too large"),
                    ));
                }
                *size = element.wrapping_mul(r#type.bound);
                return Ok(true);
            }
            TypeKind::Complex => {
                let Some(element_type) = r#type.element_type() else {
                    return Ok(false);
                };
                if !crate::compat::cpp_try!(self.type_size(element_type, size, alignment, location))
                {
                    return Ok(false);
                }
                *size = size.wrapping_mul(2);
                return Ok(true);
            }
            TypeKind::Vector => {
                if !r#type.owner.is_null() {
                    return Ok(false);
                }
                let Some(element_type) = r#type.element_type() else {
                    return Ok(false);
                };
                *size = if element_type.fundamental == FundamentalType::Bool {
                    r#type.bound.wrapping_add(7) / 8
                } else {
                    u64::from(FundamentalTypeSizeForTarget(
                        element_type.fundamental,
                        r#type.layout_flags.target(),
                    ))
                    .wrapping_mul(r#type.bound)
                };
                let mut rounded = 1u64;
                while rounded < *size {
                    rounded = rounded.wrapping_shl(1);
                }
                *size = rounded;
                *alignment = rounded;
                return Ok(true);
            }
            TypeKind::Enum => {
                let Some(entity) = r#type.entity.get_as::<EnumEntity>() else {
                    return Ok(false);
                };
                let Some(underlying) = entity.underlying.get() else {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(c"size of an incomplete enumeration"),
                    ));
                };
                return self.type_size(underlying, size, alignment, location);
            }
            TypeKind::Class => {}
            TypeKind::Function => {
                return Err(Self::error(
                    self,
                    location,
                    super::analyzer_h::Message::new(c"size of a function type"),
                ));
            }
            _ => {
                if self.template_depth_.get() != 0 {
                    return Ok(false);
                }
                return Err(Self::error(
                    self,
                    location,
                    super::analyzer_h::Message::new(
                        c"size of a dependent type is not supported here",
                    ),
                ));
            }
        }
        if self.template_depth_.get() != 0 && self.dependent_type(r#type) {
            return Ok(false);
        }
        let Some(entity) = r#type.entity.get_as::<ClassEntity>() else {
            return Ok(false);
        };
        if !crate::compat::cpp_try!(self.require_complete(Some(entity))) {
            return Self::substitution_error(
                self,
                location,
                super::analyzer_h::Message::new(c"size of an incomplete class"),
                true,
            );
        }
        if entity.layout.get() != FactState::Done
            && !crate::compat::cpp_try!(self.lay_out(entity, location))
        {
            return Ok(false);
        }
        *size = entity.size.get();
        *alignment = entity.alignment.get();
        Ok(true)
    }
    #[inline(never)]
    fn lay_out(&self, root: &'a ClassEntity, location: u32) -> Result<bool, AnalyzerFailure> {
        if root.layout.get() == FactState::InProgress {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(c"class contains itself"),
            ));
        }
        let first = self.layout_frames_.len();
        root.layout.set(FactState::InProgress);
        crate::compat::cpp_try!(self.layout_frames_.push(LayoutFrame {
            entity: root,
            base: root.bases.get(),
            member: root.members.get(),
        }));
        while self.layout_frames_.len() > first {
            let index = self.layout_frames_.len() - 1;
            let mut frame = self.layout_frames_.at(index);
            let mut next: Option<&'a ClassEntity> = None;
            while next.is_none()
                && let Some(base) = frame.base
            {
                let base_class = base.class();
                frame.base = base.next.get();
                self.layout_frames_.set_at(index, frame);
                if base_class.layout.get() != FactState::Done {
                    next = Some(base_class);
                }
            }
            while next.is_none()
                && let Some(member) = frame.member
            {
                let mut count = 0;
                let member_class =
                    ElementClass(MemberVariable(member).r#type.get().must(), &mut count);
                frame.member = member.next.get();
                self.layout_frames_.set_at(index, frame);
                if let Some(cls) = member_class
                    && cls.layout.get() != FactState::Done
                {
                    next = Some(cls);
                }
            }
            if let Some(class) = next {
                if !class.complete.get() {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(c"size of an incomplete class"),
                    ));
                }
                if class.layout.get() == FactState::InProgress {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(c"class contains itself"),
                    ));
                }
                class.layout.set(FactState::InProgress);
                crate::compat::cpp_try!(self.layout_frames_.push(LayoutFrame {
                    entity: class,
                    base: class.bases.get(),
                    member: class.members.get(),
                }));
                continue;
            }
            let entity = frame.entity;
            self.layout_frames_.pop();
            if !crate::compat::cpp_try!(self.class_layout(entity, location)) {
                entity.layout.set(FactState::NotStarted);
                for i in first..self.layout_frames_.len() {
                    let waiting = self.layout_frames_.at(i).entity;
                    waiting.layout.set(FactState::NotStarted);
                }
                self.layout_frames_.truncate(first);
                return Ok(false);
            }
            entity.layout.set(FactState::Done);
        }
        Ok(true)
    }

    pub(super) fn class_layout(
        &self,
        entity: &'a ClassEntity,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let is_union = entity.key.get() == TokenKind::KW_UNION;
        let aarch64_linux = self.types_.target() == Target::AArch64Linux;
        let pack = u64::from(entity.pack.get());
        let packed = entity.packed.get();
        let mut packs_all = true;
        let mut pod = !entity.non_pod.get() && entity.bases.is_null() && !entity.polymorphic.get();
        let mut contains_empty = !self.c_source_.get() && entity.empty.get();
        let mut volatile_or_union = is_union;
        let mut contains_volatile = false;
        let mut empty_base_limit = 0;
        let mut base = entity.bases.get();
        while let Some(base_data) = base {
            let class_data = base_data.class();
            let mut size = 0;
            let mut alignment = 1;
            if !crate::compat::cpp_try!(self.type_size(
                class_data.base.r#type.get().must(),
                &mut size,
                &mut alignment,
                location,
            )) {
                return Ok(false);
            }
            contains_empty = contains_empty || class_data.contains_empty.get();
            volatile_or_union = volatile_or_union || class_data.contains_volatile_or_union.get();
            contains_volatile = contains_volatile || class_data.contains_volatile.get();
            if class_data.empty.get() {
                empty_base_limit = empty_base_limit.max(class_data.size.get());
            }
            base = base_data.next.get();
        }
        let primary = if entity.dynamic.get() {
            crate::compat::cpp_try!(self.layout_primary(entity))
        } else {
            None
        };
        for vb in VirtualBaseView(entity) {
            let base_class = vb.base_record().class();
            if base_class.empty.get() {
                empty_base_limit = empty_base_limit.max(base_class.size.get());
            }
        }
        let mut member = entity.members.get();
        while let Some(member_data) = member {
            let member_type = MemberVariable(member_data).r#type.get().must();
            let mut size = 0;
            let mut alignment = 1;
            if !crate::compat::cpp_try!(self.member_size(
                member_type,
                &mut size,
                &mut alignment,
                location,
            )) {
                return Ok(false);
            }
            let mut count = 0;
            let mut scalar = member_type;
            let mut inhabited = true;
            while let Some(element) = scalar.array_element() {
                inhabited = inhabited && scalar.bound != 0;
                scalar = element;
            }
            volatile_or_union = volatile_or_union || (scalar.cv & kVolatile) != 0;
            contains_volatile = contains_volatile
                || (inhabited
                    && (!member_data.bit_field.get()
                        || !MemberVariable(member_data).name.get().is_null())
                    && scalar.cv & kVolatile != 0);
            if let Some(element) = ElementClass(member_type, &mut count) {
                pod = pod && !element.non_pod.get();
                contains_empty = contains_empty || (element.contains_empty.get() && count != 0);
                volatile_or_union = volatile_or_union || element.contains_volatile_or_union.get();
                contains_volatile =
                    contains_volatile || (count != 0 && element.contains_volatile.get());
                packs_all = packs_all && PackableElement(element);
                if member_data.overlapping.get() && element.empty.get() && !is_union {
                    empty_base_limit = empty_base_limit.max(element.size.get());
                }
            }
            member = member_data.next.get();
        }
        crate::compat::cpp_try!(self.start_layout(entity, empty_base_limit, location));
        let bit_first = self.bit_runs_.len();
        let mut data_bits = 0;
        let mut size = 0;
        let mut alignment = 1;
        crate::compat::cpp_try!(self.place_table_pointer(
            entity,
            primary,
            &mut data_bits,
            &mut size,
            &mut alignment,
            location,
        ));
        for pass in 0..2 {
            let mut base = entity.bases.get();
            while let Some(base_data) = base {
                let is_primary = primary.is_some_and(|p| ptr::eq(base_data, p));
                if (is_primary != (pass == 0)) || base_data.is_virtual.get() {
                    base = base_data.next.get();
                    continue;
                }
                let base_class = base_data.class();
                let data_size = RoundUp(data_bits, 8) / 8;
                let mut offset = 0;
                let mut base_alignment = base_class.alignment.get();
                if base_class.empty.get() {
                    if crate::compat::cpp_try!(self.empty_subobjects(
                        base_class,
                        0,
                        EmptyWalk::Conflict,
                        location,
                        false,
                    )) {
                        offset = RoundUp(data_size, base_class.alignment.get());
                        while crate::compat::cpp_try!(self.empty_subobjects(
                            base_class,
                            offset,
                            EmptyWalk::Conflict,
                            location,
                            false,
                        )) {
                            offset = offset.wrapping_add(base_class.alignment.get());
                        }
                    }
                    size = size.max(offset.wrapping_add(base_class.size.get()));
                } else {
                    base_alignment = NonVirtualAlignment(base_class);
                    if pack != 0 {
                        base_alignment = base_alignment.min(pack);
                    }
                    offset = RoundUp(data_size, base_alignment);
                    while crate::compat::cpp_try!(
                        self.base_conflict(base_data, base_class, offset, location)
                    ) {
                        offset = offset.wrapping_add(NonVirtualAlignment(base_class));
                    }
                    data_bits = offset.wrapping_add(base_class.nvsize.get()).wrapping_mul(8);
                    size = size.max(offset.wrapping_add(base_class.nvsize.get()));
                }
                alignment = alignment.max(base_alignment);
                base_data.offset.set(offset);
                crate::compat::cpp_try!(Self::check_class_size(self, size, location));
                let walk = if base_class.empty.get() {
                    EmptyWalk::Record
                } else {
                    EmptyWalk::RecordReachable
                };
                self.empty_record_tail_.set(RoundUp(data_bits, 8) / 8);
                crate::compat::cpp_try!(
                    self.empty_subobjects(base_class, offset, walk, location, false)
                );
                if self.layout_claims_.get() {
                    crate::compat::cpp_try!(self.record_claimed(base_data, offset, walk, location));
                }
                base = base_data.next.get();
            }
        }
        let MemberLayout {
            mut data_bits,
            mut size,
            mut alignment,
            union_size,
        } = crate::compat::cpp_try!(self.layout_members(
            entity,
            location,
            bit_first,
            (is_union, aarch64_linux),
            (pack, packed),
            (data_bits, size, alignment)
        ));
        crate::compat::cpp_try!(Self::check_class_size(self, size, location));
        let nvsize = if is_union { union_size } else { size };
        let member_data = RoundUp(data_bits, 8) / 8;
        let nvalign = alignment;
        crate::compat::cpp_try!(self.allocate_virtual_bases(
            entity,
            &mut data_bits,
            &mut size,
            &mut alignment,
            location,
        ));
        crate::compat::cpp_try!(Self::check_class_size(self, size, location));
        if entity.alignment_request.get() != 0 {
            if u64::from(entity.alignment_request.get()) >= alignment {
                alignment = u64::from(entity.alignment_request.get());
            } else if !entity.alignment_request_gnu.get() {
                return Err(Self::error(
                    self,
                    location,
                    super::analyzer_h::Message::new(
                        c"a class alignment-specifier weaker than its natural alignment",
                    ),
                ));
            }
        }
        let extent = if is_union { union_size } else { size };
        let minimum_size = !self.c_source_.get() && (!self.hosted_.get() || entity.empty.get());
        entity.size.set(RoundUp(
            if minimum_size { extent.max(1) } else { extent },
            alignment,
        ));
        entity.alignment.set(alignment);
        if self.bit_runs_.len() != bit_first {
            crate::compat::cpp_try!(self.assign_bit_units(
                bit_first,
                if pod { entity.size.get() } else { member_data },
                location,
            ));
        }
        entity
            .nvsize
            .set(if pod { entity.size.get() } else { nvsize });
        if VirtualBaseCount(entity) != 0 {
            entity.virtuals.get().must().nvalign.set(nvalign);
        }
        entity.non_pod.set(!pod);
        entity.contains_empty.set(contains_empty);
        entity.contains_volatile_or_union.set(volatile_or_union);
        entity.contains_volatile.set(contains_volatile);
        entity.packed.set(packed && packs_all);
        Ok(true)
    }

    fn layout_members(
        &self,
        entity: &'a ClassEntity,
        location: u32,
        bit_first: usize,
        (is_union, aarch64_linux): (bool, bool),
        (pack, packed): (u64, bool),
        (mut data_bits, mut size, mut alignment): (u64, u64, u64),
    ) -> Result<MemberLayout, AnalyzerFailure> {
        let mut union_size = 0;
        let mut member = entity.members.get();
        while let Some(member_data) = member {
            let member_type = MemberVariable(member_data).r#type.get().must();
            let mut member_size = 0;
            let mut natural = 1;
            crate::compat::cpp_try!(self.member_size(
                member_type,
                &mut member_size,
                &mut natural,
                location,
            ));
            crate::compat::cpp_try!(Self::check_class_size(self, member_size | size, location));
            let mut count = 0;
            let element = ElementClass(member_type, &mut count);
            let packed_member =
                member_data.packed.get() || (packed && element.is_none_or(PackableElement));
            let requested = member_data
                .variable
                .get_as::<VariableEntity>()
                .map_or(0, |var| u64::from(var.alignment_request.get()));
            let wide = member_data.bit_field.get()
                && member_data.width.get() > member_size.wrapping_mul(8);
            let mut member_alignment = if member_data.bit_field.get() {
                natural
            } else {
                self.declared_member_alignment(member_data, natural)
            };
            if wide {
                member_alignment = 8;
                while member_alignment.wrapping_mul(8) > member_data.width.get() {
                    member_alignment /= 2;
                }
            }
            if packed_member {
                member_alignment = if requested != 0 { requested } else { 1 };
            } else {
                member_alignment = member_alignment.max(requested);
            }
            if pack != 0 {
                member_alignment = member_alignment.min(pack);
            }
            if self.c_source_.get() {
                member_data.c_alignment.set(member_alignment as u32);
            }
            let mut class_alignment = member_alignment;
            if wide {
                let container_alignment = if pack != 0 {
                    natural.min(pack)
                } else if packed_member {
                    1
                } else {
                    natural
                };
                class_alignment = container_alignment.max(class_alignment);
            } else if member_data.bit_field.get()
                && MemberVariable(member_data).name.get().is_null()
            {
                if !aarch64_linux {
                    class_alignment = 1;
                } else if member_data.width.get() == 0 {
                    class_alignment = natural.max(requested);
                }
            }
            if is_union {
                let member_bytes = if member_data.bit_field.get() {
                    RoundUp(member_data.width.get(), 8) / 8
                } else {
                    member_size
                };
                union_size = union_size.max(member_bytes);
                alignment = alignment.max(class_alignment);
                crate::compat::cpp_try!(self.assign_union_member_storage(
                    member_data,
                    member_size,
                    member_bytes,
                    pack != 0 || packed_member,
                ));
                member = member_data.next.get();
                continue;
            }
            if member_data.bit_field.get() {
                let unit = natural.wrapping_mul(8);
                let mut start = data_bits;
                if member_data.width.get() == 0 {
                    start = RoundUp(start, natural.max(requested).wrapping_mul(8));
                } else if wide {
                    start = RoundUp(start, member_alignment.wrapping_mul(8));
                } else {
                    let field_alignment =
                        BitFieldPositionAlignment(requested, pack, self.types_.target());
                    if field_alignment != 0 {
                        start = RoundUp(start, field_alignment.wrapping_mul(8));
                    }
                    if pack == 0
                        && !packed_member
                        && start / unit
                            != start.wrapping_add(member_data.width.get()).wrapping_sub(1) / unit
                    {
                        start = RoundUp(start, unit);
                    }
                }
                if member_data.width.get() == 0 {
                    self.end_bit_run(bit_first, start / 8);
                } else {
                    crate::compat::cpp_try!(
                        self.begin_bit_run(bit_first, RoundUp(data_bits, 8) / 8)
                    );
                    crate::compat::cpp_try!(self.bit_run_fields_.push(BitRunField {
                        member: member_data,
                        bit: start,
                        width: member_data.width.get().min(member_size.wrapping_mul(8)),
                        storage: member_size,
                        unit_begin: 0,
                        unit_bytes: 0,
                        split: 0,
                        packed: pack != 0 || packed_member,
                        shared: false,
                    }));
                    let last = self.bit_run_fields_.len();
                    let index = self.bit_runs_.len() - 1;
                    let mut run = self.bit_runs_.at(index);
                    run.last = last;
                    self.bit_runs_.set_at(index, run);
                }
                member_data.offset.set(start);
                data_bits = start.wrapping_add(member_data.width.get());
                size = size.max(RoundUp(data_bits, 8) / 8);
                alignment = alignment.max(class_alignment);
                member = member_data.next.get();
                continue;
            }
            if member_data.overlapping.get() {
                let overlapping_empty = member_type
                    .unqualified_type()
                    .class_entity()
                    .must()
                    .empty
                    .get();
                if overlapping_empty {
                    member_alignment = if requested != 0 {
                        member_alignment
                    } else {
                        natural
                    };
                }
                crate::compat::cpp_try!(self.place_overlapping_member(
                    member_data,
                    member_alignment,
                    natural,
                    &mut data_bits,
                    location,
                ));
                if !overlapping_empty {
                    self.end_bit_run(bit_first, member_data.offset.get() / 8);
                }
                size = size.max((member_data.offset.get() / 8).wrapping_add(member_size));
                alignment = alignment.max(member_alignment);
                member = member_data.next.get();
                continue;
            }
            let mut offset = RoundUp(RoundUp(data_bits, 8) / 8, member_alignment);
            while crate::compat::cpp_try!(self.member_conflict(member_type, offset, location)) {
                offset = RoundUp(offset.wrapping_add(natural), member_alignment);
            }
            member_data.offset.set(offset.wrapping_mul(8));
            self.end_bit_run(bit_first, offset);
            data_bits = offset.wrapping_add(member_size).wrapping_mul(8);
            size = size.max(offset.wrapping_add(member_size));
            alignment = alignment.max(member_alignment);
            crate::compat::cpp_try!(self.record_member(
                member_type,
                offset,
                offset.wrapping_add(member_size),
                location,
            ));
            member = member_data.next.get();
        }

        Ok(MemberLayout {
            data_bits,
            size,
            alignment,
            union_size,
        })
    }
}
fn NarrowStorageWindow(first: u64, last: u64, lo: u64, hi: u64) -> Option<(u64, u64)> {
    let mut width = 1u64;
    while width <= 8 {
        if width < last.wrapping_sub(first) || width > hi.wrapping_sub(lo) {
            width = width.wrapping_mul(2);
            continue;
        }
        let aligned = (first / width).wrapping_mul(width);
        let begin = if aligned >= lo
            && aligned.wrapping_add(width) <= hi
            && aligned.wrapping_add(width) >= last
        {
            aligned
        } else if first.wrapping_add(width) <= hi {
            first
        } else if hi.wrapping_sub(width) >= lo && hi.wrapping_sub(width) <= first {
            hi.wrapping_sub(width)
        } else {
            width = width.wrapping_mul(2);
            continue;
        };
        return Some((begin, width));
    }
    None
}
impl<'a> Analyzer<'a> {
    pub(super) fn begin_bit_run(
        &self,
        first: usize,
        first_byte: u64,
    ) -> Result<(), AnalyzerFailure> {
        if self.bit_runs_.len() > first && self.bit_runs_.last_map(|e| e.open).unwrap() {
            return Ok(());
        }
        let at = self.bit_run_fields_.len();
        crate::compat::cpp_try!(self.bit_runs_.push(BitRun {
            first: at,
            last: at,
            lo: first_byte,
            hi: 0,
            open: true,
        },));
        Ok(())
    }
    fn end_bit_run(&self, first: usize, limit: u64) {
        let len = self.bit_runs_.len();
        if len <= first {
            return;
        }
        let mut run = self.bit_runs_.at(len - 1);
        if !run.open {
            return;
        }
        run.hi = limit;
        run.open = false;
        self.bit_runs_.set_at(len - 1, run);
    }
    fn assign_union_member_storage(
        &self,
        member: &'a DataMember,
        declared_bytes: u64,
        member_bytes: u64,
        packed: bool,
    ) -> Result<(), AnalyzerFailure> {
        member.offset.set(0);
        member.unit_offset.set(0);
        member.unit_bytes.set(declared_bytes as u8);
        if packed && member.bit_field.get() && member_bytes != 0 && member_bytes < declared_bytes {
            let field = self.bit_run_fields_.len();
            crate::compat::cpp_try!(self.bit_run_fields_.push(BitRunField {
                member,
                bit: 0,
                width: member.width.get(),
                storage: declared_bytes,
                unit_begin: 0,
                unit_bytes: 0,
                split: 0,
                packed: true,
                shared: false,
            }));
            crate::compat::cpp_try!(self.bit_runs_.push(BitRun {
                first: field,
                last: field + 1,
                lo: 0,
                hi: member_bytes,
                open: false,
            }));
        }
        Ok(())
    }

    fn assign_bit_units(
        &self,
        first: usize,
        open_limit: u64,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        #[derive(Clone, Copy)]
        struct Segment {
            first: usize,
            last: usize,
            begin: u64,
            bytes: u64,
        }
        let field_first = self.bit_runs_.at(first).first;
        let mut r = first;
        while r < self.bit_runs_.len() {
            let mut run = self.bit_runs_.at(r);
            if run.open {
                run.hi = open_limit;
                run.open = false;
                self.bit_runs_.set_at(r, run);
            }
            if run.first == run.last {
                r += 1;
                continue;
            }
            if self.bit_run_fields_.at(run.first).packed {
                crate::compat::cpp_try!(
                    self.assign_bit_fields(run.first, run.last, run.lo, run.hi, location,)
                );
                r += 1;
                continue;
            }
            let mut list: Vec<Segment> = Vec::new();
            for i in run.first..run.last {
                let field = self.bit_run_fields_.at(i);
                let bytes = field.storage;
                let begin = (field.bit / 8 / bytes).wrapping_mul(bytes);
                let mut from = i;
                while !list.is_empty()
                    && begin <= list.last().unwrap().begin
                    && list
                        .last()
                        .unwrap()
                        .begin
                        .wrapping_add(list.last().unwrap().bytes)
                        <= begin.wrapping_add(bytes)
                {
                    from = list.last().unwrap().first;
                    list.pop();
                }
                if !list.is_empty()
                    && list.last().unwrap().begin <= begin
                    && begin.wrapping_add(bytes)
                        <= list
                            .last()
                            .unwrap()
                            .begin
                            .wrapping_add(list.last().unwrap().bytes)
                {
                    list.last_mut().unwrap().last = i + 1;
                    continue;
                }
                crate::compat::cpp_try!(vector::push(
                    &mut list,
                    Segment {
                        first: from,
                        last: i + 1,
                        begin,
                        bytes,
                    },
                ));
            }
            for segment in &list {
                crate::compat::cpp_try!(self.assign_bit_segment(
                    &run,
                    segment.first,
                    segment.last,
                    segment.begin,
                    segment.bytes,
                    location,
                ));
            }
            r += 1;
        }
        for i in field_first..self.bit_run_fields_.len() {
            let field = self.bit_run_fields_.at(i);
            let member = field.member;
            member.unit_offset.set(field.unit_begin);
            member.unit_bytes.set(field.unit_bytes as u8);
            member.unit_split.set(field.split as u8);
            member.unit_shared.set(field.shared);
        }
        self.bit_runs_.truncate(first);
        self.bit_run_fields_.truncate(field_first);
        Ok(())
    }
    fn assign_bit_segment(
        &self,
        run: &BitRun,
        first: usize,
        last: usize,
        begin: u64,
        bytes: u64,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let mut unit_begin = begin;
        let mut unit_bytes = bytes;
        if begin < run.lo || begin.wrapping_add(bytes) > run.hi {
            let lo = run.lo.max(begin);
            let hi = run.hi.min(begin.wrapping_add(bytes));
            let mut data_first = u64::MAX;
            let mut data_last = 0;
            for i in first..last {
                let field = self.bit_run_fields_.at(i);
                data_first = data_first.min(field.bit / 8);
                data_last = data_last.max(RoundUp(field.bit.wrapping_add(field.width), 8) / 8);
            }
            let Some((narrow_begin, narrow_bytes)) =
                NarrowStorageWindow(data_first, data_last, lo, hi)
            else {
                crate::compat::cpp_try!(self.assign_bit_fields(first, last, lo, hi, location));
                return Ok(());
            };
            unit_begin = narrow_begin;
            unit_bytes = narrow_bytes;
        }
        for i in first..last {
            let mut field = self.bit_run_fields_.at(i);
            field.unit_begin = unit_begin;
            field.unit_bytes = unit_bytes;
            self.bit_run_fields_.set_at(i, field);
        }
        Ok(())
    }

    #[inline(never)]
    fn assign_bit_fields(
        &self,
        first: usize,
        last: usize,
        lo: u64,
        hi: u64,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        for i in first..last {
            let mut field = self.bit_run_fields_.at(i);
            let begin = field.bit / 8;
            let end = RoundUp(field.bit.wrapping_add(field.width), 8) / 8;
            if let Some((unit_begin, unit_bytes)) = NarrowStorageWindow(begin, end, lo, hi) {
                field.unit_begin = unit_begin;
                field.unit_bytes = unit_bytes;
            } else if field.packed {
                if end.wrapping_sub(begin) > 16 {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"a packed bit-field spanning more than 16 bytes",
                        ),
                    ));
                }
                field.unit_begin = begin;
                field.unit_bytes = if end.wrapping_sub(begin) <= 8 { 8 } else { 16 };
                field.split = end.wrapping_sub(begin);
                field.shared = true;
            } else {
                field.unit_bytes = field.storage;
                field.unit_begin = (begin / field.unit_bytes).wrapping_mul(field.unit_bytes);
                field.shared = true;
            }
            self.bit_run_fields_.set_at(i, field);
        }
        let mut i = first;
        while i.wrapping_add(1) < last {
            let mut left = self.bit_run_fields_.at(i);
            let mut right = self.bit_run_fields_.at(i + 1);
            let same = left.unit_begin == right.unit_begin && left.unit_bytes == right.unit_bytes;
            if !same && right.unit_begin < left.unit_begin.wrapping_add(left.unit_bytes) {
                left.shared = true;
                right.shared = true;
                self.bit_run_fields_.set_at(i, left);
                self.bit_run_fields_.set_at(i + 1, right);
            }
            i = i.wrapping_add(1);
        }
        Ok(())
    }
    fn place_overlapping_member(
        &self,
        member: &'a DataMember,
        member_alignment: u64,
        natural: u64,
        data_bits: &mut u64,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let member_type = member.variable.get().must().r#type.get().must();
        let cls = member_type.unqualified_type().class_entity().must();
        let data_size = RoundUp(*data_bits, 8) / 8;
        let mut offset = 0;
        if cls.empty.get() {
            if crate::compat::cpp_try!(self.empty_subobjects(
                cls,
                0,
                EmptyWalk::Conflict,
                location,
                true,
            )) {
                offset = RoundUp(data_size, natural);
                while crate::compat::cpp_try!(self.empty_subobjects(
                    cls,
                    offset,
                    EmptyWalk::Conflict,
                    location,
                    true,
                )) {
                    offset = offset.wrapping_add(member_alignment);
                }
            }
            crate::compat::cpp_try!(self.empty_subobjects(
                cls,
                offset,
                EmptyWalk::Record,
                location,
                true,
            ));
        } else {
            offset = RoundUp(data_size, member_alignment);
            while crate::compat::cpp_try!(self.member_conflict(member_type, offset, location)) {
                offset = RoundUp(offset.wrapping_add(natural), member_alignment);
            }
            let end = offset.wrapping_add(OverlappingDataSize(cls));
            *data_bits = end.wrapping_mul(8);
            crate::compat::cpp_try!(self.record_member(member_type, offset, end, location));
        }
        member.offset.set(offset.wrapping_mul(8));
        Ok(())
    }

    fn record_member(
        &self,
        r#type: &'a Type,
        offset: u64,
        tail: u64,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let mut count = 0;
        let Some(element) = ElementClass(r#type, &mut count) else {
            return Ok(());
        };
        if !element.contains_empty.get() {
            return Ok(());
        }
        self.empty_record_tail_.set(tail);
        let mut i = FirstOutsideGap(
            offset,
            element.size.get(),
            0,
            self.empty_record_limit_.get(),
            tail,
        );
        while i < count {
            crate::compat::cpp_try!(self.empty_subobjects(
                element,
                offset.wrapping_add(i.wrapping_mul(element.size.get())),
                EmptyWalk::RecordReachable,
                location,
                true,
            ));
            i = FirstOutsideGap(
                offset,
                element.size.get(),
                i.wrapping_add(1),
                self.empty_record_limit_.get(),
                tail,
            );
        }
        Ok(())
    }

    fn start_layout(
        &self,
        entity: &'a ClassEntity,
        empty_base_limit: u64,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if self.empty_count_.get() != 0 {
            crate::compat::cpp_try!(
                self.empty_subobjects_
                    .assign(self.empty_subobjects_.len(), EmptySubobject::empty())
            );
        }
        self.empty_count_.set(0);
        self.max_empty_offset_.set(0);
        self.empty_record_limit_.set(empty_base_limit);
        self.layout_budget_.set(kLayoutWork);
        self.conflict_root_.set(None);
        self.layout_claims_.set(
            entity.dynamic.get()
                && VirtualBaseCount(entity) != 0
                && crate::compat::cpp_try!(self.has_indirect_primaries(entity))
                && crate::compat::cpp_try!(self.indirect_primaries(entity)),
        );
        if self.layout_claims_.get() {
            crate::compat::cpp_try!(self.claim_primaries(entity, location));
            let primary = crate::compat::cpp_try!(self.layout_primary(entity));
            crate::compat::cpp_try!(self.plan_claims(entity, primary));
        }
        Ok(())
    }

    fn base_conflict(
        &self,
        base: &'a BaseClass,
        base_class: &'a ClassEntity,
        offset: u64,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        Ok(crate::compat::cpp_try!(self.empty_subobjects(
            base_class,
            offset,
            EmptyWalk::Conflict,
            location,
            false,
        )) || (self.layout_claims_.get()
            && crate::compat::cpp_try!(self.claimed_conflict(base, offset, location))))
    }

    fn place_table_pointer(
        &self,
        entity: &'a ClassEntity,
        primary: Option<&'a BaseClass>,
        data_bits: &mut u64,
        size: &mut u64,
        alignment: &mut u64,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if entity.dynamic.get() && primary.is_none() {
            *data_bits = 8 * u64::from(self.types_.layout().pointer_bytes);
            *alignment = u64::from(self.types_.layout().pointer_bytes);
            *size = *alignment;
        } else if let Some(primary) = primary
            && primary.is_virtual.get()
        {
            let base_class = primary.class();
            primary.offset.set(0);
            *data_bits = base_class.nvsize.get().wrapping_mul(8);
            *size = base_class.nvsize.get();
            *alignment = NonVirtualAlignment(base_class);
            crate::compat::cpp_try!(self.empty_subobjects(
                base_class,
                0,
                EmptyWalk::Record,
                location,
                false,
            ));
            if self.layout_claims_.get() {
                crate::compat::cpp_try!(self.record_claimed(
                    primary,
                    0,
                    EmptyWalk::Record,
                    location,
                ));
            }
        }
        Ok(())
    }

    fn allocate_virtual_bases(
        &self,
        entity: &'a ClassEntity,
        data_bits: &mut u64,
        size: &mut u64,
        alignment: &mut u64,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let primary = if entity.dynamic.get() {
            crate::compat::cpp_try!(self.layout_primary(entity))
        } else {
            None
        };
        let indirect = self.layout_claims_.get();
        for vb in VirtualBaseView(entity) {
            let base = vb.base_record();
            let base_class = base.class();
            if primary.is_some_and(|p| ptr::eq(base, p))
                || (indirect
                    && self
                        .indirect_primary_set_
                        .find(ptr::from_ref(base_class).cast())
                        != PointerMap::kMissing)
            {
                continue;
            }
            let data_size = RoundUp(*data_bits, 8) / 8;
            let mut offset = 0;
            if base_class.empty.get() {
                if crate::compat::cpp_try!(self.empty_subobjects(
                    base_class,
                    0,
                    EmptyWalk::Conflict,
                    location,
                    false,
                )) {
                    offset = RoundUp(data_size, base_class.alignment.get());
                    while crate::compat::cpp_try!(self.empty_subobjects(
                        base_class,
                        offset,
                        EmptyWalk::Conflict,
                        location,
                        false,
                    )) {
                        offset = offset.wrapping_add(base_class.alignment.get());
                    }
                }
                *size = (*size).max(offset.wrapping_add(base_class.size.get()));
                *alignment = (*alignment).max(base_class.alignment.get());
            } else {
                offset = RoundUp(data_size, NonVirtualAlignment(base_class));
                while crate::compat::cpp_try!(
                    self.base_conflict(base, base_class, offset, location)
                ) {
                    offset = offset.wrapping_add(NonVirtualAlignment(base_class));
                }
                *data_bits = offset.wrapping_add(base_class.nvsize.get()).wrapping_mul(8);
                *size = (*size).max(offset.wrapping_add(base_class.nvsize.get()));
                *alignment = (*alignment).max(NonVirtualAlignment(base_class));
            }
            base.offset.set(offset);
            crate::compat::cpp_try!(self.empty_subobjects(
                base_class,
                offset,
                EmptyWalk::Record,
                location,
                false,
            ));
            if indirect {
                crate::compat::cpp_try!(self.record_claimed(
                    base,
                    offset,
                    EmptyWalk::Record,
                    location,
                ));
            }
        }
        Ok(())
    }
    pub(super) fn spend_layout_work(&self, location: u32) -> Result<(), AnalyzerFailure> {
        if self.layout_budget_.get() == 0 {
            return Err(self.error(
                location,
                super::analyzer_h::Message::new(
                    c"class layout needs more work than this implementation allows",
                ),
            ));
        }
        self.layout_budget_
            .set(self.layout_budget_.get().wrapping_sub(1));
        Ok(())
    }
    fn place_empty_subobject(
        &self,
        entity: &'a ClassEntity,
        offset: u64,
        insert: bool,
    ) -> Result<bool, AnalyzerFailure> {
        // Rehash swaps out the old allocation before reinserting its entries.
        if insert
            && (self.empty_count_.get().wrapping_add(1).wrapping_mul(2) as usize)
                > self.empty_subobjects_.len()
        {
            let mut old = Vec::new();
            let size = 64usize.max(self.empty_subobjects_.len().wrapping_mul(2));
            crate::compat::cpp_try!(vector::resize(&mut old, size, EmptySubobject::empty()));
            self.empty_subobjects_.swap(&mut old);
            self.empty_count_.set(0);
            for placed in &old {
                if let Some(placed_type) = placed.r#type {
                    crate::compat::cpp_try!(self.place_empty_subobject(
                        placed_type,
                        placed.offset,
                        true,
                    ));
                }
            }
        }
        if self.empty_subobjects_.is_empty() {
            return Ok(false);
        }
        let mask = self.empty_subobjects_.len().wrapping_sub(1) as u64;
        let mut key = ptr::from_ref(entity).addr() as u64 ^ offset.wrapping_mul(0x9e3779b97f4a7c15);
        key ^= key >> 29;
        let mut index = (key.wrapping_mul(0xbf58476d1ce4e5b9) >> 20) & mask;
        loop {
            let slot = self.empty_subobjects_.at(index as usize);
            if let Some(slot_type) = slot.r#type {
                if ptr::eq(slot_type, entity) && slot.offset == offset {
                    return Ok(true);
                }
            } else {
                if insert {
                    self.empty_subobjects_.set_at(
                        index as usize,
                        EmptySubobject {
                            r#type: Some(entity),
                            offset,
                            complete: false,
                        },
                    );
                    self.empty_count_
                        .set(self.empty_count_.get().wrapping_add(1));
                }
                return Ok(false);
            }
            index = index.wrapping_add(1) & mask;
        }
    }
    #[inline(never)]
    fn empty_subobjects(
        &self,
        root: &'a ClassEntity,
        offset: u64,
        walk: EmptyWalk,
        location: u32,
        complete: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let mut gap_begin = u64::MAX;
        let mut gap_end = u64::MAX;
        if walk == EmptyWalk::Conflict {
            if self.empty_count_.get() == 0 {
                return Ok(false);
            }
            let hint = self.conflict_hint_.get();
            if self.conflict_root_.get().is_some_and(|r| ptr::eq(r, root))
                && hint.complete == complete
                && let Some(hint_type) = hint.r#type
                && crate::compat::cpp_try!(self.place_empty_subobject(
                    hint_type,
                    offset.wrapping_add(hint.offset),
                    false,
                ))
            {
                return Ok(true);
            }
            gap_begin = self.max_empty_offset_.get().wrapping_add(1);
        } else if walk == EmptyWalk::RecordReachable {
            gap_begin = self.empty_record_limit_.get();
            gap_end = self.empty_record_tail_.get();
        }
        let first = self.empty_work_.len();
        crate::compat::cpp_try!(self.empty_work_.push(EmptySubobject {
            r#type: Some(root),
            offset,
            complete,
        }));
        while self.empty_work_.len() > first {
            let item = self.empty_work_.last().unwrap();
            self.empty_work_.pop();
            let Some(entity) = item.r#type else {
                continue;
            };
            if !entity.contains_empty.get()
                || (item.offset >= gap_begin
                    && (gap_end == u64::MAX
                        || item.offset.wrapping_add(entity.size.get()) <= gap_end))
            {
                continue;
            }
            if entity.empty.get() {
                if walk == EmptyWalk::Conflict {
                    if crate::compat::cpp_try!(self.place_empty_subobject(
                        entity,
                        item.offset,
                        false,
                    )) {
                        self.empty_work_.truncate(first);
                        self.conflict_root_.set(Some(root));
                        self.conflict_hint_.set(EmptySubobject {
                            r#type: Some(entity),
                            offset: item.offset.wrapping_sub(offset),
                            complete,
                        });
                        return Ok(true);
                    }
                } else {
                    crate::compat::cpp_try!(self.place_empty_subobject(entity, item.offset, true));
                    self.max_empty_offset_
                        .set(self.max_empty_offset_.get().max(item.offset));
                }
            }
            let mut base = entity.bases.get();
            while let Some(base_data) = base {
                if base_data.is_virtual.get() {
                    base = base_data.next.get();
                    continue;
                }
                crate::compat::cpp_try!(Self::spend_layout_work(self, location));
                let base_class = base_data.class();
                crate::compat::cpp_try!(self.empty_work_.push(EmptySubobject {
                    r#type: Some(base_class),
                    offset: item.offset.wrapping_add(base_data.offset.get()),
                    complete: false,
                }));
                base = base_data.next.get();
            }
            if item.complete {
                for vb in VirtualBaseView(entity) {
                    let base = vb.base_record();
                    crate::compat::cpp_try!(Self::spend_layout_work(self, location));
                    let base_class = base.class();
                    crate::compat::cpp_try!(self.empty_work_.push(EmptySubobject {
                        r#type: Some(base_class),
                        offset: item.offset.wrapping_add(base.offset.get()),
                        complete: false,
                    }));
                }
            }
            let mut member = entity.members.get();
            while let Some(member_data) = member {
                let mut count = 0;
                let element = if member_data.bit_field.get() {
                    None
                } else {
                    ElementClass(
                        member_data.variable.get().must().r#type.get().must(),
                        &mut count,
                    )
                };
                let Some(element) = element else {
                    member = member_data.next.get();
                    continue;
                };
                if !element.contains_empty.get() {
                    member = member_data.next.get();
                    continue;
                }
                let start = item.offset.wrapping_add(member_data.offset.get() / 8);
                let mut i = FirstOutsideGap(start, element.size.get(), 0, gap_begin, gap_end);
                while i < count {
                    crate::compat::cpp_try!(Self::spend_layout_work(self, location));
                    crate::compat::cpp_try!(self.empty_work_.push(EmptySubobject {
                        r#type: Some(element),
                        offset: start.wrapping_add(i.wrapping_mul(element.size.get())),
                        complete: true,
                    }));
                    i = FirstOutsideGap(
                        start,
                        element.size.get(),
                        i.wrapping_add(1),
                        gap_begin,
                        gap_end,
                    );
                }
                member = member_data.next.get();
            }
        }
        Ok(false)
    }

    fn member_conflict(
        &self,
        r#type: &'a Type,
        offset: u64,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let mut count = 0;
        let Some(element) = ElementClass(r#type, &mut count) else {
            return Ok(false);
        };
        if !element.contains_empty.get() {
            return Ok(false);
        }
        let mut i = 0u64;
        while i < count {
            let at = offset.wrapping_add(i.wrapping_mul(element.size.get()));
            if at > self.max_empty_offset_.get() {
                break;
            }
            if crate::compat::cpp_try!(self.empty_subobjects(
                element,
                at,
                EmptyWalk::Conflict,
                location,
                true,
            )) {
                return Ok(true);
            }
            i = i.wrapping_add(1);
        }
        Ok(false)
    }
}

// An admitted layout class and its stationary direct edges. The hot primary
// walk follows ordinary null links and never needs a dynamic class check.
pub(super) mod primary_base_queries {
    use super::super::analyzer_h::{Analyzer, AnalyzerFailure, ClaimEntry, ClaimNode};
    use super::super::declaration_records_h::EmptyWalk;
    use super::super::entity_records_h::{BaseClass, ClassEntity};
    use super::super::primary_bases_cpp;
    use crate::compat::node::Must as _;

    #[repr(transparent)]
    #[derive(Clone, Copy)]
    pub(in super::super) struct PrimaryClass<'a>(&'a ClassEntity);

    impl<'a> PrimaryClass<'a> {
        #[inline(always)]
        pub(in super::super) fn from_ref(cls: &'a ClassEntity) -> Self {
            Self(cls)
        }

        #[inline(always)]
        pub(in super::super) fn as_ptr(self) -> *const ClassEntity {
            std::ptr::from_ref(self.0)
        }

        #[inline(always)]
        pub(in super::super) fn record(self) -> &'a ClassEntity {
            self.0
        }

        #[inline(always)]
        pub(in super::super) fn first_base(self) -> Option<Edge<'a>> {
            self.0.bases.get().map(Edge)
        }
    }

    #[repr(transparent)]
    #[derive(Clone, Copy)]
    pub(in super::super) struct Edge<'a>(&'a BaseClass);

    impl<'a> Edge<'a> {
        #[inline(always)]
        pub(in super::super) fn record(self) -> &'a BaseClass {
            self.0
        }

        #[inline(always)]
        pub(in super::super) fn offset(self) -> u64 {
            self.0.offset.get()
        }

        #[inline(always)]
        pub(in super::super) fn set_offset(self, offset: u64) {
            self.0.offset.set(offset);
        }

        #[inline(always)]
        pub(in super::super) fn is_virtual(self) -> bool {
            self.0.is_virtual.get()
        }

        #[inline(always)]
        pub(in super::super) fn next(self) -> Option<Self> {
            self.0.next.get().map(Self)
        }

        #[inline(always)]
        pub(in super::super) fn class(self) -> PrimaryClass<'a> {
            PrimaryClass(self.0.class())
        }
    }

    pub(in super::super) struct Query<'q, 'a>(&'q Analyzer<'a>);

    impl<'q, 'a> Query<'q, 'a> {
        #[inline(always)]
        pub(in super::super) fn new(a: &'q Analyzer<'a>) -> Self {
            Self(a)
        }

        #[inline(always)]
        pub(in super::super) fn analyzer(&self) -> &'q Analyzer<'a> {
            self.0
        }

        #[inline(always)]
        pub(in super::super) fn virtual_primary(
            &self,
            cls: PrimaryClass<'a>,
        ) -> Result<Option<PrimaryClass<'a>>, AnalyzerFailure> {
            primary_bases_cpp::itanium_virtual_primary(self, cls)
        }

        pub(in super::super) fn demand_primary(
            &self,
            cls: PrimaryClass<'a>,
            is_virtual: &mut bool,
        ) -> Result<Option<PrimaryClass<'a>>, AnalyzerFailure> {
            Ok(self
                .0
                .itanium_primary(cls.record(), is_virtual)?
                .map(PrimaryClass))
        }

        pub(in super::super) fn class_size(
            &self,
            cls: PrimaryClass<'a>,
            size: &mut u64,
            alignment: &mut u64,
        ) -> Result<bool, AnalyzerFailure> {
            let Some(ty) = cls.record().base.r#type.get() else {
                return Ok(false);
            };
            self.0.type_size(ty, size, alignment, 0)
        }

        pub(in super::super) fn reset_class_stack(
            &self,
            cls: PrimaryClass<'a>,
        ) -> Result<(), crate::compat::BadAlloc> {
            self.0.itanium_stack_.assign(1, cls.record())
        }

        pub(in super::super) fn push_class_stack(
            &self,
            cls: PrimaryClass<'a>,
        ) -> Result<(), crate::compat::BadAlloc> {
            self.0.itanium_stack_.push(cls.record())
        }

        pub(in super::super) fn take_class_stack_top(&self) -> PrimaryClass<'a> {
            let top = self.0.itanium_stack_.last().must();
            self.0.itanium_stack_.pop();
            PrimaryClass(top)
        }

        pub(in super::super) fn push_walk(
            &self,
            edge: Edge<'a>,
        ) -> Result<(), crate::compat::BadAlloc> {
            self.0.itanium_walk_.push(edge.record())
        }

        pub(in super::super) fn take_walk_top(&self) -> Edge<'a> {
            let top = self.0.itanium_walk_.last().must();
            self.0.itanium_walk_.pop();
            Edge(top)
        }

        pub(in super::super) fn reset_indirect_stack(
            &self,
            cls: PrimaryClass<'a>,
        ) -> Result<(), crate::compat::BadAlloc> {
            self.0.has_indirect_stack_.assign(1, cls.record())
        }

        pub(in super::super) fn push_indirect_stack(
            &self,
            cls: PrimaryClass<'a>,
        ) -> Result<(), crate::compat::BadAlloc> {
            self.0.has_indirect_stack_.push(cls.record())
        }

        pub(in super::super) fn indirect_stack_top(&self) -> PrimaryClass<'a> {
            let top = self.0.has_indirect_stack_.last().must();
            PrimaryClass(top)
        }

        pub(in super::super) fn advance_claim_frame(&self, index: usize) -> Option<Edge<'a>> {
            let mut frame = self.0.claim_frames_.at(index);
            let old = frame.next.map(Edge)?;
            frame.next = old.next().map(Edge::record);
            self.0.claim_frames_.set_at(index, frame);
            Some(old)
        }

        pub(in super::super) fn claim_node(&self, index: usize) -> (ClaimNode<'a>, Edge<'a>) {
            let item = self.0.claim_nodes_.at(index);
            (item, Edge(item.edge.must()))
        }

        pub(in super::super) fn claim_entry(&self, index: usize) -> (ClaimEntry<'a>, Edge<'a>) {
            let item = self.0.claim_entries_.at(index);
            (item, Edge(item.vbase))
        }

        pub(in super::super) fn empty_subobjects(
            &self,
            cls: PrimaryClass<'a>,
            offset: u64,
            walk: EmptyWalk,
            location: u32,
        ) -> Result<bool, AnalyzerFailure> {
            self.0
                .empty_subobjects(cls.record(), offset, walk, location, false)
        }
    }

    impl<'a> Analyzer<'a> {
        pub(in super::super) fn layout_primary(
            &self,
            entity: &'a ClassEntity,
        ) -> Result<Option<&'a BaseClass>, AnalyzerFailure> {
            primary_bases_cpp::layout_primary(Query(self), PrimaryClass::from_ref(entity))
        }

        #[inline(never)]
        pub(super) fn indirect_primaries(
            &self,
            entity: &'a ClassEntity,
        ) -> Result<bool, AnalyzerFailure> {
            primary_bases_cpp::indirect_primaries(Query(self), PrimaryClass::from_ref(entity))
        }

        #[inline(never)]
        pub(in super::super) fn has_indirect_primaries(
            &self,
            entity: &'a ClassEntity,
        ) -> Result<bool, AnalyzerFailure> {
            primary_bases_cpp::has_indirect_primaries(Query(self), PrimaryClass::from_ref(entity))
        }

        #[inline(never)]
        pub(super) fn claim_primaries(
            &self,
            entity: &'a ClassEntity,
            location: u32,
        ) -> Result<(), AnalyzerFailure> {
            primary_bases_cpp::claim_primaries(
                Query(self),
                PrimaryClass::from_ref(entity),
                location,
            )
        }

        #[inline(never)]
        pub(super) fn plan_claims(
            &self,
            entity: &'a ClassEntity,
            primary: Option<&'a BaseClass>,
        ) -> Result<(), AnalyzerFailure> {
            primary_bases_cpp::plan_claims(Query(self), PrimaryClass::from_ref(entity), primary)
        }

        pub(super) fn claimed_conflict(
            &self,
            resolver: &BaseClass,
            offset: u64,
            location: u32,
        ) -> Result<bool, AnalyzerFailure> {
            primary_bases_cpp::claimed_conflict(Query(self), resolver, offset, location)
        }

        pub(super) fn record_claimed(
            &self,
            resolver: &BaseClass,
            offset: u64,
            walk: EmptyWalk,
            location: u32,
        ) -> Result<(), AnalyzerFailure> {
            primary_bases_cpp::record_claimed(Query(self), resolver, offset, walk, location)
        }
    }
}
