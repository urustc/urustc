//! What a declaration that cannot travel takes with it: the ones that name
//! it cannot either, so each encoding notes whose opacity it asked for, and
//! a refusal encodes again those that asked alone.

use super::{DeclCtx, Encoder, Pass, Published, Refused};
use crate::metadata::tag;
use crate::metadata::wire::Writer;
use crate::names::{FxMap, FxSet};

/// Among the askers, closure `n` and inline constant `n`: a record that
/// declarations share, written once.
pub(super) const CLOSURE: u32 = 1 << 31;
pub(super) const INLINE: u32 = 1 << 30;

/// Who asked for each declaration's opacity.
#[derive(Default)]
pub(super) struct Asked(FxMap<u32, Vec<u32>>);

impl Asked {
    fn note(&mut self, asker: u32, queries: &[u32]) {
        for &query in queries {
            let askers = self.0.entry(query).or_default();
            if askers.last() != Some(&asker) {
                askers.push(asker);
            }
        }
    }

    /// Adds to `affected` the declarations that asked for `def`,
    /// themselves or through a shared record, and to `shared` those.
    fn askers(&self, def: u32, shared: &mut FxSet<u32>, affected: &mut Vec<u32>) {
        let mut queue = vec![def];
        while let Some(def) = queue.pop() {
            for &asker in self.0.get(&def).into_iter().flatten() {
                match asker & (CLOSURE | INLINE) {
                    0 => affected.push(asker),
                    _ if shared.insert(asker) => queue.push(asker),
                    _ => {}
                }
            }
        }
    }
}

/// The refused declarations, and the declarations and shared records that
/// name one: what an encoding wrote of them no longer holds.
pub(super) struct Stale(FxSet<u32>);

impl Stale {
    pub(super) fn contains(&self, asker: u32) -> bool {
        self.0.contains(&asker)
    }

    /// The declarations' ordinals, ascending.
    pub(super) fn ordinals(&self, published: &Published) -> Vec<u32> {
        let ordinals = (self.0.iter()).filter_map(|def| published.ordinal.get(def).copied());
        let mut ordinals: Vec<u32> = ordinals.collect();
        ordinals.sort_unstable();
        ordinals
    }
}

struct Discovery<'c, 'a, F> {
    ctx: &'c DeclCtx<'c>,
    encoder: &'c F,
    asked: Asked,
    stale: FxSet<u32>,
    /// The declarations refused since the last round.
    refused: Vec<(u32, Refused)>,
    scratch: Writer,
    encodes: std::marker::PhantomData<Encoder<'a>>,
}

/// Extends `opaque` with what a pass over the declarations `refused` and
/// with what names one of those, by what the pass `asked`.
pub(super) fn settle<'a>(
    opaque: &mut FxMap<u32, Refused>,
    refused: &mut Vec<(u32, Refused)>,
    asked: Asked,
    ctx: &DeclCtx<'_>,
    encoder: &impl Fn(FxMap<u32, Refused>, Pass) -> Encoder<'a>,
) -> Result<Stale, Refused> {
    let mut discovery = Discovery {
        ctx,
        encoder,
        asked,
        stale: FxSet::default(),
        refused: std::mem::take(refused),
        scratch: Writer::default(),
        encodes: std::marker::PhantomData,
    };
    discovery.run(opaque, Vec::new())?;
    Ok(Stale(discovery.stale))
}

/// Extends `opaque` until no payload of `decls` names a new opaque
/// declaration, without what a pass over them asked.
pub(super) fn settle_all<'a>(
    opaque: &mut FxMap<u32, Refused>,
    decls: &[u32],
    ctx: &DeclCtx<'_>,
    encoder: &impl Fn(FxMap<u32, Refused>, Pass) -> Encoder<'a>,
) -> Result<(), Refused> {
    let mut discovery = Discovery {
        ctx,
        encoder,
        asked: Asked::default(),
        stale: FxSet::default(),
        refused: Vec::new(),
        scratch: Writer::default(),
        encodes: std::marker::PhantomData,
    };
    let impls = discovery.encode(opaque, decls, true)?;
    discovery.run(opaque, impls)
}

