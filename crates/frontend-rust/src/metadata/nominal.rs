//! Nominal declarations in crate metadata: a struct's record and a source
//! core's enum and variant records (version 11), read and written here
//! for the decoder ([`super::Artifact::decl`]) and the provider's encoder
//! ([`super::export`]).
//!
//! A struct's payload is its derives, `#[must_use]` contract, shape (a
//! union's is code 3, version 24), representation hints, fields,
//! inherent members, type parameters and their variances (see
//! [`super`]).
//!
//! An enum's payload is its derives, `#[must_use]` contract and
//! representation hints (then its integer hint: 0 for none, else one plus
//! its [`INT_TYS`] code), its variants, then its inherent members, type
//! parameters and their variances as a struct's. Each variant is its
//! declaration's ordinal (a [`super::DeclKind::Variant`] head), its
//! shape, its discriminant's bits (two `u64`, low first) and its fields.
//! A variant is one declaration in both namespaces, its tuple or unit
//! constructor included (the reference numbers it as one definition); a
//! variant head's payload is a zero namespace byte, its enum's ordinal
//! and its index.
//!
//! A struct's or enum's generics end with its lifetimes (version 12,
//! [`RegionGenerics`]): each one's variance, then its outlives
//! predicates, explicit and inferred (a subject, a region or a type
//! record, and a bound region; its lifetimes are bound regions `0:i`).

use super::wire::{Malformed, Reader, WResult, Writer};
use super::{
    Decl, FieldRecord, MemberRecord, ParamRecord, PredRecord, read_must_use, read_params,
    read_preds,
};
use crate::literal::IntTy;
use crate::syntax::Shape;
use crate::types::adt::Repr;
use crate::types::variance::Variance;

/// The integer representation hints by code.
pub const INT_TYS: [IntTy; 12] = [
    IntTy::I8,
    IntTy::I16,
    IntTy::I32,
    IntTy::I64,
    IntTy::I128,
    IntTy::Isize,
    IntTy::U8,
    IntTy::U16,
    IntTy::U32,
    IntTy::U64,
    IntTy::U128,
    IntTy::Usize,
];

/// One variant of an enum declaration (version 11).
#[derive(Clone, Debug)]
pub struct VariantRecord<'a> {
    /// Its declaration (a variant head; a tuple or unit variant's is its
    /// constructor too).
    pub ordinal: u32,
    pub shape: Shape,
    /// Whether its discriminant is written (`Tuple() = 7`).
    pub explicit: bool,
    /// Its discriminant's bits in the enum's discriminant type.
    pub discr: u128,
    pub fields: Vec<FieldRecord<'a>>,
}

/// An outlives predicate's subject: a raw region or a type record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutlivesSubject {
    Region(u32),
    Type(u32),
}

/// A nominal type's lifetimes (version 12): their variances (one per
/// lifetime, in order) and its outlives predicates; and its trait
/// predicates (version 41: a client's use of the type proves them).
#[derive(Clone, Debug, Default)]
pub struct RegionGenerics {
    pub variances: Vec<Variance>,
    pub outlives: Vec<(OutlivesSubject, u32)>,
    pub preds: Vec<super::PredRecord>,
}

fn read_variance(r: &mut Reader<'_>) -> WResult<Variance> {
    Ok(match r.u8()? {
        0 => Variance::Co,
        1 => Variance::Contra,
        2 => Variance::Inv,
        3 => Variance::Bi,
        _ => return Err(Malformed("invalid metadata variance")),
    })
}

fn write_variance(w: &mut Writer, v: Variance) {
    w.u8(match v {
        Variance::Co => 0,
        Variance::Contra => 1,
        Variance::Inv => 2,
        Variance::Bi => 3,
    });
}

