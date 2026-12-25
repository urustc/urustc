//! What a unit read, asked and wrote: a state fits as long as every line of
//! it still holds.

use std::path::{Path, PathBuf};

use urc_frontend_rust::metadata::asked::{Asked, Walk};
use urc_frontend_rust::metadata::extent::Stat;
use urc_frontend_rust::metadata::link::Link;
use urc_frontend_rust::metadata::pack::hash;
use urc_frontend_rust::metadata::wire::{Malformed, Reader, WResult, Writer};
use urc_frontend_rust::metadata::{Build, Identity};

use super::super::files::{Trace, Value};
use super::super::options::Emit;
use super::macros::Look;

/// The first bytes of a record. The last one is the format's version.
const MAGIC: &[u8; 8] = b"urcunit\x02";

const DAMAGED: Malformed = Malformed("a damaged record");

/// One crate of a unit's graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Used {
    pub path: PathBuf,
    /// What the file was when it was read.
    pub stat: Stat,
    pub identity: Identity,
    pub build: Build,
    /// The hash of a macro crate's file, if the unit ran it.
    pub program: Option<u128>,
}

/// What a unit wrote to standard error and to files, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Text(String),
    /// An output but for what is linked.
    Output(Output),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub path: PathBuf,
    pub emit: Emit,
    pub length: u64,
    pub hash: u128,
}

/// What a link of the unit needs.
#[derive(Clone, Debug, PartialEq)]
pub struct Linkable {
    pub contract: Link,
    /// The lengths and hashes of its object and its interface.
    pub object: (u64, u128),
    pub interface: (u64, u128),
}

#[derive(Clone, Debug)]
pub struct Record {
    /// The hash of the compiler's file.
    pub compiler: u128,
    /// The options, the working folder and the toolchain's libraries.
    pub command: String,
    pub trace: Trace,
    pub crates: Vec<Used>,
    pub asked: Asked,
    pub events: Vec<Event>,
    /// How many of its messages are warnings, and the options that drew them.
    pub warnings: u32,
    pub rendering: String,
    pub link: Option<Linkable>,
}

impl Record {
    pub fn outputs(&self) -> impl Iterator<Item = &Output> {
        self.events.iter().filter_map(|event| match event {
            Event::Output(output) => Some(output),
            Event::Text(_) => None,
        })
    }

    pub fn has_messages(&self) -> bool {
        self.events
            .iter()
            .any(|event| matches!(event, Event::Text(_)))
    }

    /// Tells how a unit is linked from all other ways: its command line, its
    /// contract, and its crates, which are of `builds` now. Nothing for a
    /// unit without a link.
    pub fn key(&self, builds: &[Build]) -> Option<u128> {
        let link = self.link.as_ref()?;
        let mut w = Writer::default();
        wide(&mut w, self.compiler);
        w.str(&self.command);
        for (used, &build) in self.crates.iter().zip(builds) {
            path(&mut w, &used.path)?;
            wide(&mut w, used.identity.interface);
            wide(&mut w, build);
        }
        link.contract.write(&mut w);
        Some(hash(&[&w.buf]))
    }

    /// The record's bytes, or nothing when a path in it is not Unicode.
    pub fn write(&self) -> Option<Vec<u8>> {
        let mut w = Writer::default();
        w.buf.extend_from_slice(MAGIC);
        wide(&mut w, self.compiler);
        w.str(&self.command);
        self.trace.write(&mut w)?;
        w.u32(self.crates.len() as u32);
        for used in &self.crates {
            path(&mut w, &used.path)?;
            stat(&mut w, &used.stat);
            w.str(&used.identity.name);
            w.str(&used.identity.disambiguator);
            wide(&mut w, used.identity.interface);
            wide(&mut w, used.build);
            w.u8(u8::from(used.program.is_some()));
            wide(&mut w, used.program.unwrap_or(0));
        }
        write_asked(&mut w, &self.asked);
        w.u32(self.events.len() as u32);
        for event in &self.events {
            match event {
                Event::Text(text) => {
                    w.u8(0);
                    w.str(text);
                }
                Event::Output(output) => {
                    w.u8(1);
                    path(&mut w, &output.path)?;
                    w.str(output.emit.name());
                    extent(&mut w, (output.length, output.hash));
                }
            }
        }
        w.u32(self.warnings);
        w.str(&self.rendering);
        w.u8(u8::from(self.link.is_some()));
        if let Some(link) = &self.link {
            extent(&mut w, link.object);
            extent(&mut w, link.interface);
            link.contract.write_section(&mut w, true);
        }
        let end = hash(&[&w.buf]);
        wide(&mut w, end);
        Some(w.buf)
    }

