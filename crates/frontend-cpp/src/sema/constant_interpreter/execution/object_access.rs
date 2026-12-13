use super::*;
impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(in super::super) fn leaves(
        &mut self,
        mut r#type: &'a Type,
        depth: u32,
    ) -> std::result::Result<u64, AnalyzerFailure> {
        let mut count = 1u64;
        if IsComplex(r#type) {
            return Ok(3);
        }
        if LaneVector(Some(r#type)) {
            return Ok(1u64.wrapping_add(r#type.unqualified_type().bound));
        }
        while r#type.kind == TypeKind::Array {
            count = count.wrapping_mul(if r#type.has_array_bound() {
                r#type.bound
            } else {
                1
            });
            if count > Self::kValueBudget {
                return Ok(Self::kValueBudget + 1);
            }
            r#type = r#type.element_type().must();
        }
        let cls = if r#type.is_reference() {
            None
        } else {
            r#type.unqualified_type().class_entity()
        };
        let Some(cls) = cls else {
            return Ok(count);
        };
        if depth > 64 {
            return Ok(count);
        }
        cpp_try!(self.analyzer_.require_complete(Some(cls)));
        let mut each = 1u64;
        let mut next_base = cls.bases.get();
        while let Some(base) = next_base
            && each <= Self::kValueBudget
        {
            each = each.wrapping_add(cpp_try!(
                self.leaves(base.entity().r#type.get().must(), depth.wrapping_add(1),)
            ));
            next_base = base.next.get();
        }
        let mut next_member = cls.members.get();
        while let Some(member) = next_member
            && each <= Self::kValueBudget
        {
            each = each.wrapping_add(cpp_try!(self.leaves(
                member.variable.get().must().r#type.get().must(),
                depth.wrapping_add(1),
            )));
            next_member = member.next.get();
        }
        Ok(
            if each > Self::kValueBudget || count.wrapping_mul(each) > Self::kValueBudget {
                Self::kValueBudget + 1
            } else {
                count.wrapping_mul(each)
            },
        )
    }
    pub(in super::super) fn member_extent(
        &mut self,
        member: &'a DataMember,
    ) -> std::result::Result<i64, AnalyzerFailure> {
        let ty = member.variable.get().must().r#type.get().must();
        let size = if member.overlapping.get() {
            ty.unqualified_type()
                .class_entity()
                .map(|cls| cls.nvsize.get())
        } else {
            None
        };
        let size = match size {
            Some(size) => size,
            None => cpp_try!(self.size_of(ty, 0)),
        };
        Ok(if size != 0 { size as i64 } else { 1 })
    }
    pub(in super::super) fn span_table(
        &mut self,
        cls: &'a ClassEntity,
    ) -> std::result::Result<SpanTable<'a>, AnalyzerFailure> {
        let stacks = self.stacks_;
        let index = stacks.span_index.find(ptr::from_ref(cls).cast());
        if index != PointerMap::kMissing {
            return Ok(stacks.span_tables.at(index as usize));
        }
        let mut spans = cpp_try!(
            self.analyzer_
                .arena_
                .alloc_zeroed_draft_slice::<MemberSpan>(cls.member_count.get() as usize)
        );
        let mut empties: Option<DraftSlice<'a, MemberSpan>> = None;
        let mut count = 0usize;
        let mut empty_count = 0usize;
        let mut empty_extent = 1i64;
        let mut next_member = cls.members.get();
        while let Some(record) = next_member {
            if NonBitFieldVariable(record).is_some() {
                let at = (record.offset.get() / 8) as i64;
                if !OverlappingEmpty(record) {
                    let size = cpp_try!(self.member_extent(record));
                    let slot = &mut spans.as_mut_slice()[count];
                    slot.set(|m| &m.start, at);
                    slot.set(|m| &m.size, size);
                    slot.set_link_ref(|m| &m.member, Some(record));
                    count += 1;
                } else {
                    if empties.is_none() {
                        empties = Some(cpp_try!(
                            self.analyzer_
                                .arena_
                                .alloc_zeroed_draft_slice::<MemberSpan>(
                                    cls.member_count.get() as usize
                                )
                        ));
                    }
                    let size = record
                        .variable
                        .get()
                        .must()
                        .r#type
                        .get()
                        .must()
                        .unqualified_type()
                        .class_entity()
                        .must()
                        .size
                        .get() as i64;
                    empty_extent = empty_extent.max(size);
                    let slot = &mut empties.as_mut().must().as_mut_slice()[empty_count];
                    slot.set(|m| &m.start, at);
                    slot.set(|m| &m.size, size);
                    slot.set_link_ref(|m| &m.member, Some(record));
                    empty_count += 1;
                }
            }
            next_member = record.next.get();
        }
        crate::compat::sort_move::sort_by_exchanges(
            &mut spans.as_mut_slice()[..count],
            &mut |a, b| a.start < b.start,
        );
        let published_spans = &spans.publish_slice()[..count];
        let published_empties: &'a [MemberSpan] = if let Some(mut empty_drafts) = empties {
            crate::compat::sort_move::sort_by_exchanges(
                &mut empty_drafts.as_mut_slice()[..empty_count],
                &mut |a, b| {
                    if a.start != b.start {
                        a.start < b.start
                    } else {
                        let a_ty = a
                            .member
                            .get()
                            .must()
                            .variable
                            .get()
                            .must()
                            .r#type
                            .get()
                            .must();
                        let b_ty = b
                            .member
                            .get()
                            .must()
                            .variable
                            .get()
                            .must()
                            .r#type
                            .get()
                            .must();
                        a_ty.unqualified.ptr().addr() < b_ty.unqualified.ptr().addr()
                    }
                },
            );
            &empty_drafts.publish_slice()[..empty_count]
        } else {
            &[]
        };
        let index = stacks.span_tables.len() as u32;
        cpp_try!(stacks.span_index.set(ptr::from_ref(cls).cast(), index));
        let table = SpanTable {
            spans: published_spans,
            empties: published_empties,
            empty_extent,
        };
        cpp_try!(stacks.span_tables.push(table));
        Ok(table)
    }
    pub(in super::super) fn member_at(
        &mut self,
        cls: &'a ClassEntity,
        offset: i64,
        start: &mut i64,
    ) -> std::result::Result<Option<&'a DataMember>, AnalyzerFailure> {
        if cls.member_count.get() <= 8 {
            let mut next_member = cls.members.get();
            while let Some(record) = next_member {
                if NonBitFieldVariable(record).is_some() && !OverlappingEmpty(record) {
                    *start = (record.offset.get() / 8) as i64;
                    if offset >= *start && offset < *start + cpp_try!(self.member_extent(record)) {
                        return Ok(Some(record));
                    }
                }
                next_member = record.next.get();
            }
            return Ok(None);
        }
        let table = cpp_try!(self.span_table(cls));
        if table.spans.is_empty() {
            return Ok(None);
        }
        let spans = table.spans;
        let mut first = 0usize;
        let mut count = spans.len();
        while count > 0 {
            let half = count / 2;
            let middle = first + half;
            if offset >= spans[middle].start {
                first = middle + 1;
                count -= half + 1;
            } else {
                count = half;
            }
        }
        if first == 0 {
            return Ok(None);
        }
        let span = &spans[first - 1];
        if offset >= span.start + span.size {
            return Ok(None);
        }
        *start = span.start;
        Ok(span.member.get())
    }
    pub(in super::super) fn empty_member_at(
        &mut self,
        cls: &'a ClassEntity,
        offset: i64,
        wanted: &'a Type,
        start: &mut i64,
        depth: u32,
    ) -> std::result::Result<Option<&'a DataMember>, AnalyzerFailure> {
        if cls.member_count.get() <= 8 {
            let mut next_member = cls.members.get();
            while let Some(record) = next_member {
                if let Some(variable) = NonBitFieldVariable(record)
                    && OverlappingEmpty(record)
                {
                    *start = (record.offset.get() / 8) as i64;
                    let r#type = variable.r#type.get().must();
                    if cpp_try!(self.holds(r#type, offset - *start, wanted, depth.wrapping_add(1),))
                    {
                        return Ok(Some(record));
                    }
                }
                next_member = record.next.get();
            }
            return Ok(None);
        }
        let table = cpp_try!(self.span_table(cls));
        let key = wanted.unqualified.ptr();
        let spans = table.empties;
        let mut first = 0usize;
        let mut count = spans.len();
        while count > 0 {
            let half = count / 2;
            let middle = first + half;
            let span = &spans[middle];
            let less = if span.start != offset {
                span.start < offset
            } else {
                span.member
                    .get()
                    .must()
                    .variable
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
                    .unqualified
                    .ptr()
                    .addr()
                    < key.addr()
            };
            if less {
                first = middle + 1;
                count -= half + 1;
            } else {
                count = half;
            }
        }
        if let Some(span) = spans.get(first)
            && span.start == offset
            && span
                .member
                .get()
                .must()
                .variable
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified
                .ptr()
                == key
        {
            *start = offset;
            return Ok(span.member.get());
        }
        first = 0;
        count = spans.len();
        let at = offset - table.empty_extent + 1;
        while count > 0 {
            let half = count / 2;
            let middle = first + half;
            if spans[middle].start < at {
                first = middle + 1;
                count -= half + 1;
            } else {
                count = half;
            }
        }
        for span in &spans[first..] {
            if span.start > offset {
                break;
            }
            let member = span.member.get().must();
            let r#type = member.variable.get().must().r#type.get().must();
            if cpp_try!(self.holds(r#type, offset - span.start, wanted, depth.wrapping_add(1),)) {
                *start = span.start;
                return Ok(Some(member));
            }
        }
        Ok(None)
    }
    #[inline(never)]
    pub(in super::super) fn holds(
        &mut self,
        r#type: &'a Type,
        offset: i64,
        wanted: &'a Type,
        depth: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        if offset == 0 && SameObjectType(r#type, wanted) {
            return Ok(true);
        }
        if self.subobjects_too_deep(depth) || offset < 0 {
            return Ok(false);
        }
        if r#type.kind == TypeKind::Array {
            let elem = r#type.element_type().must();
            let size = cpp_try!(self.size_of(elem, 0));
            if size == 0 || offset as u64 / size >= r#type.bound {
                return Ok(false);
            }
            return self.holds(elem, offset % size as i64, wanted, depth.wrapping_add(1));
        }
        let Some(cls) = r#type.unqualified_type().class_entity() else {
            return Ok(false);
        };
        let mut next_base = cls.bases.get();
        while let Some(record) = next_base {
            let base_class = record.class();
            let start = record.offset.get() as i64;
            let size = if base_class.size.get() != 0 {
                base_class.size.get() as i64
            } else {
                1
            };
            if offset >= start && offset < start + size {
                let ty = base_class.base.r#type.get().must();
                if cpp_try!(self.holds(ty, offset - start, wanted, depth.wrapping_add(1))) {
                    return Ok(true);
                }
            }
            next_base = record.next.get();
        }
        if cls.key.get() != TokenKind::KW_UNION {
            let mut start = 0;
            if let Some(record) = cpp_try!(self.member_at(cls, offset, &mut start)) {
                let ty = record.variable.get().must().r#type.get().must();
                if if ty.is_reference() {
                    offset == start && SameObjectType(ty, wanted)
                } else {
                    cpp_try!(self.holds(ty, offset - start, wanted, depth.wrapping_add(1)))
                } {
                    return Ok(true);
                }
            }
            return Ok(
                cpp_try!(self.empty_member_at(cls, offset, wanted, &mut start, depth)).is_some(),
            );
        }
        let mut next_member = cls.members.get();
        while let Some(record) = next_member {
            if let Some(variable) = NonBitFieldVariable(record) {
                let ty = variable.r#type.get().must();
                if !ty.is_reference() {
                    let start = (record.offset.get() / 8) as i64;
                    let size = cpp_try!(self.size_of(ty, 0)) as i64;
                    if offset >= start
                        && offset < start + (if size != 0 { size } else { 1 })
                        && cpp_try!(self.holds(ty, offset - start, wanted, depth.wrapping_add(1)))
                    {
                        return Ok(true);
                    }
                }
            }
            next_member = record.next.get();
        }
        Ok(false)
    }
    #[inline(never)]
    pub(in super::super) fn descend_view(
        &mut self,
        value: StorageView<'a>,
        ty: &'a Type,
        offset: i64,
        wanted: &'a Type,
        write: bool,
        depth: u32,
    ) -> Result<StorageView<'a>, AnalyzerFailure> {
        if matches!(value, StorageView::Missing) {
            return Ok(StorageView::Missing);
        }
        if let StorageView::Slot(addr) = value
            && write
        {
            if self.pool_get(addr).kind == ValueKind::Indeterminate {
                let kind = ty.unqualified_type().kind;
                if kind == TypeKind::Class
                    || kind == TypeKind::Complex
                    || (kind == TypeKind::Vector && LaneVector(Some(ty)))
                {
                    let skel = cpp_try!(self.prefix_skeleton(ty, depth));
                    self.pool_set(addr, skel);
                }
            }
            cpp_try!(self.writable_elements(addr));
        }
        let is_zero = matches!(value, StorageView::Zero(_));
        if offset == 0 && SameObjectType(ty, wanted) {
            return Ok(if is_zero {
                StorageView::Zero(ty)
            } else {
                value
            });
        }
        if self.subobjects_too_deep(depth) {
            return Ok(StorageView::Missing);
        }
        let draft = if is_zero {
            None
        } else {
            Some(self.storage_view_draft(value))
        };
        let is_array = if let Some(ref d) = draft {
            d.kind == ValueKind::Array
        } else {
            ty.kind == TypeKind::Array || IsComplex(ty) || LaneVector(Some(ty))
        };
        if is_array {
            return self.descend_array_view(
                (value, draft.as_ref()),
                ty,
                offset,
                wanted,
                write,
                depth,
            );
        }
        if let Some(ref d) = draft
            && d.kind != ValueKind::Class
        {
            if d.kind != ValueKind::CArrayInitializer {
                return Ok(StorageView::Missing);
            }
            if !write {
                return self.descend_c_array(d, offset, wanted, depth);
            }
            let StorageView::Slot(addr) = value else {
                return Ok(StorageView::Missing);
            };
            if !self.expand_c_array(addr, 0)? {
                return Ok(StorageView::Missing);
            }
            return self.descend_view(StorageView::Slot(addr), ty, offset, wanted, true, depth);
        }
        let Some(cls) = ty.unqualified_type().class_entity() else {
            return Ok(StorageView::Missing);
        };
        let mut index = 0u32;
        let mut next_base = cls.bases.get();
        while let Some(base) = next_base {
            let start = base.offset.get() as i64;
            let base_class = base.class();
            let size = if base_class.size.get() != 0 {
                base_class.size.get() as i64
            } else {
                1
            };
            if offset >= start && offset < start.wrapping_add(size) {
                let base_ty = base_class.base.r#type.get().must();
                let slot = match draft {
                    None => StorageView::Zero(base_ty),
                    Some(ref d) => self.element_view(d, index as usize),
                };
                let found = cpp_try!(self.descend_view(
                    slot,
                    base_ty,
                    offset.wrapping_sub(start),
                    wanted,
                    write,
                    depth.wrapping_add(1),
                ));
                if found.found() {
                    return Ok(found);
                }
            }
            next_base = base.next.get();
            index = index.wrapping_add(1);
        }
        let is_union = cls.key.get() == TokenKind::KW_UNION;
        if !is_union {
            let mut start = 0;
            let mut found = StorageView::Missing;
            if let Some(member) = cpp_try!(self.member_at(cls, offset, &mut start)) {
                found = cpp_try!(self.descend_member_view(
                    member,
                    (draft.as_ref(), index),
                    (offset, start),
                    wanted,
                    write,
                    depth
                ));
            }
            if !found.found()
                && let Some(member) =
                    cpp_try!(self.empty_member_at(cls, offset, wanted, &mut start, depth))
            {
                found = cpp_try!(self.descend_member_view(
                    member,
                    (draft.as_ref(), index),
                    (offset, start),
                    wanted,
                    write,
                    depth
                ));
            }
            return Ok(found);
        }
        let first = if is_zero {
            Self::first_zero_member_record(cls)
        } else {
            None
        };
        for pass in 0..(if write { 2 } else { 1 }) {
            let mut next_member = cls.members.get();
            while let Some(field) = next_member {
                'current: {
                    let variable = field.variable.get().must();
                    if field.bit_field.get() || variable.kind() != EntityKind::Variable {
                        break 'current;
                    }
                    let active = if let Some(ref d) = draft {
                        d.extra()
                    } else if let Some(first) = first {
                        first.ordinal.get().wrapping_add(1)
                    } else {
                        0
                    };
                    let ordinal = field.ordinal.get();
                    let inactive = active != ordinal.wrapping_add(1);
                    if inactive != (pass == 1) {
                        break 'current;
                    }
                    let member_type = variable.r#type.get().must();
                    let start = (field.offset.get() / 8) as i64;
                    let size = cpp_try!(self.size_of(member_type, 0)) as i64;
                    if offset < start
                        || offset >= start.wrapping_add(if size != 0 { size } else { 1 })
                    {
                        break 'current;
                    }
                    let slot = match draft {
                        None => StorageView::Zero(member_type),
                        Some(ref d) => self.element_view(d, index.wrapping_add(ordinal) as usize),
                    };
                    if inactive {
                        if !cpp_try!(self.holds(
                            member_type,
                            offset.wrapping_sub(start),
                            wanted,
                            depth.wrapping_add(1),
                        )) {
                            break 'current;
                        }
                        if let StorageView::Slot(slot_addr) = slot {
                            self.set_indeterminate(slot_addr);
                        }
                        if let StorageView::Slot(union_addr) = value {
                            self.pool_with_mut(union_addr, |v| {
                                v.set_extra(ordinal.wrapping_add(1));
                            });
                        }
                    }
                    let found = cpp_try!(self.descend_view(
                        slot,
                        member_type,
                        offset.wrapping_sub(start),
                        wanted,
                        write,
                        depth.wrapping_add(1),
                    ));
                    if found.found() {
                        return Ok(found);
                    }
                }
                next_member = field.next.get();
            }
        }
        Ok(StorageView::Missing)
    }

    fn descend_array_view(
        &mut self,
        (value, draft): (StorageView<'a>, Option<&ConstValueDraft<'a>>),
        ty: &'a Type,
        offset: i64,
        wanted: &'a Type,
        write: bool,
        depth: u32,
    ) -> Result<StorageView<'a>, AnalyzerFailure> {
        let elem_ty = ty.element_type().must();
        let size = cpp_try!(self.size_of(elem_ty, 0));
        if size == 0 || offset < 0 {
            return Ok(StorageView::Missing);
        }
        let index = offset as u64 / size;
        let count = if IsComplex(ty) { 2 } else { ty.bound };
        let element = if let Some(d) = draft {
            if index < u64::from(d.count()) {
                self.element_view(d, index as usize)
            } else {
                if index >= count || d.flags & kArrayPrefix == 0 {
                    return Ok(StorageView::Missing);
                }
                if write {
                    let StorageView::Slot(addr) = value else {
                        return Ok(StorageView::Missing);
                    };
                    if !self.expand_array(addr, ty, 0)? {
                        return Ok(StorageView::Missing);
                    }
                    let expanded = self.pool_get(addr);
                    self.element_view(&expanded, index as usize)
                } else if d.flags & kArrayTailZero == 0 {
                    return Ok(StorageView::Missing);
                } else {
                    StorageView::Zero(elem_ty)
                }
            }
        } else {
            if write || index >= count {
                return Ok(StorageView::Missing);
            }
            StorageView::Zero(elem_ty)
        };
        self.descend_view(
            element,
            elem_ty,
            offset.wrapping_sub(index.wrapping_mul(size) as i64),
            wanted,
            write,
            depth.wrapping_add(1),
        )
    }

    fn descend_member_view(
        &mut self,
        member: &'a DataMember,
        (draft, index): (Option<&ConstValueDraft<'a>>, u32),
        (offset, start): (i64, i64),
        wanted: &'a Type,
        write: bool,
        depth: u32,
    ) -> Result<StorageView<'a>, AnalyzerFailure> {
        let member_ty = member.variable.get().must().r#type.get().must();
        let slot = match draft {
            None => StorageView::Zero(member_ty),
            Some(d) => self.element_view(d, index.wrapping_add(member.ordinal.get()) as usize),
        };
        self.descend_view(
            slot,
            member_ty,
            offset.wrapping_sub(start),
            wanted,
            write,
            depth.wrapping_add(1),
        )
    }

    #[inline(never)]
    pub(in super::super) fn locate_view(
        &mut self,
        place: &ConstPlace<'a>,
        write: bool,
        location: u32,
    ) -> std::result::Result<StorageView<'a>, AnalyzerFailure> {
        if place.flags & (kPastEnd | kInvalidView) != 0 {
            self.fail(
                location,
                Message::new(if place.flags & kPastEnd != 0 {
                    c"an access one past the end of an array"
                } else {
                    c"an access through an unrelated reference type"
                }),
            );
            return Ok(StorageView::Missing);
        }
        let Some((storage, r#type)) = cpp_try!(self.root_storage(place, write, location)) else {
            return Ok(StorageView::Missing);
        };
        let place_ty = place.r#type().must();
        if r#type.kind == TypeKind::Fundamental
            && place.offset == 0
            && place.bit_field().is_none()
            && place.variant().is_none()
            && ptr::eq(r#type.unqualified_type(), place_ty.unqualified_type())
        {
            return Ok(storage);
        }
        if write {
            self.mutable_root(place);
        }
        if let Some(bit_field) = place.bit_field() {
            let owner = bit_field
                .base
                .owner
                .get()
                .must()
                .entity
                .get_as::<ClassEntity>()
                .must();
            let view = cpp_try!(self.descend_view(
                storage,
                r#type,
                place.offset,
                owner.base.r#type.get().must(),
                write,
                0,
            ));
            if matches!(view, StorageView::Zero(_)) {
                if owner.key.get() == TokenKind::KW_UNION
                    && Self::first_zero_member_record(owner).map_or(ptr::null(), ptr::from_ref)
                        != bit_field.data_member.ptr().cast_const()
                {
                    self.fail(
                        location,
                        Message::new(c"a read of an inactive union member"),
                    );
                    return Ok(StorageView::Missing);
                }
                let zero = cpp_try!(self.zero_storage(place_ty));
                return Ok(if zero.is_null() {
                    StorageView::Missing
                } else {
                    StorageView::Slot(zero)
                });
            }
            if !view.found() {
                self.fail(
                    location,
                    Message::new(c"an access outside the designated object"),
                );
                return Ok(StorageView::Missing);
            }
            let object = self.storage_view_draft(view);
            if object.kind != ValueKind::Class {
                self.fail(
                    location,
                    Message::new(c"an access outside the designated object"),
                );
                return Ok(StorageView::Missing);
            }
            let idx = owner
                .base_count
                .get()
                .wrapping_add(bit_field.data_member.get().must().ordinal.get())
                as usize;
            return Ok(self.element_view(&object, idx));
        }
        if !place.variant().is_none() {
            return self.locate_variant(place, storage, r#type, write, location);
        }
        let subobject =
            cpp_try!(self.descend_view(storage, r#type, place.offset, place_ty, write, 0,));
        let resolved = match subobject {
            StorageView::Zero(zero_ty) => {
                let zero = cpp_try!(self.zero_storage(zero_ty));
                if zero.is_null() {
                    StorageView::Missing
                } else {
                    StorageView::Slot(zero)
                }
            }
            other => other,
        };
        if !resolved.found() {
            self.fail(
                location,
                Message::new(
                    c"an access outside the designated object or to an inactive union member",
                ),
            );
        }
        Ok(resolved)
    }
    #[inline(always)]
    pub(in super::super) fn locate_read(
        &mut self,
        place: &ConstPlace<'a>,
        location: u32,
    ) -> std::result::Result<StorageView<'a>, AnalyzerFailure> {
        self.locate_view(place, false, location)
    }
    #[inline(always)]
    pub(in super::super) fn locate_mut(
        &mut self,
        place: &ConstPlace<'a>,
        location: u32,
    ) -> std::result::Result<Option<TaggedPoolAddr>, AnalyzerFailure> {
        match self.locate_view(place, true, location)? {
            StorageView::Slot(addr) => Ok(Some(addr)),
            StorageView::Missing => Ok(None),
            _ => unreachable!("writable locate returned non-slot"),
        }
    }
    pub(in super::super) fn locate_variant(
        &mut self,
        place: &ConstPlace<'a>,
        storage: StorageView<'a>,
        ty: &'a Type,
        write: bool,
        location: u32,
    ) -> Result<StorageView<'a>, AnalyzerFailure> {
        let (member, at, outer) = if place.selected_union_path {
            let selection = place.variant().as_selection().must();
            (
                selection.member.get().must(),
                selection.offset,
                selection.outer.get(),
            )
        } else {
            (
                place.variant().as_member().must(),
                i64::from(place.variant_offset),
                None,
            )
        };
        let selected = self.select_variant((storage, ty), member, at, outer, write, location)?;
        if !selected.found() {
            return Ok(StorageView::Missing);
        }
        let subobject = self.descend_view(
            selected,
            member.variable.get().must().r#type.get().must(),
            place
                .offset
                .wrapping_sub(at)
                .wrapping_sub((member.offset.get() / 8) as i64),
            place.r#type().must(),
            write,
            0,
        )?;
        let resolved = match subobject {
            StorageView::Zero(zero_ty) => {
                let zero = self.zero_storage(zero_ty)?;
                if zero.is_null() {
                    StorageView::Missing
                } else {
                    StorageView::Slot(zero)
                }
            }
            other => other,
        };
        if !resolved.found() {
            self.fail(
                location,
                Message::new(c"an access outside the designated object"),
            );
        }
        Ok(resolved)
    }
    pub(super) fn select_variant(
        &mut self,
        (mut storage, mut ty): (StorageView<'a>, &'a Type),
        member: &'a DataMember,
        mut at: i64,
        outer: Option<&'a UnionSelection>,
        write: bool,
        location: u32,
    ) -> Result<StorageView<'a>, AnalyzerFailure> {
        if let Some(outer) = outer {
            let outer_member = outer.member.get().must();
            let selected = self.select_variant(
                (storage, ty),
                outer_member,
                outer.offset,
                outer.outer.get(),
                write,
                location,
            )?;
            if !selected.found() {
                return Ok(StorageView::Missing);
            }
            storage = selected;
            ty = outer_member.variable.get().must().r#type.get().must();
            at = at.wrapping_sub(
                outer
                    .offset
                    .wrapping_add((outer_member.offset.get() / 8) as i64),
            );
        }
        let owner = member
            .variable
            .get()
            .must()
            .owner
            .get()
            .must()
            .entity
            .get_as::<ClassEntity>()
            .must();
        let view = self.descend_view(storage, ty, at, owner.base.r#type.get().must(), write, 0)?;
        if matches!(view, StorageView::Zero(_)) {
            if Self::first_zero_member_record(owner).is_some_and(|first| ptr::eq(first, member)) {
                return Ok(StorageView::Zero(
                    member.variable.get().must().r#type.get().must(),
                ));
            }
            self.fail(
                location,
                Message::new(c"a read of an inactive union member"),
            );
            return Ok(StorageView::Missing);
        }
        if !view.found() {
            self.fail(
                location,
                Message::new(
                    c"an access outside the designated object or to an inactive union member",
                ),
            );
            return Ok(StorageView::Missing);
        }
        let object = self.storage_view_draft(view);
        if object.kind != ValueKind::Class {
            self.fail(
                location,
                Message::new(
                    c"an access outside the designated object or to an inactive union member",
                ),
            );
            return Ok(StorageView::Missing);
        }
        let slot = self.element_view(
            &object,
            owner.base_count.get().wrapping_add(member.ordinal.get()) as usize,
        );
        if object.extra() != member.ordinal.get().wrapping_add(1) {
            if !write {
                self.fail(
                    location,
                    Message::new(c"a read of an inactive union member"),
                );
                return Ok(StorageView::Missing);
            }
            if let StorageView::Slot(slot_addr) = slot {
                self.set_indeterminate(slot_addr);
            }
            if let StorageView::Slot(union_addr) = view {
                self.pool_with_mut(union_addr, |v| {
                    v.set_extra(member.ordinal.get().wrapping_add(1));
                });
            }
        }
        Ok(slot)
    }
    pub(in super::super) fn valid_pointer(
        &mut self,
        value: &ConstValueDraft<'a>,
        location: u32,
    ) -> bool {
        if value.kind != ValueKind::Pointer {
            return true;
        }
        if value.root == RootKind::Allocation {
            let elem = value.r#type().and_then(Type::element_type);
            let place = PlaceOf(value, elem);
            return self.allocation_at(&place, location).is_some();
        }
        if value.root != RootKind::Object {
            return true;
        }
        if value.count() as usize >= self.objects_.len()
            || self.objects_.at(value.count() as usize).generation != value.extra()
        {
            return self.fail(
                location,
                Message::new(c"a pointer to an object whose lifetime has ended"),
            );
        }
        true
    }
    #[inline(never)]
    pub(in super::super) fn read(
        &mut self,
        place: &ConstPlace<'a>,
        out: &mut ConstValueDraft<'a>,
        location: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        let ty = place.r#type().must();
        let bare = ty.unqualified_type();
        if bare.kind == TypeKind::Fundamental && bare.fundamental == FundamentalType::NullptrT {
            *out = ConstValueDraft::zero();
            out.kind = ValueKind::Pointer;
            out.root = RootKind::Null;
            out.set_type(Some(bare));
            return Ok(true);
        }
        if ty.cv & kVolatile != 0 {
            return Ok(self.fail(location, Message::new(c"a read of a volatile glvalue")));
        }
        let place_var = if place.root == RootKind::Variable {
            if let Some(ent) = place.entity().as_entity() {
                Some(ent.cast::<VariableEntity>().get())
            } else {
                self.constructing_
            }
        } else {
            None
        };
        let c_named_constant = self.analyzer_.c23_.get()
            && place.root == RootKind::Variable
            && place_var.is_some_and(|v| v.is_constexpr.get());
        if self.analyzer_.c_source_.get() && place.root == RootKind::Variable && !c_named_constant {
            let variable = place_var.must();
            let positions = self.analyzer_.source_positions();
            let can_fold = (self.c_static_initializer_ || self.c_fold_const_objects_)
                && variable.constant.get() == ConstantState::Value
                && variable.base.r#type.get().must().cv & kConst != 0
                && match positions {
                    Some(positions) => positions.allow_gnu_c_extension(
                        location,
                        c"reading this const object is a GNU C extension",
                    )?,
                    None => true,
                };
            if !can_fold {
                return Ok(self.fail(
                    location,
                    Message::new(c"a C object's stored value is not a constant expression"),
                ));
            }
        }
        let aggregate = ty.kind == TypeKind::Array || bare.kind == TypeKind::Class;
        if !c_named_constant
            && (place.flags & kMutableSubobject != 0 || aggregate)
            && (!self.analyzer_.cxx14_.get()
                || !((place.root == RootKind::Object
                    && (place.object as usize) >= self.first_object_)
                    || (self.is_constructing_place(place) && !self.checking_destruction_)
                    || place.root == RootKind::Allocation))
        {
            if place.flags & kMutableSubobject != 0 {
                return Ok(self.fail(
                    location,
                    Message::new(c"a read of a mutable subobject in a constant expression"),
                ));
            }
            let state = cpp_try!(self.analyzer_.mutable_subobjects(ty, 0));
            if state == SubobjectMutability::Unknown {
                return Ok(self.fail(
                    location,
                    Message::new(c"an unavailable constant-expression subobject fact"),
                ));
            }
            if state == SubobjectMutability::Mutable {
                return Ok(self.fail(
                    location,
                    Message::new(c"a copy of mutable subobjects in a constant expression"),
                ));
            }
        }
        let view = cpp_try!(self.locate_read(place, location));
        if !view.found() {
            return Ok(false);
        }
        let value = self.storage_view_draft(view);
        if value.kind == ValueKind::OutsideLifetime {
            return Ok(self.fail(
                location,
                Message::new(c"a read outside an object's lifetime"),
            ));
        }
        if value.kind == ValueKind::Indeterminate {
            return Ok(self.fail(
                location,
                Message::new(c"a read of an object that is not initialized"),
            ));
        }
        *out = value;
        Ok(self.valid_pointer(out, location))
    }
    #[inline(never)]
    pub(in super::super) fn write(
        &mut self,
        place: &ConstPlace<'a>,
        value: &ConstValueDraft<'a>,
        location: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        let Some(target) = cpp_try!(self.locate_mut(place, location)) else {
            return Ok(false);
        };
        let target_kind = self.pool_get(target).kind;
        if target_kind == ValueKind::OutsideLifetime {
            return Ok(self.fail(
                location,
                Message::new(c"a write outside an object's lifetime"),
            ));
        }
        if target_kind == ValueKind::Array
            || target_kind == ValueKind::Class
            || target_kind == ValueKind::CArrayInitializer
        {
            cpp_try!(self.copy_into(target, value));
        } else {
            let mut stored = *value;
            let field = place.bit_field().and_then(|bf| bf.data_member.get());
            let declared = place
                .bit_field()
                .map(|bf| bf.base.r#type.get().must().unqualified_type());
            let boolean = declared.is_some_and(|d| {
                d.kind == TypeKind::Fundamental && d.fundamental == FundamentalType::Bool
            });
            if let Some(field) = field
                && value.kind == ValueKind::Integer
                && field.width.get() < 64
                && !boolean
            {
                let mut kind = IntegralKind::new(0, false, false, false);
                IntegralKindOf(place.bit_field().must().base.r#type.get().must(), &mut kind);
                let mask = (1u64 << field.width.get()) - 1;
                let mut bits = value.bits() & mask;
                if kind.is_signed && field.width.get() != 0 && bits >> (field.width.get() - 1) != 0
                {
                    bits |= !mask;
                }
                stored.set_bits(ConvertIntegral(bits, kind));
            }
            self.pool_set(target, stored);
        }
        Ok(true)
    }
    pub(in super::super) fn copy_into_view(
        &mut self,
        target: TaggedPoolAddr,
        source: StorageView<'a>,
    ) -> Result<(), AnalyzerFailure> {
        match source {
            StorageView::Slot(src) if src == target => Ok(()),
            StorageView::Zero(_) => self.zero_into(target),
            StorageView::Slot(_) | StorageView::Published(_) => {
                let draft = self.storage_view_draft(source);
                self.copy_into(target, &draft)
            }
            StorageView::Missing => Ok(()),
        }
    }
    #[inline(never)]
    pub(in super::super) fn copy_into(
        &mut self,
        target: TaggedPoolAddr,
        source: &ConstValueDraft<'a>,
    ) -> Result<(), AnalyzerFailure> {
        if source.flags & kSharedElements != 0 || source.kind == ValueKind::CArrayInitializer {
            self.pool_set(target, *source);
            return Ok(());
        }
        let target_draft = self.pool_get(target);
        if target_draft.kind == ValueKind::CArrayInitializer {
            let ty = target_draft.r#type().must();
            self.pool_set(target, Self::array_prefix(ty));
        }
        cpp_try!(self.writable_elements(target));
        let target_draft = self.pool_get(target);
        if target_draft.kind == ValueKind::Array
            && source.kind == ValueKind::Array
            && (target_draft.flags | source.flags) & kArrayPrefix != 0
        {
            let saved = *source;
            cpp_try!(self.retain_mutable_allocation());
            let copied = cpp_try!(self.copy_draft_to_pool(&saved, true));
            self.pool_set(target, copied);
            return Ok(());
        }
        if (target_draft.kind == ValueKind::Array || target_draft.kind == ValueKind::Class)
            && target_draft.kind == source.kind
            && target_draft.count() == source.count()
        {
            let (target_elems, count) = target_draft
                .pool_elements()
                .unwrap_or((TaggedPoolAddr::NULL, 0));
            for i in 0..count {
                let src_child = self.element_view(source, i as usize);
                cpp_try!(self.copy_into_view(target_elems.offset(i), src_child));
            }
            self.pool_with_mut(target, |v| {
                v.set_extra(source.extra());
                v.flags = source.flags;
            });
            return Ok(());
        }
        if target_draft.kind == ValueKind::Array || target_draft.kind == ValueKind::Class {
            self.pool_with_mut(target, |v| {
                v.flags &= !kArrayTailZero;
            });
            let (target_elems, count) = target_draft
                .pool_elements()
                .unwrap_or((TaggedPoolAddr::NULL, 0));
            for i in 0..count {
                let child_addr = target_elems.offset(i);
                let mut none = ConstValueDraft::zero();
                none.kind = ValueKind::Indeterminate;
                none.set_type(self.pool_get(child_addr).r#type());
                cpp_try!(self.copy_into(child_addr, &none));
            }
            return Ok(());
        }
        self.pool_set(target, *source);
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn ordered(
        &mut self,
        r#type: &'a Type,
        a: i64,
        b: i64,
        depth: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        if a == b || self.subobjects_too_deep(depth) {
            return Ok(true);
        }
        if r#type.kind == TypeKind::Array {
            let elem = r#type.element_type().must();
            let size = cpp_try!(self.size_of(elem, 0)) as i64;
            if size == 0 || a / size != b / size {
                return Ok(true);
            }
            return self.ordered(elem, a % size, b % size, depth.wrapping_add(1));
        }
        let cls = if r#type.is_reference() {
            None
        } else {
            r#type.unqualified_type().class_entity()
        };
        let Some(cls) = cls else {
            return Ok(true);
        };
        if cls.key.get() == TokenKind::KW_UNION {
            return Ok(true);
        }
        let mut subobject = |offset: i64,
                             base: &mut Option<&'a BaseClass>,
                             member: &mut Option<&'a DataMember>,
                             start: &mut i64|
         -> std::result::Result<(), AnalyzerFailure> {
            *base = None;
            let mut step = cls.bases.get();
            while let Some(record) = step {
                let base_class = record.class();
                *start = record.offset.get() as i64;
                if !base_class.empty.get()
                    && offset >= *start
                    && offset < *start + base_class.size.get() as i64
                {
                    *base = Some(record);
                    return Ok(());
                }
                step = record.next.get();
            }
            *member = cpp_try!(self.member_at(cls, offset, start));
            Ok(())
        };
        let mut base_a = None;
        let mut base_b = None;
        let mut member_a = None;
        let mut member_b = None;
        let mut start_a = 0;
        let mut start_b = 0;
        cpp_try!(subobject(a, &mut base_a, &mut member_a, &mut start_a));
        cpp_try!(subobject(b, &mut base_b, &mut member_b, &mut start_b));
        if base_a.is_some() || base_b.is_some() {
            return Ok(match (base_a, base_b) {
                (Some(ba), Some(bb)) if ptr::eq(ba, bb) => cpp_try!(self.ordered(
                    ba.entity().r#type.get().must(),
                    a - start_a,
                    b - start_b,
                    depth.wrapping_add(1),
                )),
                _ => false,
            });
        }
        let (Some(member_a), Some(member_b)) = (member_a, member_b) else {
            return Ok(true);
        };
        if ptr::eq(member_a, member_b) {
            let ty = member_a.variable.get().must().r#type.get().must();
            if ty.is_reference() {
                return Ok(true);
            }
            return self.ordered(ty, a - start_a, b - start_b, depth.wrapping_add(1));
        }
        let scope = cls.scope.get().must();
        let entry_a = member_a
            .variable
            .get()
            .must()
            .name
            .borrow()
            .and_then(|name| self.analyzer_.names_.find(scope, name));
        let entry_b = member_b
            .variable
            .get()
            .must()
            .name
            .borrow()
            .and_then(|name| self.analyzer_.names_.find(scope, name));
        Ok(
            match (
                entry_a.and_then(|entry| entry.value),
                entry_b.and_then(|entry| entry.value),
            ) {
                (Some(a), Some(b)) => a.access.get() == b.access.get(),
                _ => false,
            },
        )
    }
    pub(in super::super) fn base_offset(
        &mut self,
        derived: &'a ClassEntity,
        base: &'a ClassEntity,
        offset: &mut i64,
        location: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        self.base_misses_.clear();
        if derived.complete.get() {
            return self.base_search(derived, base, offset, location);
        }
        self.incomplete_class_ = true;
        let mut provisional = 0i64;
        let mut step = derived.bases.get();
        while let Some(record) = step {
            provisional += 1i64 << 32;
            let next = record.class();
            let mut inner = 0;
            if !record.is_virtual.get()
                && (ptr::eq(next, base)
                    || cpp_try!(self.base_search(next, base, &mut inner, location)))
            {
                *offset = provisional + inner;
                return Ok(true);
            }
            step = record.next.get();
        }
        Ok(false)
    }
    pub(in super::super) fn base_search(
        &mut self,
        derived: &'a ClassEntity,
        base: &'a ClassEntity,
        offset: &mut i64,
        location: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        let mut total = 0i64;
        let mut cls = derived;
        while !ptr::eq(cls, base) {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.analyzer_
                    .graph_
                    .base_steps
                    .set(self.analyzer_.graph_.base_steps.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.analyzer_
                    .graph_
                    .base_steps
                    .update(|mut counter| *counter.pre_increment());
            }
            let Some(mut step) = cls.bases.get() else {
                return Ok(false);
            };
            cpp_try!(self.size_of(cls.base.r#type.get().must(), location));
            if step.next.is_null() {
                if step.is_virtual.get() {
                    return Ok(false);
                }
                total += step.offset.get() as i64;
                cls = step.class();
                continue;
            }
            if let Some(direct) = cpp_try!(self.analyzer_.direct_base(cls, base)) {
                *offset = total + direct.offset.get() as i64;
                return Ok(true);
            }
            if !cpp_try!(self.stack_left(location)) {
                return Ok(false);
            }
            loop {
                let next = step.class();
                if !step.is_virtual.get()
                    && self.base_misses_.find(ptr::from_ref(next).cast()) == PointerMap::kMissing
                {
                    let mut inner = 0;
                    if cpp_try!(self.base_search(next, base, &mut inner, location)) {
                        *offset = total + step.offset.get() as i64 + inner;
                        return Ok(true);
                    }
                    cpp_try!(self.base_misses_.set(ptr::from_ref(next).cast(), 1));
                }
                match step.next.get() {
                    Some(n) => step = n,
                    None => break,
                }
            }
            return Ok(false);
        }
        *offset = total;
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn adjust_to_base(
        &mut self,
        place: &mut ConstPlace<'a>,
        base: &'a ClassEntity,
        location: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        let place_ty = place.r#type().must();
        let derived = place_ty.unqualified_type().class_entity();
        let mut offset = 0;
        if place.flags & kPastEnd != 0 {
            return Ok(self.fail(
                location,
                Message::new(c"a base class of an object one past the end of an array"),
            ));
        }
        let Some(derived) = derived else {
            return Ok(self.fail(
                location,
                Message::new(c"a conversion to a base class outside constant evaluation"),
            ));
        };
        if !cpp_try!(self.base_offset(derived, base, &mut offset, location)) {
            return Ok(self.fail(
                location,
                Message::new(c"a conversion to a base class outside constant evaluation"),
            ));
        }
        place.offset += offset;
        let qualified = cpp_try!(
            self.analyzer_
                .types_
                .qualified(base.base.r#type.get().must(), place_ty.cv,)
        );
        place.set_type(Some(qualified));
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn adjust_to_derived(
        &mut self,
        place: &mut ConstPlace<'a>,
        derived: &'a ClassEntity,
        r#type: &'a Type,
        location: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        let base = place.r#type().must().unqualified_type().class_entity();
        let mut offset = 0;
        let Some(base) = base else {
            return Ok(self.fail(
                location,
                Message::new(c"a conversion to a derived class outside constant evaluation"),
            ));
        };
        if !cpp_try!(self.base_offset(derived, base, &mut offset, location)) {
            return Ok(self.fail(
                location,
                Message::new(c"a conversion to a derived class outside constant evaluation"),
            ));
        }
        let mut result = *place;
        result.offset -= offset;
        result.set_type(Some(r#type));
        let Some(root) = cpp_try!(self.root_type(&result, location)) else {
            return Ok(self.fail(
                location,
                Message::new(c"a cast to a derived class of an object that is not one"),
            ));
        };
        if !cpp_try!(self.holds(root, result.offset, derived.base.r#type.get().must(), 0,)) {
            return Ok(self.fail(
                location,
                Message::new(c"a cast to a derived class of an object that is not one"),
            ));
        }
        *place = result;
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn member_adjusted(
        &mut self,
        value: &mut ConstValueDraft<'a>,
        to: &'a Type,
        to_base: bool,
        location: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        if value.kind != ValueKind::MemberPointer {
            return Ok(self.fail(
                location,
                Message::new(c"a pointer to member conversion of no pointer to member"),
            ));
        }
        let to = to.unqualified_type();
        if let Some(member_entity) = value.address_entity().as_entity() {
            let from = value
                .r#type()
                .must()
                .owner_type()
                .must()
                .unqualified_type()
                .class_entity();
            let target = to.owner_type().must().unqualified_type().class_entity();
            let mut offset = 0;
            let (Some(from), Some(target)) = (from, target) else {
                return Ok(self.fail(
                    location,
                    Message::new(c"a pointer to member conversion between unrelated classes"),
                ));
            };
            let ok = if to_base {
                cpp_try!(self.base_offset(from, target, &mut offset, location))
            } else {
                cpp_try!(self.base_offset(target, from, &mut offset, location))
            };
            if !ok {
                return Ok(self.fail(
                    location,
                    Message::new(c"a pointer to member conversion between unrelated classes"),
                ));
            }
            let home = MemberClassOf(member_entity.get());
            if to_base
                && home.is_none_or(|h| !ptr::eq(h, target))
                && !cpp_try!(self.analyzer_.conversions().is_base_of(home, Some(target)))
                && !cpp_try!(self.analyzer_.conversions().is_base_of(Some(target), home))
            {
                return Ok(self.fail(
                    location,
                    Message::new(c"a pointer to member cast to a class unrelated to the member's"),
                ));
            }
            let new_offset =
                value
                    .address_offset()
                    .wrapping_add(if to_base { -offset } else { offset });
            value.set_address_offset(new_offset);
        }
        value.set_type(Some(to));
        Ok(true)
    }
    pub(super) fn variant_step(
        &mut self,
        place: &mut ConstPlace<'a>,
        member: &'a VariableEntity,
    ) -> Result<(), AnalyzerFailure> {
        let owner = member
            .base
            .owner
            .get()
            .must()
            .entity
            .get_as::<ClassEntity>()
            .must();
        let Some(data_member) = member.data_member.get() else {
            return Ok(());
        };
        if owner.key.get() != TokenKind::KW_UNION || member.bit_field.get() {
            return Ok(());
        }
        if self.cxx20_ && place.root == RootKind::Variable {
            let outer = if place.selected_union_path {
                place.variant().as_selection()
            } else {
                None
            };
            let selection =
                self.analyzer_
                    .types_
                    .union_selection(outer, data_member, place.offset)?;
            place.set_variant(ConstVariantRef::Selection(selection));
            place.selected_union_path = true;
            return Ok(());
        }
        place.set_variant(ConstVariantRef::Member(data_member));
        place.variant_offset = place.offset as u32;
        place.selected_union_path = false;
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn member_slot(
        &mut self,
        object: &ConstPlace<'a>,
        member: GraphRef<'a, VariableEntity>,
        out: &mut ConstPlace<'a>,
        location: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        if object.flags & kPastEnd != 0 {
            return Ok(self.fail(
                location,
                Message::new(c"a member of an object one past the end of an array"),
            ));
        }
        let mut home = member
            .get()
            .base
            .owner
            .get()
            .must()
            .entity
            .get_as::<ClassEntity>()
            .must();
        let designated = object.r#type().must().unqualified_type().class_entity();
        let mut chain = SmallList::<&'a VariableEntity, 4>::new();
        let member_record: &'a VariableEntity = if let Some(alias) = AnonymousFieldOf(member) {
            visit_anonymous_field(alias, &mut |storage| chain.push(storage))?
        } else {
            member.get()
        };
        while designated.is_none_or(|d| !ptr::eq(home, d))
            && home.anonymous.get()
            && let Some(storage_binding) = home.storage.get()
            && let Some(storage) = storage_binding.entity.get_as::<VariableEntity>()
            && storage.base.owner.get().must().kind == ScopeKind::Class
        {
            cpp_try!(chain.push(storage));
            home = storage
                .base
                .owner
                .get()
                .must()
                .entity
                .get_as::<ClassEntity>()
                .must();
        }
        let mut place = *object;
        if place
            .r#type()
            .must()
            .unqualified_type()
            .class_entity()
            .is_none_or(|c| !ptr::eq(c, home))
            && !cpp_try!(self.adjust_to_base(&mut place, home, location))
        {
            return Ok(false);
        }
        let cv = place.r#type().must().cv;
        for &storage in chain.as_slice().iter().rev() {
            let mut offset = 0;
            cpp_try!(self.analyzer_.member_offset(storage, &mut offset));
            self.variant_step(&mut place, storage)?;
            if storage.is_mutable.get() {
                place.flags |= kMutableSubobject;
            }
            place.offset += offset as i64;
            let qualified = cpp_try!(
                self.analyzer_
                    .types_
                    .qualified(storage.base.r#type.get().must(), cv)
            );
            place.set_type(Some(qualified));
        }
        self.variant_step(&mut place, member_record)?;
        if member_record.is_mutable.get() {
            place.flags |= kMutableSubobject;
        }
        if member_record.bit_field.get() {
            *out = place;
            out.set_bit_field(Some(member_record));
            let qualified = cpp_try!(self.analyzer_.types_.qualified(
                member_record.base.r#type.get().must(),
                if member_record.is_mutable.get() {
                    0
                } else {
                    cv
                },
            ));
            out.set_type(Some(qualified));
            return Ok(true);
        }
        let mut offset = 0;
        if !cpp_try!(self.analyzer_.member_offset(member_record, &mut offset)) {
            return Ok(self.fail(location, Message::new(c"a member without a layout")));
        }
        *out = place;
        out.offset += offset as i64;
        out.set_bit_field(None);
        let mt = member_record.base.r#type.get().must();
        let resolved_type = if mt.is_reference() {
            mt
        } else {
            cpp_try!(self.analyzer_.types_.qualified(
                mt,
                if member_record.is_mutable.get() {
                    0
                } else {
                    cv
                },
            ))
        };
        out.set_type(Some(resolved_type));
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn member_place(
        &mut self,
        object: &ConstPlace<'a>,
        member: GraphRef<'a, VariableEntity>,
        out: &mut ConstPlace<'a>,
        location: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        if !cpp_try!(self.member_slot(object, member, out, location)) {
            return Ok(false);
        }
        let mt = member.get().base.r#type.get().must();
        if !mt.is_reference() {
            return Ok(true);
        }
        let mut bound = ConstValueDraft::zero();
        if !cpp_try!(self.read(out, &mut bound, location)) {
            return Ok(false);
        }
        *out = PlaceOf(&bound, mt.element_type());
        Ok(true)
    }
    pub(in super::super) fn element_bounds(
        &mut self,
        place: &ConstPlace<'a>,
        first: &mut i64,
        count: &mut i64,
        location: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        let Some(mut r#type) = cpp_try!(self.root_type(place, location)) else {
            return Ok(false);
        };
        let wanted = place.r#type().must();
        let mut base = 0i64;
        let mut found = false;
        for _depth in 0..256 {
            let offset = place.offset - base;
            if r#type.kind == TypeKind::Array {
                let elem = r#type.element_type().must();
                let size = cpp_try!(self.size_of(elem, location)) as i64;
                if size == 0 || offset < 0 || offset >= size * r#type.bound as i64 {
                    break;
                }
                if SameObjectType(elem, wanted) && offset % size == 0 {
                    *first = base;
                    *count = r#type.bound as i64;
                    found = true;
                }
                base += offset / size * size;
                r#type = elem;
                continue;
            }
            if offset == 0 && SameObjectType(r#type, wanted) && !found {
                *first = base;
                *count = 1;
                return Ok(true);
            }
            let Some(cls) = r#type.unqualified_type().class_entity() else {
                break;
            };
            let mut next: Option<&'a Type> = None;
            let mut start = 0;
            let mut step = cls.bases.get();
            while let Some(record) = step
                && next.is_none()
            {
                let base_class = record.class();
                let size = if base_class.size.get() != 0 {
                    base_class.size.get() as i64
                } else {
                    1
                };
                if offset >= record.offset.get() as i64
                    && offset < record.offset.get() as i64 + size
                    && !base_class.empty.get()
                {
                    next = base_class.base.r#type.get();
                    start = record.offset.get() as i64;
                }
                step = record.next.get();
            }
            if next.is_none() && cls.key.get() != TokenKind::KW_UNION {
                let mut at = 0;
                if let Some(record) = cpp_try!(self.member_at(cls, offset, &mut at)) {
                    let ty = record.variable.get().must().r#type.get().must();
                    if !ty.is_reference() {
                        next = Some(ty);
                        start = at;
                    }
                }
            }
            let is_union = cls.key.get() == TokenKind::KW_UNION;
            let mut selected = if is_union && place.selected_union_path {
                place.variant().as_selection()
            } else {
                None
            };
            while let Some(selection) = selected {
                if selection.offset == base
                    && selection
                        .member
                        .get()
                        .must()
                        .variable
                        .get()
                        .must()
                        .owner
                        .get()
                        .must()
                        .entity
                        .get_as::<ClassEntity>()
                        .is_some_and(|owner| ptr::eq(owner, cls))
                {
                    break;
                }
                selected = selection.outer.get();
            }
            let mut member = if let Some(selection) = selected {
                selection.member.get()
            } else if is_union {
                cls.members.get()
            } else {
                None
            };
            while let Some(record) = member
                && next.is_none()
            {
                if let Some(variable) = NonBitFieldVariable(record) {
                    let ty = variable.r#type.get().must();
                    if !ty.is_reference() {
                        let at = (record.offset.get() / 8) as i64;
                        let size = self.size_of(ty, location)? as i64;
                        if offset >= at && offset < at + (if size != 0 { size } else { 1 }) {
                            next = Some(ty);
                            start = at;
                        }
                    }
                }
                member = if selected.is_none() {
                    record.next.get()
                } else {
                    None
                };
            }
            let Some(next_ty) = next else {
                break;
            };
            base += start;
            r#type = next_ty;
        }
        Ok(found)
    }
    #[inline(never)]
    pub(in super::super) fn array_of(
        &mut self,
        place: &ConstPlace<'a>,
        size: i64,
        first: &mut i64,
        bound: &mut i64,
        location: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        let mut element = *place;
        if place.flags & kPastEnd != 0 {
            element.offset -= size;
        }
        element.flags &= !kPastEnd;
        if !cpp_try!(self.element_bounds(&element, first, bound, location)) {
            return Ok(self.fail(
                location,
                Message::new(c"pointer arithmetic outside an array"),
            ));
        }
        Ok(true)
    }
}
