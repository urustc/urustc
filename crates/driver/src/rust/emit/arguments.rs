//! The options of the views.

use std::ffi::OsString;
use std::path::PathBuf;

use urc_frontend_rust::compile::{Request, Until, View, Wants};
use urc_frontend_rust::configuration::{self, Platform};
use urc_frontend_rust::edition::Edition;
use urc_frontend_rust::expand::Guest;
use urc_frontend_rust::metadata::profiles::{
    BOOTSTRAP_PROFILE, SOURCE_PROFILES, SourceRole, is_crate_name, is_disambiguator,
};
use urc_frontend_rust::metadata::{Entry, Extern, LIBRARY_PROFILE, PROVIDING_PROFILE};
use urc_frontend_rust::source::Input;

use super::super::inspect;
use super::{OBJECT, VIEWS, guests, procedural};

const SYNOPSIS: &str =
    "urustc --emit-VIEW [--cfg OPTION]... [--edition=YEAR] [-o OUTPUT] [SOURCE|-]";
const CRATE_OPTIONS: &str = "crate artifact options require --emit-lowir";
const BOOTSTRAP_USAGE: &str =
    "bootstrap-bodies-v15 requires ordinary library LowIR and metadata output with full identity";
const PROFILE_USAGE: &str = "--source-profile requires module-contracts-v2, module-availability-v3, \
     module-definitions-v5, module-compatibility-v6, module-callables-v7, module-safety-v8, \
     module-conversions-v9, module-nominals-v10, module-compiler-operations-v11, \
     module-branches-v12, module-bodies-v13, module-body-operations-v14, bootstrap-bodies-v15, \
     module-generated-bodies-v16 or provided-contracts-v1";
const PROFILE_CONTEXT: &str =
    "--source-profile requires SourceCore library LowIR and metadata output with full identity";

/// Why an invocation is refused.
#[derive(Debug, PartialEq, Eq)]
pub enum Rejection {
    Usage(String),
    Unimplemented(String),
}

type Parsed<T> = Result<T, Rejection>;

pub fn usage(message: impl Into<String>) -> Rejection {
    Rejection::Usage(message.into())
}

/// What a view is asked for.
pub struct Invocation {
    pub request: Request,
    pub input: Input,
    pub output: Option<PathBuf>,
    /// The values of `--extern`, checked when the graph loads.
    externs: Vec<String>,
    pub dependencies: Vec<PathBuf>,
    pub metadata: Option<PathBuf>,
    pub native_links: Option<PathBuf>,
    pub census: Option<PathBuf>,
}

impl Invocation {
    /// The crates `--extern [noprelude:]ALIAS=METADATA` names.
    pub fn externs(&self) -> Result<Vec<Extern>, String> {
        // A source client names its source core `core` and the hosted
        // toolchain's `std`.
        let client = matches!(self.request.source, SourceRole::Client { .. });
        let one = |value: &String| {
            let (prelude, rest) = match value.strip_prefix("noprelude:") {
                Some(rest) => (Entry::Never, rest),
                None => (Entry::Always, value.as_str()),
            };
            let Some((alias, path)) = rest.split_once('=') else {
                return Err("--extern requires [noprelude:]ALIAS=METADATA".to_owned());
            };
            if !is_crate_name(alias) || path.is_empty() {
                return Err("invalid external crate alias".to_owned());
            }
            if matches!(alias, "std" | "core") && !client {
                return Err("unsupported external crate alias".to_owned());
            }
            Ok(Extern {
                alias: alias.to_owned(),
                path: PathBuf::from(path),
                prelude,
            })
        };
        self.externs.iter().map(one).collect()
    }
}

/// The options read so far.
struct Reading {
    view: View,
    invocation: Invocation,
    given_input: bool,
    edition: Option<Edition>,
    library: bool,
    disambiguator: Option<String>,
    core: Option<(String, String)>,
    client: Option<(String, String)>,
    profile: Option<String>,
    target_intrinsics: bool,
    settings: Vec<guests::Setting>,
}

/// Records the value of an option that is given once.
fn once<T>(slot: &mut Option<T>, value: T, flag: &str) -> Parsed<()> {
    match slot.replace(value) {
        None => Ok(()),
        Some(_) => Err(usage(format!("{flag} given more than once"))),
    }
}

