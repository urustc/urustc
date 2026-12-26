//! `urustc`: the Rust compiler as Cargo, build scripts and people run
//! rustc, and its stages one by one ([`emit`]).
//!
//! [`options`] reads it against the option [`census`], [`queries`]
//! answers what needs no build, and [`unit`] compiles the one crate it
//! names against the compiled [`libraries`]; its [`outputs`] are written
//! and [`link`]ed here. [`install`] compiles the hosted libraries once.
//! Diagnostics go through [`report`] in rustc's forms.

mod archive;
pub mod cargo;
mod census;
mod emit;
mod files;
mod hosted;
mod inspect;
mod install;
mod json;
mod libraries;
mod link;
#[cfg(unix)]
mod macrohost;
mod module;
mod object;
mod options;
mod outputs;
mod platform;
mod queries;
mod render;
mod report;
mod reuse;
mod root;
mod sysroot;
mod unit;

use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use urc_codegen_native::native_program::Placement;
use urc_frontend_rust::configuration::{CfgOption, Config};
use urc_frontend_rust::diagnostics;
use urc_frontend_rust::expand::allocator;
use urc_frontend_rust::lints::Level;
use urc_frontend_rust::lints::commandline::CommandLine;
use urc_frontend_rust::root::Attributes;
use urc_frontend_rust::session::Entrance;

use files::Root;
use libraries::Set;
use options::{CrateType, Emit, Options};
use outputs::Outputs;
use reuse::{Found, Reuse};
use sysroot::Sysroot;
use unit::{Outcome, Unit, Wants};

/// Runs the command line `args`.
pub fn main(args: &[OsString]) -> ExitCode {
    if emit::is_view(args) {
        return emit::main(args);
    }
    report::open(options::rendering(args));
    let parsed = options::expand(args).and_then(|args| {
        report::open(options::rendering(&args));
        options::parse(&args)
    });
    let done = parsed.and_then(|options| {
        report::open(options.rendering.clone());
        run(&options, args.is_empty())
    });
    match done {
        Ok(done) => {
            report::finish();
            match done {
                true => ExitCode::SUCCESS,
                false => ExitCode::from(diagnostics::EXIT_ERROR),
            }
        }
        Err(refusal) => {
            report::refuse(&refusal);
            ExitCode::from(diagnostics::EXIT_ERROR)
        }
    }
}

/// Answers or builds what `options` ask: whether it succeeded, its
/// errors reported, or why the command line is refused.
fn run(options: &Options, empty: bool) -> Result<bool, String> {
    if options.help || empty {
        return say(queries::USAGE);
    }
    if options.version {
        return say(&queries::version(options.verbose));
    }
    let sysroot = Sysroot::find(options.sysroot.as_deref())?;
    report::library(sysroot.sources());
    if options.build_sysroot {
        return install::all(&sysroot, options.platform, options.last_library.as_deref());
    }
    if let Some(named) = &options.build_library {
        return install::one(&sysroot, options.platform, named);
    }
    let config = configuration(options, &options.crate_types);
    if !options.print.is_empty() && !queries::needs_crate(options) {
        let bootstrap = unstable(options.crate_name.as_deref());
        let answers = queries::answers(options, &sysroot, None, (&config, bootstrap));
        return say(&answers);
    }
    let root = match &options.input {
        None => return Err("no input filename given".into()),
        Some(input) if input == "-" => {
            let mut text = Vec::new();
            (std::io::stdin().lock().read_to_end(&mut text))
                .map_err(|error| format!("couldn't read from stdin: {error}"))?;
            Root {
                path: PathBuf::from(files::ANONYMOUS),
                text: Some(text),
            }
        }
        Some(input) => Root {
            path: PathBuf::from(input),
            text: None,
        },
    };
    let shown = root.path.display();
    let text = match root.read() {
        Ok(bytes) => urc_frontend_rust::source::normalize(bytes)
            .map_err(|_| format!("couldn't read `{shown}`: stream did not contain valid UTF-8")),
        Err(error) => Err(format!("couldn't read `{shown}`: {error}")),
    };
    let text = match text {
        Ok(text) => text,
        Err(message) => return fail(message),
    };
    let mut attributes = Attributes::read(&text, &config);
    let mut name = root::crate_name(options, &attributes, &root);
    let mut types = root::crate_types(options, &attributes);
    // An error in the root's syntax comes before what its head is refused for.
    if name.is_err() || types.iter().any(CrateType::is_refused) {
        attributes = attributes.of_whole(&text, &config);
        name = root::crate_name(options, &attributes, &root);
        types = root::crate_types(options, &attributes);
    }
    let name = match name {
        Ok(name) => name,
        Err(message) => return fail(message),
    };
    root::drop_unsupported(options.platform, &mut types);
    let outputs = Outputs::new(options, &name, &types);
    let bootstrap = unstable(Some(&name));
    if !options.print.is_empty() {
        let config = configuration(options, &types);
        let named = Some((name.as_str(), &outputs));
        let answers = queries::answers(options, &sysroot, named, (&config, bootstrap));
        return say(&answers);
    }
    build(options, &sysroot, (root, &name, &types), &outputs, |root| {
        if bootstrap {
            return true;
        }
        if !attributes.features.is_empty() {
            attributes = attributes.of_whole(&text, &config);
        }
        stable(root, &attributes)
    })
}

