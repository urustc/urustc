//! Translation of dev/src/sema/declared_deduction_guides.cpp.
#![forbid(unsafe_code)]
use super::analyzer_h::{AnalyzerFailure, Message};
use super::class_deduction_guides_cpp::{
    DeclaredGuideRegistration, DeclaredGuideResult, DeclaredGuideSite, register_declared_guide,
};

/// Only this module can certify that the written guide result has passed
/// the original scope, access, and specialization shape gates.
pub(super) struct CheckedGuideResult<'ctx, 'arena>(DeclaredGuideResult<'ctx, 'arena>);

impl<'ctx, 'arena> CheckedGuideResult<'ctx, 'arena> {
    pub(super) fn into_result(self) -> DeclaredGuideResult<'ctx, 'arena> {
        self.0
    }
}

pub(super) fn declare_guide(site: DeclaredGuideSite<'_, '_>) -> Result<(), AnalyzerFailure> {
    if !site.enabled() {
        return Ok(());
    }
    let analyzer = site.owner();
    let decl = site.declaration();
    let location = decl.base_.location;
    let Some(target) = site.find_target()? else {
        return Err(analyzer.error(
            location,
            Message::new(c"a deduction guide must be declared in its class template's scope"),
        ));
    };
    if !target.access_matches() {
        return Err(analyzer.error(
            location,
            Message::new(c"a deduction guide must have its class template's access"),
        ));
    }
    let result = target.result();
    let syntax = result.syntax();
    let name = if syntax.declarator.is_null() && syntax.specifiers.len() == 1 {
        result.specifier_name()
    } else {
        None
    };
    let Some(name) = name else {
        return Err(analyzer.error(
            location,
            Message::new(c"a deduction guide requires a class template specialization result"),
        ));
    };
    if name.components.len() != 1
        || name.last_component().identifier_ptr() != decl.name.ptr()
        || !name.last_component().has_arguments
    {
        return Err(analyzer.error(
            location,
            Message::new(c"a deduction guide result must name its class template"),
        ));
    }
    match register_declared_guide(CheckedGuideResult(result))? {
        DeclaredGuideRegistration::WrongClass => Err(analyzer.error(
            location,
            Message::new(c"a deduction guide result must specialize its class template"),
        )),
        DeclaredGuideRegistration::Duplicate => Err(analyzer.error(
            location,
            Message::new(c"equivalent deduction guides in one translation unit"),
        )),
        DeclaredGuideRegistration::Added => Ok(()),
    }
}
