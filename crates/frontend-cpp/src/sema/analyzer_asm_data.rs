#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_asm_data.cpp.
use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::ast_declarations_h::AsmDecl;
use super::fundamental_type_h::FundamentalType;
use super::semantic_graph_h::ScopeKind;
use super::string_literals_cpp::ReadLinkedAsmCodeUnits;
use crate::compat::byte_string::ByteString;
use crate::compat::node::Node;

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn asm_declaration(
        &self,
        decl: Node<'_, AsmDecl>,
        scope: ScopeKind,
        publish: impl FnOnce(&[u8]) -> Result<(), AnalyzerFailure>,
    ) -> Result<(), AnalyzerFailure> {
        if scope != ScopeKind::Namespace || self.template_depth_.get() != 0 {
            return Err(Self::error(
                self,
                decl.base_.location,
                super::analyzer_h::Message::new(c"an asm definition outside namespace scope"),
            ));
        }
        let mut units = Vec::new();
        if !crate::compat::cpp_try!(ReadLinkedAsmCodeUnits(decl, &mut units)).is_some_and(|facts| {
            facts.element == FundamentalType::Char && facts.suffix.is_empty() && !units.is_empty()
        }) {
            return Err(Self::error(
                self,
                decl.base_.location,
                super::analyzer_h::Message::new(
                    c"an asm definition needs an ordinary string literal",
                ),
            ));
        }
        let mut text = ByteString::new();
        crate::compat::cpp_try!(text.reserve(units.len() - 1));
        for unit_entry in units[..units.len() - 1].iter() {
            crate::compat::cpp_try!(text.push_back(*unit_entry as u8));
        }
        // Publish while the decoded units and the assembled bytes are still
        // owned here. Both success and allocation failure drop them in order.
        publish(text.as_bytes())
    }
}
