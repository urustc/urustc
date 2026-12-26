//! rustc's command line: the options of rustc 1.98's stable channel in
//! getopts' grammar, `@file` arguments expanded first. The names it
//! knows are the census's ([`super::census`]).

use std::ffi::OsString;
use std::path::PathBuf;
use std::rc::Rc;

use super::census::{self, Class};
use super::platform::HOST;
use super::report::{Format, Rendering};
use urc_frontend_rust::configuration::checkcfg::Expected;
use urc_frontend_rust::configuration::{CfgOption, Platform, parse_option};
use urc_frontend_rust::edition::Edition;
pub use urc_frontend_rust::metadata::link::NativeLibrary;

/// Why a command line is refused: rustc's exit status 1 and an error
/// without a source position.
pub type Refusal = String;

/// A crate type an output is made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrateType {
    Bin,
    /// `lib` and `rlib`.
    Rlib,
    Dylib,
    Cdylib,
    Staticlib,
    ProcMacro,
}

impl CrateType {
    /// The type `name` spells.
    pub fn parse(name: &str) -> Option<CrateType> {
        Some(match name {
            "bin" => CrateType::Bin,
            "lib" | "rlib" => CrateType::Rlib,
            "dylib" => CrateType::Dylib,
            "cdylib" => CrateType::Cdylib,
            "staticlib" => CrateType::Staticlib,
            "proc-macro" => CrateType::ProcMacro,
            _ => return None,
        })
    }

    /// Whether building one is not supported.
    pub fn is_refused(&self) -> bool {
        matches!(self, CrateType::Staticlib)
    }

    pub fn name(self) -> &'static str {
        match self {
            CrateType::Bin => "bin",
            CrateType::Rlib => "rlib",
            CrateType::Dylib => "dylib",
            CrateType::Cdylib => "cdylib",
            CrateType::Staticlib => "staticlib",
            CrateType::ProcMacro => "proc-macro",
        }
    }
}

/// An output kind, in the order rustc lists a unit's outputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Emit {
    DepInfo,
    Link,
    /// The lowered program's text (rustc's place for LLVM IR).
    Ir,
    Metadata,
}

impl Emit {
    pub fn parse(name: &str) -> Option<Emit> {
        Some(match name {
            "dep-info" => Emit::DepInfo,
            "link" => Emit::Link,
            "llvm-ir" => Emit::Ir,
            "metadata" => Emit::Metadata,
            _ => return None,
        })
    }

    /// The kind's name in `--emit` and in artifact messages.
    pub fn name(self) -> &'static str {
        match self {
            Emit::DepInfo => "dep-info",
            Emit::Link => "link",
            Emit::Ir => "llvm-ir",
            Emit::Metadata => "metadata",
        }
    }
}

/// A `--print` kind this compiler answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Print {
    Cfg,
    CrateName,
    FileNames,
    HostTuple,
    SplitDebuginfo,
    Sysroot,
    TargetFeatures,
    TargetLibdir,
}

impl Print {
    fn parse(name: &str) -> Option<Print> {
        Some(match name {
            "cfg" => Print::Cfg,
            "crate-name" => Print::CrateName,
            "file-names" => Print::FileNames,
            "host-tuple" => Print::HostTuple,
            "split-debuginfo" => Print::SplitDebuginfo,
            "sysroot" => Print::Sysroot,
            "target-features" => Print::TargetFeatures,
            "target-libdir" => Print::TargetLibdir,
            _ => return None,
        })
    }
}

/// `--extern NAME[=PATH]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extern {
    pub name: String,
    pub path: Option<PathBuf>,
}

/// What `-C strip` removes at the link.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Strip {
    #[default]
    None,
    Debuginfo,
    Symbols,
}