/// A function's lifetimes (version 12), or a constant's (version 43), in
/// its generics' order (its type binds them by index), and its outlives
/// predicates. On the wire each lifetime is 0 (late bound), 1 (early
/// bound) or 2 (early bound, its impl's or trait's). [`REORDERED`] in
/// their count says that `order` follows them (version 46).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemRegions {
    /// Each one's early-bound flag.
    pub early: Vec<bool>,
    /// How many are its impl's or trait's, which come first.
    pub outer: u32,
    /// Its own early ones in declaration order, when their indices are
    /// not in that order.
    pub order: Vec<u32>,
    pub outlives: Vec<(OutlivesSubject, u32)>,
}

const REORDERED: u32 = 1 << 31;

pub(super) fn read_item_regions(r: &mut Reader<'_>) -> WResult<ItemRegions> {
    let count = r.u32()?;
    let flags = r.take((count & !REORDERED) as usize)?;
    let outer = flags.iter().take_while(|&&f| f == 2).count() as u32;
    if flags.iter().any(|&f| f > 2) {
        return Err(Malformed("invalid lifetime"));
    }
    let mut order = Vec::new();
    if count & REORDERED != 0 {
        let own = (flags.iter()).filter(|&&f| f == 1).count();
        order = (0..own).map(|_| r.u32()).collect::<WResult<Vec<_>>>()?;
        let early = |&i: &u32| flags.get(i as usize) == Some(&1);
        if !order.iter().all(early) {
            return Err(Malformed("invalid lifetime order"));
        }
    }
    Ok(ItemRegions {
        early: flags.iter().map(|&f| f != 0).collect(),
        outer,
        order,
        outlives: read_outlives(r)?,
    })
}

pub fn write_item_regions(w: &mut Writer, regions: &ItemRegions) {
    let reordered = match regions.order.is_empty() {
        true => 0,
        false => REORDERED,
    };
    w.u32(regions.early.len() as u32 | reordered);
    for (at, &early) in (0u32..).zip(&regions.early) {
        w.u8(u8::from(early) + u8::from(early && at < regions.outer));
    }
    regions.order.iter().for_each(|&at| w.u32(at));
    write_outlives(w, &regions.outlives);
}

fn read_region_generics(r: &mut Reader<'_>) -> WResult<RegionGenerics> {
    let n = r.count(1)?;
    let variances = (0..n)
        .map(|_| read_variance(r))
        .collect::<WResult<Vec<_>>>()?;
    Ok(RegionGenerics {
        variances,
        outlives: read_outlives(r)?,
        preds: super::read_preds(r)?,
    })
}

pub(super) fn read_outlives(r: &mut Reader<'_>) -> WResult<Vec<(OutlivesSubject, u32)>> {
    let n = r.count(9)?;
    let mut outlives = Vec::with_capacity(n as usize);
    for _ in 0..n {
        let subject = match r.u8()? {
            0 => OutlivesSubject::Region(r.u32()?),
            1 => OutlivesSubject::Type(r.u32()?),
            _ => return Err(Malformed("invalid metadata outlives predicate")),
        };
        outlives.push((subject, r.u32()?));
    }
    Ok(outlives)
}

/// A generic associated type's declaration (version 27): its own
/// lifetime count; with its contract (version 41), its parameters after
/// its trait's, and its where-clauses' and inline bounds' predicates and
/// outlives predicates over its trait's lifetimes and then its own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FamilyRecord {
    pub regions: u32,
    pub params: Vec<ParamRecord>,
    pub preds: Vec<PredRecord>,
    pub outlives: Vec<(OutlivesSubject, u32)>,
}

pub fn write_family(w: &mut Writer, family: Option<&FamilyRecord>) {
    w.u8(u8::from(family.is_some()));
    if let Some(f) = family {
        w.u32(f.regions);
        super::write_params(w, &f.params);
        super::write_preds(w, &f.preds);
        write_outlives(w, &f.outlives);
    }
}

pub fn read_family(r: &mut Reader<'_>) -> WResult<Option<FamilyRecord>> {
    if !r.bool()? {
        return Ok(None);
    }
    Ok(Some(FamilyRecord {
        regions: r.u32()?,
        params: read_params(r)?,
        preds: read_preds(r)?,
        outlives: read_outlives(r)?,
    }))
}

