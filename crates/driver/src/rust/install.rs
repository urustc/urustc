//! `urustc --urustc-build-sysroot`: the hosted libraries ([`hosted`])
//! compiled once, crate by crate, from the sysroot's Rust sources
//! (`lib/rustlib/src/rust`), and installed as the metadata and optimized
//! archives every later unit uses.
//!
//! Each crate is compiled by a process of its own. A crate's dependents
//! need its metadata alone, so the next one starts when that is written,
//! while the crate's object is still compiled. A compiler that cannot start
//! processes compiles one crate after the other.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::rc::Rc;

use urc_codegen_native::native_program::Placement;
use urc_frontend_rust::compile::{Request, Until, View, Wants};
use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::diagnostics;
use urc_frontend_rust::lints::Level;
use urc_frontend_rust::lints::commandline::CommandLine;
use urc_frontend_rust::metadata::profiles::SourceRole;
use urc_frontend_rust::metadata::{Entry, Extern, Graph, HOSTED_CORE_PROFILE};
use urc_frontend_rust::session::Session;

use super::files::{Files, Sources};
use super::hosted::{self, CORE, Library};
use super::libraries::{HOSTED, Set};
use super::object::Code;
use super::options::Emit;
use super::sysroot::Sysroot;
use super::{archive, outputs, platform, report, unit};

/// The optimization level of an installed object.
const LEVEL: u32 = 3;

/// Compiles and installs every library, or those up to `last`: whether it
/// succeeded, or why the sysroot is refused.
pub fn all(sysroot: &Sysroot, platform: Platform, last: Option<&str>) -> Result<bool, String> {
    let known = |name| hosted::set(platform, false).any(|library| library.name == name);
    if let Some(last) = last.filter(|last| !known(*last)) {
        return Err(format!("unknown hosted library `{last}`"));
    }
    let sets: Vec<Set> = (hosted::strategies(platform).iter())
        .map(|&unwind| sysroot.set(platform, unwind))
        .collect();
    for set in &sets {
        std::fs::create_dir_all(&set.folder)
            .map_err(|error| format!("cannot create {}: {error}", set.folder.display()))?;
    }
    if !platform::STARTS_PROGRAMS {
        for set in &sets {
            for library in hosted::set(set.platform, set.unwind) {
                if !compile(sysroot, set, library, || {})? {
                    return Ok(false);
                }
                if last == Some(library.name) {
                    break;
                }
            }
        }
        return Ok(true);
    }
    // The sets share nothing: one thread waits for each.
    let done = std::thread::scope(|scope| {
        let threads: Vec<_> = (sets.iter())
            .map(|set| scope.spawn(|| build(sysroot, set, last)))
            .collect();
        // The scope waits for those after one that failed.
        (threads.into_iter()).all(|thread| thread.join().unwrap_or(false))
    });
    Ok(done)
}

/// Compiles the libraries of `set`, or those up to `last`.
fn build(sysroot: &Sysroot, set: &Set, last: Option<&str>) -> bool {
    let mut running: Vec<Child> = Vec::new();
    let mut sound = true;
    for library in hosted::set(set.platform, set.unwind) {
        match start(sysroot, set, library) {
            Ok((child, published)) => {
                running.push(child);
                sound = published;
            }
            Err(message) => {
                eprintln!("error: {message}");
                sound = false;
            }
        }
        if !sound || last == Some(library.name) {
            break;
        }
    }
    for mut child in running {
        sound &= child.wait().is_ok_and(|status| status.success());
    }
    if !sound {
        eprintln!(
            "error: cannot build the libraries in {}",
            set.folder.display()
        );
    }
    sound
}

/// Starts the process that compiles one library, and waits until its
/// metadata is written: whether it was.
fn start(sysroot: &Sysroot, set: &Set, library: &Library) -> Result<(Child, bool), String> {
    let compiler = std::env::current_exe()
        .map_err(|error| format!("cannot find the compiler's executable: {error}"))?;
    let name = library.name;
    let mut child = Command::new(compiler)
        .arg("--sysroot")
        .arg(sysroot.path())
        .args(["--target", set.platform.name()])
        .arg(format!("--urustc-build-library={}:{name}", set.name()))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot run the compiler for `{name}`: {error}"))?;
    let mut line = String::new();
    let published = child.stdout.take().is_some_and(|out| {
        let read = BufReader::new(out).read_line(&mut line);
        read.is_ok() && line.trim_end() == PUBLISHED
    });
    Ok((child, published))
}

