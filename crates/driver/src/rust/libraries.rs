//! The crates a unit is compiled against and linked with: the sysroot's,
//! those `--extern` names and those they depend on, which `-L` says
//! where to find.

use std::path::{Path, PathBuf};

use super::options::Extern;
use urc_frontend_rust::expand::procedural::root::SERVER;
use urc_frontend_rust::metadata::{self, Artifact, Entry, Graph, Identity};
use urc_frontend_rust::names::FxSet;

/// The disambiguator of the sysroot's crates but `core`.
pub const HOSTED: &str = "hosted";

/// The extension of a macro crate's host, rustc's for its library.
const HOST: &str = "so";

/// The compiled hosted libraries for one panic strategy.
#[derive(Clone, Debug)]
pub struct Set {
    pub folder: PathBuf,
    pub unwind: bool,
}

impl Set {
    pub fn name(&self) -> &'static str {
        if self.unwind { "unwind" } else { "abort" }
    }

    pub fn metadata(&self, name: &str) -> PathBuf {
        self.folder.join(format!("lib{name}.rmeta"))
    }

    pub fn archive(&self, name: &str) -> PathBuf {
        self.folder.join(format!("lib{name}.rlib"))
    }

    /// The libraries every crate can name: rustc's others than `core` and
    /// `std` need `extern crate`.
    fn externs(&self) -> Vec<metadata::Extern> {
        const NAMED: [(&str, Entry); 6] = [
            ("std", Entry::Unless),
            ("core", Entry::Unless),
            ("alloc", Entry::Never),
            ("compiler_builtins", Entry::Never),
            ("proc_macro", Entry::Never),
            ("test", Entry::Never),
        ];
        let named = NAMED.iter().map(|&(name, prelude)| metadata::Extern {
            alias: name.to_owned(),
            path: self.metadata(name),
            prelude,
        });
        // Only the unwinding set has the last two.
        named.filter(|used| used.path.is_file()).collect()
    }
}

/// The files of the folders `-L` adds, listed when first asked for.
struct Search<'s> {
    folders: &'s [PathBuf],
    listed: Option<Vec<PathBuf>>,
}

impl Search<'_> {
    /// The files that may hold crate `name` with `extension`.
    fn named<'n>(&'n mut self, name: &str, extension: &str) -> Vec<&'n Path> {
        let files = self.listed.get_or_insert_with(|| {
            let entries = (self.folders.iter()).filter_map(|folder| std::fs::read_dir(folder).ok());
            let mut files: Vec<PathBuf> = (entries.flatten().flatten())
                .map(|entry| entry.path())
                .collect();
            files.sort_unstable();
            files.dedup();
            files
        });
        let prefix = format!("lib{name}");
        let named = files.iter().filter(|path| {
            let stem = path.file_stem().and_then(|stem| stem.to_str());
            stem.is_some_and(|stem| stem.starts_with(&prefix))
                && path.extension().is_some_and(|given| given == extension)
        });
        named.map(PathBuf::as_path).collect()
    }

    /// The file with `extension` of crate `id`: of the build it names,
    /// else of any.
    fn find(&mut self, id: &Identity, extension: &str) -> Option<PathBuf> {
        let found = self.named(&id.name, extension).into_iter();
        let found = found.filter_map(|path| Some((path, Artifact::identify(path).ok()?)));
        let mut other = None;
        for (path, known) in found {
            if known == *id {
                return Some(path.to_owned());
            }
            if known.name == id.name && known.disambiguator == id.disambiguator {
                other = Some(path.to_owned());
            }
        }
        other
    }
}