/// Reads `args`, which name one view.
pub fn parse(args: &[OsString]) -> Parsed<Invocation> {
    let (mode, view) = select(args)?;
    let request = Request {
        view,
        platform: Default::default(),
        cfg: Vec::new(),
        edition: Edition::default(),
        crate_name: None,
        library: None,
        object: None,
        source: SourceRole::None,
        guests: Vec::new(),
        procedural: Default::default(),
        cap_lints: false,
        unwind: false,
        wrapping: false,
        level: 0,
        until: Until::Lowered,
        wants: Wants {
            program: mode == OBJECT,
            text: mode != OBJECT,
            symbols: inspect::symbol_map().is_some(),
            ..Wants::default()
        },
        session: None,
    };
    let mut reading = Reading {
        view,
        invocation: Invocation {
            request,
            input: Input::Stdin,
            output: None,
            externs: Vec::new(),
            dependencies: Vec::new(),
            metadata: None,
            native_links: None,
            census: None,
        },
        given_input: false,
        edition: None,
        library: false,
        disambiguator: None,
        core: None,
        client: None,
        profile: None,
        target_intrinsics: false,
        settings: Vec::new(),
    };
    let mut args = args.iter();
    let mut operands = false;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            _ if operands => reading.operand(arg)?,
            Some("--") => operands = true,
            Some(flag) if flag == mode => {}
            Some(option) if option.starts_with('-') && option != "-" => {
                reading.option(option, &mut args)?;
            }
            None if arg.as_encoded_bytes().starts_with(b"-") => {
                return Err(unknown(&arg.to_string_lossy()));
            }
            _ => reading.operand(arg)?,
        }
    }
    reading.finish()
}

fn unknown(option: &str) -> Rejection {
    usage(format!("unknown option {option}; {SYNOPSIS}"))
}

/// The options whose value is the next argument.
const VALUES: &[&str] = &[
    "-o",
    "--cfg",
    "--target",
    "--crate-name",
    "--crate-disambiguator",
    "--source-core",
    "--extern",
    "--dependency-metadata",
    "--metadata-output",
    "--source-profile",
    "--source-client",
    "--cap-lints",
    "--native-links-output",
    "--export-census",
];

/// The one view `args` name. An option's value and what follows `--` name
/// none.
fn select(args: &[OsString]) -> Parsed<(&'static str, View)> {
    let mut selected: Option<(&'static str, View)> = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let Some(flag) = arg.to_str() else { continue };
        if flag == "--" {
            break;
        }
        if [VALUES, guests::VALUE_FLAGS, procedural::VALUE_FLAGS]
            .iter()
            .any(|flags| flags.contains(&flag))
        {
            args.next();
        } else if flag.starts_with("--emit-") {
            let known = VIEWS.iter().find(|(name, _)| *name == flag);
            let Some(&view) = known else {
                return Err(usage(format!("unknown mode {flag}; {SYNOPSIS}")));
            };
            if let Some((previous, _)) = selected.filter(|previous| *previous != view) {
                return Err(usage(format!("conflicting modes {previous} and {flag}")));
            }
            selected = Some(view);
        }
    }
    selected.ok_or_else(|| usage(format!("missing mode; {SYNOPSIS}")))
}

/// A `NAME@DISAMBIGUATOR` crate identity.
fn identity(value: Option<&OsString>) -> Option<(String, String)> {
    let (name, disambiguator) = value?.to_str()?.split_once('@')?;
    (is_crate_name(name) && is_disambiguator(disambiguator))
        .then(|| (name.to_owned(), disambiguator.to_owned()))
}

impl Reading {
    fn operand(&mut self, arg: &OsString) -> Parsed<()> {
        if self.given_input {
            return Err(usage(format!("expected at most one SOURCE; {SYNOPSIS}")));
        }
        self.given_input = true;
        if arg != "-" {
            self.invocation.input = Input::File(PathBuf::from(arg));
        }
        Ok(())
    }

