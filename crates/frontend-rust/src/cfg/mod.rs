//! Conditional compilation (PA3): the configuration of the course target,
//! command-line `--cfg` options, predicate evaluation and the effects of
//! `cfg` and `cfg_attr` attributes.
//!
//! PA3 computes configuration facts. The syntax owner decides which
//! attributes belong to a construct and whether a disabled construct is
//! removed.

pub mod checkcfg;
mod effects;
pub mod knowncfgs;
mod link;
mod predicate;

use std::collections::{HashMap, HashSet};

use crate::attr::{AttrError, AttrErrorKind};
use crate::diag::SourceError;
use crate::lexer::{Lexer, Punct, TokenKind, keyword};
use crate::literal::{self, Literal, LiteralErrorKind};

#[allow(unused_imports)]
pub use effects::{AttrEffect, Configurer, Effect};
#[allow(unused_imports)]
pub use link::{is_link, operands as link_operands};
#[allow(unused_imports)]
pub use predicate::{Captured, Demand, Evaluator, Ext, List, captured_str};

/// The message of a demanded `target_has_atomic_load_store` use without
/// authority (PA8).
pub const ATOMIC_GATE: &str = "cfg(target_has_atomic_load_store) requires cfg_target_has_atomic or its actual macro allowance";

/// The message of a demanded `target_has_reliable_f16`,
/// `target_has_reliable_f16_math`, `target_has_reliable_f128` or
/// `target_has_reliable_f128_math` use without authority (PA42).
pub const RELIABLE_FLOAT_GATE: &str =
    "float reliability cfg requires cfg_target_has_reliable_f16_f128 or its actual macro allowance";

/// The nesting limit of predicates, and separately of `cfg_attr`
/// expansions.
pub const NESTING_LIMIT: u32 = 128;

/// The source role a crate root's `no_core` and `no_std` attributes
/// must match (PA41). The reference checks it once the root's attributes
/// are known, before module files load and before resolution.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SourceGate {
    /// No source role, or an ordinary library built for the bootstrap
    /// profile: the crate is not `no_core`.
    #[default]
    Ordinary,
    /// `--source-core`: the crate is `no_core` with its feature.
    Provider,
    /// `--source-client`: the crate is `no_core` with its feature, or
    /// `no_std` over a provider named `core` (`core`), or links the
    /// hosted toolchain's `std` (PA46).
    Client { core: bool, std: bool },
}

impl SourceGate {
    /// The contract's first broken rule for a root that is `no_core`,
    /// `no_std` and requests the `no_core` feature.
    pub fn check(self, no_core: bool, no_std: bool, feature: bool) -> Result<(), &'static str> {
        match self {
            SourceGate::Ordinary if no_core => {
                Err("no_core requires explicit source-core configuration")
            }
            SourceGate::Provider if !no_core => Err("source-core provider requires no_core"),
            SourceGate::Provider if !feature => Err("no_core requires its explicit source feature"),
            SourceGate::Client { .. } if no_core && !feature => {
                Err("source client requires no_core and its explicit source feature")
            }
            SourceGate::Client { std: false, .. } if !no_core && !no_std => {
                Err("source client requires no_core with its source feature or no_std over core")
            }
            SourceGate::Client { core: false, .. } if !no_core => {
                Err("no_std source client requires its core provider")
            }
            _ => Ok(()),
        }
    }
}