/// The `-C` settings with an effect on the unit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Codegen {
    /// The backend's level: rustc's `s` and `z` are its level 2.
    pub opt_level: u32,
    debug_assertions: Option<bool>,
    overflow_checks: Option<bool>,
    /// `-C panic`: whether a panic aborts.
    pub abort: Option<bool>,
    /// `-C metadata`'s words, which distinguish crates of one name.
    pub metadata: Vec<String>,
    pub extra_filename: String,
    pub strip: Strip,
    pub linker: Option<PathBuf>,
    /// `-C link-arg` and `-C link-args`, in order.
    pub link_args: Vec<String>,
    /// `-C prefer-dynamic`.
    pub prefer_dynamic: bool,
    /// `-C incremental`: where units are kept to be used again.
    pub incremental: Option<PathBuf>,
}

impl Codegen {
    pub fn debug_assertions(&self) -> bool {
        self.debug_assertions.unwrap_or(self.opt_level == 0)
    }

    pub fn overflow_checks(&self) -> bool {
        self.overflow_checks
            .unwrap_or_else(|| self.debug_assertions())
    }
}

/// A whole command line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub help: bool,
    pub version: bool,
    pub verbose: bool,
    /// The root's path, `-` for standard input.
    pub input: Option<OsString>,
    pub cfg: Vec<CfgOption>,
    pub crate_name: Option<String>,
    pub crate_types: Vec<CrateType>,
    pub edition: Edition,
    /// The requested outputs with their explicit paths, in
    /// [`Emit`]'s order.
    pub emit: Vec<(Emit, Option<PathBuf>)>,
    pub print: Vec<Print>,
    pub output: Option<PathBuf>,
    pub out_dir: Option<PathBuf>,
    pub externs: Vec<Extern>,
    /// `-L native=`, `-L all=` and `-L PATH`: where the linker searches.
    pub native_search: Vec<PathBuf>,
    /// `-L dependency=`, `-L crate=`, `-L all=` and `-L PATH`: where
    /// crates are found.
    pub crate_search: Vec<PathBuf>,
    pub native: Vec<NativeLibrary>,
    pub sysroot: Option<PathBuf>,
    /// `--target`: the host if it is not given.
    pub platform: Platform,
    /// The lint options, in order: a level's name and the lints it lists.
    pub lints: Vec<(&'static str, String)>,
    pub cap_lints: Option<String>,
    /// `--check-cfg`, and what it lets the crate's predicates name.
    pub check_cfg: Vec<String>,
    pub expected: Option<Rc<Expected>>,
    pub test: bool,
    pub codegen: Codegen,
    pub rendering: Rendering,
    /// `--urustc-build-sysroot`: prepare the installed libraries.
    pub build_sysroot: bool,
    /// `--urustc-last-library=NAME`: end `--urustc-build-sysroot` with this
    /// one.
    pub last_library: Option<String>,
    /// `--urustc-build-library=SET:NAME`: compile one of them, as
    /// `--urustc-build-sysroot` asks its processes to.
    pub build_library: Option<String>,
}

/// What an option's argument is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Arity {
    Flag,
    /// An argument, at most one per command line.
    Single,
    /// An argument, any number of times.
    Many,
}

use Arity::{Flag, Many, Single};

/// The long options and their arity.
const LONG: &[(&str, Arity)] = &[
    ("allow", Many),
    ("cap-lints", Single),
    ("cfg", Many),
    ("check-cfg", Many),
    ("codegen", Many),
    ("color", Single),
    ("crate-name", Single),
    ("crate-type", Many),
    ("deny", Many),
    ("diagnostic-width", Single),
    ("edition", Single),
    ("emit", Many),
    ("error-format", Single),
    ("explain", Single),
    ("extern", Many),
    ("forbid", Many),
    ("force-warn", Many),
    ("help", Flag),
    ("json", Many),
    ("out-dir", Single),
    ("print", Many),
    ("remap-path-prefix", Many),
    ("remap-path-scope", Many),
    ("urustc-build-library", Single),
    ("urustc-build-sysroot", Flag),
    ("urustc-last-library", Single),
    ("sysroot", Single),
    ("target", Single),
    ("test", Flag),
    ("verbose", Flag),
    ("version", Flag),
    ("warn", Many),
];

