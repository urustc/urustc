//! What a crate says of some of its published declarations, by ordinal:
//! the stability section, the legacy const section and the places
//! section. Every client reads the first two, so a policy many
//! declarations share is stored and read once and no row owns an
//! allocation; the third is read when a declaration's path is printed.

use super::wire::{Malformed, Reader, WResult, Writer};
use super::{Artifact, DeclKind, section, word};
use crate::names::FxMap;
use crate::sysroot::stability::Unstable;

/// Rows in increasing ordinal order.
type Rows = Vec<(u32, u32)>;

/// The stability section (PA31): the library features the crate defines,
/// its distinct policies, then the ordinal and policy of each unstable
/// declaration and of each const-unstable function and trait (PA46).
#[derive(Debug, Default)]
pub struct Stability {
    pub features: Vec<String>,
    policies: Vec<Unstable>,
    used: Rows,
    constant: Rows,
}

impl Stability {
    /// The policy of uses of declaration `ordinal`.
    pub fn used(&self, ordinal: u32) -> Option<&Unstable> {
        at(&self.used, ordinal).map(|policy| &self.policies[policy as usize])
    }

    /// The policy of const calls of function, or of members of trait,
    /// `ordinal`.
    pub fn constant(&self, ordinal: u32) -> Option<&Unstable> {
        at(&self.constant, ordinal).map(|policy| &self.policies[policy as usize])
    }

    /// Each unstable declaration's ordinal and policy.
    pub fn unstable(&self) -> impl Iterator<Item = (u32, &Unstable)> {
        (self.used.iter()).map(|&(ordinal, policy)| (ordinal, &self.policies[policy as usize]))
    }

    pub fn has_unstable(&self) -> bool {
        !self.used.is_empty()
    }

    /// Writes the section of `features` and the policies of `used` and
    /// `constant`, each in increasing ordinal order.
    pub fn write<'a>(
        features: &[String],
        [used, constant]: [Vec<(u32, &'a Unstable)>; 2],
        w: &mut Writer,
    ) {
        w.u32(features.len() as u32);
        features.iter().for_each(|feature| w.str(feature));
        let mut ids: FxMap<&'a Unstable, u32> = FxMap::default();
        let mut policies: Vec<&Unstable> = Vec::new();
        let mut number = |rows: Vec<(u32, &'a Unstable)>| -> Rows {
            let id = |policy| {
                *ids.entry(policy).or_insert_with(|| {
                    policies.push(policy);
                    policies.len() as u32 - 1
                })
            };
            let mut id = id;
            (rows.into_iter())
                .map(|(ordinal, policy)| (ordinal, id(policy)))
                .collect()
        };
        let tables = [number(used), number(constant)];
        w.u32(policies.len() as u32);
        for policy in policies {
            w.str(&policy.feature);
            for name in [&policy.implied_by, &policy.old_name] {
                w.u8(u8::from(name.is_some()));
                name.iter().for_each(|name| w.str(name));
            }
        }
        for rows in tables {
            w.u32(rows.len() as u32);
            for (ordinal, policy) in rows {
                w.u32(ordinal);
                w.u32(policy);
            }
        }
    }

    /// Reads the section of a crate of `decls` declarations.
    pub fn read(r: &mut Reader<'_>, decls: u32) -> WResult<Stability> {
        let n = r.count(4)?;
        let features = (0..n).map(|_| r.str().map(str::to_owned));
        let features = features.collect::<WResult<_>>()?;
        let n = r.count(6)?;
        let policies = (0..n).map(|_| read_policy(r)).collect::<WResult<_>>()?;
        let mut rows = || -> WResult<Rows> {
            let rows = read_rows(r)?;
            match rows.iter().all(|&(ordinal, at)| ordinal < decls && at < n) {
                true => Ok(rows),
                false => Err(BAD_STABILITY),
            }
        };
        Ok(Stability {
            features,
            policies,
            used: rows()?,
            constant: rows()?,
        })
    }
}

const BAD_STABILITY: Malformed = Malformed("invalid metadata stability record");
const BAD_LEGACY: Malformed = Malformed("invalid metadata legacy const function");

fn read_policy(r: &mut Reader<'_>) -> WResult<Unstable> {
    let feature = r.str()?.to_owned();
    let mut name = || -> WResult<Option<String>> {
        Ok(match r.bool()? {
            true => Some(r.str()?.to_owned()),
            false => None,
        })
    };
    Ok(Unstable {
        feature,
        implied_by: name()?,
        old_name: name()?,
    })
}

/// Counted rows, whose ordinals must increase.
fn read_rows(r: &mut Reader<'_>) -> WResult<Rows> {
    let n = r.count(8)? as usize;
    let mut rows = Rows::with_capacity(n);
    for row in r.take(8 * n)?.as_chunks::<8>().0 {
        let word = |at: usize| u32::from_le_bytes([row[at], row[at + 1], row[at + 2], row[at + 3]]);
        rows.push((word(0), word(4)));
    }
    match rows.windows(2).all(|pair| pair[0].0 < pair[1].0) {
        true => Ok(rows),
        false => Err(Malformed("unordered metadata rows")),
    }
}

/// The second word of `ordinal`'s row.
fn at(rows: &[(u32, u32)], ordinal: u32) -> Option<u32> {
    let at = rows.binary_search_by_key(&ordinal, |row| row.0).ok()?;
    Some(rows[at].1)
}

/// The legacy const section (version 30, [`crate::lints::legacy`]): each
/// legacy const function's ordinal and where its positions end among
/// all, then the positions.
#[derive(Debug, Default)]
pub struct Legacy {
    ends: Rows,
    positions: Vec<u32>,
}

impl Legacy {
    /// The positions of function `ordinal`'s const arguments among its
    /// calls' operands.
    pub fn positions(&self, ordinal: u32) -> Option<&[u32]> {
        let at = (self.ends).binary_search_by_key(&ordinal, |row| row.0);
        let at = at.ok()?;
        let start = at.checked_sub(1).map_or(0, |before| self.ends[before].1);
        Some(&self.positions[start as usize..self.ends[at].1 as usize])
    }