    /// Reads `option`, whose value may be the next of `args`.
    fn option(&mut self, option: &str, args: &mut std::slice::Iter<'_, OsString>) -> Parsed<()> {
        let lowir = self.view == View::LowIr;
        let request = &mut self.invocation.request;
        match option.split_once('=') {
            Some((flag, value)) if flag != "--cap-lints" => {
                return self.setting(option, flag, value);
            }
            _ => {}
        }
        match option {
            "-o" => {
                let path = args
                    .next()
                    .ok_or_else(|| usage("-o requires an OUTPUT path"))?;
                once(&mut self.invocation.output, PathBuf::from(path), "-o")
            }
            "--cfg" if self.view.takes_cfg() => {
                let option = args
                    .next()
                    .ok_or_else(|| usage("--cfg requires an OPTION"))?;
                let Some(option) = option.to_str() else {
                    let shown = option.to_string_lossy();
                    let message = format!("invalid --cfg option {shown}; options are UTF-8");
                    return Err(usage(message));
                };
                request
                    .cfg
                    .push(configuration::parse_option(option).map_err(usage)?);
                Ok(())
            }
            "--target" if self.view.takes_cfg() => {
                let name = args.next().and_then(|name| name.to_str());
                let platform = name.and_then(Platform::parse).ok_or_else(|| {
                    let known = Platform::ALL.map(Platform::name).join(" or ");
                    usage(format!("--target requires {known}"))
                })?;
                request.platform = platform;
                Ok(())
            }
            "--crate-name" if self.view.takes_source_core() => {
                let name = args
                    .next()
                    .ok_or_else(|| usage("--crate-name requires a NAME"))?;
                let name = name.to_str();
                let name = name.ok_or_else(|| usage("invalid --crate-name; names are UTF-8"))?;
                once(&mut request.crate_name, name.to_owned(), option)
            }
            "--crate-disambiguator" if self.view.takes_source_core() => {
                let value = args.next().and_then(|value| value.to_str());
                let value = value
                    .filter(|value| is_disambiguator(value))
                    .ok_or_else(|| {
                        usage("--crate-disambiguator requires 1 to 64 ASCII letters, digits or _")
                    })?;
                once(&mut self.disambiguator, value.to_owned(), option)
            }
            // The crate whose language items stand for the library's.
            "--source-core" => {
                if !self.view.takes_source_core() {
                    let message = "source-core configuration requires a name or semantic view";
                    return Err(usage(message));
                }
                let named = identity(args.next());
                let named = named.ok_or_else(|| usage("--source-core requires NAME@DISAMBIGUATOR"));
                once(&mut self.core, named?, option)
            }
            // The source core whose declarations this crate uses.
            "--source-client" => {
                if !lowir {
                    return Err(usage("--source-client requires --emit-lowir"));
                }
                let named = identity(args.next());
                let named =
                    named.ok_or_else(|| usage("--source-client requires NAME@DISAMBIGUATOR"));
                once(&mut self.client, named?, option)
            }
            "--source-profile" => {
                let value = args.next().and_then(|value| value.to_str());
                let known = value.filter(|value| SOURCE_PROFILES.contains(value));
                let known = known.ok_or_else(|| usage(PROFILE_USAGE))?;
                match self.profile.replace(known.to_owned()) {
                    None => Ok(()),
                    Some(_) => Err(usage("duplicate --source-profile")),
                }
            }
            "--object-view" if lowir => {
                request.wants.object_view = true;
                Ok(())
            }
            "--target-intrinsics" => {
                self.target_intrinsics = true;
                Ok(())
            }
            "--extern"
            | "--dependency-metadata"
            | "--metadata-output"
            | "--native-links-output"
            | "--export-census" => {
                if !lowir {
                    return Err(usage(CRATE_OPTIONS));
                }
                let value = args.next();
                let value = value.ok_or_else(|| usage(format!("{option} requires a value")))?;
                self.artifact(option, value)
            }
            flag if guests::VALUE_FLAGS.contains(&flag) => {
                guests::option(flag, args.next(), &mut request.guests, &mut self.settings)
            }
            flag if procedural::VALUE_FLAGS.contains(&flag) => {
                let value = args.next().and_then(|value| value.to_str());
                procedural::option(&mut request.procedural, flag, value).map_err(usage)
            }
            _ => match option.strip_prefix("--cap-lints") {
                Some("") => self.cap_lints(args.next().and_then(|value| value.to_str())),
                Some(level) if let Some(level) = level.strip_prefix('=') => {
                    self.cap_lints(Some(level))
                }
                _ => Err(unknown(option)),
            },
        }
    }

