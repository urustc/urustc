//! The numbers of a crate's own declarations.
//!
//! A crate and its clients know a declaration by its place among those that
//! the crate publishes, its ordinal. A providing crate
//! ([`super::is_providing`]) has them before its instances are made, since
//! they enter type identities ([`crate::types::typeid`]), the keys of shared
//! instances ([`crate::monomorphization::share`]) and symbols. So none of
//! these changes with the crates it depends on or with a body's locals.
//! Those that its clients reach ([`super::reach`]) come first, in definition
//! order, and are all that it publishes: a new private item moves no number
//! that a client has seen.

use crate::names::{Crate, DefKind, FxMap, NONE};
use crate::types::Typed;
use std::ops::{Index, Range};
use std::sync::Arc;

/// The place of each own definition that has one.
#[derive(Default)]
pub struct Ordinals {
    /// By definition, those of the imported ones left out.
    places: Vec<u32>,
    imported: Range<u32>,
}

impl Ordinals {
    /// The place of each of `decls` there.
    pub fn new(k: &Crate, decls: &[u32]) -> Ordinals {
        Ordinals::of(k, (0..).zip(decls.iter().copied()))
    }

    /// Those that `places` lists before their definitions.
    pub fn of(k: &Crate, places: impl IntoIterator<Item = (u32, u32)>) -> Ordinals {
        let imported = k.imported.start..k.imported.end;
        let own = k.defs.len() - imported.len();
        let mut ordinals = Ordinals {
            places: vec![NONE; own],
            imported,
        };
        for (place, def) in places {
            ordinals.set(def, place);
        }
        ordinals
    }

    fn at(&self, def: u32) -> Option<usize> {
        match def {
            _ if def < self.imported.start => Some(def as usize),
            _ if def < self.imported.end => None,
            _ => Some((def - self.imported.end + self.imported.start) as usize),
        }
    }

    pub fn set(&mut self, def: u32, place: u32) {
        if let Some(at) = self.at(def) {
            self.places[at] = place;
        }
    }

    pub fn get(&self, def: &u32) -> Option<&u32> {
        let place = self.places.get(self.at(*def)?)?;
        (*place != NONE).then_some(place)
    }

    pub fn contains_key(&self, def: &u32) -> bool {
        self.get(def).is_some()
    }
}

impl Index<&u32> for Ordinals {
    type Output = u32;

    fn index(&self, def: &u32) -> &u32 {
        self.get(def).expect("a published declaration")
    }
}

/// The declarations of a crate that publishes definitions beyond its public
/// ones.
#[derive(Default)]
pub struct Declarations {
    /// In definition order, the published ones before the others.
    pub decls: Vec<u32>,
    /// The number of the published ones.
    pub published: u32,
    /// Whether the crate has kept some to itself: those that no client
    /// reaches.
    pub limited: bool,
    pub ordinal: Ordinals,
    /// Its variants' value definitions, sorted: each shares its type
    /// definition's declaration (the reference numbers a variant as one
    /// definition, version 11).
    pub merged: Vec<u32>,
    /// The definitions that are no declarations: a macro (`macro_rules!` or
    /// `macro`, version 17) and `extern crate self as NAME`.
    pub unnumbered: Vec<u32>,
}

impl Declarations {
    /// Those of `k`. A providing crate's parameters and locals are none: no
    /// record of its artifact names one (version 40), and they are over half
    /// of a core's definitions. The earlier profiles number every sourced
    /// definition (`bindings`), as the reference's text does. The published
    /// ones are those `reached`, or all.
    pub fn new(k: &Crate, bindings: bool, reached: Option<&[bool]>) -> Declarations {
        let mut made = Declarations::default();
        for def in k.own_defs() {
            let d = &k.defs[def as usize];
            if d.file == NONE {
                continue;
            }
            match d.kind {
                DefKind::Macro => made.unnumbered.push(def),
                DefKind::ExternCrate if d.members == 0 => made.unnumbered.push(def),
                _ if def == k.root_def => {}
                DefKind::Parameter | DefKind::Local if !bindings => {}
                DefKind::Variant if super::export::is_variant_value(k, def) => {
                    made.merged.push(def);
                }
                _ => made.decls.push(def),
            }
        }
        made.published = made.decls.len() as u32;
        if let Some(reached) = reached {
            let known = |def: &u32| reached[*def as usize];
            let (mut decls, others): (Vec<u32>, Vec<u32>) =
                made.decls.iter().partition(|d| known(d));
            made.published = decls.len() as u32;
            made.limited = true;
            decls.extend(others);
            made.decls = decls;
        }
        made.ordinal = Ordinals::new(k, &made.decls);
        for &value in &made.merged {
            let place = made.ordinal[&(value - 1)];
            made.ordinal.set(value, place);
        }
        made
    }

    /// Own definition `def`'s number: its place among the published
    /// declarations, or one after them all.
    pub fn number(&self, def: u32) -> u32 {
        match self.ordinal.get(&def) {
            Some(&place) => place,
            None => self.decls.len() as u32 + def,
        }
    }
}

/// The declarations whose numbers the symbols of `k` have: a hosted
/// library's. The reference's text, which another crate's agrees with, has
/// the definitions'.
pub fn in_symbols<'t>(k: &Crate, typed: &'t Typed) -> Option<&'t Arc<Declarations>> {
    typed.declarations.as_ref().filter(|_| k.hosted)
}

/// The declarations by which the clients of `k` know it, if it is a
/// providing crate, and each closure's place in its function. It publishes
/// those that are `reached`, or all.
pub fn settle(k: &Crate, typed: &mut Typed, reached: Option<&[bool]>) {
    typed.declarations = Some(Arc::new(Declarations::new(k, false, reached)));
    let mut places: FxMap<u32, u32> = FxMap::default();
    for id in crate::types::closure::in_source_order(k, typed) {
        let rec = &mut typed.closures.recs[id as usize];
        let next = places.entry(rec.def).or_default();
        rec.index = *next;
        *next += 1;
    }
}