/// Compiles the crate of `options` and writes its outputs. `gates`
/// reports what the crate's root may not say.
fn build(
    options: &Options,
    sysroot: &Sysroot,
    (root, name, types): (Root, &str, &[CrateType]),
    outputs: &Outputs<'_>,
    gates: impl FnOnce(&Root) -> bool,
) -> Result<bool, String> {
    for kind in types {
        if kind.is_refused() {
            return Err(format!(
                "`--crate-type {}` is not supported by urustc",
                kind.name()
            ));
        }
    }
    let linked = types.iter().find(|&&kind| kind != CrateType::Rlib);
    if !platform::STARTS_PROGRAMS
        && !link::links_itself(options.platform)
        && let Some(kind) = linked.filter(|_| outputs.wants(Emit::Link))
    {
        return Err(format!(
            "cannot link a `{}` crate: a WASI command cannot start the linker",
            kind.name()
        ));
    }
    if options.test && options.aborts() && options.platform.unwinds() {
        return Err(
            "building tests with panic=abort is not supported without `-Zpanic_abort_tests`".into(),
        );
    }
    // Refused, a crate still has its dep-info: rustc finds the error
    // once it has read all of it.
    let refused = !gates(&root);
    if refused && !outputs.wants(Emit::DepInfo) {
        return Ok(false);
    }
    outputs.check();
    outputs.prepare()?;
    let library = types
        .iter()
        .any(|kind| matches!(kind, CrateType::Rlib | CrateType::Dylib));
    let hosts = types.contains(&CrateType::ProcMacro);
    let mut unit = Unit {
        root,
        name: name.to_owned(),
        edition: options.edition,
        cfg: own_configuration(options, types),
        program: types.contains(&CrateType::Bin) || hosts,
        entrance: match hosts {
            true => Entrance::Macros,
            false if options.test => Entrance::Tests,
            false => Entrance::Main,
        },
        names_only: refused,
        platform: options.platform,
        // A macro's panic is an error of its caller's compilation.
        unwind: !options.aborts() || hosts,
        overflow_checks: options.codegen.overflow_checks(),
        opt_level: options.codegen.opt_level,
        lints: lints(options),
        externs: options.externs.clone(),
        search: options.crate_search.clone(),
        native: options.native.clone(),
        words: options.codegen.metadata.clone(),
        wants: Wants {
            object: outputs.wants(Emit::Link),
            placement: Placement {
                pic: types
                    .iter()
                    .any(|kind| matches!(kind, CrateType::Cdylib | CrateType::Dylib)),
                // A library's archive may be linked in one, too.
                loaded: types
                    .iter()
                    .any(|kind| !matches!(kind, CrateType::Bin | CrateType::ProcMacro)),
                movable: true,
            },
            text: outputs.wants(Emit::Ir),
            library,
            links: outputs.wants(Emit::Link) && linked.is_some(),
            trace: false,
        },
        metadata: (library && outputs.wants(Emit::Metadata)).then(|| outputs.metadata()),
    };
    let set = sysroot.set(options.platform, unit.unwind);
    let mut reuse = Reuse::open(options, (&unit, types), outputs, &set);
    let started = std::time::Instant::now();
    let mut stored = None;
    if let Some(reuse) = &mut reuse {
        match reuse.find((options, types), &set) {
            Found::Reused(outcome) => {
                let linked = link_all(options, outputs, (types, &set), &outcome, Some(reuse));
                reuse.report.write();
                return match linked {
                    Ok(()) => Ok(true),
                    Err(message) => fail(message),
                };
            }
            Found::Compile(state) => stored = state,
        }
        unit.wants.trace = true;
        report::keep();
    }
    let outcome = unit::compile(&unit, &set);
    let mut written = write(outputs, types, &outcome);
    if let Some(reuse) = &mut reuse
        && outcome.checked
        && written.is_ok()
    {
        written = reuse.keep(&outcome, stored, started);
    }
    let done = written.and_then(|()| match outcome.checked {
        true => link_all(options, outputs, (types, &set), &outcome, reuse.as_mut()),
        false => Ok(()),
    });
    if let Some(reuse) = &reuse {
        reuse.report.write();
    }
    match done {
        Ok(()) => Ok(outcome.checked),
        Err(message) => fail(message),
    }
}

