//! The files that a unit read, and those that it looked for in vain. A file
//! counts by its bytes, so one that was written again without a change does
//! not matter. But a crate may have thousands, and to read them all takes
//! longer than all else that puts it back. So a state keeps a [`Mark`] of
//! each file from before its bytes were known, and a file with the same mark
//! is not read again.
//!
//! A file that was not there needs no look either as long as the innermost
//! folder on its path that exists has the same entries.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use urc_common::compat::threads::Threads;
use urc_common::in_order::in_order;
use urc_frontend_rust::metadata::pack::{hash, hash_file};
use urc_frontend_rust::metadata::wire::{Malformed, Reader, WResult, Writer};

use super::super::files::{Mark, Trace};
use super::super::inspect;
use super::record::{path, wide};

/// How many files a thread takes at once: enough to be worth its start.
const SOME: usize = 256;

/// What a unit's files were when they were last compared.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    /// By file of the trace.
    files: Vec<Option<Mark>>,
    /// The folders without which no file that was not there can be.
    folders: Vec<(PathBuf, Mark)>,
    /// The files that were not there and that no folder tells of, by their
    /// place in the trace.
    loose: Vec<u32>,
}

impl Marks {
    /// Those of the unit that left `trace`.
    pub fn new(trace: &Trace) -> Marks {
        let (folders, loose) = missing(&trace.absent);
        Marks {
            files: trace.marks.clone(),
            folders,
            loose,
        }
    }

    /// The bytes of a state's file, or nothing when a path is not Unicode.
    pub fn write(&self) -> Option<Vec<u8>> {
        let mut w = Writer::default();
        w.u32(self.files.len() as u32);
        for file in &self.files {
            w.u8(u8::from(file.is_some()));
            file.iter().for_each(|file| mark(&mut w, file));
        }
        w.u32(self.folders.len() as u32);
        for (folder, about) in &self.folders {
            path(&mut w, folder)?;
            mark(&mut w, about);
        }
        w.u32(self.loose.len() as u32);
        self.loose.iter().for_each(|&at| w.u32(at));
        let sum = hash(&[&w.buf]);
        wide(&mut w, sum);
        Some(w.buf)
    }

    pub fn read(bytes: &[u8]) -> WResult<Marks> {
        let damaged = Malformed("damaged marks");
        let (bytes, sum) = bytes.split_last_chunk::<16>().ok_or(damaged)?;
        if hash(&[bytes]) != u128::from_le_bytes(*sum) {
            return Err(damaged);
        }
        let mut r = Reader::new(bytes, 0);
        let n = r.count(1)?;
        let files = r.list(n, |r| match r.u8()? {
            0 => Ok(None),
            _ => read_mark(r).map(Some),
        })?;
        let n = r.count(36)?;
        let folders = r.list(n, |r| Ok((PathBuf::from(r.str()?), read_mark(r)?)))?;
        let n = r.count(4)?;
        let loose = r.list(n, |r| r.u32())?;
        Ok(Marks {
            files,
            folders,
            loose,
        })
    }

    /// Which file of `trace` is not as it was, or what the files are now.
    pub fn renewed(&self, trace: &Trace) -> Result<Marks, String> {
        let files = self.same(trace)?;
        let hold = |(folder, was): &(PathBuf, Mark)| Mark::of(folder) == Some(*was);
        let (folders, loose) = match !self.files.is_empty() && self.folders.iter().all(hold) {
            true => (self.folders.clone(), self.loose.clone()),
            false => missing(&trace.absent),
        };
        let mut left = loose.iter().peekable();
        for (at, path) in (0..).zip(&trace.absent) {
            if left.next_if_eq(&&at).is_some() && path.is_file() {
                return Err(format!("the new file {}", path.display()));
            }
        }
        Ok(Marks {
            files,
            folders,
            loose,
        })
    }

