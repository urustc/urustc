//! The sorted tables of an artifact (version 39): what a client would
//! otherwise scan every declaration for. A provider writes them once; a
//! client finds a trait's or a head's impls, and a member's owner, by
//! bisection.

use super::wire::{Malformed, WResult};
use super::{Artifact, Decl, DeclKind, MemberRecord, TypeRecord, section, word};

/// A trait impl's index record, seven words: its key's reference (crate
/// and ordinal), its other reference, its ordinal and the reference of the
/// type or object trait it waits for (version 46: a client that has not
/// stated it need not state the impl; [`NO_HEAD`] twice for an impl that
/// never waits). The by-trait table's key is the impl's trait and its other
/// reference its `Self`'s nominal head ([`NO_HEAD`] twice without one); the
/// by-head table's key is the head. Each table is sorted.
pub type ImplRow = [u32; 7];
pub const IMPL_BYTES: usize = 28;
/// The words of an impl whose `Self` has no nominal head, or that never
/// waits.
pub const NO_HEAD: u32 = u32::MAX;

/// An impl as a client finds it under its trait or its `Self`'s head
/// ([`Artifact::impls_by`]).
pub struct ImplRef {
    /// The record's other reference.
    pub other: (u32, u32),
    pub ordinal: u32,
    /// The type or object trait it waits for.
    pub waits: Option<(u32, u32)>,
}

/// A member's owner record, four words: the member's ordinal, its
/// owner's, a tag, and an inherent member's impl ([`MemberRecord`]). The
/// tag is [`OWNER_TRAIT`]
/// for a trait's member function or constant, else [`OWNER_INHERENT`]
/// with the member's receiver and public bits. The table is sorted by
/// member: a client asks one member's owner.
pub const OWNER_BYTES: usize = 16;
const OWNER_TRAIT: u32 = 0;
const OWNER_INHERENT: u32 = 1;
const OWNER_RECEIVER: u32 = 2;
const OWNER_PUBLIC: u32 = 4;
/// Where an inherent member's tag names its owner's crate, a dependency
/// or 0 (version 41).
const OWNER_CRATE: u32 = 8;

const BAD_INDEX: Malformed = Malformed("invalid metadata index");

/// Whether a client may hold linker symbol `name` as an exact name
/// ([`section::HELD_SYMBOLS`]): one under the generated prefix `rg.`, or
/// under some unit's internal prefix, which ends `$internal$`.
pub fn holdable(name: &[u8]) -> bool {
    const INTERNAL: &[u8] = b"$internal$";
    name.starts_with(b"rg.") || name.windows(INTERNAL.len()).any(|w| w == INTERNAL)
}

/// A member's owner, as [`Artifact::member_owner`] reads it.
pub enum MemberOwner {
    /// The trait whose member function or constant it is.
    Trait(u32),
    /// The nominal type or object trait whose inherent member it is, by
    /// `(crate, ordinal)` reference.
    Inherent((u32, u32), MemberRecord),
}

/// The owner row of trait `owner`'s member `member`.
pub fn trait_owner_row(member: u32, owner: u32) -> [u32; 4] {
    [member, owner, OWNER_TRAIT, 0]
}

/// The owner row of the inherent member `m` of the type or trait of
/// reference `(krate, owner)`.
pub fn inherent_owner_row((krate, owner): (u32, u32), m: &MemberRecord) -> [u32; 4] {
    let tag = OWNER_INHERENT
        | (krate << OWNER_CRATE)
        | (u32::from(m.receiver) * OWNER_RECEIVER)
        | (u32::from(m.public) * OWNER_PUBLIC);
    [m.ordinal, owner, tag, m.owner]
}

/// The by-head rows of sorted by-trait rows: those with a head, keyed by
/// it, sorted.
pub fn by_head(by_trait: &[ImplRow]) -> Vec<ImplRow> {
    let mut rows: Vec<ImplRow> = (by_trait.iter())
        .filter(|r| r[2] != NO_HEAD)
        .map(|&[tk, to, hk, ho, ordinal, wk, wo]| [hk, ho, tk, to, ordinal, wk, wo])
        .collect();
    rows.sort_unstable();
    rows
}