    /// Writes the section of `functions`, in increasing ordinal order.
    pub fn write(functions: &[(u32, &[u32])], w: &mut Writer) {
        w.u32(functions.len() as u32);
        let mut end = 0;
        for (ordinal, positions) in functions {
            end += positions.len() as u32;
            w.u32(*ordinal);
            w.u32(end);
        }
        w.u32(end);
        let positions = functions.iter().flat_map(|f| f.1);
        positions.for_each(|&position| w.u32(position));
    }

    pub fn read(r: &mut Reader<'_>, artifact: &Artifact) -> WResult<Legacy> {
        let ends = read_rows(r)?;
        let n = r.count(4)?;
        let positions = (0..n).map(|_| r.u32()).collect::<WResult<_>>()?;
        let mut start = 0;
        for &(ordinal, end) in &ends {
            let head = artifact.head_at(ordinal);
            if end <= start || head.is_none_or(|head| head.kind != DeclKind::Function) {
                return Err(BAD_LEGACY);
            }
            start = end;
        }
        match start == n {
            true => Ok(Legacy { ends, positions }),
            false => Err(BAD_LEGACY),
        }
    }
}

/// Where a declaration is written: in a published module (or
/// [`super::ROOT`]), or where no module's path says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Within {
    Module(u32),
    Named(u32),
}

/// The places section (PA46): the ordinal and the path, one of a shared
/// list, of each declaration that is not written directly in its head's
/// module but in one the crate does not publish or in a function's
/// body. An impl's member is where its impl is.
#[derive(Debug, Default)]
pub struct Places {
    rows: Rows,
    ends: Vec<u32>,
    text: String,
}

impl Places {
    /// The number of a further path.
    pub fn path(&mut self, path: &str) -> u32 {
        self.text.push_str(path);
        self.ends.push(self.text.len() as u32);
        self.ends.len() as u32 - 1
    }

    /// Declaration `ordinal`, after every earlier one, is in path `path`.
    pub fn push(&mut self, ordinal: u32, path: u32) {
        self.rows.push((ordinal, path));
    }

    pub fn write(&self, w: &mut Writer) {
        w.u32(self.rows.len() as u32);
        w.u32(self.ends.len() as u32);
        for &(ordinal, path) in &self.rows {
            w.u32(ordinal);
            w.u32(path);
        }
        self.ends.iter().for_each(|&end| w.u32(end));
        w.buf.extend_from_slice(self.text.as_bytes());
    }
}

const BAD_PLACE: Malformed = Malformed("invalid metadata place");

impl Artifact {
    /// Where declaration `ordinal` is written.
    pub fn within(&self, ordinal: u32) -> Within {
        let places = self.section(section::PLACES);
        let row = |at: usize| word(places, 8 + 8 * at);
        let (mut low, mut high) = (0, word(places, 0).unwrap_or(0) as usize);
        while low < high {
            let middle = low.midpoint(high);
            match row(middle).unwrap_or_else(|| super::refuse(BAD_PLACE)) {
                found if found < ordinal => low = middle + 1,
                found if found > ordinal => high = middle,
                _ => match word(places, 12 + 8 * middle) {
                    Some(path) => return Within::Named(path),
                    None => super::refuse(BAD_PLACE),
                },
            }
        }
        Within::Module(self.head(ordinal).parent)
    }

    /// Path `path` of the places section.
    pub fn place(&self, path: u32) -> &str {
        let places = self.section(section::PLACES);
        let found = || {
            let (rows, paths) = (word(places, 0)? as usize, word(places, 4)? as usize);
            let ends = 8 + 8 * rows;
            let end = |at: usize| word(places, ends + 4 * at);
            let start = match (path as usize).checked_sub(1) {
                Some(before) => end(before)?,
                None => 0,
            };
            let text = places.get(ends + 4 * paths..)?;
            let own = text.get(start as usize..end(path as usize)? as usize)?;
            std::str::from_utf8(own).ok()
        };
        found().unwrap_or_else(|| super::refuse(BAD_PLACE))
    }
}

#[cfg(test)]
mod tests {
    use super::{Reader, Stability, Unstable, Writer};

    #[test]
    fn shared_policies_read_back() {
        let policy = |feature: &str, old: Option<&str>| Unstable {
            feature: feature.into(),
            implied_by: None,
            old_name: old.map(str::to_owned),
        };
        let (a, b) = (policy("a", None), policy("b", Some("was_b")));
        let mut w = Writer::default();
        let tables = [vec![(1, &a), (4, &b), (6, &a)], vec![(4, &a)]];
        Stability::write(&["f".into()], tables, &mut w);
        let read = Stability::read(&mut Reader::new(&w.buf, 0), 7).expect("a section");
        assert_eq!((read.features.len(), read.policies.len()), (1, 2));
        assert_eq!([read.used(6), read.used(4)], [Some(&a), Some(&b)]);
        assert_eq!([read.used(5), read.constant(4)], [None, Some(&a)]);
        assert!(Stability::read(&mut Reader::new(&w.buf, 0), 6).is_err());
    }
}
