//! The guest crates of a whole-graph build and their settings:
//! `--source-guest KEY@EDITION=PATH`, in dependency order after the
//! source core, and the `--source-guest-*` options naming a guest by
//! its key, applied once every guest is known: the options may come in
//! any order.

use std::ffi::OsString;
use std::path::PathBuf;

use super::arguments::{Rejection, usage};
use urc_frontend_rust::configuration::{self, CfgOption};
use urc_frontend_rust::edition::Edition;
use urc_frontend_rust::expand::Guest;
use urc_frontend_rust::metadata::profiles::is_crate_name;
use urc_frontend_rust::names::FxMap;

/// The options here, each with a value.
pub const VALUE_FLAGS: &[&str] = &[
    "--source-guest",
    "--source-guest-cfg",
    "--source-guest-env",
    "--source-guest-crate-name",
    "--source-guest-extern",
    "--source-guest-dep-info",
    "--source-guest-stable",
];

/// One option about the guest `key`.
pub struct Setting {
    flag: &'static str,
    key: String,
    change: Change,
}

enum Change {
    /// `KEY[=OPTION]`: an option of the guest's own cfg scope.
    Cfg(Option<CfgOption>),
    /// `KEY=VARIABLE=VALUE`: a variable of the guest's own build-script
    /// environment, as Cargo sets a script's `rustc-env` values and
    /// `OUT_DIR` for its crate alone.
    Env(String, String),
    /// `KEY=NAME`: its crate name, when that is not its key.
    Name(String),
    /// `KEY`: it names the crates of its own list alone;
    /// `KEY=ALIAS=TARGET`: `ALIAS` there is the earlier guest `TARGET`.
    Extern(Option<(String, String)>),
    /// `KEY=PATH`: where its dep-info is written.
    DepInfo(PathBuf),
    /// `KEY`: it is compiled as on the stable release channel.
    Stable,
}

/// Parses the guest option `flag`: a guest crate, or a setting of one.
pub fn option(
    flag: &str,
    value: Option<&OsString>,
    guests: &mut Vec<Guest>,
    settings: &mut Vec<Setting>,
) -> Result<(), Rejection> {
    let value = value.and_then(|value| value.to_str());
    let flag = *(VALUE_FLAGS.iter())
        .find(|known| **known == flag)
        .expect("a guest option");
    if flag == "--source-guest" {
        let guest = value.and_then(parse_guest);
        let guest = guest.ok_or_else(|| usage("--source-guest requires NAME@EDITION=PATH"))?;
        if guests.iter().any(|g| g.key == guest.key) {
            return Err(usage(format!("duplicate --source-guest {}", guest.key)));
        }
        guests.push(guest);
        return Ok(());
    }
    let (form, parsed) = match flag {
        "--source-guest-cfg" => ("NAME[=OPTION]", parse_cfg(value)?),
        "--source-guest-env" => ("NAME=VARIABLE=VALUE", value.and_then(parse_env)),
        "--source-guest-crate-name" => ("KEY=NAME", value.and_then(parse_name)),
        "--source-guest-extern" => ("KEY[=ALIAS=TARGET]", value.and_then(parse_extern)),
        "--source-guest-dep-info" => ("KEY=PATH", value.and_then(parse_dep_info)),
        _ => ("KEY", value.map(|key| (key, Change::Stable))),
    };
    let Some((key, change)) = parsed.filter(|(key, _)| !key.is_empty()) else {
        return Err(usage(format!("{flag} requires {form}")));
    };
    settings.push(Setting {
        flag,
        key: key.to_owned(),
        change,
    });
    Ok(())
}

fn parse_guest(value: &str) -> Option<Guest> {
    let (key, rest) = value.split_once('@')?;
    let (edition, path) = rest.split_once('=')?;
    let edition = Edition::parse(edition)?;
    (is_crate_name(key) && !path.is_empty()).then(|| Guest {
        key: key.to_owned(),
        name: key.to_owned(),
        path: PathBuf::from(path),
        cfg: None,
        env: Vec::new(),
        externs: None,
        dep_info: None,
        stable: false,
        edition,
    })
}

