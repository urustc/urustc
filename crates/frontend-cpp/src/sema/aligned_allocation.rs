//! Translation of dev/src/sema/aligned_allocation.cpp.
#![forbid(unsafe_code)]

use super::analysis_records_h::Resolution;
use super::analyzer_construction_cpp::allocation_queries::{
    Arguments, Class, Function, Lookup, New, Overloads, Query, TypeId,
};
use super::analyzer_h::AnalyzerFailure;
use super::fundamental_type_h::FundamentalType;
use super::lookup_h::LookupFilter;
use super::semantic_types_h::TypeKind;
use super::target_model_h::default_new_alignment;
use super::token_kind_h::TokenKind;
use crate::compat::vector;

pub(super) fn alignment_type<'id>(
    query: Query<'_, '_, 'id>,
) -> Result<Option<TypeId<'id>>, AnalyzerFailure> {
    if !query.cxx17() || query.cached_alignment().is_some() {
        return Ok(query.cached_alignment());
    }
    let space = query.qualified(
        query.global_scope(),
        query.std_key(),
        LookupFilter::Namespace,
    )?;
    if !space.found() {
        return Ok(None);
    }
    let Some(scope) = space.namespace() else {
        return Ok(None);
    };
    let key = query.special_key(c"align_val_t")?;
    let found = query.qualified(scope, key, LookupFilter::Ordinary)?;
    if found.found()
        && !found.ambiguous()
        && let Some(ty) = found.binding_type()
    {
        let unqualified = ty.unqualified();
        if unqualified.kind() == TypeKind::Enum {
            query.cache_alignment(unqualified);
        }
    }
    Ok(query.cached_alignment())
}

pub(super) fn note_allocation_alignment<'id>(
    query: Query<'_, '_, 'id>,
    function: Function<'id>,
) -> Result<(), AnalyzerFailure> {
    if !query.cxx17() {
        return Ok(());
    }
    let Some(alignment) = alignment_type(query)? else {
        return Ok(());
    };
    let ty = function.signature();
    for i in 1..ty.parameter_count().min(3) {
        if ty.parameter(i).unqualified() == alignment {
            function.set_alignment_parameter(i as u8);
        }
    }
    Ok(())
}

fn fill<'id>(set: &Overloads<'_, '_, 'id>, found: Lookup<'id>) -> Result<(), AnalyzerFailure> {
    set.clear();
    let mut node = found.functions();
    while let Some(entry) = node {
        set.push(entry.function())?;
        node = entry.next();
    }
    Ok(())
}

pub(super) fn allocation_function<'id>(
    query: Query<'_, '_, 'id>,
    expr: New<'_, 'id>,
    entity: Option<Class<'id>>,
    arguments: &mut Arguments<'_, 'id>,
    bound: bool,
) -> Result<Option<Function<'id>>, AnalyzerFailure> {
    let location = expr.location();
    let key = if expr.is_array() {
        query.new_array_key()
    } else {
        query.operator_key(TokenKind::KW_NEW)?
    };
    let mut found = query.empty_lookup();
    let mut naming = None;
    if !expr.global()
        && let Some(entity) = entity
        && let Some(scope) = entity.scope()
    {
        found = query.qualified(scope, key, LookupFilter::Ordinary)?;
        if found.found() {
            naming = Some(entity);
        }
    }
    if found.ambiguous() {
        query.substitution_error(location, c"ambiguous class allocation function name")?;
        return Ok(None);
    }
    let set = query.overloads();
    if !found.found() && bound {
        let lexical = query.lexical_limit();
        query.set_lexical_limit(true);
        let declared = query.global(key)?;
        query.set_lexical_limit(lexical);
        if !declared.found() || !declared.is_function() {
            return Err(query.error(location, c"no allocation function for the new-expression"));
        }
        fill(&set, declared)?;
        let mut declared_candidate = query.candidate();
        let declared_resolution = set.resolve(arguments, &mut declared_candidate)?;
        if declared_resolution == Resolution::NoViable && expr.implicit_alignment() != 0 {
            let mut fallback = Vec::new();
            vector::push(&mut fallback, arguments.at(0))?;
            let mut i = 0;
            while i + 2 < arguments.len() {
                vector::push(&mut fallback, arguments.at(i + 2))?;
                i += 1;
            }
            if set
                .best_fallback(&mut fallback, location)?
                .function()
                .is_none()
            {
                return Ok(None);
            }
        } else if declared_resolution != Resolution::Selected
            && set.best(arguments, location)?.function().is_none()
        {
            return Ok(None);
        }
    }
    if !found.found() {
        found = query.global(key)?;
    }
    if !found.found() || !found.is_function() {
        return Err(query.error(location, c"no allocation function for the new-expression"));
    }
    fill(&set, found)?;
    let mut chosen = query.candidate();
    let mut resolution = set.resolve(arguments, &mut chosen)?;
    if resolution == Resolution::NoViable && expr.implicit_alignment() != 0 {
        let mut i = 0;
        while i + 2 < arguments.len() {
            let argument = arguments.at(i + 2);
            arguments.set(i + 1, argument);
            i += 1;
        }
        arguments.shrink_one();
        expr.clear_implicit_alignment();
        resolution = set.resolve(arguments, &mut chosen)?;
    }
    if resolution != Resolution::Selected {
        chosen = set.best(arguments, location)?;
    }
    let Some(function) = chosen.function() else {
        return Ok(None);
    };
    note_allocation_alignment(query, function)?;
    query.check_not_deleted(function, location)?;
    query.check_access(function, found, naming, location)?;
    query.convert_arguments(arguments, function.signature(), &chosen)?;
    let mut i = arguments.len();
    while function.has_defaults() && i < function.signature().parameter_count() {
        query.instantiate_default(function, i)?;
        i += 1;
    }
    query.odr_use(function)?;
    if !function.nothrow() {
        query.mark_potentially_throwing();
    }
    Ok(Some(function))
}

pub(super) fn usual_deallocation<'id>(
    query: Query<'_, '_, 'id>,
    functions: Option<super::analyzer_construction_cpp::allocation_queries::FunctionRow<'id>>,
    object: Option<TypeId<'id>>,
) -> Result<Option<Function<'id>>, AnalyzerFailure> {
    let void = query.fundamental(FundamentalType::Void);
    let pointer = query.pointer(void)?;
    let size_type = query.fundamental(FundamentalType::UnsignedLongInt);
    let alignment = if query.cxx17() {
        alignment_type(query)?
    } else {
        None
    };
    let (mut bytes, mut align) = (0, 0);
    let over_aligned = if let (Some(_), Some(object)) = (alignment, object) {
        query.type_size(object, &mut bytes, &mut align)?
            && align > u64::from(default_new_alignment(query.target()))
    } else {
        false
    };
    for group in 0..if alignment.is_none() { 1 } else { 2 } {
        let aligned = alignment.is_some()
            && if group == 0 {
                over_aligned
            } else {
                !over_aligned
            };
        for sized in 0..2 {
            let mut node = functions;
            while let Some(entry) = node {
                let function = entry.function();
                let ty = function.signature();
                if !(ty.variadic()
                    || ty.parameter_count() != 1 + sized + u32::from(aligned)
                    || ty.parameter(0) != pointer
                    || (sized != 0
                        && (ty.parameter(1) != size_type || (!function.member() && !aligned)))
                    || (aligned && Some(ty.parameter(1 + sized).unqualified()) != alignment))
                {
                    note_allocation_alignment(query, function)?;
                    return Ok(Some(function));
                }
                node = entry.next();
            }
        }
    }
    Ok(None)
}