/// The short options, each with the long name it stands for or, without
/// one, its own letter.
const SHORT: &[(char, &str, Arity)] = &[
    ('A', "allow", Many),
    ('C', "codegen", Many),
    ('D', "deny", Many),
    ('F', "forbid", Many),
    ('L', "L", Many),
    ('O', "O", Flag),
    ('V', "version", Flag),
    ('W', "warn", Many),
    ('Z', "Z", Many),
    ('g', "g", Flag),
    ('h', "help", Flag),
    ('l', "l", Many),
    ('o', "o", Single),
    ('v', "verbose", Flag),
];

/// Expands `@PATH` arguments: one argument per line, not expanded again.
pub fn expand(args: &[OsString]) -> Result<Vec<OsString>, Refusal> {
    let mut out = Vec::with_capacity(args.len());
    for arg in args {
        let Some(path) = arg.to_str().and_then(|arg| arg.strip_prefix('@')) else {
            out.push(arg.clone());
            continue;
        };
        let failed = |why: &str| format!("failed to load argument file: {why}");
        let text = std::fs::read(path)
            .map_err(|error| failed(&format!("IO error: {path}: {error}")))
            .and_then(|bytes| {
                String::from_utf8(bytes).map_err(|_| failed(&format!("UTF-8 error in {path}")))
            })?;
        out.extend(text.lines().map(OsString::from));
    }
    Ok(out)
}

/// The rendering a command line asks for, before anything else of it is
/// checked: errors of the command line are written in it too.
pub fn rendering(args: &[OsString]) -> Rendering {
    let mut rendering = Rendering::default();
    let mut args = args.iter().filter_map(|arg| arg.to_str()).peekable();
    while let Some(arg) = args.next() {
        let value = match arg.strip_prefix("--error-format") {
            Some("") => args.peek().copied(),
            Some(rest) => rest.strip_prefix('='),
            None => None,
        };
        if let Some(format) = value.and_then(Format::parse) {
            rendering.format = format;
        }
    }
    rendering
}

impl Options {
    /// Whether a panic aborts the program: as asked, and by default where it
    /// cannot unwind.
    pub fn aborts(&self) -> bool {
        (self.codegen.abort).unwrap_or(!self.platform.unwinds())
    }
}

/// Parses `args`, `@file` arguments already expanded.
pub fn parse(args: &[OsString]) -> Result<Options, Refusal> {
    let mut parser = Parser {
        // rustc's default edition, not the course modes'.
        options: Options {
            platform: HOST,
            edition: Edition::E2015,
            ..Options::default()
        },
        seen: Vec::new(),
        free: Vec::new(),
        json: Vec::new(),
        format_given: false,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let Some(text) = arg.to_str() else {
            parser.free.push(arg.clone());
            continue;
        };
        let mut value = |name: &str| -> Result<String, Refusal> {
            let missing = || format!("Argument to option '{name}' missing");
            let value = args.next().ok_or_else(missing)?;
            (value.to_str().map(str::to_owned))
                .ok_or_else(|| format!("argument to option '{name}' is not valid Unicode"))
        };
        if text == "--" {
            parser.free.extend(args.by_ref().cloned());
        } else if let Some(long) = text.strip_prefix("--") {
            let (name, given) = match long.split_once('=') {
                Some((name, given)) => (name, Some(given.to_owned())),
                None => (long, None),
            };
            let known = LONG.iter().find(|(known, _)| *known == name);
            let &(name, arity) = known.ok_or_else(|| unrecognized(name))?;
            match (arity, given) {
                (Flag, None) => parser.option(name, arity, String::new())?,
                (Flag, Some(_)) => {
                    return Err(format!("Option '{name}' does not take an argument"));
                }
                (_, Some(given)) => parser.option(name, arity, given)?,
                (_, None) => {
                    let given = value(name)?;
                    parser.option(name, arity, given)?;
                }
            }
        } else if text.len() > 1 && text.starts_with('-') {
            // A cluster: flags, then at most one option with an argument,
            // which is the rest of the word or the next one.
            for (at, letter) in text.char_indices().skip(1) {
                let known = SHORT.iter().find(|(known, _, _)| *known == letter);
                let &(_, name, arity) =
                    known.ok_or_else(|| unrecognized(letter.encode_utf8(&mut [0; 4])))?;
                if arity == Flag {
                    parser.option(name, arity, String::new())?;
                    continue;
                }
                let rest = &text[at + letter.len_utf8()..];
                let given = match rest.is_empty() {
                    true => value(letter.encode_utf8(&mut [0; 4]))?,
                    false => rest.to_owned(),
                };
                parser.option(name, arity, given)?;
                break;
            }
        } else {
            parser.free.push(arg.clone());
        }
    }
    parser.finish()
}