/// A set of configuration options: bare flags and key/value pairs. A key
/// can have several values, and a key/value does not set the bare flag.
#[derive(Clone, Debug, Default)]
pub struct Config {
    flags: HashSet<Box<str>>,
    values: HashMap<Box<str>, HashSet<Box<str>>>,
    /// Whether demanded gated options need their feature or a macro
    /// allowance: `target_has_atomic_load_store` (PA8) and the reliable
    /// float options (PA42).
    pub gate_cfgs: bool,
    /// Whether the crate root enables `cfg_target_has_atomic`.
    pub atomic_feature: bool,
    /// Whether the crate root enables `cfg_target_has_reliable_f16_f128`
    /// (PA42).
    pub reliable_floats_feature: bool,
    /// The expanded crate is only listed (`--emit-expanded-crate`): its
    /// type and const parameters are numbered where they are declared,
    /// not after the items.
    pub lists_definitions: bool,
    /// `--cap-lints=allow`: expansion's lints (PA31 deprecated macros)
    /// are allowed.
    pub cap_lints: bool,
    /// Skip capturing doc-comment attributes (`///`, `//!`, `/**`, `/*!`)
    /// into the AST attribute forest when neither AST dumps, `missing_docs`
    /// lints, nor procedural macros can observe them.
    pub skip_docs: bool,
    /// A `#![no_core]` crate: no builtin macro prelude, so neither the
    /// builtin bang macros nor the prelude attribute macros resolve
    /// without a declaration (PA31).
    pub no_prelude: bool,
    /// The crate is a `--source-core` provider (PA31): only it may bind
    /// builtin macros ([`crate::expand::declared`]).
    pub source_core: bool,
    /// The source role the crate root's `no_core` and `no_std` must
    /// match (PA41).
    pub source_gate: SourceGate,
    /// The crate's `--edition` (PA34).
    pub edition: crate::edition::Edition,
    /// `--panic=unwind` (PA38 macro hosts, PA40): `cfg(panic = "unwind")`.
    pub unwind: bool,
    /// The session's procedural-macro options (PA38).
    pub procedural: Option<std::rc::Rc<crate::expand::procedural::Options>>,
    /// The unit a rustc command line compiles (PA46).
    pub session: Option<std::rc::Rc<crate::session::Session>>,
}

impl Config {
    /// The fixed course profile plus custom command-line options.
    /// This configuration with the course target and `custom` as its only
    /// options (PA33: a whole-graph guest's own `--source-guest-cfg`).
    pub fn with_options(&self, custom: &[CfgOption]) -> Config {
        let mut course = Config::course(custom);
        if self.unwind {
            course.set_unwind();
        }
        Config {
            flags: course.flags,
            values: course.values,
            ..self.clone()
        }
    }

    /// Selects the unwinding panic strategy: `cfg(panic = "unwind")`.
    pub fn set_unwind(&mut self) {
        self.unwind = true;
        let panic = self.values.entry("panic".into()).or_default();
        panic.clear();
        panic.insert("unwind".into());
    }

    /// Marks a procedural-macro crate: `cfg(proc_macro)`, as rustc sets
    /// for the `proc-macro` crate type.
    pub fn set_proc_macro(&mut self) {
        self.insert_flag("proc_macro");
    }

    pub fn course(custom: &[CfgOption]) -> Config {
        let mut config = Config::default();
        COURSE_TARGET.configure(&mut config);
        config.insert_value("panic", "abort");
        for option in custom {
            match &option.value {
                None => config.insert_flag(&option.name),
                Some(value) => config.insert_value(&option.name, value),
            }
        }
        config
    }

    fn insert_flag(&mut self, name: &str) {
        self.flags.insert(name.into());
    }

    fn insert_value(&mut self, name: &str, value: &str) {
        self.values
            .entry(name.into())
            .or_default()
            .insert(value.into());
    }

    /// The options that hold, sorted as rustc's `--print cfg` lists them.
    /// The options only a feature lets a crate name (rustc's
    /// `GATED_CFGS`) are listed when `gated`.
    pub fn list(&self, gated: bool) -> Vec<String> {
        let listed = |name: &str| gated || !GATED_OPTIONS.contains(&name);
        let mut out: Vec<String> = Vec::new();
        for name in &self.flags {
            let name: &str = name;
            // The bare atomic flag has a gate its values do not.
            if listed(name) && (gated || name != "target_has_atomic") {
                out.push(name.to_owned());
            }
        }
        for (name, values) in &self.values {
            let name: &str = name;
            if listed(name) {
                for value in values {
                    out.push(format!("{name}=\"{value}\""));
                }
            }
        }
        out.sort_unstable();
        out
    }

    pub fn has_flag(&self, name: &str) -> bool {
        self.flags.contains(name)
    }

