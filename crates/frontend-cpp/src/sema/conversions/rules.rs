//! Translation of dev/src/sema/conversions.cpp.
//! Every conversion query runs over safe shared graph references and bounded
//! `TypeTable` / `Slot` operations; no borrow spans a class-completion demand.
#![forbid(unsafe_code)]
use super::conversions_h::{
    BoundConversions, CTagPair, CTagPairHash, ConversionRules, IsVoid, Operand, TypeSlot,
};
use super::entity_records_h::{
    ClassEntity, Entity, EntityKind, EnumEntity, EnumeratorEntity, VariableEntity,
};
use super::expression_facts_h::{
    CArrayPointerExtension, ConversionDraft, ConversionForm, ConversionRank, LvalueTransform,
    ValueCategory, ValueConversion, kBitField, kNullLiteral,
};
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::fundamental_type_h::{FundamentalType, IsFloatingFundamental};
use super::identifier_table_h::Identifier;
use super::integral_arithmetic_h::{
    IntegralKind, IntegralKindOf, IsBooleanEnumeration, IsIntegralType, IsScopedEnumeration,
    IsSignedType, PromotedType,
};
use super::lookup_h::NameLookup;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{BindingKind, ScopeKind};
use super::semantic_types_h::{Type, TypeKind, kAtomic, kConst, kRestrict};
use super::type_table_h::TypeTable;
use super::vtable_records_h::VirtualBaseView;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::reentrant::Slot;
use crate::compat::{BadAlloc, vector};
use std::ptr;

// E preserves exceptions from the analyzer without allocating a boxed error or
// merging rejection (false) with unwinding.
pub trait ClassCompleter<'a, E = BadAlloc> {
    fn rules(&self) -> &ConversionRules<'a, E>;

    fn complete(&self, cls: &'a ClassEntity) -> Result<(), E>;

    fn begin_c_composite_record(&self, prototype: &'a ClassEntity) -> Result<&'a ClassEntity, E> {
        let _ = prototype;
        panic!("C composite record completer")
    }

    fn finish_c_composite_record(
        &self,
        record: &'a ClassEntity,
        prototype: &'a ClassEntity,
        member_types: &[&'a Type],
    ) -> Result<(), E> {
        let _ = (record, prototype, member_types);
        panic!("C composite record completer")
    }

    fn c23_alignments(&self) -> Option<&Slot<PointerMap>> {
        None
    }
}

impl<'a, E> ClassCompleter<'a, E> for ConversionRules<'a, E> {
    #[inline(always)]
    fn rules(&self) -> &ConversionRules<'a, E> {
        self
    }

    fn complete(&self, _cls: &'a ClassEntity) -> Result<(), E> {
        Ok(())
    }
}

impl<'a> super::analyzer_h::Analyzer<'a> {
    /// The analyzer's conversion rules bound to this analyzer as completer.
    #[inline(always)]
    pub(super) fn conversions(
        &self,
    ) -> BoundConversions<'_, 'a, Self, super::analyzer_h::AnalyzerFailure> {
        BoundConversions::new(self)
    }
}

fn MatchCRecordMembers<'t>(
    first: &'t ClassEntity,
    second: &'t ClassEntity,
    aliases: Option<&Slot<PointerMap>>,
    mut match_type: impl FnMut(&'t VariableEntity, &'t VariableEntity) -> Result<bool, BadAlloc>,
) -> Result<bool, BadAlloc> {
    if first.key.get() != second.key.get()
        || first.member_count.get() != second.member_count.get()
        || first.pack.get() != second.pack.get()
        || first.packed.get() != second.packed.get()
        || first.c_definition_alignment.get() != second.c_definition_alignment.get()
    {
        return Ok(false);
    }
    let mut next_right = second.members.get();
    let mut next_left = first.members.get();
    while let Some(left) = next_left {
        let a = left.variable.get_as::<VariableEntity>().must();
        let right = next_right.must();
        let b = right.variable.get_as::<VariableEntity>().must();
        if a.base.name.get() != b.base.name.get()
            || left.bit_field.get() != right.bit_field.get()
            || left.width.get() != right.width.get()
            || left.packed.get() != right.packed.get()
            || a.alignment_request.get() != b.alignment_request.get()
            || aliases.is_some_and(|aliases| {
                aliases.find(ptr::from_ref(a).cast()) != aliases.find(ptr::from_ref(b).cast())
            })
        {
            return Ok(false);
        }
        if a.base.r#type.get().must().canonical.ptr() != b.base.r#type.get().must().canonical.ptr()
            && !match_type(a, b)?
        {
            return Ok(false);
        }
        next_left = left.next.get();
        next_right = right.next.get();
    }
    Ok(true)
}

fn CAnonymousMembers(first: &VariableEntity, second: &VariableEntity) -> bool {
    if !first.base.name.is_null()
        || !second.base.name.is_null()
        || first.base.r#type.get().must().cv != second.base.r#type.get().must().cv
    {
        return false;
    }
    let a = first
        .base
        .r#type
        .get()
        .must()
        .unqualified_type()
        .class_entity();
    let b = second
        .base
        .r#type
        .get()
        .must()
        .unqualified_type()
        .class_entity();
    a.is_some_and(|a| !a.storage.is_null()) && b.is_some_and(|b| !b.storage.is_null())
}

#[inline(never)]
pub(super) fn SameCRecordDefinition(
    first: &ClassEntity,
    second: &ClassEntity,
    aliases: &Slot<PointerMap>,
) -> Result<bool, BadAlloc> {
    MatchCRecordMembers(first, second, Some(aliases), |a, b| {
        if !CAnonymousMembers(a, b) {
            return Ok(false);
        }
        SameCRecordDefinition(
            a.base
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .must(),
            b.base
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .must(),
            aliases,
        )
    })
}

fn EnumeratorHigh(enumerator: GraphRef<'_, EnumeratorEntity>, is_signed: bool) -> u64 {
    if let Some(high) = super::entity_records_h::wide_enumerator_high(enumerator) {
        return high;
    }
    if is_signed && enumerator.value.bits.get() >> 63 != 0 {
        u64::MAX
    } else {
        0
    }
}

pub fn SameCEnumValue(
    original: GraphRef<'_, EnumeratorEntity>,
    low: u64,
    high: u64,
    negative: bool,
) -> bool {
    let is_signed = IsSignedType(original.value.type_ref());
    original.value.bits.get() == low
        && EnumeratorHigh(original, is_signed) == high
        && negative == (is_signed && high >> 63 != 0)
}

fn CEnumMember<'n>(
    names: &'n NameLookup<'n>,
    ty: &EnumEntity,
    name: &Identifier,
) -> Option<GraphRef<'n, EnumeratorEntity>> {
    let entry = names.find(ty.base.owner.get()?, name)?;
    let value = entry.value?;
    if value.kind != BindingKind::Enumerator {
        return None;
    }
    let member = value
        .as_ref()
        .entity
        .handle()?
        .downcast::<EnumeratorEntity>()?;
    if ptr::eq(member.enumeration.ptr(), ty) {
        Some(member)
    } else {
        None
    }
}

impl FlatMapHash<CTagPair> for CTagPairHash {
    fn hash(&self, pair: &CTagPair) -> u64 {
        ((pair.first.addr() as u64) >> 3).wrapping_mul(0x9e3779b97f4a7c15)
            ^ ((pair.second.addr() as u64) >> 3)
    }
}

impl CTagPair {
    #[inline(always)]
    fn from_classes(first: &ClassEntity, second: &ClassEntity) -> Self {
        Self {
            first: ptr::from_ref(&first.base),
            second: ptr::from_ref(&second.base),
        }
    }

    fn symmetric_key(self) -> Self {
        if self.second.addr() < self.first.addr() {
            Self {
                first: self.second,
                second: self.first,
            }
        } else {
            self
        }
    }
}

struct CTagComparison<'t> {
    stable: bool,
    // Drop releases the queue before the seen map, matching C++ reverse field drop order.
    records: Vec<(&'t ClassEntity, &'t ClassEntity)>,
    seen: FlatMap<CTagPair, bool, CTagPairHash>,
}

impl<'t> CTagComparison<'t> {
    fn add_record(&mut self, a: &'t ClassEntity, b: &'t ClassEntity) -> Result<(), BadAlloc> {
        let (first, second) = if ptr::from_ref(b).addr() < ptr::from_ref(a).addr() {
            (b, a)
        } else {
            (a, b)
        };
        let pair = CTagPair::from_classes(first, second);
        if self.seen.contains(&pair) {
            return Ok(());
        }
        self.seen.insert(&pair, &true)?;
        vector::push(&mut self.records, (first, second))
    }
}

