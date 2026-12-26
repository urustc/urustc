//! A library's metadata artifact: its published namespace and the typed
//! declarations a client needs, written after the provider is checked
//! and lowered.
//!
//! The published declarations are the crate's own items reachable from
//! the root through public bindings (re-exports and public modules,
//! whatever their defining modules' visibility), in definition order.
//! Each module's public bindings name their targets by identity: a
//! re-export of another crate's item names that crate (a dependency) and
//! the item's ordinal there. A declaration outside the implemented
//! profile (a trait, enum, tuple struct or generic template a client
//! could not reconstruct without its templates) is published as an
//! opaque head naming the missing capability, and so is any declaration
//! whose type names one; other kinds (exported macros, re-exported
//! library items) are refused before anything is written.
//!
//! A source core records its profile and its language and diagnostic
//! item roles over its published declarations. It publishes every
//! definition that a client can reach ([`super::reach`]), the private ones
//! among them as hidden heads, and each one's checked body as a template ([`super::template`]) that its
//! clients instantiate.

mod bodies;
mod checks;
mod closures;
mod discovery;
mod expanded;
mod inlineconsts;
mod macrodecls;
mod published;
mod waits;

use self::bodies::TypeRef;
use self::discovery::{Asked, settle, settle_all};
use self::published::Published;
use super::inlining::Expanded;
use super::nominal;
use super::numbers::{Declarations, Ordinals};
use super::results::ResultRecord;
use super::wire::Writer;
use super::{
    DIAGNOSTIC_ROLE, DeclKind, HIDDEN_KINDS, Head, LANG_ROLE, MAGIC, MustUse, OPAQUE_KINDS, ROOT,
    section, tag,
};
use crate::lower::typename::{self, Place};
use crate::names::{Crate, DefKind, FxMap, NONE, Ns, PUBLIC};
use crate::types::Typed;
use crate::types::adt::{CLONE, COPY, FREE_ARGS};
use crate::types::ty::{TyId, TyKind};
use std::sync::Arc;

/// A declaration outside the exported profile, named for the
/// unimplemented-feature report.
pub type Refused = &'static str;

/// What lowering and the lints contribute: each published constant's
/// value image, each procedure's linker symbol and each declaration's
/// `#[must_use]` contract.
#[derive(Clone, Copy)]
pub struct Lowered<'a> {
    pub platform: crate::configuration::Platform,
    /// The evaluated constants' and statics' relocation-free
    /// little-endian images.
    pub constants: &'a FxMap<u32, Vec<u8>>,
    /// The exported definitions' and foreign declarations' exact linker
    /// names.
    pub linkage: &'a crate::lints::linkage::Linkage,
    /// What a link with the crate's object needs (version 41).
    pub link: &'a super::link::Link,
    /// The `#[must_use]` functions and types and their messages.
    pub must_use: Option<&'a FxMap<u32, Option<String>>>,
    /// A source core's profile and bound roles.
    pub source: Option<(&'a str, &'a crate::sysroot::roles::Roles)>,
    /// The legacy const functions' positions.
    pub legacy: Option<&'a FxMap<u32, Vec<u32>>>,
    /// A staged crate's library feature policies.
    pub stability: Option<&'a crate::sysroot::stability::Stability>,
    /// The `#[rustc_comptime]` functions.
    pub comptime: Option<&'a FxMap<u32, ()>>,
    /// The `#[rustc_promotable]` `const fn`s.
    pub promotable: Option<&'a FxMap<u32, ()>>,
    /// The types' and traits' coherence flags, and the functions' marks
    /// (version 41).
    pub coherence: Option<&'a FxMap<u32, u8>>,
    /// The closures that check overflow as a client does, by file and
    /// offset (version 41).
    pub inheriting: Option<&'a FxMap<(u32, u32), ()>>,
    /// A source core's checked bodies, the templates it publishes.
    pub templates: Option<Templates<'a>>,
    /// The expansion's macros, the exported ones' definitions.
    pub expansion: &'a crate::expand::State,
    /// The crate's deprecated declarations.
    pub deprecations: Option<&'a crate::sysroot::deprecation::Deprecations>,
    /// The statics' images' pointers to statics (version 32).
    pub pointers: &'a FxMap<u32, Vec<(u64, u32, u64)>>,
    /// A source core's functions its unit defines for its clients
    /// ([`crate::lowered::Program::provided`], version 38) and the unit's
    /// named procedures' symbols.
    pub provided: &'a FxMap<u32, ()>,
    pub named: &'a FxMap<u32, String>,
    /// The keys and numbers of the generic instances the unit defines for
    /// its clients ([`super::instances`], version 45).
    pub shared: &'a [u64],
}

/// A source core's checked bodies.
#[derive(Clone, Copy)]
pub struct Templates<'a> {
    pub bodies: &'a crate::bodies::Bodies,
    /// The bodies before the client instances.
    pub count: usize,
    /// The region check's promoted borrows, by node key.
    pub promoted: &'a FxMap<u64, ()>,
    /// The constant instances the crate's own instantiation reads, by
    /// instance: the selected constant and its arguments (a concrete
    /// body's generic constant reads as instance `k.defs.len() + i`).
    pub instances: &'a [(u32, crate::types::ty::List)],
    /// The bodies whose small calls are expanded ([`super::inlining`]).
    pub expanded: &'a Expanded,
    /// The statics with symbols that every client can link
    /// ([`crate::lowered::Program::statics`]), which templates may read.
    pub statics: &'a FxMap<u32, ()>,
    /// What the names of the nested ones are numbered by.
    pub unnumbered: &'a Unnumbered,
}

impl<'a> Templates<'a> {
    pub fn new(
        (bodies, expanded): (&'a crate::bodies::Bodies, &'a Expanded),
        count: usize,
        promoted: &'a FxMap<u64, ()>,
        instances: &'a [(u32, crate::types::ty::List)],
        (statics, unnumbered): (&'a FxMap<u32, ()>, &'a Unnumbered),
    ) -> Templates<'a> {
        Templates {
            bodies,
            count,
            promoted,
            instances,
            expanded,
            statics,
            unnumbered,
        }
    }

    /// The reference's number of each body: closure bodies are not counted.
    fn numbers(&self) -> Vec<u32> {
        let mut next = 0;
        let mut numbers = Vec::with_capacity(self.count);
        for body in &self.bodies.bodies[..self.count] {
            numbers.push(next);
            next += u32::from(body.closure == NONE);
        }
        numbers
    }
}

/// A generated body under a source core profile whose templates have no
/// form for one (`source-generated-transport`).
pub const GENERATED_STORAGE: &str = "authored async state-machine construction/storage export \
     requires its complete typed ownership profile";

/// A function whose opaque result's hidden type names lifetimes its
/// body's check did not decide.
const HIDDEN_LIFETIMES: &str = "hidden result lifetimes in crate metadata";

impl Lowered<'_> {
    /// Whether the crate has a generated body its source profile cannot
    /// publish ([`GENERATED_STORAGE`]). The body of core's
    /// `async_drop_in_place` is not one: the compiler makes it for each
    /// type, so nothing runs the written one.
    pub fn has_unsupported_generated(&self, typed: &Typed) -> bool {
        let written = |id: usize| !typed.is_async_drop(id as u32);
        self.source.is_some_and(|(profile, _)| {
            profile != super::GENERATED_PROFILE && profile != super::LIBRARY_PROFILE
        }) && (typed.types.closures.iter().enumerate())
            .any(|(id, c)| c.generated.is_some() && written(id))
    }
}

/// Encodes the artifact of library `k` named `name` and `disambiguator`.
/// An ordinary library's is its public scalar declarations' when they say
/// all of it, else every definition's with the checked bodies its clients
/// may instantiate or evaluate (row version zero).
pub fn artifact(
    k: &Crate,
    typed: &Typed,
    identity: (&str, &str),
    lowered: &Lowered<'_>,
) -> Result<Vec<u8>, Refused> {
    let row_zero = lowered
        .source
        .is_some_and(|(profile, _)| profile == crate::metadata::profiles::ROW_ZERO_PROFILE);
    if row_zero && !publishes_templates(k, typed) {
        let plain = Lowered {
            source: None,
            templates: None,
            ..*lowered
        };
        if let Ok((bytes, true)) = encoded(k, typed, identity, &plain) {
            return Ok(bytes);
        }
    }
    encoded(k, typed, identity, lowered).map(|(bytes, _)| bytes)
}

/// The artifact of `lowered`'s profile, and whether it states every
/// published declaration and immutable static's value. If a record names a
/// declaration that is not published ([`super::reach`]), it is encoded again
/// with that and all that clients reach from it.
fn encoded(
    k: &Crate,
    typed: &Typed,
    identity: (&str, &str),
    lowered: &Lowered<'_>,
) -> Result<(Vec<u8>, bool), Refused> {
    let mut later = Vec::new();
    loop {
        let mut missed = Vec::new();
        let written = attempt(k, typed, identity, lowered, (&later, &mut missed));
        let Some(templates) = lowered.templates.filter(|_| !missed.is_empty()) else {
            return written;
        };
        let templates = super::reach::Templates {
            bodies: templates.bodies,
            count: templates.count,
            provided: lowered.provided,
            hints: &lowered.linkage.hints,
            optimized: !templates.expanded.is_empty(),
        };
        let roles = lowered
            .source
            .map_or_else(Vec::new, |(_, roles)| roles.bound());
        later.extend(missed);
        let roots = roles.into_iter().chain(later.iter().copied());
        let found = super::reach::reached(k, typed, templates, roots);
        later = (0..)
            .zip(found)
            .filter(|&(_, found)| found)
            .map(|(def, _)| def)
            .collect();
    }
}

/// [`encoded`], with those `later` published too. Notes which declarations
/// it `missed`: then the result is void.
fn attempt(
    k: &Crate,
    typed: &Typed,
    (name, disambiguator): (&str, &str),
    lowered: &Lowered<'_>,
    (later, missed): (&[u32], &mut Vec<u32>),
) -> Result<(Vec<u8>, bool), Refused> {
    // A source core without a graph publishes every definition, and so
    // does a bootstrap-profile library with one (`pass-relay`:
    // `relay::forward` over `base::through`).
    let all = lowered.source.is_some_and(|(profile, _)| {
        k.imported.is_empty()
            || profile == crate::metadata::profiles::BOOTSTRAP_PROFILE
            || profile == crate::metadata::profiles::ROW_ZERO_PROFILE
            || profile == super::LIBRARY_PROFILE
    });
    // An ordinary library publishing generic functions (the reference's
    // row version zero): every definition, only its public names bound,
    // and the templates of its functions but its defined procedures.
    let row_zero = lowered
        .source
        .is_some_and(|(profile, _)| profile == crate::metadata::profiles::ROW_ZERO_PROFILE);
    // A providing core's parameters and locals are no declarations: no
    // record of its artifact names one (version 40), and they are over
    // half of a core's definitions. The earlier profiles number every
    // sourced definition, as the reference's text does.
    let bindings = !lowered
        .source
        .is_some_and(|(profile, _)| super::is_providing(profile));
    let mut published = Published::collect(k, typed, (all, bindings), lowered.pointers, later)?;
    published.row_zero = row_zero;
    let prefix = crate::lower::symbol_prefix(name, disambiguator);
    let body_of = match &lowered.templates {
        Some(t) if all => {
            let bodies = (0..t.count)
                .filter(|&at| {
                    // A constant's initializer too (version 24).
                    let b = &t.bodies.bodies[at];
                    use crate::bodies::BodyKind;
                    // Row version zero templates every function but the
                    // procedures its unit defines under their paths.
                    let defined =
                        || published.defines(k, typed, b.def) || lowered.linkage.is_exported(b.def);
                    b.closure == NONE
                        && b.inline == NONE
                        && match b.kind {
                            // A defined `const fn` runs in its clients'
                            // constants (`object-references`).
                            BodyKind::Function { .. } => {
                                !row_zero || !defined() || is_const_fn(k, b.def)
                            }
                            BodyKind::Initializer(kind) => {
                                kind != crate::types::InitKind::StaticMut
                            }
                        }
                })
                .map(|at| (at as u32, t.bodies.bodies[at].def));
            Ordinals::of(k, bodies)
        }
        _ => Ordinals::default(),
    };
    // Its closures' bodies (version 26).
    let closure_body: FxMap<u32, u32> = match &lowered.templates {
        Some(t) if all => (0..t.count)
            .filter(|&at| t.bodies.bodies[at].closure != NONE)
            .map(|at| (t.bodies.bodies[at].closure, at as u32))
            .collect(),
        _ => FxMap::default(),
    };
    let body_number = (lowered.templates.as_ref())
        .filter(|_| all)
        .map_or_else(Vec::new, Templates::numbers);
    let (members, inherent) = inherent_members(k, typed, (&published, all));
    // Each enum variant's declaration (in the type namespace).
    let variant_defs: FxMap<u32, u32> = match all {
        true => (typed.adts.variant_of.iter())
            .filter(|&(&d, _)| {
                k.defs
                    .get(d as usize)
                    .is_some_and(|d| d.kind == DefKind::Variant && d.ns == Ns::Type)
            })
            .map(|(&d, &v)| (v, d))
            .collect(),
        false => FxMap::default(),
    };
    // The opaque declarations: those of untransported kinds, then each
    // whose payload fails, until no payload names a new one.
    let mut opaque: FxMap<u32, Refused> = FxMap::default();
    for (_, def) in published.ordinal.published() {
        if published.is_public(def)
            && let Err(missing) = decl_kind(
                k.defs[def as usize].kind,
                if all {
                    Assoc::of(&typed.traits, def)
                } else {
                    Assoc::None
                },
                all,
            )
        {
            opaque.insert(def, missing);
        }
    }
    let ctx = DeclCtx {
        all,
        prefix: &prefix,
        lowered,
    };
    let lines = std::cell::RefCell::new(crate::expand::location::Lines::default());
    let encoder = |opaque: FxMap<u32, Refused>, pass: Pass| Encoder {
        k,
        typed,
        published: &published,
        opaque,
        types: Default::default(),
        memo: Default::default(),
        trait_members: Vec::new(),
        impl_index: Vec::new(),
        member_index: Vec::new(),
        held: Vec::new(),
        depths: Default::default(),
        fn_flags: FxMap::default(),
        inheriting: lowered.inheriting,
        marks: lowered.coherence,
        overflows: lowered.link.checks,
        hints: &lowered.linkage.hints,
        following: Default::default(),
        inline_refused: FxMap::default(),
        inline_entry: FxMap::default(),
        inlines: Vec::new(),
        lowered,
        erase: false,
        named: None,
        spare: Vec::new(),
        templates: Default::default(),
        scratch: Vec::new(),
        body_of: &body_of,
        closure_body: &closure_body,
        bodies: lowered.templates.as_ref(),
        closure_places: Default::default(),
        written_closures: FxMap::default(),
        closure_refused: FxMap::default(),
        instances: lowered.templates.as_ref().map_or(&[][..], |t| t.instances),
        statics: lowered.templates.as_ref().map(|t| t.statics),
        body_number: &body_number,
        members: &members,
        inherent: &inherent,
        variant_defs: &variant_defs,
        source: all,
        recording: pass != Pass::Final,
        whole: pass != Pass::Discovery,
        unvalued: false,
        queried: Default::default(),
        asks: Vec::new(),
        parts: Vec::new(),
        expansion: lowered.expansion,
        lines: &lines,
        site_lines: Default::default(),
        site_files: Default::default(),
    };
    // Every declaration is encoded once: of `core`'s 53,792 a few dozen are
    // refused, and what named one of those alone is encoded again.
    let hidden =
        |def: u32| all && (typed.traits.impl_of.contains_key(&def) || inherent.contains_key(&def));
    // Writes `def`'s payload, or why it is opaque.
    let encode = |e: &mut Encoder<'_>,
                  payloads: &mut Writer,
                  def: u32,
                  failed: &mut Vec<(u32, Refused)>|
     -> Result<(DeclKind, u32), Refused> {
        let at = payloads.position();
        let kind = match e.opaque.get(&def).copied() {
            // A dropped trait impl is hidden ([`Encoder::failed_impl`]),
            // and an inherent one, its members opaque.
            Some(_) if hidden(def) => DeclKind::Hidden,
            Some(missing) => {
                opaque_payload(payloads, &k.defs[def as usize], missing)?;
                DeclKind::Opaque
            }
            None => {
                e.queried.borrow_mut().clear();
                let (kind, refused) = e.decl(payloads, def, &ctx)?;
                failed.extend(refused);
                kind
            }
        };
        Ok((kind, at))
    };
    let mut e = encoder(std::mem::take(&mut opaque), Pass::Recorded);
    let mut payloads = Writer::default();
    let mut heads = vec![(DeclKind::Hidden, 0u32); published.ordinal.count as usize];
    let mut failed = Vec::new();
    let mut asked = Asked::default();
    e.inline_constants();
    // A source core's trait impls wait for what the other declarations'
    // opacity is: a failing one whose `Self` is opaque is dropped, any
    // other's trait is refused.
    let mut impls: Vec<(usize, u32)> = Vec::new();
    for (ordinal, def) in published.ordinal.published() {
        let ordinal = ordinal as usize;
        if all && typed.traits.impl_of.contains_key(&def) && !e.opaque.contains_key(&def) {
            impls.push((ordinal, def));
            continue;
        }
        heads[ordinal] = encode(&mut e, &mut payloads, def, &mut failed)?;
        e.note_queries(def, &mut asked);
    }
    e.recording = false;
    if !published.ordinal.missed.borrow().is_empty() {
        missed.append(&mut published.ordinal.missed.borrow_mut());
        return Err("unpublished declarations in crate metadata");
    }
    if !failed.is_empty() {
        opaque = std::mem::take(&mut e.opaque);
        let stale = settle(&mut opaque, &mut failed, asked, &ctx, &encoder)?;
        e.opaque = std::mem::take(&mut opaque);
        e.forget(&stale);
        e.renew_inlines(&stale);
        for ordinal in stale.ordinals(&published) {
            let def = published.decls[ordinal as usize];
            heads[ordinal as usize] = encode(&mut e, &mut payloads, def, &mut failed)?;
        }
    }
    e.asks = Vec::new();
    e.types
        .iter_mut()
        .for_each(|table| table.asked = Vec::new());
    if failed.is_empty() {
        for (ordinal, def) in impls {
            heads[ordinal] = encode(&mut e, &mut payloads, def, &mut failed)?;
        }
    }
    // An impl refused its trait, or an encoding again a declaration that
    // had passed: settle every opacity, then encode the crate whole.
    while !failed.is_empty() {
        opaque = std::mem::take(&mut e.opaque);
        opaque.extend(failed.drain(..));
        let decls: Vec<u32> = published.ordinal.published().map(|(_, def)| def).collect();
        settle_all(&mut opaque, &decls, &ctx, &encoder)?;
        e = encoder(std::mem::take(&mut opaque), Pass::Final);
        payloads.buf.clear();
        e.inline_constants();
        heads.fill((DeclKind::Hidden, 0));
        for (ordinal, def) in published.ordinal.published() {
            heads[ordinal as usize] = encode(&mut e, &mut payloads, def, &mut failed)?;
        }
    }
    for (kind, payload) in std::mem::take(&mut e.inlines) {
        heads.push((kind, payloads.position()));
        payloads.buf.extend(payload);
    }
    // By trait, each one's in the order it declares them.
    e.trait_members.sort_by_key(|&(own, _)| own);
    let complete = e.opaque.is_empty() && !e.unvalued;
    let bytes = e.packet((name, disambiguator), lowered, &heads, payloads.buf);
    missed.append(&mut published.ordinal.missed.borrow_mut());
    Ok((bytes?, complete))
}

