//! Translation of dev/src/sema/c_function_linkage.cpp.
#![forbid(unsafe_code)]
use super::analyzer_declarations_cpp::{
    CBlockDeclaration, CDeclaredLinkage, CFileName, CLinkageViews,
};
use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::ast_names_h::Name;
use super::declaration_records_h::{DeclaratorInfo, Specifiers};
use super::fundamental_type_h::FundamentalType;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::BindingKind;
use super::semantic_types_h::Type;
use crate::compat::node::Must as _;
use crate::compat::node::RefNode;
use std::ptr;

impl<'a> Analyzer<'a> {
    /// Prepare the C89 declaration before handing it to the declaration owner.
    #[inline]
    pub(super) fn implicit_c_prototype(
        &self,
        name: RefNode<'a, Name>,
    ) -> Result<(Specifiers<'a>, DeclaratorInfo<'a>), AnalyzerFailure> {
        let integer = self.types_.c_implicit_result();
        let specifiers = Specifiers::implicit_external(Some(integer.identity()));
        let mut info = DeclaratorInfo::implicit_name(Some(name), name.location);
        info.r#type = Some(integer.unprototyped()?);
        Ok((specifiers, info))
    }

    #[inline(never)]
    pub(super) fn check_main<'ty>(
        &self,
        specifiers: &Specifiers<'_>,
        source_type: impl FnOnce() -> &'ty Type,
        definition: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if specifiers.is_inline || specifiers.is_static || specifiers.is_constexpr {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(c"main declared inline, static or constexpr"),
            ));
        }
        if !self.c_source_.get() || !definition {
            return Ok(());
        }
        let ty = source_type().canonical_type();
        let integer = self.types_.fundamental(FundamentalType::Int);
        if ty.element_type().must().unqualified.ptr() != integer {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(c"hosted C main must return int"),
            ));
        }
        let count = ty.param_count();
        if count == 0 && !ty.variadic {
            return Ok(());
        }
        let environment = count == 3 && !super::target_model_h::is_wasm(self.types_.target());
        if ty.variadic || (count != 2 && !environment) {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(c"unsupported parameter list of hosted C main"),
            ));
        }
        let argv = self.types_.c_argv_type()?;
        let params = ty.param_list();
        if !ptr::eq(params[0], integer)
            || !ptr::eq(params[1], argv)
            || (environment && !ptr::eq(params[2], argv))
        {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(c"unsupported parameter types of hosted C main"),
            ));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn bind_c_block_function_state<'id, 'g>(
        &self,
        mut views: CLinkageViews<'id, 'g, 'a>,
        decl: CBlockDeclaration<'id, 'g, 'a>,
    ) -> Result<(), AnalyzerFailure> {
        let function = decl.function;
        let location = decl.location;
        let (mut visible, functions) = views.block_lookup(&decl)?;
        let mut target = None;
        if let Some(binding) = visible.filter(|item| item.get().kind == BindingKind::Function) {
            let overloads = function.get().overloadable().get()
                || views.bound_function(binding).get().overloadable().get()
                || functions.is_some_and(|head| !head.get().next.is_null());
            if overloads {
                let matching = views.overload_match(&decl, binding);
                if matching.is_none() && !function.get().overloadable().get() {
                    let mut node = functions;
                    while let Some(row) = node {
                        let member = views.chain_binding(row).must();
                        if !views.bound_function(member).get().overloadable().get() {
                            return Err(Self::error(
                                self,
                                location,
                                super::analyzer_h::Message::new(
                                    c"at most one overload may omit the overloadable attribute",
                                ),
                            ));
                        }
                        node = views.next_in_chain(row);
                    }
                }
                visible = matching.and_then(|row| views.chain_binding(row));
            }
            if let Some(binding) = visible {
                let Some(compatible) = views.compatible_visible(binding, &decl)? else {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(c"conflicting C function declarations"),
                    ));
                };
                let composite = compatible.composite()?;
                views.publish_type(function, composite);
                let denoted = views.bound_function(binding);
                if denoted.get().overloadable().get() != function.get().overloadable().get() {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"redeclarations must agree on the overloadable attribute",
                        ),
                    ));
                }
                function
                    .get()
                    .unavailable()
                    .set(denoted.get().unavailable().get());
                target = Some(views.denoted(denoted).unwrap_or(denoted));
            }
        } else if !function.get().overloadable().get() {
            target = views.function_by_name(&decl);
        }
        if target.is_none() && function.get().overloadable().get() {
            function.get().c_linkage.set(true);
            return Ok(());
        }
        let target = if let Some(target) = target {
            target
        } else {
            let global = views.global_scope();
            if let Some(binding) = views.file_binding(global, CFileName::Block(&decl))
                && (binding.get().kind != BindingKind::Function
                    || views.bound_function(binding).get().internal_linkage.get())
            {
                return Err(Self::error(
                    self,
                    location,
                    super::analyzer_h::Message::new(
                        c"a block-scope C function conflicts with a file-scope declaration",
                    ),
                ));
            }
            let target = views.new_global_function(&decl, global)?;
            views.record_block(&decl, target)?;
            target
        };
        views.publish_denoted(function, target);
        function
            .get()
            .internal_linkage
            .set(target.get().internal_linkage.get());
        function.get().c_linkage.set(target.get().c_linkage.get());
        Ok(())
    }

    #[inline(never)]
    pub(super) fn note_c_function_linkage_state<'id, 'g>(
        &self,
        mut views: CLinkageViews<'id, 'g, 'a>,
        decl: CDeclaredLinkage<'id, 'a>,
        definition: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let function = decl.function;
        let denoted = views.denoted(function);
        let file = denoted.is_none();
        let target = denoted.unwrap_or(function);
        let index = views.linkage_index(target);
        if index == PointerMap::kMissing && file {
            return Ok(());
        }
        let prior = if index == PointerMap::kMissing {
            views.function_type(target).must()
        } else {
            views.remembered_type(index)
        };
        let target_type = views.function_type(target);
        let ty = views.file_written_type(&decl);
        let empty_definition =
            definition && ty.get().c_unprototyped() && ty.get().param_count() == 0;
        let empty_defined = target.get().defined.get()
            && target_type.must().get().c_unprototyped()
            && target_type.must().get().param_count() == 0;
        let conflict = || {
            Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"conflicting declarations of a C function with linkage",
                ),
            )
        };
        let Some(compatible) = views.compatible(prior, ty)? else {
            return Err(conflict());
        };
        if (empty_definition && prior.get().param_count() != 0)
            || (empty_defined && ty.get().param_count() != 0)
        {
            return Err(conflict());
        }
        let composite = compatible.composite()?;
        if !file {
            views.transfer_asm_label(function, target)?;
        }
        if index == PointerMap::kMissing {
            let global = views.global_scope();
            let file_declared = views
                .file_binding(global, CFileName::Function(target))
                .is_some_and(|binding| binding.get().entity.ptr() == target.identity().cast());
            views.remember_function(target, composite, file_declared)?;
            return Ok(());
        }
        views.update_remembered_type(index, composite);
        if file && !views.file_declared(index) {
            views.publish_type(function, ty);
            views.mark_file_declared(index);
        }
        Ok(())
    }
}