impl Artifact {
    /// Table `table`'s rows, `N` words each.
    fn rows<const N: usize>(&self, table: usize) -> impl Iterator<Item = [u32; N]> + '_ {
        let words = self.section(table).as_chunks::<4>().0;
        let rows = words.as_chunks::<N>().0.iter();
        rows.map(|row| row.map(u32::from_le_bytes))
    }

    /// The impls of impl table `table` ([`section::IMPLS_BY_TRAIT`] or
    /// [`section::IMPLS_BY_HEAD`]) whose key is this artifact's reference
    /// `(krate, ordinal)`, in declaration order. Found by bisection: a
    /// client reads the impls of the traits and heads it states, not every
    /// impl.
    pub fn impls_by(
        &self,
        table: usize,
        krate: u32,
        ordinal: u32,
    ) -> impl Iterator<Item = ImplRef> + '_ {
        let s = self.section(table);
        let at = |i: usize, w: usize| word(s, IMPL_BYTES * i + 4 * w).unwrap_or(u32::MAX);
        let key = (krate, ordinal);
        let (mut lo, mut hi) = (0, s.len() / IMPL_BYTES);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            match (at(mid, 0), at(mid, 1)) < key {
                true => lo = mid + 1,
                false => hi = mid,
            }
        }
        (lo..s.len() / IMPL_BYTES)
            .take_while(move |&i| (at(i, 0), at(i, 1)) == key)
            .map(move |i| ImplRef {
                other: (at(i, 2), at(i, 3)),
                ordinal: at(i, 4),
                waits: Some((at(i, 5), at(i, 6))).filter(|w| w.0 != NO_HEAD),
            })
    }

    /// Declaration `member`'s owner if it is a trait's member or an
    /// inherent one ([`section::MEMBER_OWNERS`]), found by bisection; the
    /// last of a member listed twice, as the declarations' order has it.
    pub fn member_owner(&self, member: u32) -> Option<MemberOwner> {
        let s = self.section(section::MEMBER_OWNERS);
        let at = |i: usize, w: usize| word(s, OWNER_BYTES * i + 4 * w).unwrap_or(u32::MAX);
        let (mut lo, mut hi) = (0, s.len() / OWNER_BYTES);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            match at(mid, 0) <= member {
                true => lo = mid + 1,
                false => hi = mid,
            }
        }
        let i = lo.checked_sub(1).filter(|&i| at(i, 0) == member)?;
        let (owner, tag) = (at(i, 1), at(i, 2));
        Some(match tag & OWNER_INHERENT {
            0 => MemberOwner::Trait(owner),
            _ => MemberOwner::Inherent(
                (tag >> OWNER_CRATE, owner),
                MemberRecord {
                    ordinal: member,
                    receiver: tag & OWNER_RECEIVER != 0,
                    public: tag & OWNER_PUBLIC != 0,
                    owner: at(i, 3),
                },
            ),
        })
    }

    /// The declarations whose linker symbol a client may hold
    /// ([`holdable`]), in ordinal order: a client reserves its graph's
    /// exact names without reading every symbol.
    pub fn held_symbols(&self) -> impl Iterator<Item = u32> + '_ {
        let s = self.section(section::HELD_SYMBOLS);
        (0..s.len() / 4).map(move |i| word(s, 4 * i).unwrap_or(u32::MAX))
    }

    /// Whether impl `ordinal`'s header names the type or object trait of
    /// reference `named`.
    fn names_type(&self, ordinal: u32, named: (u32, u32)) -> WResult<bool> {
        let Decl::Impl { tref, .. } = self.decl(ordinal) else {
            return Err(BAD_INDEX);
        };
        let mut parts = tref.targs;
        while let Some(t) = parts.pop() {
            match self.type_record(t)? {
                TypeRecord::Adt {
                    krate,
                    ordinal,
                    targs,
                    ..
                } => {
                    if (krate, ordinal) == named {
                        return Ok(true);
                    }
                    parts.extend(targs);
                }
                TypeRecord::Dyn {
                    principal: Some(p), ..
                } if p == named => return Ok(true),
                TypeRecord::Tuple(items) => parts.extend(items),
                TypeRecord::Array(inner, _)
                | TypeRecord::Slice(inner)
                | TypeRecord::Pointer(_, inner)
                | TypeRecord::Reference(_, _, inner)
                | TypeRecord::ArrayN { elem: inner, .. } => parts.push(inner),
                _ => {}
            }
        }
        Ok(false)
    }

    /// Checks the tables against the payloads they index: the self-check
    /// ([`super::verifies`]). Each table is what its provider's
    /// declarations say, in order.
    pub(super) fn check_indexes(&self) -> WResult<()> {
        let mut by_trait: Vec<ImplRow> = Vec::new();
        let mut owners: Vec<[u32; 4]> = Vec::new();
        let mut held: Vec<u32> = Vec::new();
        for (ordinal, head) in self.heads().enumerate() {
            let ordinal = ordinal as u32;
            if self.symbol(&head).is_some_and(holdable) {
                held.push(ordinal);
            }
            match (head.kind, self.decode(&head)?) {
                (DeclKind::Impl, Decl::Impl { tref, .. }) => {
                    // Its `Self`'s nominal head: an aggregate, or an
                    // object's principal trait.
                    let own = tref.targs.first().ok_or(BAD_INDEX)?;
                    let (hk, ho) = match self.type_record(*own)? {
                        TypeRecord::Adt { krate, ordinal, .. } => (krate, ordinal),
                        TypeRecord::Dyn {
                            principal: Some(p), ..
                        } => p,
                        _ => (NO_HEAD, NO_HEAD),
                    };
                    by_trait.push([tref.krate, tref.ordinal, hk, ho, ordinal, NO_HEAD, NO_HEAD]);
                }
                (
                    DeclKind::Trait | DeclKind::TraitAlias,
                    Decl::Trait {
                        members,
                        consts,
                        inherent,
                        ..
                    },
                ) => {
                    owners.extend(members.iter().map(|&(m, _)| trait_owner_row(m, ordinal)));
                    owners.extend(consts.iter().map(|&m| trait_owner_row(m, ordinal)));
                    owners.extend(inherent.iter().map(|m| inherent_owner_row((0, ordinal), m)));
                }
                (_, Decl::Struct { members, .. } | Decl::Enum { members, .. }) => {
                    owners.extend(members.iter().map(|m| inherent_owner_row((0, ordinal), m)));
                }
                _ => {}
            }
        }
        for (owner, members) in &self.extensions {
            owners.extend(members.iter().map(|m| inherent_owner_row(*owner, m)));
        }
        by_trait.sort_unstable();
        // What an impl waits for is a type of its header.
        let mut waits = self.rows::<7>(section::IMPLS_BY_TRAIT);
        for row in &mut by_trait {
            let written = waits.next().ok_or(BAD_INDEX)?;
            if written[5] != NO_HEAD && self.names_type(row[4], (written[5], written[6]))? {
                (row[5], row[6]) = (written[5], written[6]);
            }
        }
        owners.sort_unstable();
        owners.dedup();
        let same = |table: usize, rows: &[ImplRow]| self.rows(table).eq(rows.iter().copied());
        if same(section::IMPLS_BY_TRAIT, &by_trait)
            && same(section::IMPLS_BY_HEAD, &by_head(&by_trait))
            && (self.rows(section::MEMBER_OWNERS)).eq(owners.iter().copied())
            && self.held_symbols().eq(held)
        {
            Ok(())
        } else {
            Err(BAD_INDEX)
        }
    }
}
