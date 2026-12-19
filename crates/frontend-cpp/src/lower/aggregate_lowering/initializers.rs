use super::*;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn drop_member_cleanups(&self, first: usize) {
        let mut kept = first;
        let mut below = false;
        let mut i = first;
        while i < self.cleanups_.len() {
            let current = self.cleanups_.at(i);
            if current.member || current.counted || current.deallocator.is_some() {
                below = true;
                i += 1;
                continue;
            }
            let mut cleanup = current;
            if below {
                cleanup.unwind = kNoId;
                cleanup.shared_return = kNoId;
                cleanup.conditional = kNoId;
                cleanup.eh_marked = 0;
                cleanup.eh_unmarked = 0;
            }
            self.cleanups_.set_at(kept, cleanup);
            kept += 1;
            i += 1;
        }
        self.cleanups_.truncate(kept);
    }
    #[inline(never)]
    pub(super) fn elements_made(&self, amount: u64) -> Result<(), EmissionFailure> {
        let i64 = IrType::scalar(IrKind::I64);
        let (slot_id, repeated) = self
            .element_count_
            .with_top_ref(|count| (count.slot, count.repeated))
            .must();
        let mut slot: Place = crate::compat::zeroed::zeroed();
        slot.storage = Value::slot(slot_id);
        if repeated {
            let previous = cpp_try!(self.load(i64, &slot));
            let increment = cpp_try!(self.integer(i64, amount));
            let made = cpp_try!(self.binary(BinaryOp::Add, i64, &previous, &increment, 0));
            cpp_try!(self.store(i64, &made, &slot));
        } else {
            let (made_value, total) = self
                .element_count_
                .with_top_mut(|count| {
                    count.made = count.made.wrapping_add(amount);
                    (count.made, count.total)
                })
                .must();
            if made_value < total {
                let made = cpp_try!(self.integer(i64, made_value));
                cpp_try!(self.store(i64, &made, &slot));
            }
        }
        Ok(())
    }
    #[inline(never)]
    pub fn element_made(&self, first: usize) -> Result<(), EmissionFailure> {
        let mut members = self.member_regions_.get();
        let mut i = first;
        while i < self.cleanups_.len() && !members {
            members = self.cleanups_.at(i).member;
            i += 1;
        }
        if members {
            crate::compat::cpp_try!(self.close_region());
            self.drop_member_cleanups(first);
        }
        self.elements_made(1)
    }
    pub fn counts_elements(
        &self,
        ty: &'u Type,
        list: Option<Node<'u, Expr>>,
    ) -> Result<bool, EmissionFailure> {
        let mut element = ty;
        while let Some(inner) = element.array_element() {
            element = inner;
        }
        let Some(cls) = element.unqualified_type().class_entity() else {
            return Ok(false);
        };
        if !Self::needs_destruction(element) || self.static_initializer_.get() {
            return Ok(false);
        }
        let hidden = self.hidden_eh_.get();
        self.hidden_eh_.set(false);
        let throws = (list.is_some() && crate::compat::cpp_try!(self.may_throw(list)))
            || crate::compat::cpp_try!(self.omitted_may_throw(cls, 0));
        self.hidden_eh_.set(hidden);
        Ok(throws)
    }
    #[inline(never)]
    pub fn omitted_may_throw(
        &self,
        cls: &'u ClassEntity,
        depth: u32,
    ) -> Result<bool, EmissionFailure> {
        if !IsAggregateClass(cls) {
            return self.member_may_throw(cls, None);
        }
        if depth > 64 {
            return Ok(true);
        }
        let mut next = cls.bases.get();
        while let Some(base) = next {
            let super_class = base.class();
            if crate::compat::cpp_try!(self.omitted_may_throw(super_class, depth.wrapping_add(1))) {
                return Ok(true);
            }
            next = base.next.get();
        }
        let mut next = cls.members.get();
        while let Some(member) = next {
            let variable = member.variable.handle().must();
            if cls.members_initialized.get()
                && let Some(variable) = variable.downcast::<VariableEntity>()
                && !variable.get().member_initializer.is_null()
                && crate::compat::cpp_try!(self.default_member_may_throw(variable))
            {
                return Ok(true);
            }
            let ty = variable.get().r#type.get().must();
            let inner = if ty.is_reference() {
                None
            } else {
                Self::object_class(ty)
            };
            if !variable.get().name.is_null()
                && let Some(inner) = inner
                && crate::compat::cpp_try!(self.omitted_may_throw(inner, depth.wrapping_add(1)))
            {
                return Ok(true);
            }
            next = member.next.get();
        }
        Ok(false)
    }
    #[inline(never)]
    pub fn push_counted(
        &self,
        ty: &'u Type,
        storage: Value,
        slot_id: SlotId,
    ) -> Result<(usize, ElementCount), EmissionFailure> {
        let mut count = ElementCount {
            slot: kNoId,
            made: 0,
            total: 1,
            rows: false,
            row_slot: kNoId,
            repeated: false,
        };
        let mut element = ty;
        while element.kind == SK::Array {
            count.total = count.total.wrapping_mul(element.bound);
            element = element.array_element().must();
        }
        let i64 = IrType::scalar(IrKind::I64);
        count.slot = if slot_id != kNoId {
            slot_id
        } else {
            crate::compat::cpp_try!(self.generated_slot(SlotKind::ConstructorArrayIndex, i64))
        };
        let mut slot: Place = crate::compat::zeroed::zeroed();
        slot.storage = Value::slot(count.slot);
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        crate::compat::cpp_try!(self.store(i64, &zero, &slot));
        let index = self.cleanups_.len();
        let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
        cleanup.storage = storage;
        cleanup.r#type = Some(ty);
        cleanup.unwind = kNoId;
        cleanup.shared_return = kNoId;
        cleanup.conditional = kNoId;
        cleanup.flag = count.slot;
        cleanup.counted = true;
        crate::compat::cpp_try!(self.cleanups_.push(cleanup));
        crate::compat::cpp_try!(self.split_region());
        Ok((index, count))
    }
    pub fn end_counted(&self, counted: usize) -> Result<(), EmissionFailure> {
        if self.region_open_.get() {
            crate::compat::cpp_try!(self.close_region());
        }
        self.drop_member_cleanups(counted);
        Ok(())
    }
    pub fn begin_row(
        &self,
        ty: &'u Type,
        storage: Value,
    ) -> Result<(usize, ElementCount), EmissionFailure> {
        let parent_row_slot = self.element_count_.read_field(|c| &c.row_slot).must();
        let (index, mut row) =
            crate::compat::cpp_try!(self.push_counted(ty, storage, parent_row_slot));
        self.element_count_
            .write_field(|c| &mut c.row_slot, row.slot);
        row.rows = ty.element_type().must().kind == SK::Array;
        Ok((index, row))
    }
    pub fn end_row(&self, row: &ElementCount, counted: usize) -> Result<(), EmissionFailure> {
        crate::compat::cpp_try!(self.end_counted(counted));
        self.elements_made(row.total)
    }
    pub fn member_made(
        &self,
        ty: &'u Type,
        storage: Value,
        first: usize,
    ) -> Result<(), EmissionFailure> {
        if self.region_open_.get() {
            crate::compat::cpp_try!(self.close_region());
        }
        self.drop_member_cleanups(first);
        let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
        cleanup.storage = storage;
        cleanup.r#type = Some(ty);
        cleanup.unwind = kNoId;
        cleanup.shared_return = kNoId;
        cleanup.conditional = kNoId;
        cleanup.member = true;
        crate::compat::cpp_try!(self.cleanups_.push(cleanup));
        self.split_region()
    }
    pub fn member_may_throw(
        &self,
        cls: &'u ClassEntity,
        element: Option<Node<'u, Expr>>,
    ) -> Result<bool, EmissionFailure> {
        if element.is_some() {
            return self.may_throw(element);
        }
        let Some(constructor) = cls.default_constructor.get() else {
            return Ok(false);
        };
        Ok(!constructor.trivial.get()
            && crate::compat::cpp_try!(self.call_may_throw(Some(constructor))))
    }
    pub(super) fn default_member_may_throw(
        &self,
        member: GraphRef<'u, VariableEntity>,
    ) -> Result<bool, EmissionFailure> {
        let member = member.get();
        Ok(member.throwing_initializer().get()
            || member
                .constructor
                .get()
                .is_some_and(|constructor| !constructor.trivial.get())
                && crate::compat::cpp_try!(self.call_may_throw(member.constructor.get())))
    }
    pub fn materialize_member(
        &self,
        element: Node<'u, Expr>,
        path: &AddressPath,
        location: u32,
        address: Value,
    ) -> Result<(), EmissionFailure> {
        let e = WithoutParentheses(element);
        let facts = e.get().facts.get().must();
        let conversion = facts.conversion.borrow();
        let object = if address.is(ValueKind::None) {
            crate::compat::cpp_try!(self.path_address(path))
        } else {
            address
        };
        if conversion.is_some_and(|conv| !conv.constructor.is_null())
            || facts.category() != super::super::expression_facts_h::ValueCategory::PRValue
        {
            return self.initialize_from(element, conversion, object, location);
        }
        self.materialize(e, object, location)
    }
    pub fn does_nothing(&self, constructor: &'u FunctionEntity) -> bool {
        let Some(body) = constructor.body.borrow() else {
            return false;
        };
        if !constructor.constructor.get()
            || !body.ctor_initializer.is_null()
            || !body.body.get().must().items.is_empty()
            || ClassOfRef(
                constructor
                    .base
                    .owner
                    .get()
                    .must()
                    .entity
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must(),
            )
            .must()
            .dynamic
            .get()
        {
            return false;
        }
        for init in constructor.init_slice() {
            if !init.mem_initializer.is_null()
                || !init.default_initializer.is_null()
                || init
                    .constructor
                    .get()
                    .is_some_and(|ctor| !ctor.trivial.get())
            {
                return false;
            }
        }
        true
    }
    pub(super) fn aggregate_needs_initialization(
        entity: &'u ClassEntity,
    ) -> Result<bool, EmissionFailure> {
        let mut next = entity.bases.get();
        while let Some(base) = next {
            let cls = base.class();
            if !IsAggregateClass(cls)
                || crate::compat::cpp_try!(Self::aggregate_needs_initialization(cls))
            {
                return Ok(true);
            }
            next = base.next.get();
        }
        let mut next = entity.members.get();
        while let Some(member) = next {
            if member.bit_field.get() && member.variable.get().must().name.is_null() {
                next = member.next.get();
                continue;
            }
            if member
                .variable
                .get_as::<VariableEntity>()
                .is_some_and(|variable| !variable.member_initializer.is_null())
            {
                return Ok(true);
            }
            let ty = member.variable.get().must().r#type.get().must();
            let cls = if ty.is_reference() {
                None
            } else {
                Self::object_class(ty)
            };
            let Some(cls) = cls else {
                return Ok(true);
            };
            if !IsAggregateClass(cls)
                || crate::compat::cpp_try!(Self::aggregate_needs_initialization(cls))
            {
                return Ok(true);
            }
            next = member.next.get();
        }
        Ok(false)
    }
    pub(super) fn aggregate_class(
        &self,
        entity: &'u ClassEntity,
        cv: u8,
        path: &AddressPath,
        list: InitListSource<'u>,
        next: &mut u32,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let list_node = list.as_list();
        if let Some(plan) = CInitializerOf(list_node.map(Node::upcast)) {
            self.c_initialize(plan, None, path, cv, location, false)?;
            *next = list.len();
            return Ok(());
        }
        if let Some(list_node) = list_node
            && let Some(result_source) = list_node.get().result_source.node()
        {
            let address = crate::compat::cpp_try!(self.path_address(path));
            crate::compat::cpp_try!(self.materialize(result_source, address, location));
            *next = list_node.get().elements.len();
            return Ok(());
        }
        self.bit_unit_.set(0);
        self.bit_high_.set(0);
        let saved_limit = self.bit_limit_.get();
        self.bit_limit_.set(u64::MAX);
        let value_first = path.root != AddressPathRoot::This;
        let mut next_base = entity.bases.get();
        while let Some(base) = next_base {
            let cls = base.class();
            let amount = crate::compat::cpp_try!(self.lowering_.base_offset(entity, cls, location));
            crate::compat::cpp_try!(self.path_steps_.push(PathStep {
                kind: PathStepKind::Field,
                amount,
                element: IrType::scalar(IrKind::Void),
                size: 0,
                untyped: false,
            }));
            let ty = crate::compat::cpp_try!(
                self.lowering_
                    .unit_graph()
                    .types
                    .qualified(cls.base.r#type.get().must(), cv & kVolatile)
            );
            crate::compat::cpp_try!(self.aggregate_item_from(
                ty,
                path,
                if list_node.is_some_and(|l| !l.member_ordinals.is_empty()) {
                    InitListSource::None
                } else {
                    list
                },
                next,
                value_first,
                location
            ));
            self.path_steps_.pop();
            next_base = base.next.get();
        }
        let selected = if entity.key.get() == TokenKind::KW_UNION {
            ListUnionMemberRef(entity, list_node, *next)
        } else {
            None
        };
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            let variable = member.variable.handle().must().cast::<VariableEntity>();
            if (variable.get().base.name.is_null() && member.bit_field.get())
                || selected.is_some_and(|sel| !ptr::eq(member, sel))
            {
                next_member = member.next.get();
                continue;
            }
            let ty = crate::compat::cpp_try!(
                self.lowering_
                    .unit_graph()
                    .types
                    .qualified(variable.get().base.r#type.get().must(), cv & kVolatile)
            );
            let list = if list_node.is_some_and(|l| !l.includes_member(*next, member)) {
                InitListSource::None
            } else {
                list
            };
            if member.bit_field.get() {
                let element = if *next < list.len() {
                    let element = list.get(*next);
                    *next += 1;
                    element
                } else {
                    None
                };
                let element = element.and_then(BitFieldInitializer);
                crate::compat::cpp_try!(self.initialize_bit_field(
                    (member, variable.get()),
                    path,
                    element,
                    value_first,
                    location,
                    cv,
                ));
                self.bit_high_.set(crate::compat::cpp_try!(
                    self.member_end_bits(member, location)
                ));
                if entity.key.get() == TokenKind::KW_UNION {
                    break;
                }
                next_member = member.next.get();
                continue;
            }
            self.bit_unit_.set(0);
            let defaulted = *next >= list.len() && !variable.get().member_initializer.is_null();
            let object = if defaulted {
                crate::compat::cpp_try!(self.path_address(path))
            } else {
                Value::none()
            };
            let amount =
                crate::compat::cpp_try!(self.lowering_.member_offset(variable.get(), location));
            crate::compat::cpp_try!(self.path_steps_.push(PathStep {
                kind: PathStepKind::Field,
                amount,
                element: IrType::scalar(IrKind::Void),
                size: 0,
                untyped: Self::through_union(variable, Some(entity)),
            }));
            {
                let _overlap = OverlapScope::new(&self.overlapping_empty_, Some(member));
                if defaulted {
                    crate::compat::cpp_try!(self.aggregate_default_member(
                        (entity, variable),
                        ty,
                        path,
                        object,
                        value_first,
                        location,
                    ));
                } else {
                    crate::compat::cpp_try!(self.aggregate_item_from(
                        ty,
                        path,
                        list,
                        next,
                        value_first,
                        location
                    ));
                }
            }
            self.path_steps_.pop();
            self.bit_unit_.set(0);
            self.bit_high_.set(crate::compat::cpp_try!(
                self.member_end_bits(member, location)
            ));
            if entity.key.get() == TokenKind::KW_UNION {
                break;
            }
            next_member = member.next.get();
        }
        self.bit_unit_.set(0);
        self.bit_limit_.set(saved_limit);
        Ok(())
    }
    pub(super) fn aggregate_default_member(
        &self,
        (owner, member): (&'u ClassEntity, GraphRef<'u, VariableEntity>),
        ty: &'u Type,
        path: &AddressPath,
        object: Value,
        value_first: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let saved_class = self.initializer_class_.get();
        let saved_object = self.initializer_object_.get();
        let saved_site = self.source_site_.get();
        if self.source_site_.get() == Self::kNoSourceSite {
            self.source_site_.set(location);
        }
        self.initializer_class_.set(Some(owner));
        self.initializer_object_.set(object);
        let element = member
            .get()
            .member_initializer
            .get()
            .must()
            .expression
            .get();
        let single = InitListSource::Single(element);
        let mut next = 0;
        let cls = if ty.is_reference() {
            None
        } else {
            ClassOfRef(ty)
        };
        if let Some(cls) = cls {
            crate::compat::cpp_try!(self.aggregate_class_item(
                (cls, ty),
                path,
                (single, &mut next),
                location,
                false,
                Some(member),
            ));
        } else {
            crate::compat::cpp_try!(self.aggregate_item_from(
                ty,
                path,
                single,
                &mut next,
                value_first,
                location
            ));
        }
        self.source_site_.set(saved_site);
        self.initializer_class_.set(saved_class);
        self.initializer_object_.set(saved_object);
        Ok(())
    }
    #[inline(never)]
    pub fn aggregate_item(
        &self,
        ty: &'u Type,
        path: &AddressPath,
        list: Option<Node<'u, BracedInitList>>,
        next: &mut u32,
        value_first: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        self.aggregate_item_from(
            ty,
            path,
            InitListSource::from_list(list),
            next,
            value_first,
            location,
        )
    }
    #[inline(never)]
    pub(in super::super) fn aggregate_single_item(
        &self,
        ty: &'u Type,
        path: &AddressPath,
        element: Node<'u, Expr>,
        value_first: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let mut next = 0;
        self.aggregate_item_from(
            ty,
            path,
            InitListSource::Single(Some(element)),
            &mut next,
            value_first,
            location,
        )
    }
    pub(super) fn aggregate_item_from(
        &self,
        ty: &'u Type,
        path: &AddressPath,
        list: InitListSource<'u>,
        next: &mut u32,
        mut value_first: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        if !self.element_count_.is_null() && ty.kind != SK::Array {
            let first = self.cleanups_.len();
            let cls = if ty.is_reference() {
                None
            } else {
                ClassOfRef(ty)
            };
            let saved = self.aggregate_members_.get();
            let stored = if cls.is_some_and(IsAggregateClass) {
                first
            } else {
                usize::MAX
            };
            self.aggregate_members_.set(stored);
            self.member_regions_.set(false);
            self.counted_item_.set(true);
            let result = self.element_count_.with_cleared(|| {
                self.aggregate_item_from(ty, path, list, next, value_first, location)
            });
            crate::compat::cpp_try!(result);
            self.counted_item_.set(false);
            crate::compat::cpp_try!(self.element_made(first));
            self.aggregate_members_.set(saved);
            self.member_regions_.set(false);
            return Ok(());
        }
        let mut element = list.get(*next);
        if ty.kind == SK::Array {
            if let Some(elem) = element
                && (elem.kind == ExprKind::BracedInit || InitializesSubaggregate(ty, elem))
            {
                *next += 1;
                crate::compat::cpp_try!(self.aggregate_array(ty, path, Some(elem), location));
                return Ok(());
            }
            crate::compat::cpp_try!(self.aggregate_elements(
                ty,
                path,
                if element.is_some() {
                    list
                } else {
                    InitListSource::None
                },
                next,
                location,
            ));
            return Ok(());
        }
        let cls = if ty.is_reference() {
            None
        } else {
            ClassOfRef(ty)
        };
        if let Some(cls) = cls {
            let array_element = self.path_steps_.len() > path.first_step
                && self.path_steps_.last().must().kind == PathStepKind::Element;
            crate::compat::cpp_try!(self.aggregate_class_item(
                (cls, ty),
                path,
                (list, next),
                location,
                array_element,
                None,
            ));
            return Ok(());
        }
        if element.is_some() {
            *next += 1;
        }
        let lanes = VectorLanes(ty, element);
        if let Some(elem) = element {
            if ty.is_reference() {
                element = Some(Self::reference_initializer(elem));
            } else if let Some(inner) = elem.downcast::<BracedInitList>() {
                let inner = inner.get();
                element = if inner.elements.is_empty() {
                    None
                } else {
                    inner.elements.get(0).must().get()
                };
            }
        }
        let storage = if ty.is_reference() {
            self.program_.pointer_type()
        } else {
            crate::compat::cpp_try!(self.lowering_.storage_type(ty))
        };
        let mut place: Place = crate::compat::zeroed::zeroed();
        Self::qualify(&mut place, ty);
        let mut i = self.aggregate_members_.get();
        while value_first && self.aggregate_members_.get() != usize::MAX && i < self.cleanups_.len()
        {
            value_first = !self.cleanups_.at(i).member;
            i += 1;
        }
        if !value_first {
            place.storage = crate::compat::cpp_try!(self.path_address(path));
        }
        let value = if ty.is_reference() {
            let Some(elem) = element else {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"a reference member without an initializer",
                ))
                .into());
            };
            let value = if let Some(owner) = self.aggregate_extension_.get() {
                crate::compat::cpp_try!(self.bind_extended(elem, ty, Some(owner)))
            } else {
                crate::compat::cpp_try!(self.bind_reference(
                    elem,
                    ty,
                    ConversionContext::Initialization,
                    self.static_object_.get(),
                ))
            };
            RValue {
                value,
                r#type: storage,
            }
        } else if let Some(lanes) = lanes {
            crate::compat::cpp_try!(self.vector_list(ty, lanes))
        } else if let Some(elem) = element {
            if self.path_steps_.len() > path.first_step
                && self.path_steps_.last().must().kind == PathStepKind::Element
            {
                let operand =
                    crate::compat::cpp_try!(self.operand(elem, ConversionContext::Initialization));
                crate::compat::cpp_try!(self.fit(&operand, ty))
            } else {
                let operand = crate::compat::cpp_try!(self.member_operand(elem));
                crate::compat::cpp_try!(self.fit(&operand, ty))
            }
        } else {
            crate::compat::cpp_try!(self.zero_value(ty))
        };
        if value_first {
            place.storage = crate::compat::cpp_try!(self.path_address(path));
        }
        self.store_initializer(storage, &value, &place)?;
        Ok(())
    }
    pub(super) fn construct_braced_list(
        &self,
        ty: &'u Type,
        object: Value,
        list: Node<'u, BracedInitList>,
        constructor: Option<&'u FunctionEntity>,
        variant: EntryVariant,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let list_view = list.get();
        if ty.cv & kAtomic != 0
            && ty.kind == SK::Class
            && self.lowering_.analyzer().c_source()
            && CInitializerOf(Some(list.upcast())).is_none()
        {
            let path = AddressPath {
                root: AddressPathRoot::Value,
                base: object,
                first_step: self.path_steps_.len(),
            };
            self.initialize_c_atomic_padding(ty, &path)?;
        }
        if let Some(source) = list_view.result_source.node() {
            return self.materialize(source, object, location);
        }
        if constructor.is_none()
            && list_view
                .base_
                .facts
                .get()
                .is_some_and(|facts| facts.single_class_element())
        {
            let element = list_view.elements.get(0).must().get().must();
            return self.materialize(element, object, location);
        }
        if list_view
            .base_
            .facts
            .get()
            .is_some_and(|facts| facts.flags() & kInitializerList != 0)
        {
            if let Some(constructor) = constructor {
                crate::compat::cpp_try!(self.list_constructor_call(
                    constructor,
                    variant,
                    object,
                    list,
                    location
                ));
            } else {
                crate::compat::cpp_try!(self.initializer_list_object(
                    list,
                    object,
                    ClassOfRef(list_view.base_.facts.get().must().r#type.get().must()),
                    None,
                    false,
                    location,
                ));
            }
            return Ok(());
        }
        if constructor.is_none() && ty.unqualified_type().kind == SK::Class {
            let path = AddressPath {
                root: AddressPathRoot::Value,
                base: object,
                first_step: self.path_steps_.len(),
            };
            crate::compat::cpp_try!(self.aggregate_object(ty, &path, Some(list), false, location));
        } else if constructor.is_none() {
            crate::compat::cpp_try!(self.initialize_object(ty, object, list.upcast(), location));
        } else if list_view.elements.is_empty() {
            crate::compat::cpp_try!(self.value_initialize(
                ty,
                object,
                constructor,
                variant,
                location
            ));
        } else {
            crate::compat::cpp_try!(self.call_special(
                constructor.must(),
                variant,
                object,
                list_view.elements.as_nodes(),
                location,
                false,
            ));
        }
        Ok(())
    }
    pub(super) fn aggregate_class_item(
        &self,
        (cls, ty): (&'u ClassEntity, &'u Type),
        path: &AddressPath,
        (list, next): (InitListSource<'u>, &mut u32),
        location: u32,
        array_element: bool,
        default_member: Option<GraphRef<'u, VariableEntity>>,
    ) -> Result<(), EmissionFailure> {
        let element = list.get(*next);
        if element.is_none() && ty.cv & kAtomic != 0 {
            self.initialize_c_atomic_padding(ty, path)?;
        }
        if default_member.is_none() && IsAggregateClass(cls) {
            let unit = self.aggregate_members_.get() != usize::MAX
                && !self.counted_item_.get()
                && Self::needs_destruction(ty);
            self.counted_item_.set(false);
            let first = self.cleanups_.len();
            if let Some(braced) = element.and_then(Node::downcast::<BracedInitList>) {
                *next += 1;
                let mut inner = 0;
                crate::compat::cpp_try!(self.aggregate_class(
                    cls,
                    ty.cv,
                    path,
                    InitListSource::List(braced),
                    &mut inner,
                    location,
                ));
            } else if let Some(element) = element
                && InitializesSubaggregate(ty, element)
            {
                *next += 1;
                crate::compat::cpp_try!(self.materialize_member(
                    element,
                    path,
                    location,
                    Value::none(),
                ));
            } else if element.is_some() {
                crate::compat::cpp_try!(
                    self.aggregate_class(cls, ty.cv, path, list, next, location)
                );
            } else {
                let mut none = 0;
                crate::compat::cpp_try!(self.aggregate_class(
                    cls,
                    ty.cv,
                    path,
                    InitListSource::None,
                    &mut none,
                    location,
                ));
            }
            if unit {
                let address = crate::compat::cpp_try!(self.path_address(path));
                crate::compat::cpp_try!(self.member_made(ty, address, first));
            }
            return Ok(());
        }
        self.counted_item_.set(false);
        let tracked = self.aggregate_members_.get() != usize::MAX;
        let mut region = tracked
            && if let Some(default_member) = default_member {
                crate::compat::cpp_try!(self.default_member_may_throw(default_member))
            } else {
                crate::compat::cpp_try!(self.member_may_throw(cls, element))
            };
        if region
            && self.region_open_.get()
            && self.cleanups_.len() == self.region_depth_.get()
            && !self.stale_region_.get()
            && (self.open_serial_.get() > self.aggregate_serial_.get()
                || self.reopened_construction_.get())
        {
            region = false;
        }
        if region {
            crate::compat::cpp_try!(self.close_region());
            self.eager_pending_.set(false);
        }
        let object = crate::compat::cpp_try!(self.path_address(path));
        if region {
            crate::compat::cpp_try!(self.open_region(false, true));
            self.member_regions_
                .set(self.member_regions_.get() || self.region_open_.get());
        }
        let listed = element.and_then(Self::list_object);
        if let Some(default_member) = default_member {
            let default_member = default_member.get();
            crate::compat::cpp_try!(self.construct(
                ty,
                object,
                default_member.member_initializer.ref_node(),
                default_member.constructor.get(),
                EntryVariant::Complete,
                location,
            ));
        } else if element.is_none() {
            let mut throws = false;
            let temporaries = array_element
                && crate::compat::cpp_try!(
                    self.element_temporaries(cls.default_constructor.get(), Some(&mut throws))
                );
            if temporaries && throws {
                crate::compat::cpp_try!(self.before_throwing_call());
            }
            let scope = crate::compat::cpp_try!(self.begin_element_temporaries(temporaries, true));
            crate::compat::cpp_try!(self.value_initialize(
                ty,
                object,
                cls.default_constructor.get(),
                EntryVariant::Complete,
                location,
            ));
            crate::compat::cpp_try!(self.end_element_temporaries(&scope));
        } else if let Some(listed) = listed
            && element.is_some_and(|item| item.kind == ExprKind::BracedInit)
        {
            *next += 1;
            let extension = self.aggregate_extension_.get();
            crate::compat::cpp_try!(self.initializer_list_object(
                listed,
                object,
                Some(cls),
                extension,
                extension.is_none() && self.static_object_.get(),
                location,
            ));
        } else if let Some(braced) = element.and_then(Node::downcast::<BracedInitList>) {
            *next += 1;
            let selected = braced
                .get()
                .base_
                .facts
                .get()
                .and_then(|facts| facts.entity.get_as::<FunctionEntity>());
            crate::compat::cpp_try!(self.construct_braced_list(
                ty,
                object,
                braced,
                selected,
                EntryVariant::Complete,
                location,
            ));
        } else {
            *next += 1;
            crate::compat::cpp_try!(self.materialize_member(
                element.must(),
                path,
                location,
                object,
            ));
        }
        if tracked && Self::needs_destruction(ty) {
            let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
            cleanup.storage = object;
            cleanup.r#type = Some(ty);
            cleanup.unwind = kNoId;
            cleanup.shared_return = kNoId;
            cleanup.conditional = kNoId;
            cleanup.flag = kNoId;
            cleanup.member = true;
            crate::compat::cpp_try!(self.cleanups_.push(cleanup));
            if self.region_open_.get() {
                crate::compat::cpp_try!(self.close_region());
            }
        }
        Ok(())
    }
    #[inline(never)]
    pub fn aggregate_array(
        &self,
        ty: &'u Type,
        path: &AddressPath,
        item: Option<Node<'u, Expr>>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let element = ty.element_type().must();
        let mut literal = item.map(WithoutParentheses);
        let mut list = None;
        if let Some(braced) = literal.and_then(Node::downcast::<BracedInitList>) {
            list = Some(braced);
            if let Some(plan) = CInitializerOf(Some(braced.upcast())) {
                return self.c_initialize(plan, None, path, ty.cv, location, false);
            }
            let braced_ref = braced.get();
            let single = if braced_ref.elements.len() == 1 {
                braced_ref
                    .elements
                    .get(0)
                    .must()
                    .get()
                    .map(WithoutParentheses)
            } else {
                None
            };
            if let Some(single) = single
                && single.kind == ExprKind::Literal
                && IsCharacterArrayElement(element)
                && single.get().facts.get().must().r#type.get().must().kind == SK::Array
            {
                literal = Some(single);
                list = None;
            } else {
                literal = None;
            }
        }
        let mut zero_kind = IntegralKind::new(0, false, false, false);
        if let Some(list) = list
            && list.get().elements.is_empty()
            && (ty.cv | element.cv) & (kVolatile | kAtomic) == 0
            && IntegralKindOf(element, &mut zero_kind)
            && crate::compat::cpp_try!(self.lowering_.size_of(ty, location)) >= 32
        {
            let address = crate::compat::cpp_try!(self.path_address(path));
            crate::compat::cpp_try!(self.zero_object(ty, address, location));
            return Ok(());
        }
        let element_storage = crate::compat::cpp_try!(self.lowering_.storage_type(element));
        let Some(literal) = literal else {
            let mut next = 0;
            crate::compat::cpp_try!(self.aggregate_elements(
                ty,
                path,
                InitListSource::from_list(list),
                &mut next,
                location,
            ));
            return Ok(());
        };
        let Some(literal) = literal.downcast::<LiteralExpr>() else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"an array member initialized from an expression",
            ))
            .into());
        };
        let mut scratch = Vec::new();
        let units = crate::compat::cpp_try!(
            ReadStringCodeUnits(literal, &mut scratch, None).map_err(SymbolFailure::from)
        );
        if !units.has_units() {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"an array member initialized from an expression",
            ))
            .into());
        }
        for i in 0..ty.bound {
            if i >= units.size() as u64 && ty.bound - i > 8 {
                let base = crate::compat::cpp_try!(self.path_address(path));
                crate::compat::cpp_try!(self.emit_array_omission(ty, base, i, None, location));
                break;
            }
            crate::compat::cpp_try!(self.path_steps_.push(PathStep {
                kind: PathStepKind::Element,
                amount: i,
                element: element_storage,
                size: 0,
                untyped: false,
            }));
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.storage = crate::compat::cpp_try!(self.path_address(path));
            self.path_steps_.pop();
            Self::qualify(&mut place, element);
            let value = crate::compat::cpp_try!(self.integer(
                element_storage,
                if (i as usize) < units.size() {
                    units.unit(i as usize)
                } else {
                    0
                },
            ));
            crate::compat::cpp_try!(self.store(element_storage, &value, &place));
        }
        Ok(())
    }
    pub(super) fn aggregate_elements(
        &self,
        ty: &'u Type,
        path: &AddressPath,
        list: InitListSource<'u>,
        next: &mut u32,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let saved_members = self.aggregate_members_.get();
        let saved_regions = self.member_regions_.get();
        if self
            .element_count_
            .read_field(|parent| &parent.rows)
            .unwrap_or(false)
        {
            let address = crate::compat::cpp_try!(self.path_address(path));
            let (row_idx, row_count) = crate::compat::cpp_try!(self.begin_row(ty, address));
            let (result, final_row) =
                self.element_count_
                    .with_frame_out(row_count, || -> Result<(), EmissionFailure> {
                        let elem_ty = ty.element_type().must();
                        let step = crate::compat::cpp_try!(self.element_step(elem_ty, location));
                        for i in 0..ty.bound {
                            if *next >= list.len() && ty.bound - i > 8 {
                                let base = crate::compat::cpp_try!(self.path_address(path));
                                crate::compat::cpp_try!(
                                    self.emit_array_omission(ty, base, i, None, location)
                                );
                                break;
                            }
                            crate::compat::cpp_try!(self.path_steps_.push(step));
                            let at_index = self.path_steps_.len() - 1;
                            self.path_steps_.update_at(at_index, |updated| {
                                updated.amount = i;
                            });
                            crate::compat::cpp_try!(
                                self.aggregate_item_from(
                                    elem_ty, path, list, next, false, location
                                )
                            );
                            self.path_steps_.pop();
                        }
                        Ok(())
                    });
            crate::compat::cpp_try!(result);
            crate::compat::cpp_try!(self.end_row(&final_row, row_idx));
            return Ok(());
        }
        let mut counted = usize::MAX;
        let mut count_frame = None;
        let mut storage = Value::none();
        let list_expr = list.as_list().map(Node::upcast);
        if self.element_count_.is_null()
            && (self.aggregate_members_.get() != usize::MAX || path.root == AddressPathRoot::This)
            && crate::compat::cpp_try!(self.counts_elements(ty, list_expr))
        {
            storage = crate::compat::cpp_try!(self.path_address(path));
            let (index, mut count) = crate::compat::cpp_try!(self.push_counted(ty, storage, kNoId));
            counted = index;
            count.rows = ty.element_type().must().kind == SK::Array
                && list_expr.is_some()
                && crate::compat::cpp_try!(self.creates_temporaries(list_expr, None, false, None));
            count_frame = Some(count);
            self.aggregate_members_.set(usize::MAX);
        }
        let mut run_loop = || -> Result<(), EmissionFailure> {
            let elem_ty = ty.element_type().must();
            let mut innermost = elem_ty;
            while let Some(element) = innermost.array_element() {
                innermost = element;
            }
            let member = self.path_steps_.len() > path.first_step
                && self.path_steps_.last().must().kind == PathStepKind::Field;
            if member && !innermost.is_reference() && ClassOfRef(innermost).is_some() {
                let base = if counted != usize::MAX {
                    storage
                } else {
                    crate::compat::cpp_try!(self.path_address(path))
                };
                for i in 0..ty.bound {
                    if *next >= list.len() && ty.bound - i > 8 {
                        crate::compat::cpp_try!(
                            self.emit_array_omission(ty, base, i, None, location)
                        );
                        break;
                    }
                    let address = crate::compat::cpp_try!(
                        self.structured_element(base, elem_ty, i, location, false)
                    );
                    crate::compat::cpp_try!(self.structured_item_from(
                        elem_ty,
                        address,
                        (list, next),
                        location,
                        false,
                        true,
                    ));
                }
            } else {
                let step = crate::compat::cpp_try!(self.element_step(elem_ty, location));
                for i in 0..ty.bound {
                    if *next >= list.len() && ty.bound - i > 8 {
                        let base = crate::compat::cpp_try!(self.path_address(path));
                        crate::compat::cpp_try!(
                            self.emit_array_omission(ty, base, i, None, location)
                        );
                        break;
                    }
                    crate::compat::cpp_try!(self.path_steps_.push(step));
                    let at_index = self.path_steps_.len() - 1;
                    self.path_steps_.update_at(at_index, |updated| {
                        updated.amount = i;
                    });
                    crate::compat::cpp_try!(
                        self.aggregate_item_from(elem_ty, path, list, next, false, location)
                    );
                    self.path_steps_.pop();
                }
            }
            Ok(())
        };
        if let Some(count) = count_frame {
            crate::compat::cpp_try!(self.element_count_.with_frame(count, run_loop));
        } else {
            crate::compat::cpp_try!(run_loop());
        }
        if counted == usize::MAX {
            return Ok(());
        }
        self.aggregate_members_.set(saved_members);
        self.member_regions_.set(saved_regions);
        crate::compat::cpp_try!(self.end_counted(counted));
        if self.aggregate_members_.get() != usize::MAX {
            let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
            cleanup.storage = storage;
            cleanup.r#type = Some(ty);
            cleanup.unwind = kNoId;
            cleanup.shared_return = kNoId;
            cleanup.conditional = kNoId;
            cleanup.member = true;
            crate::compat::cpp_try!(self.cleanups_.push(cleanup));
        }
        Ok(())
    }
    #[inline(never)]
    pub fn aggregate_object(
        &self,
        ty: &'u Type,
        path: &AddressPath,
        list: Option<Node<'u, BracedInitList>>,
        root_address: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let entity = ClassOfRef(ty).must();
        if list.is_none_or(|list| {
            let list = list.get();
            list.elements.is_empty() && list.result_source.is_null()
        }) && !crate::compat::cpp_try!(Self::aggregate_needs_initialization(entity))
        {
            return Ok(());
        }
        if root_address {
            crate::compat::cpp_try!(self.path_address(path));
        }
        let saved_members = self.aggregate_members_.get();
        let saved_regions = self.member_regions_.get();
        let saved_landing = self.member_landing_.get();
        let saved_serial = self.aggregate_serial_.get();
        let list_expr = list.map(Node::upcast);
        let mut tracking = root_address
            && !self.static_initializer_.get()
            && (crate::compat::cpp_try!(self.may_throw(list_expr))
                || crate::compat::cpp_try!(self.omitted_may_throw(entity, 0)));
        if !tracking
            && (path.root == AddressPathRoot::This
                || (path.root == AddressPathRoot::Value && !self.static_initializer_.get()))
        {
            let hidden = self.hidden_eh_.get();
            self.hidden_eh_.set(false);
            tracking = crate::compat::cpp_try!(self.may_throw(list_expr))
                || crate::compat::cpp_try!(self.omitted_may_throw(entity, 0));
            self.hidden_eh_.set(hidden);
        }
        let mut aside = Vec::new();
        let aside_at = self.tracked_.get().floor;
        if tracking
            && self.tracked_.get().active
            && self.aggregate_members_.get() == usize::MAX
            && self.cleanups_.len() > aside_at
        {
            let mut temporaries = true;
            let mut i = aside_at;
            while i < self.cleanups_.len() && temporaries {
                let cleanup = self.cleanups_.at(i);
                temporaries = cleanup.temporary && cleanup.guarded;
                i += 1;
            }
            if temporaries {
                crate::compat::cpp_try!(self.cleanups_.assign_tail_to(aside_at, &mut aside));
                self.cleanups_.truncate(aside_at);
            }
        }
        if tracking {
            if path.root == AddressPathRoot::Value
                && self.full_expression_.get()
                && !self.region_open_.get()
                && self.explicit_regions_.get() == 0
            {
                crate::compat::cpp_try!(self.open_region(true, true));
                crate::compat::cpp_try!(self.close_region());
            }
            if self.tracked_.get().active && self.full_expression_.get() {
                let mut value = self.tracked_.get();
                value.construction = true;
                self.tracked_.set(value);
            }
            self.aggregate_members_.set(self.cleanups_.len());
            self.member_regions_.set(false);
            self.member_landing_.set(false);
            self.aggregate_serial_.set(self.regions_opened_.get());
        }
        let mut next = 0;
        if path.root == AddressPathRoot::Value && path.first_step == self.path_steps_.len() {
            crate::compat::cpp_try!(
                self.structured_class(entity, ty.cv, path.base, list, &mut next, location)
            );
        } else {
            crate::compat::cpp_try!(self.aggregate_class(
                entity,
                ty.cv,
                path,
                InitListSource::from_list(list),
                &mut next,
                location,
            ));
        }
        if tracking {
            if self.member_landing_.get() && path.root == AddressPathRoot::Storage {
                let stored = crate::compat::cpp_try!(self.path_address(&AddressPath {
                    root: path.root,
                    base: path.base,
                    first_step: self.path_steps_.len(),
                }));
                self.completion_address_.set(stored);
            }
            if self.member_regions_.get() || self.cleanups_.len() > self.aggregate_members_.get() {
                crate::compat::cpp_try!(self.close_region());
            }
            self.drop_member_cleanups(self.aggregate_members_.get());
        }
        if !aside.is_empty() {
            crate::compat::cpp_try!(self.cleanups_.insert_copy(&aside));
            self.cleanups_.rotate_right_tail(aside_at, aside.len());
            for i in aside_at..self.cleanups_.len() {
                self.cleanups_.update_at(i, |cleanup| {
                    cleanup.unwind = kNoId;
                    cleanup.shared_return = kNoId;
                    cleanup.conditional = kNoId;
                    cleanup.eh_marked = 0;
                    cleanup.eh_unmarked = 0;
                });
            }
        }
        self.aggregate_members_.set(saved_members);
        self.member_regions_.set(saved_regions);
        self.member_landing_.set(saved_landing);
        self.aggregate_serial_.set(saved_serial);
        Ok(())
    }
    #[inline(never)]
    pub fn aggregate_array_object(
        &self,
        ty: &'u Type,
        place: &Place,
        list: Option<Node<'u, BracedInitList>>,
        variable: Option<&'u VariableEntity>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let list_expr = list.map(Node::upcast);
        if let Some(plan) = CInitializerOf(list_expr) {
            let path = AddressPath {
                root: AddressPathRoot::Storage,
                base: place.storage,
                first_step: self.path_steps_.len(),
            };
            return self.c_initialize(plan, None, &path, ty.cv, location, false);
        }
        let base = crate::compat::cpp_try!(self.address_of(place));
        let element = ty.element_type().must();
        let entity = if element.kind == SK::Array {
            None
        } else {
            ClassOfRef(element)
        };
        let (counted, mut count_frame) =
            if crate::compat::cpp_try!(self.counts_elements(ty, list_expr)) {
                let (index, count) =
                    crate::compat::cpp_try!(self.push_counted(ty, place.storage, kNoId));
                (index, Some(count))
            } else {
                (usize::MAX, None)
            };
        if let Some(count) = count_frame.as_mut() {
            count.rows = element.kind == SK::Array
                && crate::compat::cpp_try!(self.creates_temporaries(list_expr, None, false, None));
        }
        let saved_members = self.aggregate_members_.get();
        let saved_regions = self.member_regions_.get();
        self.aggregate_members_.set(usize::MAX);
        let entity_ptr = variable.map_or(ptr::null(), |v| ptr::from_ref(&v.base));
        let run_body = || -> Result<(), EmissionFailure> {
            if entity.is_none()
                || !IsAggregateClass(entity.must())
                || !crate::compat::cpp_try!(self.helper_eligible(
                    entity.must(),
                    element,
                    list,
                    ty.bound,
                ))
                || crate::compat::cpp_try!(self.mentions(list_expr, entity_ptr))
            {
                let mut next = 0;
                crate::compat::cpp_try!(self.structured_item_from(
                    ty,
                    base,
                    (InitListSource::Single(list_expr), &mut next),
                    location,
                    false,
                    false,
                ));
            } else {
                let entity = entity.must();
                let list_node = list.must();
                let mut next = 0;
                for i in 0..ty.bound {
                    let first = self.cleanups_.len();
                    let object = crate::compat::cpp_try!(
                        self.structured_element(base, element, i, location, false)
                    );
                    let item = list_node.get().elements.get(next).and_then(OptChild::get);
                    let call_res = self.element_count_.with_cleared(|| {
                        if let Some(braced) = item.and_then(Node::downcast::<BracedInitList>) {
                            next += 1;
                            let mut inner = 0;
                            self.aggregate_helper_call(
                                entity,
                                u32::MAX,
                                object,
                                (Some(braced), &mut inner),
                                location,
                                0,
                            )
                        } else {
                            self.aggregate_helper_call(
                                entity,
                                u32::MAX,
                                object,
                                (
                                    if item.is_some() {
                                        Some(list_node)
                                    } else {
                                        None
                                    },
                                    &mut next,
                                ),
                                location,
                                0,
                            )
                        }
                    });
                    crate::compat::cpp_try!(call_res);
                    if counted != usize::MAX {
                        crate::compat::cpp_try!(self.element_made(first));
                    }
                }
            }
            Ok(())
        };
        let body_res = if let Some(count) = count_frame {
            self.element_count_.with_frame(count, run_body)
        } else {
            self.element_count_.with_cleared(run_body)
        };
        crate::compat::cpp_try!(body_res);
        self.aggregate_members_.set(saved_members);
        self.member_regions_.set(saved_regions);
        if counted != usize::MAX {
            crate::compat::cpp_try!(self.end_counted(counted));
        }
        Ok(())
    }
    #[inline(never)]
    pub fn structured_element(
        &self,
        array: Value,
        element: &'u Type,
        index: u64,
        location: u32,
        field: bool,
    ) -> Result<Value, EmissionFailure> {
        let object = element.kind == SK::Array || ClassOfRef(element).is_some();
        if field && !object {
            let offset = crate::compat::cpp_try!(self.integer(IrType::scalar(IrKind::I64), index));
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(element));
            return Ok(crate::compat::cpp_try!(self.index(
                storage,
                IPK_ARRAY_ELEMENT.0,
                array,
                &offset,
            ))
            .value);
        }
        if index == 0 {
            return Ok(array);
        }
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
        let offset = crate::compat::cpp_try!(
            self.integer(IrType::scalar(IrKind::I64), index.wrapping_mul(size))
        );
        Ok(crate::compat::cpp_try!(self.index(
            IrType::scalar(IrKind::I8),
            if object {
                IPK_NONE.0
            } else {
                IPK_ARRAY_ELEMENT.0
            },
            array,
            &offset,
        ))
        .value)
    }
    #[inline(never)]
    pub fn structured_class(
        &self,
        entity: &'u ClassEntity,
        cv: u8,
        object: Value,
        list: Option<Node<'u, BracedInitList>>,
        next: &mut u32,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        self.structured_class_from(
            entity,
            cv,
            object,
            InitListSource::from_list(list),
            next,
            location,
        )
    }
    pub(super) fn structured_class_from(
        &self,
        entity: &'u ClassEntity,
        cv: u8,
        object: Value,
        list: InitListSource<'u>,
        next: &mut u32,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let list_node = list.as_list();
        if entity.members_initialized.get()
            || !entity.bases.is_null()
            || list_node.is_some_and(|list| {
                !list.get().result_source.is_null() || CInitializerOf(Some(list.upcast())).is_some()
            })
        {
            let path = AddressPath {
                root: AddressPathRoot::Value,
                base: object,
                first_step: self.path_steps_.len(),
            };
            return self.aggregate_class(entity, cv, &path, list, next, location);
        }
        self.bit_unit_.set(0);
        self.bit_high_.set(0);
        let saved_limit = self.bit_limit_.get();
        self.bit_limit_.set(u64::MAX);
        let selected = if entity.key.get() == TokenKind::KW_UNION {
            ListUnionMemberRef(entity, list_node, *next)
        } else {
            None
        };
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            let variable = member.variable.handle().must().cast::<VariableEntity>();
            if (variable.get().base.name.is_null() && member.bit_field.get())
                || selected.is_some_and(|sel| !ptr::eq(member, sel))
            {
                next_member = member.next.get();
                continue;
            }
            if member.bit_field.get() {
                let element = if *next < list.len() {
                    let element = list.get(*next);
                    *next += 1;
                    element
                } else {
                    None
                };
                let element = element.and_then(BitFieldInitializer);
                let path = AddressPath {
                    root: AddressPathRoot::Value,
                    base: object,
                    first_step: self.path_steps_.len(),
                };
                crate::compat::cpp_try!(self.initialize_bit_field(
                    (member, variable.get()),
                    &path,
                    element,
                    false,
                    location,
                    cv,
                ));
                self.bit_high_.set(crate::compat::cpp_try!(
                    self.member_end_bits(member, location)
                ));
                if entity.key.get() == TokenKind::KW_UNION {
                    break;
                }
                next_member = member.next.get();
                continue;
            }
            self.bit_unit_.set(0);
            let ty = crate::compat::cpp_try!(
                self.lowering_
                    .unit_graph()
                    .types
                    .qualified(variable.get().base.r#type.get().must(), cv & kVolatile)
            );
            let cls = if ty.is_reference() {
                None
            } else {
                ClassOfRef(ty)
            };
            let element = list.get(*next);
            if let Some(cls) = cls
                && !IsAggregateClass(cls)
                && self.aggregate_members_.get() != usize::MAX
                && crate::compat::cpp_try!(self.member_may_throw(cls, element))
                && !(self.region_open_.get()
                    && self.cleanups_.len() == self.region_depth_.get()
                    && !self.stale_region_.get()
                    && (self.open_serial_.get() > self.aggregate_serial_.get()
                        || self.reopened_construction_.get()))
            {
                crate::compat::cpp_try!(self.close_region());
                self.eager_pending_.set(false);
            }
            let offset =
                crate::compat::cpp_try!(self.lowering_.member_offset(variable.get(), location));
            let address = crate::compat::cpp_try!(self.field_address(object, offset));
            if Self::through_union(variable, Some(entity)) {
                crate::compat::cpp_try!(self.mark_untyped(address));
            }
            {
                let _overlap = OverlapScope::new(&self.overlapping_empty_, Some(member));
                crate::compat::cpp_try!(self.structured_item_from(
                    ty,
                    address,
                    (list, next),
                    location,
                    true,
                    false
                ));
                self.bit_unit_.set(0);
                self.bit_high_.set(crate::compat::cpp_try!(
                    self.member_end_bits(member, location)
                ));
                if entity.key.get() == TokenKind::KW_UNION {
                    break;
                }
            }
            next_member = member.next.get();
        }
        self.bit_unit_.set(0);
        self.bit_limit_.set(saved_limit);
        Ok(())
    }
    #[inline(never)]
    pub fn structured_item(
        &self,
        ty: &'u Type,
        address: Value,
        (list, next): (Option<Node<'u, BracedInitList>>, &mut u32),
        location: u32,
        field: bool,
        array_element: bool,
    ) -> Result<(), EmissionFailure> {
        self.structured_item_from(
            ty,
            address,
            (InitListSource::from_list(list), next),
            location,
            field,
            array_element,
        )
    }
    #[inline(never)]
    pub(in super::super) fn structured_single_item(
        &self,
        ty: &'u Type,
        address: Value,
        element: Node<'u, Expr>,
        location: u32,
        field: bool,
        array_element: bool,
    ) -> Result<(), EmissionFailure> {
        let mut next = 0;
        self.structured_item_from(
            ty,
            address,
            (InitListSource::Single(Some(element)), &mut next),
            location,
            field,
            array_element,
        )
    }
    pub(super) fn structured_item_from(
        &self,
        ty: &'u Type,
        address: Value,
        (list, next): (InitListSource<'u>, &mut u32),
        location: u32,
        field: bool,
        array_element: bool,
    ) -> Result<(), EmissionFailure> {
        if !self.element_count_.is_null() && ty.kind != SK::Array {
            let first = self.cleanups_.len();
            let cls = if ty.is_reference() {
                None
            } else {
                ClassOfRef(ty)
            };
            let stored = if cls.is_some_and(IsAggregateClass) {
                first
            } else {
                usize::MAX
            };
            self.aggregate_members_.set(stored);
            self.member_regions_.set(false);
            self.counted_item_.set(true);
            let result = self.element_count_.with_cleared(|| {
                self.structured_item_from(ty, address, (list, next), location, field, array_element)
            });
            crate::compat::cpp_try!(result);
            self.counted_item_.set(false);
            crate::compat::cpp_try!(self.element_made(first));
            self.aggregate_members_.set(usize::MAX);
            self.member_regions_.set(false);
            return Ok(());
        }
        let mut element = list.get(*next);
        if ty.kind == SK::Array {
            let is_rows = self
                .element_count_
                .read_field(|parent| &parent.rows)
                .unwrap_or(false);
            let mut body = || -> Result<(), EmissionFailure> {
                if let Some(expression) = element
                    && (expression.is::<BracedInitList>()
                        || InitializesSubaggregate(ty, expression))
                {
                    *next += 1;
                    let own = if let Some(braced) = expression.downcast::<BracedInitList>() {
                        InitListSource::List(braced)
                    } else {
                        InitListSource::Single(Some(expression))
                    };
                    let mut inner = 0;
                    self.structured_array(ty, address, own, &mut inner, location, field)
                } else {
                    self.structured_array(
                        ty,
                        address,
                        if element.is_some() {
                            list
                        } else {
                            InitListSource::None
                        },
                        next,
                        location,
                        field,
                    )
                }
            };
            if is_rows {
                let (counted, row) = crate::compat::cpp_try!(self.begin_row(ty, address));
                let (result, final_row) = self.element_count_.with_frame_out(row, body);
                crate::compat::cpp_try!(result);
                crate::compat::cpp_try!(self.end_row(&final_row, counted));
            } else {
                crate::compat::cpp_try!(body());
            }
            return Ok(());
        }
        let cls = if ty.is_reference() {
            None
        } else {
            ClassOfRef(ty)
        };
        if let Some(cls) = cls
            && IsAggregateClass(cls)
        {
            let unit = self.aggregate_members_.get() != usize::MAX
                && !self.counted_item_.get()
                && Self::needs_destruction(ty);
            self.counted_item_.set(false);
            let first = self.cleanups_.len();
            if let Some(braced) = element.and_then(Node::downcast::<BracedInitList>) {
                *next += 1;
                let mut inner = 0;
                crate::compat::cpp_try!(self.structured_class_from(
                    cls,
                    ty.cv,
                    address,
                    InitListSource::List(braced),
                    &mut inner,
                    location,
                ));
            } else if let Some(elem) = element
                && InitializesSubaggregate(ty, elem)
            {
                *next += 1;
                crate::compat::cpp_try!(self.materialize_member(
                    elem,
                    &AddressPath {
                        root: AddressPathRoot::Value,
                        base: address,
                        first_step: self.path_steps_.len(),
                    },
                    location,
                    Value::none(),
                ));
            } else {
                crate::compat::cpp_try!(self.structured_class_from(
                    cls,
                    ty.cv,
                    address,
                    if element.is_some() {
                        list
                    } else {
                        InitListSource::None
                    },
                    next,
                    location,
                ));
            }
            if unit {
                crate::compat::cpp_try!(self.member_made(ty, address, first));
            }
            return Ok(());
        }
        if let Some(cls) = cls {
            crate::compat::cpp_try!(self.aggregate_class_item(
                (cls, ty),
                &AddressPath {
                    root: AddressPathRoot::Value,
                    base: address,
                    first_step: self.path_steps_.len(),
                },
                (list, next),
                location,
                array_element,
                None,
            ));
            return Ok(());
        }
        if element.is_some() {
            *next += 1;
        }
        let lanes = VectorLanes(ty, element);
        if let Some(elem) = element {
            if ty.is_reference() {
                element = Some(Self::reference_initializer(elem));
            } else if let Some(inner) = elem.downcast::<BracedInitList>() {
                element = inner.get().elements.get(0).and_then(OptChild::get);
            }
        }
        let storage = if ty.is_reference() {
            self.program_.pointer_type()
        } else {
            crate::compat::cpp_try!(self.lowering_.storage_type(ty))
        };
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = address;
        Self::qualify(&mut place, ty);
        let value = if ty.is_reference() {
            let Some(elem) = element else {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"a reference member without an initializer",
                ))
                .into());
            };
            let value = if let Some(owner) = self.aggregate_extension_.get() {
                crate::compat::cpp_try!(self.bind_extended(elem, ty, Some(owner)))
            } else {
                crate::compat::cpp_try!(self.bind_reference(
                    elem,
                    ty,
                    ConversionContext::Initialization,
                    self.static_object_.get(),
                ))
            };
            RValue {
                value,
                r#type: storage,
            }
        } else if let Some(lanes) = lanes {
            crate::compat::cpp_try!(self.vector_list(ty, lanes))
        } else if let Some(elem) = element {
            if array_element {
                let operand =
                    crate::compat::cpp_try!(self.operand(elem, ConversionContext::ArrayElement));
                crate::compat::cpp_try!(self.fit(&operand, ty))
            } else {
                let operand = crate::compat::cpp_try!(self.member_operand(elem));
                crate::compat::cpp_try!(self.fit(&operand, ty))
            }
        } else {
            crate::compat::cpp_try!(self.zero_value(ty))
        };
        crate::compat::cpp_try!(self.store(storage, &value, &place));
        Ok(())
    }
    pub(super) fn structured_array(
        &self,
        ty: &'u Type,
        address: Value,
        list: InitListSource<'u>,
        next: &mut u32,
        location: u32,
        field: bool,
    ) -> Result<(), EmissionFailure> {
        if let Some(plan) = CInitializerOf(list.as_list().map(Node::upcast)) {
            let path = AddressPath {
                root: AddressPathRoot::Value,
                base: address,
                first_step: self.path_steps_.len(),
            };
            self.c_initialize(plan, None, &path, ty.cv, location, false)?;
            *next = list.len();
            return Ok(());
        }
        let element = ty.element_type().must();
        let first = list.get(*next).map(WithoutParentheses);
        if let Some(first) = first
            && let Some(literal) = first.downcast::<LiteralExpr>()
            && first.get().facts.get().must().r#type.get().must().kind == SK::Array
            && (element.kind == SK::Fundamental
                || element.unqualified_type().kind == SK::Fundamental)
        {
            *next += 1;
            let mut scratch = Vec::new();
            let units = crate::compat::cpp_try!(
                ReadStringCodeUnits(literal, &mut scratch, None).map_err(SymbolFailure::from)
            );
            if !units.has_units() {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"an invalid string literal",
                ))
                .into());
            }
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(element));
            for i in 0..ty.bound {
                if i >= units.size() as u64 && ty.bound - i > 8 {
                    crate::compat::cpp_try!(
                        self.emit_array_omission(ty, address, i, None, location)
                    );
                    break;
                }
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = crate::compat::cpp_try!(
                    self.structured_element(address, element, i, location, field)
                );
                Self::qualify(&mut place, element);
                let value = crate::compat::cpp_try!(self.integer(
                    storage,
                    if (i as usize) < units.size() {
                        units.unit(i as usize)
                    } else {
                        0
                    },
                ));
                crate::compat::cpp_try!(self.store(storage, &value, &place));
            }
            return Ok(());
        }
        for i in 0..ty.bound {
            if *next >= list.len() && ty.bound - i > 8 {
                crate::compat::cpp_try!(self.emit_array_omission(ty, address, i, None, location));
                break;
            }
            let object = crate::compat::cpp_try!(
                self.structured_element(address, element, i, location, field)
            );
            crate::compat::cpp_try!(self.structured_item_from(
                element,
                object,
                (list, next),
                location,
                false,
                true
            ));
        }
        Ok(())
    }
}
impl<'p, 'a, 'u> ArrayTailWork<'p, 'a, 'u> {
    pub(in super::super) fn lower(&self) -> FunctionLowering<'p, 'a, 'u> {
        self.lower
    }
    pub(in super::super) fn source_element(&self) -> &'u Type {
        self.source_element
    }
    pub(in super::super) fn tail(&self) -> &'u Type {
        self.tail
    }
    pub(in super::super) fn tail_bound(&self) -> u64 {
        self.tail.bound
    }
    pub(in super::super) fn address(&self) -> Value {
        self.address
    }
    pub(in super::super) fn bytes(&self) -> u64 {
        self.count.wrapping_mul(self.size)
    }
    pub(in super::super) fn zero_value_initialized(&self) -> bool {
        ProgramLowering::zero_value_initialized(self.source_element, 0)
    }
    pub(in super::super) fn zero_member_pointers(&self) -> Result<(), EmissionFailure> {
        self.lower
            .null_data_member_pointers(self.tail, self.address, 0, true)
    }
    pub(in super::super) fn loop_element_size(&self) -> Result<u64, EmissionFailure> {
        self.lower
            .lowering_
            .size_of(self.tail.element_type().must(), self.location)
            .map_err(Into::into)
    }
    pub(in super::super) fn emit_omitted_item(
        &self,
        offset: &RValue,
    ) -> Result<(), EmissionFailure> {
        let address = cpp_try!(self.lower.index(
            IrType::scalar(IrKind::I8),
            IPK_ARRAY_ELEMENT.0,
            self.address,
            offset,
        ))
        .value;
        let mut none = 0;
        self.lower.structured_item(
            self.tail.element_type().must(),
            address,
            (None, &mut none),
            self.location,
            false,
            true,
        )
    }
    pub(in super::super) fn record_zeroed(&self) -> Result<(), EmissionFailure> {
        if !self.lower.element_count_.is_null() {
            self.lower.elements_made(self.leaf_count())
        } else {
            Ok(())
        }
    }
    pub(in super::super) fn emit_with_count_scope(&self) -> Result<(), EmissionFailure> {
        let lower = self.lower;
        let saved_members = lower.aggregate_members_.get();
        let saved_regions = lower.member_regions_.get();
        if lower.element_count_.is_null()
            && lower.aggregate_members_.get() != usize::MAX
            && !lower.static_initializer_.get()
            && FunctionLowering::needs_destruction(self.tail)
        {
            let (counted, count) = cpp_try!(lower.push_counted(self.tail, self.address, kNoId));
            lower.aggregate_members_.set(usize::MAX);
            let result = lower
                .element_count_
                .with_frame(count, || self.emit_tail_body());
            cpp_try!(result);
            lower.aggregate_members_.set(saved_members);
            lower.member_regions_.set(saved_regions);
            cpp_try!(lower.end_counted(counted));
            let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
            cleanup.storage = self.address;
            cleanup.r#type = Some(self.tail);
            cleanup.unwind = kNoId;
            cleanup.shared_return = kNoId;
            cleanup.conditional = kNoId;
            cleanup.member = true;
            cpp_try!(lower.cleanups_.push(cleanup));
            return Ok(());
        }
        self.emit_tail_body()
    }
    pub(in super::super) fn emit_with_repetition_scope(&self) -> Result<(), EmissionFailure> {
        if self.lower.element_count_.is_null() {
            return self.emit_loop();
        }
        let (made, repeated) = self
            .lower
            .element_count_
            .with_top_mut(|count| {
                let made = count.made;
                let repeated = count.repeated;
                count.repeated = true;
                (made, repeated)
            })
            .must();
        cpp_try!(self.emit_loop());
        let added = if repeated { 0 } else { self.leaf_count() };
        self.lower.element_count_.with_top_mut(|count| {
            count.repeated = repeated;
            count.made = made.wrapping_add(added);
        });
        Ok(())
    }
}