/// A source core's nominal types' inherent member functions and constants,
/// in definition order (their impls' `Self` is the type itself), and its
/// traits' objects' (`impl dyn Trait`), then each inherent impl with such a
/// member, and one of its members. Nothing unless it publishes `all`.
fn inherent_members(
    k: &Crate,
    typed: &Typed,
    (published, all): (&Published, bool),
) -> (FxMap<u32, Vec<u32>>, FxMap<u32, u32>) {
    let mut members: FxMap<u32, Vec<u32>> = FxMap::default();
    let mut inherent: FxMap<u32, u32> = FxMap::default();
    for (&member, &template) in typed.inherent_headers.iter().filter(|_| all) {
        // A primitive's by its owner key (version 16).
        let owner = match typed.types.kind(template) {
            TyKind::Adt { def, .. } => def,
            TyKind::Dynamic { shape, .. } => typed.types.dyn_shape(shape).principal,
            _ => match crate::types::primitive_owner(&typed.types, template) {
                Some(owner) => owner,
                None => continue,
            },
        };
        // Its inherent constants too (version 25: `u8::MAX`,
        // `Duration::ZERO`).
        let kind = k.defs[member as usize].kind;
        if !matches!(kind, DefKind::Function | DefKind::Const)
            || published.ordinal.known(&member).is_none()
        {
            continue;
        }
        members.entry(owner).or_default().push(member);
        if let Some(&impl_def) = typed.inherent_impls.get(&member) {
            let first = inherent.entry(impl_def).or_insert(member);
            *first = member.min(*first);
        }
    }
    members.values_mut().for_each(|list| list.sort_unstable());
    (members, inherent)
}

impl Encoder<'_> {
    /// The packet ([`super::pack`]): the preamble, then the sections of
    /// the encoded declarations, whose kinds and payload offsets are
    /// `heads` and whose payloads are `payloads`.
    fn packet(
        mut self,
        (name, disambiguator): (&str, &str),
        lowered: &Lowered<'_>,
        heads: &[(DeclKind, u32)],
        payloads: Vec<u8>,
    ) -> Result<Vec<u8>, Refused> {
        let (k, published) = (self.k, self.published);
        // The primitives' inherent members (version 16), by owner code.
        let mut owners: Vec<u32> = (self.members.keys().copied())
            .filter(|&o| o >= crate::types::PRIMITIVE_OWNERS)
            .collect();
        owners.sort_unstable();
        let mut primitive = Vec::with_capacity(owners.len());
        for owner in owners {
            primitive.push((
                owner - crate::types::PRIMITIVE_OWNERS,
                self.primitive_member_records(owner),
            ));
        }
        // The members of its dependencies' types (version 41), by reference.
        let mut extensions: Vec<((u32, u32), u32)> = (self.members.keys())
            .filter(|&&owner| k.imported.contains(owner))
            .filter_map(|&owner| Some((self.identity_of(owner)?, owner)))
            .collect();
        extensions.sort_unstable();
        let extensions: Vec<((u32, u32), Vec<super::MemberRecord>)> = (extensions.into_iter())
            .map(|(reference, owner)| (reference, self.primitive_member_records(owner)))
            .filter(|(_, records)| !records.is_empty())
            .collect();
        for (owner, records) in &extensions {
            (self.member_index)
                .extend((records.iter()).map(|m| super::index::inherent_owner_row(*owner, m)));
        }
        let mut w = Writer::default();
        w.buf.extend_from_slice(&MAGIC);
        w.u32(lowered.platform.code());
        w.u8(super::ABI);
        w.u16(super::schema_word(
            lowered.source.map(|(profile, _)| profile),
        ));
        w.str(name);
        w.str(disambiguator);
        match lowered.source {
            Some((profile, _)) => {
                w.u8(1);
                w.str(profile);
            }
            None => w.u8(0),
        }
        let mut names = super::pack::Names::default();
        let mut sections = [const { Vec::new() }; section::COUNT];
        let mut part = |s: usize, write: &mut dyn FnMut(&mut Writer) -> Result<(), Refused>| {
            let mut w = Writer::default();
            write(&mut w)?;
            sections[s] = w.buf;
            Ok::<(), Refused>(())
        };
        part(section::DEPS, &mut |w| {
            let graph = &k.imported.graph;
            w.u32(graph.crates.len() as u32);
            for c in &graph.crates {
                w.str(&c.name);
                w.str(&c.disambiguator);
                w.u64(c.interface as u64);
                w.u64((c.interface >> 64) as u64);
            }
            Ok(())
        })?;
        part(section::HEADS, &mut |w| {
            (self.heads(heads, lowered.coherence, &mut names).iter())
                .for_each(|head| head.write(w));
            Ok(())
        })?;
        part(section::TYPE_INDEX, &mut |w| {
            self.types[0].offsets.iter().for_each(|&at| w.u32(at));
            Ok(())
        })?;
        part(section::BODY_TYPE_INDEX, &mut |w| {
            self.types[1].offsets.iter().for_each(|&at| w.u32(at));
            Ok(())
        })?;
        part(section::NAMESPACE, &mut |w| {
            published.namespace(k, &mut names, w);
            Ok(())
        })?;
        part(section::TRAIT_MEMBERS, &mut |w| {
            for &(t, m) in &self.trait_members {
                w.u32(t);
                w.u32(m);
            }
            Ok(())
        })?;
        // The impls by trait and by `Self` head, each sorted by its key
        // and then by ordinal.
        let mut by_trait = std::mem::take(&mut self.impl_index);
        by_trait.sort_unstable();
        by_trait.dedup();
        self.waits(&mut by_trait);
        part(section::IMPLS_BY_TRAIT, &mut |w| {
            by_trait.iter().flatten().for_each(|&word| w.u32(word));
            Ok(())
        })?;
        let mut owners = std::mem::take(&mut self.member_index);
        owners.sort_unstable();
        owners.dedup();
        part(section::MEMBER_OWNERS, &mut |w| {
            owners.iter().flatten().for_each(|&word| w.u32(word));
            Ok(())
        })?;
        let mut held = std::mem::take(&mut self.held);
        held.sort_unstable();
        part(section::HELD_SYMBOLS, &mut |w| {
            held.iter().for_each(|&ordinal| w.u32(ordinal));
            Ok(())
        })?;
        let by_head = super::index::by_head(&by_trait);
        part(section::IMPLS_BY_HEAD, &mut |w| {
            by_head.iter().flatten().for_each(|&word| w.u32(word));
            Ok(())
        })?;
        part(section::ROLES, &mut |w| {
            published.roles(lowered.source.map(|(_, roles)| roles), w);
            Ok(())
        })?;
        let uses_recorded = disambiguator != "hosted";
        part(section::LINK, &mut |w| {
            lowered.link.write_section(w, uses_recorded);
            Ok(())
        })?;
        part(section::STABILITY, &mut |w| {
            published.stability(lowered.stability, w);
            Ok(())
        })?;
        part(section::PRIMITIVES, &mut |w| {
            w.u32(primitive.len() as u32);
            for (code, records) in &primitive {
                w.u32(*code);
                nominal::write_members(w, records);
            }
            Ok(())
        })?;
        part(section::EXTENSIONS, &mut |w| {
            w.u32(extensions.len() as u32);
            for ((krate, ordinal), records) in &extensions {
                w.u32(*krate);
                w.u32(*ordinal);
                nominal::write_members(w, records);
            }
            Ok(())
        })?;
        part(section::MACROS, &mut |w| published.macros(k, lowered, w))?;
        part(section::FILES, &mut |w| {
            w.u32(self.site_files[0].paths.len() as u32);
            self.site_files[0].paths.iter().for_each(|path| w.str(path));
            Ok(())
        })?;
        part(section::BODY_FILES, &mut |w| {
            self.site_files[1].paths.iter().for_each(|path| w.str(path));
            Ok(())
        })?;
        part(section::LEGACY, &mut |w| {
            published.legacy(lowered.legacy, w);
            Ok(())
        })?;
        part(section::PLACES, &mut |w| {
            published.places(k, self.typed, w);
            Ok(())
        })?;
        part(section::PRIVATE, &mut |w| {
            published.private_names(k, self.typed, w);
            Ok(())
        })?;
        sections[section::NAMES] = names.section();
        sections[section::TYPES] = std::mem::take(&mut self.types[0].buf);
        sections[section::BODY_TYPES] = std::mem::take(&mut self.types[1].buf);
        self.templates.sections(&mut sections);
        sections[section::PAYLOADS] = payloads;
        sections[section::LINES] = std::mem::take(&mut self.site_lines).section();
        // Its templates' closures (version 26). A client numbers its own
        // after them, but for a providing crate's.
        let closures = match self.source && self.typed.declarations.is_none() {
            true => self.typed.closures.recs.len() as u32,
            false => 0,
        };
        sections[section::CLOSURES] = closures.to_le_bytes().to_vec();
        sections[section::INSTANCES] = super::instances::table(lowered.shared.to_vec());
        sections[section::ASKED] = super::asked::Asked::of(k, self.typed).section();
        Ok(super::pack::assemble(w, &sections))
    }
}

/// Extends `decls` with the crate's own statics the published statics'
/// values point to (`array-storage/const`: `pub static FIELD: &u8 =
/// &HIDDEN[1].values[2];`), to a fixed point, and with the own structs
/// their types name. A private one is published without a binding. A
/// nested static (`{ static INNER: u8 = 5; &INNER }`) has no path to
/// publish it by: a value pointing to one stays unpacked, as before
/// version 32, and its static keeps its runtime uses.
fn pointer_statics(
    k: &Crate,
    typed: &Typed,
    pointers: &FxMap<u32, Vec<(u64, u32, u64)>>,
    decls: &mut Vec<u32>,
) {
    let mut seen: FxMap<u32, ()> = decls.iter().map(|&def| (def, ())).collect();
    let mut work: Vec<u32> = decls.clone();
    while let Some(def) = work.pop() {
        for &(_, target, _) in pointers.get(&def).into_iter().flatten() {
            if !crate::lower::module_level(k, target) || seen.insert(target, ()).is_some() {
                continue;
            }
            decls.push(target);
            work.push(target);
            let Ok(at) = typed.def_types.binary_search_by_key(&target, |&(d, _)| d) else {
                continue;
            };
            let mut stack = vec![typed.def_types[at].1];
            while let Some(ty) = stack.pop() {
                match typed.types.kind(ty) {
                    TyKind::Adt { def: d, .. }
                        if k.defs[d as usize].kind == DefKind::Struct
                            && k.defs[d as usize].file != NONE
                            && !k.imported.contains(d)
                            && seen.insert(d, ()).is_none() =>
                    {
                        decls.push(d);
                    }
                    TyKind::Tuple(items) => stack.extend_from_slice(typed.types.list(items)),
                    TyKind::Array { elem, .. } | TyKind::Reference { referent: elem, .. } => {
                        stack.push(elem)
                    }
                    _ => {}
                }
            }
        }
    }
}