fn unrecognized(name: &str) -> Refusal {
    format!("Unrecognized option: '{name}'")
}

/// The rejection of a census entry this compiler does not support.
fn unsupported(what: &str) -> Refusal {
    format!("`{what}` is not supported by urustc")
}

struct Parser {
    options: Options,
    /// The [`Single`] options given.
    seen: Vec<&'static str>,
    free: Vec<OsString>,
    json: Vec<String>,
    format_given: bool,
}

impl Parser {
    fn option(&mut self, name: &'static str, arity: Arity, value: String) -> Result<(), Refusal> {
        if arity == Single {
            if self.seen.contains(&name) {
                return Err(format!("Option '{name}' given more than once"));
            }
            self.seen.push(name);
        }
        let options = &mut self.options;
        match name {
            "help" => options.help = true,
            "version" => options.version = true,
            "verbose" => options.verbose = true,
            "test" => options.test = true,
            "urustc-build-library" => options.build_library = Some(value),
            "urustc-build-sysroot" => options.build_sysroot = true,
            "urustc-last-library" => options.last_library = Some(value),
            "O" => options.codegen.opt_level = 3,
            // No debug information is written (the census's difference).
            "g" => {}
            "cfg" => options.cfg.push(parse_option(&value)?),
            "check-cfg" => options.check_cfg.push(value),
            "crate-name" => options.crate_name = Some(value),
            "crate-type" => self.crate_types(&value)?,
            "edition" => options.edition = edition(&value)?,
            "emit" => self.emit(&value)?,
            "print" => options.print.push(print(&value)?),
            "o" => options.output = Some(PathBuf::from(value)),
            "out-dir" => options.out_dir = Some(PathBuf::from(value)),
            "extern" => options.externs.push(external(&value)?),
            "L" => self.search(&value)?,
            "l" => options.native.push(native(&value)?),
            "target" => {
                options.platform = Platform::parse(&value)
                    .ok_or_else(|| unsupported(&format!("--target {value}")))?;
            }
            "sysroot" => options.sysroot = Some(PathBuf::from(value)),
            "allow" | "warn" | "force-warn" | "deny" | "forbid" => {
                options.lints.push((name, value));
            }
            "cap-lints" => {
                if !["allow", "warn", "deny", "forbid", "force-warn", "expect"]
                    .contains(&value.as_str())
                {
                    return Err(format!("unknown lint level: `{value}`"));
                }
                options.cap_lints = Some(value);
            }
            "error-format" => {
                self.format_given = true;
                options.rendering.format = Format::parse(&value).ok_or_else(|| {
                    format!(
                        "argument for `--error-format` must be `human`, `json` or `short` (instead was `{value}`)"
                    )
                })?;
            }
            "json" => self.json.extend(value.split(',').map(str::to_owned)),
            "color" => {
                options.rendering.color = match value.as_str() {
                    "always" => Some(true),
                    "never" => Some(false),
                    "auto" => None,
                    _ => {
                        return Err(format!(
                            "argument for `--color` must be `auto`, `always` or `never` (instead was `{value}`)"
                        ));
                    }
                };
            }
            "diagnostic-width" => {
                let width = value.parse().map_err(|_| {
                    String::from("`--diagnostic-width` must be an positive integer")
                })?;
                options.rendering.width = Some(width);
            }
            "codegen" => self.codegen(&value)?,
            "explain" => return Err(unsupported("--explain")),
            "remap-path-prefix" => return Err(unsupported("--remap-path-prefix")),
            "remap-path-scope" => return Err(unsupported("--remap-path-scope")),
            _ => return Err("the option `Z` is only accepted on the nightly compiler".into()),
        }
        Ok(())
    }