/// Writes the outputs `outcome` has but for those that are linked: dep-info
/// once names resolved, the others when the crate has no error.
fn write(outputs: &Outputs<'_>, types: &[CrateType], outcome: &Outcome) -> Result<(), String> {
    if outcome.resolved && outputs.wants(Emit::DepInfo) {
        let text = outputs.dependencies(&outcome.reads);
        outputs::write(&outputs.dep_info(), text.as_bytes(), Emit::DepInfo)?;
    }
    if !outcome.checked {
        return Ok(());
    }
    if outputs.wants(Emit::Ir) {
        outputs::write(&outputs.text(Emit::Ir, "ll"), &outcome.text, Emit::Ir)?;
    }
    let library = types
        .iter()
        .any(|kind| matches!(kind, CrateType::Rlib | CrateType::Dylib));
    // A library's is written already. A program's states nothing.
    if outputs.wants(Emit::Metadata) && !library {
        outputs::write(&outputs.metadata(), &outcome.metadata, Emit::Metadata)?;
    }
    if outputs.wants(Emit::Link) && types.contains(&CrateType::Rlib) {
        let archive = archive::library(outputs.platform(), &outcome.metadata, &outcome.code);
        outputs::write(&outputs.linked(CrateType::Rlib), &archive, Emit::Link)?;
    }
    Ok(())
}

/// Links the outputs that are not an archive of the object alone.
fn link_all(
    options: &Options,
    outputs: &Outputs<'_>,
    (types, set): (&[CrateType], &Set),
    outcome: &Outcome,
    mut reuse: Option<&mut Reuse>,
) -> Result<(), String> {
    let linked = types.iter().filter(|&&kind| kind != CrateType::Rlib);
    for &kind in linked.filter(|_| outputs.wants(Emit::Link)) {
        let path = outputs.linked(kind);
        if !outcome.linked {
            link(options, (&path, kind), set, outcome, reuse.as_deref_mut())?;
        }
        report::artifact(&path, Emit::Link.name());
    }
    Ok(())
}

