//! Translation of dev/src/syntax/ast_clone_lambdas.cpp.
#![forbid(unsafe_code)]
use super::ast_clone_cpp::Cloner;
use super::ast_clone_h::{CloneFailure, CloneThrown};
use super::ast_h::*;
use super::identifier_table_h::Identifier;
use super::small_list_h::SmallList;
use crate::compat::node::{Node, OptRef, RefNode};
use crate::compat::{BadAlloc, CppDefault, vector};
use std::mem::MaybeUninit;

#[derive(Clone, Copy)]
struct IdentSlot<'ident>(&'ident Identifier);

impl CppDefault for IdentSlot<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

fn ParameterName(parameter: &TemplateParameter) -> Option<&Identifier> {
    if parameter.kind != TemplateParameterKind::NonType {
        return parameter.name.get();
    }
    let mut next = parameter.declarator.get();
    while let Some(declarator) = next {
        let declarator = declarator.get();
        if let Some(name) = declarator.name.get() {
            return name.get().last_component().identifier();
        }
        next = declarator.nested.get();
    }
    None
}

impl<'out, 'exp, 'ident: 'out, E: CloneThrown> Cloner<'_, 'out, 'exp, 'ident, E> {
    // Keep the exact source shadow and rename order. The same scoped walk
    // also accepts the one already linked parameter, so the policy no longer
    // manufactures a raw stack TemplateParameterList.
    fn shadow_lambda_parameter_rows<'row: 'ident>(
        &mut self,
        parameters: impl IntoIterator<Item = RefNode<'row, TemplateParameter>>,
    ) -> Result<usize, CloneFailure<E>> {
        let mut names = SmallList::<IdentSlot<'ident>, 4>::new();
        for parameter in parameters {
            let Some(name) = ParameterName(parameter.get()) else {
                continue;
            };
            crate::compat::cpp_try!(vector::push(
                &mut self.state.shadows_,
                (Some(name), if parameter.is_pack() { -2 } else { -1 })
            ));
            crate::compat::cpp_try!(names.push(IdentSlot(name)));
        }
        crate::compat::cpp_try!(vector::insert_fill(
            &mut self.state.renames_,
            0,
            names.len(),
            (None, None)
        ));
        for (i, slot) in names.iter().enumerate() {
            self.state.renames_[i] = (Some(slot.0), Some(slot.0));
        }
        Ok(names.len())
    }

    fn shadow_lambda_parameters<'src: 'ident>(
        &mut self,
        list: &'src OptRef<TemplateParameterList>,
    ) -> Result<usize, CloneFailure<E>> {
        if self.state.expander_.is_none() {
            return Ok(0);
        }
        let Some(list) = list.get() else {
            return Ok(0);
        };
        self.shadow_lambda_parameter_rows(
            list.get()
                .parameters
                .iter()
                .map(|entry| entry.get().expect("null lambda template parameter")),
        )
    }