/// The metadata a unit is checked against: `set`'s, and what `externs`
/// name in place of them or beside them.
/// `hosts` adds the bridge's server, which a macro crate's host is
/// linked with.
pub fn graph(
    set: &Set,
    externs: &[Extern],
    folders: &[PathBuf],
    hosts: bool,
) -> Result<Graph, String> {
    let mut search = Search {
        folders,
        listed: None,
    };
    let mut named = Vec::new();
    // Reported where the name is used, as rustc's.
    let mut missing = Vec::new();
    let mut own = set.externs();
    if hosts {
        own.push(metadata::Extern {
            alias: SERVER.to_owned(),
            path: set.metadata(SERVER),
            prelude: Entry::Never,
        });
    }
    for used in externs {
        let path = match &used.path {
            Some(path) => path.clone(),
            None => match own.iter().find(|own| own.alias == used.name) {
                Some(own) => own.path.clone(),
                None => match locate(&mut search, &used.name) {
                    Ok(path) => path,
                    Err(why) => {
                        missing.push((used.name.clone(), why));
                        continue;
                    }
                },
            },
        };
        named.push(metadata::Extern {
            alias: used.name.clone(),
            path,
            prelude: Entry::Always,
        });
    }
    let own = own.into_iter();
    let own = own.filter(|own| externs.iter().all(|used| used.name != own.alias));
    // The sysroot's first, as the crates they are the same for all.
    let named: Vec<_> = own.chain(named).collect();
    if !named.iter().any(|used| used.alias == "core") {
        return Err(format!(
            "can't find crate for `core`: the sysroot has no libraries under {}",
            set.folder.display()
        ));
    }
    let graph = Graph::resolve(&named, &[], &mut |id, dependent| {
        let own = set.metadata(&id.name);
        if Artifact::identify(&own).is_ok_and(|known| known == *id) {
            return Ok(own);
        }
        let found = search.find(id, "rmeta");
        found
            .or_else(|| search.find(id, "rlib"))
            .or_else(|| search.find(id, HOST))
            .ok_or_else(|| match id.disambiguator == HOSTED && own.is_file() {
                true => format!(
                    "found crate `{}` compiled by an incompatible version of the sysroot, which `{dependent}` depends on",
                    id.name
                ),
                false => format!(
                    "can't find crate for `{}` which `{dependent}` depends on",
                    id.name
                ),
            })
    })
    .map_err(|why| explain(&named, why));
    graph.map(|mut graph| {
        graph.unusable.extend(missing);
        graph
    })
}

/// The library named `name` in the `-L` folders.
fn locate(search: &mut Search<'_>, name: &str) -> Result<PathBuf, String> {
    let mut found: Vec<(PathBuf, Identity)> = Vec::new();
    for extension in ["rlib", "rmeta", HOST] {
        for path in search.named(name, extension) {
            let Ok(id) = Artifact::identify(path) else {
                continue;
            };
            if id.name == name && !found.iter().any(|(_, known)| *known == id) {
                found.push((path.to_owned(), id));
            }
        }
    }
    match found.len() {
        0 => Err(format!("can't find crate for `{name}`")),
        1 => Ok(found.remove(0).0),
        _ => Err(format!(
            "multiple candidates for `rlib` dependency `{name}` found"
        )),
    }
}

/// `why` a graph was refused, naming the file of a refused artifact.
fn explain(named: &[metadata::Extern], why: String) -> String {
    let refused = |used: &&metadata::Extern| Artifact::open(&used.path).is_err();
    match named.iter().find(refused) {
        Some(used) => format!(
            "found invalid metadata in files for crate `{}`: {}: {why}",
            used.alias,
            used.path.display()
        ),
        None => why,
    }
}

/// One crate a link takes.
#[derive(Clone, Debug)]
pub struct Linked {
    id: Identity,
    /// The file its metadata was read from, then its archive.
    pub path: PathBuf,
    pub link: metadata::link::Link,
    /// Its place in the graph, and those of the crates it needs.
    at: u32,
    needs: Vec<u32>,
}

impl Linked {
    /// Whether it is the sysroot's library `name`.
    pub fn is_library(&self, name: &str) -> bool {
        self.id.name == name && self.id.disambiguator == HOSTED
    }
}