fn parse_cfg(value: Option<&str>) -> Result<Option<(&str, Change)>, Rejection> {
    let Some(value) = value else {
        return Ok(None);
    };
    let (key, option) = match value.split_once('=') {
        Some((key, option)) => (
            key,
            Some(configuration::parse_option(option).map_err(usage)?),
        ),
        None => (value, None),
    };
    Ok(Some((key, Change::Cfg(option))))
}

fn parse_env(value: &str) -> Option<(&str, Change)> {
    let (key, rest) = value.split_once('=')?;
    let (name, value) = rest.split_once('=')?;
    (!name.is_empty()).then(|| (key, Change::Env(name.to_owned(), value.to_owned())))
}

fn parse_name(value: &str) -> Option<(&str, Change)> {
    let (key, name) = value.split_once('=')?;
    is_crate_name(name).then(|| (key, Change::Name(name.to_owned())))
}

fn parse_extern(value: &str) -> Option<(&str, Change)> {
    let Some((key, rest)) = value.split_once('=') else {
        return Some((value, Change::Extern(None)));
    };
    let (alias, target) = rest.split_once('=')?;
    let entry = (alias.to_owned(), target.to_owned());
    is_crate_name(alias).then_some((key, Change::Extern(Some(entry))))
}

fn parse_dep_info(value: &str) -> Option<(&str, Change)> {
    let (key, path) = value.split_once('=')?;
    (!path.is_empty()).then(|| (key, Change::DepInfo(PathBuf::from(path))))
}

/// Applies the guests' settings in command-line order: a later value of
/// one variable, name or path replaces the earlier one. As in the
/// reference, every cfg setting's guest is found first, then each
/// environment's guest and scope in order: a guest's environment needs
/// its own cfg scope, since both come from its own build script.
pub fn settle(guests: &mut [Guest], settings: Vec<Setting>) -> Result<(), Rejection> {
    let index: FxMap<String, usize> = (guests.iter().enumerate())
        .map(|(at, guest)| (guest.key.clone(), at))
        .collect();
    let find = |setting: &Setting| {
        let Setting { flag, key, .. } = setting;
        (index.get(key).copied())
            .ok_or_else(|| usage(format!("{flag} {key}: no --source-guest names this crate")))
    };
    let mut scoped = vec![false; guests.len()];
    for setting in &settings {
        if let Change::Cfg(_) = setting.change {
            scoped[find(setting)?] = true;
        }
    }
    for setting in &settings {
        if let Change::Env(..) = setting.change
            && !scoped[find(setting)?]
        {
            return Err(usage(format!(
                "--source-guest-env {}: the crate needs its own --source-guest-cfg scope",
                setting.key
            )));
        }
    }
    for setting in settings {
        let at = find(&setting)?;
        let guest = &mut guests[at];
        match setting.change {
            Change::Cfg(option) => guest.cfg.get_or_insert_with(Vec::new).extend(option),
            Change::Env(name, value) => {
                match guest.env.iter_mut().find(|(known, _)| *known == name) {
                    Some(slot) => slot.1 = value,
                    None => guest.env.push((name, value)),
                }
            }
            Change::Name(name) => guest.name = name,
            Change::Extern(entry) => {
                let externs = guest.externs.get_or_insert_with(Vec::new);
                let Some((alias, target)) = entry else {
                    continue;
                };
                let Some(&earlier) = index.get(&target).filter(|&&target| target < at) else {
                    return Err(usage(format!(
                        "--source-guest-extern {}={alias}={target}: `{target}` is not an earlier --source-guest",
                        setting.key
                    )));
                };
                let target = earlier as u32 + 1;
                match externs.iter().find(|(known, _)| *known == alias) {
                    Some((_, known)) if *known != target => {
                        return Err(usage(format!(
                            "--source-guest-extern {}: `{alias}` has two targets",
                            setting.key
                        )));
                    }
                    Some(_) => {}
                    None => externs.push((alias, target)),
                }
            }
            Change::DepInfo(path) => guest.dep_info = Some(path),
            Change::Stable => guest.stable = true,
        }
    }
    Ok(())
}
