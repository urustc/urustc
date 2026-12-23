//! `urustc --urustc-build-sysroot`: the hosted libraries compiled once,
//! crate by crate, from the sysroot's sources and recorded configuration
//! (`lib/rustlib/urustc/hosted-*.args`), and installed as the metadata
//! and optimized archives every later unit uses.
//!
//! Each crate is compiled by a process of its own. A crate's dependents
//! need its metadata alone, so the next one starts when that is written,
//! while the crate's object is still compiled.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::rc::Rc;

use urc_frontend_rust::compile::{Request, Until, View, Wants};
use urc_frontend_rust::diag;
use urc_frontend_rust::edition::Edition;
use urc_frontend_rust::expand::procedural::root::SERVER;
use urc_frontend_rust::lints::Level;
use urc_frontend_rust::lints::commandline::CommandLine;
use urc_frontend_rust::metadata::profiles::SourceRole;
use urc_frontend_rust::metadata::{Extern, Graph, HOSTED_CORE_PROFILE};
use urc_frontend_rust::session::Session;

use super::files::{Files, Root, Sources};
use super::libraries::{HOSTED, Set};
use super::object::Code;
use super::options::Emit;
use super::sysroot::Sysroot;
use super::{archive, outputs, report, unit};

/// The crate of the default allocator, compiled after the libraries.
pub const ALLOCATOR: &str = "urustc_allocator";

/// The bridge's server, in the sysroot: a library of the unwinding set,
/// after those it uses.
const SERVER_SOURCE: &str = "lib/rustlib/urustc/proc-macro-server/src/lib.rs";

/// The recorded configurations and what each installs.
const SETS: [(&str, &str); 2] = [("abort", "hosted-abort"), ("unwind", "hosted-unwind-test")];

/// The optimization level of an installed object.
const LEVEL: u32 = 3;

/// One crate of a configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Library {
    name: String,
    edition: String,
    path: PathBuf,
    cfg: Vec<String>,
    env: Vec<(String, String)>,
}

/// A configuration's crates in dependency order, `core` first.
#[derive(Debug, Default, PartialEq, Eq)]
struct Plan {
    libraries: Vec<Library>,
    /// `core`'s disambiguator.
    core: String,
}

impl Plan {
    /// Reads a configuration: the options of a whole graph's build.
    fn read(args: &[String]) -> Result<Plan, String> {
        let missing = |what: &str| format!("the hosted configuration has no {what}");
        let mut core = Library {
            name: "core".into(),
            ..Library::default()
        };
        let mut plan = Plan::default();
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            let mut value = || args.next().ok_or_else(|| missing(arg));
            match arg.as_str() {
                "--source-core" => {
                    let identity = value()?;
                    let named = identity.strip_prefix("core@");
                    plan.core = named.ok_or_else(|| missing("source core"))?.to_owned();
                }
                "--source-guest" => {
                    let guest = value()?;
                    let parts = guest.split_once('=').and_then(|(key, path)| {
                        let (name, edition) = key.split_once('@')?;
                        Some((name, edition, path))
                    });
                    let (name, edition, path) = parts.ok_or_else(|| missing("crate path"))?;
                    plan.libraries.push(Library {
                        name: name.to_owned(),
                        edition: edition.to_owned(),
                        path: path.into(),
                        ..Library::default()
                    });
                }
                "--source-guest-cfg" => {
                    if let Some((name, option)) = value()?.split_once('=') {
                        plan.of(name)?.cfg.push(option.to_owned());
                    }
                }
                "--source-guest-env" => {
                    let set = value()?.split_once('=');
                    let set = set.and_then(|(name, set)| Some((name, set.split_once('=')?)));
                    let (name, (key, text)) = set.ok_or_else(|| missing("variable"))?;
                    let env = (key.to_owned(), text.to_owned());
                    plan.of(name)?.env.push(env);
                }
                "--crate-name" | "--crate-disambiguator" => _ = value()?,
                arg if let Some(edition) = arg.strip_prefix("--edition=") => {
                    core.edition = edition.to_owned();
                }
                arg if arg.starts_with('-') => {}
                path => core.path = path.into(),
            }
        }
        if core.path.as_os_str().is_empty() || plan.core.is_empty() {
            return Err(missing("source core"));
        }
        plan.libraries.insert(0, core);
        Ok(plan)
    }

    fn of(&mut self, name: &str) -> Result<&mut Library, String> {
        let library = self.libraries.iter_mut().find(|known| known.name == name);
        library.ok_or_else(|| format!("the hosted configuration has no crate `{name}`"))
    }
}

