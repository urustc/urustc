#![forbid(unsafe_code)]
//! Translation of dev/src/sema/object_aliases.cpp.

use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::ast_expressions_h::LiteralExpr;
use super::ast_types_h::Attribute;
use super::entity_records_h::{Entity, EntityKind, VariableEntity};
use super::fundamental_type_h::FundamentalType;
use super::semantic_graph_h::ScopeKind;
use super::string_literals_cpp::ReadLinkedStringCodeUnits;
use super::target_model_h::is_darwin;
use crate::compat::{byte_string::ByteString, derived::GraphRef, node::RefNode};

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn object_alias_attribute(
        &self,
        entity: GraphRef<'a, Entity>,
        attribute: RefNode<'_, Attribute>,
    ) -> Result<(), AnalyzerFailure> {
        if (entity.kind() != EntityKind::Function && entity.kind() != EntityKind::Variable)
            || entity
                .owner
                .get()
                .is_none_or(|scope| scope.kind != ScopeKind::Namespace)
        {
            return Err(Self::error(
                self,
                attribute.location,
                super::analyzer_h::Message::new(
                    c"an alias attribute requires a namespace-scope function or variable",
                ),
            ));
        }
        if is_darwin(self.graph_.types.target()) {
            return Err(Self::error(
                self,
                attribute.location,
                super::analyzer_h::Message::new(
                    c"GNU object aliases are not supported by the Mach-O profile",
                ),
            ));
        }
        let bad_target = || {
            Self::error(
                self,
                attribute.location,
                super::analyzer_h::Message::new(
                    c"an alias target requires an ordinary string literal",
                ),
            )
        };
        let Some(expression) = attribute
            .get()
            .expression
            .get()
            .and_then(|expression| expression.downcast::<LiteralExpr>())
        else {
            return Err(bad_target());
        };
        let mut scratch = Vec::new();
        let Some((units, facts)) =
            crate::compat::cpp_try!(ReadLinkedStringCodeUnits(expression, &mut scratch))
        else {
            return Err(bad_target());
        };
        if facts.element != FundamentalType::Char || !facts.suffix.is_empty() {
            return Err(bad_target());
        }
        let mut target = ByteString::new();
        for i in 0..units.size() - 1 {
            if units.unit(i) == 0 {
                return Err(Self::error(
                    self,
                    attribute.location,
                    super::analyzer_h::Message::new(c"null byte in alias target"),
                ));
            }
            crate::compat::cpp_try!(target.push_back(units.unit(i) as u8));
        }
        if target.is_empty() {
            return Err(Self::error(
                self,
                attribute.location,
                super::analyzer_h::Message::new(c"empty alias target"),
            ));
        }
        if self.c_source_.get()
            && let Some(variable) = entity.downcast::<VariableEntity>()
            && variable.c_tentative().get()
        {
            variable.c_tentative().set(false);
            variable.defined.set(false);
        }
        if !crate::compat::cpp_try!(self.graph_.record_object_alias(
            entity,
            target.as_bytes(),
            attribute.location
        )) {
            return Err(Self::error(
                self,
                attribute.location,
                super::analyzer_h::Message::new(c"conflicting alias declarations"),
            ));
        }
        Ok(())
    }
}