    /// Compares the files that `trace` read: gives their marks.
    fn same(&self, trace: &Trace) -> Result<Vec<Option<Mark>>, String> {
        let count = trace.files.len();
        let threads = match count / SOME {
            0 | 1 => Threads::ONE,
            _ => inspect::threads().for_load(count, SOME),
        };
        let mut marks = Vec::with_capacity(count);
        let compare = |(): &mut (), part: usize, found: &mut Vec<Option<Option<Mark>>>| {
            let first = part * SOME;
            let last = count.min(first + SOME);
            found.clear();
            found.extend((first..last).map(|at| {
                let (path, expected) = &trace.files[at];
                let now = Mark::of(path);
                if now.is_some() && self.files.get(at) == Some(&now) {
                    return Some(now);
                }
                (content(path).ok()? == *expected).then_some(now)
            }));
        };
        let parts = count.div_ceil(SOME);
        in_order(
            threads,
            parts,
            || (),
            compare,
            |_, found| -> Result<(), String> {
                for file in found {
                    let changed = || format!("the file {}", trace.files[marks.len()].0.display());
                    marks.push(file.ok_or_else(changed)?);
                }
                Ok(())
            },
        )?;
        Ok(marks)
    }
}

/// The hash of the file at `path`.
pub fn content(path: &Path) -> std::io::Result<u128> {
    /// Up to here one read is faster than parts in a buffer.
    const SMALL: u64 = 1 << 20;
    let file = fs::File::open(path)?;
    match file.metadata()?.len() > SMALL {
        true => Ok(hash_file(file)?.1),
        false => Ok(hash(&[&fs::read(path)?])),
    }
}

/// The folders that show that files `absent` are not there, for as long as
/// they have the same entries, and which files none of them tells of.
fn missing(absent: &BTreeSet<PathBuf>) -> (Vec<(PathBuf, Mark)>, Vec<u32>) {
    // Each folder's mark, or nothing where no folder is. Only what is looked
    // for after a folder has its mark is known to be missing from it.
    let mut known: BTreeMap<&Path, Option<Option<Mark>>> = BTreeMap::new();
    let mut folders = BTreeMap::new();
    let mut loose = Vec::new();
    for (at, path) in (0..).zip(absent) {
        let steps = path.ancestors().zip(path.ancestors().skip(1));
        let mut told = false;
        for (entry, folder) in steps {
            let folder = match folder.as_os_str().is_empty() {
                true => Path::new("."),
                false => folder,
            };
            let about = *known.entry(folder).or_insert_with(|| {
                let about = fs::metadata(folder).ok()?;
                about.is_dir().then(|| Mark::new(&about))
            });
            let Some(mark) = about else { continue };
            // (A link to nothing is an entry, and its target may appear.)
            let gone = || fs::symlink_metadata(entry).map_err(|error| error.kind());
            if let Some(mark) = mark
                && matches!(gone(), Err(ErrorKind::NotFound))
            {
                folders.insert(folder, mark);
                told = true;
            }
            break;
        }
        if !told {
            loose.push(at);
        }
    }
    let folders = folders.into_iter();
    let folders = folders.map(|(folder, mark)| (folder.to_owned(), mark));
    (folders.collect(), loose)
}

fn mark(w: &mut Writer, mark: &Mark) {
    for part in [mark.device, mark.inode, mark.length, mark.changed] {
        w.u64(part);
    }
}