    /// Reads `option`, which is `flag=value`.
    fn setting(&mut self, option: &str, flag: &str, value: &str) -> Parsed<()> {
        let lowir = self.view == View::LowIr;
        let request = &mut self.invocation.request;
        match flag {
            "--edition" => {
                let edition = Edition::parse(value).ok_or_else(|| {
                    usage(format!(
                        "unknown edition {value:?}; expected one of 2015, 2018, 2021, 2024"
                    ))
                })?;
                once(&mut self.edition, edition, flag)
            }
            "--object-opt-level" if lowir => {
                let level = value
                    .parse()
                    .ok()
                    .filter(|level| value.len() == 1 && *level <= 3);
                request.level = level.ok_or_else(|| {
                    usage(format!(
                        "unknown object optimization level {value:?}; levels are 0 to 3"
                    ))
                })?;
                Ok(())
            }
            "--crate-type" if lowir => match value {
                "lib" => {
                    self.library = true;
                    Ok(())
                }
                "bin" => Ok(()),
                other => Err(usage(format!("unknown crate type {other:?}"))),
            },
            "--panic" => {
                request.unwind = match value {
                    "abort" => false,
                    "unwind" => true,
                    _ => return Err(usage("--panic requires abort or unwind")),
                };
                Ok(())
            }
            "--overflow-checks" => {
                request.wrapping = match value {
                    "yes" => false,
                    "no" => true,
                    _ => return Err(usage("--overflow-checks requires yes or no")),
                };
                Ok(())
            }
            // The reference's budgets for a provider's templates, which this
            // compiler's metadata has no use for.
            "--source-contract-attempted-bytes" | "--source-contract-retained-bytes" => {
                let decimal = value.bytes().all(|byte| byte.is_ascii_digit());
                match value.parse::<u32>() {
                    Ok(_) if decimal => Ok(()),
                    _ => Err(usage(format!("{flag} requires a decimal u32 limit"))),
                }
            }
            _ => Err(unknown(option)),
        }
    }

    /// Only `allow` caps the lints.
    fn cap_lints(&mut self, level: Option<&str>) -> Parsed<()> {
        match level {
            None => Err(usage("--cap-lints requires a level")),
            Some("allow") => {
                self.invocation.request.cap_lints = true;
                Ok(())
            }
            Some(_) => Err(usage(
                "unsupported lint cap; this profile implements only allow",
            )),
        }
    }

    /// A file beside the program: one the crate uses, or a report of it.
    fn artifact(&mut self, flag: &str, value: &OsString) -> Parsed<()> {
        let invocation = &mut self.invocation;
        let path = PathBuf::from(value);
        let slot = match flag {
            "--extern" => {
                let value = value.to_string_lossy().into_owned();
                invocation.externs.push(value);
                return Ok(());
            }
            "--dependency-metadata" => {
                invocation.dependencies.push(path);
                return Ok(());
            }
            "--metadata-output" => &mut invocation.metadata,
            "--native-links-output" => &mut invocation.native_links,
            _ => &mut invocation.census,
        };
        once(slot, path, flag)
    }

