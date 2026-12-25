//! What macros read without telling. rustc runs a crate's macros whenever
//! Cargo runs rustc, so a unit fits only while its macros would find what
//! they found. Their hosts name the files, folders and variables
//! ([`Access`]). What those were is taken once, after the last macro, and
//! counts only if nothing has changed since the first one started.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::{self, Metadata};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use urc_frontend_rust::expand::procedural::wire::Access;
use urc_frontend_rust::metadata::pack::hash;

use super::super::files::{Mark, Trace, Value};
use super::sources::content;

/// What a macro learned of a path beside a file's content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Look {
    Folder,
    Entry,
    Link,
    Place,
}

impl Look {
    pub const ALL: [Look; 4] = [Look::Folder, Look::Entry, Look::Link, Look::Place];

    /// The hash of what a macro learns now.
    pub fn answer(self, path: &Path) -> u128 {
        let answer = match self {
            Look::Folder => entries(path),
            Look::Entry => fs::metadata(path).map(|about| vec![entry(&about)]),
            Look::Link => fs::symlink_metadata(path).map(|about| {
                let target = fs::read_link(path).unwrap_or_default();
                vec![entry(&about), target.into_os_string()]
            }),
            Look::Place => fs::canonicalize(path).map(|path| vec![path.into_os_string()]),
        };
        let lines = answer.unwrap_or_default();
        let parts = lines.iter().flat_map(|line| {
            let line = line.as_encoded_bytes();
            [line, b"\0"]
        });
        hash(&parts.collect::<Vec<_>>())
    }
}

/// The names in the folder at `path` and what each is.
fn entries(path: &Path) -> std::io::Result<Vec<OsString>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let mut line = entry.file_name();
        line.push(format!("\0{:?}", entry.file_type()?));
        entries.push(line);
    }
    entries.sort();
    // A folder without entries is not a missing one.
    entries.push(".".into());
    Ok(entries)
}

/// What `about` says of an entry. A folder's length and time change with any
/// of its entries, and a macro that needs those lists them.
fn entry(about: &Metadata) -> OsString {
    match about.is_dir() {
        true => "folder".into(),
        false => format!(
            "{:?} {} {:?}",
            about.file_type(),
            about.len(),
            about.modified()
        )
        .into(),
    }
}

/// Adds to `trace` what macros `asked`, the first of which started at
/// `started`.
pub fn settle(trace: &mut Trace, asked: &BTreeSet<(Access, String)>, started: SystemTime) {
    let mut beyond = None;
    for (access, name) in asked {
        let path = Path::new(name);
        let look = match access {
            Access::Variable => {
                trace.variables.insert(name.clone(), Value::now(name));
                continue;
            }
            Access::Beyond => {
                beyond.get_or_insert_with(|| format!("a macro that {name}"));
                continue;
            }
            Access::File if path.is_dir() => Look::Folder,
            Access::File | Access::Entry => Look::Entry,
            Access::Folder => Look::Folder,
            Access::Link => Look::Link,
            Access::Place => Look::Place,
        };
        if !stood(look, path, started) {
            beyond.get_or_insert_with(|| format!("{name} changed while macros ran"));
        }
        if *access != Access::File || look == Look::Folder {
            let answer = look.answer(path);
            trace.looks.insert((look, path.to_owned()), answer);
        } else if path.is_file() {
            let mark = Mark::of(path);
            match content(path) {
                Ok(hash) => {
                    trace.files.push((path.to_owned(), hash));
                    trace.marks.push(mark);
                }
                Err(_) => drop(beyond.get_or_insert_with(|| format!("{name} cannot be read"))),
            }
        } else if path.exists() {
            beyond.get_or_insert_with(|| format!("a macro that reads {name}"));
        } else {
            trace.absent.insert(path.to_owned());
        }
    }
    trace.beyond = beyond;
}

/// Whether what `look` tells of `path` is from before `started`.
fn stood(look: Look, path: &Path, started: SystemTime) -> bool {
    let old = |about: &Metadata| {
        Mark::changed(about).is_some_and(|(changed, tick)| {
            let started = started.duration_since(SystemTime::UNIX_EPOCH);
            started.is_ok_and(|started| changed + tick < started)
        })
    };
    let about = match look {
        Look::Link => fs::symlink_metadata(path),
        _ => fs::metadata(path),
    };
    match about {
        Ok(about) => (about.is_dir() && look != Look::Folder) || old(&about),
        // It may have been there: its folder says so.
        Err(_) => {
            let folders = path.ancestors().skip(1).map(|folder| match folder {
                folder if folder.as_os_str().is_empty() => Path::new("."),
                folder => folder,
            });
            let mut there = folders.filter_map(|folder| fs::metadata(folder).ok());
            there.next().is_some_and(|about| old(&about))
        }
    }
}