/// Extends `decls` with the crate's own structs their structs' fields
/// reach (through tuples, arrays, slices, pointers and references), to a
/// fixed point. A private one is published without a binding.
fn field_records(k: &Crate, typed: &Typed, decls: &mut Vec<u32>) {
    let types = &typed.types;
    let mut seen: FxMap<u32, ()> = decls.iter().map(|&def| (def, ())).collect();
    let mut work: Vec<u32> = decls.clone();
    while let Some(def) = work.pop() {
        if k.defs[def as usize].kind != DefKind::Struct {
            continue;
        }
        let Some(&at) = typed.adts.of_def.get(&def) else {
            continue;
        };
        let variant = typed.adts.variants[typed.adts.adts[at as usize].first as usize];
        let mut stack: Vec<TyId> = (variant.first..variant.first + variant.count)
            .map(|f| typed.adts.fields[f as usize].ty)
            .collect();
        while let Some(ty) = stack.pop() {
            match types.kind(ty) {
                TyKind::Adt { def: d, .. } => {
                    let own = k.defs[d as usize].kind == DefKind::Struct
                        && k.defs[d as usize].file != NONE
                        && !k.imported.contains(d);
                    if own && seen.insert(d, ()).is_none() {
                        decls.push(d);
                        work.push(d);
                    }
                }
                TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pointer { pointee: elem, .. }
                | TyKind::Reference { referent: elem, .. } => stack.push(elem),
                _ => {}
            }
        }
    }
}

/// An opaque declaration's payload: the missing capability. Its
/// namespace and definition kind are its head's, as a hidden
/// declaration's, which has no payload.
fn opaque_payload(w: &mut Writer, d: &crate::names::Def, missing: Refused) -> Result<(), Refused> {
    if !OPAQUE_KINDS.contains(&d.kind) {
        return Err("published items of this kind in crate metadata");
    }
    w.str(missing);
    Ok(())
}

/// Whether a type alias definition is a trait's or an impl's associated
/// type, or neither.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Assoc {
    None,
    Trait,
    Impl,
}

impl Assoc {
    fn of(traits: &crate::types::traits::Traits, def: u32) -> Assoc {
        match () {
            _ if traits.assoc_of.contains_key(&def) => Assoc::Trait,
            _ if traits.impl_assoc.contains_key(&def) => Assoc::Impl,
            _ => Assoc::None,
        }
    }
}

/// The declaration kind of a published definition of `kind`; any other
/// kind is outside the exported profile (its template or variant facts
/// are not exported).
fn decl_kind(kind: DefKind, assoc: Assoc, source: bool) -> Result<DeclKind, Refused> {
    Ok(match kind {
        // A source core's trait's associated type (version 12).
        DefKind::Alias if assoc == Assoc::Trait => DeclKind::AssocType,
        // A source core's type alias (version 24); an impl's associated
        // type travels with its impl.
        DefKind::Alias if source && assoc == Assoc::None => DeclKind::Alias,
        DefKind::Module => DeclKind::Module,
        DefKind::Function => DeclKind::Function,
        DefKind::Struct => DeclKind::Struct,
        DefKind::Const => DeclKind::Const,
        DefKind::Static => DeclKind::Static,
        // A source core's enums and their variants.
        DefKind::Enum if source => DeclKind::Enum,
        DefKind::Variant if source => DeclKind::Variant,
        DefKind::Enum | DefKind::Variant => return Err("published enums in crate metadata"),
        DefKind::Constructor => DeclKind::Constructor,
        DefKind::Alias => return Err("published type aliases in crate metadata"),
        // A source core's traits.
        DefKind::Trait if source => DeclKind::Trait,
        // A source core's trait aliases (`Thin`, version 24).
        DefKind::TraitAlias if source => DeclKind::TraitAlias,
        DefKind::Trait | DefKind::TraitAlias => return Err("published traits in crate metadata"),
        // A source core's extern types (version 21).
        DefKind::ForeignType if source => DeclKind::Foreign,
        _ => return Err("published items of this kind in crate metadata"),
    })
}

/// Whether `def` is a tuple or unit variant's value definition, which
/// follows its type definition.
pub(super) fn is_variant_value(k: &Crate, def: u32) -> bool {
    let d = &k.defs[def as usize];
    let twin = |t: &crate::names::Def| {
        t.kind == DefKind::Variant && t.ns == Ns::Type && (t.file, t.node) == (d.file, d.node)
    };
    d.kind == DefKind::Variant && d.ns == Ns::Value && def > 0 && twin(&k.defs[def as usize - 1])
}

/// The definitions that have no number of their own, up to the last one a
/// number was asked of: each number needs those before it, so they are
/// listed once for a unit and its metadata. A hosted library's are its
/// declarations' instead ([`super::numbers`]).
#[derive(Default)]
pub struct Unnumbered {
    declarations: Option<Arc<Declarations>>,
    listed: std::cell::RefCell<Vec<u32>>,
    end: std::cell::Cell<u32>,
}

impl Unnumbered {
    pub fn of(k: &Crate, typed: &Typed) -> Unnumbered {
        Unnumbered {
            declarations: super::numbers::in_symbols(k, typed).cloned(),
            ..Default::default()
        }
    }

    /// The reference's number of a source core's definition `def`
    /// ([`Published::number`]), computed alone: its own, less the variant
    /// value, macro and `extern crate self` definitions before it.
    pub fn number(&self, k: &Crate, def: u32) -> u32 {
        if let Some(declarations) = &self.declarations {
            return declarations.number(def);
        }
        let mut listed = self.listed.borrow_mut();
        for d in self.end.get()..def {
            let x = &k.defs[d as usize];
            let unnumbered = match x.kind {
                DefKind::Variant => is_variant_value(k, d),
                DefKind::Macro => x.file != NONE,
                DefKind::ExternCrate => x.file != NONE && x.members == 0,
                _ => false,
            };
            if unnumbered {
                listed.push(d);
            }
        }
        self.end.set(self.end.get().max(def));
        def - listed.partition_point(|&d| d < def) as u32
    }
}

/// Whether ordinary library `k` publishes a generic function or a `const
/// fn`, whose template its metadata carries (row version zero,
/// `generic-contracts`: `pub const fn id<T: Copy>(value: T) -> T`).
fn publishes_templates(k: &Crate, typed: &Typed) -> bool {
    Published::collect(k, typed, (false, true), &FxMap::default(), &[]).is_ok_and(|published| {
        published.decls.iter().any(|&def| {
            k.defs[def as usize].kind == DefKind::Function
                && (!typed.params_of(def).is_empty() || is_const_fn(k, def))
        })
    })
}

/// The index of definition kind `kind` in `kinds`, a head's `sub`.
fn listed(kinds: &[DefKind], kind: DefKind) -> u8 {
    let at = kinds.iter().position(|&listed| listed == kind);
    at.expect("a listed definition kind") as u8
}

/// Whether a constant of type `ty` is a scalar whose value image is its
/// bits: `()`, `bool`, `char`, an integer, `f32` or `f64`.
pub(super) fn scalar_const(ty: TyId) -> bool {
    use crate::types::ty;
    ty == ty::UNIT || ty::is_scalar_param(ty) || ty == ty::prim(15) || ty == ty::F64
}

/// Whether function `def` is declared `const fn`.
pub(super) fn is_const_fn(k: &Crate, def: u32) -> bool {
    let d = &k.defs[def as usize];
    if d.file == NONE {
        return false;
    }
    let ast = &k.files[d.file as usize].ast;
    match ast.node(crate::syntax::NodeId::from_index(d.node)).kind {
        crate::syntax::Kind::Item(id) => {
            matches!(ast.item(id).kind, crate::syntax::ItemKind::Function(sig) if sig.is_const)
        }
        _ => false,
    }
}

/// Whether function `def`'s item has a body.
fn has_body(k: &Crate, def: u32) -> bool {
    let d = &k.defs[def as usize];
    let ast = &k.files[d.file as usize].ast;
    match ast.node(crate::syntax::NodeId::from_index(d.node)).kind {
        crate::syntax::Kind::Item(id) => {
            matches!(ast.item(id).kind, crate::syntax::ItemKind::Function(sig) if sig.body.is_some())
        }
        _ => true,
    }
}

/// The `#[must_use]` contract of declaration `def`.
fn must_use<'a>(lowered: &'a Lowered<'_>, def: u32) -> MustUse<'a> {
    lowered
        .must_use?
        .get(&def)
        .map(|message| message.as_deref())
}

/// The imported root module an `extern crate` definition `def` names.
fn extern_root(k: &Crate, def: u32) -> Option<u32> {
    let d = &k.defs[def as usize];
    if d.kind != DefKind::ExternCrate {
        return None;
    }
    k.imported
        .roots
        .iter()
        .copied()
        .find(|&root| k.defs[root as usize].members == d.members)
}

struct Encoder<'a> {
    k: &'a Crate,
    typed: &'a Typed,
    published: &'a Published,
    /// The published declarations a client cannot reconstruct yet.
    opaque: FxMap<u32, Refused>,
    /// The types that declarations name, and those that only bodies do.
    types: [bodies::TypeTable; 2],
    memo: bodies::Memo,
    /// Each written trait's member functions, in trait and member order:
    /// the trait's and the member's ordinals.
    trait_members: Vec<(u32, u32)>,
    /// Each published trait impl's index record (version 39).
    impl_index: Vec<super::index::ImplRow>,
    /// Each written member's owner record (version 39,
    /// [`super::index::OWNER_BYTES`]).
    member_index: Vec<[u32; 4]>,
    /// The ordinals of the declarations whose symbol a client may hold
    /// (version 40, [`super::index::holdable`]).
    held: Vec<u32>,
    /// How many closures hold each ([`crate::types::closure::nesting`]),
    /// once one is written.
    depths: std::cell::OnceCell<Vec<u32>>,
    /// Each written function's head flags ([`super::HEAD_PROVIDED`],
    /// [`super::HEAD_CONST`]), by definition.
    fn_flags: FxMap<u32, (u8, u8)>,
    /// The inline constants the template profile refuses, and why.
    inline_refused: FxMap<u32, Refused>,
    /// Each written inline constant's place among them, and their kinds and
    /// payloads ([`inlineconsts`]).
    inline_entry: FxMap<u32, u32>,
    inlines: Vec<(DeclKind, Vec<u8>)>,
    lowered: &'a Lowered<'a>,
    /// [`Lowered::inheriting`].
    inheriting: Option<&'a FxMap<(u32, u32), ()>>,
    /// [`Lowered::coherence`].
    marks: Option<&'a FxMap<u32, u8>>,
    /// Whether the crate checks integer operations for overflow.
    overflows: bool,
    /// The functions' hints for their generated code.
    hints: &'a FxMap<u32, u8>,
    following: checks::Following,
    /// Whether a template's types are encoded: its body's own regions
    /// are erased (the provider checked them; lowering ignores them).
    erase: bool,
    /// What the body being written names, and of those before for the next.
    named: Option<bodies::Named>,
    spare: Vec<bodies::Named>,
    /// The bodies, and the buffer of the last one written.
    templates: bodies::Bodies,
    scratch: Vec<u8>,
    /// A source core's function bodies by definition.
    body_of: &'a Ordinals,
    /// Its closures' bodies by closure, and the bodies (version 26).
    closure_body: &'a FxMap<u32, u32>,
    bodies: Option<&'a Templates<'a>>,
    /// Each closure's place among its declaration's, from 1.
    closure_places: std::cell::OnceCell<Vec<u32>>,
    /// The key of each closure that is written, as its type is first
    /// encoded, and the refused closures' capabilities.
    written_closures: FxMap<u32, super::bodies::Key>,
    closure_refused: FxMap<u32, Refused>,
    /// [`Templates::instances`].
    instances: &'a [(u32, crate::types::ty::List)],
    /// [`Templates::statics`].
    statics: Option<&'a FxMap<u32, ()>>,
    /// Each body's number in the reference's symbols (no closure body).
    body_number: &'a [u32],
    /// A source core's structs' inherent member functions.
    members: &'a FxMap<u32, Vec<u32>>,
    /// The first of each inherent impl's member functions and constants,
    /// by the impl's `Self` definition.
    inherent: &'a FxMap<u32, u32>,
    /// Each enum variant's declaration.
    variant_defs: &'a FxMap<u32, u32>,
    /// Whether the crate is a source core (generic nominal types).
    source: bool,
    /// A recording encoder (opacity discovery) notes every opacity
    /// query in `queried`. A type it encoded before asks again what its
    /// first encoding asked (`asks`, by record index in `asked`): what
    /// encoding it once more would. What a closure's or an inline
    /// constant's record asks is noted for it once (`parts`), and what
    /// names it asks for it ([`discovery`]).
    recording: bool,
    /// Whether function bodies' templates and their call sites' caller
    /// locations are written ([`Pass::Discovery`] leaves them out).
    whole: bool,
    /// Whether an immutable static's value did not travel packed.
    unvalued: bool,
    queried: std::cell::RefCell<Vec<u32>>,
    asks: Vec<u32>,
    parts: Vec<(u32, Vec<u32>)>,
    /// Caller locations: the expansion state locating template call
    /// sites, the line starts located so far, the lines section and the
    /// files section (each requested path once, with its index).
    expansion: &'a crate::expand::State,
    /// The line starts of the files its call sites are in, shared by
    /// every encoding pass.
    lines: &'a std::cell::RefCell<crate::expand::location::Lines>,
    site_lines: super::lines::Rows,
    /// The files of declarations and of sites in bodies.
    site_files: [bodies::Files; 2],
}

/// What an encoding of the declarations is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pass {
    /// The artifact's bytes.
    Final,
    /// The artifact's bytes if no payload is refused, each payload's
    /// opacity queries noted for discovery if one is.
    Recorded,
    /// The refusals and the queries alone: no function's body template
    /// and no call site is written, since neither refuses a declaration
    /// (a refused template is its function's own note).
    Discovery,
}

/// What a declaration's encoding needs beyond the encoder.
struct DeclCtx<'a> {
    /// Whether the crate is a source core publishing every definition.
    all: bool,
    prefix: &'a str,
    lowered: &'a Lowered<'a>,
}

