//! Translation of dev/src/sema/immediate_functions.cpp.
#![forbid(unsafe_code)]

use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_declarations_h::MemInitializer;
use super::ast_expressions_h::Expr;
use super::ast_types_h::Initializer;
use super::constant_interpreter_h::ConstantInterpreter;
use super::constant_values_h::ConstValue;
use super::entity_records_h::EntityKind;
use super::expression_facts_h::{ConversionDraft, ExprFacts, kImmediateValue};
use super::function_records_h::{FunctionEntity, SubobjectInit};
use super::pointer_map_h::PointerMap;
use super::semantic_types_h::Type;
use crate::compat::arena_h::InArena;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node};
use crate::compat::{BadAlloc, cpp_try};
use std::{ffi::c_void, ptr};

/// Borrowed initializer view whose child expressions keep semantic lifetime
/// `'a`, covering both AST `Initializer` nodes and constructor `MemInitializer`
/// clauses without allocating a synthetic `Initializer`.
#[derive(Clone, Copy)]
pub(super) enum ImmediateInitializer<'a> {
    Initializer(&'a Initializer),
    MemInitializer(&'a MemInitializer),
}

impl<'a> Analyzer<'a> {
    pub(super) fn immediate_context(&self) -> bool {
        self.with_body_ref(|body| {
            if let Some(function) = body.function {
                return function.is_consteval().get();
            }
            self.default_argument_scope_.get().is_some()
                && body
                    .closure_context
                    .and_then(|entity| entity.downcast::<FunctionEntity>())
                    .is_some_and(|function| function.is_consteval().get())
        })
        .unwrap_or(false)
    }

    #[inline(never)]
    pub(super) fn immediate_invocation(
        &self,
        expr: Node<'a, Expr>,
        function: &FunctionEntity,
    ) -> Result<(), AnalyzerFailure> {
        if !self.semantic()
            || self.unevaluated_.get() != 0
            || self.immediate_context()
            || self.failed()
        {
            return Ok(());
        }
        if !function.is_consteval().get() {
            return Ok(());
        }
        cpp_try!(self.allow_immediate_names(Some(expr)));
        if expr.get().facts.get().must().flags() & kImmediateValue != 0 {
            return Ok(());
        }
        let mut interpreter = cpp_try!(ConstantInterpreter::new(self));
        let value = cpp_try!(interpreter.evaluate_immediate(expr));
        let facts = expr.get().facts.get().must();
        let default_context = self
            .with_body_ref(|body| {
                body.function.is_none()
                    && (self.default_argument_scope_.get().is_some()
                        || body
                            .closure_context
                            .is_some_and(|entity| entity.kind() == EntityKind::Variable))
            })
            .unwrap_or(false);
        if default_context && interpreter.uses_source_site() {
            cpp_try!(self.source_immediate_index_.set(
                ptr::from_ref(facts).cast(),
                self.source_immediates_.len() as u32
            ));
            cpp_try!(self.source_immediates_.push_non_drop(facts.snapshot()));
        } else if value.is_none() {
            return Err(self.error(
                expr.location,
                Message::new(c"an immediate invocation is not a constant expression"),
            ));
        }
        self.arena_.own_ref(facts).set_tagged_p7(|f| &f.data, value);
        facts.or_flags(kImmediateValue);
        Ok(())
    }

    #[inline(never)]
    pub fn immediate_result(
        &self,
        expr: Node<'a, Expr>,
        site: u32,
        function: Option<&'a FunctionEntity>,
        source_site_uses: Option<&mut u32>,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        struct ScopedFacts<'a> {
            target: InArena<'a, ExprFacts>,
            old: DraftVal<'a, ExprFacts>,
        }
        impl Drop for ScopedFacts<'_> {
            fn drop(&mut self) {
                ExprFacts::restore_from(self.target, &mut self.old);
            }
        }
        let facts = expr.get().facts.get().must();
        let index = self
            .source_immediate_index_
            .find(ptr::from_ref(facts).cast());
        if index == PointerMap::kMissing {
            return Ok(facts.immediate());
        }
        if let Some(uses) = source_site_uses {
            *uses = uses.wrapping_add(1);
        }
        let target = self.arena_.own_ref(facts);
        let _saved = ScopedFacts {
            target,
            old: facts.snapshot(),
        };
        self.source_immediates_
            .visit_draft_at(index as usize, |saved| {
                ExprFacts::restore_from(target, saved)
            });
        let mut interpreter = cpp_try!(ConstantInterpreter::new(self));
        interpreter.evaluate_immediate_at(expr, site, function)
    }

    pub fn immediate_conversion(&self, expr: &Expr) -> Option<&'a ConstValue> {
        self.immediate_construction(expr.facts.ptr().cast_const().cast())
    }

    #[inline(never)]
    pub(super) fn check_immediate_conversion(
        &self,
        expr: Node<'a, Expr>,
        conversion: &ConversionDraft<'a>,
    ) -> Result<(), AnalyzerFailure> {
        if !self.semantic()
            || self.unevaluated_.get() != 0
            || self.immediate_context()
            || self.failed()
        {
            return Ok(());
        }
        cpp_try!(self.allow_immediate_names(Some(expr)));
        if self.immediate_conversion(expr.get()).is_some() {
            return Ok(());
        }
        let mut interpreter = cpp_try!(ConstantInterpreter::new(self));
        let Some(value) = cpp_try!(interpreter.evaluate_immediate_conversion(expr, conversion))
        else {
            return Err(self.error(
                expr.location,
                Message::new(c"an immediate conversion is not a constant expression"),
            ));
        };
        cpp_try!(self.immediate_conversion_index_.set(
            expr.facts.ptr().cast_const().cast(),
            self.immediate_conversions_.len() as u32
        ));
        cpp_try!(self.immediate_conversions_.push(value));
        Ok(())
    }

    #[inline(never)]
    pub fn immediate_construction(&self, key: *const c_void) -> Option<&'a ConstValue> {
        let index = self.immediate_conversion_index_.find(key);
        if index != PointerMap::kMissing {
            Some(self.immediate_conversions_.at(index as usize))
        } else {
            None
        }
    }

    fn allow_immediate_view_names(
        &self,
        initializer: Option<ImmediateInitializer<'a>>,
    ) -> Result<(), BadAlloc> {
        if self.outstanding_immediate_names_.get() == 0 {
            return Ok(());
        }
        let Some(initializer) = initializer else {
            return Ok(());
        };
        let (expression, arguments) = match initializer {
            ImmediateInitializer::Initializer(init) => {
                (init.expression.get(), init.arguments.as_slice())
            }
            ImmediateInitializer::MemInitializer(written) => (
                written.list.get().map(Node::upcast),
                written.arguments.as_slice(),
            ),
        };
        if let Some(expression) = expression {
            self.allow_immediate_names(Some(expression))?;
        }
        for arg in arguments {
            self.allow_immediate_names(arg.get())?;
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn check_immediate_construction(
        &self,
        key: *const c_void,
        r#type: &'a Type,
        initializer: Option<ImmediateInitializer<'a>>,
        constructor: &'a FunctionEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        cpp_try!(self.allow_immediate_view_names(initializer));
        if self.immediate_construction(key).is_some() {
            return Ok(());
        }
        let mut interpreter = cpp_try!(ConstantInterpreter::new(self));
        let (default_init, mem_init) = match initializer {
            Some(ImmediateInitializer::Initializer(init)) => (Some(init), None),
            Some(ImmediateInitializer::MemInitializer(written)) => (None, Some(written)),
            None => (None, None),
        };
        let Some(value) = cpp_try!(interpreter.evaluate_immediate_construction(
            r#type,
            default_init,
            mem_init,
            Some(constructor),
            location,
        )) else {
            return Err(self.error(
                location,
                Message::new(c"an immediate subobject construction is not a constant expression"),
            ));
        };
        cpp_try!(
            self.immediate_conversion_index_
                .set(key, self.immediate_conversions_.len() as u32)
        );
        cpp_try!(self.immediate_conversions_.push(value));
        Ok(())
    }

    pub(super) fn check_immediate_subobject(
        &self,
        init: &'a SubobjectInit,
        mut location: u32,
    ) -> Result<(), AnalyzerFailure> {
        for inner in init.inner_slice() {
            cpp_try!(self.check_immediate_subobject(inner, location));
        }
        let Some(constructor) = init.constructor.get() else {
            return Ok(());
        };
        if !constructor.is_consteval().get() {
            return Ok(());
        }
        if init.forwards() {
            return Err(self.error(
                location,
                Message::new(
                    c"an immediate inherited constructor requires an immediate function context",
                ),
            ));
        }
        let initializer = if let Some(written) = init.mem_initializer.get() {
            location = written.location;
            Some(ImmediateInitializer::MemInitializer(written))
        } else {
            init.default_initializer
                .get()
                .map(ImmediateInitializer::Initializer)
        };
        let r#type = if let Some(base) = init.base.get() {
            base.entity().r#type.get().must()
        } else {
            init.member
                .get()
                .must()
                .variable
                .get()
                .must()
                .r#type
                .get()
                .must()
        };
        self.check_immediate_construction(
            ptr::from_ref(init).cast(),
            r#type,
            initializer,
            constructor,
            location,
        )
    }
}
