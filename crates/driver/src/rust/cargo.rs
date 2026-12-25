//! `cargo urc`: runs Cargo with urustc as its compiler, in a target folder of
//! its own, and says what was reused. It decides nothing about a build.

use std::ffi::{OsStr, OsString};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

use super::json;
use super::reuse::store;

const HELP: &str = "\
Runs Cargo with urustc as its compiler, and compiles again only what an edit
can have changed.

Usage: cargo urc [OPTIONS] COMMAND [ARGUMENTS]

Every command and option of Cargo works. The build is in the folder `urc` of
the workspace's target folder, unless --target-dir names another.

Options, anywhere before `--`:
  --explain-reuse  Say what was done with each unit, and why
  --check-reuse    Compile what would be reused too, and fail if it differs
  --no-reuse       Compile every unit that Cargo runs

Environment:
  RUSTC                The compiler, by default the urustc beside this command
  CARGO_INCREMENTAL    0 is --no-reuse
  URUSTC_REUSE_REPORT  A file that gets a line of JSON for each unit
";

/// How long a unit's folder stays that no build has used.
const KEPT: Duration = Duration::from_secs(30 * 24 * 3600);

/// The command line, without the options that are not Cargo's.
#[derive(Debug, Default, PartialEq)]
struct Request {
    cargo: Vec<OsString>,
    /// The options that decide which workspace it is.
    place: Vec<OsString>,
    target: Option<PathBuf>,
    explains: bool,
    checks: bool,
    compiles_all: bool,
    helps: bool,
}

impl Request {
    fn parse(args: &[OsString]) -> Request {
        // Cargo gives a command its own name first.
        let args = match args {
            [first, rest @ ..] if first == "urc" => rest,
            args => args,
        };
        let own = args.iter().position(|arg| arg == "--");
        let (own, rest) = args.split_at(own.unwrap_or(args.len()));
        let mut request = Request {
            helps: matches!(own, [] | [_]) && own.iter().all(|arg| arg == "--help" || arg == "-h"),
            ..Request::default()
        };
        let mut own = own.iter();
        while let Some(arg) = own.next() {
            match arg.to_str() {
                Some("--explain-reuse") => request.explains = true,
                Some("--check-reuse") => request.checks = true,
                Some("--no-reuse") => request.compiles_all = true,
                text => {
                    request.cargo.push(arg.clone());
                    let (name, value) = match text.and_then(|text| text.split_once('=')) {
                        Some((name, value)) => (name, Some(OsString::from(value))),
                        None => (text.unwrap_or_default(), None),
                    };
                    let places = ["--manifest-path", "--config", "-C", "-Z"].contains(&name);
                    if !places && name != "--target-dir" {
                        continue;
                    }
                    let given = value.is_some();
                    let Some(value) = value.or_else(|| own.next().cloned()) else {
                        break;
                    };
                    if !given {
                        request.cargo.push(value.clone());
                    }
                    if places {
                        request.place.extend([name.into(), value]);
                    } else {
                        request.target = Some(value.into());
                    }
                }
            }
        }
        request.cargo.extend_from_slice(rest);
        request
    }
}

