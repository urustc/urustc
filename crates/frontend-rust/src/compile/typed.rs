//! The typed views and the lowered program: every check of a crate in
//! rustc's order, then what the request wants of it.

use super::checking::{self, CheckError};
use super::expansion::expand_crate;
use super::{Compiled, Host, Products, Request, Source, Stopped, Until, View, lowering, report};
use crate::bodies;
use crate::configuration::Platform;
use crate::expand::Expanded;
use crate::lints::Linter;
use crate::loans;
use crate::metadata::asked::Asked;
use crate::names::Crate;
use crate::ownership;
use crate::regions::{self, Regions};
use crate::types::{self, SemanticLevel, Typed};
use std::io::{self, Write};

/// Types the crate, checks it as far as the request goes and writes its
/// records or lowers it.
pub(super) fn compile(
    source: Source,
    request: &Request,
    host: &mut dyn Host,
    out: &mut dyn Write,
) -> Compiled<Products> {
    let view = request.view;
    let expanded = expand_crate(source, request, host, false)?;
    host.resolved();
    if request.until == Until::Names {
        return Err(Stopped::Error);
    }
    let located = |file, offset, message| report::located(expanded, (file, offset, message));
    // The types, body, LowIR and layout views check the item attribute
    // contracts (the layout view's representation hints among them); the
    // views but layouts build and lint bodies.
    let mut linter =
        (!matches!(view, View::Patterns | View::Regions)).then(|| Linter::new(expanded));
    let found = (linter.as_mut())
        .map(|linter| checking::declarations(linter, request))
        .transpose();
    let deprecations = found
        .map_err(|error| report::lint(expanded, error))?
        .flatten();
    if view == View::Layouts {
        linter = None;
    }
    let k = &expanded.krate;
    // The target census reports the graph's declarations and stops: an
    // analysis, never a build.
    if request.wants.census
        && let Some(linter) = &linter
    {
        return Ok(Products {
            census: Some(crate::isa::census(k, &linter.linkage, request.platform)),
            ..Products::default()
        });
    }
    // An executable selects its `main` between the item signatures and
    // the bodies, as rustc checks the entry before `typeck`.
    let session = request.session.as_deref();
    let executable = request.library.is_none() && session.is_none_or(|session| session.program);
    let (mut checked_linter, checked, entry) =
        checking::type_crate(expanded, (view, executable), linter, deprecations.as_ref());
    let (typed, mut held) = checked.map_err(|error| report::typing(expanded, &error))?;
    let mut typed = Box::new(typed);
    // Promotion reads the attribute contracts' promotable `const fn`s.
    if let Some(linter) = &checked_linter {
        typed.promotable = linter.promotable.clone();
        checking::settle_tracked(k, linter, &mut typed);
    }
    checking::between(
        expanded,
        &mut typed,
        checked_linter.as_mut(),
        view,
        request.library(),
    )?;
    if view == View::Regions {
        let checked = regions::check_crate(k, &typed);
        let checked = checked.map_err(|e| located(e.file, e.offset, e.message))?;
        write_unbuilt((view, request.platform), k, &typed, Some(&checked), out)?;
        return kept(expanded, typed);
    }
    // Only the combined checked program crosses into LowIR.
    let mut retained = None;
    let mut unmet = Vec::new();
    if view == View::Loans || view.is_program() {
        match regions::check_retained(k, &typed, view.is_program()) {
            Ok((mut facts, failing)) => {
                // A published signature states its hidden types' lifetimes.
                if request.wants.metadata && failing.is_empty() {
                    facts.state_hidden(&mut typed);
                }
                retained = Some(facts);
                unmet = failing;
            }
            Err(e) => {
                let error = (e.file, e.offset, e.message);
                return Err(checking::after_lints(
                    expanded,
                    checked_linter.as_mut(),
                    &typed,
                    error,
                ));
            }
        }
    }
    let Some(linter) = checked_linter.as_mut() else {
        write_unbuilt((view, request.platform), k, &typed, None, out)?;
        return kept(expanded, typed);
    };
    let mut inspection = (view == View::Ownership).then(ownership::Inspection::default);
    let mut promoted = retained.as_ref().map(|r| r.promoted()).unwrap_or_default();
    let mut built = {
        let coercions = retained.as_ref().map(|r| r.coercions());
        let extended = retained.as_ref().map(|r| r.extended());
        let (outline, edges) = checking::body_forms(view, expanded, request.wants.metadata);
        let (mut built, lints) = bodies::build_crate_with(
            expanded,
            &typed,
            coercions.as_ref(),
            (extended.as_ref(), &promoted),
            (view.is_program(), outline, edges),
        );
        let checked = match unmet.first() {
            None => {
                checking::check_bodies(view, linter, &typed, &built, &lints, inspection.as_mut())
            }
            Some(unmet) => Err(CheckError::Borrow(unmet.error.clone())),
        };
        match checked {
            Ok(()) => built,
            Err(CheckError::Lint(error)) => return Err(report::lint(expanded, error)),
            Err(CheckError::Borrow(error)) => {
                let checked = (&mut *typed, Some(&mut built), view);
                let facts = (retained.as_mut(), &unmet[..]);
                return Err(checking::first_error(
                    expanded,
                    Some(linter),
                    checked,
                    (facts, None),
                    error,
                ));
            }
        }
    };
    if view == View::Types {
        lowering::link_contract(expanded, linter, request, &Default::default())
            .map_err(|error| report::lint(expanded, error))?;
        write_unbuilt((view, request.platform), k, &typed, None, out)?;
        return kept(expanded, typed);
    }
    // Node facts have no consumer after body construction and lints.
    typed.release_node_facts();
    // The destruction plan precedes the loan check, which consumes its
    // drop liveness.
    let mut plan = None;
    if view.is_program() {
        // Concrete phases see opaque types' hidden types.
        let revealed = crate::monomorphization::reveal_crate(k, &mut typed, &mut built);
        revealed.map_err(|e| located(e.file, e.offset, e.message))?;
        let planned = crate::drops::plan_crate(k, &mut typed, &built, retained.as_mut());
        plan = Some(planned.map_err(|e| located(e.file, e.offset, e.message))?);
    }
    let mut checked_loans = None;
    if let Some(retained) = &mut retained {
        let render = view == View::Loans;
        let checked = loans::check_crate(k, &typed, &built, retained, render, plan.as_ref());
        // The reference's async input errors and C string storage follow
        // the loan checks.
        match checked.and_then(|c| types::check_late(k, &typed, &built).map(|()| c)) {
            Ok(checked) => checked_loans = Some(checked),
            // A source core's reification of a tracked function in a
            // generic body is the input's.
            Err(error) => {
                let checked = (&mut *typed, Some(&mut built), view);
                let facts = (Some(retained), &unmet[..]);
                return Err(checking::first_error(
                    expanded,
                    Some(linter),
                    checked,
                    (facts, plan),
                    error,
                ));
            }
        }
    }
    // The auto trait goals on generated bodies that waited for what their
    // suspensions hold follow the loan checks, as in rustc.
    if let Some(plan) = &plan {
        let stated = crate::frames::witnesses(&mut typed, &built, plan);
        let checked = stated.and_then(|()| match held.take() {
            Some(held) => held.check(&mut typed),
            None => Ok(()),
        });
        checked.map_err(|error| report::typing(expanded, &error))?;
    }
    drop(held);
    if request.until == Until::Checked {
        return kept(expanded, typed);
    }
    // No phase after the loan check reads the checked-only bodies; the
    // ownership view lists them.
    if view != View::Ownership {
        built.drop_checked_only();
    }
    if view != View::LowIr {
        // The constants view renders its value graph before writing.
        let constants = match view {
            View::Constants => {
                let rendered = crate::constants::render(k, &mut typed, &built, &promoted);
                Some(rendered.map_err(|what| report::unimplemented(&what))?)
            }
            _ => None,
        };
        lowering::link_contract(expanded, linter, request, &Default::default())
            .map_err(|error| report::lint(expanded, error))?;
        match (constants, checked_loans, &inspection) {
            (Some(text), ..) => out.write_all(&text)?,
            (_, Some(loans), _) => loans::write_view(&loans, out)?,
            (.., Some(facts)) => ownership::write_view(&typed, &built, facts, &mut &mut *out)?,
            _ => write_bodies(view, k, &typed, &built, out)?,
        }
        out.flush()?;
        return kept(expanded, typed);
    }
    // Lowering takes the region facts: their last consumers are its
    // instances and drop plans.
    let (program, templates, symbols) = lowering::lower_program(
        expanded,
        &mut typed,
        built,
        (entry, &linter.linkage, &linter.roles.bound()),
        request,
        (plan, &mut promoted, retained),
    )?;
    let link = lowering::link_contract(expanded, linter, request, &program.unnumbered)
        .map_err(|error| report::lint(expanded, error))?;
    // A library's metadata follows its checked, lowered program.
    if request.wants.metadata
        && let Some(identity) = request.library()
    {
        let metadata = lowering::library_artifact(
            expanded,
            &mut typed,
            (&program, identity),
            linter,
            (deprecations.as_ref(), &link),
            request,
            (templates, &promoted),
        )?;
        super::written(host.publish(metadata))?;
    }
    if request.wants.text {
        crate::lowered::text::write_program(&program, &mut &mut *out)?;
        out.flush()?;
    }
    let native_links = match request.wants.native_links {
        true => Some(
            lowering::native_links(expanded, linter)
                .map_err(|error| report::lint(expanded, error))?,
        ),
        false => None,
    };
    let mut products = Products {
        native_links,
        symbols,
        link,
        entries: expanded.state.entries.clone(),
        asked: Asked::when(request.wants.asked, k, &typed),
        ..Products::default()
    };
    if !request.wants.program {
        std::mem::forget(typed);
        return Ok(products);
    }
    // Nothing reads the crate once its program is stated, and a code
    // generator should not run beside it.
    drop((typed, promoted, deprecations, checked_linter));
    let stated = crate::lowered::convert::state(program);
    products.program = Some(stated.map_err(|why| {
        crate::diagnostics::error(format_args!("cannot state the program: {why}"));
        Stopped::Error
    })?);
    Ok(products)
}

