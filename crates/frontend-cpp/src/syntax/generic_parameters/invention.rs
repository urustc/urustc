//! Translation of dev/src/syntax/generic_parameters.cpp.
#![forbid(unsafe_code)]

use super::ast_types_h::{
    DeclSpecKind, DeclSpecifier, Declarator, DeclaratorSuffix, DeclaratorSuffixKind, PackPosition,
    ParameterClause, ParameterDeclaration, TemplateParameterKind, TemplateParameterList,
};
use super::generic_parameters_h::{GenericParametersFailure, InventedFunctionParametersSafe};
use super::identifier_table_h::IdentifierInterner;
use super::parser_declarators::generic_storage::SignatureStorage;
use super::small_list_h::SmallList;
use super::token_kind_h::TokenKind;
use crate::compat::node::RefNode;
use crate::compat::{BadAlloc, decimal};
use std::ptr;

fn Placeholder(specifier: &DeclSpecifier) -> bool {
    (specifier.kind == DeclSpecKind::Keyword && specifier.keyword == TokenKind::KW_AUTO)
        || specifier.kind == DeclSpecKind::ConstrainedAuto
}

#[inline]
pub(super) fn own_function_suffix<'g>(
    mut declarator: Option<RefNode<'g, Declarator>>,
) -> Option<&'g DeclaratorSuffix> {
    let mut own = None;
    while let Some(current) = declarator {
        let current = current.get();
        if let Some(suffix) = current.suffixes.get(0) {
            own = Some(suffix);
        } else if !current.pointers.empty() {
            own = None;
        }
        declarator = current.nested.get();
    }
    own.filter(|suffix| suffix.kind == DeclaratorSuffixKind::Function)
}

#[inline]
pub(super) fn has_invented_function_parameter(
    parameter: RefNode<'_, ParameterDeclaration>,
) -> bool {
    parameter.specifiers.iter().any(Placeholder)
}

#[inline]
pub(super) fn has_invented_function_parameters(
    parameters: Option<RefNode<'_, ParameterClause>>,
) -> bool {
    if let Some(list) = parameters {
        for parameter in &list.parameters {
            if has_invented_function_parameter(parameter.get().expect("linked parameter")) {
                return true;
            }
        }
    }
    false
}

#[inline(never)]
pub(super) fn invent_function_parameters_safe<'g>(
    mut storage: SignatureStorage<'_, 'g>,
    identifiers: &'g dyn IdentifierInterner,
    parameters: Option<RefNode<'g, ParameterClause>>,
    head: Option<RefNode<'g, TemplateParameterList>>,
    site: u32,
) -> Result<InventedFunctionParametersSafe<'g>, GenericParametersFailure> {
    let mut result = InventedFunctionParametersSafe::default();
    let Some(parameters) = parameters else {
        return Ok(result);
    };
    let mut invented = SmallList::<_, 4>::new();
    let mut normalized = None;
    let explicit_count = head.map_or(0, |head| head.parameters.len());
    for (i, parameter) in parameters.get().parameters.iter().enumerate() {
        let parameter = parameter.get().expect("invented parameter source");
        for (j, specifier) in parameter.get().specifiers.iter().enumerate() {
            if !Placeholder(specifier) {
                continue;
            }
            if specifier.kind == DeclSpecKind::ConstrainedAuto
                && specifier.keyword != TokenKind::KW_AUTO
            {
                result.invalid_location = specifier.location.wrapping_add(1);
                return Ok(result);
            }
            if normalized.is_none() {
                normalized = Some(storage.copy_parameter_row(parameters)?);
            }
            let kind = if specifier.kind == DeclSpecKind::ConstrainedAuto {
                TemplateParameterKind::ConstrainedType
            } else {
                TemplateParameterKind::Type
            };
            let mut pack = false;
            let mut children = parameter.declarator.get();
            while let Some(declarator) = children {
                pack = pack || declarator.pack.get() != PackPosition::None;
                children = declarator.get().nested.get();
            }
            let mut spelling = decimal::unsigned(site as u64)?;
            spelling.insert_prefix(b" auto:")?;
            spelling.append(b":")?;
            {
                let mut count = decimal::unsigned(
                    (explicit_count as usize).wrapping_add(invented.len()) as u64,
                )?;
                let total = spelling.len() + count.len();
                if total > spelling.capacity() && total <= count.capacity() {
                    count.insert_prefix(spelling.as_bytes())?;
                    spelling.move_assign(count);
                } else {
                    spelling.append(count.as_bytes())?;
                }
            }
            let name = identifiers.intern_bytes(spelling.as_bytes())?;
            let constraint = (kind == TemplateParameterKind::ConstrainedType).then_some(specifier);
            let type_copy = storage.store_type(kind, pack, specifier.location, name, constraint)?;
            invented.push(type_copy)?;
            let copy = storage.normalize_parameter(parameter, j, name, specifier.location)?;
            normalized
                .as_mut()
                .expect("copied parameter row")
                .replace(i, copy);
            break;
        }
    }
    if invented.is_empty() {
        return Ok(result);
    }
    let location = head.map_or(site, |head| head.location);
    result.head = Some(storage.join_head(head, location, invented.as_slice())?);
    result.parameters = Some(
        storage.publish_parameters(parameters, normalized.expect("normalized parameter row"))?,
    );
    Ok(result)
}