fn write_region_generics(w: &mut Writer, regions: &RegionGenerics) {
    w.u32(regions.variances.len() as u32);
    regions.variances.iter().for_each(|&v| write_variance(w, v));
    write_outlives(w, &regions.outlives);
    super::write_preds(w, &regions.preds);
}

pub(super) fn write_outlives(w: &mut Writer, outlives: &[(OutlivesSubject, u32)]) {
    w.u32(outlives.len() as u32);
    for &(subject, bound) in outlives {
        match subject {
            OutlivesSubject::Region(r) => {
                w.u8(0);
                w.u32(r);
            }
            OutlivesSubject::Type(t) => {
                w.u8(1);
                w.u32(t);
            }
        }
        w.u32(bound);
    }
}

/// A struct's shape, or (version 24) a source core's union: code 3,
/// its fields named as a record's.
fn read_struct_shape(r: &mut Reader<'_>) -> WResult<(Shape, bool)> {
    Ok(match r.u8()? {
        0 => (Shape::Record, false),
        1 => (Shape::Tuple, false),
        2 => (Shape::Unit, false),
        3 => (Shape::Record, true),
        _ => return Err(Malformed("invalid metadata struct shape")),
    })
}

/// Writes a struct's shape as [`read_struct_shape`] reads it.
pub fn write_struct_shape(w: &mut Writer, shape: Shape, union: bool) {
    match union {
        true => w.u8(3),
        false => write_shape(w, shape),
    }
}

pub fn write_shape(w: &mut Writer, shape: Shape) {
    w.u8(match shape {
        Shape::Record => 0,
        Shape::Tuple => 1,
        Shape::Unit => 2,
    });
}

/// Representation hints: flags (`C`, `Rust`, `transparent`, `simd`),
/// packed and align, then (an enum's) the integer hint.
fn read_repr(r: &mut Reader<'_>, int: bool) -> WResult<Repr> {
    let flags = r.u8()?;
    if flags > 31 {
        return Err(Malformed("invalid metadata flag"));
    }
    let (packed, align) = (r.u32()?, r.u32()?);
    let int = match int {
        true => match r.u8()? {
            0 => None,
            code => Some(
                *INT_TYS
                    .get(usize::from(code) - 1)
                    .ok_or(Malformed("invalid metadata flag"))?,
            ),
        },
        false => None,
    };
    Ok(Repr {
        c: flags & 1 != 0,
        rust: flags & 2 != 0,
        transparent: flags & 4 != 0,
        simd: flags & 8 != 0,
        indirect: flags & 16 != 0,
        packed,
        align,
        int,
    })
}

pub fn write_repr(w: &mut Writer, repr: &Repr, int: bool) {
    w.u8(u8::from(repr.c)
        | u8::from(repr.rust) << 1
        | u8::from(repr.transparent) << 2
        | u8::from(repr.simd) << 3
        | u8::from(repr.indirect) << 4);
    w.u32(repr.packed);
    w.u32(repr.align);
    if int {
        w.u8(repr.int.map_or(0, |i| {
            1 + INT_TYS
                .iter()
                .position(|&t| t == i)
                .expect("an integer hint") as u8
        }));
    }
}

fn read_fields<'a>(r: &mut Reader<'a>) -> WResult<Vec<FieldRecord<'a>>> {
    let n = r.count(9)?;
    (0..n)
        .map(|_| {
            Ok(FieldRecord {
                name: r.str()?,
                ty: r.u32()?,
                public: r.bool()?,
            })
        })
        .collect()
}

pub fn write_fields(w: &mut Writer, fields: &[(String, u32, bool)]) {
    w.u32(fields.len() as u32);
    for (name, ty, public) in fields {
        w.str(name);
        w.u32(*ty);
        w.u8(u8::from(*public));
    }
}

