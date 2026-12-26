//! The name and types of the crate a command line compiles, from its
//! options and from what the crate's root says.

use super::files::{ANONYMOUS, Root};
use super::options::{CrateType, Options};
use super::report;
use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::root::Attributes;

/// The crate's name: `--crate-name`, its attribute, or its file's.
pub fn crate_name(options: &Options, declared: &Attributes, root: &Root) -> Result<String, String> {
    if let (Some(given), Some(declared)) = (&options.crate_name, &declared.name)
        && given != declared
    {
        return Err(format!(
            "`--crate-name` and `#[crate_name]` are required to match, but `{given}` != `{declared}`"
        ));
    }
    let stem = || {
        let path = Some(&root.path).filter(|path| path.as_os_str() != ANONYMOUS)?;
        Some(path.file_stem()?.to_str()?.replace('-', "_"))
    };
    let name = (options.crate_name.clone())
        .or_else(|| declared.name.clone())
        .or_else(stem)
        .unwrap_or_else(|| "rust_out".to_owned());
    if name.is_empty() {
        return Err("crate name must not be empty".into());
    }
    let wrong = name.chars().find(|c| !c.is_alphanumeric() && *c != '_');
    match wrong {
        Some(c) => Err(format!("invalid character {c:?} in crate name: `{name}`")),
        None => Ok(name),
    }
}

/// The crate types to build: a test harness is a program.
pub fn crate_types(options: &Options, declared: &Attributes) -> Vec<CrateType> {
    let mut own: Vec<CrateType> = Vec::new();
    for kind in declared
        .types
        .iter()
        .filter_map(|name| CrateType::parse(name))
    {
        if !own.contains(&kind) {
            own.push(kind);
        }
    }
    let types = match options.crate_types.as_slice() {
        _ if options.test => &[],
        [] => own.as_slice(),
        given => given,
    };
    match types {
        [] => vec![CrateType::Bin],
        types => types.to_vec(),
    }
}

/// Leaves out the types that `platform` cannot have, with rustc's warning:
/// a WASI host loads one module, and no library for the compiler or another.
pub fn drop_unsupported(platform: Platform, types: &mut Vec<CrateType>) {
    types.retain(|kind| {
        let supported = platform != Platform::Wasm32Wasi
            || !matches!(kind, CrateType::Dylib | CrateType::ProcMacro);
        if !supported {
            report::warn(&format!(
                "dropping unsupported crate type `{}` for target `{}`",
                kind.name(),
                platform.name()
            ));
        }
        supported
    });
}
