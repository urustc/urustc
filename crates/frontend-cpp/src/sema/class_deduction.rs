//! Translation of dev/src/sema/class_deduction.cpp.
#![forbid(unsafe_code)]

use super::analysis_records_h::Resolution;
use super::analyzer_declarations_cpp::deduction_queries::{
    Arguments, Braced, Class, Declared, Deduced, Guides, Query, WrittenName,
};
use super::analyzer_h::AnalyzerFailure;
use super::ast_expressions_h::ExprKind;
use super::semantic_types_h::Type;
use crate::compat::node::Must as _;

pub(super) fn deduce_class_declaration<'a, 'id>(
    query: Query<'_, 'a, 'id>,
    declaration: Declared<'_, 'a, 'id>,
    location: u32,
) -> Result<Option<&'a Type>, AnalyzerFailure> {
    let mut declarator = declaration.syntax().get().declarator.get();
    while let Some(layer) = declarator {
        if !layer.pointers.empty() || !layer.suffixes.empty() {
            query.error(
                location,
                c"a deduced class placeholder requires a plain object declarator",
            )?;
            return Ok(None);
        }
        declarator = layer.get().nested.get();
    }
    if query.class_scope() && !declaration.is_static() {
        query.error(
            location,
            c"a deduced class placeholder cannot declare a non-static member",
        )?;
        return Ok(None);
    }
    query.with_written(declaration, |written, arguments, list| {
        let ty = if query.dependent() {
            query.dependent_cast(declaration, arguments, list, location)?
        } else {
            deduce_class_type(
                query,
                declaration.class(),
                arguments,
                location,
                written.is_copy(),
                list,
            )?
        };
        match ty {
            Some(ty) => query.qualify(declaration, ty),
            None => Ok(None),
        }
    })
}

pub(super) fn deduction_template<'a, 'id>(
    query: Query<'_, 'a, 'id>,
    written: WrittenName<'a, 'id>,
) -> Result<Option<&'a Type>, AnalyzerFailure> {
    let Some(name) = written.single_name() else {
        return Ok(None);
    };
    if name.has_arguments() {
        return Ok(None);
    }
    let found = query.lookup(name)?;
    if !found.found() || found.ambiguous() {
        return Ok(None);
    }
    let templ = query.template_name_type(found)?;
    Ok(templ
        .filter(|ty| ty.template_template_parameter() || ty.class_entity())
        .map(|ty| ty.as_ref()))
}

fn class_deduction_copy_source<'a, 'id>(
    query: Query<'_, 'a, 'id>,
    templ: Class<'a, 'id>,
    source: Class<'a, 'id>,
) -> Result<bool, AnalyzerFailure> {
    if source.has_pattern(templ) {
        return Ok(true);
    }
    let Some(source) = query.require_complete(source)? else {
        return Ok(false);
    };
    let mut base = source.first_base();
    while let Some(entry) = base {
        if let Some(parent) = entry.class()
            && class_deduction_copy_source(query, templ, parent)?
        {
            return Ok(true);
        }
        base = entry.next();
    }
    Ok(false)
}

pub(super) fn deduce_class_type<'a, 'id>(
    query: Query<'_, 'a, 'id>,
    templ: Class<'a, 'id>,
    arguments: Arguments<'_, 'a, 'id>,
    location: u32,
    copy_initialization: bool,
    list: Option<Braced<'a, 'id>>,
) -> Result<Option<Deduced<'a, 'id>>, AnalyzerFailure> {
    for i in 0..arguments.len() {
        let argument = arguments.at(i);
        if let Some(braced) = argument.braced() {
            query.braced_argument(braced)?;
        } else {
            query.typed(argument)?;
        }
    }
    if query.failed() {
        return Ok(None);
    }
    let mut candidates = query.candidates(templ)?;
    if copy_initialization && list.is_none() {
        candidates.retain_implicit();
    }
    let mut chosen = query.chosen();
    let mut resolution = Resolution::NoViable;
    let mut skip_list = false;
    if list.is_some() && arguments.len() == 1 {
        let argument = arguments.at(0);
        if argument.kind() != ExprKind::BracedInit
            && let Some(source) = argument.source_class()
        {
            skip_list = class_deduction_copy_source(query, templ, source)?;
        }
    }
    if let Some(list) = list.filter(|_| !skip_list) {
        let mut first_phase = Guides::empty();
        let mut default_constructor = false;
        for guide in candidates.iter() {
            if query.initializer_list_constructor(guide) {
                first_phase.push(guide)?;
            }
            let Some(parameters) = guide.constructor_parameters() else {
                continue;
            };
            let mut defaults = true;
            for i in 0..parameters.len() {
                defaults = defaults && parameters.has_default(i);
            }
            default_constructor = default_constructor || defaults;
        }
        if (!arguments.empty() || !default_constructor) && !first_phase.is_empty() {
            resolution = query.resolve_list(list, &mut first_phase, &mut chosen)?;
        }
    }
    if resolution == Resolution::NoViable {
        resolution = query.resolve(arguments, &mut candidates, &mut chosen)?;
    }
    if resolution != Resolution::Selected {
        query.error(
            location,
            c"class template argument deduction has no unique viable candidate",
        )?;
        return Ok(None);
    }
    let selected = chosen.selected().must();
    if copy_initialization && list.is_some() && selected.explicit() {
        query.error(
            location,
            c"an explicit deduction guide selected in copy-list initialization",
        )?;
        return Ok(None);
    }
    Ok(selected.result_type())
}