/// The libraries of configuration `name` of `sysroot`, with the bridge's
/// server where its unwinding `proc_macro` is.
fn plan(sysroot: &Sysroot, name: &str) -> Result<Plan, String> {
    let mut plan = Plan::read(&sysroot.configuration(name)?)?;
    let source = sysroot.path().join(SERVER_SOURCE);
    if plan.of("proc_macro").is_ok() && source.is_file() {
        plan.libraries.push(Library {
            name: SERVER.into(),
            edition: "2024".into(),
            path: source,
            ..Library::default()
        });
    }
    Ok(plan)
}

/// The installed set `name` of `sysroot`.
pub fn set(sysroot: &Sysroot, unwind: bool) -> Set {
    let folder = if unwind { "unwind" } else { "abort" };
    Set {
        folder: sysroot.libraries().join(folder),
        unwind,
    }
}

/// Compiles and installs every library: whether it succeeded, or why the
/// configuration is refused.
pub fn all(sysroot: &Sysroot) -> Result<bool, String> {
    let mut builds = Vec::new();
    for (name, configuration) in SETS {
        let plan = plan(sysroot, configuration)?;
        let set = set(sysroot, name == "unwind");
        std::fs::create_dir_all(&set.folder)
            .map_err(|error| format!("cannot create {}: {error}", set.folder.display()))?;
        builds.push((name, plan, set));
    }
    // The sets share nothing: one thread waits for each.
    let done = std::thread::scope(|scope| {
        let threads: Vec<_> = (builds.iter())
            .map(|(name, plan, set)| scope.spawn(|| build(sysroot, name, plan, set)))
            .collect();
        (threads.into_iter())
            .map(|thread| thread.join().unwrap_or(false))
            .collect::<Vec<bool>>()
    });
    Ok(done.iter().all(|&done| done))
}

/// Compiles `plan`'s libraries into `set`, then the default allocator.
fn build(sysroot: &Sysroot, name: &str, plan: &Plan, set: &Set) -> bool {
    let mut running: Vec<Child> = Vec::new();
    let mut sound = true;
    let names = plan.libraries.iter().map(|library| library.name.as_str());
    for library in names.chain([ALLOCATOR]) {
        let env = plan.libraries.iter().find(|known| known.name == library);
        let env = env.map_or(&[][..], |known| &known.env);
        match start(sysroot, (name, library), env) {
            Ok((child, published)) => {
                running.push(child);
                sound = published;
            }
            Err(message) => {
                eprintln!("error: {message}");
                sound = false;
            }
        }
        if !sound {
            break;
        }
    }
    for mut child in running {
        sound &= child.wait().is_ok_and(|status| status.success());
    }
    if !sound {
        eprintln!(
            "error: cannot build the {name} libraries in {}",
            set.folder.display()
        );
    }
    sound
}

