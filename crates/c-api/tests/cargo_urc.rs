//! `cargo urc` against a stand-in for Cargo, which writes down how it was
//! run and what the compilers would report.
#![cfg(all(unix, feature = "rust", not(miri)))]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const CARGO: &str = r#"#!/bin/sh
if [ "$1" = metadata ]; then
    echo "$*" >> "$LOG.place"
    [ -n "$NOWHERE" ] && exit 101
    echo '{"packages":[],"target_directory":"/work/a \"b\"/target","version":1}'
    exit 0
fi
{
    printf 'args'
    printf ' [%s]' "$@"
    echo
    echo "target $CARGO_TARGET_DIR"
    echo "incremental $CARGO_INCREMENTAL"
    echo "rustc $RUSTC"
    echo "check $URUSTC_REUSE_CHECK"
} > "$LOG"
if [ -n "$URUSTC_REUSE_REPORT" ]; then
    echo '{"crate":"leaf","action":"compiled","reason":"the file a.rs","linked":false}' >> "$URUSTC_REUSE_REPORT"
fi
exit ${STATUS:-0}
"#;

/// A folder with the stand-in, removed at the end.
struct Place(PathBuf);

impl Place {
    fn new(test: &str) -> Place {
        let folder = format!("cargo-urc-{test}-{}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        let cargo = folder.join("cargo");
        fs::write(&cargo, CARGO).expect("a script");
        fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).expect("a program");
        Place(folder)
    }

    /// Runs the command as Cargo does, and gives what the stand-in saw.
    fn run(&self, args: &[&str], env: &[(&str, &str)]) -> (Output, String) {
        let log = self.0.join("log");
        let _ = fs::remove_file(&log);
        let mut command = Command::new(env!("CARGO_BIN_EXE_cargo-urc"));
        for name in ["CARGO_TARGET_DIR", "CARGO_INCREMENTAL", "RUSTC"] {
            command.env_remove(name);
        }
        for name in ["URUSTC_REUSE_REPORT", "URUSTC_REUSE_CHECK"] {
            command.env_remove(name);
        }
        command.env("CARGO", self.0.join("cargo")).env("LOG", &log);
        command.arg("urc").args(args).envs(env.iter().copied());
        let output = command.output().expect("the command");
        (output, fs::read_to_string(&log).unwrap_or_default())
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn beside() -> String {
    let this = Path::new(env!("CARGO_BIN_EXE_cargo-urc"));
    this.with_file_name("urustc").display().to_string()
}

#[test]
fn cargo_gets_the_compiler_the_folder_and_the_arguments() {
    let place = Place::new("settings");
    let (output, seen) = place.run(&["build", "-p", "a b", "--", "--check-reuse"], &[]);
    assert!(output.status.success(), "{output:?}");
    let expected = format!(
        "args [build] [-p] [a b] [--] [--check-reuse]\ntarget /work/a \"b\"/target/urc\nincremental 1\nrustc {}\ncheck \n",
        beside()
    );
    assert_eq!(seen, expected);
    let (_, seen) = place.run(&["test", "--check-reuse"], &[]);
    assert!(
        seen.contains("args [test]\n") && seen.contains("check 1\n"),
        "{seen}"
    );
}

#[test]
fn what_the_user_sets_wins() {
    let place = Place::new("user");
    let env = [("RUSTC", "/my/urustc"), ("CARGO_INCREMENTAL", "0")];
    let args = [
        "build",
        "--target-dir",
        "/else",
        "--manifest-path=/w/Cargo.toml",
    ];
    let (_, seen) = place.run(&args, &env);
    assert!(
        seen.contains("[--target-dir] [/else] [--manifest-path=/w/Cargo.toml]"),
        "{seen}"
    );
    assert!(
        seen.contains("target /else\nincremental 0\nrustc /my/urustc\n"),
        "{seen}"
    );
    let (_, seen) = place.run(&["build", "--no-reuse"], &[]);
    assert!(seen.contains("incremental 0\n"), "{seen}");
    // The workspace is the one that Cargo is told to build.
    place.run(&["build", "--manifest-path", "/w/Cargo.toml"], &[]);
    let asked = fs::read_to_string(place.0.join("log.place")).expect("a question");
    let last = asked.lines().last().unwrap_or_default();
    assert!(last.ends_with("--manifest-path /w/Cargo.toml"), "{asked}");
}

#[test]
fn outside_of_a_workspace_cargo_keeps_its_folder() {
    let place = Place::new("nowhere");
    let (output, seen) = place.run(&["new", "x"], &[("NOWHERE", "1")]);
    assert!(output.status.success());
    assert!(seen.contains("args [new] [x]\ntarget \n"), "{seen}");
}

#[test]
fn the_status_is_cargos_and_the_report_follows() {
    let place = Place::new("report");
    let (output, _) = place.run(&["build", "--explain-reuse"], &[("STATUS", "101")]);
    assert_eq!(output.status.code(), Some(101));
    let text = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        text,
        "compiled  leaf  the file a.rs\n1 compiled, 0 reused, 0 linked\n"
    );
    // The user's own file stays, and what it held is not of this build.
    let report = place.0.join("mine");
    fs::write(&report, "{\"crate\":\"old\",\"action\":\"compiled\"}\n").expect("a file");
    let path = report.to_str().expect("a Unicode path");
    let (output, _) = place.run(
        &["build", "--explain-reuse"],
        &[("URUSTC_REUSE_REPORT", path)],
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), text);
    assert_eq!(
        fs::read_to_string(&report)
            .expect("the file")
            .lines()
            .count(),
        2
    );
}

#[test]
fn it_explains_itself() {
    let place = Place::new("help");
    let (output, seen) = place.run(&["--help"], &[]);
    assert!(output.status.success() && seen.is_empty());
    assert!(String::from_utf8_lossy(&output.stdout).contains("--explain-reuse"));
}
