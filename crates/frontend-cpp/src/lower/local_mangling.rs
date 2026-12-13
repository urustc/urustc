//! Translation of dev/src/lower/local_mangling.cpp.
#![forbid(unsafe_code)]

use super::abi_graph_h::AbiNode;
use super::ast_declarations_h::{
    ClassDecl, ClassSpecifier, Decl, DeclKind, FunctionDecl, LinkageDecl, NamespaceDecl,
    SimpleDecl, SpecialMemberDecl,
};
use super::ast_types_h::DeclSpecKind;
use super::entity_records_h::{ClassEntity, Entity};
use super::function_records_h::FunctionEntity;
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::{LocalName, Locality, ProgramLowering, UnitLowering};
use super::semantic_graph_h::{BindingKind, ScopeKind};
use super::symbol_lowering_cpp::{EnclosingFunction, OutermostFunction, SymbolFailure};
use super::template_records_h::TemplateRole;
use crate::compat::BadAlloc;
use crate::compat::cpp_try;
use crate::compat::node::{Must as _, Node};
use std::ptr;

fn format_anonymous(buf: &mut [u8; 16], mut ordinal: u32) -> usize {
    buf[0] = b'$';
    buf[1] = b'_';
    let mut digits = [0u8; 10];
    let mut n = 0usize;
    loop {
        digits[n] = b'0' + (ordinal % 10) as u8;
        ordinal /= 10;
        n += 1;
        if ordinal == 0 {
            break;
        }
    }
    for i in 0..n {
        buf[2 + i] = digits[n - 1 - i];
    }
    2 + n
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn name_deferred_members(&self, decl: Node<'u, Decl>) -> Result<(), SymbolFailure> {
        match decl.kind {
            DeclKind::Namespace => {
                for child in &decl.cast::<NamespaceDecl>().get().declarations {
                    cpp_try!(self.name_deferred_members(child.get().must()));
                }
            }
            DeclKind::Linkage => {
                for child in &decl.cast::<LinkageDecl>().get().declarations {
                    cpp_try!(self.name_deferred_members(child.get().must()));
                }
            }
            DeclKind::Class => {
                let specifier = &decl.cast::<ClassDecl>().get().specifier;
                if specifier.kind == DeclSpecKind::Class
                    && let Some(specifier) = specifier.class_specifier()
                {
                    cpp_try!(self.name_member_classes(specifier.get()));
                }
            }
            DeclKind::Simple => {
                for specifier in decl.cast::<SimpleDecl>().get().specifiers.iter() {
                    if specifier.kind == DeclSpecKind::Class
                        && let Some(specifier) = specifier.class_specifier()
                    {
                        cpp_try!(self.name_member_classes(specifier.get()));
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub fn name_member_classes(&self, specifier: &'u ClassSpecifier) -> Result<(), SymbolFailure> {
        let mut named = false;
        for member in &specifier.members {
            let declaration = member.get().must();
            let binding = if let Some(definition) = declaration.downcast::<FunctionDecl>() {
                if !definition.body.body.is_null() || !definition.body.try_block.is_null() {
                    Some(&definition.get().declared)
                } else {
                    None
                }
            } else if let Some(special) = declaration.downcast::<SpecialMemberDecl>() {
                special.definition.then_some(&special.get().declared)
            } else {
                cpp_try!(self.name_deferred_members(declaration));
                continue;
            };
            if named {
                continue;
            }
            let owner = binding
                .and_then(|link| link.get())
                .and_then(|binding| binding.entity.get())
                .and_then(|entity| entity.owner.get());
            let Some(owner) = owner.filter(|owner| owner.kind == ScopeKind::Class) else {
                continue;
            };
            named = true;
            let cls = owner.entity.get_as::<ClassEntity>().must();
            let mut unnamed = false;
            let mut ty = Some(&cls.base);
            while !unnamed && let Some(current) = ty {
                unnamed = current.name.get().is_null();
                ty = current
                    .owner
                    .get()
                    .filter(|owner| owner.kind == ScopeKind::Class)
                    .and_then(|owner| owner.entity.get());
            }
            if unnamed
                && cls
                    .templ
                    .get()
                    .is_none_or(|template| template.role.get() != TemplateRole::Template)
            {
                cpp_try!(self.class_name(cls));
            }
        }
        Ok(())
    }

    pub fn numbered_closure(&self, closure: &'u ClassEntity) -> bool {
        if self
            .unit_graph()
            .closure_facts_ref(ptr::from_ref(closure))
            .is_some_and(|facts| !facts.context.is_null())
        {
            return true;
        }
        let mut enclosing = EnclosingFunction(closure.base.owner.get());
        while let Some(function) = enclosing {
            if function.is_inline.get() || function.instantiated.get() {
                return true;
            }
            enclosing = EnclosingFunction(function.base.owner.get());
        }
        false
    }

    pub fn visible_type(&self, entity: &'u Entity) -> Result<bool, BadAlloc> {
        if let Some(enclosing) = EnclosingFunction(entity.owner.get()) {
            let outer = OutermostFunction(enclosing);
            return Ok(outer.is_inline.get() || outer.instantiated.get());
        }
        Ok(cpp_try!(self.entity_locality(entity)) == Locality::External)
    }

    #[inline(never)]
    pub fn local_discriminator(&self, entity: &'u Entity, declared: u32) -> Result<u32, BadAlloc> {
        let function = if !entity.name.get().is_null() {
            EnclosingFunction(entity.owner.get())
        } else {
            None
        };
        let Some(function) = function else {
            return Ok(declared);
        };
        let outer = OutermostFunction(function);
        if outer.is_inline.get() || outer.instantiated.get() {
            return Ok(declared);
        }
        let identity = ptr::from_ref(entity).cast();
        let known = self.local_discriminators_.find(identity);
        if known != PointerMap::kMissing {
            return Ok(known);
        }
        let key = LocalName {
            function,
            name: entity.name.get(),
        };
        let earlier = if let Some(existing) = self.local_name_counts_.find(&key) {
            cpp_try!(self.local_name_counts_.set(&key, &existing.wrapping_add(1)));
            existing
        } else {
            cpp_try!(self.local_name_counts_.insert(&key, &1));
            0
        };
        cpp_try!(self.local_discriminators_.set(identity, earlier));
        Ok(earlier)
    }

    #[inline(never)]
    pub fn name_local_classes(&self, function: &'u FunctionEntity) -> Result<(), SymbolFailure> {
        let graph = self.unit_graph();
        let count = graph.local_classes.len();
        if count == 0 {
            return Ok(());
        }
        if function.is_inline.get() || function.instantiated.get() {
            return Ok(());
        }
        if !self.local_classes_linked_.get() {
            self.local_classes_linked_.set(true);
            cpp_try!(self.local_class_next_.assign(count, PointerMap::kMissing));
            for i in (0..count).rev() {
                let cls = graph.local_classes.at(i);
                let Some(enclosing) = EnclosingFunction(cls.base.owner.get()) else {
                    continue;
                };
                if self.closure_call(cls).is_some() {
                    continue;
                }
                let outer = ptr::from_ref(OutermostFunction(enclosing));
                let stored = self.local_class_heads_.find(outer.cast());
                self.local_class_next_.set_at(i, stored);
                cpp_try!(self.local_class_heads_.set(outer.cast(), i as u32));
            }
        }
        let mut i = self.local_class_heads_.find(ptr::from_ref(function).cast());
        while i != PointerMap::kMissing {
            let cls = graph.local_classes.at(i as usize);
            if let Some(scope) = cls.scope.get() {
                let mut binding = scope.bindings.get();
                while let Some(current) = binding {
                    let entity = current.entity.ptr();
                    if current.kind == BindingKind::Function
                        && !entity.is_null()
                        && let Some(member) = current.entity.get_as::<FunctionEntity>()
                        && member.base.owner.ptr() == cls.scope.ptr()
                        && !member.implicit.get()
                        && !member.body.get().is_null()
                    {
                        cpp_try!(self.class_name(cls));
                        break;
                    }
                    binding = current.next.get();
                }
            }
            i = self.local_class_next_.at(i as usize);
        }
        Ok(())
    }

    #[inline(never)]
    pub fn anonymous_name(&self, ty: &'u Entity) -> Result<AbiNode, SymbolFailure> {
        let scope = ty.owner.get();
        let context = if scope.is_some_and(|scope| scope.kind != ScopeKind::Class) {
            EnclosingFunction(scope)
        } else {
            None
        };
        let mut spelling = [0u8; 16];
        let ordinal = cpp_try!(self.anonymous_ordinal(ty, context));
        let length = format_anonymous(&mut spelling, ordinal);
        Ok(cpp_try!(self.abi_graph_.string(&spelling[..length])))
    }
}

impl ProgramLowering<'_> {
    pub fn anonymous_ordinal(
        &self,
        r#type: &Entity,
        context: Option<&FunctionEntity>,
    ) -> Result<u32, BadAlloc> {
        let type_id = ptr::from_ref(r#type).cast();
        let mut ordinal = self.anonymous_ordinals_.find(type_id);
        if ordinal != PointerMap::kMissing {
            return Ok(ordinal);
        }
        if let Some(context) = context {
            let context_id = ptr::from_ref(context).cast();
            let known = self.anonymous_counts_.find(context_id);
            ordinal = if known == PointerMap::kMissing {
                0
            } else {
                known
            };
            crate::compat::cpp_try!(
                self.anonymous_counts_
                    .set(context_id, ordinal.wrapping_add(1))
            );
        } else {
            ordinal = self.anonymous_total_.get();
        }
        self.anonymous_total_
            .set(self.anonymous_total_.get().wrapping_add(1));
        crate::compat::cpp_try!(self.anonymous_ordinals_.set(type_id, ordinal));
        Ok(ordinal)
    }
}