/// The products of a crate whose program is not wanted. The process ends
/// next: tearing the typed crate down is not worth its time.
fn kept(expanded: &Expanded, typed: Box<Typed>) -> Compiled<Products> {
    std::mem::forget(typed);
    Ok(Products {
        entries: expanded.state.entries.clone(),
        ..Products::default()
    })
}

/// Writes the records of a view that needs no bodies: the layouts, the
/// patterns, the checked regions or the types.
fn write_unbuilt(
    (view, platform): (View, Platform),
    k: &Crate,
    typed: &Typed,
    regions: Option<&Regions>,
    mut out: &mut dyn Write,
) -> io::Result<()> {
    match (view, regions) {
        (View::Layouts, _) => types::write_layouts(k, typed, platform, &mut out)?,
        (View::Patterns, _) => types::write_patterns(typed, &mut out)?,
        (_, Some(regions)) => regions::write_view(regions, out)?,
        _ => types::write_view(k, typed, &mut out)?,
    }
    out.flush()
}

/// Writes the typed bodies, or a semantic view's records.
fn write_bodies(
    view: View,
    k: &Crate,
    typed: &Typed,
    built: &bodies::Bodies,
    mut out: &mut dyn Write,
) -> io::Result<()> {
    let level = match view {
        View::Semantics => SemanticLevel::Crate,
        View::TraitSemantics => SemanticLevel::Trait,
        View::GenericSemantics => SemanticLevel::Generic,
        _ => return bodies::write_view(typed, built, &mut out),
    };
    types::write_semantics(k, typed, level, &mut out)
}