pub fn main(args: &[OsString]) -> ExitCode {
    let request = Request::parse(args);
    if request.helps {
        print!("{HELP}");
        return ExitCode::SUCCESS;
    }
    match run(&request) {
        Ok(status) => status,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(request: &Request) -> Result<ExitCode, String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(&cargo);
    command.args(&request.cargo).env("URUSTC_REUSE", "1");
    if std::env::var_os("RUSTC").is_none() {
        command.env("RUSTC", beside()?);
    }
    let target = match &request.target {
        Some(target) => Some(target.clone()),
        None => folder(&cargo, &request.place).map(|target| target.join("urc")),
    };
    if let Some(target) = &target {
        command.env("CARGO_TARGET_DIR", target);
    }
    if request.compiles_all {
        command.env("CARGO_INCREMENTAL", "0");
    } else if std::env::var_os("CARGO_INCREMENTAL").is_none() {
        // Cargo asks for it in development builds alone.
        command.env("CARGO_INCREMENTAL", "1");
    }
    if request.checks {
        command.env("URUSTC_REUSE_CHECK", "1");
    }
    let report = request.explains.then(Report::new);
    if let Some(report) = &report {
        command.env("URUSTC_REUSE_REPORT", &report.path);
    }
    let status = command.status().map_err(|error| {
        let cargo = Path::new(&cargo).display();
        format!("cannot run {cargo}: {error}")
    })?;
    if let Some(report) = report {
        eprint!("{}", explained(&report.taken()));
    }
    if let Some(target) = target {
        prune(&target);
    }
    Ok(match status.code() {
        Some(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        // A signal ended it.
        None => ExitCode::FAILURE,
    })
}

/// The compiler in the folder of this command.
fn beside() -> Result<PathBuf, String> {
    let this = std::env::current_exe().map_err(|error| error.to_string())?;
    let compiler = this.with_file_name("urustc");
    match compiler.is_file() {
        true => Ok(compiler),
        false => Err(format!(
            "there is no {}. Set RUSTC to a urustc",
            compiler.display()
        )),
    }
}

/// The target folder of the workspace, if the command is run in one.
fn folder(cargo: &OsStr, place: &[OsString]) -> Option<PathBuf> {
    let asked = Command::new(cargo)
        .args(["metadata", "--no-deps", "--format-version=1"])
        .args(place)
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8(asked.stdout).ok()?;
    json::string(&text, "target_directory").map(PathBuf::from)
}

/// Where the compilers report to: the user's file, or one for this build.
struct Report {
    path: PathBuf,
    /// What is in it already, and whether it stays.
    before: Option<u64>,
}

impl Report {
    fn new() -> Report {
        if let Some(path) = std::env::var_os("URUSTC_REUSE_REPORT") {
            let before = std::fs::metadata(&path).map_or(0, |about| about.len());
            return Report {
                path: path.into(),
                before: Some(before),
            };
        }
        let name = format!("cargo-urc-{}.report", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_file(&path);
        Report { path, before: None }
    }

    /// The lines of this build.
    fn taken(&self) -> String {
        let mut text = String::new();
        // Without a file, no unit was run.
        if let Ok(mut file) = std::fs::File::open(&self.path) {
            let _ = file.seek(SeekFrom::Start(self.before.unwrap_or(0)));
            let _ = file.read_to_string(&mut text);
        }
        if self.before.is_none() {
            let _ = std::fs::remove_file(&self.path);
        }
        text
    }
}

/// A line for each unit of `report`, those with work first, and their number.
fn explained(report: &str) -> String {
    let mut rows = Vec::new();
    let (mut compiled, mut reused, mut linked) = (0, 0, 0);
    for line in report.lines() {
        let field = |name| json::string(line, name).unwrap_or_default();
        let is = |name: &str| line.contains(&format!("\"{name}\":true"));
        let action = field("action");
        let links = is("linked");
        linked += u32::from(links);
        let rank = match action.as_str() {
            "reused" => {
                reused += 1;
                2 - u8::from(links)
            }
            _ => {
                compiled += 1;
                0
            }
        };
        let action = match (rank, action.as_str()) {
            (1, _) => "linked".to_owned(),
            (_, action) => action.to_owned(),
        };
        let mut unit = field("crate");
        if unit.starts_with("build_script_") {
            unit = format!("{} (build script)", field("package"));
        } else if is("test") {
            unit.push_str(" (test)");
        }
        rows.push((rank, action, unit, field("reason")));
    }
    // Units end in no fixed order.
    rows.sort();
    let width = rows.iter().map(|(_, _, unit, _)| unit.chars().count());
    let width = width.max().unwrap_or(0);
    let mut text = String::new();
    for (_, action, unit, reason) in rows {
        let line = format!("{action:9} {unit:width$}  {reason}");
        text.push_str(line.trim_end());
        text.push('\n');
    }
    text + &format!("{compiled} compiled, {reused} reused, {linked} linked\n")
}

/// Removes the units under `target` that no build has used for a long time.
fn prune(target: &Path) {
    let folders = |path: &Path| -> Vec<PathBuf> {
        let entries = std::fs::read_dir(path).into_iter().flatten().flatten();
        let folders = entries.filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()));
        folders.map(|entry| entry.path()).collect()
    };
    // A profile's folder, or one of a target that has profiles.
    for profile in folders(target) {
        for folder in folders(&profile).into_iter().chain([profile]) {
            if folder.file_name() != Some(OsStr::new("incremental")) {
                store::prune(&folder.join("incremental"), KEPT);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(args: &str) -> Request {
        let args: Vec<OsString> = args.split_whitespace().map(OsString::from).collect();
        Request::parse(&args)
    }

    #[test]
    fn its_own_options_are_not_cargos() {
        let request = parsed("urc --explain-reuse build -p app --check-reuse -- --no-reuse");
        assert!(request.explains && request.checks && !request.compiles_all);
        assert_eq!(request.cargo, ["build", "-p", "app", "--", "--no-reuse"]);
        assert!(!request.helps);
        // Without Cargo in front, a package may have the name of the command.
        assert_eq!(parsed("build -p urc").cargo, ["build", "-p", "urc"]);
    }

    #[test]
    fn the_place_of_the_workspace_and_its_output_are_known() {
        let request = parsed("urc build --manifest-path=a/Cargo.toml --config b --target-dir c");
        assert_eq!(
            request.place,
            ["--manifest-path", "a/Cargo.toml", "--config", "b"]
        );
        assert_eq!(request.target, Some("c".into()));
        assert_eq!(request.cargo.len(), 6);
        assert_eq!(parsed("urc test -- --target-dir x").target, None);
        assert_eq!(parsed("urc build --target-dir=x").target, Some("x".into()));
        assert_eq!(parsed("urc build --target-dir").cargo.len(), 2);
    }

    #[test]
    fn help_is_its_own_unless_a_command_is_named() {
        for (args, helps) in [
            ("urc", true),
            ("urc --help", true),
            ("urc build --help", false),
        ] {
            assert_eq!(parsed(args).helps, helps, "{args}");
        }
    }

    #[test]
    fn a_report_becomes_a_table() {
        let line = |name: &str, action: &str, linked: bool, reason: &str| {
            format!(
                "{{\"crate\":\"{name}\",\"package\":\"side\",\"action\":\"{action}\",\"reason\":\"{reason}\",\"test\":false,\"linked\":{linked}}}\n"
            )
        };
        let report = [
            line("app", "reused", true, "leaf has new code"),
            line("mid", "reused", false, "leaf changed, not its interface"),
            line("leaf", "compiled", false, "the file \\\"a.rs\\\""),
            line("build_script_build", "compiled", true, ""),
        ];
        let expected = "\
compiled  leaf                 the file \"a.rs\"
compiled  side (build script)
linked    app                  leaf has new code
reused    mid                  leaf changed, not its interface
2 compiled, 2 reused, 2 linked
";
        assert_eq!(explained(&report.concat()), expected);
        assert_eq!(explained(""), "0 compiled, 0 reused, 0 linked\n");
    }
}
