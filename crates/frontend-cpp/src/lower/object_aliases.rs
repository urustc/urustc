//! Translation of dev/src/lower/object_aliases.cpp.
#![forbid(unsafe_code)]

use super::ast_declarations_h::{
    DeclKind, FunctionDecl, LinkageDecl, NamespaceDecl, SimpleDecl, TranslationUnit,
};
use super::entity_records_h::{Entity, EntityKind, VariableEntity};
use super::function_records_h::FunctionEntity;
use super::lowir_program_h::ObjectAlias;
use super::pointer_map_h::PointerMap;
use super::program_lowering_cpp::{ProgramFailure, SourceAliasLowering};
use super::program_lowering_h::LoweringError;
use super::semantic_graph_h::Binding;
use super::symbol_lowering_cpp::SymbolFailure;
use crate::compat::{
    bit_vector::BitVector,
    derived::GraphRef,
    hash_map::{PathKey, UnorderedMap},
    node::Must as _,
    vector,
};

impl<'p, 'a, 'u> SourceAliasLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn prepare_source_object_aliases(
        &self,
        unit: &'u TranslationUnit,
    ) -> Result<(), SymbolFailure> {
        let mut objects = UnorderedMap::<PathKey, GraphRef<'u, Entity>>::new();
        let mut work = Vec::new();
        crate::compat::cpp_try!(vector::insert_projected_copy(
            &mut work,
            unit.declarations.as_slice(),
            |link| link.get(),
        ));
        let mut note = |binding: Option<&'u Binding>| -> Result<(), SymbolFailure> {
            if let Some(entity) = binding.and_then(|binding| binding.entity.handle())
                && let Some(object) = crate::compat::cpp_try!(self.alias_object_name(entity))
            {
                crate::compat::cpp_try!(objects.emplace_owned(PathKey(object), entity));
            }
            Ok(())
        };
        while let Some(declaration) = work.pop() {
            let declaration = declaration.must();
            if declaration.kind == DeclKind::Namespace {
                let children = &declaration.cast::<NamespaceDecl>().get().declarations;
                crate::compat::cpp_try!(vector::insert_projected_copy(
                    &mut work,
                    children.as_slice(),
                    |link| link.get(),
                ));
            } else if declaration.kind == DeclKind::Linkage {
                let children = &declaration.cast::<LinkageDecl>().get().declarations;
                crate::compat::cpp_try!(vector::insert_projected_copy(
                    &mut work,
                    children.as_slice(),
                    |link| link.get(),
                ));
            } else if declaration.kind == DeclKind::Function {
                let function = declaration.cast::<FunctionDecl>().get();
                crate::compat::cpp_try!(note(function.declared.get()));
            } else if declaration.kind == DeclKind::Simple {
                let declarators = &declaration.cast::<SimpleDecl>().get().declarators;
                for declarator in declarators.iter() {
                    crate::compat::cpp_try!(note(declarator.declared.get()));
                }
            }
        }

        let count = self.graph().object_alias_count();
        let mut resolved = Vec::<Option<GraphRef<'u, Entity>>>::new();
        crate::compat::cpp_try!(vector::assign(&mut resolved, count, None));
        let mut visiting = crate::compat::cpp_try!(BitVector::filled(count, false));
        let mut path = Vec::<u32>::new();
        for i in 0..self.graph().object_alias_count() {
            let alias = self.graph().object_alias(i);
            let mut target = alias.entity;
            loop {
                let index = self.graph().object_alias_index.find(target.as_ptr().cast());
                if index == PointerMap::kMissing {
                    break;
                }
                if let Some(previous) = resolved[index as usize] {
                    target = previous;
                    break;
                }
                if visiting.get(index as usize) {
                    return Err(
                        LoweringError::new(alias.location, c"cyclic GNU object aliases")?.into(),
                    );
                }
                visiting.set(index as usize, true);
                crate::compat::cpp_try!(vector::push(&mut path, index));
                let edge = self.graph().object_alias(index as usize);
                let Some(next) = objects.find(edge.target.as_c_str().to_bytes()) else {
                    return Err(LoweringError::new(
                        edge.location,
                        c"an alias target is not defined in this translation unit",
                    )?
                    .into());
                };
                if target.kind() != next.kind()
                    || (target.kind() != EntityKind::Function
                        && !(if self.owner().analyzer().c_source() {
                            crate::compat::cpp_try!(self.c_alias_types_match(target, next))
                        } else {
                            target
                                .r#type
                                .get()
                                .must()
                                .canonical_type()
                                .unqualified
                                .ptr()
                                == next.r#type.get().must().canonical_type().unqualified.ptr()
                        }))
                {
                    return Err(LoweringError::new(
                        edge.location,
                        c"an alias and its target require compatible types",
                    )?
                    .into());
                }
                target = next;
            }
            for &index in &path {
                resolved[index as usize] = Some(target);
            }
            path.clear();
            let function = target.kind() == EntityKind::Function;
            let defined = if function {
                target.cast::<FunctionEntity>().defined.get()
            } else {
                target.cast::<VariableEntity>().defined.get()
            };
            let alias_defined = if function {
                alias.entity.cast::<FunctionEntity>().defined.get()
            } else {
                alias.entity.cast::<VariableEntity>().defined.get()
            };
            if !defined || alias_defined {
                return Err(LoweringError::new(
                    alias.location,
                    c"an alias requires a definition of its target and no separate definition",
                )?
                .into());
            }
            crate::compat::cpp_try!(self.remember(alias.entity, target));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn emit_source_object_aliases(&self) -> Result<(), ProgramFailure> {
        for i in 0..self.prepared_len() {
            let (mut object, source, destination) =
                crate::compat::cpp_try!(self.alias_symbols_at(i));
            let program = &self.owner().program_;
            if object == 0 {
                object = program.symbol(source as usize).name;
            }
            crate::compat::cpp_try!(program.push_alias(ObjectAlias {
                object,
                target: destination,
            },));
        }
        Ok(())
    }
}