    fn crate_types(&mut self, value: &str) -> Result<(), Refusal> {
        for name in value.split(',') {
            let known = CrateType::parse(name).ok_or_else(|| {
                format!(
                    "unknown crate type: `{name}`, expected one of: `lib`, `rlib`, `staticlib`, `dylib`, `cdylib`, `bin`, `proc-macro`"
                )
            })?;
            if !self.options.crate_types.contains(&known) {
                self.options.crate_types.push(known);
            }
        }
        Ok(())
    }

    fn emit(&mut self, value: &str) -> Result<(), Refusal> {
        for word in value.split(',') {
            let (name, path) = match word.split_once('=') {
                Some((name, path)) => (name, Some(PathBuf::from(path))),
                None => (word, None),
            };
            let Some(emit) = Emit::parse(name) else {
                return Err(match census::class(census::EMIT, name) {
                    Some(_) => unsupported(&format!("--emit={name}")),
                    None => format!(
                        "unknown emission type: `{name}` - expected one of: {}",
                        census::known(census::EMIT)
                    ),
                });
            };
            let emits = &mut self.options.emit;
            match emits.iter_mut().find(|(known, _)| *known == emit) {
                Some(known) => known.1 = path,
                None => emits.push((emit, path)),
            }
        }
        Ok(())
    }

    fn search(&mut self, value: &str) -> Result<(), Refusal> {
        let (kind, path) = match value.split_once('=') {
            Some((kind @ ("native" | "crate" | "dependency" | "all"), path)) => (kind, path),
            Some(("framework", _)) => {
                return Err(
                    "search path kind `framework` is only supported on Apple targets".into(),
                );
            }
            _ => ("all", value),
        };
        if path.is_empty() {
            return Err("empty search path given via `-L`".into());
        }
        if matches!(kind, "native" | "all") {
            self.options.native_search.push(PathBuf::from(path));
        }
        if kind != "native" {
            self.options.crate_search.push(PathBuf::from(path));
        }
        Ok(())
    }