    pub fn read(bytes: &[u8]) -> WResult<Record> {
        let (stated, end) = bytes.split_last_chunk::<16>().ok_or(DAMAGED)?;
        if hash(&[stated]) != u128::from_le_bytes(*end) {
            return Err(DAMAGED);
        }
        let r = &mut Reader::new(stated, 0);
        if r.take(MAGIC.len())? != MAGIC {
            return Err(DAMAGED);
        }
        let record = Record {
            compiler: read_wide(r)?,
            command: r.str()?.to_owned(),
            trace: Trace::read(r)?,
            crates: {
                let n = r.count(8)?;
                r.list(n, |r| {
                    Ok(Used {
                        path: r.str()?.into(),
                        stat: read_stat(r)?,
                        identity: Identity {
                            name: r.str()?.to_owned(),
                            disambiguator: r.str()?.to_owned(),
                            interface: read_wide(r)?,
                        },
                        build: read_wide(r)?,
                        program: {
                            let (has, program) = (r.bool()?, read_wide(r)?);
                            has.then_some(program)
                        },
                    })
                })?
            },
            asked: read_asked(r)?,
            events: {
                let n = r.count(1)?;
                r.list(n, |r| {
                    Ok(match r.u8()? {
                        0 => Event::Text(r.str()?.to_owned()),
                        _ => {
                            let path = r.str()?.into();
                            let emit = Emit::parse(r.str()?).ok_or(DAMAGED)?;
                            let (length, hash) = read_extent(r)?;
                            Event::Output(Output {
                                path,
                                emit,
                                length,
                                hash,
                            })
                        }
                    })
                })?
            },
            warnings: r.u32()?,
            rendering: r.str()?.to_owned(),
            link: match r.bool()? {
                true => Some(Linkable {
                    object: read_extent(r)?,
                    interface: read_extent(r)?,
                    contract: Link::read(r)?,
                }),
                false => None,
            },
        };
        match r.is_done() {
            true => Ok(record),
            false => Err(DAMAGED),
        }
    }
}

pub fn wide(w: &mut Writer, value: u128) {
    w.u64(value as u64);
    w.u64((value >> 64) as u64);
}

pub fn read_wide(r: &mut Reader<'_>) -> WResult<u128> {
    Ok(u128::from(r.u64()?) | u128::from(r.u64()?) << 64)
}

pub fn path(w: &mut Writer, path: &Path) -> Option<()> {
    w.str(path.to_str()?);
    Some(())
}

fn extent(w: &mut Writer, (length, hash): (u64, u128)) {
    w.u64(length);
    wide(w, hash);
}

fn read_extent(r: &mut Reader<'_>) -> WResult<(u64, u128)> {
    Ok((r.u64()?, read_wide(r)?))
}

pub fn stat(w: &mut Writer, stat: &Stat) {
    w.u64(stat.length);
    wide(w, stat.modified);
    w.u64(stat.inode);
}

pub fn read_stat(r: &mut Reader<'_>) -> WResult<Stat> {
    Ok(Stat {
        length: r.u64()?,
        modified: read_wide(r)?,
        inode: r.u64()?,
    })
}

fn write_asked(w: &mut Writer, asked: &Asked) {
    w.u32(asked.sources.len() as u32);
    asked.sources.iter().for_each(|&c| w.u32(c));
    w.u32(asked.walks.len() as u32);
    for walk in &asked.walks {
        w.u64(walk.key);
        w.u32(walk.first);
        w.u32(walk.last << 1 | u32::from(walk.found));
    }
    w.u32(asked.lines.len() as u32);
    for lines in &asked.lines {
        w.u32(lines.len() as u32);
        for &(row, line) in lines {
            w.u32(row);
            w.u32(line);
        }
    }
    w.u32(asked.bodies.len() as u32);
    for bodies in &asked.bodies {
        w.u32(bodies.len() as u32);
        for &((ordinal, place), hash) in bodies {
            w.u32(ordinal);
            w.u32(place);
            w.u64(hash);
        }
    }
}

fn read_asked(r: &mut Reader<'_>) -> WResult<Asked> {
    let n = r.count(4)?;
    let sources = r.list(n, Reader::u32)?;
    let n = r.count(16)?;
    let walks = r.list(n, |r| {
        let (key, first, last) = (r.u64()?, r.u32()?, r.u32()?);
        Ok(Walk {
            key,
            first,
            last: last >> 1,
            found: last & 1 != 0,
        })
    })?;
    let n = r.count(4)?;
    let lines = r.list(n, |r| {
        let n = r.count(8)?;
        r.list(n, |r| Ok((r.u32()?, r.u32()?)))
    })?;
    let n = r.count(4)?;
    let bodies = r.list(n, |r| {
        let n = r.count(16)?;
        r.list(n, |r| Ok(((r.u32()?, r.u32()?), r.u64()?)))
    })?;
    Ok(Asked {
        sources,
        walks,
        lines,
        bodies,
    })
}

