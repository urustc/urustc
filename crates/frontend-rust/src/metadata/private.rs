//! The names a crate keeps to itself ([`section::PRIVATE`], version 52).
//!
//! A client may not use them, so they are no part of the interface: a new
//! private item reaches no client. They are listed for its errors alone,
//! which say that a name is private and not that there is none. A client
//! that compiles has learned nothing from them.
//!
//! ```text
//! name        OWNER:u32 KIND:u8 NAME:str
//! ```
//!
//! The owner is a module's ordinal, or that of the type which an inherent
//! member belongs to.

use super::wire::{WResult, Writer};
use super::{Artifact, section};

/// What a private name is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Type,
    Value,
    /// An inherent member of its owner.
    Member,
}

/// Writes one of the section's names.
pub fn write(w: &mut Writer, owner: u32, kind: Kind, name: &str) {
    w.u32(owner);
    w.u8(kind as u8);
    w.str(name);
}

impl Artifact {
    /// Its private names and their owners.
    pub fn private_names(&self) -> WResult<Vec<(u32, Kind, &str)>> {
        let mut r = self.section_reader(section::PRIVATE);
        let mut names = Vec::new();
        while !r.is_done() {
            let owner = r.u32()?;
            let kind = match r.u8()? {
                0 => Kind::Type,
                1 => Kind::Value,
                _ => Kind::Member,
            };
            names.push((owner, kind, r.str()?));
        }
        Ok(names)
    }
}