    fn codegen(&mut self, value: &str) -> Result<(), Refusal> {
        let (key, given) = match value.split_once('=') {
            Some((key, given)) => (key, Some(given)),
            None => (value, None),
        };
        // rustc spells a setting with either separator.
        let name = key.replace('_', "-");
        match census::class(census::CODEGEN, &name) {
            Some(Class::Accepted) => {}
            Some(Class::Removed) => {
                return Err(format!("`-C {name}`: this option has been removed"));
            }
            Some(_) => return Err(unsupported(&format!("-C {name}"))),
            None => return Err(format!("unknown codegen option: `{key}`")),
        }
        let codegen = &mut self.options.codegen;
        let wrong = |expected: &str| match given {
            Some(given) => {
                format!(
                    "incorrect value `{given}` for codegen option `{name}` - {expected} was expected"
                )
            }
            None => format!("codegen option `{name}` requires {expected} (`-C {name}=<value>`)"),
        };
        let boolean = || match given {
            None | Some("y" | "yes" | "on" | "true") => Ok(true),
            Some("n" | "no" | "off" | "false") => Ok(false),
            Some(_) => Err(wrong(
                "one of: `y`, `yes`, `on`, `true`, `n`, `no`, `off` or `false`",
            )),
        };
        let one_of = |values: &[&str], expected: &str| match given {
            Some(given) if values.contains(&given) => Ok(()),
            _ => Err(wrong(expected)),
        };
        let string = || given.ok_or_else(|| wrong("a string"));
        match name.as_str() {
            "opt-level" => {
                codegen.opt_level = match string()? {
                    level @ ("0" | "1" | "2" | "3") => u32::from(level.as_bytes()[0] - b'0'),
                    "s" | "z" => 2,
                    level => {
                        return Err(format!(
                            "optimization level needs to be between 0-3, s or z (instead was `{level}`)"
                        ));
                    }
                };
            }
            "debug-assertions" => codegen.debug_assertions = Some(boolean()?),
            "overflow-checks" => codegen.overflow_checks = Some(boolean()?),
            "panic" => {
                one_of(&["abort", "unwind"], "either `unwind` or `abort`")?;
                codegen.abort = Some(given == Some("abort"));
            }
            "metadata" => {
                let words = string()?.split_whitespace();
                codegen.metadata.extend(words.map(str::to_owned));
            }
            "extra-filename" => codegen.extra_filename = string()?.to_owned(),
            "strip" => {
                codegen.strip = match string()? {
                    "none" => Strip::None,
                    "debuginfo" => Strip::Debuginfo,
                    "symbols" => Strip::Symbols,
                    _ => return Err(wrong("either `none`, `debuginfo`, or `symbols`")),
                };
            }
            "linker" => codegen.linker = Some(PathBuf::from(string()?)),
            "link-arg" => codegen.link_args.push(string()?.to_owned()),
            "link-args" => {
                let words = string()?.split_whitespace();
                codegen.link_args.extend(words.map(str::to_owned));
            }
            // Accepted without an observable effect: their values are
            // still checked.
            "codegen-units" => {
                let units = string()?.parse::<u32>().ok().filter(|&units| units > 0);
                units.ok_or_else(|| wrong("a number"))?;
            }
            "incremental" => codegen.incremental = Some(PathBuf::from(string()?)),
            "prefer-dynamic" => codegen.prefer_dynamic = boolean()?,
            "rpath" | "embed-bitcode" => drop(boolean()?),
            "debuginfo" => one_of(
                &[
                    "0",
                    "1",
                    "2",
                    "none",
                    "line-directives-only",
                    "line-tables-only",
                    "limited",
                    "full",
                ],
                "either an integer (0, 1, 2), `none`, `line-directives-only`, `line-tables-only`, `limited`, or `full`",
            )?,
            "split-debuginfo" => one_of(
                &["off", "packed", "unpacked"],
                "one of supported split-debuginfo modes (`off`, `packed`, or `unpacked`)",
            )?,
            "lto" if !matches!(given, Some("thin" | "fat")) => drop(boolean()?),
            // `lto=thin|fat`, and `linker-plugin-lto`'s switch or path.
            _ => {}
        }
        Ok(())
    }

    fn finish(mut self) -> Result<Options, Refusal> {
        let options = &mut self.options;
        for name in &self.json {
            match census::class(census::JSON, name) {
                Some(Class::Accepted) => {}
                Some(_) => return Err(unsupported(&format!("--json={name}"))),
                None => return Err(format!("unknown `--json` option `{name}`")),
            }
            let rendering = &mut options.rendering;
            match name.as_str() {
                "artifacts" => rendering.artifacts = true,
                "diagnostic-short" => rendering.json_short = true,
                "diagnostic-rendered-ansi" => rendering.json_color = true,
                // No lint of this compiler is a future incompatibility
                // report.
                _ => {}
            }
        }
        if !self.json.is_empty() && !(self.format_given && options.rendering.format == Format::Json)
        {
            return Err("using `--json` requires also using `--error-format=json`".into());
        }
        if options.rendering.json_short && options.rendering.json_color {
            return Err(
                "`--json=diagnostic-short` and `--json=diagnostic-rendered-ansi` conflict".into(),
            );
        }
        if let [first, second, ..] = self.free.as_slice() {
            return Err(format!(
                "multiple input filenames provided (first two filenames are `{}` and `{}`)",
                first.display(),
                second.display()
            ));
        }
        if !options.check_cfg.is_empty() {
            options.expected = Some(Rc::new(Expected::new(&options.check_cfg)?));
        }
        options.emit.sort();
        options.input = self.free.pop();
        Ok(self.options)
    }
}

