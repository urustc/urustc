use super::*;
impl<'a> Analyzer<'a> {
    #[cold]
    #[inline(never)]
    pub(super) fn implicit_sequence_synthetic(
        &self,
        ty: &'a Type,
        category: ValueCategory,
        parameter: &'a Type,
        out: &mut ConversionDraft<'a>,
        c_overload: bool,
    ) -> Result<bool, AnalyzerFailure> {
        if IsVoid(ty) {
            return Ok(false);
        }
        let operand = Operand {
            r#type: Some(ty),
            category,
            flags: 0,
        };
        if c_overload {
            return self.conversions().c_overload(&operand, parameter, out);
        }
        if crate::compat::cpp_try!(self.conversions().implicit(&operand, parameter, false, out)) {
            return Ok(true);
        }
        if self.standard_only_.get() {
            return Ok(false);
        }
        let direct = self.direct_class_.get().is_some_and(|direct_class| {
            parameter.is_reference()
                && ptr::eq(
                    req(parameter.element_type()).unqualified_type(),
                    direct_class.base.r#type.ptr(),
                )
        });
        let mut view = DraftVal::<'a, ExprFacts>::zeroed();
        view.set_link_ref(|f| &f.r#type, Some(ty));
        view.set_category(category);
        Ok(
            crate::compat::cpp_try!(self.user_conversion(view.as_view(), parameter, out, direct))
                || out.ambiguous,
        )
    }
    pub(in super::super) fn function_template_order(
        &self,
        first: &'a FunctionEntity,
        second: &'a FunctionEntity,
        arguments: u32,
        form: Ordering,
    ) -> Result<i32, AnalyzerFailure> {
        let forward =
            crate::compat::cpp_try!(self.at_least_as_specialized(first, second, arguments, form));
        let backward =
            crate::compat::cpp_try!(self.at_least_as_specialized(second, first, arguments, form));
        if forward != backward {
            return Ok(if forward { 1 } else { -1 });
        }
        if !forward {
            return Ok(0);
        }
        let references =
            crate::compat::cpp_try!(self.reference_ordering(first, second, arguments, form));
        if references != 0 {
            return Ok(references);
        }
        if Self::trailing_pack_unused(second, first, arguments) {
            return Ok(1);
        }
        if Self::trailing_pack_unused(first, second, arguments) {
            return Ok(-1);
        }
        if self.cxx20_.get() {
            let first_subsumes = crate::compat::cpp_try!(
                self.function_constraints_subsume(Some(first), Some(second))
            );
            let second_subsumes = crate::compat::cpp_try!(
                self.function_constraints_subsume(Some(second), Some(first))
            );
            if first_subsumes != second_subsumes {
                return Ok(if first_subsumes { 1 } else { -1 });
            }
        }
        Ok(0)
    }
    pub(in super::super) fn elided_direct_sequence(
        &self,
        candidate: &Candidate<'a>,
    ) -> Option<&'a Conversion> {
        if !self.eliding_direct_.get() {
            return None;
        }
        let direct_class = self.direct_class_.get()?;
        let function = candidate.function?;
        let fn_owner = function.base.owner.get();
        let direct_scope = direct_class.scope.get();
        if fn_owner.map(ptr::from_ref) != direct_scope.map(ptr::from_ref)
            || (function.copy_kind.get() != CopyKind::CopyConstructor
                && function.copy_kind.get() != CopyKind::MoveConstructor)
        {
            return None;
        }
        let sequence = self.sequences_.at(candidate.first as usize);
        let converter = sequence.constructor?;
        if converter.constructor.get() {
            return None;
        }
        let argument = sequence.argument?;
        let result = req(req(converter.base.r#type.get())
            .canonical_type()
            .element_type());
        if !result.is_reference() && ClassOfRef(result).is_some_and(|c| ptr::eq(c, direct_class)) {
            Some(argument)
        } else {
            None
        }
    }
    #[inline(never)]
    pub(in super::super) fn compare_candidates(
        &self,
        left: &Candidate<'a>,
        right: &Candidate<'a>,
        count: u32,
        object: bool,
    ) -> Result<i32, AnalyzerFailure> {
        if left.incompatible_pointer || right.incompatible_pointer {
            if left.incompatible_pointer != right.incompatible_pointer {
                return Ok(if left.incompatible_pointer { -1 } else { 1 });
            }
            let mut compatible_better = false;
            let mut compatible_worse = false;
            for i in 0..count {
                let left_incompat = self.sequences_.at(left.first.wrapping_add(i) as usize).rank
                    == ConversionRank::CIncompatiblePointer;
                let right_incompat = self
                    .sequences_
                    .at(right.first.wrapping_add(i) as usize)
                    .rank
                    == ConversionRank::CIncompatiblePointer;
                compatible_better |= !left_incompat && right_incompat;
                compatible_worse |= left_incompat && !right_incompat;
            }
            if compatible_better || compatible_worse {
                return Ok(i32::from(compatible_better) - i32::from(compatible_worse));
            }
        }
        let mut better = false;
        let mut worse = false;
        let ac = if count == 1 && !object {
            self.elided_direct_sequence(left)
        } else {
            None
        };
        let bc = if count == 1 && !object {
            self.elided_direct_sequence(right)
        } else {
            None
        };
        for i in 0..count {
            if i == 0 && object {
                let lf = req(left.function);
                let rf = req(right.function);
                if (lf.is_static.get() && !lf.explicit_object().get())
                    || (rf.is_static.get() && !rf.explicit_object().get())
                    || !lf.member.get()
                    || !rf.member.get()
                {
                    continue;
                }
            }
            let l = match ac {
                None => self.sequences_.at(left.first.wrapping_add(i) as usize),
                Some(ac) => ac.to_draft(),
            };
            let r = match bc {
                None => self.sequences_.at(right.first.wrapping_add(i) as usize),
                Some(bc) => bc.to_draft(),
            };
            let order = crate::compat::cpp_try!(self.conversions().compare(&l, &r));
            better = better || order > 0;
            worse = worse || order < 0;
        }
        if better && !worse {
            return Ok(1);
        }
        if worse && !better {
            return Ok(-1);
        }
        if !better && !worse && (ac.is_some() || bc.is_some()) {
            if ac.is_none() != bc.is_none() {
                return Ok(if ac.is_none() { 1 } else { -1 });
            }
            let lf = req(left.function);
            let rf = req(right.function);
            if self
                .sequences_
                .at(left.first as usize)
                .constructor
                .map(ArenaNode::as_ptr)
                == self
                    .sequences_
                    .at(right.first as usize)
                    .constructor
                    .map(ArenaNode::as_ptr)
                && lf.copy_kind.get() != rf.copy_kind.get()
            {
                return Ok(if lf.copy_kind.get() == CopyKind::MoveConstructor {
                    1
                } else {
                    -1
                });
            }
        }
        if !better
            && !worse
            && self.cxx20_.get()
            && !left.from_template
            && !right.from_template
            && let Some(lf) = left.function
            && let Some(rf) = right.function
            && lf.signature.ptr() == rf.signature.ptr()
        {
            let forward = crate::compat::cpp_try!(
                self.function_constraints_subsume(Some(lf.as_ref()), Some(rf.as_ref()))
            );
            let backward = crate::compat::cpp_try!(
                self.function_constraints_subsume(Some(rf.as_ref()), Some(lf.as_ref()))
            );
            if forward != backward {
                return Ok(if forward { 1 } else { -1 });
            }
        }
        if !better && !worse && left.from_template != right.from_template {
            return Ok(if left.from_template { -1 } else { 1 });
        }
        if !better
            && !worse
            && left.from_template
            && let Some(l_primary) = req(left.function).as_ref().primary.get()
            && let Some(r_primary) = req(right.function).as_ref().primary.get()
            && !ptr::eq(l_primary, r_primary)
        {
            let arguments = count.wrapping_sub(u32::from(object));
            let form = if object {
                Ordering::Call
            } else {
                Ordering::CallInserting
            };
            let order = self.function_template_order(l_primary, r_primary, arguments, form)?;
            if order != 0 {
                return Ok(order);
            }
            let ak = req(l_primary.templ.get()).deduction_guide.get();
            let bk = req(r_primary.templ.get()).deduction_guide.get();
            if ak != DeductionGuideKind::None && bk != DeductionGuideKind::None && ak != bk {
                if ak == DeductionGuideKind::Declared || bk == DeductionGuideKind::Declared {
                    return Ok(if ak == DeductionGuideKind::Declared {
                        1
                    } else {
                        -1
                    });
                }
                if ak == DeductionGuideKind::Copy || bk == DeductionGuideKind::Copy {
                    return Ok(if ak == DeductionGuideKind::Copy {
                        1
                    } else {
                        -1
                    });
                }
                return Ok(if ak == DeductionGuideKind::Constructor {
                    1
                } else {
                    -1
                });
            }
        }
        if !better
            && !worse
            && !object
            && let Some(af) = left.function
            && let Some(bf) = right.function
            && af.constructor.get()
            && bf.constructor.get()
        {
            let at = req(af.base.r#type.get()).canonical_type();
            let bt = req(bf.base.r#type.get()).canonical_type();
            let mut same = count <= at.param_count() && count <= bt.param_count();
            if same {
                let at_params = at.param_list();
                let bt_params = bt.param_list();
                let mut i = 0;
                while same && i < count {
                    same = ptr::eq(at_params[i as usize], bt_params[i as usize]);
                    i += 1;
                }
            }
            if same {
                let ar = self
                    .graph_
                    .inherited_root(af.as_ref())
                    .unwrap_or(af.as_ref());
                let br = self
                    .graph_
                    .inherited_root(bf.as_ref())
                    .unwrap_or(bf.as_ref());
                let ac = ClassOfRef(req(req(req(ar.base.owner.get()).entity.get()).r#type.get()));
                let bc = ClassOfRef(req(req(req(br.base.owner.get()).entity.get()).r#type.get()));
                if ac.map(ptr::from_ref) != bc.map(ptr::from_ref)
                    && crate::compat::cpp_try!(self.conversions().is_base_of(bc, ac))
                {
                    return Ok(1);
                }
                if ac.map(ptr::from_ref) != bc.map(ptr::from_ref)
                    && crate::compat::cpp_try!(self.conversions().is_base_of(ac, bc))
                {
                    return Ok(-1);
                }
            }
        }
        if !better && !worse && left.comparison != right.comparison {
            return Ok(if left.comparison < right.comparison {
                1
            } else {
                -1
            });
        }
        Ok(0)
    }
    #[inline(always)]
    pub(in super::super) fn best_viable(
        &self,
        call_arguments: &[Option<Node<'a, Expr>>],
        location: u32,
        set: &[ArenaNode<'a, FunctionEntity>],
        object: Option<&DraftView<'a, ExprFacts>>,
        substitution: bool,
        (constructed, list_second_phase): (Option<&'a ClassEntity>, bool),
    ) -> Result<Candidate<'a>, AnalyzerFailure> {
        let mut chosen = Candidate::zeroed();
        match crate::compat::cpp_try!(self.resolve_nodes(
            call_arguments,
            set,
            object,
            &mut chosen,
            constructed,
            list_second_phase,
        )) {
            Resolution::NoViable => {
                if !substitution {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(c"no viable function for the call"),
                    ));
                }
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    Message::new(c"no viable function for the call"),
                    false,
                ));
                Ok(Candidate::zeroed())
            }
            Resolution::Ambiguous => {
                if !substitution {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(c"ambiguous call to overloaded function"),
                    ));
                }
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    Message::new(c"ambiguous call to overloaded function"),
                    false,
                ));
                Ok(Candidate::zeroed())
            }
            _ => Ok(chosen),
        }
    }
    #[inline(always)]
    pub(in super::super) fn resolve_nodes(
        &self,
        call_arguments: &[Option<Node<'a, Expr>>],
        set: &[ArenaNode<'a, FunctionEntity>],
        object: Option<&DraftView<'a, ExprFacts>>,
        chosen: &mut Candidate<'a>,
        constructed: Option<&'a ClassEntity>,
        list_second_phase: bool,
    ) -> Result<Resolution, AnalyzerFailure> {
        self.resolve(
            (CallArgs::Nodes(call_arguments), None),
            set,
            object,
            chosen,
            constructed,
            list_second_phase,
        )
    }
    #[inline(always)]
    pub(in super::super) fn resolve_synthetic(
        &self,
        r#type: &'a Type,
        category: ValueCategory,
        set: &[ArenaNode<'a, FunctionEntity>],
        object: Option<&DraftView<'a, ExprFacts>>,
        chosen: &mut Candidate<'a>,
        constructed: Option<&'a ClassEntity>,
    ) -> Result<Resolution, AnalyzerFailure> {
        self.resolve(
            (CallArgs::Synthetic { r#type, category }, None),
            set,
            object,
            chosen,
            constructed,
            false,
        )
    }
    // Select the overload resolution path once per set. Before C++23
    // no candidate can have an explicit object parameter.
    #[inline(always)]
    pub(super) fn resolve(
        &self,
        (call_arguments, extended): (CallArgs<'_, 'a>, Option<&[Option<Node<'a, Expr>>]>),
        set: &[ArenaNode<'a, FunctionEntity>],
        object: Option<&DraftView<'a, ExprFacts>>,
        chosen: &mut Candidate<'a>,
        constructed: Option<&'a ClassEntity>,
        list_second_phase: bool,
    ) -> Result<Resolution, AnalyzerFailure> {
        if self.cxx_edition_.get() < 23 {
            self.resolve_mode::<false>(
                (call_arguments, None),
                set,
                object,
                chosen,
                constructed,
                list_second_phase,
            )
        } else {
            self.resolve_mode::<true>(
                (call_arguments, extended),
                set,
                object,
                chosen,
                constructed,
                list_second_phase,
            )
        }
    }
    #[inline(never)]
    fn resolve_mode<const EXPLICIT: bool>(
        &self,
        (call_arguments, extended): (CallArgs<'_, 'a>, Option<&[Option<Node<'a, Expr>>]>),
        set: &[ArenaNode<'a, FunctionEntity>],
        object: Option<&DraftView<'a, ExprFacts>>,
        chosen: &mut Candidate<'a>,
        constructed: Option<&'a ClassEntity>,
        list_second_phase: bool,
    ) -> Result<Resolution, AnalyzerFailure> {
        let arguments = match call_arguments {
            CallArgs::Nodes(args) => args.len() as u32,
            CallArgs::Synthetic { .. } => 1,
        };
        let c_overload = self.c_source_.get()
            && (set.len() > 1 || set.first().is_some_and(|f| f.overloadable().get()));
        let with_object = object.is_some();
        let slots = arguments.wrapping_add(u32::from(with_object));
        let nested = match call_arguments {
            CallArgs::Nodes([first]) if list_second_phase => {
                req(*first).downcast::<BracedInitList>()
            }
            _ => None,
        };
        let explicit_arguments = self
            .explicit_arguments_
            .with_top_mut(Option::take)
            .flatten();
        let converting = self.converting_only_.get();
        self.converting_only_.set(false);
        self.candidates_.clear();
        self.sequences_.clear();
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .resolutions
                .set(self.graph_.resolutions.get().wrapping_add(1));
            self.graph_
                .candidates
                .set(self.graph_.candidates.get().wrapping_add(set.len() as u64));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .resolutions
                .update(|mut counter| *counter.pre_increment());
            self.graph_
                .candidates
                .update(|mut counter| *counter.add_value(set.len() as u64));
        }
        let mut templates = false;
        let mut perfect = false;
        for &candidate in set {
            templates = templates || candidate.templated.get();
        }
        let end = if templates { 2 } else { 1 };
        let mut pass = 0;
        while pass < end && !perfect {
            for &candidate in set {
                let candidate_ref = candidate.as_ref();
                let is_templated = candidate_ref.templated.get();
                let mut function = candidate;
                if templates && is_templated != (pass == 1) {
                    continue;
                }
                if IgnoredByOverloadResolution(candidate_ref) {
                    continue;
                }
                if explicit_arguments.is_some() && !is_templated {
                    continue;
                }
                let (call_arguments, arguments, object, with_object) =
                    if EXPLICIT && candidate_ref.explicit_object().get() {
                        let Some(args) = extended else { continue };
                        (CallArgs::Nodes(args), arguments + 1, None, false)
                    } else {
                        (call_arguments, arguments, object, with_object)
                    };
                let declared = req(candidate_ref.base.r#type.get()).canonical_type();
                let declared_params = declared.param_list();
                let (declared_fixed, pack) = if is_templated
                    && let Some((&last, rest)) = declared_params.split_last()
                    && last.kind == TypeKind::Expansion
                {
                    (rest, true)
                } else {
                    (declared_params, false)
                };
                let mut parameters = declared_fixed.len() as u32;
                let inner_pack = is_templated
                    && declared_fixed
                        .iter()
                        .any(|param| param.kind == TypeKind::Expansion);
                let mut viable = arguments <= parameters || declared.variadic || pack || inner_pack;
                if viable && !inner_pack && arguments < parameters {
                    if let Some(defaults) = candidate_ref
                        .default_arguments_slice()
                        .and_then(|d| d.get(arguments as usize..parameters as usize))
                    {
                        for (offset, default_slot) in defaults.iter().enumerate() {
                            if default_slot.is_null()
                                || !self.default_argument_visible(
                                    candidate_ref,
                                    arguments.wrapping_add(offset as u32),
                                )
                            {
                                viable = false;
                                break;
                            }
                        }
                    } else {
                        viable = false;
                    }
                }
                if !viable {
                    continue;
                }
                if self.cxx20_.get()
                    && !is_templated
                    && !crate::compat::cpp_try!(
                        self.function_constraints_satisfied(Some(candidate_ref))
                    )
                {
                    continue;
                }
                if is_templated {
                    let deduction_calls = match call_arguments {
                        CallArgs::Nodes(args) => {
                            super::super::function_templates_cpp::DeductionCalls::Nodes(args)
                        }
                        CallArgs::Synthetic { r#type, category } => {
                            super::super::function_templates_cpp::DeductionCalls::SingleValue {
                                r#type,
                                category,
                            }
                        }
                    };
                    let deduced = crate::compat::cpp_try!(self.deduce_for_call(
                        candidate,
                        deduction_calls,
                        explicit_arguments.as_ref(),
                    ));
                    let Some(deduced) = deduced else {
                        continue;
                    };
                    if converting && deduced.is_explicit.get() {
                        continue;
                    }
                    function = deduced;
                }
                let function_ref = function.as_ref();
                if let Some(constructed) = constructed
                    && arguments == 1
                    && function_ref.constructor.get()
                    && (function_ref.base.owner.get().map(ptr::from_ref)
                        != constructed.scope.get().map(ptr::from_ref)
                        || !function_ref.inherited.is_null())
                    && crate::compat::cpp_try!(
                        self.excluded_inherited_constructor(function_ref, constructed)
                    )
                {
                    continue;
                }
                let ty: &'a Type = req(function_ref.base.r#type.get()).canonical_type();
                let ty_params = ty.param_list();
                parameters = ty_params.len() as u32;
                if arguments > parameters && !ty.variadic {
                    continue;
                }
                if viable && inner_pack && arguments < parameters {
                    viable = function_ref
                        .default_arguments_slice()
                        .and_then(|d| d.get(arguments as usize..parameters as usize))
                        .is_some_and(|tail| tail.iter().all(|slot| !slot.is_null()));
                }
                if !viable {
                    continue;
                }
                let first = self.sequences_.len() as u32;
                crate::compat::cpp_try!(
                    self.sequences_
                        .reserve_len(first.wrapping_add(slots) as usize)
                );
                if let Some(object) = object {
                    let mut slot = ConversionDraft::zeroed();
                    if function_ref.member.get() && !function_ref.is_static.get() {
                        viable = crate::compat::cpp_try!(self.object_sequence(
                            object,
                            function_ref,
                            true,
                            &mut slot,
                        ));
                    }
                    if viable {
                        crate::compat::cpp_try!(self.sequences_.push(slot));
                    }
                }
                let mut incompatible_pointer = false;
                let arg_base = first.wrapping_add(u32::from(with_object)) as usize;
                if viable {
                    (viable, incompatible_pointer) =
                        crate::compat::cpp_try!(self.candidate_argument_sequences(
                            &call_arguments,
                            ty_params,
                            nested,
                            constructed,
                            c_overload
                        ));
                }
                if !viable {
                    self.sequences_.truncate(first as usize);
                    continue;
                }
                crate::compat::cpp_try!(self.candidates_.push(Candidate {
                    function: Some(function),
                    first,
                    from_template: is_templated,
                    comparison: 0,
                    incompatible_pointer,
                }));
                if templates && !is_templated {
                    perfect = self.perfect_candidate_sequences(
                        &call_arguments,
                        object,
                        with_object,
                        first,
                        arg_base,
                    );
                }
            }
            pass += 1;
        }
        self.select_call_candidate(slots, with_object, chosen)
    }

    fn select_call_candidate(
        &self,
        slots: u32,
        with_object: bool,
        chosen: &mut Candidate<'a>,
    ) -> Result<Resolution, AnalyzerFailure> {
        if self.candidates_.is_empty() {
            return Ok(Resolution::NoViable);
        }
        let mut candidates = Vec::new();
        self.candidates_.swap(&mut candidates);
        let guard = RestoreVec {
            slot: &self.candidates_,
            saved: candidates,
        };
        self.select_candidate(&guard.saved, slots, with_object, chosen)
    }

    // Keep the conversion checks in both specializations of resolve_mode.
    // Out-of-line calls here cost work on every viable overload.
    #[inline(always)]
    fn perfect_candidate_sequences(
        &self,
        call_arguments: &CallArgs<'_, 'a>,
        object: Option<&DraftView<'a, ExprFacts>>,
        with_object: bool,
        first: u32,
        arg_base: usize,
    ) -> bool {
        let mut seqs = Vec::new();
        self.sequences_.swap(&mut seqs);
        let seq_guard = RestoreVec {
            slot: &self.sequences_,
            saved: seqs,
        };
        let mut all = !with_object
            || seq_guard
                .saved
                .get(first as usize)
                .is_some_and(|seq| Self::PerfectSequence(seq, object.map(DraftView::get)));
        if all && let Some(arg_seqs) = seq_guard.saved.get(arg_base..) {
            match *call_arguments {
                CallArgs::Nodes(args) => {
                    for (&arg_opt, seq) in args.iter().zip(arg_seqs.iter()) {
                        if !Self::PerfectSequence(seq, req(arg_opt).get().facts.get()) {
                            all = false;
                            break;
                        }
                    }
                }
                CallArgs::Synthetic { r#type, category } => {
                    all = arg_seqs
                        .first()
                        .is_some_and(|seq| Self::perfect_sequence_value(seq, r#type, category));
                }
            }
        }
        all
    }

    #[inline(always)]
    fn candidate_argument_sequences(
        &self,
        call_arguments: &CallArgs<'_, 'a>,
        ty_params: &[&'a Type],
        nested: Option<Node<'a, BracedInitList>>,
        constructed: Option<&'a ClassEntity>,
        c_overload: bool,
    ) -> Result<(bool, bool), AnalyzerFailure> {
        let mut viable = true;
        let mut incompatible_pointer = false;
        match *call_arguments {
            CallArgs::Nodes(args) => {
                for (idx, &arg_opt) in args.iter().enumerate() {
                    let argument = req(arg_opt);
                    let mut draft = ConversionDraft::zeroed();
                    if let Some(&parameter) = ty_params.get(idx) {
                        if let Some(nested) = nested
                            && let Some(constructed) = constructed
                            && ClassOfRef(parameter.referee().unwrap_or(parameter))
                                .is_some_and(|c| ptr::eq(c, constructed))
                        {
                            // CWG 2076: an inner list can pass this class to
                            // its constructor only by a standard conversion.
                            let nested_elems = nested.get().elements.as_slice();
                            viable = if let [first_slot] = nested_elems {
                                let first_elem = req(first_slot.get());
                                first_elem.kind != ExprKind::BracedInit
                                    && crate::compat::cpp_try!(
                                        self.same_class_source(constructed, first_elem)
                                    )
                                    && crate::compat::cpp_try!(self.conversions().implicit(
                                        &Self::operand_of(req(first_elem.get().facts.get())),
                                        parameter,
                                        false,
                                        &mut draft,
                                    ))
                            } else {
                                false
                            };
                        } else if self.c_source_.get() && parameter.transparent_union() {
                            viable =
                                self.c_transparent_union_sequence(argument, parameter, &mut draft)?;
                        } else {
                            viable = self.implicit_sequence_for_overload(
                                argument, parameter, &mut draft, c_overload,
                            )?;
                            if c_overload {
                                incompatible_pointer |=
                                    draft.rank == ConversionRank::CIncompatiblePointer;
                            }
                        }
                    } else {
                        draft.form = ConversionForm::Ellipsis;
                        draft.rank = ConversionRank::Ellipsis;
                        let facts = req(argument.get().facts.get());
                        viable = facts.r#type.get().is_some_and(|t| {
                            facts.flags() & kOverloadSet == 0
                                && !Self::NonstaticMemberName(Some(facts))
                                && !IsVoid(t)
                        });
                    }
                    if !viable {
                        break;
                    }
                    crate::compat::cpp_try!(self.sequences_.push(draft));
                }
            }
            CallArgs::Synthetic { r#type, category } => {
                let mut draft = ConversionDraft::zeroed();
                if let Some(&parameter) = ty_params.first() {
                    viable = self.implicit_sequence_synthetic(
                        r#type, category, parameter, &mut draft, c_overload,
                    )?;
                    if c_overload {
                        incompatible_pointer |= draft.rank == ConversionRank::CIncompatiblePointer;
                    }
                } else {
                    draft.form = ConversionForm::Ellipsis;
                    draft.rank = ConversionRank::Ellipsis;
                    viable = !IsVoid(r#type);
                }
                if viable {
                    crate::compat::cpp_try!(self.sequences_.push(draft));
                }
            }
        }

        Ok((viable, incompatible_pointer))
    }

    pub(in super::super) fn select_candidate(
        &self,
        candidates: &[Candidate<'a>],
        slots: u32,
        with_object: bool,
        chosen: &mut Candidate<'a>,
    ) -> Result<Resolution, AnalyzerFailure> {
        let Some((first_cand, rest)) = candidates.split_first() else {
            return Ok(Resolution::NoViable);
        };
        let mut best = 0usize;
        let mut best_cand = first_cand;
        for (offset, cand) in rest.iter().enumerate() {
            if crate::compat::cpp_try!(
                self.compare_candidates(cand, best_cand, slots, with_object,)
            ) > 0
            {
                best = offset + 1;
                best_cand = cand;
            }
        }
        for (i, cand) in candidates.iter().enumerate() {
            if i != best
                && crate::compat::cpp_try!(self.compare_candidates(
                    best_cand,
                    cand,
                    slots,
                    with_object,
                )) <= 0
            {
                return Ok(Resolution::Ambiguous);
            }
        }
        *chosen = *best_cand;
        Ok(Resolution::Selected)
    }
    #[inline(never)]
    pub(in super::super) fn convert_arguments(
        &self,
        arguments: &[Option<Node<'a, Expr>>],
        function: &'a Type,
        chosen: Option<&Candidate<'a>>,
        offset: u32,
    ) -> Result<(), AnalyzerFailure> {
        let first = self.argument_scratch_.len();
        let arg_count = arguments.len() as u32;
        let param_count = function.param_count();
        let params = function.param_list();
        if let Some(chosen) = chosen {
            let mut i = 0;
            while i < arg_count && i < param_count {
                let conversion = self
                    .sequences_
                    .at(chosen.first.wrapping_add(offset).wrapping_add(i) as usize);
                crate::compat::cpp_try!(self.argument_scratch_.push(conversion));
                i += 1;
            }
        }
        for i in 0..arg_count {
            let argument = req(arguments[i as usize]);
            if i < param_count {
                let parameter = params[i as usize];
                if !parameter.is_reference() && parameter.unqualified_type().kind == TypeKind::Class
                {
                    if !crate::compat::cpp_try!(self.require_complete(ClassOfRef(parameter))) {
                        self.argument_scratch_.truncate(first);
                        crate::compat::cpp_try!(Self::substitution_error(
                            self,
                            argument.get().location,
                            Message::new(c"call argument has incomplete class parameter type"),
                            true,
                        ));
                        return Ok(());
                    }
                    crate::compat::cpp_try!(self.check_destruction_in(
                        parameter,
                        self.expression_scope_.get().map(ArenaNode::as_ref),
                        argument.get().location,
                    ));
                    crate::compat::cpp_try!(
                        self.check_abstract_object(Some(parameter), argument.get().location)
                    );
                }
                if let Some(braced) = argument.downcast::<BracedInitList>() {
                    crate::compat::cpp_try!(self.list_argument(
                        braced,
                        parameter,
                        req(self.expression_scope_.get()),
                        argument.get().location,
                    ));
                    continue;
                }
                let arg_facts = req(argument.get().facts.get());
                let selected_sequence = chosen.is_some() && arg_facts.flags() & kOverloadSet == 0;
                if selected_sequence || (self.c_source_.get() && parameter.transparent_union()) {
                    let mut conversion = if selected_sequence {
                        self.argument_scratch_.at(first + i as usize)
                    } else {
                        ConversionDraft::zeroed()
                    };
                    if !selected_sequence
                        && !self.c_transparent_union_sequence(
                            argument,
                            parameter,
                            &mut conversion,
                        )?
                    {
                        self.argument_scratch_.truncate(first);
                        Self::substitution_error(
                            self,
                            argument.get().location,
                            Message::new(
                                c"no compatible transparent-union member for the argument",
                            ),
                            false,
                        )?;
                        return Ok(());
                    }
                    if parameter.transparent_union()
                        && conversion.target.map(ptr::from_ref) != Some(ptr::from_ref(parameter))
                        && !self.c_explicit_extension_.get()
                        && let Some(positions) = self.positions_.get()
                    {
                        let message =
                            c"argument conversion to a transparent union is a GNU C extension";
                        if !positions.allow_gnu_c_extension(argument.get().location, message)? {
                            self.argument_scratch_.truncate(first);
                            Self::substitution_error(
                                self,
                                argument.get().location,
                                Message::new(message),
                                false,
                            )?;
                            return Ok(());
                        }
                    }
                    if conversion.c_array_extension != CArrayPointerExtension::None {
                        if !Self::check_c_array_pointer_extension(
                            self,
                            conversion.c_array_extension,
                            argument.get().location,
                        )? {
                            self.argument_scratch_.truncate(first);
                            return Ok(());
                        }
                        conversion.c_array_extension = CArrayPointerExtension::None;
                    } else if conversion.rank == ConversionRank::CIncompatiblePointer {
                        let from = req(self.decayed(arg_facts)?.element_type());
                        let to = req(parameter.element_type());
                        if !ConversionRules::<AnalyzerFailure>::c_pointer_extension(from, to)
                            && !self.conversions().c_type_compatible(
                                from.unqualified_type(),
                                to.unqualified_type(),
                                false,
                            )?
                            && !IsVoid(from)
                            && !IsVoid(to)
                        {
                            return Err(Self::error(
                                self,
                                argument.get().location,
                                Message::new(c"incompatible pointer types in an overloaded C call"),
                            ));
                        }
                    }
                    conversion.initialization = true;
                    crate::compat::cpp_try!(self.check_conversion_access(
                        DraftView::from_ref(arg_facts),
                        &conversion,
                        argument.get().location,
                        true,
                    ));
                    crate::compat::cpp_try!(self.check_binding_temporary(
                        Some(arg_facts),
                        &conversion,
                        argument.get().location,
                    ));
                    crate::compat::cpp_try!(self.odr_use_constants(argument, Some(&conversion)));
                    if let Some(ctor) = conversion.constructor {
                        crate::compat::cpp_try!(self.apply_user_conversion(
                            DraftView::from_ref(arg_facts),
                            &mut conversion,
                            argument.get().location,
                        ));
                        if ctor.is_consteval().get() {
                            crate::compat::cpp_try!(
                                self.check_immediate_conversion(argument, &conversion)
                            );
                        }
                    }
                    crate::compat::cpp_try!(self.record_conversion(arg_facts, &conversion));
                } else {
                    crate::compat::cpp_try!(self.convert_node(argument, parameter, false, false));
                }
                let cls = if parameter.is_reference() {
                    None
                } else {
                    ClassOfRef(parameter)
                };
                if let Some(cls) = cls
                    && !self.c_source_.get()
                    && crate::compat::cpp_try!(self.same_class_source(cls, argument))
                {
                    crate::compat::cpp_try!(self.record_copy(
                        cls,
                        (parameter, argument),
                        argument.get().location,
                        false,
                        None,
                        true,
                    ));
                }
                continue;
            }
            if argument.kind == ExprKind::BracedInit {
                return Err(Self::error(
                    self,
                    argument.get().location,
                    Message::new(c"a braced-init-list argument matched by the ellipsis"),
                ));
            }
            if !crate::compat::cpp_try!(self.check_resolved(argument)) {
                self.argument_scratch_.truncate(first);
                return Ok(());
            }
            let facts = req(argument.get().facts.get());
            let fact_type = req(facts.r#type.get());
            if IsVoid(fact_type) {
                return Err(Self::error(
                    self,
                    argument.get().location,
                    Message::new(c"argument of type void"),
                ));
            }
            crate::compat::cpp_try!(self.convert_variadic_argument(argument, facts, fact_type));
        }
        self.argument_scratch_.truncate(first);
        Ok(())
    }

    fn convert_variadic_argument(
        &self,
        argument: Node<'a, Expr>,
        facts: &'a ExprFacts,
        fact_type: &'a Type,
    ) -> Result<(), AnalyzerFailure> {
        let mut ty: &'a Type = if fact_type.unqualified_type().kind == TypeKind::Class {
            fact_type
        } else {
            crate::compat::cpp_try!(self.decayed(facts))
        };
        if self
            .types_
            .fundamental_ref(FundamentalType::Float)
            .is_some_and(|f| ptr::eq(ty.unqualified_type(), f))
            || self
                .types_
                .fundamental_ref(FundamentalType::StorageHalf)
                .is_some_and(|h| ptr::eq(ty.unqualified_type(), h))
        {
            ty = req(self.types_.fundamental_ref(FundamentalType::Double));
        } else if ty.kind == TypeKind::Fundamental && ty.fundamental == FundamentalType::NullptrT {
            let void = req(self.types_.fundamental_ref(FundamentalType::Void));
            ty = crate::compat::cpp_try!(self.types_.pointer(void));
        } else if IsIntegralOrUnscopedEnum(ty) {
            ty = self.promoted(ty);
        }
        let mut conversion = ConversionDraft::zeroed();
        let operand = Self::operand_of(facts);
        if !crate::compat::cpp_try!(self.conversions().implicit(
            &operand,
            ty,
            false,
            &mut conversion,
        )) {
            conversion = ConversionDraft::zeroed();
            conversion.target = Some(ty);
            conversion.result = Some(ty);
        }
        conversion.form = ConversionForm::Ellipsis;
        conversion.rank = ConversionRank::Ellipsis;
        crate::compat::cpp_try!(self.odr_use_constants(argument, Some(&conversion)));
        crate::compat::cpp_try!(self.record_conversion(facts, &conversion));
        if ty.unqualified_type().kind == TypeKind::Class
            && !self.c_source_.get()
            && self.unevaluated_.get() == 0
            && facts.category() != ValueCategory::PRValue
        {
            crate::compat::cpp_try!(self.record_copy(
                req(ClassOfRef(ty)),
                (ty, argument),
                argument.get().location,
                false,
                None,
                true,
            ));
        }

        Ok(())
    }

    pub(in super::super) fn associate(&self, scope: GraphRef<'a, Scope>) -> Result<(), BadAlloc> {
        let space = req(scope.entity.get_as::<NamespaceEntity>());
        if space.association_mark.get() == self.association_epoch_.get() {
            return Ok(());
        }
        space.association_mark.set(self.association_epoch_.get());
        self.adl_namespaces_.push(scope)
    }
    pub(in super::super) fn associate_enclosing(&self, entity: &'a Entity) -> Result<(), BadAlloc> {
        let mut scope = entity.owner.handle();
        while let Some(cur) = scope
            && cur.kind != ScopeKind::Namespace
        {
            scope = cur.get().parent.handle();
        }
        if let Some(scope) = scope {
            crate::compat::cpp_try!(self.associate(scope));
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn associated(
        &self,
        ty: &'a Type,
        depth: u32,
    ) -> Result<(), AnalyzerFailure> {
        if depth > 64 {
            return Ok(());
        }
        let ty = ty.unqualified_type();
        match ty.kind {
            TypeKind::Pointer
            | TypeKind::LValueReference
            | TypeKind::RValueReference
            | TypeKind::Array => {
                return self.associated(req(ty.element_type()), depth.wrapping_add(1));
            }
            TypeKind::MemberPointer => {
                crate::compat::cpp_try!(
                    self.associated(req(ty.owner_type()), depth.wrapping_add(1))
                );
                return self.associated(req(ty.element_type()), depth.wrapping_add(1));
            }
            TypeKind::Function => {
                for &param in ty.param_list() {
                    crate::compat::cpp_try!(self.associated(param, depth.wrapping_add(1)));
                }
                return self.associated(req(ty.element_type()), depth.wrapping_add(1));
            }
            TypeKind::Pack => {
                for &param in ty.param_list() {
                    crate::compat::cpp_try!(self.associated(param, depth.wrapping_add(1)));
                }
                return Ok(());
            }
            TypeKind::Template => {
                let entity = req(ty.entity.get());
                if let Some(home) = entity.owner.get()
                    && home.kind == ScopeKind::Class
                    && let Some(cls) = home
                        .entity
                        .handle()
                        .and_then(|e| e.downcast::<ClassEntity>())
                {
                    crate::compat::cpp_try!(self.adl_enclosing_.push(cls));
                } else {
                    crate::compat::cpp_try!(self.associate_enclosing(entity));
                }
                return Ok(());
            }
            TypeKind::Enum | TypeKind::Class => (),
            _ => return Ok(()),
        }
        let entity_handle = req(ty.entity.handle());
        let entity = entity_handle.get();
        if let Some(owner) = entity.owner.get()
            && owner.kind == ScopeKind::Class
            && let Some(cls) = owner
                .entity
                .handle()
                .and_then(|e| e.downcast::<ClassEntity>())
        {
            crate::compat::cpp_try!(self.adl_enclosing_.push(cls));
        }
        let Some(spec_handle) = entity_handle.downcast::<ClassEntity>() else {
            crate::compat::cpp_try!(self.associate_enclosing(entity));
            return Ok(());
        };
        let specialization = spec_handle.get();
        let epoch = self.association_epoch_.get();
        crate::compat::cpp_try!(self.require_complete(Some(specialization)));
        if self.association_epoch_.get() != epoch {
            self.renew_association();
        }
        if let Some(facts) = specialization.templ.get()
            && facts.role.get() == TemplateRole::Specialization
            && facts.argument_mark.get() != self.association_epoch_.get()
        {
            facts.argument_mark.set(self.association_epoch_.get());
            if let Some(args) = facts.argument_types() {
                for &arg in args {
                    crate::compat::cpp_try!(self.associated(req(arg), depth.wrapping_add(1)));
                }
            }
        }
        self.adl_pending_.clear();
        crate::compat::cpp_try!(self.adl_pending_.push(spec_handle));
        while let Some(cls) = self.adl_pending_.pop() {
            let cls_ref = cls.get();
            if cls_ref.association_mark.get() == self.association_epoch_.get() {
                continue;
            }
            cls_ref.association_mark.set(self.association_epoch_.get());
            crate::compat::cpp_try!(self.adl_classes_.push(cls));
            crate::compat::cpp_try!(self.associate_enclosing(&cls_ref.base));
            let mut edge = cls_ref.bases.get();
            while let Some(b) = edge {
                crate::compat::cpp_try!(self.adl_pending_.push(req(b.base.handle())));
                edge = b.next.get();
            }
        }
        Ok(())
    }
    pub(in super::super) fn renew_association(&self) {
        let next_epoch = self.association_epoch_.get().wrapping_add(1);
        self.association_epoch_.set(next_epoch);
        for i in 0..self.adl_namespaces_.len() {
            let scope = self.adl_namespaces_.at(i);
            req(scope.entity.get_as::<NamespaceEntity>())
                .association_mark
                .set(next_epoch);
        }
        for i in 0..self.adl_classes_.len() {
            let cls = self.adl_classes_.at(i);
            cls.association_mark.set(next_epoch);
        }
    }
}
