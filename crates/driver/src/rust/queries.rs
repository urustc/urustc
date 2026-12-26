//! The questions a command line asks instead of a build: the version,
//! the usage text and `--print`.

use super::options::{Options, Print};
use super::outputs::Outputs;
use super::platform::HOST;
use super::sysroot::Sysroot;
use urc_frontend_rust::configuration::Config;
use urc_frontend_rust::lints::targetfeatures::Table;

/// The language version implemented: rustc 1.98.0's own identity, which
/// Cargo and build scripts parse.
const RELEASE: &str = "1.98.0";
const COMMIT: &str = "88d9e12ae178fab0fb5cc050a94da85685d449ea";
const DATE: &str = "2026-08-18";

pub const USAGE: &str = "\
Usage: urustc [OPTIONS] INPUT

Compiles the Rust crate rooted at INPUT (`-` for standard input) as
rustc 1.98 does. `@PATH` reads arguments from a file, one per line.

Options:
    -h, --help              Display this message
    -V, --version           Print version information (-vV for all of it)
        --cfg SPEC          Set a configuration option
        --check-cfg SPEC    List expected configuration options
        --crate-name NAME   Name the crate
        --crate-type TYPES  bin, lib, rlib, dylib, cdylib or proc-macro
        --edition YEAR      2015, 2018, 2021 or 2024 (rustc's default: 2015)
        --emit KINDS        link, metadata, dep-info or llvm-ir (LowIR text),
                            each with an optional =PATH
        --print KINDS       cfg, crate-name, file-names, host-tuple,
                            split-debuginfo, sysroot, target-features or
                            target-libdir
    -o FILE, --out-dir DIR  Name the output or its folder
        --extern NAME=PATH  Use a compiled library
    -L [KIND=]PATH          Search a folder for libraries
    -l [KIND=]NAME          Link a native library
        --sysroot PATH      Use another sysroot
        --target TUPLE      x86_64-unknown-linux-gnu or aarch64-unknown-linux-gnu
        --test              Build a test harness
    -O, -g                  -C opt-level=3, -C debuginfo=2
    -C, --codegen OPT=VALUE Set a code generation option
    -A, -W, -D, -F LINT     Allow, warn, deny or forbid a lint
        --force-warn LINT, --cap-lints LEVEL
        --error-format human|short|json, --json KINDS, --color WHEN,
        --diagnostic-width WIDTH
    -v, --verbose           Use verbose output
";

pub fn version(verbose: bool) -> String {
    let line = format!("rustc {RELEASE} ({} {DATE})\n", &COMMIT[..9]);
    let host = HOST.name();
    match verbose {
        false => line,
        true => format!(
            "{line}binary: rustc\ncommit-hash: {COMMIT}\ncommit-date: {DATE}\nhost: {host}\nrelease: {RELEASE}\n"
        ),
    }
}

/// What the `--print` kinds that read the crate need: its name and its
/// outputs.
pub type Named<'n> = (&'n str, &'n Outputs<'n>);

/// The answers of every `--print`, in order.
pub fn answers(
    options: &Options,
    sysroot: &Sysroot,
    named: Option<Named<'_>>,
    (config, unstable): (&Config, bool),
) -> String {
    let mut out = String::new();
    let mut line = |text: &str| {
        out.push_str(text);
        out.push('\n');
    };
    for print in &options.print {
        match print {
            Print::Cfg => config.list(unstable).iter().for_each(|cfg| line(cfg)),
            Print::HostTuple => line(HOST.name()),
            Print::SplitDebuginfo => ["off", "packed", "unpacked"]
                .into_iter()
                .for_each(&mut line),
            Print::Sysroot => line(&sysroot.path().display().to_string()),
            Print::TargetFeatures => {
                line("Features supported by rustc for this target:");
                let mut features: Vec<&str> = Table::of(options.platform)
                    .supported_names()
                    .chain(std::iter::once("crt-static"))
                    .collect();
                features.sort_unstable();
                features.dedup();
                for name in features {
                    line(&format!("    {name:<31} - Target feature `{name}`."));
                }
            }
            Print::TargetLibdir => line(&sysroot.libraries(options.platform).display().to_string()),
            Print::CrateName => named.iter().for_each(|(name, _)| line(name)),
            Print::FileNames => (named.iter())
                .flat_map(|(_, outputs)| outputs.file_names())
                .for_each(|name| line(&name)),
        }
    }
    out
}

/// Whether a `--print` of `options` reads the crate.
pub fn needs_crate(options: &Options) -> bool {
    (options.print.iter()).any(|print| matches!(print, Print::CrateName | Print::FileNames))
}
