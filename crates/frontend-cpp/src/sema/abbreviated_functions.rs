//! Translation of dev/src/sema/abbreviated_functions.cpp.
#![forbid(unsafe_code)]

use super::analyzer_declarations_cpp::abbreviated_boundary::{Abbreviation, DeclarationShape};
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_declarations_h::{
    Decl, DeclKind, FunctionDecl, SimpleDecl, SpecialMemberDecl, TemplateDecl,
};
use super::generic_parameters_cpp::{has_invented_function_parameters, own_function_suffix};
use crate::compat::cpp_try;
use crate::compat::node::Must as _;
use crate::compat::node::Node;

impl<'g> Abbreviation<'g, '_> {
    #[inline(never)]
    pub(super) fn normalize_abbreviated(
        &self,
        decl: Node<'g, Decl>,
        written: Option<Node<'g, TemplateDecl>>,
    ) -> Result<bool, AnalyzerFailure> {
        // Kind Simple exactly, as the C++ tests: a bit-field declaration (kind
        // BitField) shares SimpleDecl's record.
        if decl.kind == DeclKind::Simple
            && let Some(simple) = decl.downcast::<SimpleDecl>()
            && simple.declarators.len() > 1
        {
            let mut any = false;
            for init in &simple.declarators {
                let suffix = own_function_suffix(init.declarator.get());
                any = any
                    || suffix.is_some_and(|suffix| {
                        has_invented_function_parameters(suffix.parameters.get())
                    });
            }
            if !any {
                return Ok(false);
            }
            for i in 0..simple.declarators.len() {
                let one = cpp_try!(self.copy_declarator_for_analysis(simple, i));
                cpp_try!(self.analyze_single(&one));
                self.publish_binding(one);
            }
            return Ok(true);
        }

        let Some(shape) = declaration_shape(decl) else {
            return Ok(false);
        };
        let declarator = shape.declarator();
        let Some(suffix) = own_function_suffix(declarator) else {
            return Ok(false);
        };
        let parameters = suffix.parameters.get();
        if !has_invented_function_parameters(parameters) {
            return Ok(false);
        }
        let written_head = written.map(|node| node.get().parameters.get().must());
        if written_head.is_some_and(|head| head.parameters.empty()) {
            return Err(Analyzer::error(
                self.analyzer(),
                decl.location,
                Message::new(c"an explicit specialization cannot introduce abbreviated parameters"),
            ));
        }
        let invented = cpp_try!(self.invent(parameters, written_head, decl.location));
        if invented.invalid_location() != 0 {
            return Err(Analyzer::error(
                self.analyzer(),
                invented.invalid_location().wrapping_sub(1),
                Message::new(c"decltype(auto) is not a function parameter placeholder"),
            ));
        }
        let signature = cpp_try!(self.replace_signature(declarator, suffix, &invented));
        let normalized = cpp_try!(self.with_signature(shape, signature));
        let location = written.map_or(decl.location, |written| written.base_.location);
        cpp_try!(self.analyze_template(&normalized, written, invented, location));
        self.publish_binding(normalized);
        Ok(true)
    }
}

fn declaration_shape(decl: Node<'_, Decl>) -> Option<DeclarationShape<'_>> {
    match decl.kind {
        DeclKind::Function => Some(DeclarationShape::Function(decl.cast::<FunctionDecl>())),
        DeclKind::SpecialMember => {
            Some(DeclarationShape::Special(decl.cast::<SpecialMemberDecl>()))
        }
        DeclKind::Simple => {
            let simple = decl.cast::<SimpleDecl>();
            if simple.declarators.len() == 1 {
                Some(DeclarationShape::Simple(simple))
            } else {
                None
            }
        }
        _ => None,
    }
}