impl Trace {
    fn write(&self, w: &mut Writer) -> Option<()> {
        w.u32(self.files.len() as u32);
        for (file, hash) in &self.files {
            path(w, file)?;
            wide(w, *hash);
        }
        for paths in [&self.absent, &self.hosts] {
            w.u32(paths.len() as u32);
            paths.iter().try_for_each(|listed| path(w, listed))?;
        }
        w.u32(self.variables.len() as u32);
        for (name, value) in &self.variables {
            w.str(name);
            match value {
                Value::Absent => w.u8(0),
                Value::NotUnicode => w.u8(1),
                Value::Text(text) => {
                    w.u8(2);
                    w.str(text);
                }
            }
        }
        w.u32(self.looks.len() as u32);
        for ((look, place), answer) in &self.looks {
            w.u8(*look as u8);
            path(w, place)?;
            wide(w, *answer);
        }
        w.u8(u8::from(self.beyond.is_some()));
        w.str(self.beyond.as_deref().unwrap_or_default());
        Some(())
    }

    fn read(r: &mut Reader<'_>) -> WResult<Trace> {
        let n = r.count(20)?;
        let files = r.list(n, |r| Ok((PathBuf::from(r.str()?), read_wide(r)?)))?;
        let mut paths = || {
            let n = r.count(4)?;
            r.list(n, |r| Ok(PathBuf::from(r.str()?)))
        };
        let (absent, hosts) = (paths()?, paths()?);
        let n = r.count(5)?;
        let variables = r.list(n, |r| {
            let name = r.str()?.to_owned();
            let value = match r.u8()? {
                0 => Value::Absent,
                1 => Value::NotUnicode,
                _ => Value::Text(r.str()?.to_owned()),
            };
            Ok((name, value))
        })?;
        let n = r.count(21)?;
        let looks = r.list(n, |r| {
            let look = Look::ALL.get(usize::from(r.u8()?)).ok_or(DAMAGED)?;
            Ok(((*look, PathBuf::from(r.str()?)), read_wide(r)?))
        })?;
        let beyond = r.u8()? != 0;
        let what = r.str()?.to_owned();
        Ok(Trace {
            files,
            marks: Vec::new(),
            absent: absent.into_iter().collect(),
            variables: variables.into_iter().collect(),
            hosts: hosts.into_iter().collect(),
            looks: looks.into_iter().collect(),
            beyond: beyond.then_some(what),
        })
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A record with something in each part.
    pub fn sample(outputs: Vec<Output>) -> Record {
        let identity = |name: &str| Identity {
            name: name.to_owned(),
            disambiguator: "hosted".into(),
            interface: 1 << 90 | 5,
        };
        let used = |name: &str, program| Used {
            path: format!("/libs/{name}.rlib").into(),
            stat: Stat {
                length: 7,
                modified: 1 << 70,
                inode: 9,
            },
            identity: identity(name),
            build: u128::MAX - 3,
            program,
        };
        let mut trace = Trace {
            files: vec![("a.rs".into(), 11), ("b c.rs".into(), 12)],
            hosts: ["/libs/derive.so".into()].into(),
            ..Trace::default()
        };
        trace.absent.insert("a/mod.rs".into());
        trace.variables.insert("A".into(), Value::Absent);
        trace
            .variables
            .insert("B".into(), Value::Text("x\ny".into()));
        trace.variables.insert("OUT_DIR".into(), Value::NotUnicode);
        trace.looks.insert((Look::Link, "a/link".into()), 7);
        trace.beyond = Some("a macro that reads the clock".into());
        let mut events = vec![Event::Text("warning: é\n".into())];
        events.extend(outputs.into_iter().map(Event::Output));
        Record {
            compiler: 3,
            command: "Options { }".into(),
            trace,
            crates: vec![used("core", None), used("derive", Some(77))],
            asked: Asked {
                sources: vec![0, 1],
                walks: vec![Walk {
                    key: u64::MAX,
                    first: 0,
                    last: 1,
                    found: true,
                }],
                lines: vec![vec![], vec![(4, 100)]],
                bodies: vec![vec![((7, 0), 1 << 40), ((7, 2), 3)], vec![]],
            },
            events,
            warnings: 1,
            rendering: "Human".into(),
            link: Some(Linkable {
                contract: Link {
                    exports: vec!["main".into()],
                    uses: vec![1],
                    ..Link::default()
                },
                object: (4, 5),
                interface: (0, 6),
            }),
        }
    }

    #[test]
    fn a_record_is_read_as_it_was_written() {
        let output = Output {
            path: "o/libl.rlib".into(),
            emit: Emit::Link,
            length: 12,
            hash: 13,
        };
        let record = sample(vec![output]);
        let bytes = record.write().expect("Unicode paths");
        let read = Record::read(&bytes).expect("a whole record");
        assert_eq!(format!("{read:?}"), format!("{record:?}"));
    }

    #[test]
    fn a_damaged_record_is_refused() {
        let bytes = sample(Vec::new()).write().expect("Unicode paths");
        for at in 0..bytes.len() {
            assert!(Record::read(&bytes[..at]).is_err(), "cut at {at}");
            let mut changed = bytes.clone();
            changed[at] ^= 0x10;
            assert!(Record::read(&changed).is_err(), "changed at {at}");
        }
    }
}