impl<'a, F: Fn(FxMap<u32, Refused>, Pass) -> Encoder<'a>> Discovery<'_, 'a, F> {
    /// Encodes those of `defs` that are not opaque, noting what they ask
    /// and which are refused; with `later`, a source core's trait impls
    /// are the result and wait.
    fn encode(
        &mut self,
        opaque: &mut FxMap<u32, Refused>,
        defs: &[u32],
        later: bool,
    ) -> Result<Vec<u32>, Refused> {
        let mut impls = Vec::new();
        let mut e = (self.encoder)(std::mem::take(opaque), Pass::Discovery);
        for &def in defs {
            if e.opaque.contains_key(&def) {
                continue;
            }
            if later && self.ctx.all && e.typed.traits.impl_of.contains_key(&def) {
                impls.push(def);
                continue;
            }
            self.stale.insert(def);
            self.scratch.buf.clear();
            e.queried.borrow_mut().clear();
            (self.refused).extend(e.decl(&mut self.scratch, def, self.ctx)?.1);
            e.note_queries(def, &mut self.asked);
        }
        *opaque = std::mem::take(&mut e.opaque);
        Ok(impls)
    }

    /// Rounds until nothing more is refused. The impls wait for the other
    /// declarations to settle (version 24): a failing impl whose `Self` is
    /// opaque is dropped, its trait kept ([`Encoder::failed_impl`]), so
    /// each is judged with every opacity its `Self` will have (`impl Clone
    /// for Split<'_, P>` fails with `Pattern`, but `Split` is opaque too).
    fn run(
        &mut self,
        opaque: &mut FxMap<u32, Refused>,
        mut impls: Vec<u32>,
    ) -> Result<(), Refused> {
        loop {
            if self.refused.is_empty() {
                if impls.is_empty() {
                    return Ok(());
                }
                impls.sort_unstable();
                impls.dedup();
                self.encode(opaque, &std::mem::take(&mut impls), false)?;
                continue;
            }
            let (mut shared, mut affected) = (FxSet::default(), Vec::new());
            for (def, missing) in std::mem::take(&mut self.refused) {
                self.stale.insert(def);
                if opaque.insert(def, missing).is_none() {
                    self.asked.askers(def, &mut shared, &mut affected);
                }
            }
            self.stale.extend(shared);
            affected.sort_unstable();
            affected.dedup();
            impls.extend(self.encode(opaque, &affected, true)?);
        }
    }
}

impl Encoder<'_> {
    /// Notes what encoding `def`, just done, asked for, and what the shared
    /// records it wrote first did.
    pub(super) fn note_queries(&mut self, def: u32, asked: &mut Asked) {
        for (part, queries) in self.parts.drain(..) {
            asked.note(part, &queries);
        }
        asked.note(def, &self.queried.borrow());
    }

    /// Notes that what is encoded names shared record `part`.
    pub(super) fn ask_part(&self, part: u32) {
        if self.recording {
            self.queried.borrow_mut().push(part);
        }
    }

    /// Notes what shared record `part`, just encoded, asked for.
    pub(super) fn note_part(&mut self, part: u32, mut queries: Vec<u32>) {
        if self.recording {
            queries.sort_unstable();
            queries.dedup();
            self.parts.push((part, queries));
        }
    }

    /// Drops what the pass wrote of the `stale` declarations and records.
    /// The types that name one or an opaque declaration are named by
    /// nothing else; their records say nothing.
    pub(super) fn forget(&mut self, stale: &Stale) {
        let ordinals: FxSet<u32> = stale.ordinals(self.published).into_iter().collect();
        (self.trait_members).retain(|&(own, _)| !ordinals.contains(&own));
        (self.impl_index).retain(|row| !ordinals.contains(&row[4]));
        (self.member_index).retain(|row| !ordinals.contains(&row[1]));
        self.held.retain(|ordinal| !ordinals.contains(ordinal));
        let mut nevers = Vec::new();
        for table in &mut self.types {
            let never = table.position();
            table.u8(tag::NEVER);
            let gone = |asked: &u32| match asked & CLOSURE {
                0 => self.opaque.contains_key(asked),
                _ => stale.contains(*asked),
            };
            for (&(start, len), offset) in table.asked.iter().zip(&mut table.offsets) {
                let asks = &self.asks[start as usize..(start + len) as usize];
                if asks.iter().any(gone) {
                    *offset = never;
                }
            }
            nevers.push(never);
        }
        let (types, memo) = (&self.types, &mut self.memo);
        memo.retain(|t| {
            let (table, index) = t.place();
            types[table].offsets[index] != nevers[table]
        });
        ordinals
            .iter()
            .for_each(|&ordinal| self.templates.forget((ordinal, 0)));
        let mut gone = Vec::new();
        self.written_closures.retain(|&id, &mut key| {
            let stale = stale.contains(CLOSURE | id);
            gone.extend(stale.then_some(key));
            !stale
        });
        gone.sort_unstable();
        gone.into_iter()
            .for_each(|key| self.refuse_closure(key, super::closures::STALE));
    }
}