    // Replay the nested demand before deciding whether the current declarator
    // is shared. The result borrows the same links and the cloner's arena.
    pub(super) fn restored_parameter_name<'src: 'out>(
        &mut self,
        cloned: Option<RefNode<'out, Declarator>>,
        source: Option<RefNode<'src, Declarator>>,
    ) -> Result<Option<RefNode<'out, Declarator>>, BadAlloc> {
        let Some(source) = source else {
            return Ok(cloned);
        };
        let current = cloned.expect("cloned lambda declarator");
        let current_record = current.get();
        let source_record = source.get();
        let nested = crate::compat::cpp_try!(
            self.restored_parameter_name(current_record.nested.get(), source_record.nested.get())
        );
        if current_record.name.ptr() == source_record.name.ptr()
            && nested.map_or(std::ptr::null_mut(), RefNode::as_ptr) == current_record.nested.ptr()
        {
            return Ok(cloned);
        }
        Ok(Some(crate::compat::cpp_try!(
            self.copy_restored_lambda_declarator(current, source_record.name.get(), nested)
        )))
    }

    #[inline(never)]
    pub(super) fn lambda_template_parameters<'src: 'ident>(
        &mut self,
        list: Option<RefNode<'src, TemplateParameterList>>,
    ) -> Result<Option<RefNode<'out, TemplateParameterList>>, CloneFailure<E>> {
        let Some(list) = list else {
            return Ok(None);
        };
        let mut output = self.begin_lambda_template(list);
        let shadows = output.cloner().state.shadows_.len();
        let mut renamed = 0;
        for index in 0..list.parameters.len() {
            crate::compat::cpp_try!(output.parameter(index, |cloner, original| {
                if cloner.state.expander_.is_some() {
                    renamed +=
                        crate::compat::cpp_try!(cloner.shadow_lambda_parameter_rows([original]));
                }
                Ok(())
            }));
        }
        output.cloner().state.renames_.drain(..renamed);
        output.cloner().state.shadows_.truncate(shadows);
        Ok(Some(crate::compat::cpp_try!(output.finish())))
    }

    pub(super) fn deferred_constraint_policy<'src: 'ident>(
        &mut self,
        source: Option<Node<'src, Expr>>,
    ) -> Result<Option<Node<'out, Expr>>, CloneFailure<E>> {
        let defer_packs = source.is_some() && self.state.collecting_.is_none();
        self.clone_constraint_with_pack_policy(source, defer_packs)
    }

    #[inline(never)]
    pub(super) fn lambda<'src: 'ident>(
        &mut self,
        source: Node<'src, LambdaExpr>,
    ) -> Result<Node<'out, LambdaExpr>, CloneFailure<E>> {
        let mut output = crate::compat::cpp_try!(self.begin_lambda(source));
        let source = source.get();
        crate::compat::cpp_try!(output.captures());
        let shadows = output.cloner().state.shadows_.len();
        crate::compat::cpp_try!(output.template_parameters());
        let renamed = crate::compat::cpp_try!(
            output
                .cloner()
                .shadow_lambda_parameters(&source.template_parameters)
        );
        let packs = output.cloner().state.parameter_packs_.len();
        crate::compat::cpp_try!(output.parameter_clauses());
        if output.cloner().state.parameter_packs_.len() > packs {
            crate::compat::cpp_try!(output.parameter_packs(packs));
        }
        // A parameter pack still declared by this lambda has no elements.
        if output.cloner().state.expander_.is_some() {
            crate::compat::cpp_try!(output.with_parameters(
                |cloner, parameters, source_parameters| {
                    if let Some(parameters) = parameters {
                        for parameter in &parameters.get().parameters {
                            let parameter = parameter.get().expect("null lambda parameter");
                            if let Some(declarator) = parameter.get().declarator.get()
                                && declarator.pack.get() != PackPosition::None
                            {
                                crate::compat::cpp_try!(
                                    cloner.shadow_lambda_declarator(declarator, source_parameters)
                                );
                            }
                        }
                    }
                    Ok::<(), CloneFailure<E>>(())
                }
            ));
        }
        crate::compat::cpp_try!(output.noexcept_operand());
        if !source.throw_types.empty() {
            crate::compat::cpp_try!(output.throw_types());
        }
        crate::compat::cpp_try!(output.trailing_and_attributes());
        crate::compat::cpp_try!(output.constraints());
        let mut initialized = 0;
        for capture in &source.captures {
            if !capture.initializer.is_null() {
                let name = capture.name.get();
                crate::compat::cpp_try!(vector::insert_fill(
                    &mut output.cloner().state.renames_,
                    0,
                    1,
                    (name, name)
                ));
                crate::compat::cpp_try!(vector::push(
                    &mut output.cloner().state.shadows_,
                    (name, -1)
                ));
                initialized += 1;
            }
        }
        crate::compat::cpp_try!(output.body());
        let cloner = output.cloner();
        cloner.state.renames_.drain(..initialized + renamed);
        cloner.state.parameter_packs_.truncate(packs);
        cloner.state.shadows_.truncate(shadows);
        Ok(output.finish())
    }
}
