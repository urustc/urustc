//! The options that select macro crates: `--proc-macro-*`, and a whole
//! graph's crate's own by the `--source-guest-` forms.

use std::path::PathBuf;

use urc_frontend_rust::expand::procedural::{Options, Selected};
use urc_frontend_rust::metadata::profiles::is_crate_name;

/// The options that take a value.
pub const VALUE_FLAGS: &[&str] = &[
    "--proc-macro-crate",
    "--proc-macro-identity",
    "--proc-macro-interface-output",
    "--proc-macro-harness-output",
    "--proc-macro-extern",
    "--proc-macro-host",
    "--proc-macro-timeout",
    "--source-guest-proc-macro-extern",
    "--source-guest-proc-macro-host",
];

/// Records option `flag` with `value`, or the usage error.
pub fn option(options: &mut Options, flag: &str, value: Option<&str>) -> Result<(), String> {
    let Some(value) = value.filter(|value| !value.is_empty()) else {
        return Err(format!("{flag} requires a value"));
    };
    let named = |known: &mut Vec<(Selected, PathBuf)>| -> Result<(), String> {
        let own = flag.starts_with("--source-guest-");
        let (guest, value) = match value.split_once('=') {
            Some((guest, rest)) if own => (Some(guest), rest),
            _ => (None, value),
        };
        let named = guest.is_some() == own && guest.is_none_or(is_crate_name);
        let (selected, path) = match value.split_once('=') {
            Some((name, path)) if named && is_crate_name(name) && !path.is_empty() => {
                let (guest, name) = (guest.map(str::to_owned), name.to_owned());
                (Selected { guest, name }, PathBuf::from(path))
            }
            _ if own => return Err(format!("{flag} requires GUEST=NAME=PATH")),
            _ => return Err(format!("{flag} requires NAME=PATH")),
        };
        if known.iter().any(|(other, _)| *other == selected) {
            return Err(format!("duplicate {flag} {selected}"));
        }
        known.push((selected, path));
        Ok(())
    };
    let once = |slot: &mut Option<String>| -> Result<(), String> {
        match slot.replace(value.to_owned()) {
            Some(_) => Err(format!("{flag} given more than once")),
            None => Ok(()),
        }
    };
    match flag {
        "--proc-macro-crate" if is_crate_name(value) => once(&mut options.crate_name)?,
        "--proc-macro-crate" => return Err(format!("{flag} requires a crate NAME")),
        "--proc-macro-identity" => once(&mut options.identity)?,
        "--proc-macro-interface-output" => {
            if options.interface_output.replace(value.into()).is_some() {
                return Err(format!("{flag} given more than once"));
            }
        }
        "--proc-macro-harness-output" => {
            if options.harness_output.replace(value.into()).is_some() {
                return Err(format!("{flag} given more than once"));
            }
        }
        "--proc-macro-extern" | "--source-guest-proc-macro-extern" => {
            named(&mut options.externs)?;
        }
        "--proc-macro-host" | "--source-guest-proc-macro-host" => named(&mut options.hosts)?,
        _ => {
            let seconds = value.parse::<u32>().ok().filter(|&s| s > 0);
            let Some(seconds) = seconds else {
                return Err(format!("{flag} requires a positive number of seconds"));
            };
            if options.timeout.replace(seconds).is_some() {
                return Err(format!("{flag} given more than once"));
            }
        }
    }
    Ok(())
}

/// Whether the options are consistent: an interface session names its
/// crate, identity and both outputs; every host has an interface, and
/// every library with its own macro crates `is_guest`.
pub fn check(options: &Options, is_guest: impl Fn(&str) -> bool) -> Result<(), String> {
    let outputs = [
        options.identity.is_some(),
        options.interface_output.is_some(),
        options.harness_output.is_some(),
    ];
    if outputs.iter().any(|&o| o) && (options.crate_name.is_none() || outputs.contains(&false)) {
        return Err(
            "an interface session takes --proc-macro-crate, --proc-macro-identity, \
             --proc-macro-interface-output and --proc-macro-harness-output"
                .to_owned(),
        );
    }
    for (host, _) in &options.hosts {
        if !options.externs.iter().any(|(other, _)| other == host) {
            let own = host.guest.as_ref().map_or("--", |_| "--source-guest-");
            return Err(format!(
                "{own}proc-macro-host {host} has no {own}proc-macro-extern interface"
            ));
        }
    }
    for (selected, _) in &options.externs {
        if let Some(guest) = selected.guest.as_deref().filter(|&guest| !is_guest(guest)) {
            return Err(format!(
                "--source-guest-proc-macro-extern {guest}: no --source-guest names this crate"
            ));
        }
    }
    Ok(())
}