/// Starts the process that compiles one library, and waits until its
/// metadata is written: whether it was.
fn start(
    sysroot: &Sysroot,
    (set, library): (&str, &str),
    env: &[(String, String)],
) -> Result<(Child, bool), String> {
    let compiler = std::env::current_exe()
        .map_err(|error| format!("cannot find the compiler's executable: {error}"))?;
    let mut child = Command::new(compiler)
        .arg("--sysroot")
        .arg(sysroot.path())
        .arg(format!("--urustc-build-library={set}:{library}"))
        .envs(env.iter().map(|(name, value)| (name, value)))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot run the compiler for `{library}`: {error}"))?;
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
pub fn one(sysroot: &Sysroot, named: &str) -> Result<bool, String> {
    let found = named.split_once(':').and_then(|(set, library)| {
        let known = SETS.iter().find(|known| known.0 == set)?;
        Some((known, library))
    });
    let Some((&(name, configuration), library)) = found else {
        return Err(format!("unknown hosted library `{named}`"));
    };
    let plan = plan(sysroot, configuration)?;
    let set = set(sysroot, name == "unwind");
    let known = plan
        .libraries
        .iter()
        .position(|known| known.name == library);
    let at = known.unwrap_or(plan.libraries.len());
    let externs = plan.libraries[..at].iter().map(|earlier| Extern {
        alias: earlier.name.clone(),
        path: set.folder.join(format!("lib{}.rmeta", earlier.name)),
        prelude: true,
    });
    // `core` is its own provider.
    let graph = match at {
        0 => Graph::default(),
        _ => Graph::load(&externs.collect::<Vec<_>>(), &[])?,
    };
    let root = Root {
        path: match known {
            Some(at) => plan.libraries[at].path.clone(),
            None => PathBuf::from(format!("{ALLOCATOR}.rs")),
        },
        text: known
            .is_none()
            .then(|| urc_runtime::rust_allocator::SOURCE.as_bytes().to_vec()),
    };
    let request = request(&plan, (library, known), &set)?;
    let sources = Sources::new(root);
    report::compile(&sources);
    let metadata = set.folder.join(format!("lib{library}.rmeta"));
    let publish = |bytes: &[u8]| {
        outputs::write(&metadata, bytes, Emit::Metadata)?;
        println!("{PUBLISHED}");
        Ok(())
    };
    let mut files = Files::unit(sources.clone(), Box::new(publish));
    let code = Code {
        level: LEVEL,
        sections: true,
        shared: false,
    };
    let built = unit::build(
        (&request, graph),
        &sources,
        &mut files,
        (code, &mut Vec::new()),
    );
    let Some((_, code)) = built else {
        return Ok(false);
    };
    let bytes = archive::library(&files.metadata.unwrap_or_default(), &code);
    let path: &Path = &set.archive(library);
    match outputs::write(path, &bytes, Emit::Link) {
        Ok(()) => Ok(true),
        Err(message) => {
            diag::error(message);
            Ok(false)
        }
    }
}

/// How one library is compiled: `core` as the source core, the others as
/// its clients.
fn request(
    plan: &Plan,
    (library, known): (&str, Option<usize>),
    set: &Set,
) -> Result<Request, String> {
    let known = known.map(|at| (at, &plan.libraries[at]));
    let edition = known.map_or("2024", |(_, library)| &library.edition);
    let edition = Edition::parse(edition)
        .ok_or_else(|| format!("the hosted configuration has an unknown edition `{edition}`"))?;
    let (disambiguator, source) = match known {
        Some((0, _)) => (
            plan.core.clone(),
            SourceRole::Core {
                profile: Some(HOSTED_CORE_PROFILE.to_owned()),
            },
        ),
        _ => (
            HOSTED.to_owned(),
            SourceRole::Client {
                name: "core".to_owned(),
                disambiguator: plan.core.clone(),
                library: true,
            },
        ),
    };
    let cfg = known.map_or(&[][..], |(_, library)| &library.cfg);
    let session = Session {
        lints: CommandLine {
            cap: Level::Allow,
            ..CommandLine::default()
        },
        ..Session::default()
    };
    Ok(Request {
        view: View::LowIr,
        cfg: (cfg.iter())
            .map(|option| urc_frontend_rust::cfg::parse_option(option))
            .collect::<Result<_, _>>()?,
        edition,
        crate_name: Some(library.to_owned()),
        library: Some(disambiguator),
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

#[cfg(test)]
mod tests {
    use super::Plan;

    #[test]
    fn a_configuration_is_a_chain() {
        let args = [
            "--emit-lowir",
            "--edition=2024",
            "--source-core",
            "core@c_1",
            "--source-guest",
            "std@2021=s.rs",
            "--source-guest-cfg",
            "std",
            "--source-guest-cfg",
            "std=feature=\"x\"",
            "--source-guest-env",
            "std=A=b=c",
            "core.rs",
        ];
        let plan = Plan::read(&args.map(str::to_owned)).expect("a configuration");
        let [core, std] = &plan.libraries[..] else {
            panic!("two crates");
        };
        assert_eq!(
            (core.name.as_str(), core.path.to_str()),
            ("core", Some("core.rs"))
        );
        assert_eq!((std.edition.as_str(), plan.core.as_str()), ("2021", "c_1"));
        assert_eq!(std.cfg, ["feature=\"x\""]);
        assert_eq!(std.env, [("A".to_owned(), "b=c".to_owned())]);
    }
}
