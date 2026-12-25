//! The host link: the one place of the driver that runs another
//! program, the C compiler as linker or `-C linker`'s.

use std::borrow::Cow;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::options::{NativeLibrary, Options, Strip};

/// What is linked besides the options' own libraries and arguments.
pub struct Inputs<'i> {
    pub output: &'i Path,
    /// Whether the link produces a shared object (`cdylib` or `dylib`).
    pub shared: bool,
    /// The symbols a `cdylib` shared object shows via a version script;
    /// `None` keeps all global symbols (for a program or `dylib`).
    pub exports: Option<&'i [String]>,
    /// The unit's object.
    pub object: &'i [u8],
    /// The metadata of a macro crate or `dylib`, kept in `.urustc`.
    pub interface: Option<&'i [u8]>,
    /// The archives of the crates it needs, dependents first.
    pub archives: &'i [PathBuf],
    /// The statics the crates keep with `#[used]`.
    pub kept: &'i [&'i str],
    /// The native libraries the crates' `#[link]` attributes name.
    pub native: &'i [NativeLibrary],
}

/// Links `inputs` as `options` say. `Err` explains a failure, with what
/// the linker wrote.
pub fn run(options: &Options, inputs: &Inputs<'_>) -> Result<(), String> {
    // The linker reads the object, and what a shared object shows, from
    // files in a folder beside the output. GNU ld writes the names of objects
    // to its output, so they are the same at every link.
    let mut folder = inputs.output.as_os_str().to_owned();
    folder.push(format!(".urustc-{}", std::process::id()));
    let folder = PathBuf::from(folder);
    let [object, script, interface] =
        ["unit.o", "exports.map", "metadata.o"].map(|name| folder.join(name));
    let write = |path: &Path, bytes: &[u8]| {
        std::fs::write(path, bytes)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))
    };
    std::fs::create_dir_all(&folder)
        .map_err(|error| format!("cannot create {}: {error}", folder.display()))?;
    let linked = write(&object, inputs.object).and_then(|()| {
        let mut args = arguments(options, inputs, &object);
        if let Some(metadata) = inputs.interface {
            let (before, after) = super::object::around(metadata, true);
            write(&interface, &[&before, metadata, &after].concat())?;
            args.push(interface.clone().into());
        }
        if let Some(exports) = shared_exports(inputs) {
            write(&script, version_script(&exports).as_bytes())?;
            push_linker_pair(&mut args, "--version-script", script.as_os_str());
        }
        spawn(options, args)
    });
    // What stays of it does no harm.
    let _ = std::fs::remove_dir_all(&folder);
    linked
}

/// The symbol list a shared object's version script exports, or `None` for
/// an executable.
fn shared_exports<'a>(inputs: &'a Inputs<'a>) -> Option<Cow<'a, [String]>> {
    if let Some(exports) = inputs.exports {
        return Some(Cow::Borrowed(exports));
    }
    if !inputs.shared {
        return None;
    }
    // A Rust `dylib` exports every global symbol its own object defines while
    // keeping statically linked `rlib` dependencies local so their non-PIC
    // internal relocations link cleanly.
    let owned: Vec<String> = super::object::definitions(inputs.object)
        .into_iter()
        .filter_map(|name| std::str::from_utf8(name).ok().map(str::to_owned))
        .collect();
    Some(Cow::Owned(owned))
}

/// Passes a linker flag and its unmodified OS argument without comma-splitting
/// `-Wl,`, preserving commas in file names and parent directories.
fn push_linker_pair(args: &mut Vec<OsString>, option: &str, value: &std::ffi::OsStr) {
    args.push("-Xlinker".into());
    args.push(option.into());
    args.push("-Xlinker".into());
    args.push(value.to_os_string());
}

/// Whether the host has LLVM's linker, which `cc` is then asked to use.
fn has_lld() -> bool {
    let folders = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&folders).any(|folder| folder.join("ld.lld").is_file())
}

/// A version script that shows `exports` alone.
fn version_script(exports: &[String]) -> String {
    let mut out = String::from("{\n");
    if !exports.is_empty() {
        out.push_str("  global:\n");
    }
    for name in exports {
        out.push_str(&format!("    \"{name}\";\n"));
    }
    out.push_str("  local:\n    *;\n};\n");
    out
}

fn spawn(options: &Options, args: Vec<OsString>) -> Result<(), String> {
    let linker = (options.codegen.linker.as_deref()).unwrap_or(Path::new("cc"));
    let shown = linker.display();
    let output = Command::new(linker)
        .args(args)
        .stdin(Stdio::null())
        .output();
    let output = match output {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(format!("linker `{shown}` not found: {error}"));
        }
        Err(error) => return Err(format!("could not exec the linker `{shown}`: {error}")),
    };
    if output.status.success() {
        return Ok(());
    }
    let mut said = String::from_utf8_lossy(&output.stderr).into_owned();
    said.push_str(&String::from_utf8_lossy(&output.stdout));
    Err(format!(
        "linking with `{shown}` failed: {}\n{}",
        output.status,
        said.trim_end()
    ))
}

