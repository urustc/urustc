#![forbid(unsafe_code)]
//! Translation of dev/src/sema/startup_functions.cpp.

use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_types_h::{Attribute, AttributeKind};
use super::conversions_h::IsVoid;
use super::entity_records_h::{Entity, EntityKind};
use super::function_records_h::FunctionEntity;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Scope, ScopeKind};
use super::semantic_types_h::Type;
use super::semantic_unit_h::LifetimeFunction;
use crate::compat::node::Must as _;
use crate::compat::{arena_h::ArenaNode, derived::GraphRef, node::RefNode, vector};
use std::ptr;

impl<'a> Analyzer<'a> {
    pub(super) fn check_startup_redeclaration(
        &self,
        function: &FunctionEntity,
        ty: &Type,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if ty.canonical_type().param_count() == 0 {
            return Ok(());
        }
        let graph = self.graph_;
        let key = ptr::from_ref(function).cast();
        if !graph.startup_functions.entries.is_empty()
            && graph.startup_functions.index.find(key) != PointerMap::kMissing
        {
            return Err(Self::error(
                self,
                location,
                Message::new(
                    c"a constructor function cannot acquire parameters in a later declaration",
                ),
            ));
        }
        if !graph.shutdown_functions.entries.is_empty()
            && graph.shutdown_functions.index.find(key) != PointerMap::kMissing
        {
            return Err(Self::error(
                self,
                location,
                Message::new(
                    c"a destructor function cannot acquire parameters in a later declaration",
                ),
            ));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn startup_attribute(
        &self,
        entity: GraphRef<'a, Entity>,
        owner: Option<ArenaNode<'a, Scope>>,
        attribute: RefNode<'a, Attribute>,
    ) -> Result<(), AnalyzerFailure> {
        let shutdown = attribute.kind == AttributeKind::Shutdown;
        let location = attribute.location;
        if entity.kind() != EntityKind::Function
            || owner.must().as_ref().kind != ScopeKind::Namespace
        {
            return Err(Self::error(
                self,
                location,
                Message::new(if shutdown {
                    c"a destructor attribute requires a namespace-scope function"
                } else {
                    c"a constructor attribute requires a namespace-scope function"
                }),
            ));
        }
        let owner = owner.must();
        let function = entity.cast::<FunctionEntity>();
        let ty = entity.r#type.get().must().canonical_type();
        if !IsVoid(ty.element_type().must())
            || ty.param_count() != 0
            || ty.variadic
            || !function.templ.ptr().is_null()
        {
            return Err(Self::error(
                self,
                location,
                Message::new(if shutdown {
                    c"a destructor attribute requires a non-template void function with no parameters"
                } else {
                    c"a constructor attribute requires a non-template void function with no parameters"
                }),
            ));
        }
        let mut priority = 65535;
        if let Some(expression) = attribute.get().expression.get() {
            let Some((integral, bits)) =
                crate::compat::cpp_try!(self.evaluate_attribute_integer(expression, owner))
            else {
                return Ok(());
            };
            if !integral || bits > 65535 {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(if shutdown {
                        c"destructor priority must be an integer from 0 through 65535"
                    } else {
                        c"constructor priority must be an integer from 0 through 65535"
                    }),
                ));
            }
            priority = bits as u32;
        }
        let graph = self.graph_;
        let functions = if shutdown {
            &graph.shutdown_functions
        } else {
            &graph.startup_functions
        };
        let prior = functions.index.find(function.as_ptr().cast());
        if prior != PointerMap::kMissing {
            if functions.entries.at(prior as usize).priority != priority {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(if shutdown {
                        c"conflicting destructor priorities"
                    } else {
                        c"conflicting constructor priorities"
                    }),
                ));
            }
            return Ok(());
        }
        function.used().set(true);
        crate::compat::cpp_try!(
            functions
                .index
                .set(function.as_ptr().cast(), functions.entries.len() as u32)
        );
        crate::compat::cpp_try!(functions.entries.push(LifetimeFunction {
            function: function.get(),
            priority
        },));
        Ok(())
    }
}