impl Encoder<'_> {
    /// Whether published declaration `def` is opaque. A recording
    /// encoder notes the query: a later opacity of `def` refuses the
    /// payload being encoded.
    /// The heads of the published declarations, whose kinds and payload
    /// offsets are `records`: what a client reads of each without its
    /// payload. An opaque or hidden one's definition kind and namespace,
    /// a variant's enum and shape, and a struct's private inherent
    /// members' privacy.
    fn heads(
        &self,
        records: &[(DeclKind, u32)],
        coherence: Option<&FxMap<u32, u8>>,
        names: &mut super::pack::Names,
    ) -> Vec<Head> {
        let (k, published) = (self.k, self.published);
        let mut heads = Vec::with_capacity(records.len());
        let count = published.ordinal.count as usize;
        let decls = published.decls.iter().zip(&records[..count]);
        for (place, (&def, &(kind, payload))) in (0..).zip(decls) {
            if !published.ordinal.has(place) {
                let nameless = names.id(crate::names::intern::NameId(NONE), "");
                let mut head = Head::new(kind, nameless, ROOT, super::UNPUBLISHED);
                head.sub = listed(&HIDDEN_KINDS, DefKind::Label);
                heads.push(head);
                continue;
            }
            let d = &k.defs[def as usize];
            let name = names.of(d, k.name(d.name));
            let mut head = Head::new(kind, name, published.parent(k, def), payload);
            let value = match kind {
                DeclKind::Opaque => {
                    head.sub = listed(&OPAQUE_KINDS, d.kind);
                    d.ns == Ns::Value
                }
                DeclKind::Hidden => {
                    head.sub = listed(&HIDDEN_KINDS, d.kind);
                    d.ns == Ns::Value
                }
                DeclKind::Variant => {
                    let adts = &self.typed.adts;
                    let variant = adts.variants[adts.variant_of[&def] as usize];
                    if let TyKind::Adt { def: owner, .. } =
                        self.typed.types.kind(adts.adts[variant.adt as usize].ty)
                    {
                        head.link = published.ordinal[&owner];
                    }
                    head.flags |= match variant.shape {
                        crate::syntax::Shape::Record => 0,
                        crate::syntax::Shape::Unit => super::HEAD_UNIT,
                        crate::syntax::Shape::Tuple => super::HEAD_TUPLE,
                    };
                    false
                }
                DeclKind::Function => {
                    let (flags, marks) = self.fn_flags.get(&def).copied().unwrap_or_default();
                    head.flags |= flags;
                    head.sub = marks;
                    true
                }
                DeclKind::Const | DeclKind::Static | DeclKind::Constructor => true,
                _ => false,
            };
            head.flags |= u8::from(value) * super::HEAD_VALUE;
            if matches!(kind, DeclKind::Struct | DeclKind::Enum | DeclKind::Trait) {
                head.flags |= coherence.and_then(|c| c.get(&def)).copied().unwrap_or(0);
            }
            if matches!(kind, DeclKind::Struct | DeclKind::Enum | DeclKind::Variant)
                && d.flags & crate::names::DEF_OPEN != 0
            {
                head.flags |= super::HEAD_OPEN;
            }
            if kind == DeclKind::Static && k.is_thread_local(def) {
                head.flags |= super::HEAD_THREAD_LOCAL;
            }
            heads.push(head);
        }
        if let Some(inlines) = records.get(count..)
            && !inlines.is_empty()
        {
            let nameless = names.id(crate::names::intern::NameId(NONE), "");
            heads.extend(inlines.iter().map(|&head| self.inline_head(head, nameless)));
        }
        for &m in self.members.values().flatten() {
            if k.defs[m as usize].access != PUBLIC
                && let Some(ordinal) = published.ordinal.known(&m)
            {
                heads[ordinal as usize].flags |= super::HEAD_PRIVATE;
            }
        }
        heads
    }

    fn opaque_of(&self, def: u32) -> Option<Refused> {
        if self.recording {
            self.queried.borrow_mut().push(def);
        }
        self.opaque.get(&def).copied()
    }

    /// Writes non-opaque published declaration `def`'s payload to `w`:
    /// its kind, and the declaration a refusal makes opaque (itself, or
    /// a source core impl's trait: a client must not miss an impl).
    fn decl(
        &mut self,
        w: &mut Writer,
        def: u32,
        ctx: &DeclCtx<'_>,
    ) -> Result<(DeclKind, Option<(u32, Refused)>), Refused> {
        let (k, typed, all) = (self.k, self.typed, ctx.all);
        let d = &k.defs[def as usize];
        let at = w.position();
        let assoc = if all {
            Assoc::of(&typed.traits, def)
        } else {
            Assoc::None
        };
        // A source core's trait impl is its `Self` definition's
        // declaration.
        if all && typed.traits.impl_of.contains_key(&def) {
            return Ok(match self.impl_payload(w, def, ctx.lowered) {
                Ok(()) => (DeclKind::Impl, None),
                Err(missing) => {
                    w.buf.truncate(at as usize);
                    (DeclKind::Hidden, self.failed_impl(def, missing))
                }
            });
        }
        // An inherent impl is its `Self` definition's too.
        if let Some(&member) = self.inherent.get(&def) {
            return Ok(match self.inherent_payload(w, def, member, ctx.lowered) {
                Ok(()) => (DeclKind::Inherent, None),
                Err(missing) => {
                    w.buf.truncate(at as usize);
                    (DeclKind::Hidden, Some((def, missing)))
                }
            });
        }
        // A source core's private definition outside the declaration
        // kinds is its identity alone.
        if !self.published.is_public(def) && decl_kind(d.kind, assoc, all).is_err() {
            return Ok((DeclKind::Hidden, None));
        }
        let kind = decl_kind(d.kind, assoc, all)?;
        let refused = self
            .payload(w, def, kind, ctx.prefix, ctx.lowered)
            .err()
            .map(|missing| (def, missing));
        Ok((kind, refused))
    }

    /// Notes function or static `def`'s linker symbol if a client may
    /// hold it ([`super::index::holdable`]).
    fn note_symbol(&mut self, def: u32, symbol: &str) {
        if super::index::holdable(symbol.as_bytes())
            && let Some((_, ordinal)) = self.identity_of(def)
        {
            self.held.push(ordinal);
        }
    }

    /// Writes declaration `def`'s payload.
    fn payload(
        &mut self,
        w: &mut Writer,
        def: u32,
        kind: DeclKind,
        prefix: &str,
        lowered: &Lowered<'_>,
    ) -> Result<(), Refused> {
        let k = self.k;
        // A member whose impl does not travel does not.
        if let Some(impl_def) = self.typed.inherent_impls.get(&def)
            && self.inherent.contains_key(impl_def)
            && let Some(missing) = self.opaque_of(*impl_def)
        {
            return Err(missing);
        }
        match kind {
            DeclKind::Module | DeclKind::Foreign => {}
            DeclKind::Opaque | DeclKind::Hidden | DeclKind::Impl | DeclKind::Inherent => {
                return Err("opaque declarations in crate metadata");
            }
            DeclKind::Function => {
                let ty = self.def_ty(def)?;
                let TyKind::FnItem { sig, .. } = self.typed.types.kind(ty) else {
                    return Err("published functions of this kind in crate metadata");
                };
                let params = self.type_params(def, lowered)?;
                let preds = self.preds_of(def, lowered)?;
                let regions = self.item_regions(def)?;
                // A module function's symbol is its path, a module trait's
                // member's the trait's path and its name; a source core's
                // other member or nested function's is its body and
                // definition numbers (the reference's `b$BODY$d$DEF`).
                let member_path = || {
                    let &t = self.typed.traits.member_of.get(&def)?;
                    crate::lower::member_path(k, self.typed.traits.decls[t as usize].def, def)
                };
                // A function the unit defines for its clients is its
                // procedure's symbol (version 38).
                let provided = lowered.provided.contains_key(&def);
                let symbol = if k.foreign.contains_key(&def) || lowered.linkage.is_exported(def) {
                    lowered.linkage.symbol(k, def).to_owned()
                } else if let Some(name) = lowered.named.get(&def).filter(|_| provided) {
                    name.clone()
                } else if let Some(path) = crate::lower::defining_path(k, def).or_else(member_path)
                {
                    [prefix, "f$", &path].concat()
                } else if let Some(&at) = self.body_of.get(&def) {
                    // The reference spells a body's number too, which every
                    // body before it changes.
                    match super::numbers::in_symbols(k, self.typed) {
                        Some(declarations) => {
                            [prefix, "d$", &declarations.number(def).to_string()].concat()
                        }
                        None => format!(
                            "{prefix}b${}$d${}",
                            self.body_number[at as usize],
                            self.published.number(def)
                        ),
                    }
                } else if self.typed.traits.member_of.contains_key(&def) {
                    // A required trait method has no procedure.
                    String::new()
                } else {
                    return Err("published nested functions in crate metadata");
                };
                let results = self.result_records(def)?;
                let sig = match self.typed.opaques.revealed.get(&def) {
                    Some(&NONE) => return Err(HIDDEN_LIFETIMES),
                    revealed => self.encode(revealed.copied().unwrap_or(sig))?,
                };
                self.note_symbol(def, &symbol);
                w.str(&symbol);
                w.u32(sig);
                // 0 runtime, 1 `const fn`, 2 comptime, 3 promotable.
                let comptime = lowered.comptime.is_some_and(|c| c.contains_key(&def));
                let promotable = lowered.promotable.is_some_and(|p| p.contains_key(&def));
                let tracked = if self.typed.callers.tracked.contains_key(&def) {
                    super::TRACKED
                } else {
                    0
                };
                let features = self.typed.fn_features.get(&def).copied();
                let traits = &self.typed.traits;
                let called = (traits.member_of.get(&def))
                    .and_then(|&t| traits.lang_of(traits.decls[t as usize].def))
                    .is_some_and(|lang| lang.callable_kind().is_some());
                let sited = match called || tracked != 0 {
                    true => super::SITED,
                    false => 0,
                };
                let flags = tracked
                    | sited
                    | features.map_or(0, |_| super::TARGET_FEATURES)
                    | (u8::from(!results.is_empty()) * super::RESULTS);
                let mode = match (comptime, promotable) {
                    (true, _) => 2,
                    (false, true) => 3,
                    _ => u8::from(
                        is_const_fn(k, def) || self.typed.traits.const_inherent.contains_key(&def),
                    ),
                };
                w.u8(flags | mode);
                if sited != 0 {
                    let d = k.defs[def as usize];
                    let site = self.located((d.file, d.node), true);
                    let (file, line, column) =
                        site.ok_or("unplaced functions in crate metadata")?;
                    w.u32(file);
                    w.u32(self.site_lines.add([line]));
                    w.u32(column);
                }
                // What the constant evaluator may run keeps its template.
                let evaluated = mode != 0 || self.typed.const_callable(k, def);
                // A source core's bodiless module function is a declared
                // intrinsic (the parser admits no other): 1; one written
                // with a fallback body is 2 (version 33).
                let bodiless = k.no_core
                    && !k.foreign.contains_key(&def)
                    && crate::lower::module_level(k, def)
                    && !has_body(k, def);
                let provided = provided
                    || self.published.row_zero && self.published.defines(k, self.typed, def);
                let head = (u8::from(provided) * super::HEAD_PROVIDED)
                    | (u8::from(evaluated) * super::HEAD_CONST)
                    | (u8::from(bodiless) * super::HEAD_INTRINSIC)
                    | (u8::from(crate::types::is_default(k, def)) * super::HEAD_DEFAULT);
                let hints = lowered.linkage.hints.get(&def).copied().unwrap_or(0);
                let mut marks = lowered
                    .coherence
                    .and_then(|c| c.get(&def))
                    .map_or(0, |&m| m)
                    | hints << super::HEAD_HINTS;
                let copied = provided
                    && (lowered.source).is_some_and(|(profile, _)| super::is_hosted(profile))
                    && self
                        .body_of
                        .get(&def)
                        .zip(self.bodies)
                        .is_some_and(|(&at, t)| {
                            super::copied::copied(&self.typed.types, t.bodies, at as usize, hints)
                        });
                if provided && self.follows(def) {
                    marks |= super::HEAD_FOLLOWS;
                }
                let follows = marks & (super::HEAD_INHERITS | super::HEAD_FOLLOWS) != 0;
                if let Some(f) = features {
                    w.u64(f.set.0 as u64);
                    w.u64((f.set.0 >> 64) as u64);
                    w.u8(u8::from(f.safe));
                }
                super::write_must_use(w, must_use(lowered, def));
                // A source core's body template; an exported or foreign
                // function is its procedure, and so is a provided one
                // but to the constant evaluator (version 38), to a client
                // that copies it and to one with other overflow checks
                // than those it or what it calls inherited (version 41).
                let at = (self.body_of.get(&def))
                    .filter(|_| !k.foreign.contains_key(&def) && !lowered.linkage.is_exported(def))
                    .filter(|_| !provided || evaluated || copied || follows)
                    .filter(|_| self.whole);
                match (at, &lowered.templates) {
                    (Some(&at), Some(templates)) => {
                        match self.template(templates, (def, at)) {
                            Ok(()) => {
                                w.u8(1);
                                marks |= u8::from(copied) * super::HEAD_COPIED;
                            }
                            Err(missing) => {
                                // (Its types stay: records are shared.)
                                match provided && !evaluated {
                                    true => w.u8(0),
                                    false => {
                                        w.u8(2);
                                        w.str(missing);
                                    }
                                }
                            }
                        }
                    }
                    _ => w.u8(0),
                }
                self.fn_flags.insert(def, (head, marks));
                super::write_params(w, &params);
                let fallback = self.typed.traits.fallback_intrinsics.contains_key(&def);
                w.u8(if bodiless { 1 } else { 2 * u8::from(fallback) });
                super::write_preds(w, &preds);
                nominal::write_item_regions(w, &regions);
                if !results.is_empty() {
                    super::results::write(w, &results);
                }
            }
            DeclKind::Struct => self.struct_payload(w, def, must_use(lowered, def), lowered)?,
            DeclKind::Enum => self.enum_payload(w, def, must_use(lowered, def), lowered)?,
            DeclKind::Variant => self.variant_payload(w, def)?,
            DeclKind::Trait | DeclKind::TraitAlias => self.trait_payload(w, def, lowered)?,
            DeclKind::AssocType => self.assoc_payload(w, def, lowered)?,
            DeclKind::Alias => self.alias_payload(w, def, lowered)?,
            DeclKind::Constructor => {
                // A struct's constructor names its struct (an enum's
                // variant constructors are its variants').
                let adts = &self.typed.adts;
                let v = adts
                    .variant_of
                    .get(&def)
                    .ok_or("published constructors of this kind in crate metadata")?;
                let adt = adts.adts[adts.variants[*v as usize].adt as usize];
                let TyKind::Adt { def: owner, .. } = self.typed.types.kind(adt.ty) else {
                    return Err("published constructors of this kind in crate metadata");
                };
                if adt.is_enum {
                    return Err("published enums in crate metadata");
                }
                if let Some(missing) = self.opaque_of(owner) {
                    return Err(missing);
                }
                let &ordinal = self
                    .published
                    .ordinal
                    .get(&owner)
                    .ok_or("constructors of unpublished structs in crate metadata")?;
                w.u32(ordinal);
            }
            DeclKind::Const => {
                let ty = self.def_ty(def)?;
                let value = lowered.constants.get(&def).filter(|_| scalar_const(ty));
                // A source core's constant without a scalar value travels
                // as its initializer's template (version 24), which its
                // client evaluates as its own.
                let init = match (value, self.body_of.get(&def), &lowered.templates) {
                    (None, Some(&at), Some(templates)) if self.source => {
                        self.template(templates, (def, at))?;
                        true
                    }
                    _ => false,
                };
                // A trait's constant without a default is its declaration
                // alone.
                let declaration = self.source
                    && self.typed.traits.member_of.contains_key(&def)
                    && !self.body_of.contains_key(&def);
                if value.is_none() && !init && !declaration {
                    return Err(match scalar_const(ty) {
                        true => "constants without a scalar value in crate metadata",
                        false => "aggregate constants in crate metadata",
                    });
                }
                let t = self.encode(ty)?;
                w.u32(t);
                match value {
                    Some(value) => {
                        w.u8(1);
                        w.bytes(value);
                    }
                    None => w.u8(0),
                }
                w.u8(u8::from(init));
                let params = match self.source {
                    true => self.type_params(def, lowered)?,
                    false => Vec::new(),
                };
                super::write_params(w, &params);
                let regions = self.item_regions(def)?;
                nominal::write_item_regions(w, &regions);
                // A templated aggregate constant's value too (version 31),
                // for its client's typer.
                let image = (value.is_none() && init)
                    .then(|| lowered.constants.get(&def))
                    .flatten();
                let none = &mut |_, _| None;
                match image.and_then(|image| super::value::pack(self.typed, ty, image, none)) {
                    Some(leaves) => {
                        w.u8(1);
                        w.bytes(&leaves);
                    }
                    None => w.u8(0),
                }
            }
            DeclKind::Static => {
                let ty = self.def_ty(def)?;
                // A source core's nested static is its number's, when
                // its unit defines it.
                let path = crate::lower::defining_path(k, def);
                let nested = (lowered.templates.as_ref())
                    .filter(|t| self.source && t.statics.contains_key(&def));
                // An exported or foreign static is its exact linker
                // name, as a function is.
                let exact = k.foreign.contains_key(&def) || lowered.linkage.is_exported(def);
                let symbol = match (path, nested) {
                    (None, None) => return Err("published nested statics in crate metadata"),
                    _ if exact => lowered.linkage.symbol(k, def).to_owned(),
                    (Some(path), _) => [prefix, "s$", &path].concat(),
                    (None, Some(t)) => {
                        crate::lower::nested_static_symbol(k, prefix, t.unnumbered, def)
                    }
                };
                let t = self.encode(ty)?;
                let mutable = crate::lower::static_is_mut(k, def);
                self.note_symbol(def, &symbol);
                w.str(&symbol);
                w.u32(t);
                // An immutable static's value, which a client's constants
                // read (`const X: u8 = dep::TABLE[1];`).
                let image = lowered.constants.get(&def).filter(|_| !mutable);
                // Its pointers name their published targets (version 32).
                // An opaque target (its type outside the profile) leaves
                // the value unpacked: a client declares every target.
                let pointers = lowered.pointers.get(&def);
                let pointer = &mut |offset: u64, referent: TyId| {
                    let &(_, target, addend) = pointers?.iter().find(|p| p.0 == offset)?;
                    if self.opaque_of(target).is_some() {
                        return None;
                    }
                    let identity = self.identity_of(target)?;
                    let target_ty = self.def_ty(target).ok()?;
                    let path = super::value::path_of(self.typed, target_ty, referent, addend)?;
                    Some(super::value::write_pointer(identity, addend, &path))
                };
                let value =
                    image.and_then(|image| super::value::pack(self.typed, ty, image, pointer));
                // Any other value a client's constants may read is its
                // initializer's (version 41, `constructor-callbacks`).
                let read = value.is_none() && !mutable && !k.foreign.contains_key(&def);
                self.unvalued |= read;
                let interior = || self.typed.layouts.get(ty).interior_mutable();
                let init = match (&lowered.templates, self.body_of.get(&def)) {
                    (Some(templates), Some(&at)) if read && self.whole && !interior() => {
                        self.template(templates, (def, at)).is_ok()
                    }
                    _ => false,
                };
                // Its mutability, whether it is a foreign static (version
                // 30), whose value no constant reads, and which of the
                // two its value travels as.
                w.u8(u8::from(mutable)
                    | u8::from(k.foreign.contains_key(&def)) << 1
                    | u8::from(value.is_some()) << 2
                    | u8::from(init) << 3);
                if let Some(value) = &value {
                    w.bytes(value);
                }
            }
        }
        Ok(())
    }

    /// Writes body `at` of `t` as `def`'s: a function's, or (version 24) a
    /// constant's initializer, whose signature is
    /// [`super::template::NO_DEF`].
    fn template(&mut self, t: &Templates<'_>, (def, at): (u32, u32)) -> Result<(), Refused> {
        let ordinal = *(self.published.ordinal.get(&def)).ok_or("unpublished bodies")?;
        self.body((ordinal, 0), |e, w| e.body_template(w, t, at as usize))
    }

    /// Writes body `at` of `t` as a template to `w`.
    fn body_template(
        &mut self,
        w: &mut Writer,
        t: &Templates<'_>,
        at: usize,
    ) -> Result<(), Refused> {
        let b = t.bodies;
        let [locals, values, stmts, blocks, projections] = b.ranges(at);
        let record = b.bodies[at];
        let signature = match record.kind {
            crate::bodies::BodyKind::Function { signature } => signature,
            crate::bodies::BodyKind::Initializer(_) => NONE,
        };
        let file = record.source.0;
        let promoted = |node: u32| t.promoted.contains_key(&crate::names::node_key(file, node));
        let (origin, literal) = (|node| (file, node), |literal| (file, literal));
        let (inherits, ended) = match record.closure {
            NONE => (self.inherits_checks(record.def), NONE),
            closure => {
                let rec = &self.typed.closures.recs[closure as usize];
                let generated = self.typed.types.closures[closure as usize].generated;
                let ended = generated.map_or(NONE, |_| record.source.1);
                (self.inherits(rec.file, rec.node), ended)
            }
        };
        // The number of the body itself counts those that no client sees.
        let declaration = self.published.ordinal.known(&record.def);
        let view = super::template::BodyView {
            body: declaration.unwrap_or(super::ROOT),
            file,
            origin: &origin,
            numbered: false,
            literal: &literal,
            signature,
            result: record.result,
            locals: &b.locals[locals],
            values: &b.values[values],
            stmts: &b.stmts[stmts.clone()],
            blocks: &b.blocks[blocks],
            projections: &b.projections[projections],
            scalars: &b.scalars,
            args: &b.args,
            first_stmt: stmts.start as u32,
            promoted: &promoted,
            view_binds: &b.view_binds,
            overflows: self.overflows || inherits,
            ended,
        };
        if let Some(body) = t.expanded.get(&(at as u32)) {
            let named = self.named.as_ref().map(bodies::Named::mark);
            let mark = w.buf.len();
            if self.expanded_template(w, t, &view, body).is_ok() {
                return Ok(());
            }
            // What it calls is not all published.
            w.buf.truncate(mark);
            if let (Some(names), Some(mark)) = (&mut self.named, named) {
                names.back(mark);
            }
        }
        super::template::write(w, &view, self)
    }

    /// The `(crate, ordinal)` identity of a definition the artifact
    /// publishes or imports.
    fn identity_of(&self, def: u32) -> Option<(u32, u32)> {
        match self.published.ordinal.get(&def) {
            Some(&o) => Some((0, o)),
            None => self.k.imported.origin(def).map(|(c, o)| (c + 1, o)),
        }
    }

    fn def_ty(&self, def: u32) -> Result<TyId, Refused> {
        let at = self.typed.def_types.binary_search_by_key(&def, |&(d, _)| d);
        at.map(|at| self.typed.def_types[at].1)
            .map_err(|_| "untyped declarations in crate metadata")
    }

    /// Generic `def`'s type parameters (ordinal, sizedness and built-in
    /// bounds): a source core's. A function's and a nominal type's
    /// lifetimes and outlives predicates travel with them (version 12,
    /// [`Self::fn_regions`], [`Self::region_generics`]); a trait's or an
    /// impl's outlives predicates and const parameters are outside the
    /// profile. Its trait predicates are [`Self::preds_of`].
    fn type_params(
        &mut self,
        def: u32,
        lowered: &Lowered<'_>,
    ) -> Result<Vec<super::ParamRecord>, Refused> {
        const GENERIC: Refused = "generic function templates in crate metadata";
        let Some(g) = self.typed.generics.get(&def) else {
            return Ok(Vec::new());
        };
        if matches!(
            self.k.defs[def as usize].kind,
            DefKind::Trait | DefKind::SelfType
        ) && g.predicates.0 != g.predicates.1
        {
            return Err(GENERIC);
        }
        let typed = self.typed;
        let first = g.params.0 as usize;
        let params = typed.params_of(def);
        if params.is_empty() {
            return Ok(Vec::new());
        }
        if lowered.templates.is_none() {
            return Err(GENERIC);
        }
        let mut records = Vec::with_capacity(params.len());
        for (at, p) in params.iter().enumerate() {
            // A const parameter of a primitive type (version 15), or of
            // another value type by its record (version 28: core's
            // `const ORD: AtomicOrdering`).
            let (const_prim, const_ty) = match p.is_const() {
                false => (super::NOT_CONST, super::NO_DEFAULT),
                true => match typed.types.kind(p.ty) {
                    TyKind::Prim(prim) => (prim, super::NO_DEFAULT),
                    _ => (super::CONST_TYPED, self.encode(p.ty)?),
                },
            };
            let &ordinal = self.published.ordinal.get(&p.def).ok_or(GENERIC)?;
            let sized = !typed.types.is_unsized_param(p.def);
            let bits = typed.adts.param_bounds.get(&p.def).copied().unwrap_or(0);
            // A parameter's elaborated default (version 25), a const
            // parameter's as a const term. One of a struct or enum type,
            // whose values have no record, is left out: a use in another
            // crate writes the argument.
            let default = match typed.param_defaults.get(first + at) {
                Some(&ty)
                    if p.default != NONE && ty < NONE - 1 && const_prim != super::CONST_TYPED =>
                {
                    self.encode(ty)?
                }
                _ => super::NO_DEFAULT,
            };
            records.push(super::ParamRecord {
                ordinal,
                sized,
                synthetic: crate::types::generics::is_synthetic(self.k, p),
                bits,
                const_prim,
                const_ty,
                default,
            });
        }
        Ok(records)
    }

    /// A function's lifetimes ([`nominal::ItemRegions`]) and its outlives
    /// predicates (version 12).
    fn item_regions(&mut self, def: u32) -> Result<nominal::ItemRegions, Refused> {
        let typed = self.typed;
        let g = typed.generics.get(&def).copied().unwrap_or_default();
        let early = typed.lifetimes[g.lifetimes.0 as usize..g.lifetimes.1 as usize]
            .iter()
            .map(|l| l.early)
            .collect();
        Ok(nominal::ItemRegions {
            early,
            outer: typed.outer_lifetimes(def),
            order: typed.early_order.get(&def).cloned().unwrap_or_default(),
            outlives: self.outlives(g.predicates)?,
        })
    }

    /// The outlives predicates of range `range` of [`Typed::predicates`].
    fn outlives(
        &mut self,
        (a, b): (u32, u32),
    ) -> Result<Vec<(nominal::OutlivesSubject, u32)>, Refused> {
        self.outlives_of(&self.typed.predicates[a as usize..b as usize])
    }

    fn outlives_of(
        &mut self,
        predicates: &[crate::types::Predicate],
    ) -> Result<Vec<(nominal::OutlivesSubject, u32)>, Refused> {
        let mut outlives = Vec::with_capacity(predicates.len());
        for p in predicates {
            let subject = match p.subject {
                crate::types::Subject::Region(r) => {
                    nominal::OutlivesSubject::Region(self.region_word(r)?)
                }
                crate::types::Subject::Type(t) => nominal::OutlivesSubject::Type(self.encode(t)?),
            };
            outlives.push((subject, self.region_word(p.bound)?));
        }
        Ok(outlives)
    }

    /// A nominal type's lifetimes' variances and outlives predicates
    /// (version 12).
    fn region_generics(
        &mut self,
        def: u32,
        lowered: &Lowered<'_>,
    ) -> Result<nominal::RegionGenerics, Refused> {
        let typed = self.typed;
        let g = typed.generics.get(&def).copied().unwrap_or_default();
        let count = g.lifetimes.1 - g.lifetimes.0;
        let preds = self.preds_of(def, lowered)?;
        if count == 0 {
            return Ok(nominal::RegionGenerics {
                preds,
                ..Default::default()
            });
        }
        let variances = typed.variances_of(def).to_vec();
        if variances.len() != count as usize {
            return Err("generic nominal types in crate metadata");
        }
        Ok(nominal::RegionGenerics {
            variances,
            outlives: self.outlives(g.predicates)?,
            preds,
        })
    }

    /// The outlives predicates of trait `def`'s or an impl's (its `Self`
    /// definition's) header.
    fn header_outlives(
        &mut self,
        def: u32,
    ) -> Result<Vec<(nominal::OutlivesSubject, u32)>, Refused> {
        match self.typed.header_outlives.get(&def) {
            Some(preds) => self.outlives_of(preds),
            None => Ok(Vec::new()),
        }
    }

    /// Region `r`'s raw word: `'static` or a bound region; an inference
    /// region is outside the profile, but erased in a body template.
    fn region_word(&self, r: crate::types::ty::Region) -> Result<u32, Refused> {
        match r.raw() {
            raw if super::region_ok(raw) => Ok(raw),
            _ if self.erase => Ok(0),
            _ => Err("early-bound regions in crate metadata"),
        }
    }

    /// A list of raw region words (a type's or application's lifetime
    /// arguments), checked as [`Self::region_word`].
    fn region_words(&self, args: crate::types::ty::List) -> Result<Vec<u32>, Refused> {
        let words = self.typed.types.list(args);
        words
            .iter()
            .map(|&raw| self.region_word(crate::types::ty::Region::from_raw(raw)))
            .collect()
    }

    /// Whether `t` is one of the source core's sizing traits (`Sized`,
    /// `MetaSized`, `PointeeSized`), which a parameter's sizedness
    /// already says.
    fn is_sizing(&self, lowered: &Lowered<'_>, t: u32) -> bool {
        let sizing = |item: &str| matches!(item, "sized" | "meta_sized" | "pointee_sized");
        // A library's are the core's it imports.
        (self.k.imported.role_of(super::LANG_ROLE, t)).is_some_and(sizing)
            || lowered.source.is_some_and(|(_, roles)| {
                (roles.lang.iter()).any(|&(at, d)| {
                    d == t && sizing(crate::sysroot::roles::LANG_ITEMS[usize::from(at)].0)
                })
            })
    }

    /// Item `def`'s trait predicates but the sizing ones.
    fn preds_of(
        &mut self,
        def: u32,
        lowered: &Lowered<'_>,
    ) -> Result<Vec<super::PredRecord>, Refused> {
        let (a, b) = self
            .typed
            .traits
            .pred_range
            .get(&def)
            .copied()
            .unwrap_or((0, 0));
        self.pred_records(a..b, lowered)
    }

    fn pred_records(
        &mut self,
        preds: impl Iterator<Item = u32>,
        lowered: &Lowered<'_>,
    ) -> Result<Vec<super::PredRecord>, Refused> {
        let mut out = Vec::new();
        for at in preds {
            let tref = self.typed.traits.preds[at as usize].tref;
            if !self.is_sizing(lowered, tref.def) {
                let mut record = self.pred_record(tref)?;
                record.constness = crate::types::pred_constness(self.k, self.typed, at);
                out.push(record);
            }
        }
        Ok(out)
    }

    /// Function `def`'s opaque results, in declaration order (none when
    /// its signature reveals them).
    fn result_records(&mut self, def: u32) -> Result<Vec<ResultRecord>, Refused> {
        let typed = self.typed;
        let Some(owned) = typed.opaques.owned.get(&def) else {
            return Ok(Vec::new());
        };
        if typed.opaques.revealed.contains_key(&def) {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for &id in owned {
            let decl = &typed.opaques.decls[id as usize];
            let mut preds = Vec::with_capacity(decl.refs.len());
            for &tref in &decl.refs {
                let mut pred = self.pred_record(tref)?;
                if decl.const_traits.contains(&tref.def) {
                    pred.constness = crate::syntax::BOUND_MAYBE_CONST;
                }
                preds.push(pred);
            }
            let published = typed.opaques.published.get(&id).copied();
            let hidden = match published.or_else(|| typed.opaques.hidden_regions(&typed.types, id))
            {
                Some(NONE) => return Err(HIDDEN_LIFETIMES),
                Some(t) => Some(self.encode(t)?),
                None => None,
            };
            out.push(ResultRecord {
                app: self.encode(decl.app)?,
                bits: typed.adts.opaque_bits[id as usize],
                preds,
                quantified: decl.quantified.clone(),
                outlives: (decl.outlives.iter())
                    .map(|&r| self.region_word(r))
                    .collect::<Result<_, _>>()?,
                hidden,
            });
        }
        Ok(out)
    }

    /// A trait application's record: the trait's identity and its type
    /// arguments (`Self` first).
    fn pred_record(
        &mut self,
        tref: crate::types::traits::TraitRef,
    ) -> Result<super::PredRecord, Refused> {
        let args = self.region_words(tref.args)?;
        if let Some(missing) = self.opaque_of(tref.def) {
            return Err(missing);
        }
        let (krate, ordinal) = self
            .identity_of(tref.def)
            .ok_or("foreign trait predicates in crate metadata")?;
        let targs = self.typed.types.list(tref.targs).to_vec();
        let targs = targs
            .into_iter()
            .map(|t| self.encode(t))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(super::PredRecord {
            krate,
            ordinal,
            args,
            targs,
            constness: crate::syntax::BOUND_PLAIN,
        })
    }

    /// A source core's trait: its `Self`, auto flag, language item,
    /// lifetime count, parameters, supertraits and member functions.
    /// Associated types and constants are outside the profile.
    fn trait_payload(
        &mut self,
        w: &mut Writer,
        def: u32,
        lowered: &Lowered<'_>,
    ) -> Result<(), Refused> {
        let traits = &self.typed.traits;
        let &at = traits
            .of_def
            .get(&def)
            .ok_or("published traits of this kind in crate metadata")?;
        let t = &traits.decls[at as usize];
        // Its constants' declarations (version 24).
        let consts = t
            .consts
            .iter()
            .map(|c| self.published.ordinal.get(c).copied())
            .collect::<Option<Vec<u32>>>();
        let consts = consts.ok_or("associated items of published traits in crate metadata")?;
        let (self_def, auto, lifetimes, members) =
            (t.self_def, t.auto, t.lifetimes, t.members.clone());
        let assoc = t
            .assoc
            .iter()
            .map(|a| self.published.ordinal.get(a).copied())
            .collect::<Option<Vec<u32>>>();
        let assoc = assoc.ok_or("associated items of published traits in crate metadata")?;
        // A trait whose associated type is opaque is too (version 12).
        if let Some(missing) = t.assoc.iter().find_map(|&a| self.opaque_of(a)) {
            return Err(missing);
        }
        let &self_ordinal = self
            .published
            .ordinal
            .get(&self_def)
            .ok_or("published traits of this kind in crate metadata")?;
        let params = self.type_params(def, lowered)?;
        let (a, b) = self
            .typed
            .traits
            .supers
            .get(&def)
            .copied()
            .unwrap_or((0, 0));
        // A `where Self: B` states a supertrait too; the rest are on other
        // subjects.
        let traits = &self.typed.traits;
        let own = (traits.where_supers.get(&def)).map_or(&[][..], Vec::as_slice);
        let supers = self.pred_records((a..b).chain(own.iter().copied()), lowered)?;
        let (from, to) = traits.pred_range.get(&def).copied().unwrap_or((a, b));
        let rest = (from..to).filter(|at| !(a..b).contains(at) && !own.contains(at));
        let wheres = self.pred_records(rest, lowered)?;
        let outlives = self.header_outlives(def)?;
        let k = self.k;
        let members = members
            .iter()
            .map(|&m| {
                let optout = if self.typed.object_optouts.contains_key(&m) {
                    super::MEMBER_OPTOUT
                } else {
                    0
                };
                let nonconst = if self.typed.traits.nonconst_members.contains_key(&m) {
                    super::MEMBER_NONCONST
                } else {
                    0
                };
                let provided = if has_body(k, m) {
                    super::MEMBER_PROVIDED
                } else {
                    0
                };
                let flags = crate::types::finals::member_flags(k, m) | optout | nonconst | provided;
                self.published
                    .ordinal
                    .get(&m)
                    .map(|&o| (o, flags))
                    .ok_or("published traits of this kind in crate metadata")
            })
            .collect::<Result<Vec<_>, _>>()?;
        // Its objects' inherent members and its dyn compatibility.
        let inherent = self.member_records(def)?;
        let verdict = match self.typed.dyn_verdicts.get(&def) {
            Some(&Some((item, code))) => {
                let item = self.identity_of(item);
                Some((
                    item.ok_or("published traits of this kind in crate metadata")?,
                    code,
                ))
            }
            _ => None,
        };
        w.u32(self_ordinal);
        w.u8(u8::from(auto));
        w.u8(u8::from(crate::types::finals::trait_unsafety(k, def)));
        let deny = self.typed.traits.deny_explicit.contains_key(&def);
        let directives = self.typed.directives.get(&def);
        w.u8(u8::from(self.typed.traits.const_items.contains_key(&def))
            | u8::from(deny) << 1
            | u8::from(directives.is_some()) << 2
            | u8::from(must_use(lowered, def).is_some()) << 3);
        w.u32(lifetimes);
        super::write_params(w, &params);
        super::write_preds(w, &supers);
        super::write_preds(w, &wheres);
        nominal::write_outlives(w, &outlives);
        w.u32(members.len() as u32);
        let own = self.published.ordinal[&def];
        for (m, flags) in members {
            w.u32(m);
            w.u8(flags);
            self.trait_members.push((own, m));
            self.member_index
                .push(super::index::trait_owner_row(m, own));
        }
        w.u32(assoc.len() as u32);
        assoc.iter().for_each(|&a| w.u32(a));
        w.u32(consts.len() as u32);
        for &c in &consts {
            w.u32(c);
            self.trait_members.push((own, c));
            self.member_index
                .push(super::index::trait_owner_row(c, own));
        }
        (self.member_index).extend(
            inherent
                .iter()
                .map(|m| super::index::inherent_owner_row((0, own), m)),
        );
        super::nominal::write_members(w, &inherent);
        match verdict {
            Some((item, code)) => {
                w.u8(1);
                w.u32(item.0);
                w.u32(item.1);
                w.u8(code);
            }
            None => w.u8(0),
        }
        if let Some(directives) = directives {
            w.u32(directives.len() as u32);
            for (rustc, text) in directives {
                w.u8(u8::from(*rustc));
                w.str(text);
            }
        }
        if let Some(message) = must_use(lowered, def) {
            super::write_must_use(w, Some(message));
        }
        Ok(())
    }

    /// A source core's trait's associated type declaration (version 12):
    /// its trait and built-in result bounds. A family, an outlives bound
    /// or a user trait bound is outside the profile.
    fn assoc_payload(
        &mut self,
        w: &mut Writer,
        def: u32,
        lowered: &Lowered<'_>,
    ) -> Result<(), Refused> {
        const KIND: Refused = "associated types of this kind in crate metadata";
        let traits = &self.typed.traits;
        let &at = traits.assoc_of.get(&def).ok_or(KIND)?;
        let owner = traits.decls[at as usize].def;
        // An opaque trait's associated types are too.
        if let Some(missing) = self.opaque_of(owner) {
            return Err(missing);
        }
        let &ordinal = self.published.ordinal.get(&owner).ok_or(KIND)?;
        let outlives = traits.assoc_outlives.get(&def).cloned().unwrap_or_default();
        let outlives = outlives
            .into_iter()
            .map(|r| self.region_word(r))
            .collect::<Result<Vec<u32>, _>>()?;
        let adts = &self.typed.adts;
        let (bits, supers) = (
            adts.assoc_bits.get(&def).copied().unwrap_or(0),
            adts.assoc_supers.get(&def).copied().unwrap_or(0),
        );
        let preds = self.preds_of(def, lowered)?;
        let family = match self.typed.traits.families.get(&def) {
            Some(f) => Some(nominal::FamilyRecord {
                regions: f.regions,
                params: self.family_params(def, lowered)?,
                preds: self.pred_records(f.preds.0..f.preds.1, lowered)?,
                outlives: self.outlives_of(&f.outlives)?,
            }),
            None => None,
        };
        w.u32(ordinal);
        w.u8(bits);
        w.u8(supers);
        super::write_preds(w, &preds);
        super::write_regions(w, &outlives);
        nominal::write_family(w, family.as_ref());
        Ok(())
    }

    /// Generic associated type `def`'s parameters, its trait's or impl's
    /// first, or none when it declares none of its own.
    fn family_params(
        &mut self,
        def: u32,
        lowered: &Lowered<'_>,
    ) -> Result<Vec<super::ParamRecord>, Refused> {
        match self.typed.types.family_counts(def).1 {
            0 => Ok(Vec::new()),
            _ => self.type_params(def, lowered),
        }
    }

    /// A source core's type alias (version 24): its target over its type
    /// parameters and its lifetime count. An alias no use elaborated has
    /// no target.
    fn alias_payload(
        &mut self,
        w: &mut Writer,
        def: u32,
        lowered: &Lowered<'_>,
    ) -> Result<(), Refused> {
        const ALIAS: Refused = "published type aliases in crate metadata";
        let ty = self.def_ty(def).map_err(|_| ALIAS)?;
        let params = self.type_params(def, lowered)?;
        let g = self.typed.generics.get(&def).copied().unwrap_or_default();
        let t = self.encode(ty)?;
        w.u32(t);
        super::write_params(w, &params);
        w.u32(g.lifetimes.1 - g.lifetimes.0);
        Ok(())
    }

    /// A source core's trait impl at its `Self` definition `self_def`:
    /// its application, polarity, parameters, predicates and members. The
    /// declaration trait impl `def`'s refusal makes opaque: its trait, as
    /// a client must not miss an impl; or (version 24) the impl itself,
    /// dropped, when its `Self` is an opaque nominal type no client names
    /// (or its trait is not published). A dropped impl's head is hidden.
    /// An impl of an opaque trait makes nothing opaque.
    fn failed_impl(&self, def: u32, missing: Refused) -> Option<(u32, Refused)> {
        let traits = &self.typed.traits;
        let imp = &traits.impls[traits.impl_of[&def] as usize];
        let trait_def = imp.tref.def;
        let head = match self
            .typed
            .types
            .list(imp.tref.targs)
            .first()
            .map(|&t| self.typed.types.kind(t))
        {
            Some(TyKind::Adt { def, .. }) => Some(def),
            _ => None,
        };
        if head.is_some_and(|h| self.opaque_of(h).is_some())
            || !traits.of_def.contains_key(&trait_def)
        {
            return Some((def, missing));
        }
        self.opaque_of(trait_def)
            .is_none()
            .then_some((trait_def, missing))
    }

    fn impl_payload(
        &mut self,
        w: &mut Writer,
        self_def: u32,
        lowered: &Lowered<'_>,
    ) -> Result<(), Refused> {
        const KIND: Refused = "trait impls of this kind in crate metadata";
        let traits = &self.typed.traits;
        let at = traits.impl_of[&self_def];
        let imp = &traits.impls[at as usize];
        // Its trait's declarations, by their ordinals in the trait's
        // crate (version 41: another crate's trait).
        let trait_crate = self.identity_of(imp.tref.def).ok_or(KIND)?.0;
        let of_trait = |e: &Self, def: u32| {
            let (krate, ordinal) = e.identity_of(def)?;
            (krate == trait_crate).then_some(ordinal)
        };
        // Each associated constant's definition (version 24), `u32::MAX`
        // for its trait's default.
        let published = |def: u32| match def {
            NONE => Some(u32::MAX),
            def => self.published.ordinal.get(&def).copied(),
        };
        let consts = (imp.consts.iter())
            .map(|&(decl, own)| Some((of_trait(self, decl)?, published(own)?)))
            .collect::<Option<Vec<_>>>()
            .ok_or(KIND)?;
        let (tref, negative, lifetimes, members) = (
            imp.tref,
            traits.negative.contains_key(&at),
            imp.lifetimes,
            imp.members.clone(),
        );
        // Each associated type's definition (version 12): the trait's
        // declaration, the impl's definition and its type over the impl's
        // parameters.
        let mut assoc = Vec::with_capacity(imp.assoc.len());
        for (decl, own) in imp.assoc.clone() {
            let &ty = self.typed.traits.assoc_ty.get(&own).ok_or(KIND)?;
            let decl = of_trait(self, decl).ok_or(KIND)?;
            let &ordinal = self.published.ordinal.get(&own).ok_or(KIND)?;
            let params = self.family_params(own, lowered)?;
            assoc.push((decl, ordinal, self.encode(ty)?, params));
        }
        // Its `Self`'s nominal head, for the impl index: an aggregate,
        // or an object's principal trait.
        let types = &self.typed.types;
        let records = &self.typed.adts;
        // A destructor, its record's: the parameters it leaves alone.
        let destroyed = match types.list(tref.targs).first().map(|&s| types.kind(s)) {
            Some(TyKind::Adt { def, .. }) => records.of_def.get(&def),
            _ => None,
        };
        let blind = destroyed
            .filter(|&&adt| {
                let drop = records.adts[adt as usize].drop;
                drop != NONE && members.iter().any(|m| m.1 == drop)
            })
            .and_then(|adt| records.blind.get(adt))
            .map_or(Vec::new(), |b| b.to_vec());
        let head = match types.list(tref.targs).first().map(|&s| types.kind(s)) {
            Some(TyKind::Adt { def, .. }) => Some(def),
            Some(TyKind::Dynamic { shape, .. }) => {
                types.list(shape).first().copied().filter(|&p| p != NONE)
            }
            _ => None,
        };
        let head = match head {
            Some(def) => self.identity_of(def).ok_or(KIND)?,
            None => (super::index::NO_HEAD, super::index::NO_HEAD),
        };
        let tref = self.pred_record(tref)?;
        let params = self.type_params(self_def, lowered)?;
        let preds = self.preds_of(self_def, lowered)?;
        let outlives = self.header_outlives(self_def)?;
        let ordinal = |d: u32| {
            if d == NONE {
                Some(u32::MAX)
            } else {
                self.published.ordinal.get(&d).copied()
            }
        };
        let members = members
            .iter()
            .map(|&(t, i)| Some((of_trait(self, t)?, ordinal(i)?)))
            .collect::<Option<Vec<_>>>()
            .ok_or(KIND)?;
        super::write_pred(w, &tref);
        w.u8(if self.typed.traits.reserved.contains_key(&at) {
            2
        } else {
            u8::from(negative)
        });
        w.u8(u8::from(
            self.typed.traits.const_items.contains_key(&self_def),
        ));
        w.u32(lifetimes);
        super::write_params(w, &params);
        super::write_preds(w, &preds);
        nominal::write_outlives(w, &outlives);
        w.u32(blind.len() as u32);
        blind.iter().for_each(|&b| w.u32(b));
        w.u32(members.len() as u32);
        for (t, i) in members {
            w.u32(t);
            w.u32(i);
        }
        w.u32(assoc.len() as u32);
        for (decl, own, ty, params) in assoc {
            w.u32(decl);
            w.u32(own);
            w.u32(ty);
            super::write_params(w, &params);
        }
        w.u32(consts.len() as u32);
        for (decl, own) in consts {
            w.u32(decl);
            w.u32(own);
        }
        // Its specialization parent (version 15).
        let parent = match self.typed.traits.spec_parent.get(&at) {
            Some(&p) => {
                let parent_def = self.typed.traits.impls[p as usize].self_def;
                // A dropped parent drops its children ([`Self::failed_impl`]).
                if let Some(missing) = self.opaque_of(parent_def) {
                    return Err(missing);
                }
                self.identity_of(parent_def).ok_or(KIND)?
            }
            None => (u32::MAX, u32::MAX),
        };
        w.u32(parent.0);
        w.u32(parent.1);
        let ordinal = self.published.ordinal[&self_def];
        let none = super::index::NO_HEAD;
        (self.impl_index).push([
            tref.krate,
            tref.ordinal,
            head.0,
            head.1,
            ordinal,
            none,
            none,
        ]);
        Ok(())
    }

    /// A struct's derives, `#[must_use]` contract and record fields.
    fn struct_payload(
        &mut self,
        w: &mut Writer,
        def: u32,
        must_use: MustUse<'_>,
        lowered: &Lowered<'_>,
    ) -> Result<(), Refused> {
        let adts = &self.typed.adts;
        let &at = adts
            .of_def
            .get(&def)
            .ok_or("published structs of this kind in crate metadata")?;
        let adt = adts.adts[at as usize];
        let variant = adts.variants[adt.first as usize];
        // A source core's union travels (version 24), and its other
        // built-in bits are its source impls', which travel as impls (its
        // destructor its `Drop` impl's).
        let shape_free =
            !adt.is_enum && adt.repr.int.is_none() && (adt.drop == NONE || self.source);
        if !shape_free
            || !self.source && (adt.is_union || adt.derives & !(CLONE | COPY | FREE_ARGS) != 0)
        {
            return Err("nominal shapes outside the scalar profile in crate metadata");
        }
        let params = self.nominal_params(def, lowered)?;
        let regions = self.region_generics(def, lowered)?;
        let fields = self.variant_fields(adt.first)?;
        let members = self.member_records(def)?;
        w.u8(adt.derives & (CLONE | COPY | FREE_ARGS));
        super::write_must_use(w, must_use);
        nominal::write_struct_shape(w, variant.shape, adt.is_union);
        nominal::write_repr(w, &adt.repr, false);
        nominal::write_fields(w, &fields);
        let own = self.published.ordinal[&def];
        (self.member_index).extend(
            members
                .iter()
                .map(|m| super::index::inherent_owner_row((0, own), m)),
        );
        nominal::write_members(w, &members);
        nominal::write_generics(w, &params, self.typed.type_variances_of(def), &regions);
        Ok(())
    }

    /// A source core's enum: as a struct, with its variants and integer
    /// hint.
    fn enum_payload(
        &mut self,
        w: &mut Writer,
        def: u32,
        must_use: MustUse<'_>,
        lowered: &Lowered<'_>,
    ) -> Result<(), Refused> {
        let adts = &self.typed.adts;
        let &at = adts
            .of_def
            .get(&def)
            .ok_or("published enums of this kind in crate metadata")?;
        let adt = adts.adts[at as usize];
        if !adt.is_enum
            || !self.source && (adt.drop != NONE || adt.derives & !(CLONE | COPY | FREE_ARGS) != 0)
        {
            return Err("nominal shapes outside the scalar profile in crate metadata");
        }
        let params = self.nominal_params(def, lowered)?;
        let regions = self.region_generics(def, lowered)?;
        let mut variants = Vec::with_capacity(adt.count as usize);
        for v in adt.first..adt.first + adt.count {
            let variant = self.typed.adts.variants[v as usize];
            let vdef = *self
                .variant_defs
                .get(&v)
                .ok_or("published enums of this kind in crate metadata")?;
            let ordinal = *self
                .published
                .ordinal
                .get(&vdef)
                .ok_or("published enums of this kind in crate metadata")?;
            let discr = self.typed.adts.discrs[v as usize];
            let explicit = variant.discr_node != NONE;
            let fields = self.variant_fields(v)?;
            variants.push((ordinal, (variant.shape, explicit), discr, fields));
        }
        let members = self.member_records(def)?;
        w.u8(adt.derives & (CLONE | COPY | FREE_ARGS));
        super::write_must_use(w, must_use);
        nominal::write_repr(w, &adt.repr, true);
        w.u32(variants.len() as u32);
        for (ordinal, shape, discr, fields) in &variants {
            nominal::write_variant(w, *ordinal, *shape, *discr, fields);
        }
        let own = self.published.ordinal[&def];
        (self.member_index).extend(
            members
                .iter()
                .map(|m| super::index::inherent_owner_row((0, own), m)),
        );
        nominal::write_members(w, &members);
        nominal::write_generics(w, &params, self.typed.type_variances_of(def), &regions);
        Ok(())
    }

    /// A variant declaration (both namespaces): its enum and index.
    fn variant_payload(&mut self, w: &mut Writer, def: u32) -> Result<(), Refused> {
        const KIND: Refused = "published enums of this kind in crate metadata";
        let adts = &self.typed.adts;
        let &v = adts.variant_of.get(&def).ok_or(KIND)?;
        let adt = adts.adts[adts.variants[v as usize].adt as usize];
        let TyKind::Adt { def: owner, .. } = self.typed.types.kind(adt.ty) else {
            return Err(KIND);
        };
        if let Some(missing) = self.opaque_of(owner) {
            return Err(missing);
        }
        let &ordinal = self.published.ordinal.get(&owner).ok_or(KIND)?;
        w.u8(0);
        w.u32(ordinal);
        w.u32(v - adt.first);
        Ok(())
    }

    /// A nominal type's type parameters: a source core's may have some
    /// and lifetimes ([`Self::region_generics`]).
    fn nominal_params(
        &mut self,
        def: u32,
        lowered: &Lowered<'_>,
    ) -> Result<Vec<super::ParamRecord>, Refused> {
        const GENERIC: Refused = "generic nominal types in crate metadata";
        let g = self.typed.generics.get(&def).copied().unwrap_or_default();
        match g.params.0 != g.params.1 || g.lifetimes.0 != g.lifetimes.1 {
            true if !self.source => Err(GENERIC),
            true => self.type_params(def, lowered).map_err(|_| GENERIC),
            false => Ok(Vec::new()),
        }
    }

    /// Variant `v`'s fields: names (empty for a positional field), type
    /// records and publicity.
    fn variant_fields(&mut self, v: u32) -> Result<Vec<(String, u32, bool)>, Refused> {
        let variant = self.typed.adts.variants[v as usize];
        let mut fields = Vec::with_capacity(variant.count as usize);
        for f in variant.first..variant.first + variant.count {
            let field = self.typed.adts.fields[f as usize];
            let name = self.typed.adts.field_name(f).unwrap_or_default().to_owned();
            fields.push((name, self.encode(field.ty)?, field.access == PUBLIC));
        }
        Ok(fields)
    }

    /// The site file, line and column of the `call` (else the check or
    /// definition) at `node` of `file`.
    fn located(&mut self, (file, node): (u32, u32), call: bool) -> Option<(u32, u32, u32)> {
        let k = self.k;
        if let Some(template) = file.checked_sub(crate::bodies::IMPORTED_FILE) {
            return self.imported_site(template, node);
        }
        k.files.get(file as usize)?;
        let node = crate::syntax::NodeId::from_index(node);
        let mut lines = self.lines.borrow_mut();
        let (path, line, column) =
            (self.expansion).caller_location(k, (file, node), call, &mut lines);
        Some((self.site_files[self.side()].number(path), line, column))
    }

    /// The inherent member records of `owner`'s impls (a nominal type's,
    /// or a trait's objects'): each member's impl, its `Self` and its
    /// parameter count.
    fn member_records(&mut self, owner: u32) -> Result<Vec<super::MemberRecord>, Refused> {
        let members = self.members.get(&owner).map_or(&[][..], Vec::as_slice);
        members
            .iter()
            .map(|&member| self.member_record(member))
            .collect()
    }

    /// A primitive owner's member records (version 16): a member whose
    /// `Self` names an opaque declaration (core's `impl<T>
    /// [MaybeUninit<T>]`, a union) is left out, as there is no opaque
    /// primitive to carry the refusal; a client finds no such member.
    fn primitive_member_records(&mut self, owner: u32) -> Vec<super::MemberRecord> {
        let members = self.members.get(&owner).map_or(&[][..], Vec::as_slice);
        members
            .iter()
            .filter_map(|&member| self.member_record(member).ok())
            .collect()
    }

    fn member_record(&mut self, member: u32) -> Result<super::MemberRecord, Refused> {
        const KIND: Refused = "published members of this kind in crate metadata";
        let typed = self.typed;
        let &impl_def = typed.inherent_impls.get(&member).ok_or(KIND)?;
        Ok(super::MemberRecord {
            ordinal: *self.published.ordinal.get(&member).ok_or(KIND)?,
            receiver: crate::types::declares_receiver(self.k, member),
            public: self.k.defs[member as usize].access == PUBLIC,
            owner: *self.published.ordinal.get(&impl_def).ok_or(KIND)?,
        })
    }

    /// Inherent impl `def`'s `Self` (its member `member`'s header), its
    /// parameter count and its predicates.
    fn inherent_payload(
        &mut self,
        w: &mut Writer,
        def: u32,
        member: u32,
        lowered: &Lowered<'_>,
    ) -> Result<(), Refused> {
        let self_ty = self.encode(self.typed.inherent_headers[&member])?;
        let preds = self.preds_of(def, lowered)?;
        w.u32(self_ty);
        w.u32(self.typed.params_of(def).len() as u32);
        super::write_preds(w, &preds);
        Ok(())
    }

    fn region_words_short(
        &self,
        args: crate::types::ty::List,
    ) -> Result<crate::short::Short<u32, 8>, Refused> {
        let mut out = crate::short::Short::new(0);
        for &raw in self.typed.types.list(args) {
            out.push(self.region_word(crate::types::ty::Region::from_raw(raw))?);
        }
        Ok(out)
    }

    fn record_regions(&mut self, regions: &[u32]) {
        let side = self.side();
        self.types[side].vu32(regions.len() as u32);
        regions
            .iter()
            .for_each(|&region| self.types[side].vregion(region));
    }

    fn encode_list_short(
        &mut self,
        list: crate::types::ty::List,
    ) -> Result<crate::short::Short<TypeRef, 8>, Refused> {
        let items = crate::short::Short::<u32, 8>::of(self.typed.types.list(list), 0);
        let mut out = crate::short::Short::new(TypeRef::default());
        for &item in items.iter() {
            out.push(self.type_ref(item)?);
        }
        Ok(out)
    }

    /// The record index of type `t` for a declaration, encoding it and its
    /// parts first.
    fn encode(&mut self, t: TyId) -> Result<u32, Refused> {
        self.type_ref(t).map(|t| t.0)
    }

    /// The record of type `t`. A body takes that of a declaration if there is
    /// one, and a declaration never that of a body.
    fn type_ref(&mut self, t: TyId) -> Result<TypeRef, Refused> {
        let types = &self.typed.types;
        let erase_key = self.erase && types.has_regions(t);
        let side = self.side();
        if let Some(known) = self.memo.get(t, erase_key, side == 1) {
            if self.recording {
                let (table, index) = known.place();
                let (start, len) = self.types[table].asked[index];
                let asks = &self.asks[start as usize..(start + len) as usize];
                self.queried.borrow_mut().extend_from_slice(asks);
            }
            return Ok(known);
        }
        let mark = self.queried.borrow().len();
        let kind = types.kind(t);
        match kind {
            TyKind::Never => {
                self.record(tag::NEVER);
            }
            TyKind::Prim(p) => {
                self.record(tag::PRIM);
                self.types[side].u8(p);
            }
            TyKind::Tuple(items) => {
                let indices = self.encode_list_short(items)?;
                self.record(tag::TUPLE);
                self.parts(indices.as_slice());
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let elem = self.type_ref(elem)?;
                self.record(tag::ARRAY);
                self.part(elem);
                self.types[side].vu64(u64::from(len_lo) | u64::from(len_hi) << 32);
            }
            TyKind::Slice(elem) => {
                let elem = self.type_ref(elem)?;
                self.record(tag::SLICE);
                self.part(elem);
            }
            // An extern type names its declaration (version 21).
            TyKind::Foreign { def } => {
                if let Some(missing) = self.opaque_of(def) {
                    return Err(missing);
                }
                let (krate, ordinal) = self
                    .identity_of(def)
                    .ok_or("unpublished extern types in crate metadata")?;
                self.record(tag::FOREIGN);
                self.types[side].vu32(krate);
                self.types[side].vu32(ordinal);
            }
            TyKind::Pattern { base, pat } => {
                let base = self.type_ref(base)?;
                let ranges = self.typed.types.pattern_ranges(pat);
                self.record(tag::PATTERN);
                self.part(base);
                self.types[side].vu32(ranges.len() as u32);
                for &(lo, hi) in ranges {
                    self.types[side].vbits(lo);
                    self.types[side].vbits(hi);
                }
            }
            TyKind::Pointer { mutable, pointee } => {
                let pointee = self.type_ref(pointee)?;
                self.record(tag::POINTER);
                self.types[side].u8(u8::from(mutable));
                self.part(pointee);
            }
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => {
                let mut raw = region.raw();
                if raw != 0 && raw & 1 << 31 == 0 {
                    if !self.erase {
                        return Err("early-bound regions in crate metadata");
                    }
                    raw = 0;
                }
                let referent = self.type_ref(referent)?;
                self.record(tag::REFERENCE);
                self.types[side].u8(u8::from(mutable));
                self.types[side].vregion(raw);
                self.part(referent);
            }
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let params = self.encode_list_short(params)?;
                let result = self.type_ref(result)?;
                self.record(tag::FUNCTION);
                self.types[side].vu32(u32::from(binders));
                self.types[side].u8(u8::from(is_unsafe));
                self.types[side].u8(c_abi as u8);
                self.parts(params.as_slice());
                self.part(result);
            }
            // A source core's nominal types may have type arguments.
            TyKind::Adt { def, args, targs } => {
                if (args != crate::types::ty::List::EMPTY || targs != crate::types::ty::List::EMPTY)
                    && !self.source
                {
                    return Err("generic nominal types in crate metadata");
                }
                let args = self.region_words_short(args)?;
                if let Some(missing) = self.opaque_of(def) {
                    return Err(missing);
                }
                let (krate, ordinal) = self
                    .identity_of(def)
                    .ok_or("unexported nominal types in a public metadata contract")?;
                let targs = self.encode_list_short(targs)?;
                self.record(tag::ADT);
                self.types[side].vu32(krate);
                self.types[side].vu32(ordinal);
                self.record_regions(args.as_slice());
                self.parts(targs.as_slice());
            }
            // A source core's type parameter.
            TyKind::Param { def, index } => {
                let &ordinal = self
                    .published
                    .ordinal
                    .get(&def)
                    .ok_or("foreign type parameters in crate metadata")?;
                let sized = !self.typed.types.is_unsized_param(def);
                self.record(tag::PARAM);
                self.types[side].vu32(ordinal);
                self.types[side].vu32(index);
                self.types[side].u8(u8::from(sized));
            }
            // Its const parameters, const values and arrays of a const
            // length (version 15).
            TyKind::ConstParam { def, index, ty } => {
                let &ordinal = self
                    .published
                    .ordinal
                    .get(&def)
                    .ok_or("foreign type parameters in crate metadata")?;
                let ty = self.type_ref(ty)?;
                self.record(tag::CONST_PARAM);
                self.types[side].vu32(ordinal);
                self.types[side].vu32(index);
                self.part(ty);
            }
            // An aggregate's value is its interned index: a fieldless one
            // travels as its variant's position (version 28: core's `{
            // AO::Relaxed }`); one with fields does not.
            TyKind::ConstValue { ty, value }
                if matches!(
                    self.typed.types.kind(ty),
                    TyKind::Adt { .. } | TyKind::Tuple(_) | TyKind::Array { .. }
                ) =>
            {
                const AGGREGATE: Refused = "aggregate const values in crate metadata";
                let (variant, fields) = self.typed.types.aggregate(
                    u32::try_from(self.typed.types.value(value)).map_err(|_| AGGREGATE)?,
                );
                if !fields.is_empty() {
                    return Err(AGGREGATE);
                }
                let adts = &self.typed.adts;
                let position = match variant {
                    NONE => NONE,
                    v => v - adts.adts[adts.variants[v as usize].adt as usize].first,
                };
                let ty = self.type_ref(ty)?;
                self.record(tag::CONST_AGGREGATE);
                self.part(ty);
                self.types[side].vu32_opt(position);
            }
            TyKind::ConstValue { ty, value } => {
                let bits = self.typed.types.value(value);
                let ty = self.type_ref(ty)?;
                self.record(tag::CONST_VALUE);
                self.part(ty);
                self.types[side].vbits(bits);
            }
            TyKind::ArrayN { elem, len } => {
                let (elem, len) = (self.type_ref(elem)?, self.type_ref(len)?);
                self.record(tag::ARRAY_N);
                self.part(elem);
                self.part(len);
            }
            // A function item names its declaration (templates and hidden
            // result types).
            TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            } => {
                if let Some(missing) = self.opaque_of(def) {
                    return Err(missing);
                }
                let (krate, ordinal) = self
                    .identity_of(def)
                    .ok_or("unpublished function items in body templates")?;
                if !matches!(
                    self.k.defs[def as usize].kind,
                    DefKind::Function | DefKind::Constructor | DefKind::Variant
                ) {
                    return Err("callable values in body templates");
                }
                let sig = self.type_ref(sig)?;
                let args = if args == self.typed.types.item_marker {
                    self.region_words_short(crate::types::ty::List::EMPTY)?
                } else {
                    self.region_words_short(args)?
                };
                let targs = self.encode_list_short(targs)?;
                self.record(tag::FN_ITEM);
                self.types[side].vu32(krate);
                self.types[side].vu32(ordinal);
                self.part(sig);
                self.record_regions(args.as_slice());
                self.parts(targs.as_slice());
            }
            // A source core's trait object (version 11).
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                self.dyn_record(shape, (args, targs), region)?;
            }
            // An associated type projection (version 12).
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                let ident = |e: &Self, d: u32| -> Result<(u32, u32), Refused> {
                    if let Some(missing) = e.opaque_of(d) {
                        return Err(missing);
                    }
                    e.identity_of(d)
                        .ok_or("unpublished associated types in crate metadata")
                };
                let (assoc, trait_id) = (ident(self, def)?, ident(self, owner)?);
                let args = self.region_words_short(args)?;
                let targs = self.encode_list_short(targs)?;
                self.record(tag::PROJECTION);
                for (krate, ordinal) in [assoc, trait_id] {
                    self.types[side].vu32(krate);
                    self.types[side].vu32(ordinal);
                }
                self.record_regions(args.as_slice());
                self.parts(targs.as_slice());
            }
            // A template's closure (version 26).
            TyKind::Closure { id, args, targs } => {
                // Another crate's keeps the key it has there: the type
                // is one whichever crate names it.
                let (krate, (ordinal, place)) = match self.typed.closures.recs[id as usize].origin {
                    Some((c, key)) => (c + 1, key),
                    None => (0, self.closure(id)?),
                };
                let args = self.region_words_short(args)?;
                let targs = self.encode_list_short(targs)?;
                self.record(tag::CLOSURE);
                self.types[side].vu32(krate);
                self.types[side].vu32(ordinal);
                self.types[side].vu32(place);
                self.record_regions(args.as_slice());
                self.parts(targs.as_slice());
            }
            // A function's opaque result, by its place among the function's
            // (a trait method's since version 41, any since 46).
            TyKind::Opaque { id, args, targs } => {
                let owner = self.typed.opaques.decls[id as usize].owner;
                if let Some(missing) = self.opaque_of(owner) {
                    return Err(missing);
                }
                let (krate, ordinal) = self
                    .identity_of(owner)
                    .ok_or("unpublished functions in crate metadata")?;
                let owned = &self.typed.opaques.owned[&owner];
                let index = owned.iter().position(|&o| o == id).unwrap_or_default();
                let args = self.region_words_short(args)?;
                let targs = self.encode_list_short(targs)?;
                self.record(tag::OPAQUE);
                for word in [krate, ordinal, index as u32, args.len() as u32] {
                    self.types[side].vu32(word);
                }
                for &a in args.iter() {
                    self.types[side].vregion(a);
                }
                self.parts(targs.as_slice());
            }
        }
        let record = TypeRef(self.types[side].end() | (side as u32) << 31);
        let count = self.typed.types.len();
        self.memo.set(t, erase_key, record, count);
        if self.recording {
            // What it asked, each definition once.
            let qstart = self.asks.len();
            self.asks.extend_from_slice(&self.queried.borrow()[mark..]);
            self.asks[qstart..].sort_unstable();
            let mut kept = qstart;
            for at in qstart..self.asks.len() {
                if kept == qstart || self.asks[at] != self.asks[kept - 1] {
                    self.asks[kept] = self.asks[at];
                    kept += 1;
                }
            }
            self.asks.truncate(kept);
            self.types[side]
                .asked
                .push((qstart as u32, (kept - qstart) as u32));
        }
        Ok(record)
    }
}

