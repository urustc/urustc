//! Translation of dev/src/sema/analyzer_coroutine_allocation.cpp.
#![forbid(unsafe_code)]

use super::analysis_records_h::Resolution;
use super::analyzer_coroutines_cpp::allocation_owner::{Chosen, Frame, Lookup};
use super::analyzer_h::AnalyzerFailure;
use super::lookup_h::LookupFilter;
use super::semantic_graph_h::BindingKind;
use super::small_list_h::SmallList;
use super::token_kind_h::TokenKind;
use crate::compat::node::Must as _;
use std::ptr;

impl Frame<'_, '_, '_> {
    #[inline(never)]
    pub(super) fn coroutine_allocation(mut self, location: u32) -> Result<bool, AnalyzerFailure> {
        let promise = self.promise();
        let key = self.operator_key(TokenKind::KW_NEW)?;
        let promise = promise.must();
        let mut found = self.qualified(promise.scope(), key, LookupFilter::Ordinary)?;
        let member = found.found() || found.ambiguous();
        if !member {
            found = self.global(key)?;
        }
        if found.ambiguous() || !found.found() || found.kind() != BindingKind::Function {
            return self.diagnose(location, c"invalid coroutine allocation function lookup");
        }
        let mut arguments = SmallList::<_, 4>::new();
        let Some(size) = self.size_operand(location)? else {
            return Ok(false);
        };
        arguments.push(size)?;
        if member {
            if let Some(object) = self.object() {
                arguments.push(self.variable_operand(object, location)?)?;
            }
            let mut binding = self.parameters();
            while let Some(parameter) = binding {
                if let Some(variable) = parameter.variable() {
                    arguments.push(self.variable_operand(variable, location)?)?;
                }
                binding = parameter.next();
            }
        } else if self.failure_return() {
            let space = self.standard_library()?;
            let standard = if space.found() && !space.ambiguous() {
                space.namespace_scope()
            } else {
                None
            };
            let nothrow = if let Some(standard) = standard {
                let key = self.nothrow_key()?;
                self.qualified(standard, key, LookupFilter::Ordinary)?
            } else {
                Lookup::default()
            };
            let variable = if !nothrow.found() || nothrow.ambiguous() {
                None
            } else {
                nothrow.variable()
            };
            let Some(variable) = variable else {
                return self.diagnose(
                    location,
                    c"coroutine allocation failure requires std::nothrow from <new>",
                );
            };
            arguments.push(self.variable_operand(variable, location)?)?;
        }
        self.clear_candidates();
        let mut node = found.functions();
        while let Some(entry) = node {
            self.push_candidate(entry.function())?;
            node = entry.next();
        }
        let mut actual = arguments.as_mut_slice();
        let mut chosen = Chosen::new();
        let mut resolution = self.resolve(actual, &mut chosen)?;
        if member && resolution == Resolution::NoViable && actual.len() > 1 {
            actual = &mut actual[..1];
            resolution = self.resolve(actual, &mut chosen)?;
        }
        if resolution != Resolution::Selected {
            return self.diagnose(location, c"no unique viable coroutine allocation function");
        }
        self.set_expression_scope();
        let function = chosen.function();
        self.check_function(function, &found, member.then_some(promise), location)?;
        self.convert(actual, function, &chosen)?;
        let nothrow = self.nothrow(function)?;
        if self.failure_return() && !nothrow {
            return self.diagnose(
                location,
                c"a coroutine allocator with a failure return object must be non-throwing",
            );
        }
        let mut i = actual.len() as u32;
        while !function.record().default_arguments.is_null()
            && i < function
                .record()
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_count()
        {
            self.instantiate_default(function, i)?;
            i += 1;
        }
        self.odr_use(function)?;
        if !nothrow {
            self.note_throwing();
        }
        self.publish_allocator(function, actual)?;
        Ok(!self.failed() && self.coroutine_deallocation(location)?)
    }

    fn coroutine_deallocation(&mut self, location: u32) -> Result<bool, AnalyzerFailure> {
        let promise = self.promise();
        let key = self.operator_key(TokenKind::KW_DELETE)?;
        let promise = promise.must();
        let mut found = self.qualified(promise.scope(), key, LookupFilter::Ordinary)?;
        let member = found.found() || found.ambiguous();
        if !member {
            found = self.global(key)?;
        }
        if found.ambiguous() || !found.found() || found.kind() != BindingKind::Function {
            return self.diagnose(location, c"invalid coroutine deallocation function lookup");
        }
        let size_type = self.size_type();
        let pointer = self.void_pointer()?;
        let mut selected = None;
        let mut node = found.functions();
        while let Some(entry) = node {
            let function = entry.function();
            let f = function.record();
            let ty = f.base.r#type.get().must().canonical_type();
            if !f.templated.get()
                && !ty.variadic
                && ty.param_count() != 0
                && ptr::eq(ty.param_list()[0], pointer)
            {
                if ty.param_count() == 2 && ptr::eq(ty.param_list()[1], size_type) {
                    selected = Some(function);
                    break;
                }
                if ty.param_count() == 1 {
                    selected = Some(function);
                }
            }
            node = entry.next();
        }
        let Some(selected) = selected else {
            return self.diagnose(location, c"no usual coroutine deallocation function");
        };
        self.check_function(selected, &found, member.then_some(promise), location)?;
        self.odr_use(selected)?;
        self.publish_deallocator(selected);
        Ok(!self.failed())
    }
}
