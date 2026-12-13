//! Translation of dev/src/sema/constant_closures.cpp.
#![forbid(unsafe_code)]

use super::constant_interpreter_cpp::closure_loans::{
    Captured, Function, Place, Query, Syntax, Typed,
};
use crate::analyzer_h::{AnalyzerFailure, Message};
use crate::ast_expressions_h::{Expr, LambdaExpr};
use crate::compat::cpp_try;
use crate::compat::node::Must as _;
use crate::semantic_types_h::TypeKind;

impl<'call, 'id> Query<'call, '_, '_, 'id> {
    #[inline(never)]
    pub(super) fn closure_object(
        &mut self,
        expr: Syntax<'call, 'id, LambdaExpr>,
        target: Place<'id>,
    ) -> Result<bool, AnalyzerFailure> {
        let ty = expr.r#type();
        let closure = self.closure_type(ty);
        let location = expr.location();
        if !self.cxx17() || closure.is_none() || !cpp_try!(self.literal(ty)) {
            return Ok(self.fail(
                location,
                Message::new(c"a lambda of nonliteral type or outside C++17 constant evaluation"),
            ));
        }
        let closure = closure.must();
        if closure.this_member().is_some() {
            let Some(self_place) = cpp_try!(self.this_place(location)) else {
                return Ok(false);
            };
            let Some(member) =
                cpp_try!(self.member_slot(target, closure.this_member().must(), location,))
            else {
                return Ok(false);
            };
            let ty = closure.this_member().must().r#type();
            if ty.is_class() {
                if !cpp_try!(self.copy_initialized_value(
                    ty,
                    closure.this_constructor(),
                    member,
                    self_place,
                    location,
                    None,
                )) {
                    return Ok(false);
                }
            } else if !cpp_try!(self.write(member, self.reference_value(self_place, ty), location))
            {
                return Ok(false);
            }
        }
        for i in 0..closure.count() {
            let capture = closure.capture(i);
            let Some(member) = cpp_try!(self.member_slot(target, capture.member(), location))
            else {
                return Ok(false);
            };
            if !cpp_try!(self.closure_capture(capture, member, location)) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn closure_capture(
        &mut self,
        capture: Captured<'call, 'id>,
        target: Place<'id>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let ty = capture.member().r#type();
        if capture.has_initializer() {
            return self.construct_capture(capture, ty, target, location);
        }
        let Some(source) = cpp_try!(self.capture_source(capture, location)) else {
            return Ok(false);
        };
        if ty.is_reference() {
            return self.write(target, self.reference_value(source, ty), location);
        }
        self.copy_initialized_value(ty, capture.constructor(), target, source, location, None)
    }

    #[inline(never)]
    pub(super) fn copy_initialized_value(
        &mut self,
        ty: Typed<'call, 'id>,
        constructor: Option<Function<'call, 'id>>,
        target: Place<'id>,
        source: Place<'id>,
        location: u32,
        array_element: Option<Syntax<'call, 'id, Expr>>,
    ) -> Result<bool, AnalyzerFailure> {
        if ty.kind == TypeKind::Array
            && let Some(constructor) = constructor
            && !constructor.trivial.get()
        {
            let shape = cpp_try!(self.skeleton(ty));
            if !cpp_try!(self.write(target, shape, location)) {
                return Ok(false);
            }
            let members = cpp_try!(self.array_members(ty, target, source, location));
            for i in 0..members.bound() {
                let (element, to, from) = members.at(i);
                let first = self.temporary_mark();
                if !cpp_try!(self.copy_initialized_value(
                    element,
                    Some(constructor),
                    to,
                    from,
                    location,
                    array_element,
                )) || !cpp_try!(self.end_full_expression(first))
                {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        if ty.kind != TypeKind::Array
            && let Some(constructor) = constructor
        {
            return if let Some(array_element) = array_element {
                self.run_array_element(constructor, target, source, array_element, location)
            } else {
                self.run_bound(constructor, target, source, location)
            };
        }
        let Some(value) = cpp_try!(self.read(source, location)) else {
            return Ok(false);
        };
        self.write(target, value, location)
    }

    #[inline(never)]
    pub(super) fn bind_closure_captures(
        &mut self,
        function: Function<'call, 'id>,
        object: Place<'id>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(closure) = self.closure_owner(function) else {
            return Ok(true);
        };
        if !closure.matches(function) {
            return Ok(true);
        }
        for i in 0..closure.count() {
            if !cpp_try!(self.bind_local(object, closure.capture(i), location)) {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
