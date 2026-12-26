//! The states of units on disk: `DIR/<crate>-<hash>/state-<number>/`, each a
//! record and the files it lists. The compiler that writes one makes a whole
//! folder and renames it, so a reader sees a state or none. A file that is
//! missing or has other bytes makes a state useless, never an error.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use urc_frontend_rust::metadata::extent::{Extent, Stat};
use urc_frontend_rust::metadata::pack::{hash, hash_file};
use urc_frontend_rust::metadata::wire::Writer;

use super::linked::Note;
use super::record::{self, Record};
use super::sources::Marks;
use crate::rust::platform;

/// How many states of a unit are kept: the current one and the one before,
/// for an edit that is undone.
const KEPT: usize = 2;

const RECORD: &str = "record";

/// What the files were that the record lists.
const MARKS: &str = "marks";

/// Ends the name of what a stored file was when it had its hash.
const SEEN: &str = "seen";

/// Begins the names of the files that keep hashes, of files and of what a
/// linker takes from them.
const HASH: &str = "file-";
const CODE: &str = "code-";

/// Begins the names of a unit's notes about its links, and the second names
/// of the files that they are about.
const LINK: &str = "link-";
const LINKED: &str = "linked-";

/// How old a folder that a compiler has not finished is when that compiler is
/// taken for dead.
const ABANDONED: Duration = Duration::from_secs(600);

/// The states of one unit.
pub struct Store {
    /// `-C incremental`'s folder.
    root: PathBuf,
    /// The unit's.
    folder: PathBuf,
}

/// One state, by its number: a later one is higher.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    number: u64,
    folder: PathBuf,
}

/// A file ready to be renamed to an output.
pub struct Staged {
    from: PathBuf,
    to: PathBuf,
    /// What the stored file was, and what the new one is.
    pub stats: (Stat, Stat),
}

