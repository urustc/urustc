//! Links that are not done again. A unit's folder has a note for each output
//! that a linker wrote: what went into it, by hash, and what the file was.
//! Beside the note is a second name of that file, for Cargo removes the first
//! one before it runs the compiler. People strip and sign programs, which
//! changes the file under both names, so it is used only if it is what the
//! note says. No file is copied: without such names, each link is done.
//!
//! An archive counts by its object, as a linker takes nothing from the
//! metadata beside it. What else the linker read, it says itself
//! ([`link::run`]).

use std::fs;
use std::path::{Path, PathBuf};

use urc_frontend_rust::metadata::extent::Stat;
use urc_frontend_rust::metadata::pack::hash;
use urc_frontend_rust::metadata::wire::{Malformed, Reader, WResult, Writer};

use super::super::link::{self, Inputs};
use super::super::options::Options;
use super::record::{read_stat, read_wide, stat, wide};
use super::store::Store;

/// The first bytes of a note. The last one is the format's version.
const MAGIC: &[u8; 8] = b"urclink\x01";

/// Folders where a linker looks by itself. A new file in one can hide the
/// library that it took before.
const SYSTEM: [&str; 6] = [
    "/usr/local/lib/x86_64-linux-gnu",
    "/usr/local/lib",
    "/usr/lib/x86_64-linux-gnu",
    "/usr/lib64",
    "/usr/lib",
    "/lib64",
];

/// Variables that a linker or the compiler that starts it reads.
const VARIABLES: [&str; 8] = [
    "PATH",
    "LIBRARY_PATH",
    "COMPILER_PATH",
    "GCC_EXEC_PREFIX",
    "LD_LIBRARY_PATH",
    "LD_RUN_PATH",
    "LDEMULATION",
    "SOURCE_DATE_EPOCH",
];

/// What goes into an output: why another hash needs a link, and the hash.
type Parts = Vec<(String, u128)>;

/// What is known about a file that a linker wrote.
#[derive(Debug, PartialEq)]
pub struct Note {
    /// The file after the link.
    pub output: Stat,
    parts: Parts,
    /// What the linker read besides the unit's object and its crates.
    files: Vec<(PathBuf, u128)>,
}

/// The parts of the link of `inputs`, or nothing if it may do more than write
/// its output, or a file cannot be read.
pub fn parts(store: &Store, options: &Options, inputs: &Inputs<'_>) -> Option<Parts> {
    let command = link::arguments(options, inputs, Path::new("unit.o"));
    if !options.codegen.link_args.iter().all(|arg| plain(arg)) {
        return None;
    }
    let folder = std::env::current_dir().ok()?;
    let variables = VARIABLES.map(std::env::var_os);
    let command = format!("{command:?} {folder:?} {variables:?} {:?}", inputs.exports);
    let programs = link::programs(options);
    let programs: Vec<_> = programs.iter().map(|path| (path, state(path))).collect();
    let system = SYSTEM.map(|folder| state(Path::new(folder)));
    let folders: Vec<_> = (options.native_search.iter())
        .map(|folder| libraries(folder))
        .collect();
    let text = |text: String| hash(&[text.as_bytes()]);
    let mut parts = vec![
        ("the linker's command is another".into(), text(command)),
        (
            "the linker is another".into(),
            text(format!("{programs:?} {system:?}")),
        ),
        (
            "the native libraries are others".into(),
            text(format!("{folders:?}")),
        ),
        ("it has new code".into(), hash(&[inputs.object])),
        (
            "it has a new interface".into(),
            hash(&[inputs.interface.unwrap_or_default()]),
        ),
    ];
    for path in inputs.archives {
        let why = format!("{} has new code", crate_name(path));
        parts.push((why, store.code_of(path).ok()?));
    }
    Some(parts)
}

/// Whether `arg` of `-C link-arg` is known to ask for no other output, and to
/// name no file but one that the linker reads as an input.
fn plain(arg: &str) -> bool {
    const BEGINNINGS: [&str; 4] = ["-fuse-ld=", "-l", "-O", "-z"];
    const NAMES: [&str; 20] = [
        "-m64",
        "-no-pie",
        "-nodefaultlibs",
        "-nostartfiles",
        "-nostdlib",
        "-pie",
        "-pthread",
        "-rdynamic",
        "-rpath",
        "-s",
        "-static",
        "--as-needed",
        "--build-id",
        "--export-dynamic",
        "--gc-sections",
        "--hash-style",
        "--icf",
        "--no-as-needed",
        "--threads",
        "--undefined",
    ];
    let words = arg.strip_prefix("-Wl,").unwrap_or(arg);
    words.split(',').all(|word| {
        let name = word.split('=').next().unwrap_or(word);
        !word.starts_with(['-', '@'])
            || BEGINNINGS.iter().any(|known| word.starts_with(known))
            || NAMES.contains(&name)
    })
}