/// Which answer of `trace` a macro would not get now.
pub fn changed(trace: &Trace) -> Option<String> {
    let differs =
        |((look, path), answer): &(&(Look, PathBuf), &u128)| look.answer(path) != **answer;
    let ((look, path), _) = trace.looks.iter().find(differs)?;
    let what = if *look == Look::Folder {
        "the folder"
    } else {
        "what is at"
    };
    Some(format!("{what} {}", path.display()))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::time::Duration;

    /// A new folder that is removed at the end of its test.
    struct Folder(PathBuf);

    impl Folder {
        fn new(test: &str) -> Folder {
            let name = format!("urustc-macros-{test}-{}", std::process::id());
            let path = std::env::temp_dir().join(name);
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(path.join("names")).expect("a folder for the test");
            Folder(path)
        }

        fn write(&self, name: &str, text: &str) {
            fs::write(self.0.join(name), text).expect("a file of the test");
        }

        /// What macros that start now learn from `asked`.
        fn trace(&self, asked: &[(Access, &str)]) -> Trace {
            let name = |name: &str| self.0.join(name).display().to_string();
            let asked = asked.iter().map(|&(access, path)| (access, name(path)));
            let mut trace = Trace::default();
            settle(&mut trace, &asked.collect(), SystemTime::now());
            trace
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Until what was written just now is older than a macro that starts.
    fn settled() {
        std::thread::sleep(Duration::from_millis(2_100));
    }

    #[test]
    fn what_a_macro_learned_is_compared() {
        let folder = Folder::new("learned");
        folder.write("a.txt", "one");
        folder.write("names/one", "");
        std::os::unix::fs::symlink("names", folder.0.join("link")).expect("a link");
        settled();
        let trace = folder.trace(&[
            (Access::File, "a.txt"),
            (Access::File, "names"),
            (Access::Folder, "names"),
            (Access::Entry, "names"),
            (Access::Entry, "gone"),
            (Access::Link, "link"),
            (Access::Place, "link"),
            (Access::File, "later.txt"),
        ]);
        assert_eq!(trace.beyond, None);
        assert_eq!(trace.files.len(), 1);
        assert_eq!(trace.absent, BTreeSet::from([folder.0.join("later.txt")]));
        assert_eq!(trace.looks.len(), 5);
        assert_eq!(changed(&trace), None);
        // Another entry does not matter to one that asks what the folder is.
        folder.write("names/two", "");
        let change = changed(&trace).expect("another entry");
        assert!(change.starts_with("the folder"), "{change}");
        fs::remove_file(folder.0.join("names/two")).expect("the entry");
        assert_eq!(changed(&trace), None);
        folder.write("gone", "");
        let change = changed(&trace).expect("a new entry");
        assert!(change.ends_with("gone"), "{change}");
        fs::remove_file(folder.0.join("gone")).expect("the entry");
        fs::remove_file(folder.0.join("link")).expect("the link");
        std::os::unix::fs::symlink("a.txt", folder.0.join("link")).expect("a link");
        let change = changed(&trace).expect("another target");
        assert!(change.ends_with("link"), "{change}");
    }

    #[test]
    fn what_changed_while_macros_ran_is_not_known() {
        let folder = Folder::new("changed");
        folder.write("a.txt", "one");
        folder.write("names/one", "");
        let asked = [
            (Access::File, "a.txt"),
            (Access::Folder, "names"),
            (Access::Entry, "gone"),
        ];
        for asked in asked {
            assert!(folder.trace(&[asked]).beyond.is_some(), "{asked:?}");
        }
        settled();
        assert_eq!(folder.trace(&asked).beyond, None);
        let mut trace = Trace::default();
        let clock = BTreeSet::from([(Access::Beyond, "reads the clock".to_owned())]);
        settle(&mut trace, &clock, SystemTime::now());
        assert_eq!(
            trace.beyond.as_deref(),
            Some("a macro that reads the clock")
        );
    }
}
