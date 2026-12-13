//! Translation of dev/src/sema/analyzer_exception_sets.cpp.
//! Original specification resolution, live queues, allowed sets and matching.
#![forbid(unsafe_code)]

use super::analyzer_exceptions_cpp::exception_set_owner::{
    ExceptionClass, ExceptionFunction, ExceptionType, PublicPath, Query, ThrowWork,
};
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::conversions_h::IsVoid;
use super::fundamental_type_h::FundamentalType;
use super::semantic_types_h::{TypeKind, kConst, kVolatile};
use super::small_list_h::SmallList;
use crate::compat::cpp_try;

type ExceptionTypes<'call, 'id> = SmallList<ExceptionType<'call, 'id>, 4>;

const _: () = {
    use super::template_records_h::TypeList;
    use std::mem::{align_of, size_of};
    assert!(size_of::<ExceptionTypes<'static, 'static>>() == size_of::<TypeList<'static>>());
    assert!(align_of::<ExceptionTypes<'static, 'static>>() == align_of::<TypeList<'static>>());
};

impl<'call, 'id> Query<'call, '_, 'id> {
    pub(super) fn check_complete_throw_type(
        &self,
        ty: ExceptionType<'call, 'id>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let mut object = if ty.is_reference() { ty.element() } else { ty };
        let indirect = ty.is_reference() || object.unqualified().kind == TypeKind::Pointer;
        if !ty.is_reference() && object.unqualified().kind == TypeKind::Pointer {
            object = object.unqualified().element();
        }
        if IsVoid(&object.unqualified()) {
            if !indirect {
                return Err(Analyzer::error(
                    self.analyzer(),
                    location,
                    Message::new(c"void in an exception-specification (15.4p2)"),
                ));
            }
            return Ok(());
        }
        if let Some(class) = object.class()
            && !cpp_try!(self.require_complete(class))
        {
            return Err(Analyzer::error(
                self.analyzer(),
                location,
                Message::new(c"an incomplete class type in an exception-specification (15.4p2)"),
            ));
        }
        Ok(())
    }

    fn public_base(
        &self,
        base: ExceptionClass<'call, 'id>,
        derived: ExceptionClass<'call, 'id>,
    ) -> Result<Option<PublicPath<'call, 'id>>, AnalyzerFailure> {
        let mut node = derived.public_edges();
        while let Some(edge) = node {
            if let Some(step) = edge.public_step() {
                let path = if let Some(direct) = step.direct(base) {
                    Some(direct)
                } else {
                    cpp_try!(self.public_base(base, step.class())).map(|path| step.extend(path))
                };
                if let Some(path) = path {
                    return Ok(
                        ((cpp_try!(self.base_path(path)) & Analyzer::kBasePathCount) <= 1)
                            .then_some(path),
                    );
                }
            }
            node = edge.next();
        }
        Ok(None)
    }

    fn handler_allows(
        &self,
        handler: ExceptionType<'call, 'id>,
        thrown: ExceptionType<'call, 'id>,
    ) -> Result<bool, AnalyzerFailure> {
        let referred = if handler.is_reference() {
            handler.element()
        } else {
            handler
        };
        let target = referred.canonical().unqualified();
        let exception = if thrown.is_reference() {
            thrown.element()
        } else {
            thrown
        }
        .canonical()
        .unqualified();
        if target.same(exception) {
            return Ok(true);
        }
        if let (Some(to), Some(from)) = (target.class(), exception.class()) {
            return Ok(cpp_try!(self.is_base_of(to, from))
                && cpp_try!(self.public_base(to, from)).is_some());
        }
        let pointer = target.kind == TypeKind::Pointer || target.kind == TypeKind::MemberPointer;
        if !pointer || (handler.is_reference() && (referred.cv & (kConst | kVolatile)) != kConst) {
            return Ok(false);
        }
        if exception.kind == TypeKind::Fundamental
            && exception.fundamental == FundamentalType::NullptrT
        {
            return Ok(true);
        }
        if exception.kind != target.kind {
            return Ok(false);
        }
        if self.qualification_convertible(exception, target) {
            return Ok(true);
        }
        if target.kind != TypeKind::Pointer || (exception.element().cv & !target.element().cv) != 0
        {
            return Ok(false);
        }
        let pointee = target.element().unqualified();
        if pointee.kind == TypeKind::Fundamental && pointee.fundamental == FundamentalType::Void {
            return Ok(exception.element().kind != TypeKind::Function);
        }
        let to = pointee.class();
        let from = exception.element().class();
        Ok(if let (Some(to), Some(from)) = (to, from) {
            cpp_try!(self.is_base_of(to, from)) && cpp_try!(self.public_base(to, from)).is_some()
        } else {
            false
        })
    }

    #[inline(never)]
    pub(super) fn resolve_throw_specification(
        self,
        work: ThrowWork<'call, 'id>,
    ) -> Result<(), AnalyzerFailure> {
        let mut list = ExceptionTypes::new();
        for i in 0..work.written_count() {
            let (written, Some(ty)) = cpp_try!(self.read_throw(work, i)) else {
                return Ok(());
            };
            if ty.kind == TypeKind::Expansion && !work.function.templated.get() {
                return Ok(());
            }
            if ty.kind == TypeKind::Pack {
                for k in 0..ty.param_count() {
                    let adjusted = cpp_try!(self.adjust(ty.parameter(k as usize)));
                    cpp_try!(list.push(adjusted));
                }
                continue;
            }
            if ty.kind == TypeKind::RValueReference {
                return Err(Analyzer::error(
                    self.analyzer(),
                    written.location,
                    Message::new(c"an rvalue reference type in an exception-specification"),
                ));
            }
            if ty.kind != TypeKind::Expansion && !work.function.templated.get() {
                let adjusted = cpp_try!(self.adjust(ty));
                cpp_try!(self.check_complete_throw_type(adjusted, written.location));
            }
            let adjusted = if ty.kind == TypeKind::Expansion {
                ty
            } else {
                cpp_try!(self.adjust(ty))
            };
            cpp_try!(list.push(adjusted));
        }
        cpp_try!(self.publish(work.function, list.as_slice()));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn finish_class_exceptions(
        self,
        first_throw: usize,
        first_override: usize,
    ) -> Result<(), AnalyzerFailure> {
        let analyzer = self.analyzer();
        let mut i = first_throw;
        while i < analyzer.pending_throws_.len() {
            let pending = self.pending_throw(i);
            cpp_try!(self.resolve_throw_specification(pending));
            i += 1;
        }
        // The saved class depth is a prefix. The original resize only
        // shrinks here and neither allocates nor drops a live owner.
        analyzer.pending_throws_.truncate(first_throw);
        self.check_exception_overrides(first_override, false)
    }

    pub(super) fn note_exception_override(
        &self,
        function: ExceptionFunction<'call, 'id>,
        found: ExceptionFunction<'call, 'id>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if !found.exception_spec.get() && !found.destructor.get() {
            return Ok(());
        }
        cpp_try!(self.register_override(function, found, location));
        let analyzer = self.analyzer();
        if analyzer.class_depth_.get() == 0 && analyzer.pending_throws_.is_empty() {
            cpp_try!(
                self.check_exception_overrides(analyzer.exception_overrides_.len() - 1, false)
            );
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn check_exception_overrides(
        self,
        first: usize,
        final_: bool,
    ) -> Result<(), AnalyzerFailure> {
        let analyzer = self.analyzer();
        let mut kept = first;
        let mut i = first;
        while i < analyzer.exception_overrides_.len() {
            let pending = self.pending_override(i);
            if !final_
                && (pending.function.noexcept_pending.get() || pending.found.noexcept_pending.get())
            {
                self.keep_override(kept, pending);
                kept += 1;
                i += 1;
                continue;
            }
            let mut allowed = ExceptionTypes::new();
            let mut thrown = ExceptionTypes::new();
            if cpp_try!(self.allowed_exceptions(pending.found, &mut allowed)) || allowed.is_empty()
            {
                i += 1;
                continue;
            }
            let mut allows = !cpp_try!(self.allowed_exceptions(pending.function, &mut thrown));
            let mut t = 0;
            while allows && t < thrown.len() {
                let mut matched = false;
                let mut k = 0;
                while !matched && k < allowed.len() {
                    matched = cpp_try!(self.handler_allows(allowed[k], thrown[t]));
                    k += 1;
                }
                allows = matched;
                t += 1;
            }
            if !allows {
                return Err(Analyzer::error(
                    analyzer,
                    pending.location(),
                    Message::new(
                        c"an overrider allows exceptions its overridden function does not",
                    ),
                ));
            }
            i += 1;
        }
        // Kept rows form a prefix of the live queue. Do not admit empty rows.
        analyzer.exception_overrides_.truncate(kept);
        Ok(())
    }

    fn allowed_exceptions(
        &self,
        function: ExceptionFunction<'call, 'id>,
        out: &mut ExceptionTypes<'call, 'id>,
    ) -> Result<bool, AnalyzerFailure> {
        if cpp_try!(self.nothrow(function)) {
            return Ok(false);
        }
        if let Some(types) = self.declared_types(function) {
            for ty in types {
                cpp_try!(out.push(ty));
            }
            return Ok(false);
        }
        if !function.destructor.get() || function.exception_spec.get() {
            return Ok(true);
        }
        let Some(entity) = function.owner_class() else {
            return Ok(true);
        };
        let mut base = entity.bases();
        while let Some(written) = base {
            if let Some(inherited) = written.class().destructor()
                && cpp_try!(self.allowed_exceptions(inherited, out))
            {
                return Ok(true);
            }
            base = written.next();
        }
        let mut i = 0;
        while i < entity.virtual_count() {
            let (direct, inherited) = entity.virtual_destructor(i as usize);
            if !direct
                && let Some(inherited) = inherited
                && cpp_try!(self.allowed_exceptions(inherited, out))
            {
                return Ok(true);
            }
            i += 1;
        }
        let mut member = entity.members();
        while let Some(field) = member {
            let ty = field.member_type();
            if !ty.is_reference()
                && let Some(class) = ty.object_class()
                && let Some(destructor) = class.destructor()
                && cpp_try!(self.allowed_exceptions(destructor, out))
            {
                return Ok(true);
            }
            member = field.next();
        }
        Ok(false)
    }
}
