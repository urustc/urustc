//! Translation of dev/src/sema/placeholder_constraints.cpp.
#![forbid(unsafe_code)]
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_types_h::{DeclSpecKind, DeclSpecifier, DeclaratorSuffix, FunctionQualifierKind};
use super::function_records_h::{FunctionEntity, pattern_view};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::Scope;
use super::semantic_types_h::Type;
use super::template_records_h::ConstraintStatus;
use crate::compat::arena_h::ArenaNode;
use crate::compat::node::Must as _;
use crate::compat::node::RefNode;
use crate::compat::{BadAlloc, cpp_try};
use std::{ffi::c_void, ptr};

/// Only the constrained-auto tag admits its linked concept-name operand.
pub(super) struct ConstrainedAuto<'tree>(RefNode<'tree, DeclSpecifier>);

impl<'tree> ConstrainedAuto<'tree> {
    pub(super) fn specifier(&self) -> RefNode<'tree, DeclSpecifier> {
        self.0
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn note_placeholder_constraint(
        &self,
        owner: *const c_void,
        specifier: Option<RefNode<'a, DeclSpecifier>>,
    ) -> Result<(), BadAlloc> {
        let Some(specifier) = specifier else {
            return Ok(());
        };
        if specifier.kind != DeclSpecKind::ConstrainedAuto
            || self.placeholder_constraint_index_.find(owner) != PointerMap::kMissing
        {
            return Ok(());
        }
        cpp_try!(
            self.placeholder_constraint_index_
                .set(owner, self.placeholder_constraints_.len() as u32)
        );
        self.placeholder_constraints_.push(specifier)
    }

    pub(super) fn result_placeholder<'t>(
        written: Option<RefNode<'t, DeclSpecifier>>,
        suffix: impl FnOnce() -> Option<&'t DeclaratorSuffix>,
    ) -> Option<RefNode<'t, DeclSpecifier>> {
        if let Some(written) = written
            && written.kind == DeclSpecKind::ConstrainedAuto
        {
            return Some(written);
        }
        let suffix = suffix()?;
        for qualifier in suffix.qualifiers.as_slice() {
            if qualifier.kind != FunctionQualifierKind::TrailingReturn {
                continue;
            }
            let Some(trailing) = qualifier.trailing.get() else {
                continue;
            };
            for specifier in trailing.get().specifiers.as_slice() {
                if specifier.kind == DeclSpecKind::ConstrainedAuto {
                    return Some(RefNode::from_ref(specifier));
                }
            }
        }
        None
    }

    #[inline(never)]
    pub(super) fn placeholder_constraint(
        &self,
        owner: *const c_void,
    ) -> Option<RefNode<'a, DeclSpecifier>> {
        let index = self.placeholder_constraint_index_.find(owner);
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.placeholder_constraints_.at(index as usize))
        }
    }

    pub(super) fn check_placeholder_constraint(
        &self,
        specifier: Option<RefNode<'a, DeclSpecifier>>,
        deduced: Option<&'a Type>,
        scope: impl FnOnce() -> Option<ArenaNode<'a, Scope>>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let Some(specifier) = specifier else {
            return Ok(());
        };
        if specifier.kind != DeclSpecKind::ConstrainedAuto {
            return Ok(());
        }
        let Some(deduced) = deduced else {
            return Ok(());
        };
        if cpp_try!(self.placeholder_concept_status(ConstrainedAuto(specifier), deduced, scope()))
            == ConstraintStatus::Unsatisfied
            && !self.failed()
        {
            return Err(Self::error(
                self,
                location,
                Message::new(
                    c"the deduced type does not satisfy the placeholder's type-constraint",
                ),
            ));
        }
        Ok(())
    }

    pub(super) fn check_result_constraint(
        &self,
        deduced: Option<&'a Type>,
        location: u32,
        current: impl Fn() -> &'a FunctionEntity,
    ) -> Result<(), AnalyzerFailure> {
        let mut function = current();
        let mut specifier = self.placeholder_constraint(ptr::from_ref(function).cast());
        let mut depth = 0;
        while specifier.is_none() && depth < 64 {
            let next = match function.primary.get() {
                Some(primary) if !ptr::eq(primary, function) => Some(primary),
                _ => pattern_view(function),
            };
            let Some(next) = next else {
                return Ok(());
            };
            if ptr::eq(next, function) {
                return Ok(());
            }
            function = next;
            specifier = self.placeholder_constraint(ptr::from_ref(function).cast());
            depth += 1;
        }
        // Read the original function scope here, not the selected primary's
        // scope and not before the original traversal has finished.
        let scope = current()
            .scope
            .get()
            .must()
            .parent
            .handle()
            .map(|h| self.arena_.own_graph(h));
        self.check_placeholder_constraint(specifier, deduced, || scope, location)
    }
}