    pub fn has_value(&self, name: &str, value: &str) -> bool {
        self.values
            .get(name)
            .is_some_and(|values| values.contains(value))
    }
}

/// The facts of a compilation target that its configuration is computed
/// from.
struct Target {
    arch: &'static str,
    os: &'static str,
    env: &'static str,
    abi: &'static str,
    vendor: &'static str,
    endian: &'static str,
    families: &'static [&'static str],
    pointer_width: u32,
    /// Enabled target features.
    features: &'static [&'static str],
    min_atomic_width: u32,
    max_atomic_width: u32,
    /// Whether atomic compare-and-swap is available.
    atomic_cas: bool,
    /// ABI alignment in bits of the 8-, 16-, 32-, 64- and 128-bit integers.
    integer_align: [u32; 5],
    pointer_align: u32,
}

/// `x86_64-unknown-linux-gnu` with baseline x86-64 features.
const COURSE_TARGET: Target = Target {
    arch: "x86_64",
    os: "linux",
    env: "gnu",
    abi: "",
    vendor: "unknown",
    endian: "little",
    families: &["unix"],
    pointer_width: 64,
    features: &["fxsr", "sse", "sse2"],
    min_atomic_width: 8,
    max_atomic_width: 64,
    atomic_cas: true,
    integer_align: [8, 16, 32, 64, 128],
    pointer_align: 64,
};

impl Target {
    fn configure(&self, config: &mut Config) {
        config.insert_value("target_arch", self.arch);
        config.insert_value("target_os", self.os);
        config.insert_value("target_env", self.env);
        config.insert_value("target_abi", self.abi);
        config.insert_value("target_vendor", self.vendor);
        config.insert_value("target_endian", self.endian);
        config.insert_value("target_pointer_width", &self.pointer_width.to_string());
        for &family in self.families {
            config.insert_value("target_family", family);
            match family {
                "unix" => config.insert_flag("unix"),
                "windows" => config.insert_flag("windows"),
                _ => {}
            }
        }
        for &feature in self.features {
            config.insert_value("target_feature", feature);
        }
        // Atomic widths, as rustc derives them: the bare flags once any
        // width is atomic, then each width (and `ptr` at the pointer
        // width) whose integer alignment equals its size.
        let mut any_atomic = false;
        for (index, width) in [8, 16, 32, 64, 128].into_iter().enumerate() {
            if !(self.min_atomic_width..=self.max_atomic_width).contains(&width) {
                continue;
            }
            if !any_atomic {
                any_atomic = true;
                if self.atomic_cas {
                    config.insert_flag("target_has_atomic");
                }
                config.insert_flag("target_has_atomic_load_store");
            }
            let width_name = width.to_string();
            let mut atomic = |name: &str, align: u32| {
                if self.atomic_cas {
                    config.insert_value("target_has_atomic", name);
                }
                if align == width {
                    config.insert_value("target_has_atomic_primitive_alignment", name);
                }
                config.insert_value("target_has_atomic_load_store", name);
            };
            atomic(&width_name, self.integer_align[index]);
            if self.pointer_width == width {
                atomic("ptr", self.pointer_align);
            }
        }
    }
}

/// Options a crate may name only with a feature.
const GATED_OPTIONS: &[&str] = &[
    "contract_checks",
    "fmt_debug",
    "overflow_checks",
    "relocation_model",
    "sanitize",
    "target_has_atomic_load_store",
    "target_has_reliable_f128",
    "target_has_reliable_f128_math",
    "target_has_reliable_f16",
    "target_has_reliable_f16_math",
    "target_object_format",
    "target_thread_local",
    "ub_checks",
];

/// Options the compiler controls: `--cfg` cannot set them, nor any
/// `target_*` key.
const CONTROLLED: &[&str] = &[
    "contract_checks",
    "debug_assertions",
    "fmt_debug",
    "overflow_checks",
    "panic",
    "proc_macro",
    "relocation_model",
    "sanitize",
    "sanitizer_cfi_generalize_pointers",
    "sanitizer_cfi_normalize_integers",
    "ub_checks",
    "unix",
    "windows",
];