#[inline(never)]
pub(super) fn with_function_parameters<'g>(
    storage: &mut SignatureStorage<'_, 'g>,
    declarator: Option<RefNode<'g, Declarator>>,
    suffix: &DeclaratorSuffix,
    parameters: Option<RefNode<'g, ParameterClause>>,
) -> Result<Option<RefNode<'g, Declarator>>, BadAlloc> {
    let Some(declarator) = declarator else {
        return Ok(None);
    };
    let nested =
        with_function_parameters(storage, declarator.get().nested.get(), suffix, parameters)?;
    let mut suffixes = None;
    for (i, current) in declarator.suffixes.iter().enumerate() {
        if ptr::eq(current, suffix) {
            suffixes = Some(storage.replace_suffix_parameters(declarator, i, parameters)?);
            break;
        }
    }
    if suffixes.is_none() && nested == declarator.get().nested.get() {
        return Ok(Some(declarator));
    }
    Ok(Some(
        storage.publish_declarator(declarator, nested, suffixes)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::super::arena_h::{Arena, MonotonicArena};
    use super::super::ast_names_h::Name;
    use super::super::ast_types_h::TemplateParameter;
    use super::super::generic_parameters_h::{
        InventFunctionParametersSafe, WithFunctionParametersSafe,
    };
    use super::super::identifier_table_h::IdentifierTable;
    use super::*;
    use crate::compat::node::OptRef;
    use crate::compat::stage::StageArena;

    #[test]
    fn invention_preserves_source_links_and_replaces_only_the_selected_suffix() {
        let mut names = Arena::new();
        let identifiers = IdentifierTable::new(MonotonicArena::from_mut(&mut names)).unwrap();
        let mut tree = Arena::new();
        let arena = MonotonicArena::from_mut(&mut tree);
        let mut storage = StageArena::from_monotonic(arena);

        let explicit = storage
            .alloc_zeroed::<TemplateParameter>()
            .unwrap()
            .publish_ref();
        let mut written = storage
            .reserve_array::<OptRef<TemplateParameter>>(1)
            .unwrap();
        written.at(0).set_ref(|slot| slot, Some(explicit));
        let mut head = storage.alloc_zeroed::<TemplateParameterList>().unwrap();
        head.set(|h| &h.location, 23);
        head.set_opt_ref_list(|h| &h.parameters, written.publish());
        let head = head.publish_ref();

        let concept = storage.alloc_zeroed::<Name>().unwrap().publish_ref();
        let mut specifier = storage.alloc_zeroed::<DeclSpecifier>().unwrap();
        specifier.update_tagged_head(
            |s| &s.head,
            |h| {
                h.kind = DeclSpecKind::ConstrainedAuto;
                h.keyword = TokenKind::KW_AUTO;
                h.location = 29;
            },
        );
        specifier.set_tagged_r1(|s| &s.head, Some(concept));
        let mut source = storage.alloc_zeroed::<ParameterDeclaration>().unwrap();
        source.set_list_cell(|p| &p.specifiers, specifier.into_single_slice());
        let source = source.publish_ref();
        let other = storage
            .alloc_zeroed::<ParameterDeclaration>()
            .unwrap()
            .publish_ref();
        let mut row = storage
            .reserve_array::<OptRef<ParameterDeclaration>>(2)
            .unwrap();
        row.at(0).set_ref(|slot| slot, Some(other));
        row.at(1).set_ref(|slot| slot, Some(source));
        let mut clause = storage.alloc_zeroed::<ParameterClause>().unwrap();
        clause.set_opt_ref_list(|p| &p.parameters, row.publish());
        let clause = clause.publish_ref();

        let result =
            InventFunctionParametersSafe(arena, &identifiers, Some(clause), Some(head), 31)
                .unwrap();
        let joined = result.head.unwrap().get();
        assert_eq!(joined.location, 23);
        assert_eq!(joined.parameters.len(), 2);
        assert!(joined.parameters.get_node(0) == Some(explicit));
        let invented = joined.parameters.get_node(1).unwrap().get();
        assert_eq!(invented.kind, TemplateParameterKind::ConstrainedType);
        assert_eq!(invented.specifiers.get(0).unwrap().kind, DeclSpecKind::Name);
        assert!(invented.specifiers.get(0).unwrap().name() == Some(concept));
        let identifier = invented.name.get().unwrap();
        assert_eq!(identifier.spelling_bytes(), b" auto:31:1");
        let normalized = result.parameters.unwrap();
        assert!(normalized != clause);
        assert!(normalized.parameters.get_node(0) == Some(other));
        let replacement = normalized.parameters.get_node(1).unwrap().get();
        assert!(replacement.specifiers.begin() != source.specifiers.begin());
        let name = replacement.specifiers.get(0).unwrap().name().unwrap().get();
        assert_eq!(name.location, 29);
        assert!(ptr::eq(
            name.components.get(0).unwrap().identifier().unwrap(),
            identifier
        ));
        assert_eq!(
            source.specifiers.get(0).unwrap().kind,
            DeclSpecKind::ConstrainedAuto
        );
        assert!(source.specifiers.get(0).unwrap().name() == Some(concept));

        let mut suffixes = storage.reserve_array::<DeclaratorSuffix>(2).unwrap();
        suffixes.at(0).set_ref(|s| &s.parameters, Some(clause));
        suffixes.at(1).set_ref(|s| &s.parameters, Some(clause));
        let mut declarator = storage.alloc_zeroed::<Declarator>().unwrap();
        declarator.set_list(|d| &d.suffixes, suffixes.publish());
        let declarator = declarator.publish_ref();
        let selected = declarator.suffixes.get(1).unwrap();
        let changed =
            WithFunctionParametersSafe(arena, Some(declarator), selected, Some(normalized))
                .unwrap()
                .unwrap();
        assert!(changed != declarator);
        assert!(changed.suffixes.get(0).unwrap().parameters.get() == Some(clause));
        assert!(changed.suffixes.get(1).unwrap().parameters.get() == Some(normalized));
        assert!(selected.parameters.get() == Some(clause));
    }
}
