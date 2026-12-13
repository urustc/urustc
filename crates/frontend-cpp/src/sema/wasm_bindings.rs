#![forbid(unsafe_code)]
//! Translation of dev/src/sema/wasm_bindings.cpp.

use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::ast_expressions_h::LiteralExpr;
use super::ast_types_h::{Attribute, AttributeKind, Declarator};
use super::entity_records_h::Entity;
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::pointer_map_h::PointerMap;
use super::semantic_unit_h::{SemanticGraph, WasmBindingField, WasmBindingView};
use super::string_literals_cpp::ReadLinkedStringCodeUnits;
use crate::compat::{byte_string::ByteString, derived::GraphRef, node::RefNode};
use std::ptr;

impl SemanticGraph<'_> {
    pub fn wasm_binding(&self, mut function: Option<&FunctionEntity>) -> WasmBindingView<'_> {
        let mut result = WasmBindingView::default();
        if self.wasm_bindings_empty() {
            return result;
        }
        while let Some(current) = function {
            let index = self.wasm_binding_index.find(ptr::from_ref(current).cast());
            if index != PointerMap::kMissing {
                let binding = self.wasm_binding_view(index as usize);
                if result.module.is_none() {
                    result.module = binding.module;
                }
                if result.import_name.is_none() {
                    result.import_name = binding.import_name;
                }
                if result.export_name.is_none() {
                    result.export_name = binding.export_name;
                }
            }
            function = current.primary.get();
        }
        result
    }
}

impl Analyzer<'_> {
    pub(super) fn wasm_binding_attributes(
        &self,
        entity: GraphRef<'_, Entity>,
        leading: Option<RefNode<'_, Attribute>>,
        mut declarator: Option<RefNode<'_, Declarator>>,
    ) -> Result<(), AnalyzerFailure> {
        let apply = |mut list: Option<RefNode<'_, Attribute>>| -> Result<(), AnalyzerFailure> {
            while let Some(attribute) = list {
                let kind = attribute.kind;
                let field = match kind {
                    AttributeKind::WasmImportModule => WasmBindingField::Module,
                    AttributeKind::WasmImportName => WasmBindingField::Import,
                    AttributeKind::WasmExportName => WasmBindingField::Export,
                    _ => {
                        list = attribute.get().next.get();
                        continue;
                    }
                };
                let Some(function) = entity.downcast::<FunctionEntity>() else {
                    return Err(Self::error(
                        self,
                        attribute.location,
                        super::analyzer_h::Message::new(
                            c"a Wasm function binding attribute requires a function",
                        ),
                    ));
                };
                let function = function.denotes.get().unwrap_or(function.get());
                if function.internal_linkage.get()
                    && !function.defined.get()
                    && kind != AttributeKind::WasmExportName
                {
                    return Err(Self::error(
                        self,
                        attribute.location,
                        super::analyzer_h::Message::new(c"a Wasm import requires external linkage"),
                    ));
                }
                let bad_name = || {
                    Self::error(
                        self,
                        attribute.location,
                        super::analyzer_h::Message::new(
                            c"a Wasm binding name requires an ordinary string literal",
                        ),
                    )
                };
                let Some(expression) = attribute
                    .get()
                    .expression
                    .get()
                    .and_then(|expression| expression.downcast::<LiteralExpr>())
                else {
                    return Err(bad_name());
                };
                let mut scratch = Vec::new();
                let Some((units, facts)) =
                    crate::compat::cpp_try!(ReadLinkedStringCodeUnits(expression, &mut scratch))
                else {
                    return Err(bad_name());
                };
                if facts.element != FundamentalType::Char
                    || !facts.suffix.is_empty()
                    || facts.numeric_escapes
                {
                    return Err(bad_name());
                }
                let mut name = ByteString::new();
                for i in 0..units.size() - 1 {
                    if units.unit(i) == 0 {
                        return Err(Self::error(
                            self,
                            attribute.location,
                            super::analyzer_h::Message::new(c"null byte in Wasm binding name"),
                        ));
                    }
                    crate::compat::cpp_try!(name.push_back(units.unit(i) as u8));
                }
                if !crate::compat::cpp_try!(self.graph_.set_wasm_binding_name(
                    function,
                    field,
                    name.as_bytes()
                )) {
                    return Err(Self::error(
                        self,
                        attribute.location,
                        super::analyzer_h::Message::new(
                            c"conflicting Wasm function binding declarations",
                        ),
                    ));
                }
                list = attribute.get().next.get();
            }
            Ok(())
        };
        crate::compat::cpp_try!(apply(leading));
        while let Some(current) = declarator {
            crate::compat::cpp_try!(apply(current.get().attributes.get()));
            declarator = current.get().nested.get();
        }
        Ok(())
    }
}