/// A command-line configuration option: `NAME` or `NAME="VALUE"`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CfgOption {
    pub name: String,
    pub value: Option<String>,
}

/// Parses a `--cfg` operand. The name is an identifier (raw identifiers
/// allow keyword names) and the value an ordinary or raw string literal
/// without a suffix. Whitespace may separate the tokens.
pub fn parse_option(text: &str) -> Result<CfgOption, String> {
    let invalid = || format!("invalid --cfg option {text:?}; expected NAME or NAME=\"VALUE\"");
    let mut tokens = Lexer::at(text, 0).filter(|token| {
        !matches!(
            token,
            Ok(token) if matches!(
                token.kind,
                TokenKind::Whitespace | TokenKind::LineComment | TokenKind::BlockComment
            )
        )
    });
    let mut next = || tokens.next().transpose().map_err(|_| invalid());
    let name = match next()? {
        Some(token) if token.kind == TokenKind::Ident => {
            let name = &text[token.span.range()];
            if keyword(name.as_bytes()).is_some() {
                return Err(invalid());
            }
            name
        }
        Some(token) if token.kind == TokenKind::RawIdent => {
            let name = &text[token.span.range()][2..];
            if keyword(name.as_bytes()).is_some_and(|kw| !kw.can_be_raw()) {
                return Err(invalid());
            }
            name
        }
        _ => return Err(invalid()),
    };
    let value = match next()? {
        None => None,
        Some(token) if token.kind == TokenKind::Punct(Punct::Eq) => {
            let token = next()?.ok_or_else(invalid)?;
            let mut scratch = Vec::new();
            let value = match token.kind {
                TokenKind::Str | TokenKind::RawStr => {
                    match literal::decode(text, token, &mut scratch) {
                        Ok(Some(Literal::Str(value))) => value.to_owned(),
                        _ => return Err(invalid()),
                    }
                }
                _ => return Err(invalid()),
            };
            if next()?.is_some() {
                return Err(invalid());
            }
            Some(value)
        }
        Some(_) => return Err(invalid()),
    };
    if name.starts_with("target_") || CONTROLLED.contains(&name) {
        return Err(format!(
            "--cfg cannot set the compiler-controlled option {name}"
        ));
    }
    Ok(CfgOption {
        name: name.to_owned(),
        value,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CfgError {
    pub offset: u32,
    pub kind: CfgErrorKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CfgErrorKind {
    /// A missing predicate.
    ExpectedPredicate,
    /// A token that cannot start a predicate: a literal, group or
    /// punctuation (PA41).
    ExpectedPredicateName,
    /// A keyword, or `_`, in predicate position (PA41).
    ExpectedOptionIdentifier,
    /// A predicate name followed by something other than `(...)`,
    /// `= "value"`, a comma or the end; reported at the predicate.
    ExpectedArguments,
    /// `name(...)` other than `all`, `any` or `not`.
    UnknownOperator,
    /// A non-raw `true` or `false` followed by anything but a comma or
    /// the end; reported at the predicate.
    BoolArguments,
    /// `not` with zero or several operands; reported at `not`.
    NotArity,
    /// `cfg` with several predicates; reported at the attribute.
    CfgArity,
    /// A name/value predicate whose value is not a string literal.
    ExpectedString,
    /// A name/value predicate whose value is not one token (none, several
    /// or a group); reported at the predicate.
    ExpectedOneString,
    /// A name/value predicate whose value is an opaque fragment other than
    /// a string literal root (PA8).
    ExpectedCapturedString,
    /// A documentation predicate's value fragment that is not a string
    /// literal without a suffix (PA41).
    MissingCapturedString,
    /// A demanded `target_has_atomic_load_store` without authority (PA8).
    AtomicGate,
    /// A demanded reliable float option without authority (PA42).
    ReliableFloatGate,
    /// A string value that is not a valid PA2 literal (an escape error or
    /// a suffix).
    Literal(LiteralErrorKind),
    /// Invalid syntax of an attribute listed in a `cfg_attr`.
    Attr(AttrErrorKind),
    /// `cfg` or `cfg_attr` without a parenthesized input; reported at the
    /// attribute.
    RequiresParens,
    /// `cfg` or `cfg_attr` in an `unsafe(...)` wrapper; reported at the
    /// attribute.
    UnsafeCfg,
    /// `cfg_attr(predicate)`; reported at the attribute.
    CfgAttrComma,
    /// A selected `cfg_attr` producing `crate_name` or `crate_type`;
    /// reported at the attribute.
    CrateAttribute,
    /// A predicate nested more than [`NESTING_LIMIT`] levels deep.
    PredicateNesting,
    /// A `cfg_attr` expanded from more than [`NESTING_LIMIT`] - 1 nested
    /// `cfg_attr`s; reported at the attribute.
    CfgAttrNesting,
    /// A second `cfg` argument of `#[link(..)]` (PA34); reported at the
    /// attribute.
    LinkCfgDuplicate,
    /// A `#[link(..)]` `cfg` argument without one parenthesized predicate
    /// list (PA34); reported at `cfg`.
    LinkCfgList,
    /// A malformed `#[link(..)]` argument (PA34): a `cfg` followed by a
    /// bracketed or braced group, a bare token, or `=` without a value.
    LinkArguments,
}

impl CfgErrorKind {
    pub fn message(self) -> &'static str {
        match self {
            CfgErrorKind::ExpectedPredicate => "expected cfg predicate",
            CfgErrorKind::ExpectedPredicateName => "expected cfg predicate name",
            CfgErrorKind::ExpectedOptionIdentifier => "expected cfg option identifier",
            CfgErrorKind::ExpectedArguments => "expected cfg predicate arguments",
            CfgErrorKind::UnknownOperator => "unknown cfg predicate operator",
            CfgErrorKind::BoolArguments => "boolean cfg predicate takes no arguments",
            CfgErrorKind::NotArity => "not requires exactly one cfg predicate",
            CfgErrorKind::CfgArity => "cfg requires exactly one predicate",
            CfgErrorKind::ExpectedString => "expected cfg string",
            CfgErrorKind::ExpectedOneString => "expected one cfg string value",
            CfgErrorKind::ExpectedCapturedString => "expected captured string literal",
            CfgErrorKind::MissingCapturedString => "missing captured cfg string",
            CfgErrorKind::AtomicGate => ATOMIC_GATE,
            CfgErrorKind::ReliableFloatGate => RELIABLE_FLOAT_GATE,
            CfgErrorKind::Literal(kind) => kind.message(),
            CfgErrorKind::Attr(kind) => kind.message(),
            CfgErrorKind::RequiresParens => "cfg and cfg_attr require parentheses",
            CfgErrorKind::UnsafeCfg => "cfg and cfg_attr are not unsafe attributes",
            CfgErrorKind::CfgAttrComma => "cfg_attr requires a comma after its predicate",
            CfgErrorKind::CrateAttribute => "crate_name and crate_type are forbidden in cfg_attr",
            CfgErrorKind::PredicateNesting => "cfg predicate nesting exceeds 128 levels",
            CfgErrorKind::CfgAttrNesting => "cfg_attr nesting exceeds 128 levels",
            CfgErrorKind::LinkCfgDuplicate => "duplicate link cfg predicate",
            CfgErrorKind::LinkCfgList => "link cfg requires one predicate list",
            CfgErrorKind::LinkArguments => "expected parenthesized link arguments",
        }
    }
}

impl From<CfgError> for SourceError {
    fn from(error: CfgError) -> SourceError {
        SourceError::new(error.offset, error.kind.message())
    }
}

fn error(offset: u32, kind: CfgErrorKind) -> CfgError {
    CfgError { offset, kind }
}

impl From<AttrError> for CfgError {
    fn from(error: AttrError) -> CfgError {
        CfgError {
            offset: error.offset,
            kind: CfgErrorKind::Attr(error.kind),
        }
    }
}

#[cfg(test)]
mod tests;