fn read_mark(r: &mut Reader<'_>) -> WResult<Mark> {
    Ok(Mark {
        device: r.u64()?,
        inode: r.u64()?,
        length: r.u64()?,
        changed: r.u64()?,
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::time::Duration;

    /// A new folder that is removed at the end of its test.
    struct Folder(PathBuf);

    impl Folder {
        fn new(test: &str) -> Folder {
            let name = format!("urustc-sources-{test}-{}", std::process::id());
            let path = std::env::temp_dir().join(name);
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("a folder for the test");
            Folder(path)
        }

        /// Writes file `name`; gives its line of a trace.
        fn write(&self, name: &str, text: &str) -> (PathBuf, u128) {
            let path = self.0.join(name);
            fs::write(&path, text).expect("a file of the test");
            (path, hash(&[text.as_bytes()]))
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn trace(files: Vec<(PathBuf, u128)>, absent: &[PathBuf]) -> Trace {
        Trace {
            marks: files.iter().map(|(path, _)| Mark::of(path)).collect(),
            files,
            absent: absent.iter().cloned().collect(),
            ..Trace::default()
        }
    }

    /// Until what was written just now has a mark, whatever the clock of the
    /// folder's file system counts in.
    fn settle(folder: &Folder) {
        while Mark::of(&folder.0).is_none() {
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn a_file_with_its_mark_is_not_read_again() {
        let folder = Folder::new("read");
        let written = trace(vec![folder.write("a.rs", "one")], &[]);
        // One that changed just now is.
        let marks = Marks::new(&written);
        assert_eq!(marks.files, [None]);
        settle(&folder);
        let marks = marks.renewed(&written).expect("the same file");
        assert!(marks.files[0].is_some());
        // Only a file that is not read can pass for these bytes.
        let mut other = written.clone();
        other.files[0].1 += 1;
        assert_eq!(marks.renewed(&other).as_ref(), Ok(&marks));
        assert!(Marks::default().renewed(&other).is_err());
        folder.write("a.rs", "one");
        assert!(marks.renewed(&other).is_err());
        assert!(marks.renewed(&written).is_ok());
        // The time that people can set does not matter.
        let old = fs::metadata(&written.files[0].0).and_then(|about| about.modified());
        folder.write("a.rs", "two");
        let file = fs::File::open(&written.files[0].0).expect("the file");
        file.set_modified(old.expect("a time")).expect("a time");
        settle(&folder);
        let changed = marks.renewed(&written).expect_err("another file");
        assert!(changed.ends_with("a.rs"), "{changed}");
    }

    #[test]
    fn the_first_of_many_files_that_changed_is_named() {
        let folder = Folder::new("many");
        let count = 5 * SOME + 3;
        let files = (0..count).map(|at| folder.write(&format!("{at}.rs"), "text"));
        let trace = trace(files.collect(), &[]);
        settle(&folder);
        let marks = Marks::default().renewed(&trace).expect("the same files");
        assert_eq!(marks.files.len(), count);
        assert_eq!(marks.renewed(&trace).as_ref(), Ok(&marks));
        for at in [count - 1, 3 * SOME, 7] {
            folder.write(&format!("{at}.rs"), "TEXT");
            let changed = marks.renewed(&trace).expect_err("another file");
            assert!(changed.ends_with(&format!("/{at}.rs")), "{changed}");
        }
    }

    #[test]
    fn a_file_that_was_not_there_is_found() {
        let folder = Folder::new("absent");
        let path = |name: &str| folder.0.join(name);
        fs::create_dir(path("there")).expect("a folder");
        std::os::unix::fs::symlink(path("later"), path("link")).expect("a link");
        let absent = ["gone/mod.rs", "link/mod.rs", "there/mod.rs"].map(path);
        let trace = trace(vec![folder.write("a.rs", "one")], &absent);
        settle(&folder);
        let marks = Marks::new(&trace);
        let marks = marks.renewed(&trace).expect("none is there");
        let folders: Vec<&Path> = marks.folders.iter().map(|(path, _)| &**path).collect();
        assert_eq!(folders, [&folder.0, &path("there")]);
        // Its folder is a link to nothing, which may appear elsewhere.
        assert_eq!(marks.loose, [1]);
        // Another entry says nothing about these.
        folder.write("b.rs", "two");
        assert!(marks.renewed(&trace).is_ok());
        for (at, name) in [(1, "later"), (0, "gone"), (2, "there")] {
            let _ = fs::create_dir(path(name));
            assert!(marks.renewed(&trace).is_ok());
            let new = path(name).join("mod.rs");
            fs::write(&new, "").expect("a file");
            let found = marks.renewed(&trace).expect_err("a new file");
            assert!(
                found.ends_with(&absent[at].display().to_string()),
                "{found}"
            );
            fs::remove_file(new).expect("the file");
        }
    }

    #[test]
    fn marks_are_read_as_they_were_written() {
        let mark = Mark {
            device: 1,
            inode: u64::MAX,
            length: 3,
            changed: 1 << 60,
        };
        let marks = Marks {
            files: vec![None, Some(mark)],
            folders: vec![("src/é".into(), mark)],
            loose: vec![7],
        };
        let bytes = marks.write().expect("a Unicode path");
        assert_eq!(Marks::read(&bytes).ok(), Some(marks));
        for at in 0..bytes.len() {
            let mut damaged = bytes.clone();
            damaged[at] ^= 1;
            assert!(Marks::read(&damaged).is_err());
            assert!(Marks::read(&bytes[..at]).is_err());
        }
    }
}