/// A new state's file: bytes, or another file that has them.
pub enum Content<'c> {
    Bytes(&'c [u8]),
    File(&'c Path),
}

impl Store {
    pub fn new(root: &Path, unit: &str) -> Store {
        Store {
            root: root.to_owned(),
            folder: root.join(unit),
        }
    }

    /// The unit's states, the newest first.
    pub fn states(&self) -> Vec<State> {
        let entries = fs::read_dir(&self.folder).into_iter().flatten().flatten();
        let mut states: Vec<State> = entries
            .filter_map(|entry| {
                let name = entry.file_name();
                let number = name.to_str()?.strip_prefix("state-")?.parse().ok()?;
                Some(State {
                    number,
                    folder: entry.path(),
                })
            })
            .collect();
        states.sort_by_key(|state| std::cmp::Reverse(state.number));
        states
    }

    /// Adds the state of `record` with `files`, by name, and removes those
    /// that are too old.
    pub fn keep(&self, record: &Record, files: &[(String, Content<'_>)]) -> io::Result<()> {
        let bytes = (record.write()).ok_or_else(|| io::Error::other("a path is not Unicode"))?;
        let new = self.folder.join(format!("{}.new", platform::process()));
        // One of a compiler that had this number and died.
        let _ = fs::remove_dir_all(&new);
        fs::create_dir_all(&new)?;
        let written = (files.iter())
            .try_for_each(|(name, content)| match content {
                Content::Bytes(bytes) => fs::write(new.join(name), bytes),
                Content::File(path) => {
                    share(path, &new.join(name))?;
                    see(&new, name, &File::open(new.join(name))?)
                }
            })
            .and_then(|()| fs::write(new.join(RECORD), &bytes))
            .map(|()| write_marks(&new, &Marks::new(&record.trace)))
            .and_then(|()| self.publish(&new));
        if written.is_err() {
            let _ = fs::remove_dir_all(&new);
        }
        self.clean();
        written
    }

    /// Makes folder `new` the newest state.
    fn publish(&self, new: &Path) -> io::Result<()> {
        // Another compiler may take a number first.
        let mut last = Ok(());
        for _ in 0..16 {
            let number = self.states().first().map_or(1, |state| state.number + 1);
            last = fs::rename(new, self.folder.join(format!("state-{number}")));
            if last.is_ok() {
                break;
            }
        }
        last
    }

    /// Makes `state` the newest, for the next edit removes the oldest. The
    /// folder's time says when the unit was used last ([`prune`]).
    pub fn renew(&self, state: &State) {
        if self.states().first() != Some(state) {
            let _ = self.publish(&state.folder);
        } else if let Ok(folder) = File::open(&self.folder) {
            let _ = folder.set_modified(SystemTime::now());
        }
    }

    fn clean(&self) {
        for state in self.states().iter().skip(KEPT) {
            let _ = fs::remove_dir_all(&state.folder);
        }
        let old = |path: &Path| older(path, ABANDONED);
        for entry in fs::read_dir(&self.folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|end| end == "new") && old(&path) {
                let _ = fs::remove_dir_all(&path);
            }
        }
    }

    /// Keeps copies of what a state and a compilation have for the unit when
    /// they differ, and says where.
    pub fn quarantine(
        &self,
        state: &State,
        files: &[(String, Content<'_>)],
    ) -> io::Result<PathBuf> {
        let folder = self.folder.join("differs");
        let _ = fs::remove_dir_all(&folder);
        let (stored, compiled) = (folder.join("stored"), folder.join("compiled"));
        fs::create_dir_all(&stored)?;
        fs::create_dir_all(&compiled)?;
        for entry in fs::read_dir(&state.folder)? {
            let entry = entry?;
            fs::copy(entry.path(), stored.join(entry.file_name()))?;
        }
        for (name, content) in files {
            match content {
                Content::Bytes(bytes) => fs::write(compiled.join(name), bytes)?,
                Content::File(path) => drop(fs::copy(path, compiled.join(name))?),
            }
        }
        Ok(folder)
    }

    /// Removes the unit's states.
    pub fn forget(&self) {
        for state in self.states() {
            let _ = fs::remove_dir_all(&state.folder);
        }
    }

    /// The hash of a large file that seldom changes, the compiler's or a
    /// macro crate's, kept for as long as the file is the same.
    pub fn hash_of(&self, path: &Path) -> io::Result<u128> {
        self.known(HASH, path, |file| Ok(hash_file(file)?.1))
    }

    /// The hash of what a linker takes from the library at `path`: all but an
    /// archive's metadata, and its index, which follows from the rest.
    pub fn code_of(&self, path: &Path) -> io::Result<u128> {
        self.known(CODE, path, |mut file| {
            if let Ok(extent) = Extent::open(path)
                && let Some(end) = extent.member_end
            {
                file.seek(SeekFrom::Start(end))?;
            }
            Ok(hash_file(file)?.1)
        })
    }

    /// What `find` gives for the file at `path`, which is asked once for as
    /// long as the file is the same.
    fn known(
        &self,
        kind: &str,
        path: &Path,
        find: impl Fn(File) -> io::Result<u128>,
    ) -> io::Result<u128> {
        let stat = Stat::of(&fs::metadata(path)?);
        let known = hash(&[path.as_os_str().as_encoded_bytes()]);
        let known = self.root.join(format!("{kind}{known:032x}"));
        let mut seen = stat_bytes(&stat);
        if let Ok(bytes) = fs::read(&known)
            && let Some(found) = bytes.strip_prefix(seen.as_slice())
            && let Ok(&found) = found.try_into()
        {
            return Ok(u128::from_le_bytes(found));
        }
        let found = find(File::open(path)?)?;
        seen.extend_from_slice(&found.to_le_bytes());
        // Without it the file is read again.
        let _ = fs::create_dir_all(&self.root);
        let _ = replace(&known, |new| fs::write(new, &seen));
        Ok(found)
    }

    /// Notes that the file at `path`, which was `before`, is `now` without a
    /// change to its bytes: what is kept of them still holds.
    pub fn carry(&self, path: &Path, (before, now): (&Stat, &Stat)) {
        let named = hash(&[path.as_os_str().as_encoded_bytes()]);
        for kind in [HASH, CODE] {
            let kept = self.root.join(format!("{kind}{named:032x}"));
            if let Ok(bytes) = fs::read(&kept)
                && let Some(found) = bytes.strip_prefix(stat_bytes(before).as_slice())
            {
                let bytes = [&stat_bytes(now), found].concat();
                let _ = replace(&kept, |new| fs::write(new, &bytes));
            }
        }
    }

    /// The note about the link of `output`.
    pub fn link(&self, output: &Path) -> Option<Note> {
        Note::read(&fs::read(self.beside_states(LINK, output)).ok()?).ok()
    }

    /// The file that the note is about.
    pub fn linked(&self, output: &Path) -> PathBuf {
        self.beside_states(LINKED, output)
    }

    /// Gives `output` its second name.
    pub fn second_name(&self, output: &Path) -> Option<PathBuf> {
        let _ = fs::create_dir_all(&self.folder);
        let name = self.linked(output);
        fs::hard_link(output, &name).ok()?;
        Some(name)
    }

    /// Puts the file back at `output` with the current time, which `note`
    /// then has too.
    pub fn put_link(&self, output: &Path, note: &mut Note) -> io::Result<()> {
        // Dropped, it removes the name that is left if the output is this
        // file already.
        let staged = Staged {
            from: beside(output),
            to: output.to_owned(),
            stats: Default::default(),
        };
        fs::hard_link(self.linked(output), &staged.from)?;
        let file = File::open(&staged.from)?;
        file.set_modified(SystemTime::now())?;
        let before = std::mem::replace(&mut note.output, Stat::of(&file.metadata()?));
        self.keep_link(output, note)?;
        staged.place()?;
        self.carry(output, (&before, &note.output));
        Ok(())
    }

    pub fn keep_link(&self, output: &Path, note: &Note) -> io::Result<()> {
        let bytes = (note.write()).ok_or_else(|| io::Error::other("a path is not Unicode"))?;
        let path = self.beside_states(LINK, output);
        replace(&path, |new| fs::write(new, &bytes))
    }

    pub fn forget_link(&self, output: &Path) {
        for kind in [LINK, LINKED] {
            let _ = fs::remove_file(self.beside_states(kind, output));
        }
    }

    fn beside_states(&self, kind: &str, output: &Path) -> PathBuf {
        let mut name = OsString::from(kind);
        name.push(output.file_name().unwrap_or_default());
        self.folder.join(name)
    }
}

/// Whether nothing has changed the file or folder at `path` for `time`.
fn older(path: &Path, time: Duration) -> bool {
    let modified = fs::metadata(path).and_then(|about| about.modified()).ok();
    modified.and_then(|at| SystemTime::now().duration_since(at).ok()) > Some(time)
}

/// Removes the units below the incremental folder `root` that were not used
/// for `time`, and leaves what another compiler has there.
pub fn prune(root: &Path, time: Duration) {
    let ours = |unit: &Path| {
        let entries = fs::read_dir(unit).into_iter().flatten().flatten();
        let mut names = entries.map(|entry| entry.file_name()).peekable();
        names.peek().is_some()
            && names.all(|name| {
                let name = name.to_string_lossy();
                let own = ["state-", LINK, LINKED]
                    .iter()
                    .any(|own| name.starts_with(own));
                own || name.ends_with(".new") || name == "differs"
            })
    };
    for entry in fs::read_dir(root).into_iter().flatten().flatten() {
        let path = entry.path();
        if !older(&path, time) {
            continue;
        }
        if path.is_dir() && ours(&path) {
            let _ = fs::remove_dir_all(&path);
            continue;
        }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_file() && [HASH, CODE].iter().any(|own| name.starts_with(own)) {
            let _ = fs::remove_file(&path);
        }
    }
}

impl State {
    pub fn record(&self) -> Result<Record, String> {
        let bytes = fs::read(self.folder.join(RECORD)).map_err(|error| error.to_string())?;
        Record::read(&bytes).map_err(|error| error.0.to_owned())
    }

    /// What the files of its record were, as far as that is known.
    pub fn marks(&self) -> Marks {
        let bytes = fs::read(self.folder.join(MARKS)).ok();
        let marks = bytes.and_then(|bytes| Marks::read(&bytes).ok());
        marks.unwrap_or_default()
    }

    pub fn keep_marks(&self, marks: &Marks) {
        write_marks(&self.folder, marks);
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    /// The bytes of file `name`, if they are as they were.
    pub fn read(&self, name: &str, (length, expected): (u64, u128)) -> Option<Vec<u8>> {
        let bytes = fs::read(self.path(name)).ok()?;
        (bytes.len() as u64 == length && hash(&[&bytes]) == expected).then_some(bytes)
    }

    /// Whether file `name` is as it was. A file that nothing wrote to since
    /// is not read again.
    fn is_whole(&self, name: &str, extent: (u64, u128)) -> io::Result<bool> {
        let file = File::open(self.path(name))?;
        let now = Stat::of(&file.metadata()?);
        let seen = fs::read(self.path(&format!("{name}.{SEEN}")));
        if seen.is_ok_and(|seen| seen == stat_bytes(&now)) {
            return Ok(now.length == extent.0);
        }
        Ok(hash_file(file)? == extent)
    }

    /// Puts file `name`, if it is as it was, beside `to` and gives it the
    /// current time.
    pub fn stage(&self, name: &str, extent: (u64, u128), to: &Path) -> Option<Staged> {
        if !self.is_whole(name, extent).ok()? {
            return None;
        }
        // Dropped, it removes what is not placed.
        let mut staged = Staged {
            from: beside(to),
            to: to.to_owned(),
            stats: Default::default(),
        };
        let mut fill = || {
            let stored = self.path(name);
            let before = Stat::of(&fs::metadata(&stored)?);
            share(&stored, &staged.from)?;
            let file = File::open(&staged.from)?;
            file.set_modified(SystemTime::now())?;
            staged.stats = (before, Stat::of(&file.metadata()?));
            // A copy leaves the stored file as it was.
            see(&self.folder, name, &File::open(stored)?)
        };
        fill().ok()?;
        Some(staged)
    }
}

impl Staged {
    /// Renames the file to its output.
    pub fn place(&self) -> io::Result<()> {
        fs::rename(&self.from, &self.to)
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        // It is gone once it is placed.
        let _ = fs::remove_file(&self.from);
    }
}

/// Without them the files are read again.
fn write_marks(folder: &Path, marks: &Marks) {
    if let Some(bytes) = marks.write() {
        let _ = fs::write(folder.join(MARKS), bytes);
    }
}

fn stat_bytes(stat: &Stat) -> Vec<u8> {
    let mut w = Writer::default();
    record::stat(&mut w, stat);
    w.buf
}

/// Notes what `file`, which is `name` in `folder` and has its hash, is now.
fn see(folder: &Path, name: &str, file: &File) -> io::Result<()> {
    let seen = stat_bytes(&Stat::of(&file.metadata()?));
    fs::write(folder.join(format!("{name}.{SEEN}")), seen)
}

/// Gives the file at `from` a second name, or copies it where a file system
/// has no such names.
fn share(from: &Path, to: &Path) -> io::Result<()> {
    share_by(|from, to| fs::hard_link(from, to), from, to)
}

fn share_by(
    link: impl Fn(&Path, &Path) -> io::Result<()>,
    from: &Path,
    to: &Path,
) -> io::Result<()> {
    let _ = fs::remove_file(to);
    link(from, to).or_else(|_| fs::copy(from, to).map(drop))
}

/// The name under which a process writes a new file for `path`.
fn beside(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".urustc-{}", platform::process()));
    PathBuf::from(name)
}

/// Replaces the file at `path` with a new one that `fill` writes: a file that
/// is stored under another name too does not change. A device or a symbolic
/// link stays what it is.
pub fn replace(path: &Path, fill: impl Fn(&Path) -> io::Result<()>) -> io::Result<()> {
    if fs::symlink_metadata(path).is_ok_and(|found| !found.is_file()) {
        return fill(path);
    }
    let new = beside(path);
    if fill(&new).and_then(|()| fs::rename(&new, path)).is_ok() {
        return Ok(());
    }
    // The folder may take no new file, or the file itself says what is wrong.
    let _ = fs::remove_file(&new);
    fill(path)
}

#[cfg(test)]
mod tests {
    use super::super::record::{Output, tests::sample};
    use super::*;
    use crate::rust::options::Emit;

    /// A new folder that is removed at the end of its test.
    struct Folder(PathBuf);

    impl Folder {
        fn new(test: &str) -> Folder {
            let name = format!("urustc-store-{test}-{}", std::process::id());
            let path = std::env::temp_dir().join(name);
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("a folder for the test");
            Folder(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const NAME: &str = "0.link";

    /// Keeps a state whose one output has `bytes`.
    fn keep(store: &Store, output: &Path, bytes: &[u8]) -> (u64, u128) {
        replace(output, |new| fs::write(new, bytes)).expect("an output");
        let extent = (bytes.len() as u64, hash(&[bytes]));
        let record = sample(vec![Output {
            path: output.to_owned(),
            emit: Emit::Link,
            length: extent.0,
            hash: extent.1,
        }]);
        let files = [(NAME.to_owned(), Content::File(output))];
        store.keep(&record, &files).expect("a state");
        extent
    }

    #[test]
    fn the_current_state_and_the_one_before_are_kept() {
        let folder = Folder::new("kept");
        let output = folder.0.join("out");
        let store = Store::new(&folder.0, "unit");
        let [_, second, third] = [b"1", b"2", b"3"].map(|bytes| keep(&store, &output, bytes));
        let states = store.states();
        assert_eq!(states.len(), 2);
        assert!(states[0].read(NAME, third).is_some());
        assert!(states[1].read(NAME, second).is_some());
        // The older one is used again, and is the newest then.
        store.renew(&states[1]);
        assert!(store.states()[0].read(NAME, second).is_some());
        keep(&store, &output, b"4");
        assert!(store.states()[1].read(NAME, second).is_some());
    }

    #[test]
    fn a_new_output_does_not_change_a_stored_one() {
        let folder = Folder::new("shared");
        let output = folder.0.join("out");
        let store = Store::new(&folder.0, "unit");
        let extent = keep(&store, &output, b"first");
        replace(&output, |new| fs::write(new, b"other")).expect("an output");
        let state = &store.states()[0];
        let staged = state.stage(NAME, extent, &output).expect("a whole file");
        assert_eq!(fs::read(&output).expect("the output"), b"other");
        staged.place().expect("the output's place");
        drop(staged);
        assert_eq!(fs::read(&output).expect("the output"), b"first");
        assert_eq!(fs::read_dir(&folder.0).expect("the folder").count(), 2);
    }

    #[test]
    fn a_file_that_is_put_back_is_new() {
        let folder = Folder::new("time");
        let output = folder.0.join("out");
        let store = Store::new(&folder.0, "unit");
        let extent = keep(&store, &output, b"first");
        let old = SystemTime::now() - Duration::from_secs(3600);
        let file = File::open(&output).expect("the output");
        file.set_modified(old).expect("an older time");
        let staged = store.states()[0].stage(NAME, extent, &output);
        staged.expect("a whole file").place().expect("the place");
        let about = fs::metadata(&output).expect("the output");
        let age = SystemTime::now().duration_since(about.modified().expect("a time"));
        assert!(age.is_ok_and(|age| age < Duration::from_secs(60)));
    }

    #[test]
    fn a_damaged_or_missing_file_is_not_used() {
        let folder = Folder::new("damaged");
        let output = folder.0.join("out");
        let store = Store::new(&folder.0, "unit");
        let extent = keep(&store, &output, b"first");
        let state = &store.states()[0];
        for damage in [&b"firsT"[..], b"firs", b""] {
            fs::write(state.path(NAME), damage).expect("the stored file");
            assert!(state.stage(NAME, extent, &output).is_none());
        }
        fs::remove_file(state.path(NAME)).expect("the stored file");
        assert!(state.stage(NAME, extent, &output).is_none());
        fs::write(state.path(RECORD), b"urcunit").expect("the record");
        assert!(state.record().is_err());
    }

    #[test]
    fn a_folder_that_a_killed_compiler_left_is_no_state() {
        let folder = Folder::new("killed");
        let output = folder.0.join("out");
        let store = Store::new(&folder.0, "unit");
        let [young, old] = ["1.new", "2.new"].map(|name| store.folder.join(name));
        for left in [&young, &old] {
            fs::create_dir_all(left).expect("a folder");
            fs::write(left.join(NAME), b"par").expect("a part");
        }
        assert!(store.states().is_empty());
        let time = SystemTime::now() - 2 * ABANDONED;
        let about = File::open(&old).expect("a folder");
        about.set_modified(time).expect("an older time");
        keep(&store, &output, b"first");
        // The other may belong to a compiler that is still at work.
        assert!(young.is_dir() && !old.exists());
        assert_eq!(store.states().len(), 1);
    }

    #[test]
    fn no_state_is_used_after_a_wrong_one() {
        let folder = Folder::new("wrong");
        let output = folder.0.join("out");
        let store = Store::new(&folder.0, "unit");
        keep(&store, &output, b"first");
        keep(&store, &output, b"second");
        let kept = store.quarantine(&store.states()[0], &[]).expect("copies");
        store.forget();
        assert!(store.states().is_empty());
        assert_eq!(
            fs::read(kept.join("stored").join(NAME)).expect("a copy"),
            b"second"
        );
    }

    #[test]
    fn writers_at_once_each_leave_a_whole_state() {
        let folder = Folder::new("writers");
        let store = Store::new(&folder.0, "unit");
        let record = sample(Vec::new());
        // As two compilers would, each renames a folder of its own.
        std::thread::scope(|scope| {
            for writer in 0..4 {
                let (store, record) = (&store, &record);
                scope.spawn(move || {
                    for round in 0..8 {
                        let new = store.folder.join(format!("{writer}-{round}.new"));
                        fs::create_dir_all(&new).expect("a folder");
                        let bytes = record.write().expect("Unicode paths");
                        fs::write(new.join(RECORD), bytes).expect("a record");
                        store.publish(&new).expect("a number of its own");
                    }
                });
            }
        });
        let states = store.states();
        assert_eq!(states.len(), 32);
        assert!(states.iter().all(|state| state.record().is_ok()));
    }

    #[test]
    fn a_file_is_copied_where_it_cannot_have_two_names() {
        let folder = Folder::new("copied");
        let (from, to) = (folder.0.join("from"), folder.0.join("to"));
        fs::write(&from, b"first").expect("a file");
        fs::write(&to, b"before").expect("a file");
        let none = |_: &Path, _: &Path| Err(io::ErrorKind::Unsupported.into());
        share_by(none, &from, &to).expect("a copy");
        fs::write(&from, b"other").expect("the file");
        assert_eq!(fs::read(&to).expect("the copy"), b"first");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_stays_a_link() {
        let folder = Folder::new("link");
        let (link, target) = (folder.0.join("link"), folder.0.join("target"));
        fs::write(&target, b"old").expect("a file");
        std::os::unix::fs::symlink(&target, &link).expect("a link");
        replace(&link, |new| fs::write(new, b"new")).expect("the file");
        assert_eq!(fs::read(&target).expect("the file"), b"new");
        assert!(link.is_symlink());
    }

    #[test]
    fn units_that_nobody_uses_are_removed() {
        let folder = Folder::new("unused");
        let output = folder.0.join("out");
        let (used, unused) = (
            Store::new(&folder.0, "used"),
            Store::new(&folder.0, "unused"),
        );
        for store in [&used, &unused] {
            keep(store, &output, b"first");
        }
        // Another compiler's, as old as the unit.
        let other = folder.0.join("other-1a2b");
        fs::create_dir_all(other.join("s-1")).expect("a folder");
        let day = Duration::from_secs(24 * 3600);
        for path in [&used.folder, &unused.folder, &other] {
            let folder = File::open(path).expect("a folder");
            folder
                .set_modified(SystemTime::now() - 2 * day)
                .expect("an older time");
        }
        used.renew(&used.states()[0]);
        prune(&folder.0, day);
        assert!(used.folder.is_dir() && other.is_dir() && output.is_file());
        assert!(!unused.folder.exists());
    }

    #[test]
    fn a_hash_goes_with_a_file_that_is_put_back() {
        let folder = Folder::new("carried");
        let output = folder.0.join("out");
        let store = Store::new(&folder.0, "unit");
        let extent = keep(&store, &output, b"first");
        let first = store.code_of(&output).expect("a hash");
        // A hash that no file has shows whether it is asked for again.
        let note = |entry: fs::DirEntry| {
            let name = entry.file_name();
            (name.to_string_lossy().starts_with(CODE)).then(|| entry.path())
        };
        let entries = fs::read_dir(&folder.0).expect("the folder").flatten();
        let notes: Vec<PathBuf> = entries.filter_map(note).collect();
        let [note] = notes.as_slice() else {
            panic!("one note: {notes:?}");
        };
        let mut bytes = fs::read(note).expect("the note");
        let end = bytes.len() - 16;
        bytes[end..].fill(7);
        fs::write(note, bytes).expect("the note");
        let mark = u128::from_le_bytes([7; 16]);
        assert_eq!(store.code_of(&output).expect("a hash"), mark);
        let state = &store.states()[0];
        let staged = state.stage(NAME, extent, &output).expect("a whole file");
        staged.place().expect("the output's place");
        store.carry(&output, (&staged.stats.0, &staged.stats.1));
        assert_eq!(store.code_of(&output).expect("a hash"), mark);
        // Another file at the same place is asked for its own.
        replace(&output, |new| fs::write(new, b"first")).expect("an output");
        store.carry(&output, (&staged.stats.0, &staged.stats.1));
        assert_eq!(store.code_of(&output).expect("a hash"), first);
    }

    #[test]
    fn a_hash_is_kept_while_its_file_is_the_same() {
        let folder = Folder::new("hash");
        let store = Store::new(&folder.0, "unit");
        let file = folder.0.join("tool");
        fs::write(&file, b"first").expect("a file");
        let first = store.hash_of(&file).expect("a hash");
        assert_eq!(store.hash_of(&file).expect("a hash"), first);
        fs::write(&file, b"second").expect("a file");
        assert_ne!(store.hash_of(&file).expect("a hash"), first);
    }
}