impl Encoder<'_> {
    /// Writes trait object `dyn Principal<args, targs, Assoc = value> +
    /// autos + 'region` of `shape`.
    fn dyn_record(
        &mut self,
        shape: crate::types::ty::List,
        (args, targs): (crate::types::ty::List, crate::types::ty::List),
        region: crate::types::ty::Region,
    ) -> Result<(), Refused> {
        let side = self.side();
        let types = &self.typed.types;
        let s = types.dyn_shape(shape);
        let (principal, binders) = (s.principal, s.binders);
        let assoc_defs = crate::short::Short::<u32, 8>::of(s.assoc, 0);
        let auto_defs = crate::short::Short::<u32, 8>::of(s.autos, 0);
        let ident = |e: &Self, d: u32| -> Result<(u32, u32), Refused> {
            if let Some(missing) = e.opaque_of(d) {
                return Err(missing);
            }
            e.identity_of(d)
                .ok_or("unpublished traits of trait objects in crate metadata")
        };
        let principal = if principal == NONE {
            None
        } else {
            Some(ident(self, principal)?)
        };
        let mut assoc = crate::short::Short::<(u32, u32), 8>::new((0, 0));
        for &d in assoc_defs.iter() {
            assoc.push(ident(self, d)?);
        }
        let mut autos = crate::short::Short::<(u32, u32), 8>::new((0, 0));
        for &d in auto_defs.iter() {
            autos.push(ident(self, d)?);
        }
        // `'static` or bound regions (an erased template's are `'static`).
        let erase = self.erase;
        let word = |raw: u32| match raw != 0 && raw & 1 << 31 == 0 {
            true if erase => Ok(0),
            true => Err("early-bound regions in crate metadata"),
            false => Ok(raw),
        };
        let mut args_out = crate::short::Short::<u32, 8>::new(0);
        for &raw in types.list(args) {
            args_out.push(word(raw)?);
        }
        let region = word(region.raw())?;
        let targs = self.encode_list_short(targs)?;
        self.record(tag::DYN);
        match principal {
            Some((krate, ordinal)) => {
                self.types[side].u8(1);
                self.types[side].vu32(krate);
                self.types[side].vu32(ordinal);
            }
            None => self.types[side].u8(0),
        }
        self.types[side].vu32(binders);
        for list in [assoc.as_slice(), autos.as_slice()] {
            self.types[side].vu32(list.len() as u32);
            for &(krate, ordinal) in list {
                self.types[side].vu32(krate);
                self.types[side].vu32(ordinal);
            }
        }
        self.record_regions(args_out.as_slice());
        self.parts(targs.as_slice());
        self.types[side].vregion(region);
        Ok(())
    }
}