pub(super) fn read_members(r: &mut Reader<'_>) -> WResult<Vec<MemberRecord>> {
    let n = r.count(10)?;
    (0..n)
        .map(|_| {
            Ok(MemberRecord {
                ordinal: r.u32()?,
                receiver: r.bool()?,
                public: r.bool()?,
                owner: r.u32()?,
            })
        })
        .collect()
}

pub fn write_members(w: &mut Writer, members: &[MemberRecord]) {
    w.u32(members.len() as u32);
    for m in members {
        w.u32(m.ordinal);
        w.u8(u8::from(m.receiver));
        w.u8(u8::from(m.public));
        w.u32(m.owner);
    }
}

/// A nominal type's generics: its type parameters, each one's variance,
/// then its lifetimes ([`RegionGenerics`]).
type Generics = (Vec<ParamRecord>, Vec<Variance>, RegionGenerics);

fn read_generics(r: &mut Reader<'_>) -> WResult<Generics> {
    let params = read_params(r)?;
    let variances = (0..params.len())
        .map(|_| read_variance(r))
        .collect::<WResult<Vec<_>>>()?;
    Ok((params, variances, read_region_generics(r)?))
}

pub fn write_generics(
    w: &mut Writer,
    params: &[ParamRecord],
    variances: &[Variance],
    regions: &RegionGenerics,
) {
    super::write_params(w, params);
    variances.iter().for_each(|&v| write_variance(w, v));
    write_region_generics(w, regions);
}

/// An aggregate's built-in trait bits: Copy, Clone and whether they hold
/// whatever its type arguments ([`crate::types::adt::FREE_ARGS`]).
fn read_derives(r: &mut Reader<'_>) -> WResult<u8> {
    use crate::types::adt::{CLONE, COPY, FREE_ARGS};
    match r.u8()? {
        d if d & !(CLONE | COPY | FREE_ARGS) == 0 => Ok(d),
        _ => Err(Malformed("invalid metadata derives")),
    }
}

pub(super) fn read_struct<'a>(r: &mut Reader<'a>) -> WResult<Decl<'a>> {
    let derives = read_derives(r)?;
    let must_use = read_must_use(r)?;
    let (shape, union) = read_struct_shape(r)?;
    let repr = read_repr(r, false)?;
    let fields = read_fields(r)?;
    let members = read_members(r)?;
    let (params, variances, regions) = read_generics(r)?;
    Ok(Decl::Struct {
        derives,
        must_use,
        shape,
        union,
        repr,
        fields,
        members,
        params,
        variances,
        regions,
    })
}

pub(super) fn read_enum<'a>(r: &mut Reader<'a>) -> WResult<Decl<'a>> {
    let derives = read_derives(r)?;
    let must_use = read_must_use(r)?;
    let repr = read_repr(r, true)?;
    let n = r.count(25)?;
    let mut variants = Vec::with_capacity(n as usize);
    for _ in 0..n {
        let ordinal = r.u32()?;
        let code = r.u8()?;
        let shape = match code & 3 {
            0 => Shape::Record,
            1 => Shape::Tuple,
            2 if code < 8 => Shape::Unit,
            _ => return Err(Malformed("invalid metadata struct shape")),
        };
        let explicit = code & 4 != 0;
        let discr = u128::from(r.u64()?) | u128::from(r.u64()?) << 64;
        let fields = read_fields(r)?;
        variants.push(VariantRecord {
            ordinal,
            shape,
            explicit,
            discr,
            fields,
        });
    }
    let members = read_members(r)?;
    let (params, variances, regions) = read_generics(r)?;
    Ok(Decl::Enum {
        derives,
        must_use,
        repr,
        variants,
        members,
        params,
        variances,
        regions,
    })
}