fn arguments(options: &Options, inputs: &Inputs<'_>, object: &Path) -> Vec<OsString> {
    let codegen = &options.codegen;
    let mut args: Vec<OsString> = Vec::new();
    if inputs.shared {
        args.push("-shared".into());
        if inputs.exports.is_none()
            && let Some(name) = inputs.output.file_name()
        {
            push_linker_pair(&mut args, "-soname", name);
        }
    }
    if codegen.linker.is_none() && has_lld() {
        args.push("-fuse-ld=lld".into());
    }
    args.push(object.into());
    // The libraries call one another both ways: `core` panics in `std`.
    args.push("-Wl,--start-group".into());
    args.extend(inputs.archives.iter().map(|path| path.clone().into()));
    args.push("-Wl,--end-group".into());
    args.push("-o".into());
    args.push(inputs.output.into());
    // An archive member can hold a function with a reference nothing
    // reachable needs.
    args.push("-Wl,--gc-sections".into());
    // A kept static takes its object from its archive and stays.
    args.extend(
        inputs
            .kept
            .iter()
            .map(|name| format!("-Wl,-u,{name}").into()),
    );
    match codegen.strip {
        Strip::None => {}
        Strip::Debuginfo => args.push("-Wl,--strip-debug".into()),
        Strip::Symbols => args.push("-Wl,--strip-all".into()),
    }
    for folder in &options.native_search {
        let mut arg = OsString::from("-L");
        arg.push(folder);
        args.push(arg);
    }
    // `-l` libraries before the crates', which the sysroot's end.
    for library in options.native.iter().chain(inputs.native) {
        args.extend(native(library).into_iter().map(Into::into));
    }
    args.extend(codegen.link_args.iter().map(Into::into));
    args
}

/// The linker's arguments for one native library.
fn native(library: &NativeLibrary) -> Vec<String> {
    let name = match library.verbatim {
        true => format!("-l:{}", library.name),
        false => format!("-l{}", library.name),
    };
    let (before, after) = match (library.is_static, library.whole_archive) {
        (true, true) => (
            "-Wl,-Bstatic,--whole-archive",
            "-Wl,--no-whole-archive,-Bdynamic",
        ),
        (true, false) => ("-Wl,-Bstatic", "-Wl,-Bdynamic"),
        (false, _) if library.as_needed => ("-Wl,--push-state,--as-needed", "-Wl,--pop-state"),
        (false, _) => return vec![name],
    };
    vec![before.into(), name, after.into()]
}

#[cfg(test)]
mod tests {
    use super::{Inputs, arguments, native};
    use crate::rust::options::{NativeLibrary, parse};

    #[test]
    fn arguments_keep_their_order() {
        let args = [
            "-Lnative=n",
            "-lstatic:+whole-archive=z",
            "-Clink-arg=a",
            "-Clink-args=b c",
            "-Cstrip=symbols",
        ];
        let args: Vec<_> = args.iter().map(std::ffi::OsString::from).collect();
        let options = parse(&args).expect("a valid command line");
        let own = NativeLibrary {
            name: "m".into(),
            is_static: false,
            verbatim: false,
            whole_archive: false,
            as_needed: false,
        };
        let inputs = Inputs {
            output: "p".as_ref(),
            shared: false,
            exports: None,
            object: &[],
            interface: None,
            archives: &["l.rlib".into()],
            kept: &["k"],
            native: std::slice::from_ref(&own),
        };
        let shown: Vec<_> = (arguments(&options, &inputs, "p.o".as_ref()).iter())
            .map(|arg| arg.to_str().expect("text").to_owned())
            .filter(|arg| arg != "-fuse-ld=lld")
            .collect();
        assert_eq!(
            shown.join(" "),
            "p.o -Wl,--start-group l.rlib -Wl,--end-group -o p -Wl,--gc-sections -Wl,-u,k -Wl,--strip-all -Ln -Wl,-Bstatic,--whole-archive -lz -Wl,--no-whole-archive,-Bdynamic -lm a b c"
        );
        assert_eq!(native(&own), ["-lm"]);
    }

    #[test]
    fn shared_output_with_commas_avoids_wl_splitting() {
        let options = parse(&[]).expect("a valid command line");
        let inputs = Inputs {
            output: "dir,a/libdep,1.so".as_ref(),
            shared: true,
            exports: None,
            object: &[],
            interface: None,
            archives: &[],
            kept: &[],
            native: &[],
        };
        let shown: Vec<_> = (arguments(&options, &inputs, "dir,a/unit.o".as_ref()).iter())
            .map(|arg| arg.to_str().expect("text").to_owned())
            .filter(|arg| arg != "-fuse-ld=lld")
            .collect();
        assert_eq!(
            shown,
            [
                "-shared",
                "-Xlinker",
                "-soname",
                "-Xlinker",
                "libdep,1.so",
                "dir,a/unit.o",
                "-Wl,--start-group",
                "-Wl,--end-group",
                "-o",
                "dir,a/libdep,1.so",
                "-Wl,--gc-sections",
            ]
        );
    }
}