impl super::template::Encode for Encoder<'_> {
    fn nodes(&mut self) -> &mut super::template::Nodes {
        &mut self.named.as_mut().expect("a body").nodes
    }

    fn ty(&mut self, t: TyId) -> Result<u32, Refused> {
        self.name_type(t)
    }

    fn asm(&self, record: u32) -> Option<&crate::types::asm::AsmRecord> {
        self.typed.asms.get(record as usize)
    }

    fn primitive(&self, def: u32) -> Option<crate::types::Scalar> {
        use crate::types::{Bits, Scalar};
        let (index, min) = self.k.primitive_const_index(def)?;
        let ty = crate::types::ty::prim(index as u32);
        let bits = crate::types::library::max_bits(ty, min, self.typed.types.platform)?;
        Some(match crate::types::ty::as_float(ty) {
            Some(float) => Scalar::Float(float, Bits::new(bits)),
            None if crate::types::ty::as_int(ty).is_some() => Scalar::Integer(Bits::new(bits)),
            None => Scalar::Char(char::from_u32(bits as u32)?),
        })
    }

    fn def(&mut self, def: u32) -> Result<Option<(u32, u32)>, Refused> {
        Ok(self.identity_of(def))
    }

    /// A call of `callee` at `node` of `file` that may pass a caller
    /// location: a tracked function's, a trait member's (its impl's may
    /// track) or a bodiless intrinsic's (`caller_location`).
    fn site(&mut self, at: (u32, u32), callee: u32) -> Option<(u32, u32, u32)> {
        if !self.whole {
            return None;
        }
        let k = self.k;
        let traits = &self.typed.traits;
        let intrinsic =
            || (callee as usize) < k.defs.len() && crate::lower::caller_location(k, callee);
        // A provider placed what it expanded.
        if at.0 < crate::bodies::IMPORTED_FILE
            && !self.typed.callers.tracked.contains_key(&callee)
            && !traits.member_of.contains_key(&callee)
            && !intrinsic()
        {
            return None;
        }
        let site = self.located(at, true);
        self.name_file(site)
    }

    fn check_site(&mut self, at: (u32, u32)) -> Option<(u32, u32, u32)> {
        if !self.whole {
            return None;
        }
        let site = self.located(at, false);
        self.name_file(site)
    }

    fn text(&mut self, (file, lit): (u32, u32)) -> Result<Vec<u8>, Refused> {
        use crate::syntax::LitValue;
        if file >= crate::bodies::IMPORTED_FILE {
            return Ok(self.pattern_text(lit));
        }
        let source = self
            .k
            .files
            .get(file as usize)
            .ok_or("text literals in body templates")?;
        let (text, nul) = match *source.ast.literal(crate::syntax::LitId(lit)) {
            LitValue::Str(text) | LitValue::ByteStr(text) => (text, false),
            LitValue::CStr(text) => (text, true),
            _ => return Err("text literals in body templates"),
        };
        let mut bytes = source.ast.text(&source.text, text).to_vec();
        if nul {
            bytes.push(0);
        }
        Ok(bytes)
    }

    fn pattern_text(&mut self, text: u32) -> Vec<u8> {
        self.typed.patterns.text(text).to_vec()
    }

    fn instance(&self, def: u32) -> Option<(u32, crate::types::ty::List)> {
        let at = (def as usize).checked_sub(self.k.defs.len())?;
        // The outlined inline constants come first.
        let inlines = self.bodies.map_or(0, |t| t.bodies.inlines.len());
        (self.instances.get(at).copied()).filter(|_| at >= inlines)
    }

    fn constant(&mut self, def: u32) -> Result<(u32, u32), Refused> {
        const CONSTANTS: Refused = "constants in body templates";
        if let Some(inline) = (def as usize).checked_sub(self.k.defs.len()) {
            return self.inline_const(inline as u32);
        }
        if self.k.defs[def as usize].kind != DefKind::Const {
            return Err(CONSTANTS);
        }
        if let Some(missing) = self.opaque_of(def) {
            return Err(missing);
        }
        self.identity_of(def).ok_or(CONSTANTS)
    }

    fn static_item(&mut self, def: u32) -> Result<(u32, u32), Refused> {
        const STATICS: Refused = "statics in body templates";
        // This crate's or another's, whose declaration has its symbol.
        let defined =
            self.k.imported.contains(def) || self.statics.is_some_and(|s| s.contains_key(&def));
        if self.k.defs[def as usize].kind != DefKind::Static || !defined {
            return Err(STATICS);
        }
        if let Some(missing) = self.opaque_of(def) {
            return Err(missing);
        }
        self.identity_of(def).ok_or(STATICS)
    }

    fn list(&mut self, args: crate::types::ty::List) -> Result<Vec<u32>, Refused> {
        let items: Vec<TyId> = self.typed.types.list(args).to_vec();
        items.into_iter().map(|t| self.name_type(t)).collect()
    }

    fn const_param(&mut self, def: u32) -> Result<(u32, u32), Refused> {
        const CONSTANTS: Refused = "constants in body templates";
        let def_kind = self.k.defs.get(def as usize).map(|d| d.kind);
        if def_kind != Some(DefKind::Generic) {
            return Err(CONSTANTS);
        }
        self.identity_of(def).ok_or(CONSTANTS)
    }

    fn variant(&mut self, variant: u32) -> Result<(u32, u32, u32), Refused> {
        let adts = &self.typed.adts;
        let v = adts
            .variants
            .get(variant as usize)
            .ok_or("variants in body templates")?;
        let adt = adts.adts[v.adt as usize];
        let TyKind::Adt { def, .. } = self.typed.types.kind(adt.ty) else {
            return Err("variants in body templates");
        };
        if let Some(missing) = self.opaque_of(def) {
            return Err(missing);
        }
        let (krate, ordinal) = self
            .identity_of(def)
            .ok_or("unpublished nominal types in body templates")?;
        Ok((krate, ordinal, variant - adt.first))
    }
}