/// Writes a variant as [`read_enum`] reads it: its declaration's
/// ordinal, shape, discriminant bits and fields.
pub fn write_variant(
    w: &mut Writer,
    ordinal: u32,
    (shape, explicit): (Shape, bool),
    discr: u128,
    fields: &[(String, u32, bool)],
) {
    w.u32(ordinal);
    // An explicit discriminant sets bit 2 of its shape code (version 31:
    // `Tuple() = 7` makes its enum ineligible for integer casts).
    let code = match shape {
        Shape::Record => 0,
        Shape::Tuple => 1,
        Shape::Unit => 2,
    };
    w.u8(code | u8::from(explicit) << 2);
    w.u64(discr as u64);
    w.u64((discr >> 64) as u64);
    write_fields(w, fields);
}

pub(super) fn read_variant<'a>(r: &mut Reader<'a>) -> WResult<Decl<'a>> {
    if r.bool()? {
        return Err(Malformed("invalid metadata enum variant"));
    }
    Ok(Decl::Variant {
        owner: r.u32()?,
        index: r.u32()?,
    })
}

impl super::Artifact {
    /// Checks inherent members: each one's impl is an inherent impl's
    /// head and its declaration a function or a constant (version 25; one
    /// its provider could not transport, or whose impl it could not, is
    /// opaque).
    pub(super) fn check_members(&self, members: &[MemberRecord]) -> WResult<()> {
        use super::DeclKind;
        let kind = |o: u32| self.head_at(o).map(|h| h.kind);
        let member = |m: &MemberRecord| {
            matches!(
                (kind(m.owner), kind(m.ordinal)),
                (
                    Some(DeclKind::Inherent),
                    Some(DeclKind::Function | DeclKind::Const | DeclKind::Opaque)
                ) | (Some(DeclKind::Hidden), Some(DeclKind::Opaque))
            )
        };
        if !members.iter().all(member) {
            return Err(Malformed("invalid metadata inherent member"));
        }
        Ok(())
    }

    /// Checks outlives predicates over `count` lifetimes: bound regions
    /// of those lifetimes (or `'static`) and type records.
    pub(super) fn check_outlives(
        &self,
        count: u32,
        outlives: &[(OutlivesSubject, u32)],
    ) -> WResult<()> {
        let region = |r: u32| r == 0 || (r >> 16 == 1 << 15 && r & 0xffff < count);
        let ok = outlives.iter().all(|&(subject, bound)| {
            region(bound)
                && match subject {
                    OutlivesSubject::Region(r) => region(r),
                    OutlivesSubject::Type(t) => t < self.type_count(),
                }
        });
        if !ok {
            return Err(Malformed("invalid metadata outlives predicate"));
        }
        Ok(())
    }

    /// Checks enum `ordinal`'s variants against their heads: each names
    /// its variant declaration, which names this enum and its index.
    pub(super) fn check_enum(&self, ordinal: u32, variants: &[VariantRecord<'_>]) -> WResult<()> {
        let names = |o: u32, index: usize| {
            let head = self
                .head_at(o)
                .filter(|h| h.kind == super::DeclKind::Variant);
            matches!(head.map(|h| self.decode(&h)), Some(Ok(Decl::Variant { owner, index: i })) if owner == ordinal && i as usize == index)
        };
        for (index, v) in variants.iter().enumerate() {
            if !names(v.ordinal, index) || v.fields.iter().any(|f| f.ty >= self.type_count()) {
                return Err(Malformed("invalid metadata enum variant"));
            }
        }
        Ok(())
    }

    /// Checks variant head `ordinal`: its enum is an earlier enum head
    /// with that variant.
    pub(super) fn check_variant(&self, ordinal: u32, owner: u32, index: u32) -> WResult<()> {
        let head = self
            .head_at(owner)
            .filter(|h| h.kind == super::DeclKind::Enum && owner < ordinal);
        match head.map(|h| self.decode(&h)) {
            Some(Ok(Decl::Enum { variants, .. })) if (index as usize) < variants.len() => Ok(()),
            _ => Err(Malformed("invalid metadata enum variant")),
        }
    }
}