fn edition(value: &str) -> Result<Edition, Refusal> {
    match Edition::parse(value) {
        Some(edition) => Ok(edition),
        None if value == "future" => Err(
            "the crate requires edition future, but the latest edition supported by this Rust version is 2024".into(),
        ),
        None => Err(format!(
            "argument for `--edition` must be one of: 2015|2018|2021|2024|future. (instead was `{value}`)"
        )),
    }
}

fn print(value: &str) -> Result<Print, Refusal> {
    let (name, file) = match value.split_once('=') {
        Some((name, file)) => (name, Some(file)),
        None => (value, None),
    };
    if let Some(print) = Print::parse(name) {
        return match file {
            None => Ok(print),
            Some(_) => Err(unsupported(&format!("--print {value}"))),
        };
    }
    Err(match census::class(census::PRINT, name) {
        Some(Class::Unstable) => format!(
            "the `-Z unstable-options` flag must also be passed to enable the `{name}` print option"
        ),
        Some(_) => unsupported(&format!("--print {name}")),
        None => format!(
            "unknown print request: `{name}`; valid print requests are: {}",
            census::known(census::PRINT)
        ),
    })
}

fn external(value: &str) -> Result<Extern, Refusal> {
    let (name, path) = match value.split_once('=') {
        Some((name, path)) => (name, Some(PathBuf::from(path))),
        None => (value, None),
    };
    if name.contains(':') {
        return Err(
            "the `-Z unstable-options` flag must also be passed to enable `--extern` options"
                .into(),
        );
    }
    if !urc_frontend_rust::metadata::profiles::is_crate_name(name) {
        return Err(format!(
            "crate name `{name}` passed to `--extern` is not a valid ASCII identifier"
        ));
    }
    Ok(Extern {
        name: name.to_owned(),
        path,
    })
}

fn native(value: &str) -> Result<NativeLibrary, Refusal> {
    let (kind, rest) = match value.split_once('=') {
        Some((kind, rest)) => (kind, rest),
        None => ("dylib", value),
    };
    let (kind, modifiers) = match kind.split_once(':') {
        Some((kind, modifiers)) => (kind, modifiers),
        None => (kind, ""),
    };
    let is_static = match kind {
        "static" => true,
        "dylib" => false,
        "framework" => {
            return Err("library kind `framework` is only supported on Apple targets".into());
        }
        _ => {
            return Err(format!(
                "unknown library kind `{kind}`, expected one of: static, dylib, framework, link-arg"
            ));
        }
    };
    // `NAME:RENAME` renames a library its crate's `#[link]` names.
    let name = rest.rsplit_once(':').map_or(rest, |(_, renamed)| renamed);
    if name.is_empty() {
        return Err("library name must not be empty".into());
    }
    let mut library = NativeLibrary {
        name: name.to_owned(),
        is_static,
        verbatim: false,
        whole_archive: false,
        as_needed: false,
    };
    for modifier in modifiers.split(',').filter(|word| !word.is_empty()) {
        let (on, word) = match modifier.split_at_checked(1) {
            Some(("+", word)) => (true, word),
            Some(("-", word)) => (false, word),
            _ => {
                return Err("invalid linking modifier syntax, expected '+' or '-' prefix before one of: bundle, verbatim, whole-archive, as-needed".into());
            }
        };
        match word {
            "verbatim" => library.verbatim = on,
            "whole-archive" if is_static => library.whole_archive = on,
            "as-needed" if !is_static => library.as_needed = on,
            "bundle" if is_static => {}
            "bundle" | "whole-archive" => {
                return Err(format!(
                    "linking modifier `{word}` is only compatible with `static` linking kind"
                ));
            }
            "as-needed" => {
                return Err(
                    "linking modifier `as-needed` is only compatible with `dylib` linking kind"
                        .into(),
                );
            }
            _ => {
                return Err(format!(
                    "unknown linking modifier `{word}`, expected one of: bundle, verbatim, whole-archive, as-needed"
                ));
            }
        }
    }
    Ok(library)
}