fn IsFundamental(mut r#type: &Type, which: FundamentalType) -> bool {
    r#type = r#type.unqualified_type();
    r#type.kind == TypeKind::Fundamental && r#type.fundamental == which
}
fn IsBool(r#type: &Type) -> bool {
    IsFundamental(r#type, FundamentalType::Bool)
}
fn IsNullptrT(r#type: &Type) -> bool {
    IsFundamental(r#type, FundamentalType::NullptrT)
}
fn IsPointerLike(mut r#type: &Type) -> bool {
    r#type = r#type.unqualified_type();
    r#type.kind == TypeKind::Pointer || r#type.kind == TypeKind::MemberPointer
}
fn CvOf(mut r#type: &Type) -> u8 {
    while let Some(element) = r#type.array_element() {
        r#type = element;
    }
    r#type.cv
}
fn ClassEntityOf(mut r#type: &Type) -> Option<&ClassEntity> {
    r#type = r#type.unqualified_type();
    r#type.class_entity()
}
fn IsIntegralPromotion(types: &TypeTable<'_>, source: &Type, target: &Type) -> bool {
    if !IsIntegralOrUnscopedEnum(source)
        || target.kind != TypeKind::Fundamental
        || !IsIntegralType(target)
    {
        return false;
    }
    if let Some(entity) = source.enum_entity()
        && entity.fixed.get()
        && ptr::eq(entity.underlying.ptr(), target)
    {
        return true;
    }
    ptr::eq(PromotedType(types, source), target) && !ptr::eq(source, target)
}
fn SameArrayShape(mut a: &Type, mut b: &Type) -> bool {
    while let Some(ea) = a.array_element() {
        let Some(eb) = b.array_element() else {
            break;
        };
        if a.bound != b.bound {
            return false;
        }
        a = ea;
        b = eb;
    }
    ptr::eq(a.unqualified_type(), b.unqualified_type())
}
fn SimilarLevels(mut a: &Type, mut b: &Type, added: &mut bool, convertible: &mut bool) -> bool {
    *added = false;
    *convertible = true;
    let mut const_so_far = true;
    let mut level = 0u32;
    loop {
        a = a.unqualified_type();
        b = b.unqualified_type();
        if a.kind != b.kind {
            return false;
        }
        if a.kind == TypeKind::MemberPointer && a.owner.get() != b.owner.get() {
            return false;
        }
        if a.kind != TypeKind::Pointer && a.kind != TypeKind::MemberPointer {
            return level != 0 && ptr::eq(a, b);
        }
        let (Some(ea), Some(eb)) = (a.element_type(), b.element_type()) else {
            return false;
        };
        let ca = CvOf(ea);
        let cb = CvOf(eb);
        if (ca & !cb) != 0 {
            *convertible = false;
        }
        if ca != cb {
            *added = true;
            if !const_so_far || (level != 0 && (ca ^ cb) & kRestrict != 0) {
                *convertible = false;
            }
        }
        const_so_far = const_so_far && (cb & kConst) != 0;
        if ea.kind == TypeKind::Function || eb.kind == TypeKind::Function {
            return ptr::eq(ea, eb);
        }
        if ea.kind == TypeKind::Array || eb.kind == TypeKind::Array {
            return SameArrayShape(ea, eb);
        }
        if ea.unqualified_type().kind != TypeKind::Pointer
            && ea.unqualified_type().kind != TypeKind::MemberPointer
        {
            return ptr::eq(ea.unqualified_type(), eb.unqualified_type());
        }
        a = ea;
        b = eb;
        level = level.wrapping_add(1);
    }
}
fn DerivationTarget<'a>(conversion: &ConversionDraft<'a>) -> Option<&'a Type> {
    let result = conversion.result?.unqualified_type();
    if result.kind == TypeKind::Pointer {
        result.element_type()
    } else {
        Some(result)
    }
}