/// The crates of `graph` a program links, dependents first: a macro
/// crate is its host's.
pub fn linked(graph: &Graph) -> Vec<Linked> {
    let linked = graph.crates.iter().enumerate().rev();
    let linked = linked.filter(|(_, krate)| !krate.hosts_macros());
    let linked = linked.map(|(at, krate)| Linked {
        id: krate.identity(),
        path: krate.path.clone(),
        link: krate.link.clone(),
        at: at as u32,
        // The sysroot's libraries need all they were compiled against:
        // std names no panic runtime.
        needs: match krate.disambiguator == HOSTED {
            true => krate.deps.clone(),
            false => {
                let uses = krate.link.uses.iter();
                uses.filter_map(|&at| krate.deps.get(at as usize).copied())
                    .collect()
            }
        },
    });
    linked.collect()
}

/// Those of `crates` that a program which names the crates at `uses` is
/// linked with: rustc loads no crate that none names.
pub fn needed(crates: &[Linked], uses: &[u32]) -> Vec<Linked> {
    let mut needed: FxSet<u32> = uses.iter().copied().collect();
    // Dependents are first.
    let taken = crates.iter().filter(|krate| {
        let taken = needed.contains(&krate.at);
        if taken {
            needed.extend(&krate.needs);
        }
        taken
    });
    taken.cloned().collect()
}

/// The archives of `crates`, whose native code a program is linked with.
pub fn archives(set: &Set, crates: &[Linked], folders: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut search = Search {
        folders,
        listed: None,
    };
    let mut archives = Vec::with_capacity(crates.len());
    for Linked { id, path, .. } in crates {
        let is = |path: &Path| Artifact::identify(path).is_ok_and(|known| known == *id);
        let beside = path.with_extension("rlib");
        let beside_dylib = path.with_extension(HOST);
        let archive = match path.extension().is_some_and(|e| e == "rlib") {
            true => Some(path.clone()),
            false if is(&beside) => Some(beside),
            false => search.find(id, "rlib").filter(|path| is(path)).or_else(|| {
                if path.extension().is_some_and(|e| e == HOST) && is(path) {
                    Some(path.clone())
                } else if is(&beside_dylib) {
                    Some(beside_dylib)
                } else {
                    search.find(id, HOST).filter(|path| is(path))
                }
            }),
        };
        let Some(archive) = archive else {
            return Err(format!(
                "crate `{}` required to be available in rlib format, but was not found in this form",
                id.name
            ));
        };
        // The runtime for the strategy that is not the program's.
        let other = set.unwind && id.name == "panic_abort" && id.disambiguator == HOSTED;
        if !other {
            archives.push(archive);
        }
    }
    Ok(archives)
}

#[cfg(test)]
mod tests {
    use super::{Identity, Linked, needed};

    fn krate(at: u32, name: &str, needs: &[u32]) -> Linked {
        Linked {
            id: Identity {
                name: name.to_owned(),
                disambiguator: String::new(),
                build: Default::default(),
            },
            path: Default::default(),
            link: Default::default(),
            at,
            needs: needs.to_vec(),
        }
    }

    #[test]
    fn a_program_is_linked_with_the_crates_that_are_named() {
        let crates = [
            krate(4, "unused", &[3]),
            krate(3, "std", &[1, 0]),
            krate(2, "memchr", &[0]),
            krate(1, "alloc", &[0]),
            krate(0, "core", &[]),
        ];
        let names = |uses: &[u32]| {
            let needed = needed(&crates, uses).into_iter();
            needed.map(|krate| krate.id.name).collect::<Vec<_>>()
        };
        assert_eq!(names(&[2]), ["memchr", "core"]);
        assert_eq!(names(&[3, 2]), ["std", "memchr", "alloc", "core"]);
        assert!(names(&[]).is_empty());
    }
}