/// Links `outcome`'s object with the archives/dylibs of the crates it uses.
fn link(
    options: &Options,
    (path, kind): (&Path, CrateType),
    set: &Set,
    outcome: &Outcome,
    reuse: Option<&mut Reuse>,
) -> Result<(), String> {
    let mut plan = libraries::plan(
        set,
        &outcome.crates,
        &outcome.link.uses,
        outcome.graph_len,
        &options.crate_search,
        options.codegen.prefer_dynamic,
    )?;
    let allocators = plan.needed.iter().filter(|krate| krate.link.allocates());
    let static_links = |name| {
        plan.static_crates
            .iter()
            .any(|&i| plan.needed[i].is_library(name))
    };
    match (allocators.count(), outcome.link.allocates()) {
        (0, false) if static_links("std") => plan.inputs.push(set.archive(hosted::ALLOCATOR)),
        (0, false) if static_links("alloc") => return Err(allocator::REQUIRED.into()),
        (0, _) | (1, false) => {}
        _ => return Err(allocator::MULTIPLE.into()),
    }
    let mut native = outcome.link.libraries.clone();
    native.extend(
        plan.static_crates
            .iter()
            .flat_map(|&i| plan.needed[i].link.libraries.iter().cloned()),
    );
    let kept: Vec<String> = (std::iter::once(&outcome.link))
        .chain(plan.static_crates.iter().map(|&i| &plan.needed[i].link))
        .flat_map(|link| link.kept.iter().cloned())
        .collect();
    let dylib_meta = (kind == CrateType::Dylib)
        .then(|| {
            urc_frontend_rust::metadata::pack::with_dylib_deps(&outcome.metadata, &plan.dep_formats)
        })
        .transpose()?;
    let interface = match kind {
        CrateType::Dylib => dylib_meta.as_deref(),
        CrateType::ProcMacro => Some(outcome.metadata.as_slice()),
        _ => None,
    };
    let inputs = link::Inputs {
        output: path,
        shared: matches!(kind, CrateType::Cdylib | CrateType::Dylib),
        exports: (kind == CrateType::Cdylib).then_some(outcome.link.exports.as_slice()),
        object: &outcome.code,
        interface,
        archives: &plan.inputs,
        kept: &kept,
        native: &native,
        provided: &set.provided(),
    };
    // Whether the crates alone decide what is linked: not what else a folder
    // has, nor what another shared library holds.
    let beside = |archive: &PathBuf| {
        let own = |krate: &libraries::Linked| krate.path.with_extension("rlib") == *archive;
        archive.starts_with(&set.folder) || plan.needed.iter().any(own)
    };
    let settled = kind != CrateType::Dylib
        && !options.codegen.prefer_dynamic
        && plan.inputs.iter().all(beside);
    match reuse {
        Some(reuse) => reuse.link(options, &inputs, settled),
        None => link::run(options, &inputs, false).map(drop),
    }
}

/// The whole configuration a crate of `types` is compiled under.
fn configuration(options: &Options, types: &[CrateType]) -> Config {
    let mut config = Config::of(options.platform, &own_configuration(options, types));
    config.edition = options.edition;
    if !options.aborts() {
        config.set_unwind();
    }
    config
}

/// The configuration options beyond the target's and the panic
/// strategy's.
fn own_configuration(options: &Options, types: &[CrateType]) -> Vec<CfgOption> {
    let flag = |name: &str| CfgOption {
        name: name.to_owned(),
        value: None,
    };
    let mut cfg = options.cfg.clone();
    if options.codegen.debug_assertions() {
        cfg.push(flag("debug_assertions"));
    }
    if options.codegen.overflow_checks() {
        cfg.push(flag("overflow_checks"));
    }
    if options.test {
        cfg.push(flag("test"));
    }
    if types.contains(&CrateType::ProcMacro) {
        cfg.push(flag("proc_macro"));
    }
    cfg
}

/// The lint options in order. rustc lets a later one of a lint win.
fn lints(options: &Options) -> CommandLine {
    let level = |name: &str| Level::from_attr(name).unwrap_or(Level::Warn);
    let cap = options.cap_lints.as_deref();
    CommandLine {
        specs: (options.lints.iter())
            .flat_map(|(name, lints)| {
                lints
                    .split(',')
                    .map(|lint| (level(name), *name == "force-warn", lint.to_owned()))
            })
            .collect(),
        cap: cap.map_or(Level::Forbid, level),
        expected: options.expected.clone(),
    }
}

/// Whether `RUSTC_BOOTSTRAP` lets crate `name` use unstable features:
/// `1`, or a list naming the crate; `-1` never.
fn unstable(name: Option<&str>) -> bool {
    let value = std::env::var("RUSTC_BOOTSTRAP");
    value.is_ok_and(|value| match value.as_str() {
        "1" => true,
        "-1" => false,
        names => name.is_some_and(|name| names.split(',').any(|other| other == name)),
    })
}

/// Reports each `#![feature]` of a crate compiled as stable rustc would.
fn stable(root: &Root, attributes: &Attributes) -> bool {
    report::compile(&files::Sources::new(root.clone()));
    for &span in &attributes.features {
        report::error_in_root("E0554", span, urc_frontend_rust::expand::STABLE_CHANNEL);
    }
    attributes.features.is_empty()
}

/// Reports an error of the build: a counted one, which the summary
/// follows.
fn fail(message: String) -> Result<bool, String> {
    diagnostics::error(message);
    Ok(false)
}

/// Writes `text` to standard output.
fn say(text: &str) -> Result<bool, String> {
    let mut out = std::io::stdout().lock();
    (out.write_all(text.as_bytes()).and_then(|()| out.flush()))
        .map(|()| true)
        .map_err(|error| format!("cannot write standard output: {error}"))
}