pub fn IsFloating(mut r#type: &Type) -> bool {
    r#type = r#type.unqualified_type();
    r#type.kind == TypeKind::Fundamental && IsFloatingFundamental(r#type.fundamental)
}
pub fn IsComplex(r#type: &Type) -> bool {
    r#type.unqualified_type().kind == TypeKind::Complex
}
pub fn IsArithmetic(r#type: &Type) -> bool {
    IsIntegralType(r#type) || IsFloating(r#type)
}
pub fn IsIntegralOrUnscopedEnum(r#type: &Type) -> bool {
    IsIntegralType(r#type)
        || (r#type.unqualified_type().kind == TypeKind::Enum && !IsScopedEnumeration(r#type))
}
pub fn IsScalar(mut r#type: &Type) -> bool {
    r#type = r#type.unqualified_type();
    IsArithmetic(r#type)
        || r#type.kind == TypeKind::Enum
        || r#type.kind == TypeKind::Pointer
        || r#type.kind == TypeKind::MemberPointer
        || IsNullptrT(r#type)
}
pub fn IsObjectPointer(mut r#type: &Type) -> bool {
    r#type = r#type.unqualified_type();
    r#type
        .pointee()
        .is_some_and(|pointee| pointee.kind != TypeKind::Function)
}
#[inline(never)]
pub fn IndirectVirtualBases(cls: &ClassEntity) -> u32 {
    let mut count = 0u32;
    for base in VirtualBaseView(cls) {
        count = count.wrapping_add(if base.direct { 0 } else { 1 });
    }
    count
}
pub fn MemberClassOf(member: &Entity) -> Option<&ClassEntity> {
    let mut home = member.owner.get()?.entity.get_as::<ClassEntity>()?;
    while member.kind() == EntityKind::Variable
        && home.anonymous.get()
        && let Some(storage) = home.storage.get()
        && let Some(storage_entity) = storage.entity.get()
        && let Some(owner) = storage_entity.owner.get()
        && owner.kind == ScopeKind::Class
    {
        home = owner.entity.get_as::<ClassEntity>()?;
    }
    Some(home)
}

fn CArrayBoundStrength(ty: &Type) -> u32 {
    if ty.constant_array_bound() {
        return 3;
    }
    if !ty.runtime_bound().is_null() {
        return 2;
    }
    u32::from(ty.c_array_star())
}

fn CFunctionPrototypeStrength(ty: &Type) -> u32 {
    if !ty.c_unprototyped() {
        2
    } else {
        u32::from(ty.param_count() != 0)
    }
}

struct CTagCompositeRecord<'a> {
    first: &'a ClassEntity,
    second: &'a ClassEntity,
    first_parent: u32,
    reuse: u8,
    r#type: Option<&'a Type>,
    created: Option<&'a ClassEntity>,
}

impl CTagCompositeRecord<'_> {
    #[inline(always)]
    fn pair(&self) -> CTagPair {
        CTagPair::from_classes(self.first, self.second)
    }
}

struct CTagCompositeParentEdge {
    record: u32,
    next: u32,
}

struct CTagComposite<'a> {
    parents: Vec<CTagCompositeParentEdge>,
    records: Vec<CTagCompositeRecord<'a>>,
    indices: FlatMap<CTagPair, u32, CTagPairHash>,
}

impl<'a> CTagComposite<'a> {
    const Prior: u8 = 1;
    const Declared: u8 = 2;
    const Either: u8 = Self::Prior | Self::Declared;

    fn add_record(
        &mut self,
        first: &'a ClassEntity,
        second: &'a ClassEntity,
    ) -> Result<u32, BadAlloc> {
        let pair = CTagPair::from_classes(first, second);
        if let Some(&found) = self.indices.get(&pair) {
            return Ok(found);
        }
        let index = self.records.len() as u32;
        self.indices.insert(&pair, &index)?;
        vector::push(
            &mut self.records,
            CTagCompositeRecord {
                first,
                second,
                first_parent: PointerMap::kMissing,
                reuse: Self::Either,
                r#type: None,
                created: None,
            },
        )?;
        Ok(index)
    }

    fn prefer(&mut self, index: u32, prior: u32, declared: u32) {
        if prior != declared {
            self.records[index as usize].reuse &= if prior > declared {
                Self::Prior
            } else {
                Self::Declared
            };
        }
    }

    fn require_members(
        &mut self,
        prior: &'a Type,
        declared: &'a Type,
        index: u32,
    ) -> Result<(), BadAlloc> {
        if ptr::eq(prior.canonical_type(), declared.canonical_type()) {
            return Ok(());
        }
        match declared.kind {
            TypeKind::Pointer => {
                self.require_members(
                    prior.element_type().must(),
                    declared.element_type().must(),
                    index,
                )?;
            }
            TypeKind::Array => {
                self.prefer(
                    index,
                    CArrayBoundStrength(prior),
                    CArrayBoundStrength(declared),
                );
                self.require_members(
                    prior.element_type().must(),
                    declared.element_type().must(),
                    index,
                )?;
            }
            TypeKind::Function => {
                self.prefer(
                    index,
                    CFunctionPrototypeStrength(prior),
                    CFunctionPrototypeStrength(declared),
                );
                self.require_members(
                    prior.element_type().must(),
                    declared.element_type().must(),
                    index,
                )?;
                if !prior.c_unprototyped() && !declared.c_unprototyped() {
                    for (&p, &d) in prior.param_list().iter().zip(declared.param_list()) {
                        self.require_members(p.unqualified_type(), d.unqualified_type(), index)?;
                    }
                }
            }
            TypeKind::Class => {
                let child =
                    self.add_record(prior.class_entity().must(), declared.class_entity().must())?;
                let link = &mut self.records[child as usize];
                vector::push(
                    &mut self.parents,
                    CTagCompositeParentEdge {
                        record: index,
                        next: link.first_parent,
                    },
                )?;
                link.first_parent = (self.parents.len() - 1) as u32;
            }
            _ => {}
        }
        Ok(())
    }

    fn plan(&mut self, first: &'a ClassEntity, second: &'a ClassEntity) -> Result<(), BadAlloc> {
        self.add_record(first, second)?;
        let mut i = 0;
        while i < self.records.len() {
            let prior = self.records[i].first;
            let declared = self.records[i].second;
            self.prefer(
                i as u32,
                u32::from(prior.may_alias.get()),
                u32::from(declared.may_alias.get()),
            );
            let mut next_a = prior.members.get();
            let mut next_b = declared.members.get();
            while let Some(a) = next_a {
                let b = next_b.must();
                self.require_members(
                    a.variable.get().must().r#type.get().must(),
                    b.variable.get().must().r#type.get().must(),
                    i as u32,
                )?;
                next_a = a.next.get();
                next_b = b.next.get();
            }
            i += 1;
        }
        self.propagate_reuse()?;
        self.plan_anonymous_members();
        Ok(())
    }

    fn propagate_reuse(&mut self) -> Result<(), BadAlloc> {
        let mut pending = Vec::new();
        for i in 0..self.records.len() {
            if self.records[i].reuse != Self::Either {
                vector::push(&mut pending, i as u32)?;
            }
        }
        let mut i = 0;
        while i < pending.len() {
            let child = pending[i] as usize;
            let mut link = self.records[child].first_parent;
            while link != PointerMap::kMissing {
                let index = self.parents[link as usize].record;
                let reuse = self.records[index as usize].reuse & self.records[child].reuse;
                if reuse != self.records[index as usize].reuse {
                    self.records[index as usize].reuse = reuse;
                    vector::push(&mut pending, index)?;
                }
                link = self.parents[link as usize].next;
            }
            i += 1;
        }
        Ok(())
    }

    fn plan_anonymous_members(&mut self) {
        for i in 0..self.records.len() {
            if self.records[i].reuse != 0 {
                continue;
            }
            let mut next_a = self.records[i].first.members.get();
            let mut next_b = self.records[i].second.members.get();
            while let Some(a) = next_a {
                let b = next_b.must();
                let left = a.variable.get_as::<VariableEntity>().must();
                let right = b.variable.get_as::<VariableEntity>().must();
                if CAnonymousMembers(left, right) {
                    let child = CTagPair {
                        first: left.base.r#type.get().must().entity.ptr(),
                        second: right.base.r#type.get().must().entity.ptr(),
                    };
                    if let Some(&index) = self.indices.get(&child) {
                        self.records[index as usize].reuse = 0;
                    }
                }
                next_a = a.next.get();
                next_b = b.next.get();
            }
        }
    }
}

/// Safe inline-8 parameter buffer mirroring `SmallList<const Type*, 8>` growth.
enum InlineTypeList<'a> {
    Inline { buf: [&'a Type; 8], len: usize },
    Heap(Vec<&'a Type>),
}

impl<'a> InlineTypeList<'a> {
    #[inline]
    fn new(seed: &'a Type) -> Self {
        Self::Inline {
            buf: [seed; 8],
            len: 0,
        }
    }

    #[inline]
    fn is_empty(&self) -> bool {
        match self {
            Self::Inline { len, .. } => *len == 0,
            Self::Heap(items) => items.is_empty(),
        }
    }

    #[inline]
    fn as_slice(&self) -> &[&'a Type] {
        match self {
            Self::Inline { buf, len } => &buf[..*len],
            Self::Heap(items) => items.as_slice(),
        }
    }

    fn try_assign(&mut self, values: &[&'a Type]) -> Result<(), BadAlloc> {
        if values.len() <= 8 {
            match self {
                Self::Inline { buf, len } => {
                    buf[..values.len()].copy_from_slice(values);
                    *len = values.len();
                }
                Self::Heap(items) => {
                    items.clear();
                    items.extend_from_slice(values);
                }
            }
            return Ok(());
        }
        let capacity = values.len().max(16);
        let mut items = Vec::new();
        items.try_reserve_exact(capacity).map_err(|_| BadAlloc)?;
        items.extend_from_slice(values);
        *self = Self::Heap(items);
        Ok(())
    }

    fn push(&mut self, value: &'a Type) -> Result<(), BadAlloc> {
        match self {
            Self::Inline { buf, len } if *len < 8 => {
                buf[*len] = value;
                *len += 1;
                Ok(())
            }
            Self::Inline { buf, .. } => {
                let mut items = Vec::new();
                items.try_reserve_exact(16).map_err(|_| BadAlloc)?;
                items.extend_from_slice(buf);
                items.push(value);
                *self = Self::Heap(items);
                Ok(())
            }
            Self::Heap(items) => {
                if items.len() == items.capacity() {
                    let capacity = items.capacity().wrapping_mul(2).max(16);
                    items
                        .try_reserve_exact(capacity - items.len())
                        .map_err(|_| BadAlloc)?;
                }
                items.push(value);
                Ok(())
            }
        }
    }
}

impl<E> ConversionRules<'_, E> {
    pub fn c_pointer_extension(source: &Type, target: &Type) -> bool {
        if (IsVoid(source) && target.kind == TypeKind::Function)
            || (IsVoid(target) && source.kind == TypeKind::Function)
        {
            return true;
        }
        if (source.cv | target.cv) & kAtomic != 0 {
            return false;
        }
        let source = source.unqualified_type();
        let target = target.unqualified_type();
        if source.kind != TypeKind::Fundamental
            || target.kind != TypeKind::Fundamental
            || source.fundamental == target.fundamental
        {
            return false;
        }
        let family = |ty| match ty {
            FundamentalType::Char | FundamentalType::SignedChar => FundamentalType::UnsignedChar,
            FundamentalType::ShortInt => FundamentalType::UnsignedShortInt,
            FundamentalType::Int => FundamentalType::UnsignedInt,
            FundamentalType::LongInt => FundamentalType::UnsignedLongInt,
            FundamentalType::LongLongInt => FundamentalType::UnsignedLongLongInt,
            FundamentalType::Int128 => FundamentalType::UnsignedInt128,
            _ => ty,
        };
        family(source.fundamental) == family(target.fundamental)
    }

    pub fn qualification_convertible(from: &Type, to: &Type) -> bool {
        let mut added = false;
        let mut convertible = false;
        SimilarLevels(from, to, &mut added, &mut convertible) && convertible
    }

    pub fn casts_away_constness(mut from: &Type, mut to: &Type) -> bool {
        let mut const_so_far = true;
        loop {
            from = from.unqualified_type();
            to = to.unqualified_type();
            if !IsPointerLike(from) || !IsPointerLike(to) {
                return false;
            }
            let (Some(from_element), Some(to_element)) = (from.element_type(), to.element_type())
            else {
                return false;
            };
            let cf = CvOf(from_element);
            let ct = CvOf(to_element);
            if (cf & !ct) != 0 || (cf != ct && !const_so_far) {
                return true;
            }
            const_so_far = const_so_far && (ct & kConst) != 0;
            from = from_element;
            to = to_element;
        }
    }

    pub fn const_castable(mut from: &Type, mut to: &Type) -> bool {
        let mut levels = 0u32;
        loop {
            from = from.unqualified_type();
            to = to.unqualified_type();
            if !IsPointerLike(from) || !IsPointerLike(to) {
                return levels != 0
                    && !IsPointerLike(from)
                    && !IsPointerLike(to)
                    && from.kind != TypeKind::Function
                    && SameArrayShape(from, to);
            }
            if from.kind != to.kind
                || (from.kind == TypeKind::MemberPointer && from.owner.get() != to.owner.get())
            {
                return false;
            }
            let (Some(from_element), Some(to_element)) = (from.element_type(), to.element_type())
            else {
                return false;
            };
            if from_element.kind == TypeKind::Function || to_element.kind == TypeKind::Function {
                return levels != 0 && ptr::eq(from.canonical_type(), to.canonical_type());
            }
            from = from_element;
            to = to_element;
            levels = levels.wrapping_add(1);
        }
    }
}

impl<'r, 'a, C: ClassCompleter<'a, E> + ?Sized, E> BoundConversions<'r, 'a, C, E> {
    fn c_tag_compatible_in<'t>(
        self,
        source: &'t Type,
        target: &'t Type,
        anonymous_member: bool,
        comparison: Option<&mut CTagComparison<'t>>,
    ) -> Result<bool, BadAlloc> {
        let first = source.entity.handle().must();
        let second = target.entity.handle().must();
        if first.name.get() != second.name.get() || (first.name.is_null() && !anonymous_member) {
            return Ok(false);
        }
        let pair = CTagPair {
            first: first.as_ptr(),
            second: second.as_ptr(),
        }
        .symmetric_key();
        if self.rules().compatible_tags_.contains(&pair) {
            return Ok(true);
        }
        if source.kind == TypeKind::Enum {
            let a = first.cast::<EnumEntity>();
            let b = second.cast::<EnumEntity>();
            if a.fixed.get() != b.fixed.get()
                || (a.fixed.get() && a.underlying.ptr() != b.underlying.ptr())
            {
                return Ok(false);
            }
            let (Some(a_definition), Some(b_definition)) = (a.definition.get(), b.definition.get())
            else {
                let compatible = a.fixed.get() && a.definition.ptr() == b.definition.ptr();
                if compatible && let Some(comparison) = comparison {
                    comparison.stable = false;
                }
                return Ok(compatible);
            };
            if a_definition.name.is_null()
                || b_definition.name.is_null()
                || a_definition.enumerators.len() != b_definition.enumerators.len()
            {
                return Ok(false);
            }
            let names = self.rules().c23_names_.get().must();
            for enumerator in a_definition.enumerators.iter() {
                let Some(name) = enumerator.name.get() else {
                    return Ok(false);
                };
                let Some(a_member) = CEnumMember(names, a.get(), name) else {
                    return Ok(false);
                };
                let Some(b_member) = CEnumMember(names, b.get(), name) else {
                    return Ok(false);
                };
                let sign = IsSignedType(a_member.value.type_ref());
                let high = EnumeratorHigh(a_member, sign);
                if !SameCEnumValue(
                    b_member,
                    a_member.value.bits.get(),
                    high,
                    sign && high >> 63 != 0,
                ) {
                    return Ok(false);
                }
            }
            self.rules().compatible_tags_.insert(&pair, &true)?;
            return Ok(true);
        }
        let a = first.cast::<ClassEntity>().get();
        let b = second.cast::<ClassEntity>().get();
        if !a.complete.get()
            || !b.complete.get()
            || a.key.get() != b.key.get()
            || (a.anonymous.get() || b.anonymous.get()) != anonymous_member
            || a.alignment_request.get() != b.alignment_request.get()
        {
            return Ok(false);
        }
        if let Some(comparison) = comparison {
            comparison.add_record(a, b)?;
            return Ok(true);
        }

        let mut comparison = CTagComparison {
            stable: true,
            records: Vec::new(),
            seen: FlatMap::new(),
        };
        comparison.add_record(a, b)?;
        let aliases = self.host.c23_alignments();
        let mut i = 0;
        while i < comparison.records.len() {
            let (first_cls, second_cls) = comparison.records[i];
            if !MatchCRecordMembers(first_cls, second_cls, aliases, |left, right| {
                let left_ty = left.base.r#type.get().must();
                let right_ty = right.base.r#type.get().must();
                if CAnonymousMembers(left, right) {
                    return self.c_tag_compatible_in(
                        left_ty,
                        right_ty,
                        true,
                        Some(&mut comparison),
                    );
                }
                if left_ty.kind == TypeKind::Array
                    && right_ty.kind == TypeKind::Array
                    && left_ty.has_array_bound() != right_ty.has_array_bound()
                {
                    return Ok(false);
                }
                self.c_type_compatible_in(left_ty, right_ty, false, Some(&mut comparison))
            })? {
                return Ok(false);
            }
            i += 1;
        }
        if comparison.stable {
            for &(first_cls, second_cls) in &comparison.records {
                let matched = CTagPair::from_classes(first_cls, second_cls);
                self.rules().compatible_tags_.insert(&matched, &true)?;
            }
        }
        Ok(true)
    }

    fn c_function_compatible_in<'t>(
        self,
        source: &'t Type,
        target: &'t Type,
        mut comparison: Option<&mut CTagComparison<'t>>,
    ) -> Result<bool, BadAlloc> {
        let source = source.canonical_type();
        let target = target.canonical_type();
        if source.kind != TypeKind::Function || target.kind != TypeKind::Function {
            return Ok(false);
        }
        if ptr::eq(source, target) {
            return Ok(true);
        }
        if !source.c_unprototyped() && !target.c_unprototyped() {
            return self.c_type_compatible_in(source, target, false, comparison);
        }
        if !self.c_type_compatible_in(
            source.element_type().must(),
            target.element_type().must(),
            false,
            comparison.as_deref_mut(),
        )? {
            return Ok(false);
        }
        let unprototyped = if source.c_unprototyped() {
            source
        } else {
            target
        };
        let other = if source.c_unprototyped() {
            target
        } else {
            source
        };
        if unprototyped.param_count() != 0 && (!other.c_unprototyped() || other.param_count() != 0)
        {
            if unprototyped.param_count() != other.param_count() || other.variadic {
                return Ok(false);
            }
            for (&source_param, &target_param) in
                unprototyped.param_list().iter().zip(other.param_list())
            {
                if !self.c_type_compatible_in(
                    source_param.unqualified_type(),
                    target_param.unqualified_type(),
                    false,
                    comparison.as_deref_mut(),
                )? {
                    return Ok(false);
                }
            }
        }
        let prototype = if source.c_unprototyped() {
            target
        } else {
            source
        };
        if prototype.variadic {
            return Ok(false);
        }
        for &parameter in prototype.param_list() {
            let parameter = parameter.unqualified_type();
            let mut kind = IntegralKind::new(0, false, false, false);
            if IsFundamental(parameter, FundamentalType::Float)
                || IsBool(parameter)
                || parameter.kind == TypeKind::Enum
                || (IntegralKindOf(parameter, &mut kind) && kind.bits < 32)
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    #[inline(never)]
    pub fn c_function_compatible(self, source: &Type, target: &Type) -> Result<bool, BadAlloc> {
        self.c_function_compatible_in(source, target, None)
    }

    fn c_type_compatible_in<'t>(
        self,
        mut source: &'t Type,
        mut target: &'t Type,
        ignore_cv: bool,
        mut comparison: Option<&mut CTagComparison<'t>>,
    ) -> Result<bool, BadAlloc> {
        if ignore_cv && source.kind == TypeKind::Array && target.kind == TypeKind::Array {
            return Ok((source.bound == target.bound
                || !source.constant_array_bound()
                || !target.constant_array_bound())
                && self.c_type_compatible_in(
                    source.element_type().must(),
                    target.element_type().must(),
                    true,
                    comparison,
                )?);
        }
        if ignore_cv {
            if source.cv & kAtomic != target.cv & kAtomic {
                return Ok(false);
            }
            source = source.unqualified_type();
            target = target.unqualified_type();
        }
        let source = source.canonical_type();
        let target = target.canonical_type();
        if ptr::eq(source, target) {
            return Ok(true);
        }
        if source.cv != target.cv {
            return Ok(false);
        }
        if source.kind == TypeKind::Enum && target.kind != TypeKind::Enum {
            let Some(underlying) = source.entity.get_as::<EnumEntity>().must().underlying.get()
            else {
                return Ok(false);
            };
            return self.c_type_compatible_in(underlying, target, false, comparison);
        }
        if target.kind == TypeKind::Enum && source.kind != TypeKind::Enum {
            let Some(underlying) = target.entity.get_as::<EnumEntity>().must().underlying.get()
            else {
                return Ok(false);
            };
            return self.c_type_compatible_in(source, underlying, false, comparison);
        }
        if source.kind != target.kind {
            return Ok(false);
        }
        if matches!(source.kind, TypeKind::Class | TypeKind::Enum) {
            return Ok(self.rules().c23_names_.get().is_some()
                && self.c_tag_compatible_in(source, target, false, comparison)?);
        }
        if source.kind == TypeKind::Pointer {
            return self.c_type_compatible_in(
                source.element_type().must(),
                target.element_type().must(),
                false,
                comparison,
            );
        }
        if source.kind == TypeKind::Array {
            return Ok((source.bound == target.bound
                || !source.constant_array_bound()
                || !target.constant_array_bound())
                && self.c_type_compatible_in(
                    source.element_type().must(),
                    target.element_type().must(),
                    false,
                    comparison,
                )?);
        }
        if source.kind != TypeKind::Function {
            return Ok(false);
        }
        if source.c_unprototyped() || target.c_unprototyped() {
            return self.c_function_compatible_in(source, target, comparison);
        }
        if source.variadic != target.variadic
            || source.param_count() != target.param_count()
            || !self.c_type_compatible_in(
                source.element_type().must(),
                target.element_type().must(),
                false,
                comparison.as_deref_mut(),
            )?
        {
            return Ok(false);
        }
        for (&source_param, &target_param) in source.param_list().iter().zip(target.param_list()) {
            if !self.c_type_compatible_in(
                source_param.unqualified_type(),
                target_param.unqualified_type(),
                false,
                comparison.as_deref_mut(),
            )? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    #[inline(never)]
    pub fn c_type_compatible(
        self,
        source: &Type,
        target: &Type,
        ignore_cv: bool,
    ) -> Result<bool, BadAlloc> {
        self.c_type_compatible_in(source, target, ignore_cv, None)
    }
}

impl<'r, 'a, C: ClassCompleter<'a, E> + ?Sized, E: From<BadAlloc>> BoundConversions<'r, 'a, C, E> {
    #[inline(never)]
    pub fn is_base_of(
        self,
        base: Option<&ClassEntity>,
        derived: Option<&'a ClassEntity>,
    ) -> Result<bool, E> {
        let (Some(base), Some(derived)) = (base, derived) else {
            return Ok(false);
        };
        if ptr::eq(base, derived) {
            return Ok(false);
        }
        if !derived.complete.get() {
            crate::compat::cpp_try!(self.host.complete(derived));
        }
        if derived.bases.is_null() {
            return Ok(false);
        }
        let rules = self.rules();
        let visit = rules.visit_.get().wrapping_add(1);
        rules.visit_.set(visit);
        let stack = &rules.base_stack_;
        stack.clear();
        crate::compat::cpp_try!(stack.push(derived));
        while let Some(current) = stack.pop() {
            let mut edge = current.bases.get();
            while let Some(edge_ref) = edge {
                let next = edge_ref.class();
                if ptr::eq(next, base) {
                    return Ok(true);
                }
                if next.derivation_visit.get() != visit {
                    next.derivation_visit.set(visit);
                    crate::compat::cpp_try!(stack.push(next));
                }
                edge = edge_ref.next.get();
            }
        }
        Ok(false)
    }

    #[inline]
    pub fn without_cv(self, r#type: &'a Type) -> Result<&'a Type, E> {
        if r#type.kind != TypeKind::Array {
            return Ok(r#type.unqualified_type());
        }
        let Some(inner) = r#type.element_type() else {
            return Ok(r#type.unqualified_type());
        };
        let element = crate::compat::cpp_try!(self.without_cv(inner));
        Ok(crate::compat::cpp_try!(self.rules().types_.array(
            element,
            r#type.bound,
            None,
        )))
    }

    #[inline(never)]
    pub fn reference_related(self, a: &'a Type, b: &'a Type) -> Result<bool, E> {
        let a = crate::compat::cpp_try!(self.without_cv(a.canonical_type()));
        let b = crate::compat::cpp_try!(self.without_cv(b.canonical_type()));
        if ptr::eq(a, b) {
            return Ok(true);
        }
        if crate::compat::cpp_try!(self.function_conversion(b, a)) {
            return Ok(true);
        }
        let mut added = false;
        let mut convertible = false;
        if IsPointerLike(a) && IsPointerLike(b) && SimilarLevels(a, b, &mut added, &mut convertible)
        {
            return Ok(true);
        }
        self.is_base_of(ClassEntityOf(a), ClassEntityOf(b))
    }

    pub fn function_conversion(self, source: &'a Type, target: &'a Type) -> Result<bool, E> {
        let rules = self.rules();
        if rules.c_source_.get()
            && crate::compat::cpp_try!(self.c_function_compatible(source, target))
        {
            return Ok(true);
        }
        if !source.is_nothrow_function()
            || target.kind != TypeKind::Function
            || !target.owner.is_null()
        {
            return Ok(false);
        }
        let Some(result) = source.element_type() else {
            return Ok(false);
        };
        let throwing = crate::compat::cpp_try!(rules.types_.function(
            result,
            source.param_list(),
            source.variadic,
            source.function_cv,
            source.r#ref,
        ));
        Ok(ptr::eq(throwing, target))
    }

    pub(super) fn c_compatible_array_pointees(
        self,
        source: &Type,
        target: &Type,
    ) -> Result<bool, E> {
        Ok(source.kind == TypeKind::Array
            && target.kind == TypeKind::Array
            && self.c_type_compatible(source, target, true)?)
    }

    fn c_array_pointer_conversion(
        self,
        from: &Type,
        to: &Type,
        out: &mut ConversionDraft<'a>,
    ) -> Result<bool, E> {
        let through_void = IsVoid(from) || IsVoid(to);
        if !through_void && !self.c_compatible_array_pointees(from, to)? {
            return Ok(false);
        }
        let source_cv = CArrayPointerQualifiers(from, self.rules().c23_.get() || !through_void);
        let target_cv = CArrayPointerQualifiers(to, self.rules().c23_.get() || !through_void);
        if source_cv & !target_cv == 0 {
            if !self.rules().c23_.get() && !through_void && source_cv != target_cv {
                out.c_array_extension = CArrayPointerExtension::C23Qualification;
            }
            return Ok(true);
        }
        if !self.rules().c23_.get()
            && through_void
            && source_cv & !CArrayPointerQualifiers(to, true) == 0
        {
            out.c_array_extension = CArrayPointerExtension::C23Qualification;
            return Ok(true);
        }
        if !self.rules().c_extensions_.get() || (!self.rules().c23_.get() && !through_void) {
            return Ok(false);
        }
        out.c_array_extension = CArrayPointerExtension::DiscardedQualifiers;
        Ok(true)
    }

    fn c_composite_record(
        self,
        prior: &'a Type,
        declared: &'a Type,
        planned: Option<&CTagComposite<'a>>,
    ) -> Result<&'a Type, E> {
        let prior_cls = prior.class_entity().must();
        let declared_cls = declared.class_entity().must();
        let pair = CTagPair::from_classes(prior_cls, declared_cls);
        if let Some(planned) = planned {
            let index = *planned.indices.get(&pair).must();
            let ty = planned.records[index as usize].r#type.must();
            return Ok(self.rules().types_.qualified(ty, declared.cv)?);
        }
        if let Some(saved) = self
            .rules()
            .composite_tags_
            .find(&pair.symmetric_key())
            .and_then(|slot| slot.0)
        {
            return Ok(self.rules().types_.qualified(saved, declared.cv)?);
        }
        let mut composite = CTagComposite {
            indices: FlatMap::new(),
            records: Vec::new(),
            parents: Vec::new(),
        };
        composite.plan(prior_cls, declared_cls)?;
        for item in &mut composite.records {
            let a = item.first;
            let b = item.second;
            if item.reuse == 0 {
                if !b.anonymous.get()
                    && let Some(saved) = self
                        .rules()
                        .composite_tags_
                        .find(&item.pair().symmetric_key())
                        .and_then(|slot| slot.0)
                {
                    item.r#type = Some(saved);
                    continue;
                }
                let created = self.host.begin_c_composite_record(b)?;
                created
                    .may_alias
                    .set(a.may_alias.get() || b.may_alias.get());
                item.created = Some(created);
                item.r#type = created.base.r#type.get();
            } else {
                item.r#type = if item.reuse & CTagComposite::Declared != 0 {
                    b.base.r#type.get()
                } else {
                    a.base.r#type.get()
                };
            }
        }
        let mut members = Vec::new();
        for i in (0..composite.records.len()).rev() {
            let Some(created) = composite.records[i].created else {
                continue;
            };
            let prior = composite.records[i].first;
            let target = composite.records[i].second;
            let mut next_b = target.members.get();
            members.clear();
            let mut next_a = prior.members.get();
            while let Some(a) = next_a {
                let b = next_b.must();
                let ty = self.c_composite_type_planned(
                    a.variable.get().must().r#type.get().must(),
                    b.variable.get().must().r#type.get().must(),
                    Some(&composite),
                )?;
                vector::push(&mut members, ty)?;
                next_a = a.next.get();
                next_b = b.next.get();
            }
            self.host
                .finish_c_composite_record(created, target, &members)?;
        }
        for item in &composite.records {
            let key = item.pair().symmetric_key();
            if !item.second.anonymous.get() && !self.rules().composite_tags_.contains(&key) {
                self.rules()
                    .composite_tags_
                    .insert(&key, &TypeSlot(item.r#type))?;
            }
        }
        Ok(self
            .rules()
            .types_
            .qualified(composite.records[0].r#type.must(), declared.cv)?)
    }

    pub(super) fn c_composite_type(
        self,
        prior: &'a Type,
        declared: &'a Type,
    ) -> Result<&'a Type, E> {
        self.c_composite_type_planned(prior, declared, None)
    }

    fn c_composite_type_planned(
        self,
        prior: &'a Type,
        declared: &'a Type,
        planned: Option<&CTagComposite<'a>>,
    ) -> Result<&'a Type, E> {
        if ptr::eq(prior.canonical_type(), declared.canonical_type()) {
            return Ok(declared);
        }
        match declared.kind {
            TypeKind::Class => self.c_composite_record(prior, declared, planned),
            TypeKind::Pointer => {
                let prior_element = prior.element_type().must();
                let declared_element = declared.element_type().must();
                let element =
                    self.c_composite_type_planned(prior_element, declared_element, planned)?;
                if ptr::eq(element, declared_element) {
                    return Ok(declared);
                }
                if ptr::eq(element, prior_element) {
                    return Ok(prior);
                }
                let pointer = self.rules().types_.pointer(element)?;
                Ok(self.rules().types_.qualified(pointer, declared.cv)?)
            }
            TypeKind::Array => {
                let mut bounds = declared;
                if !declared.constant_array_bound()
                    && (prior.constant_array_bound()
                        || (declared.runtime_bound().is_null()
                            && (!prior.runtime_bound().is_null() || prior.c_array_star())))
                {
                    bounds = prior;
                }
                let element = self.c_composite_type_planned(
                    prior.element_type().must(),
                    declared.element_type().must(),
                    planned,
                )?;
                if ptr::eq(element, bounds.element_type().must()) {
                    return Ok(bounds);
                }
                if bounds.c_array_star() {
                    return Ok(self.rules().types_.c_array_star(element)?);
                }
                Ok(self.rules().types_.array_with_bound(
                    element,
                    bounds.bound,
                    None,
                    bounds.runtime_bound_node(),
                    bounds.zero_length_array(),
                )?)
            }
            TypeKind::Function => self.c_composite_function(prior, declared, planned),
            _ => Ok(declared),
        }
    }

    #[inline(never)]
    pub(super) fn c_array_pointer_composite(
        self,
        first: &'a Type,
        second: &'a Type,
    ) -> Result<Option<&'a Type>, E> {
        if IsVoid(first) || IsVoid(second) {
            let cv = CArrayPointerQualifiers(first, self.rules().c23_.get())
                | CArrayPointerQualifiers(second, self.rules().c23_.get());
            let types = self.rules().types_;
            let void = types.fundamental_ref(FundamentalType::Void).must();
            let qualified = types.qualified(void, cv)?;
            return Ok(Some(types.pointer(qualified)?));
        }
        if self.c_type_compatible(first, second, false)? {
            let ty = self.c_composite_type(first, second)?;
            return Ok(Some(self.rules().types_.pointer(ty)?));
        }
        if !self.c_compatible_array_pointees(first, second)? {
            return Ok(None);
        }
        let cv = CArrayPointerQualifiers(first, true) | CArrayPointerQualifiers(second, true);
        let types = self.rules().types_;
        let second = types.c_typeof_unqualified(second)?;
        let first = types.c_typeof_unqualified(first)?;
        let composite = self.c_composite_type(first, second)?;
        let qualified = types.qualified(composite, cv)?;
        Ok(Some(types.pointer(qualified)?))
    }

    fn c_composite_function(
        self,
        prior: &'a Type,
        declared: &'a Type,
        planned: Option<&CTagComposite<'a>>,
    ) -> Result<&'a Type, E> {
        let result = self.c_composite_type_planned(
            prior.element_type().must(),
            declared.element_type().must(),
            planned,
        )?;
        let mut shape = declared;
        if declared.c_unprototyped()
            && (!prior.c_unprototyped() || prior.param_count() > declared.param_count())
        {
            shape = prior;
        }
        let mut combined = InlineTypeList::new(result);
        if !prior.c_unprototyped() && !declared.c_unprototyped() {
            let prior_params = prior.param_list();
            let declared_params = declared.param_list();
            for i in 0..declared_params.len() {
                let ty = self.c_composite_type_planned(
                    prior_params[i].unqualified_type(),
                    declared_params[i].unqualified_type(),
                    planned,
                )?;
                if combined.is_empty() {
                    if ptr::eq(ty, declared_params[i].unqualified_type()) {
                        continue;
                    }
                    combined.try_assign(&declared_params[..i])?;
                }
                combined.push(ty)?;
            }
        }
        if ptr::eq(result, shape.element_type().must()) && combined.is_empty() {
            return Ok(shape);
        }
        let parameters = if combined.is_empty() {
            shape.param_list()
        } else {
            combined.as_slice()
        };
        let ty = self.rules().types_.function(
            result,
            parameters,
            shape.variadic,
            shape.function_cv,
            shape.r#ref,
        )?;
        if shape.c_unprototyped() {
            Ok(self.rules().types_.c_unprototyped(ty)?)
        } else {
            Ok(ty)
        }
    }

    #[inline(never)]
    pub fn implicit(
        self,
        from: &Operand<'a>,
        target: &'a Type,
        direct: bool,
        out: &mut ConversionDraft<'a>,
    ) -> Result<bool, E> {
        let target = target.canonical_type();
        *out = ConversionDraft::zeroed();
        out.target = Some(target);
        if target.kind == TypeKind::LValueReference || target.kind == TypeKind::RValueReference {
            return self.reference(from, target, out);
        }
        self.standard(from, target, direct, out)
    }

    #[inline(never)]
    pub(super) fn c_overload(
        self,
        from: &Operand<'a>,
        target: &'a Type,
        out: &mut ConversionDraft<'a>,
    ) -> Result<bool, E> {
        let valid = self.implicit(from, target, false, out)?;
        let Some(from_type) = from.r#type else {
            return Ok(valid);
        };
        let mut source = from_type.unqualified_type();
        if source.kind == TypeKind::Array && !self.array_decays(from.category) {
            return Ok(valid);
        }
        let mut target = target.unqualified_type();
        if target.kind == TypeKind::Pointer {
            let pointee = match source.kind {
                TypeKind::Function => Some(source),
                TypeKind::Pointer | TypeKind::Array => source.element_type(),
                _ => None,
            };
            let Some(pointee) = pointee else {
                return Ok(valid);
            };
            if valid && out.rank == ConversionRank::Exact {
                return Ok(valid);
            }
            let Some(to) = target.pointee() else {
                return Ok(valid);
            };
            if pointee.kind == TypeKind::Array || to.kind == TypeKind::Array {
                let compatible =
                    valid && out.c_array_extension != CArrayPointerExtension::DiscardedQualifiers;
                if compatible && IsVoid(to) {
                    return Ok(true);
                }
                out.second = ValueConversion::CPointer;
                out.result = Some(target);
                out.rank = if compatible {
                    ConversionRank::CCompatible
                } else {
                    ConversionRank::CIncompatiblePointer
                };
                return Ok(true);
            }
            if valid && IsVoid(to) && !IsVoid(pointee) && pointee.cv & !to.cv == 0 {
                return Ok(true);
            }
            let qualified = pointee.cv & !to.cv == 0 && (pointee.cv ^ to.cv) & kAtomic == 0;
            let compatible = qualified
                && (self.c_type_compatible(
                    pointee.unqualified_type(),
                    to.unqualified_type(),
                    false,
                )? || (IsVoid(pointee) && to.kind != TypeKind::Function));
            out.second = ValueConversion::CPointer;
            out.result = Some(target);
            out.rank = if compatible {
                ConversionRank::CCompatible
            } else {
                ConversionRank::CIncompatiblePointer
            };
            return Ok(true);
        }
        if !valid {
            return Ok(false);
        }
        if target.kind == TypeKind::Complex
            && source.kind == TypeKind::Complex
            && let (Some(se), Some(te)) = (source.element_type(), target.element_type())
        {
            source = se.unqualified_type();
            target = te.unqualified_type();
        } else if source.kind == TypeKind::Complex && out.second == ValueConversion::Complex {
            out.rank = ConversionRank::ComplexReal;
        }
        if (IsFundamental(source, FundamentalType::Float)
            || IsFundamental(source, FundamentalType::Double))
            && (IsFundamental(target, FundamentalType::LongDouble)
                || IsFundamental(target, FundamentalType::Float128))
        {
            out.rank = ConversionRank::Promotion;
        }
        Ok(true)
    }

    fn standard(
        self,
        from: &Operand<'a>,
        target: &'a Type,
        direct: bool,
        out: &mut ConversionDraft<'a>,
    ) -> Result<bool, E> {
        let Some(source_type) = from.r#type else {
            return Ok(false);
        };
        let rules = self.rules();
        out.form = ConversionForm::Standard;
        out.rank = ConversionRank::Exact;
        let goal = target.unqualified_type();
        let mut source = source_type.canonical_type();
        if source.unqualified_type().kind == TypeKind::Class || goal.kind == TypeKind::Class {
            if ptr::eq(source.unqualified_type(), goal)
                || (rules.c23_names_.get().is_some()
                    && goal.kind == TypeKind::Class
                    && self.c_type_compatible(source.unqualified_type(), goal, false)?)
            {
                out.result = Some(goal);
                return Ok(true);
            }
            if goal.kind == TypeKind::Class
                && let Some(derived) = ClassEntityOf(source)
                && crate::compat::cpp_try!(self.is_base_of(goal.class_entity(), Some(derived)))
            {
                out.second = ValueConversion::DerivedToBase;
                out.rank = ConversionRank::Conversion;
                out.result = Some(goal);
                return Ok(true);
            }
            return Ok(false);
        }
        if source.kind == TypeKind::Array {
            if !self.array_decays(from.category) {
                out.result = Some(goal);
                return Ok(ptr::eq(source.unqualified_type(), goal));
            }
            let Some(element) = source.element_type() else {
                return Ok(false);
            };
            out.first = LvalueTransform::ArrayToPointer;
            source = crate::compat::cpp_try!(rules.types_.pointer(element));
        } else if source.kind == TypeKind::Function {
            out.first = LvalueTransform::FunctionToPointer;
            source = crate::compat::cpp_try!(rules.types_.pointer(source));
        } else {
            if from.category != ValueCategory::PRValue {
                out.first = LvalueTransform::LvalueToRvalue;
            }
            source = source.unqualified_type();
        }
        if IsVoid(source) || IsVoid(goal) {
            return Ok(false);
        }
        if ptr::eq(source, goal) {
            out.result = Some(goal);
            return Ok(true);
        }
        if source.kind == TypeKind::Vector
            && goal.kind == TypeKind::Vector
            && source.owner.is_null()
            && goal.owner.is_null()
            && source.bound == goal.bound
            && source.element.get() == goal.element.get()
        {
            out.result = Some(goal);
            return Ok(true);
        }
        self.value_conversion(source, from.flags, goal, direct, out)
    }

    fn value_conversion(
        self,
        source: &'a Type,
        flags: u16,
        goal: &'a Type,
        direct: bool,
        out: &mut ConversionDraft<'a>,
    ) -> Result<bool, E> {
        let rules = self.rules();
        if IsPointerLike(source)
            && source.kind == goal.kind
            && (source.kind != TypeKind::MemberPointer || source.owner.get() == goal.owner.get())
            && let (Some(se), Some(ge)) = (source.element_type(), goal.element_type())
            && crate::compat::cpp_try!(self.function_conversion(se, ge))
        {
            out.second = ValueConversion::FunctionPointer;
            out.result = Some(goal);
            return Ok(true);
        }
        if IsPointerLike(source)
            && IsPointerLike(goal)
            && !rules.c_source_.get()
            && ConversionRules::<E>::qualification_convertible(source, goal)
        {
            out.qualification = true;
            out.result = Some(goal);
            return Ok(true);
        }
        if IsIntegralPromotion(rules.types_, source, goal) {
            out.second = if let Some(entity) = source.enum_entity()
                && entity.fixed.get()
                && ptr::eq(entity.underlying.ptr(), goal)
            {
                ValueConversion::FixedEnumPromotion
            } else {
                ValueConversion::IntegralPromotion
            };
            out.rank = ConversionRank::Promotion;
            out.result = Some(goal);
            return Ok(true);
        }
        if (IsFundamental(source, FundamentalType::Float)
            && IsFundamental(goal, FundamentalType::Double))
            || (IsFundamental(source, FundamentalType::StorageHalf)
                && IsFundamental(goal, FundamentalType::Float))
        {
            out.second = ValueConversion::FloatingPromotion;
            out.rank = ConversionRank::Promotion;
            out.result = Some(goal);
            return Ok(true);
        }
        out.rank = ConversionRank::Conversion;
        out.result = Some(goal);
        let c_enum = rules.c_source_.get() && goal.kind == TypeKind::Enum;
        if IsBool(goal) || (c_enum && IsBooleanEnumeration(goal)) {
            if IsArithmetic(source) || IsIntegralOrUnscopedEnum(source) || IsComplex(source) {
                out.second = ValueConversion::Boolean;
                return Ok(true);
            }
            if IsPointerLike(source) || (IsNullptrT(source) && (direct || rules.c_source_.get())) {
                out.second = ValueConversion::PointerBoolean;
                return Ok(true);
            }
            return Ok(false);
        }
        if IsComplex(goal)
            && (IsArithmetic(source) || IsIntegralOrUnscopedEnum(source) || IsComplex(source))
        {
            out.second = ValueConversion::Complex;
            let from = if IsComplex(source) {
                source.element_type().map(Type::unqualified_type)
            } else {
                None
            };
            if let Some(to) = goal
                .unqualified_type()
                .element_type()
                .map(Type::unqualified_type)
            {
                if let Some(from) = from {
                    if (IsFundamental(from, FundamentalType::Float)
                        && IsFundamental(to, FundamentalType::Double))
                        || (!IsBool(from) && IsIntegralPromotion(rules.types_, from, to))
                    {
                        out.rank = ConversionRank::Promotion;
                    }
                } else {
                    out.rank = ConversionRank::ComplexReal;
                }
            }
            return Ok(true);
        }
        // C99 6.3.1.7: convert the real component to the destination type.
        if rules.c_source_.get() && IsComplex(source) && (IsArithmetic(goal) || c_enum) {
            out.second = ValueConversion::Complex;
            return Ok(true);
        }
        let integral_goal = c_enum || IsIntegralType(goal);
        if integral_goal && IsIntegralOrUnscopedEnum(source) {
            out.second = ValueConversion::IntegralConversion;
            return Ok(true);
        }
        if IsFloating(goal) && IsFloating(source) {
            let from = source.unqualified_type().fundamental;
            let to = goal.unqualified_type().fundamental;
            if !rules.arithmetic_.get()
                && ((from == FundamentalType::BFloat16 && to == FundamentalType::Float16)
                    || (from == FundamentalType::Float16 && to == FundamentalType::BFloat16))
            {
                return Ok(false);
            }
            out.second = ValueConversion::FloatingConversion;
            return Ok(true);
        }
        if (IsFloating(goal) && IsIntegralOrUnscopedEnum(source))
            || (integral_goal && IsFloating(source))
        {
            out.second = ValueConversion::FloatingIntegral;
            return Ok(true);
        }
        let null_constant = (flags & kNullLiteral as u16) != 0 || IsNullptrT(source);
        if null_constant
            && (IsPointerLike(goal) || (IsNullptrT(goal) && (flags & kNullLiteral as u16) != 0))
        {
            out.second = ValueConversion::NullPointer;
            return Ok(true);
        }
        if source.kind == TypeKind::MemberPointer && goal.kind == TypeKind::MemberPointer {
            let (Some(source_owner), Some(goal_owner), Some(source_element)) = (
                source.owner_type(),
                goal.owner_type(),
                source.element_type(),
            ) else {
                return Ok(false);
            };
            let base = ClassEntityOf(source_owner);
            let derived = ClassEntityOf(goal_owner);
            if base.is_none()
                || derived.is_none()
                || !crate::compat::cpp_try!(self.is_base_of(base, derived))
            {
                return Ok(false);
            }
            let adjusted =
                crate::compat::cpp_try!(rules.types_.member_pointer(goal_owner, source_element));
            out.second = ValueConversion::MemberToDerived;
            out.qualification = !ptr::eq(adjusted, goal);
            return Ok(ptr::eq(adjusted, goal)
                || ConversionRules::<E>::qualification_convertible(adjusted, goal));
        }
        if source.kind != TypeKind::Pointer || goal.kind != TypeKind::Pointer {
            return Ok(false);
        }
        let (Some(pointee), Some(goal_element)) = (source.element_type(), goal.element_type())
        else {
            return Ok(false);
        };
        if rules.c_source_.get() {
            if pointee.kind == TypeKind::Array || goal_element.kind == TypeKind::Array {
                out.second = ValueConversion::CPointer;
                return self.c_array_pointer_conversion(pointee, goal_element, out);
            }
            let qualified =
                pointee.cv & !goal_element.cv == 0 && (pointee.cv ^ goal_element.cv) & kAtomic == 0;
            if qualified && ptr::eq(pointee.unqualified_type(), goal_element.unqualified_type()) {
                out.rank = ConversionRank::Exact;
                out.qualification = true;
                return Ok(true);
            }
            let relaxed =
                rules.c_extensions_.get() && (pointee.cv | goal_element.cv) & kAtomic == 0;
            if ConversionRules::<E>::c_pointer_extension(pointee, goal_element)
                || ((qualified || relaxed)
                    && crate::compat::cpp_try!(self.c_type_compatible(
                        pointee.unqualified_type(),
                        goal_element.unqualified_type(),
                        false,
                    )))
                || (relaxed
                    && ((IsVoid(pointee) && goal_element.kind != TypeKind::Function)
                        || (IsVoid(goal_element) && pointee.kind != TypeKind::Function)))
            {
                out.second = ValueConversion::CPointer;
                out.result = Some(goal);
                return Ok(true);
            }
        }
        if rules.c_source_.get()
            && IsVoid(pointee)
            && goal_element.kind != TypeKind::Function
            && CvOf(pointee) & !CvOf(goal_element) == 0
        {
            out.second = ValueConversion::PointerToVoid;
            return Ok(true);
        }
        if IsVoid(goal_element) && pointee.kind != TypeKind::Function && !IsVoid(pointee) {
            let Some(void) = rules.types_.fundamental_ref(FundamentalType::Void) else {
                return Ok(false);
            };
            let qualified = crate::compat::cpp_try!(rules.types_.qualified(void, CvOf(pointee)));
            let adjusted = crate::compat::cpp_try!(rules.types_.pointer(qualified));
            out.second = ValueConversion::PointerToVoid;
            out.qualification = !ptr::eq(adjusted, goal);
            return Ok(ptr::eq(adjusted, goal)
                || ConversionRules::<E>::qualification_convertible(adjusted, goal));
        }
        let derived = ClassEntityOf(pointee);
        let base = ClassEntityOf(goal_element);
        if let (Some(derived), Some(base)) = (derived, base)
            && crate::compat::cpp_try!(self.is_base_of(Some(base), Some(derived)))
        {
            let Some(base_type) = base.base.r#type.get() else {
                return Ok(false);
            };
            let qualified = crate::compat::cpp_try!(rules.types_.qualified(base_type, pointee.cv));
            let adjusted = crate::compat::cpp_try!(rules.types_.pointer(qualified));
            out.second = ValueConversion::DerivedToBase;
            out.qualification = !ptr::eq(adjusted, goal);
            return Ok(ptr::eq(adjusted, goal)
                || ConversionRules::<E>::qualification_convertible(adjusted, goal));
        }
        Ok(false)
    }

    fn reference(
        self,
        from: &Operand<'a>,
        target: &'a Type,
        out: &mut ConversionDraft<'a>,
    ) -> Result<bool, E> {
        let (Some(source_type), Some(referenced)) = (from.r#type, target.element_type()) else {
            return Ok(false);
        };
        let rules = self.rules();
        let category = from.category;
        let flags = from.flags;
        out.form = ConversionForm::Reference;
        out.rank = ConversionRank::Exact;
        let rvalue_reference = target.kind == TypeKind::RValueReference;
        out.rvalue_reference = rvalue_reference;
        let source = source_type.canonical_type();
        let related = crate::compat::cpp_try!(self.reference_related(referenced, source));
        let mut compatible = related && (CvOf(source) & !CvOf(referenced)) == 0;
        if compatible
            && IsPointerLike(source)
            && IsPointerLike(referenced)
            && !ptr::eq(
                crate::compat::cpp_try!(self.without_cv(source)),
                crate::compat::cpp_try!(self.without_cv(referenced)),
            )
        {
            let b = crate::compat::cpp_try!(rules.types_.pointer(referenced.canonical_type()));
            let a = crate::compat::cpp_try!(rules.types_.pointer(source));
            compatible = ConversionRules::<E>::qualification_convertible(a, b);
            out.qualification = compatible;
        }
        let function_lvalue =
            source.kind == TypeKind::Function && category == ValueCategory::LValue;
        out.function_lvalue = function_lvalue;
        let function_adjustment =
            crate::compat::cpp_try!(self.function_conversion(source, referenced));
        let derived = related
            && source.unqualified_type().kind == TypeKind::Class
            && !ptr::eq(
                crate::compat::cpp_try!(self.without_cv(source)),
                crate::compat::cpp_try!(self.without_cv(referenced)),
            )
            && !function_adjustment;
        if function_adjustment {
            out.second = ValueConversion::FunctionPointer;
        }
        let const_lvalue = !rvalue_reference && CvOf(referenced) == kConst;
        if !related
            && !rvalue_reference
            && category == ValueCategory::LValue
            && IsPointerLike(source.unqualified_type())
            && IsPointerLike(referenced.unqualified_type())
            && {
                // The pinned C++ host evaluates these two call arguments right
                // to left. Both demands can intern types or fail; preserve
                // their order before invoking the predicate.
                let b = crate::compat::cpp_try!(rules.types_.pointer(referenced.canonical_type()));
                let a = crate::compat::cpp_try!(rules.types_.pointer(source));
                ConversionRules::<E>::qualification_convertible(a, b)
            }
        {
            out.result = Some(referenced);
            out.qualification = true;
            return Ok(true);
        }
        if !rvalue_reference
            && category == ValueCategory::LValue
            && compatible
            && ((flags & kBitField as u16) == 0 || !const_lvalue)
        {
            out.result = Some(referenced);
            if derived {
                out.second = ValueConversion::DerivedToBase;
                out.rank = ConversionRank::Conversion;
            }
            return Ok(true);
        }
        if !rvalue_reference && !const_lvalue {
            return Ok(false);
        }
        let direct_kind = category == ValueCategory::XValue
            || (category == ValueCategory::PRValue
                && (source.unqualified_type().kind == TypeKind::Class
                    || source.kind == TypeKind::Array))
            || function_lvalue;
        if direct_kind && compatible && (flags & kBitField as u16) == 0 {
            out.result = Some(referenced);
            if derived {
                out.second = ValueConversion::DerivedToBase;
                out.rank = ConversionRank::Conversion;
            }
            return Ok(true);
        }
        if related {
            if (CvOf(source) & !CvOf(referenced)) != 0 {
                return Ok(false);
            }
            if rvalue_reference && category == ValueCategory::LValue {
                return Ok(false);
            }
        }
        if referenced.kind == TypeKind::Function {
            return Ok(false);
        }
        let mut temporary = ConversionDraft::zeroed();
        temporary.target = Some(referenced.unqualified_type());
        if !crate::compat::cpp_try!(self.standard(
            from,
            referenced.unqualified_type(),
            false,
            &mut temporary,
        )) {
            return Ok(false);
        }
        out.first = temporary.first;
        out.second = temporary.second;
        out.qualification = temporary.qualification;
        out.rank = temporary.rank;
        out.temporary = true;
        out.result = Some(referenced);
        Ok(true)
    }

    #[inline(never)]
    pub fn compare(self, a: &ConversionDraft<'a>, b: &ConversionDraft<'a>) -> Result<i32, E> {
        let a_ellipsis = a.form == ConversionForm::Ellipsis;
        let b_ellipsis = b.form == ConversionForm::Ellipsis;
        if a_ellipsis || b_ellipsis {
            return Ok(if a_ellipsis == b_ellipsis {
                0
            } else if a_ellipsis {
                -1
            } else {
                1
            });
        }
        let a_user = a.rank == ConversionRank::UserDefined;
        let b_user = b.rank == ConversionRank::UserDefined;
        if a_user != b_user {
            return Ok(if a_user { -1 } else { 1 });
        }
        if a.ambiguous || b.ambiguous {
            return Ok(0);
        }
        if a.initializer_list != b.initializer_list {
            return Ok(if a.initializer_list { 1 } else { -1 });
        }
        if a.array_list
            && b.array_list
            && let (Some(ra), Some(rb)) = (a.result, b.result)
            && ra.element.get() == rb.element.get()
            && ra.bound != rb.bound
        {
            return Ok(if ra.bound < rb.bound { 1 } else { -1 });
        }
        if a_user && a.constructor != b.constructor {
            return Ok(0);
        }
        if a_user && let (Some(a_after), Some(b_after)) = (a.after, b.after) {
            return self.compare(&a_after.to_draft(), &b_after.to_draft());
        }
        let a_identity = a.second == ValueConversion::None && !a.qualification;
        let b_identity = b.second == ValueConversion::None && !b.qualification;
        if a_identity != b_identity {
            return Ok(if a_identity { 1 } else { -1 });
        }
        if a.second == b.second && a.qualification != b.qualification {
            return Ok(if a.qualification { -1 } else { 1 });
        }
        if a.rank != b.rank {
            return Ok(if a.rank < b.rank { 1 } else { -1 });
        }
        if a.second == ValueConversion::FixedEnumPromotion
            && b.second == ValueConversion::IntegralPromotion
        {
            return Ok(1);
        }
        if b.second == ValueConversion::FixedEnumPromotion
            && a.second == ValueConversion::IntegralPromotion
        {
            return Ok(-1);
        }
        let a_bool = a.second == ValueConversion::PointerBoolean;
        let b_bool = b.second == ValueConversion::PointerBoolean;
        if a_bool != b_bool {
            return Ok(if a_bool { -1 } else { 1 });
        }
        if a.second == ValueConversion::DerivedToBase && b.second == ValueConversion::PointerToVoid
        {
            return Ok(1);
        }
        if b.second == ValueConversion::DerivedToBase && a.second == ValueConversion::PointerToVoid
        {
            return Ok(-1);
        }
        if a.second == ValueConversion::DerivedToBase
            && b.second == ValueConversion::DerivedToBase
            && let (Some(ta), Some(tb)) = (DerivationTarget(a), DerivationTarget(b))
            && let (Some(ca), Some(cb)) = (ClassEntityOf(ta), ClassEntityOf(tb))
            && !ptr::eq(ca, cb)
        {
            if crate::compat::cpp_try!(self.is_base_of(Some(cb), Some(ca))) {
                return Ok(1);
            }
            if crate::compat::cpp_try!(self.is_base_of(Some(ca), Some(cb))) {
                return Ok(-1);
            }
        }
        if a.second == ValueConversion::MemberToDerived
            && b.second == ValueConversion::MemberToDerived
            && let (Some(oa), Some(ob)) = (
                a.result.and_then(|r| r.unqualified_type().owner_type()),
                b.result.and_then(|r| r.unqualified_type().owner_type()),
            )
            && let (Some(ca), Some(cb)) = (ClassEntityOf(oa), ClassEntityOf(ob))
            && !ptr::eq(ca, cb)
        {
            if crate::compat::cpp_try!(self.is_base_of(Some(ca), Some(cb))) {
                return Ok(1);
            }
            if crate::compat::cpp_try!(self.is_base_of(Some(cb), Some(ca))) {
                return Ok(-1);
            }
        }
        if a.second == b.second
            && a.qualification
            && b.qualification
            && a.form == ConversionForm::Standard
            && b.form == ConversionForm::Standard
            && let (Some(ra), Some(rb)) = (a.result, b.result)
            && !ptr::eq(ra, rb)
            && IsPointerLike(ra)
            && IsPointerLike(rb)
        {
            if ConversionRules::<E>::qualification_convertible(ra, rb) {
                return Ok(1);
            }
            if ConversionRules::<E>::qualification_convertible(rb, ra) {
                return Ok(-1);
            }
        }
        if a.form == ConversionForm::Reference && b.form == ConversionForm::Reference {
            let a_rvalue = a.rvalue_reference && !a.function_lvalue;
            let b_rvalue = b.rvalue_reference && !b.function_lvalue;
            if a_rvalue != b_rvalue
                && !a.function_lvalue
                && !b.function_lvalue
                && !a.implicit_object
                && !b.implicit_object
                && (if a_rvalue {
                    !b.rvalue_reference
                } else {
                    !a.rvalue_reference
                })
            {
                return Ok(if a_rvalue { 1 } else { -1 });
            }
            if a.function_lvalue && b.function_lvalue && a.rvalue_reference != b.rvalue_reference {
                return Ok(if a.rvalue_reference { -1 } else { 1 });
            }
            if let (Some(ra), Some(rb)) = (
                a.target.and_then(Type::element_type),
                b.target.and_then(Type::element_type),
            ) {
                let cva = CvOf(ra);
                let cvb = CvOf(rb);
                if cva != cvb
                    && ptr::eq(
                        crate::compat::cpp_try!(self.without_cv(ra.canonical_type())),
                        crate::compat::cpp_try!(self.without_cv(rb.canonical_type())),
                    )
                {
                    if (cva & !cvb) == 0 {
                        return Ok(1);
                    }
                    if (cvb & !cva) == 0 {
                        return Ok(-1);
                    }
                }
            }
        }
        Ok(0)
    }
}

fn CArrayPointerQualifiers(pointee: &Type, c23: bool) -> u8 {
    if c23 && pointee.kind == TypeKind::Array {
        CvOf(pointee) & !kAtomic
    } else {
        pointee.cv
    }
}