/// What the file or folder at `path` is, if there is one.
fn state(path: &Path) -> Option<Stat> {
    Some(Stat::of(&fs::metadata(path).ok()?))
}

/// The names of the libraries in `folder`.
fn libraries(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let names = entries.map(|entry| PathBuf::from(entry.file_name()));
    let library = |name: &PathBuf| {
        name.extension()
            .is_some_and(|end| end == "a" || end == "so")
    };
    let mut names: Vec<_> = names.filter(library).collect();
    names.sort();
    names
}

/// The crate in the library at `path`, `lib<name>-<hash>.rlib`.
fn crate_name(path: &Path) -> String {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let name = stem.strip_prefix("lib").unwrap_or(&stem);
    name.split('-').next().unwrap_or(name).to_owned()
}

impl Note {
    /// The note of a link of `inputs` that read `files`.
    pub fn new(
        store: &Store,
        inputs: &Inputs<'_>,
        parts: Parts,
        files: &[PathBuf],
    ) -> Option<Note> {
        let others = files.iter().filter(|path| !inputs.archives.contains(path));
        let files = others.map(|path| Some((path.clone(), store.hash_of(path).ok()?)));
        Some(Note {
            files: files.collect::<Option<_>>()?,
            output: state(&store.second_name(inputs.output)?)?,
            parts,
        })
    }

    /// Why a link that has `parts` must be done to get what is at `file`.
    pub fn holds(&self, store: &Store, parts: &Parts, file: &Path) -> Result<(), String> {
        for (before, now) in self.parts.iter().zip(parts) {
            if before != now {
                return Err(now.0.clone());
            }
        }
        if self.parts.len() != parts.len() {
            return Err("it uses other crates".into());
        }
        for (path, expected) in &self.files {
            if !store.hash_of(path).is_ok_and(|found| found == *expected) {
                return Err(format!("the file {}", path.display()));
            }
        }
        match state(file) {
            None => Err("its file is missing".into()),
            Some(found) if found != self.output => Err("its file was changed".into()),
            Some(_) => Ok(()),
        }
    }

    /// The note's bytes, or nothing when a path in it is not Unicode.
    pub fn write(&self) -> Option<Vec<u8>> {
        let mut w = Writer::default();
        w.buf.extend_from_slice(MAGIC);
        stat(&mut w, &self.output);
        w.u32(self.parts.len() as u32);
        for (why, part) in &self.parts {
            w.str(why);
            wide(&mut w, *part);
        }
        w.u32(self.files.len() as u32);
        for (path, file) in &self.files {
            w.str(path.to_str()?);
            wide(&mut w, *file);
        }
        let end = hash(&[&w.buf]);
        wide(&mut w, end);
        Some(w.buf)
    }