/// What a library's process says once its metadata is written.
const PUBLISHED: &str = "published";

/// Compiles the one library `named` (`SET:NAME`), as [`all`] asks its
/// processes to.
pub fn one(sysroot: &Sysroot, platform: Platform, named: &str) -> Result<bool, String> {
    let found = named.split_once(':').and_then(|(set, name)| {
        let set = (hosted::strategies(platform).iter())
            .map(|&unwind| sysroot.set(platform, unwind))
            .find(|known| known.name() == set)?;
        let library = hosted::set(platform, set.unwind).find(|library| library.name == name)?;
        Some((set, library))
    });
    let (set, library) = found.ok_or_else(|| format!("unknown hosted library `{named}`"))?;
    compile(sysroot, &set, library, || println!("{PUBLISHED}"))
}

/// Compiles `library` of `set`, and calls `published` once its metadata is
/// written: whether it has no error, or why it cannot be compiled.
fn compile(
    sysroot: &Sysroot,
    set: &Set,
    library: &'static Library,
    published: impl Fn(),
) -> Result<bool, String> {
    let earlier =
        hosted::set(set.platform, set.unwind).take_while(|earlier| earlier.name != library.name);
    let externs = earlier.map(|earlier| Extern {
        alias: earlier.name.to_owned(),
        path: set.metadata(earlier.name),
        prelude: Entry::Always,
    });
    // `core` is its own provider.
    let graph = match library.name {
        "core" => Graph::default(),
        _ => Graph::load(set.platform, &externs.collect::<Vec<_>>(), &[])?,
    };
    let request = request(library, set)?;
    let sources = Sources::library(library, sysroot.sources(), set.platform)?;
    report::compile(&sources);
    let metadata = set.metadata(library.name);
    let publish = |bytes: &[u8]| {
        outputs::write(&metadata, bytes, Emit::Metadata)?;
        published();
        Ok(())
    };
    let mut files = Files::unit(sources.clone(), Box::new(publish));
    let code = Code {
        level: LEVEL,
        sections: true,
        placement: Placement {
            loaded: true,
            ..Placement::default()
        },
        threads: super::inspect::threads(),
    };
    let mut members = Vec::new();
    let built = unit::build(
        (&request, graph),
        &sources,
        &mut files,
        (code, &mut Vec::new()),
        Some(&mut members),
    );
    let Some((_, code)) = built else {
        return Ok(false);
    };
    let metadata = files.metadata.unwrap_or_default();
    let bytes = archive::with_members(set.platform, &metadata, &code, &members);
    match outputs::write(&set.archive(library.name), &bytes, Emit::Link) {
        Ok(()) => Ok(true),
        Err(message) => {
            diagnostics::error(message);
            Ok(false)
        }
    }
}

/// How `library` is compiled: `core` as the source core, the others as its
/// clients.
fn request(library: &Library, set: &Set) -> Result<Request, String> {
    let (disambiguator, source) = match library.name {
        "core" => (
            CORE,
            SourceRole::Core {
                profile: Some(HOSTED_CORE_PROFILE.to_owned()),
            },
        ),
        _ => (
            HOSTED,
            SourceRole::Client {
                name: "core".to_owned(),
                disambiguator: CORE.to_owned(),
                library: true,
            },
        ),
    };
    let options = library.options(set.unwind);
    let session = Session {
        lints: CommandLine {
            cap: Level::Allow,
            ..CommandLine::default()
        },
        installed: true,
        ..Session::default()
    };
    Ok(Request {
        view: View::LowIr,
        platform: set.platform,
        cfg: (options.iter())
            .map(|option| urc_frontend_rust::configuration::parse_option(option))
            .collect::<Result<_, _>>()?,
        edition: library.edition,
        crate_name: Some(library.name.to_owned()),
        library: Some(disambiguator.to_owned()),
        object: None,
        source,
        guests: Vec::new(),
        procedural: Default::default(),
        cap_lints: true,
        unwind: set.unwind,
        wrapping: true,
        level: LEVEL,
        until: Until::Lowered,
        wants: Wants {
            program: true,
            metadata: true,
            ..Wants::default()
        },
        session: Some(Rc::new(session)),
    })
}