    /// The invocation, once its options are consistent.
    fn finish(mut self) -> Parsed<Invocation> {
        let settings = std::mem::take(&mut self.settings);
        guests::settle(&mut self.invocation.request.guests, settings)?;
        let invocation = &mut self.invocation;
        let request = &mut invocation.request;
        let (library, view) = (self.library, self.view);
        let current = request.crate_name.clone().zip(self.disambiguator.clone());
        // An ordinary library built for the bootstrap profile provides its
        // own source.
        if self.profile.as_deref() == Some(BOOTSTRAP_PROFILE) {
            let ordinary = self.core.is_none() && self.client.is_none();
            if !(ordinary && library && current.is_some() && invocation.metadata.is_some()) {
                return Err(usage(BOOTSTRAP_USAGE));
            }
            self.core.clone_from(&current);
        }
        if invocation.metadata.is_some() && !library {
            return Err(usage(
                "--metadata-output requires named library LowIR output",
            ));
        }
        self.census()?;
        if library && current.is_none() {
            return Err(usage(
                "--crate-type=lib requires --crate-name and --crate-disambiguator",
            ));
        }
        let invocation = &mut self.invocation;
        let request = &mut invocation.request;
        // A source core, a source client and the constants view name their
        // crate without building a library; a named program is an object
        // unit.
        let named = library || self.core.is_some() || self.client.is_some();
        if self.disambiguator.is_some() && !named && view != View::Constants {
            if view != View::LowIr {
                return Err(usage(CRATE_OPTIONS));
            }
            if current.is_none() {
                return Err(usage("--crate-disambiguator requires --crate-name"));
            }
            request.object.clone_from(&current);
        }
        // A source core published without a profile is its clients'
        // provider all the same.
        if self.core.is_some() && self.profile.is_none() && invocation.metadata.is_some() {
            self.profile = Some(PROVIDING_PROFILE.to_owned());
        }
        request.source = role(self.core, self.client, self.profile, current.as_ref())?;
        procedural::check(&request.procedural, |name| {
            request.guests.iter().any(|guest: &Guest| guest.key == name)
        })
        .map_err(usage)?;
        // An interface session expands a macro crate's graph.
        let whole = view == View::LowIr
            || (view == View::ExpandedCrate && request.procedural.writes_interface());
        let core = matches!(request.source, SourceRole::Core { .. });
        let census = invocation.census.is_some();
        if !request.guests.is_empty() && !(whole && core && (!library || census)) {
            return Err(usage(
                "--source-guest requires source-core executable LowIR",
            ));
        }
        // A census observes a profiled library without publishing it.
        if request.source.profile().is_some()
            && !(library && (invocation.metadata.is_some() || census))
        {
            return Err(usage(PROFILE_CONTEXT));
        }
        request.edition = self.edition.unwrap_or_default();
        request.library = self.disambiguator.filter(|_| library);
        request.wants.metadata = invocation.metadata.is_some();
        request.wants.native_links = invocation.native_links.is_some();
        request.wants.census = census;
        Ok(self.invocation)
    }

    /// The census is an analysis report, never an artifact.
    fn census(&self) -> Parsed<()> {
        let invocation = &self.invocation;
        match (&invocation.census, self.target_intrinsics) {
            (None, true) => Err(usage("--target-intrinsics requires --export-census")),
            (None, false) => Ok(()),
            _ if invocation.output.is_some() || invocation.metadata.is_some() => {
                Err(usage("--export-census writes no LowIR or metadata"))
            }
            (Some(_), false) => Err(Rejection::Unimplemented(
                "the declaration admission census is not implemented; use --target-intrinsics"
                    .into(),
            )),
            (Some(_), true) => Ok(()),
        }
    }
}

/// The role the source options select: a source core is the `current` crate,
/// and a source client's provider is another. Either needs the crate's
/// complete identity.
fn role(
    core: Option<(String, String)>,
    client: Option<(String, String)>,
    profile: Option<String>,
    current: Option<&(String, String)>,
) -> Parsed<SourceRole> {
    match (core, client, current) {
        (Some(_), Some(_), _) => Err(usage(
            "--source-core and --source-client are mutually exclusive",
        )),
        (Some(_), None, None) => Err(usage(
            "--source-core requires complete current crate identity",
        )),
        (Some(core), None, Some(current)) if core != *current => Err(usage(
            "source-core provider differs from current crate identity",
        )),
        (Some(_), None, Some(_)) => Ok(SourceRole::Core { profile }),
        (None, Some(_), _) if profile.as_deref().is_some_and(|p| p != LIBRARY_PROFILE) => {
            Err(usage(PROFILE_CONTEXT))
        }
        (None, Some(_), None) => Err(usage(
            "--source-client requires complete current crate identity",
        )),
        (None, Some(client), Some(current)) if client == *current => Err(usage(
            "source-client provider must differ from current crate identity",
        )),
        (None, Some((name, disambiguator)), Some(_)) => Ok(SourceRole::Client {
            name,
            disambiguator,
            library: profile.is_some(),
        }),
        (None, None, _) if profile.is_some() => Err(usage(PROFILE_CONTEXT)),
        (None, None, _) => Ok(SourceRole::None),
    }
}