    pub fn read(bytes: &[u8]) -> WResult<Note> {
        const DAMAGED: Malformed = Malformed("a damaged note");
        let (stated, end) = bytes.split_last_chunk::<16>().ok_or(DAMAGED)?;
        let r = &mut Reader::new(stated, 0);
        if hash(&[stated]) != u128::from_le_bytes(*end) || r.take(MAGIC.len())? != MAGIC {
            return Err(DAMAGED);
        }
        Ok(Note {
            output: read_stat(r)?,
            parts: {
                let n = r.count(16)?;
                r.list(n, |r| Ok((r.str()?.to_owned(), read_wide(r)?)))?
            },
            files: {
                let n = r.count(16)?;
                r.list(n, |r| Ok((r.str()?.into(), read_wide(r)?)))?
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Report, Reuse};
    use super::*;
    use crate::rust::options::parse;

    /// The object of a unit whose linker is a shell: it counts its runs, and
    /// says that it read `native`.
    const OBJECT: &str = r#"
        while [ $# -gt 0 ]; do
            case $1 in
                -o) out=$2 ;;
                --dependency-file) list=$3 ;;
            esac
            shift
        done
        echo run >> "$out.runs"
        cat "$out.text" > "$out"
        [ -z "$list" ] || printf 'out: \\\n %s \\\n\n' "$out.native" > "$list"
    "#;

    #[test]
    fn a_link_that_would_write_the_same_is_left_out() {
        let name = format!("urustc-linked-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder for the test");
        let output = folder.join("app");
        let beside = |end: &str| folder.join(format!("app.{end}"));
        let write = |path: &Path, text: &str| fs::write(path, text).expect("a file of the test");
        write(&beside("text"), "program");
        write(&beside("native"), "library");
        let archive = folder.join("libleaf-1.rlib");
        write(&archive, "leaf");
        // Links as a new compiler would, and says whether a linker ran.
        let link = |object: &str, args: &[&str], checks: bool| {
            let args = args.iter().chain(&["-Clinker=/bin/sh"]).map(Into::into);
            let options = parse(&args.collect::<Vec<_>>()).expect("a valid command line");
            let inputs = Inputs {
                output: &output,
                shared: false,
                exports: None,
                object: object.as_bytes(),
                interface: None,
                archives: std::slice::from_ref(&archive),
                kept: &[],
                native: &[],
            };
            let mut reuse = Reuse {
                store: Store::new(&folder.join("incremental"), "app"),
                compiler: 0,
                command: String::new(),
                links: true,
                report: Report::new("app", &[], false),
                checks,
            };
            let runs = || fs::read_to_string(beside("runs")).map_or(0, |text| text.len());
            let before = runs();
            let done = reuse.link(&options, &inputs);
            done.map(|()| runs() != before)
        };
        assert_eq!(link(OBJECT, &[], false), Ok(true));
        assert_eq!(link(OBJECT, &[], false), Ok(false));
        // Each of these needs a link, and one is enough.
        let (other, strip) = (format!("{OBJECT}#"), ["-Cstrip=symbols"]);
        assert_eq!(link(&other, &[], false), Ok(true));
        assert_eq!(link(&other, &strip, false), Ok(true));
        for path in [&archive, &beside("native"), &output] {
            write(path, "changed");
            assert_eq!(link(&other, &strip, false), Ok(true), "{}", path.display());
            assert_eq!(link(&other, &strip, false), Ok(false), "{}", path.display());
        }
        // Cargo removes the output before it runs the compiler.
        fs::remove_file(&output).expect("the output");
        assert_eq!(link(&other, &strip, false), Ok(false));
        assert_eq!(fs::read_to_string(&output).expect("the output"), "program");
        // A check links, and finds a file that would be wrong.
        assert_eq!(link(&other, &strip, true), Ok(true));
        write(&beside("text"), "something else");
        assert_eq!(link(&other, &strip, false), Ok(false));
        assert!(link(&other, &strip, true).is_err());
        // It may write more than its output, or not say what it read.
        assert_eq!(link(OBJECT, &["-Clink-arg=-Wl,-Map=x"], false), Ok(true));
        let kept = || fs::read_dir(folder.join("incremental/app")).map_or(0, Iterator::count);
        assert_eq!(kept(), 0);
        assert!(link("true", &[], false).is_ok());
        assert_eq!(kept(), 0);
        fs::remove_dir_all(&folder).expect("the test's folder");
    }

    #[test]
    fn a_note_is_read_as_it_was_written() {
        let note = Note {
            output: Stat {
                length: 5,
                modified: 1 << 80,
                inode: 3,
            },
            parts: vec![("it has new code".into(), 1 << 100)],
            files: vec![("/lib/é.so".into(), 9)],
        };
        let bytes = note.write().expect("a Unicode path");
        assert_eq!(Note::read(&bytes).ok(), Some(note));
        for at in 0..bytes.len() {
            let mut damaged = bytes.clone();
            damaged[at] ^= 1;
            assert!(Note::read(&damaged).is_err());
            assert!(Note::read(&bytes[..at]).is_err());
        }
    }

    #[test]
    fn an_argument_that_may_do_more_is_not_plain() {
        for arg in [
            "-fuse-ld=mold",
            "-lz",
            "-Wl,-z,now,--as-needed",
            "-Wl,-rpath,$ORIGIN/lib",
            "-Wl,-rpath=/x",
            "more.o",
            "-static",
        ] {
            assert!(plain(arg), "{arg}");
        }
        for arg in [
            "@more",
            "-Wl,-z,now,-Map=out.map",
            "-Wl,-Tscript.ld",
            "-Lfolder",
            "-static-pie",
            "-save-temps",
            "-shared",
        ] {
            assert!(!plain(arg), "{arg}");
        }
    }

    #[test]
    fn a_crate_is_named_by_its_archive() {
        assert_eq!(crate_name("/a/libleaf_x-0f3.rlib".as_ref()), "leaf_x");
        assert_eq!(crate_name("/a/libcore.rlib".as_ref()), "core");
    }
}
