//! Crate metadata: the artifact a library publishes with
//! `--metadata-output` and the crate graph a client admits with
//! `--extern ALIAS=FILE` and `--dependency-metadata FILE`.
//!
//! An artifact is one versioned, little-endian packet:
//!
//! ```text
//! header      MAGIC[8] TARGET:u32 ABI:u8 VERSION:u16        (15 bytes)
//! identity    NAME DISAMBIGUATOR                            (strings: u32 length, bytes)
//! source      0 | 1 PROFILE                                 a library or a source core
//! directory   (OFFSET:u32 LEN:u32)*20                       the sections below, in this order (version 37)
//! deps        N (NAME DISAMBIGUATOR)*N                      every crate of the provider's graph
//! names       N 0:u32 END:u32*N BYTES                       each distinct name once, by index
//! decls       (KIND:u8 SUB:u8 FLAGS:u8 0:u8 NAME:u32 PARENT:u32 PAYLOAD:u32 LINK:u32)*N   the fixed declaration heads
//! type index  OFFSET:u32*N                                  each type record's offset
//! types       RECORD*N                                      each naming only earlier records
//! payloads    BYTES                                         each head's record, decoded on demand
//! namespace   (MODULE:u32 NAME:u32 CRATE:u32 ORDINAL:u32)*N crate PRIMITIVE: a primitive type (version 23)
//! members     (TRAIT:u32 MEMBER:u32)*N                      each trait's functions and constants
//! roles       N (TAG:u8 SPELLING CRATE:u32 ORDINAL:u32)*N   source diagnostic (254) and language (255) items
//! stability   N FEATURE*N P (FEATURE OPT OPT)*P (M (ORDINAL:u32 POLICY:u32)*M)*2  defined library features and distinct policies; unstable, then const-unstable declarations ([`marks`])
//! primitives  N (CODE:u32 MEMBERS)*N                        a source core's primitive inherent members (version 16)
//! macros      EDITION N MACRO*N M (MODULE:u32 NAME INDEX:u32)*M      exported macros and their bindings (version 17)
//!             N (ORDINAL:u32 NOTE)*N                        deprecated declarations (version 17, [`macros`])
//! files       N PATH*N                                      the requested paths call sites name (version 19)
//! templates   (LEN:u32 BYTES)*                               a source core's body templates (version 6), last in the file
//! closures    COUNT:u32 N 0:u32 END:u32*N BYTES             its templates' closures (version 26)
//! legacy      N (ORDINAL:u32 END:u32)*N M POSITION:u32*M    legacy const functions' positions (version 30, [`marks`])
//! extensions  N (CRATE:u32 ORDINAL:u32 MEMBERS)*N           a library's inherent members of a dependency's types (version 41)
//! places      N P (ORDINAL:u32 PATH:u32)*N END:u32*P TEXT   declarations their head's module does not hold directly (version 41, [`marks`])
//! instances   N BITS (FIRST:u32)*(2^BITS + 1) (KEY:u32*2)*N   the generic instances its object defines (version 45, [`instances`])
//! lines       LINE:u32*N                                    where its sites are (version 50, [`lines`])
//! ```
//!
//! The directory (version 37, [`pack`]) lets a client read a section, and
//! one record of a fixed table, without parsing what precedes it. A head
//! holds what binding a declaration needs ([`Head`]): its name, parent
//! module, an opaque or hidden one's definition kind and namespace, a
//! variant's enum and shape and a private inherent member's privacy. A
//! binding's name word holds its namespace and privacy, or that it binds no
//! name ([`Binding`]).
//!
//! A head's link is a variant's enum. A providing core ([`PROVIDING_PROFILE`]) compiles each
//! concrete function in its own unit: the function's head says so
//! ([`HEAD_PROVIDED`]), its payload's symbol is the unit's definition and
//! its template travels only when the constant evaluator may run it
//! ([`HEAD_CONST`]).
//!
//! Version 39: three sorted tables say what a client would otherwise
//! scan every declaration for. The impls by trait and by `Self` head
//! ([`section::IMPLS_BY_TRAIT`], [`section::IMPLS_BY_HEAD`]) list each
//! trait impl under its trait and under its `Self`'s nominal head, with
//! its specialization parent; the member owners
//! ([`section::MEMBER_OWNERS`]) list each trait member and inherent
//! member under its ordinal ([`index`]). A bodiless declared intrinsic's
//! head says so ([`HEAD_INTRINSIC`]).
//!
//! Version 40: what a client pays for a provider it barely uses. The
//! templates are the file's last bytes ([`section::physical`]) and each
//! starts with its length: a client reads what precedes them
//! ([`Artifact::open`]) and one template when an instance asks for it
//! ([`Artifact::template`]), by position. The declarations whose linker
//! symbol a client could hold are listed ([`section::HELD_SYMBOLS`]). A
//! template's locals name no definition, and a providing core's
//! parameters and locals are no declarations: over half of a core's
//! definitions, which no record names.
//!
//! An unstable declaration's record is its feature, then its `implied_by`
//! and `old_name` features, each `0 | 1 NAME`, in ordinal order. A
//! const-unstable function's, and a trait's whose member calls in const
//! contexts are, follow alike (version 41).
//!
//! A function's payload is its symbol, signature record, a mode byte (0
//! runtime, 1 `const fn`, 2 compile-time only: `#[rustc_comptime]`,
//! version 5; 3 a `#[rustc_promotable]` `const fn`, version 6), its `#[must_use]` contract and its body template
//! reference (version 6): 0 for none, 1 and the template's offset in the
//! templates area ([`template`]), or 2 and the capability its body
//! needs that the profile lacks, then (version 8) its type parameters:
//! each one's ordinal (a hidden generic head) and whether it is sized,
//! and whether it is a declared intrinsic (a bodiless `#[rustc_intrinsic]`,
//! 1; version 33: one with a fallback body, 2).
//! A parameter type record names that ordinal and its index.
//!
//! A struct's payload is its derives, `#[must_use]` contract, (version 7) its
//! shape (0 record, 1 tuple, 2 unit) and representation hints (flags
//! `C`/`Rust`/`transparent`, packed and align), its fields (a tuple struct's
//! with empty names), and its inherent members: each member function's
//! ordinal, whether it declares a `self` receiver and whether it is public,
//! then (version 9) its impl's ordinal (a hidden head), the impl's `Self`
//! type record and its type parameter count (the member's first parameters).
//! A source core's members are its published definitions; a client registers
//! them with their impls. A generic struct (version 9) lists its type
//! parameters as a function does, then each one's variance (0 co, 1 contra, 2
//! in, 3 bi); a nominal type record lists its type arguments. A tuple or unit
//! struct's value constructor is its own declaration naming the struct.
//!
//! A source core's function lists (version 10) its trait predicates but
//! the sizing ones after its intrinsic flag: each the trait's identity
//! and its type arguments, `Self` first. Its trait (version 10) is its
//! `Self` definition's ordinal, whether it is an auto and an unsafe
//! trait, its parameters, supertrait predicates and member functions
//! (with receiver and `final` flags); each trait
//! impl is a head at its `Self` definition: the trait application,
//! polarity, lifetime count (bound regions `0:i` of its types), its
//! parameters, predicates and each trait member's implementation.
//!
//! A source core (version 11) publishes its enums ([`nominal`]): an
//! enum's payload is a struct's with its variants for its shape and
//! fields; each variant is one declaration in both namespaces naming its
//! enum. A type record may be a trait object (its traits' identities,
//! binder, arguments and lifetime bound); a trait lists its objects'
//! inherent members (`impl dyn Trait`), its dyn compatibility verdict and
//! the members its objects lack ([`MEMBER_OPTOUT`]).
//!
//! Lifetime parameters travel too (version 12): a nominal type record
//! and a trait predicate list their lifetime arguments (raw regions,
//! `'static` or bound) before their type arguments; a struct's or enum's
//! generics end with its lifetimes' variances and outlives predicates
//! (its fields name its lifetimes as bound regions `0:i`); a trait lists
//! its lifetime count, which its members' signatures bind first (as an
//! impl's members bind the impl's); a function lists each lifetime's
//! early-bound flag and its outlives predicates. A trait lists its
//! associated type declarations (each a head naming its trait and its
//! built-in result bounds); a type record may be a projection (the
//! declaration, its trait and the application's arguments), and an
//! object lists its equated associated types with their values after
//! its principal's type arguments.
//!
//! Const traits travel too (version 13, `const_trait_impl`): a trait and
//! an impl carry their `const` flag, a trait member its
//! [`MEMBER_NONCONST`] flag (`#[rustc_non_const_trait_method]`); a trait
//! predicate its bound's constness (version 14: `[const]`, `const`).
//!
//! Const generics and specialization travel too (version 15): a
//! parameter record names a const parameter's primitive value type; a
//! type record may be a const parameter, a const value or an array whose
//! length is a const term; a body template may read a const parameter;
//! a trait impl names its specialization parent (`min_specialization`).
//!
//! A source core's inherent members of primitive types travel too
//! (version 16, `#![rustc_coherence_is_core]`: `impl<T> [T]`): each
//! primitive's members, as a struct's, under its owner code (the offset
//! of [`crate::types::primitive_owner`] from
//! [`crate::types::PRIMITIVE_OWNERS`]). A trait's `const` byte is a
//! flags byte: 1 `const trait`, 2 `#[rustc_deny_explicit_impl]`.
//!
//! A source core publishes every definition of its crate, in definition
//! order, so a declaration's ordinal is its definition's (the
//! reference's numbering of a client's definitions), but for a tuple or
//! unit variant's value definition, which shares its variant's; its
//! private definitions are hidden heads: their definition kind alone.
//!
//! A declaration's identity is `(crate, ordinal)`: crate 0 is the
//! artifact's own, crate `k` its `k`-th dependency; ordinal [`ROOT`]
//! names a crate's root module. The namespace lists each published
//! module's public bindings, re-exports resolved to the original
//! definition's identity, so a client resolves visible names without the
//! provider's source and an alias keeps the original symbol.
//!
//! A declaration the client cannot reconstruct yet (an associated item or a
//! lifetime-generic declaration) is an opaque head: its namespace, definition
//! kind and the missing capability, so a client resolves its name and reports
//! the capability as unimplemented only when it names it.
//!
//! Version 18: a namespace binding's flags byte is its namespace (bit 0,
//! value) and (bit 1) whether it is private: a source core lists its
//! private bindings too, so a client reports a private name as the
//! reference does rather than as unresolved. A type record may be a pattern
//! type over an earlier record ([`crate::types::ty::NOT_NULL`] alone), and
//! a macro record names the builtin expansion its `#[rustc_builtin_macro]`
//! attribute claims ([`crate::expand::declared`]).
//!
//! Version 19: a function's mode byte has bit 4 ([`TRACKED`]) for a
//! function that tracks its caller (`#[track_caller]`, or an impl member
//! of a tracked trait member); a body template lists its call sites that
//! may pass a caller location (a tracked callee's, a trait member's and
//! `caller_location`'s) and its checks that may fail (an index's, an
//! integer operation's), each with its path in the files section, its
//! line and its column.
//!
//! Version 34: a function's mode byte has bit 5 ([`TARGET_FEATURES`])
//! for a function with `#[target_feature]`s, its enabled set (two `u64`
//! words over [`crate::isa::features::Table`]) and whether it is declared
//! safe (then its signature is `unsafe`) following the byte.
//!
//! Version 20: a pattern type record lists its pattern's inclusive ranges
//! (count, then each bound as two little-endian `u64` halves); no range
//! is `!null`. A representation's flags byte has bit 3 for `simd`.
//!
//! Version 21: an extern type is a declaration of kind
//! [`DeclKind::Foreign`] without payload, and a type record
//! ([`tag::FOREIGN`]) names one by crate and ordinal.
//!
//! Version 22: a trait impl's polarity byte is 2 for a reservation impl
//! (`#[rustc_reservation_impl]`), never selected.
//!
//! Version 23: a namespace binding's crate may be [`PRIMITIVE`], its
//! ordinal then an index of [`crate::names::PRIMITIVES`]: a re-export of
//! a primitive type (core's `primitive` module), which every client binds
//! to its own primitive definition.
//!
//! Version 24: a struct's shape byte is 3 for a source core's union
//! (record-shaped fields). A source core's type alias is a declaration of
//! kind [`DeclKind::Alias`]: its target's type record, its type parameters
//! and its lifetime count. A source core's struct or enum travels whatever
//! its built-in bits: those beyond Clone and Copy are its source impls',
//! which travel as trait impls. A constant's value image is optional,
//! followed by its initializer's body template (a source core's constant
//! without a scalar value; the template's signature is [`template::NO_DEF`])
//! and its owner's type parameters; a source core's trait constant may have
//! neither value nor template. A trait lists its constants and an impl its
//! `(declaration, definition)` pairs, the definition `u32::MAX` for the
//! trait's default. A trait impl that fails over an opaque `Self` is a hidden
//! head. A source core's trait alias is a declaration of kind
//! [`DeclKind::TraitAlias`] with a trait's payload (its bounds its
//! supertraits, no members).
//!
//! Version 25: an exported macro lists the library features its
//! `#[allow_internal_unstable]` grants ([`macros::MacroDecl::features`]),
//! and a type parameter record carries its default's type record
//! ([`ParamRecord::default`]).
//!
//! Version 26: a body template's closure type is a record of tag
//! [`tag::CLOSURE`]: its key among the bodies, its lifetime arguments and
//! its type arguments. A closure's body starts with its record
//! ([`closure::ClosureRecord`]), or says which capability it needs that the
//! profile lacks.
//!
//! Version 27: an associated type declaration ends with its own
//! lifetime count, nonzero for a generic associated type over lifetimes
//! only (core's `Pattern::Searcher<'a>`); its projections carry the
//! trait application's lifetimes then its own, and an impl's definition
//! is a type over the impl's lifetimes then the family's (bound regions
//! `0:i`). A body template carries its match guards' statements and
//! binding views ([`template`]).
//!
//! Version 35: a closure's record lists after its `Copy` flag its
//! generated flavour ([`crate::types::generated::Generated::flavor`]) and its
//! yielded type record ([`template::NO_DEF`] for none), and the template of a
//! generated body has suspensions ([`template`]). A source core's generated
//! bodies travel under the profile [`GENERATED_PROFILE`] alone, whose
//! artifact has the profile's row version ([`GENERATED_ROW`]) for its version
//! word.
//!
//! Version 36: the record of a generated body lists, after its call
//! signature, the types its suspensions hold ([`crate::types::witness`]).
//!
//! Version 43: a constant lists its own lifetimes and outlives predicates
//! as a function does, a closure's type record names the crate that
//! has its body, and the link contract ends with the
//! statics `#[used]` keeps ([`link::Link::kept`]).
//!
//! Version 45: the generic instances the library's object defines for its
//! clients ([`instances`]).
//!
//! Version 46: a function's lifetimes say which are its impl's or trait's,
//! and list the declaration order of its own early ones where its signature
//! names them in another ([`nominal::ItemRegions`]). Any function's
//! opaque results are records of their own, with their bounds and hidden
//! types ([`results::ResultRecord`], before only a trait method's); one
//! with a bound that no record can name still has its hidden type in the
//! signature. A trait has a `#[must_use]` contract and lists after its
//! supertraits its predicates on other subjects, which its applications
//! and impls must meet, and the head of a `#[non_exhaustive]` struct, enum
//! or variant says so ([`HEAD_OPEN`]). A `default` member of an
//! implementation is marked ([`HEAD_DEFAULT`]), and so is a trait's member
//! with a default body ([`MEMBER_PROVIDED`]). An impl's index record
//! names the type of its header that a client may wait for before it states
//! the impl ([`index::ImplRow`]).
//!
//! Version 50: what a record states does not change with an edit before it.
//! A template numbers its own nodes ([`template`]) and names its
//! declaration, and an `impl Trait` parameter is named by its position. The
//! lines of its sites are in a section of their own ([`lines`]). Outside
//! its crate a declaration is known by its ordinal alone, and a closure by
//! its place in its function ([`numbers`]): in type identities, in symbols
//! and in the keys of shared instances, which end their symbols.
//!
//! Version 51: dependents record a hash of a crate's interface, not of all
//! it states ([`Identity`]), and a library what else its object relies on
//! ([`asked`]).
//!
//! Version 52: a library publishes the declarations that its clients reach
//! ([`reach`]), and lists the names of its private ones apart ([`private`]).
//! Bodies are no part of the interface either ([`bodies`]); the sites in them
//! state their lines.
//!
//! A source core's roles bind its language and diagnostic items to its
//! own declarations: a role naming another crate's declaration is
//! refused at admission.
//!
//! Admission ([`Graph::load`]) checks the header, the directory, the
//! dependency identities and the small sections it reads whole (roles,
//! stability, primitives, macros, files, legacy); it trusts what the
//! provider proved. A head, a name, a type record and a declaration's
//! payload are read when a phase demands them ([`Artifact::head`],
//! [`Artifact::decl`]), their indexes checked then; the self-check
//! ([`verifies`]) decodes and cross-checks every record at admission
//! instead. The typer reconstructs the demanded
//! declarations ([`crate::types::imported`]); lowering names their
//! symbols ([`crate::lower`]).

pub mod asked;
pub mod bodies;
pub mod closure;
mod copied;
pub mod export;
pub mod extent;
mod graph;
pub mod host;
pub mod import;
pub mod index;
pub mod inlining;
pub mod instances;
pub mod lines;
pub mod link;
pub mod macros;
pub mod marks;
pub mod nominal;
pub mod numbers;
pub mod pack;
pub mod private;
pub mod profiles;
pub mod reach;
mod references;
pub mod results;
pub mod template;
mod unnamed;
pub mod value;
pub mod wire;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::configuration::Platform;
use extent::Extent;
pub use graph::{Entry, Extern, Graph};
pub use profiles::{
    GENERATED_PROFILE, HOSTED_CORE_PROFILE, LIBRARY_PROFILE, PROVIDING_PROFILE, is_hosted,
    is_providing,
};
use wire::{Malformed, Reader, WResult};

/// The artifact magic.
pub const MAGIC: [u8; 8] = *b"RGSMETA\n";
/// The version of the Rust ABI that the crate's native code was compiled
/// for, at byte 12: raised with any change of a type's layout, a calling
/// convention, a vtable's slots or a mangled name, which would link and
/// then misbehave. An installed library of another one is refused where it
/// is loaded, before anything links.
pub const ABI: u8 = 1;
/// The artifact schema version, at bytes 13..15.
pub const VERSION: u16 = 52;
pub const GENERATED_ROW: u16 = 16;

/// Whether a crate for `platform` can use the crate `name`, compiled for
/// `own` as `profile`: a macro crate runs on the host.
fn usable(
    (name, own, profile): (&str, Platform, Option<&str>),
    platform: Platform,
) -> Result<(), String> {
    if own == platform || profile == Some(host::PROFILE) {
        return Ok(());
    }
    let (own, platform) = (own.name(), platform.name());
    Err(format!(
        "couldn't find crate `{name}` with expected target triple {platform}: this one is for {own}"
    ))
}

/// The version word of an artifact with source descriptor `profile`.
pub fn schema_word(profile: Option<&str>) -> u16 {
    match profile {
        Some(GENERATED_PROFILE) => GENERATED_ROW,
        _ => VERSION,
    }
}

const UNSUPPORTED_ROW: &str = "unsupported source row version or defining edition";
/// The role tag of a source diagnostic item.
pub const DIAGNOSTIC_ROLE: u8 = 254;
/// The role tag of a source language item.
pub const LANG_ROLE: u8 = 255;

/// A function mode byte's flag: the function tracks its caller (version
/// 19).
pub const TRACKED: u8 = 0x10;
/// A function mode byte's flag: its target features follow (version 34).
pub const TARGET_FEATURES: u8 = 0x20;
/// A function mode byte's flag: where it is defined follows (version
/// 41), as a call through a pointer to it reports. A tracked function
/// and the callable traits' members have it.
pub const SITED: u8 = 0x40;
/// A function mode byte's flag: its result names opaque types of its own,
/// its record ending with them (a trait method's since version 41, any
/// function's since 46: [`results::ResultRecord`]).
pub const RESULTS: u8 = 0x80;
/// The ordinal of a crate's root module.
pub const ROOT: u32 = u32::MAX;
/// A namespace binding's crate naming a primitive type (version 23).
pub const PRIMITIVE: u32 = u32::MAX;
/// A constant's call of an imported `const fn`: the artifact carries no
/// body templates yet, so neither constant evaluator can run one.
pub const IMPORTED_BODY: &str = "constant execution of imported function bodies is not implemented";

/// What a declaration is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DeclKind {
    Module = 0,
    Function = 1,
    /// A struct with named fields.
    Struct = 2,
    Const = 3,
    Static = 4,
    /// A declaration outside the transported profile.
    Opaque = 5,
    /// A source core's private definition: its identity alone.
    Hidden = 6,
    /// A tuple or unit struct's value constructor.
    Constructor = 7,
    /// A source core's trait (version 10).
    Trait = 8,
    /// A source core's trait impl, at its `Self` definition (version 10).
    Impl = 9,
    /// A source core's enum (version 11, [`nominal`]).
    Enum = 10,
    /// A source core's enum variant, in either namespace (version 11).
    Variant = 11,
    /// A source core's trait's associated type declaration (version 12).
    AssocType = 12,
    /// A source core's extern type (version 21).
    Foreign = 13,
    /// A source core's type alias (version 24).
    Alias = 14,
    /// A source core's trait alias (version 24): a trait's payload, its
    /// bounds as its supertraits, without members or impls.
    TraitAlias = 15,
    /// An inherent impl with members, at its `Self` definition (version
    /// 41).
    Inherent = 16,
}

impl DeclKind {
    /// How many there are.
    const COUNT: usize = 17;

    fn of(tag: u8) -> WResult<DeclKind> {
        Ok(match tag {
            0 => DeclKind::Module,
            1 => DeclKind::Function,
            2 => DeclKind::Struct,
            3 => DeclKind::Const,
            4 => DeclKind::Static,
            5 => DeclKind::Opaque,
            6 => DeclKind::Hidden,
            7 => DeclKind::Constructor,
            8 => DeclKind::Trait,
            9 => DeclKind::Impl,
            10 => DeclKind::Enum,
            11 => DeclKind::Variant,
            12 => DeclKind::AssocType,
            13 => DeclKind::Foreign,
            14 => DeclKind::Alias,
            15 => DeclKind::TraitAlias,
            16 => DeclKind::Inherent,
            _ => return Err(Malformed("invalid declaration kind")),
        })
    }
}

/// The definition kinds an opaque declaration may have, by code.
pub const OPAQUE_KINDS: [crate::names::DefKind; 11] = {
    use crate::names::DefKind as K;
    [
        K::Module,
        K::Function,
        K::Struct,
        K::Constructor,
        K::Enum,
        K::Variant,
        K::Trait,
        K::TraitAlias,
        K::Alias,
        K::Const,
        K::Static,
    ]
};

/// The definition kinds of hidden declarations, by code: every kind.
pub const HIDDEN_KINDS: [crate::names::DefKind; 25] = {
    use crate::names::DefKind as K;
    [
        K::Primitive,
        K::Module,
        K::Function,
        K::Struct,
        K::Constructor,
        K::Enum,
        K::Variant,
        K::Trait,
        K::TraitAlias,
        K::BuiltinTrait,
        K::Alias,
        K::Const,
        K::Static,
        K::Generic,
        K::Local,
        K::Parameter,
        K::SelfType,
        K::Macro,
        K::BuiltinMacro,
        K::ExternCrate,
        K::ForeignType,
        K::Label,
        K::Lifetime,
        K::AsyncBlock,
        K::GeneratorBlock,
    ]
};

/// Type record tags.
pub mod tag {
    pub const NEVER: u8 = 0;
    pub const PRIM: u8 = 1;
    pub const TUPLE: u8 = 2;
    pub const ARRAY: u8 = 3;
    pub const SLICE: u8 = 4;
    pub const POINTER: u8 = 5;
    pub const REFERENCE: u8 = 6;
    pub const FUNCTION: u8 = 7;
    pub const ADT: u8 = 8;
    /// A function item (body templates).
    pub const FN_ITEM: u8 = 9;
    /// A type parameter of the artifact's own generic declaration.
    pub const PARAM: u8 = 10;
    /// A trait object (version 11).
    pub const DYN: u8 = 11;
    /// An associated type projection (version 12).
    pub const PROJECTION: u8 = 12;
    /// A const parameter, a const value and an array of a const-term
    /// length (version 15).
    pub const CONST_PARAM: u8 = 13;
    pub const CONST_VALUE: u8 = 14;
    pub const ARRAY_N: u8 = 15;
    /// A pattern type over an earlier record (version 18).
    pub const PATTERN: u8 = 16;
    /// An extern type (version 21).
    pub const FOREIGN: u8 = 17;
    /// A template's closure type (version 26).
    pub const CLOSURE: u8 = 18;
    /// A fieldless aggregate const value (version 28: core's `{
    /// AO::Relaxed }`).
    pub const CONST_AGGREGATE: u8 = 19;
    /// A trait method's opaque result (version 41).
    pub const OPAQUE: u8 = 20;
}

/// One decoded type record; type operands are record indices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeRecord {
    Never,
    Prim(u8),
    Tuple(Vec<u32>),
    Array(u32, u64),
    Slice(u32),
    /// A pattern type: its base and pattern's inclusive ranges, none for
    /// `!null` (version 18; ranges version 20).
    Pattern(u32, Vec<(u128, u128)>),
    /// An extern type's declaration (version 21).
    Foreign {
        krate: u32,
        ordinal: u32,
    },
    Pointer(bool, u32),
    /// Mutability, the region's raw identity ([`crate::types::ty::Region::raw`]:
    /// `'static` or a bound region) and the referent.
    Reference(bool, u32, u32),
    Function {
        binders: u16,
        is_unsafe: bool,
        c_abi: crate::types::ty::Conv,
        params: Vec<u32>,
        result: u32,
    },
    /// A nominal declaration `(crate, ordinal)`, its lifetime arguments
    /// (raw regions, version 12) and its type argument records.
    Adt {
        krate: u32,
        ordinal: u32,
        args: Vec<u32>,
        targs: Vec<u32>,
    },
    /// A function declaration `(crate, ordinal)`, its signature record,
    /// its early-bound lifetime arguments (version 48) and its type
    /// argument records.
    FnItem {
        krate: u32,
        ordinal: u32,
        sig: u32,
        args: Vec<u32>,
        targs: Vec<u32>,
    },
    /// A type parameter: its definition's ordinal in this artifact (a
    /// source core's hidden head), its index among its owner's
    /// parameters, and whether it is sized.
    Param {
        ordinal: u32,
        index: u32,
        sized: bool,
    },
    /// A const parameter (version 15): its definition's ordinal, index
    /// and value type record.
    ConstParam {
        ordinal: u32,
        index: u32,
        ty: u32,
    },
    /// A const value (version 15): its type record and bits.
    ConstValue {
        ty: u32,
        bits: u128,
    },
    /// A fieldless aggregate const value (version 28): its type record
    /// and its variant's position in an enum or struct ([`u32::MAX`] for
    /// a tuple or array).
    ConstAggregate {
        ty: u32,
        position: u32,
    },
    /// An array whose length is a const term (version 15): the element
    /// and length records.
    ArrayN {
        elem: u32,
        len: u32,
    },
    /// An associated type projection `<Self as Trait<..>>::Item` (version
    /// 12): the declaration and its trait `(crate, ordinal)`, the trait
    /// application's lifetime arguments (raw regions) and type argument
    /// records, `Self` first.
    Projection {
        assoc: (u32, u32),
        owner: (u32, u32),
        args: Vec<u32>,
        targs: Vec<u32>,
    },
    /// A function's opaque result (version 41): the function `(crate,
    /// ordinal)`, its place among the function's results, its
    /// lifetime arguments (raw regions) and its type argument records.
    Opaque {
        krate: u32,
        ordinal: u32,
        index: u32,
        args: Vec<u32>,
        targs: Vec<u32>,
    },
    /// A trait object (version 11): its principal trait `(crate,
    /// ordinal)`, if any, its binder's region count, the equated
    /// associated types' and the auto traits' identities, the principal's
    /// lifetime arguments (raw regions) and type argument records (then
    /// each equality's value), and its lifetime bound (a raw region).
    /// A template's closure (version 26): its crate, its key among that
    /// one's bodies, its lifetime arguments (raw regions) and its type
    /// argument records.
    Closure {
        krate: u32,
        closure: bodies::Key,
        args: Vec<u32>,
        targs: Vec<u32>,
    },
    Dyn {
        principal: Option<(u32, u32)>,
        binders: u32,
        assoc: Vec<(u32, u32)>,
        autos: Vec<(u32, u32)>,
        args: Vec<u32>,
        targs: Vec<u32>,
        region: u32,
    },
}

/// A declaration's head: a fixed [`HEAD_BYTES`] record of the heads
/// section, read when asked ([`Artifact::head`]).
#[derive(Clone, Copy, Debug)]
pub struct Head {
    pub kind: DeclKind,
    /// An opaque or hidden declaration's definition kind: its index in
    /// [`OPAQUE_KINDS`] or [`HIDDEN_KINDS`]; a function's
    /// [`HEAD_WAS_SAFE`], [`HEAD_INHERITS`], [`HEAD_HINTS`],
    /// [`HEAD_COPIED`] and [`HEAD_FOLLOWS`].
    pub sub: u8,
    /// [`HEAD_VALUE`], [`HEAD_PRIVATE`], [`HEAD_UNIT`], [`HEAD_TUPLE`],
    /// [`HEAD_OPEN`].
    pub flags: u8,
    /// Whether it is in the value namespace.
    pub value_ns: bool,
    /// Its name ([`Artifact::name`]).
    pub name: u32,
    /// The ordinal of the published module that defines it, or [`ROOT`].
    pub parent: u32,
    payload: u32,
    /// A variant's enum, else [`ROOT`].
    pub link: u32,
}

/// The payload of a place whose declaration the crate keeps to itself, among
/// others that it publishes. Such a hidden head has no name.
pub const UNPUBLISHED: u32 = u32::MAX;

/// A head record: `KIND:u8 SUB:u8 FLAGS:u8 0:u8 NAME:u32 PARENT:u32
/// PAYLOAD:u32 LINK:u32`.
pub const HEAD_BYTES: usize = 20;
/// A head in the value namespace.
pub const HEAD_VALUE: u8 = 1;
/// A source core's private inherent member, of whatever type: accessible
/// from no client module.
pub const HEAD_PRIVATE: u8 = 2;
/// A unit variant, and a tuple variant: its value is its constructor.
pub const HEAD_UNIT: u8 = 4;
pub const HEAD_TUPLE: u8 = 8;
/// A `#[non_exhaustive]` struct, enum or variant (version 46; the bit is a
/// function's other): a client neither constructs it nor matches it as
/// complete.
pub const HEAD_OPEN: u8 = 16;
/// A `#[thread_local]` static (version 47; the bit is a variant's other),
/// which a client's code addresses in the running thread's storage.
pub const HEAD_THREAD_LOCAL: u8 = 4;
/// A function its provider's unit defines under its symbol (version 38,
/// a source core's concrete function): a client calls the symbol, and
/// only its constant evaluator instantiates the template, which a
/// [`HEAD_CONST`] function keeps.
pub const HEAD_PROVIDED: u8 = 16;
/// A function the constant evaluator may run: `const fn`, compile-time
/// only, promotable or a const impl's member.
pub const HEAD_CONST: u8 = 32;
/// A source core's bodiless declared intrinsic (version 39): its
/// payload's intrinsic byte is 1.
pub const HEAD_INTRINSIC: u8 = 64;
/// A `default` member of an implementation (version 46; the bit is a
/// variant's other): one that specializes it in another crate may override
/// it.
pub const HEAD_DEFAULT: u8 = 4;
/// A `#[fundamental]` type or trait (version 41): coherence sees through
/// the type to its first argument and takes the trait's implementations
/// for known.
pub const HEAD_FUNDAMENTAL: u8 = 128;
/// A trait's `#[rustc_specialization_trait]` and
/// `#[rustc_unsafe_specialization_marker]` (version 41; the bits are a
/// function's others): a minimal specialization may add its bound.
pub const HEAD_SPECIALIZATION: u8 = 16;
pub const HEAD_SPECIALIZATION_MARKER: u8 = 32;
/// The words of a trait's `#[rustc_skip_during_method_dispatch(array,
/// boxed_slice)]` (version 44; the bits are a variant's others): a method
/// call of an edition before the implementation for such a receiver was
/// written does not find the trait's by-value methods on it.
pub const HEAD_SKIP_ARRAY: u8 = 4;
pub const HEAD_SKIP_BOXED_SLICE: u8 = 8;
/// A function that was safe before edition 2024
/// (`#[rustc_deprecated_safe_2024]`, version 41), in its head's `sub`.
pub const HEAD_WAS_SAFE: u8 = 1;
/// A function whose arithmetic checks overflow as the crate that compiles
/// it does (`#[rustc_inherit_overflow_checks]`), not as its own.
pub const HEAD_INHERITS: u8 = 2;
/// Where a function's hints for its generated code start in its head's
/// `sub` ([`crate::lints::linkage::HINT_INLINE`] and the others).
pub const HEAD_HINTS: u32 = 2;
/// A provided function ([`HEAD_PROVIDED`]) whose template an optimized
/// client compiles for its direct calls, so its optimizer may inline
/// them: one marked `#[inline]`, or a small one without a hint
/// ([`copied`]). Its address is still its provider's.
pub const HEAD_COPIED: u8 = 64;
/// A provided `#[inline]` function that calls one whose arithmetic does
/// ([`HEAD_INHERITS`]), which its provider compiled with its own checks
/// (version 45).
pub const HEAD_FOLLOWS: u8 = 128;
/// A constant that is an inline constant of a published body (`const {
/// .. }`, version 41), in its head's `sub`: a nameless declaration after
/// the crate's own, which only templates name. An instance of its body
/// evaluates it, used or not.
pub const HEAD_INLINE_CONST: u8 = 1;

/// The artifact's sections, in directory order.
pub mod section {
    pub const DEPS: usize = 0;
    pub const NAMES: usize = 1;
    pub const HEADS: usize = 2;
    pub const TYPE_INDEX: usize = 3;
    pub const TYPES: usize = 4;
    pub const PAYLOADS: usize = 5;
    pub const NAMESPACE: usize = 6;
    pub const TRAIT_MEMBERS: usize = 7;
    pub const ROLES: usize = 8;
    pub const STABILITY: usize = 9;
    pub const PRIMITIVES: usize = 10;
    pub const MACROS: usize = 11;
    pub const FILES: usize = 12;
    pub const TEMPLATES: usize = 13;
    pub const CLOSURES: usize = 14;
    pub const LEGACY: usize = 15;
    pub const IMPLS_BY_TRAIT: usize = 16;
    pub const IMPLS_BY_HEAD: usize = 17;
    pub const MEMBER_OWNERS: usize = 18;
    pub const HELD_SYMBOLS: usize = 19;
    pub const EXTENSIONS: usize = 20;
    pub const LINK: usize = 21;
    pub const PLACES: usize = 22;
    pub const INSTANCES: usize = 23;
    pub const DYLIB_DEPS: usize = 24;
    pub const LINES: usize = 25;
    pub const ASKED: usize = 26;
    pub const PRIVATE: usize = 27;
    pub const BODIES: usize = 28;
    pub const HASHES: usize = 29;
    pub const BODY_TYPE_INDEX: usize = 30;
    pub const BODY_TYPES: usize = 31;
    pub const BODY_FILES: usize = 32;
    pub const COUNT: usize = 33;

    /// The sections that are no part of the crate's interface: a client
    /// asks them by key ([`super::asked`]), or only to explain an error
    /// ([`super::private`]).
    pub const BY_KEY: [usize; 10] = [
        INSTANCES,
        LINES,
        ASKED,
        PRIVATE,
        BODIES,
        HASHES,
        BODY_TYPE_INDEX,
        BODY_TYPES,
        BODY_FILES,
        TEMPLATES,
    ];

    /// The sections that a client reads apart, if at all: the first is where
    /// it stops when it opens the file.
    pub const LATE: [usize; 2] = [HASHES, TEMPLATES];

    /// The sections in the order the file holds them: directory order,
    /// but the templates last (version 40), so a client reads what
    /// precedes them and a template when an instance asks for it.
    pub fn physical() -> impl Iterator<Item = usize> {
        (0..COUNT).filter(|s| !LATE.contains(s)).chain(LATE)
    }
}

/// The name of section `s` in a report.
pub fn section_name(s: usize) -> &'static str {
    const NAMES: [&str; section::COUNT] = [
        "deps",
        "names",
        "heads",
        "type_index",
        "types",
        "payloads",
        "namespace",
        "trait_members",
        "roles",
        "stability",
        "primitives",
        "macros",
        "files",
        "templates",
        "closures",
        "legacy",
        "impls_by_trait",
        "impls_by_head",
        "member_owners",
        "held_symbols",
        "extensions",
        "link",
        "places",
        "instances",
        "dylib_deps",
        "lines",
        "asked",
        "private",
        "bodies",
        "hashes",
        "body_type_index",
        "body_types",
        "body_files",
    ];
    NAMES[s]
}

/// The sections in which the artifacts `a` and `b` differ, if both are some.
pub fn changed_sections(a: &[u8], b: &[u8]) -> Option<Vec<usize>> {
    let (of_a, of_b) = (Artifact::preamble(a).ok()?, Artifact::preamble(b).ok()?);
    let part = |bytes, (at, len): (u32, u32)| -> Option<&[u8]> {
        <[u8]>::get(bytes, at as usize..at as usize + len as usize)
    };
    let sections =
        (0..section::COUNT).filter(|&s| part(a, of_a.sections[s]) != part(b, of_b.sections[s]));
    Some(sections.collect())
}

/// The little-endian word at `at` of `bytes`.
fn word(bytes: &[u8], at: usize) -> Option<u32> {
    let b = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// A record field of a struct declaration.
#[derive(Clone, Copy, Debug)]
pub struct FieldRecord<'a> {
    pub name: &'a str,
    pub ty: u32,
    pub public: bool,
}

/// An inherent member function of a struct declaration: its ordinal in
/// the struct's artifact, whether it declares a `self` receiver and
/// whether it is public.
#[derive(Clone, Copy, Debug)]
pub struct MemberRecord {
    pub ordinal: u32,
    pub receiver: bool,
    pub public: bool,
    /// Its impl's ordinal ([`Decl::Inherent`]).
    pub owner: u32,
}

/// A generic declaration's type parameter: its ordinal (a hidden head),
/// whether it is sized and its built-in bounds
/// ([`crate::types::adt::COPY`], [`crate::types::adt::CLONE`], ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamRecord {
    pub ordinal: u32,
    pub sized: bool,
    /// An argument-position `impl` type's parameter, which no path
    /// writes (version 41: core's `ptr::from_raw_parts_mut::<T>`).
    pub synthetic: bool,
    pub bits: u8,
    /// A const parameter's primitive value type
    /// ([`crate::names::PRIMITIVES`] index), [`CONST_TYPED`] for another
    /// value type (version 28), or [`NOT_CONST`] (version 15).
    pub const_prim: u8,
    /// A [`CONST_TYPED`] parameter's value type, a type record (version
    /// 28: core's `const ORD: AtomicOrdering`), else [`NO_DEFAULT`].
    pub const_ty: u32,
    /// A type parameter's default, a type record over the earlier
    /// parameters, or [`NO_DEFAULT`] (version 25: core's `PartialEq<Rhs =
    /// Self>`).
    pub default: u32,
}

/// [`ParamRecord::default`] of a parameter without a default.
pub const NO_DEFAULT: u32 = u32::MAX;

/// [`ParamRecord::const_prim`] of a type parameter.
pub const NOT_CONST: u8 = u8::MAX;
/// [`ParamRecord::const_prim`] of a const parameter whose value type is
/// [`ParamRecord::const_ty`] (version 28).
pub const CONST_TYPED: u8 = u8::MAX - 1;

/// A trait predicate (version 10): the trait `(crate, ordinal)`, its
/// lifetime arguments (raw regions, version 12) and its type argument
/// records, `Self` first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PredRecord {
    pub krate: u32,
    pub ordinal: u32,
    pub args: Vec<u32>,
    pub targs: Vec<u32>,
    /// The bound's constness ([`crate::syntax::BOUND_PLAIN`],
    /// [`crate::syntax::BOUND_MAYBE_CONST`], [`crate::syntax::BOUND_CONST`]).
    pub constness: u8,
}

/// Whether raw region `r` is transportable: `'static` or a bound region
/// ([`crate::types::ty::Region::raw`]).
pub fn region_ok(r: u32) -> bool {
    r == 0 || r & 1 << 31 != 0
}

/// A declaration's `#[must_use]` contract: `None` without the
/// attribute, else its message, if any.
pub type MustUse<'a> = Option<Option<&'a str>>;

/// A function's body template.
#[derive(Clone, Copy, Debug)]
pub enum BodyRef<'a> {
    /// A library function's body is its provider's procedure.
    None,
    /// A source core's template ([`Artifact::body`]).
    Template,
    /// A source core's body outside the template profile: the missing
    /// capability.
    Refused(&'a str),
}

/// A declaration's payload.
#[derive(Clone, Debug)]
pub enum Decl<'a> {
    Module,
    /// An extern type (version 21).
    Foreign,
    /// Its linker symbol, its signature's type record, whether it is a
    /// `const fn` or compile-time only (`#[rustc_comptime]`), its
    /// `#[must_use]` contract and its body template.
    Function {
        symbol: &'a str,
        sig: u32,
        is_const: bool,
        comptime: bool,
        /// A `#[rustc_promotable]` `const fn`.
        promotable: bool,
        /// It tracks its caller (`#[track_caller]`, version 19).
        tracked: bool,
        /// Where it is defined, a site file, its line's row
        /// ([`Artifact::line`]) and column ([`SITED`]).
        site: Option<(u32, u32, u32)>,
        /// Its target features (version 34).
        features: Option<crate::isa::features::FnFeatures>,
        must_use: MustUse<'a>,
        body: BodyRef<'a>,
        /// Its type parameters.
        params: Vec<ParamRecord>,
        /// A source core's declared intrinsic (`#[rustc_intrinsic]`
        /// without a body), executed by its client's kernels.
        intrinsic: bool,
        /// A declared intrinsic written with a fallback body (version 33):
        /// its client selects `const_eval_select` by role
        /// ([`crate::lower::intrinsic_decl`]).
        fallback_intrinsic: bool,
        /// Its trait predicates (version 10).
        preds: Vec<PredRecord>,
        /// Its lifetimes and outlives predicates (version 12).
        regions: nominal::ItemRegions,
        /// Its opaque results (version 41).
        results: Vec<results::ResultRecord>,
    },
    /// Its derived built-in traits ([`crate::types::adt::CLONE`],
    /// [`crate::types::adt::COPY`]), its `#[must_use]` contract and its
    /// fields in declaration order.
    Struct {
        derives: u8,
        must_use: MustUse<'a>,
        /// Its shape and representation hints, and whether it is a
        /// union (version 24, a record's shape).
        shape: crate::syntax::Shape,
        union: bool,
        repr: crate::types::adt::Repr,
        /// Its fields in declaration order (a tuple struct's unnamed).
        fields: Vec<FieldRecord<'a>>,
        /// Its inherent member functions.
        members: Vec<MemberRecord>,
        /// Its type parameters and their variances.
        params: Vec<ParamRecord>,
        variances: Vec<crate::types::variance::Variance>,
        /// Its lifetimes' variances and outlives predicates (version 12).
        regions: nominal::RegionGenerics,
    },
    /// Its type record, its value's little-endian image when its
    /// provider evaluated one, and (version 24, a source core's) its
    /// initializer's body template and its parameters and lifetimes (a
    /// trait's or an impl's constant's are its owner's).
    Const {
        ty: u32,
        value: Option<&'a [u8]>,
        init: bool,
        params: Vec<ParamRecord>,
        regions: nominal::ItemRegions,
        /// An aggregate constant's value as its packed scalar leaves
        /// ([`value`], version 31), which its client's typer reads
        /// (`[0; base::FREE[0] as usize]`).
        leaves: Option<&'a [u8]>,
    },
    /// A declaration outside the transported profile: the missing
    /// capability (its definition kind is its head's, [`OPAQUE_KINDS`]).
    Opaque {
        missing: &'a str,
    },
    /// Its linker symbol, type record, flags (1 mutable, 2 foreign) and,
    /// for an immutable static of a plain type, its value's packed leaves
    /// ([`value`]).
    Static {
        symbol: &'a str,
        ty: u32,
        mutable: bool,
        /// A foreign static its provider publishes (version 30).
        foreign: bool,
        value: Option<&'a [u8]>,
        /// The template of the initializer of one a client's constants may
        /// read whose value is not packed (version 41).
        init: bool,
    },
    /// A source core's private definition: its namespace and definition
    /// kind are its head's ([`HIDDEN_KINDS`]).
    Hidden {},
    /// A tuple or unit struct's value constructor: its struct's ordinal.
    Constructor {
        owner: u32,
    },
    /// A source core's enum (version 11, [`nominal`]): as a struct, with
    /// its variants for its shape and fields and its integer hint.
    Enum {
        derives: u8,
        must_use: MustUse<'a>,
        repr: crate::types::adt::Repr,
        variants: Vec<nominal::VariantRecord<'a>>,
        members: Vec<MemberRecord>,
        params: Vec<ParamRecord>,
        variances: Vec<crate::types::variance::Variance>,
        regions: nominal::RegionGenerics,
    },
    /// An enum's variant (version 11): its enum's ordinal and its index.
    Variant {
        owner: u32,
        index: u32,
    },
    /// A source core's type alias (version 24): its target's type record
    /// over its type parameters and its lifetimes (bound regions `0:i`).
    Alias {
        ty: u32,
        params: Vec<ParamRecord>,
        lifetimes: u32,
    },
    /// A trait's associated type declaration (version 12): its trait's
    /// ordinal, its built-in result bounds
    /// ([`crate::types::adt::Adts::assoc_bits`]) and those its user-trait
    /// bounds' supertraits imply ([`crate::types::adt::Adts::assoc_supers`]),
    /// its user-trait bounds (and their equalities) on its formal
    /// projection, and its outlives bounds over its trait's lifetimes;
    /// a generic associated type's own declaration (version 27; its
    /// contract, version 41).
    AssocType {
        owner: u32,
        bits: u8,
        supers: u8,
        preds: Vec<PredRecord>,
        outlives: Vec<u32>,
        family: Option<nominal::FamilyRecord>,
    },
    /// A source core's trait: its `Self` definition's ordinal, whether
    /// it is an auto and an unsafe trait, its parameters (`Self` first),
    /// supertrait predicates and member functions: each one's ordinal
    /// and [`MEMBER_RECEIVER`] and [`MEMBER_FINAL`] flags. A trait that
    /// is a language item is one by the artifact's roles.
    Trait {
        self_ordinal: u32,
        auto: bool,
        unsafety: bool,
        /// `const trait` (version 13).
        is_const: bool,
        /// `#[rustc_deny_explicit_impl]` (version 16).
        deny_explicit: bool,
        /// Its lifetime count (version 12): its members' signatures bind
        /// them first, as an impl's members bind the impl's.
        lifetimes: u32,
        params: Vec<ParamRecord>,
        supers: Vec<PredRecord>,
        /// Its predicates on other subjects than `Self` (`A: B` of `trait
        /// T<A: B>`, `where Self::Out: B`; version 46).
        wheres: Vec<PredRecord>,
        /// The outlives predicates of its header, `Self`'s bounds too
        /// (version 41: core's `trait Any: 'static`).
        outlives: Vec<(nominal::OutlivesSubject, u32)>,
        members: Vec<(u32, u8)>,
        /// Its associated type declarations (version 12).
        assoc: Vec<u32>,
        /// Its associated constants' declarations (version 24).
        consts: Vec<u32>,
        /// The inherent members of its objects' impls (`impl dyn
        /// Trait`, version 11), as a struct's.
        inherent: Vec<MemberRecord>,
        /// Its dyn compatibility violation: the violating declaration's
        /// `(crate, ordinal)` (a supertrait's may be another crate's,
        /// version 41) and the violation's code, or `None` for a
        /// dyn-compatible trait.
        verdict: Option<((u32, u32), u8)>,
        /// Its `on_unimplemented` attributes (version 41): the internal
        /// form or the stable one, and the text of its options.
        directives: Vec<(bool, String)>,
        /// Its `#[must_use]` contract (version 46).
        must_use: MustUse<'a>,
    },
    /// A source core's trait impl: its application (`Self` first, its
    /// header's lifetimes bound regions `0:i`), whether it is negative,
    /// its lifetime count, its parameters and predicates, and each trait
    /// member's implementation (`u32::MAX` for the default).
    Impl {
        tref: PredRecord,
        negative: bool,
        /// A reservation impl (version 22).
        reserved: bool,
        /// `const impl` (version 13).
        is_const: bool,
        lifetimes: u32,
        params: Vec<ParamRecord>,
        preds: Vec<PredRecord>,
        /// Its header's outlives predicates (version 41).
        outlives: Vec<(nominal::OutlivesSubject, u32)>,
        /// A destructor's `#[may_dangle]` parameters, by their ordinals
        /// in its `Self`'s arguments (version 41).
        blind: Vec<u32>,
        /// Each trait member, by its ordinal in the trait's crate (its
        /// other declarations too), and the impl's or `u32::MAX`.
        members: Vec<(u32, u32)>,
        /// Each associated type's definition (version 12): the trait's
        /// declaration, the impl's definition and its type record; a
        /// generic one's parameters, the impl's first (version 41).
        assoc: Vec<(u32, u32, u32, Vec<ParamRecord>)>,
        /// Each associated constant's definition (version 24): the
        /// trait's declaration and the impl's constant, `u32::MAX` for
        /// the trait's default.
        consts: Vec<(u32, u32)>,
        /// The impl it specializes, its `Self` declaration's reference
        /// (version 15; another crate's, version 41).
        parent: Option<(u32, u32)>,
    },
    /// An inherent impl (version 41): its `Self` type record, its
    /// parameter count, its members' first parameters, and its
    /// predicates, which each use of a member proves too.
    Inherent {
        self_ty: u32,
        count: u32,
        preds: Vec<PredRecord>,
    },
}

/// A trait member that declares a `self` receiver.
pub const MEMBER_RECEIVER: u8 = 1;
/// A `final` trait member, which no impl overrides.
pub const MEMBER_FINAL: u8 = 2;
/// A trait member its objects lack (`where Self: Sized`, version 11).
pub const MEMBER_OPTOUT: u8 = 4;
/// A const trait's member a const context may not call
/// (`#[rustc_non_const_trait_method]`, version 13).
pub const MEMBER_NONCONST: u8 = 8;
/// A trait member with a default body (version 46): a client declares it
/// at its first use.
pub const MEMBER_PROVIDED: u8 = 16;

/// One binding of a published module: a fixed [`BINDING_BYTES`] record
/// of the namespace section, `MODULE:u32 NAME:u32 CRATE:u32 ORDINAL:u32`
/// with the flags in the name word's high bits.
#[derive(Clone, Copy, Debug)]
pub struct Binding {
    /// The module's ordinal, or [`ROOT`].
    pub module: u32,
    /// 0 for the type namespace, 1 for the value namespace.
    pub value_ns: bool,
    /// A source core's private binding (version 18): a client path
    /// reaching it reports a private name.
    pub private: bool,
    /// A trait's public underscore re-export (`pub use m::Tr as _;`,
    /// version 41): it binds no name, but a client's glob of the module
    /// puts the trait in scope.
    pub unnamed: bool,
    /// Its name ([`Artifact::name`]), 0 for an unnamed one.
    pub name: u32,
    /// The target's crate (0 this artifact, `k` its `k`-th dependency)
    /// and ordinal.
    pub krate: u32,
    pub ordinal: u32,
}

pub const BINDING_BYTES: usize = 16;
/// A binding's name word: its value namespace, privacy and unnamed bits.
pub const BINDING_VALUE: u32 = 1 << 31;
pub const BINDING_PRIVATE: u32 = 1 << 30;
pub const BINDING_UNNAMED: u32 = 1 << 29;

/// A source role binding: a diagnostic or language item of the
/// artifact's own declarations. Admission validates them; a client binds
/// them when it types source operations (the stage's runtime half).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct Role {
    /// [`DIAGNOSTIC_ROLE`] or [`LANG_ROLE`].
    pub tag: u8,
    /// The offset of its spelling's string ([`Artifact::role_spelling`]).
    pub spelling: u32,
    pub ordinal: u32,
}

/// An admitted artifact.
pub struct Artifact {
    /// What the crate is compiled for: a macro crate, for its host.
    pub platform: Platform,
    pub name: String,
    pub disambiguator: String,
    /// A source core's profile, or `None` for a library.
    pub source: Option<String>,
    /// A source core's role bindings.
    pub roles: Vec<Role>,
    /// Its stability section, decoded when first asked.
    stability: OnceLock<marks::Stability>,
    /// A source core's primitive inherent members by owner code
    /// (version 16), decoded when first asked.
    primitive_members: OnceLock<Vec<(u32, Vec<MemberRecord>)>>,
    /// A library's inherent members of a dependency's nominal types and
    /// object traits by `(crate, ordinal)` reference (version 41).
    pub extensions: Vec<((u32, u32), Vec<MemberRecord>)>,
    /// The edition its macros' tokens have (version 41).
    pub edition: crate::edition::Edition,
    /// Its exported macros by name, and its modules' macro bindings
    /// (version 17).
    pub macros: Vec<macros::MacroDecl>,
    pub macro_bindings: Vec<macros::MacroBinding>,
    /// Each deprecated published declaration's ordinal and note.
    pub deprecated: Vec<(u32, Option<String>)>,
    /// The requested paths that its sites name (version 19), decoded lazily:
    /// the declarations' and then the bodies'.
    site_files: OnceLock<Vec<Box<str>>>,
    /// The identities of its dependencies, in artifact order.
    pub dep_ids: Vec<Identity>,
    /// The graph crate of each dependency, once linked.
    pub deps: Vec<u32>,
    /// Each section's offset and length ([`section`]).
    sections: [(u32, u32); section::COUNT],
    /// How many declarations it publishes, and how many names.
    decls: u32,
    names: u32,
    /// The provider's closure count (version 26).
    pub closure_count: u32,
    /// Its legacy const functions' positions by ordinal, ascending
    /// (version 30, [`crate::lints::legacy`]), decoded when first asked.
    legacy: OnceLock<marks::Legacy>,
    /// What a link with its object needs (version 41).
    pub link: link::Link,
    /// Whether `link.uses` is an authoritative recorded use set (`true`) or
    /// usage information is unavailable (`false`, version 49).
    pub uses_recorded: bool,
    /// For a linked dylib (`.so`), how each dependency in `dep_ids` was linked
    /// (version 49); `None` for `.rmeta`, `.rlib`, or proc-macro hosts.
    pub dylib_deps: Option<Vec<link::DepLink>>,
    /// The file it was read from, and what that was.
    pub path: PathBuf,
    pub stat: extent::Stat,
    /// Which build of the crate it is (version 41), and which interface it
    /// has (version 51).
    pub build: Build,
    pub interface: Build,
    /// Whether it cannot change under a build: a crate of the toolchain.
    pub fixed: bool,
    /// The rows of its lines that were read.
    read: asked::Read,
    /// The file's bytes: all of them, or those before the templates
    /// when `file` holds the rest.
    bytes: Box<[u8]>,
    /// The artifact's file, when its templates are read from it by
    /// position ([`Artifact::open`]), and where the artifact starts in it.
    file: Option<(std::fs::File, u64)>,
}

/// Which build of a crate an artifact is: a hash of all it states after
/// itself (version 41). A library's archive has that of its metadata.
pub type Build = u128;

/// A crate's identity and interface, a hash like [`Build`] of what a client
/// reads of it (version 51): all but the tables it asks by key ([`asked`]). A
/// client records the interfaces it was compiled against, so a crate that has
/// another since is not taken for the same.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Identity {
    pub name: String,
    pub disambiguator: String,
    pub interface: Build,
}

/// Lightweight metadata probe of an artifact file on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Probe {
    pub identity: Identity,
    pub build: Build,
    pub container: extent::Container,
    pub hosts_macros: bool,
    /// For a linked dylib, each dependency's identity and recorded link format.
    pub dylib_deps: Option<Vec<(Identity, link::DepLink)>>,
}

/// An artifact's identity, source profile, section directory and the
/// offset its last section ends at.
struct Preamble {
    platform: Platform,
    name: String,
    disambiguator: String,
    source: Option<String>,
    build: Build,
    interface: Build,
    sections: [(u32, u32); section::COUNT],
    end: u64,
}

impl Preamble {
    fn identity(self) -> Identity {
        Identity {
            name: self.name,
            disambiguator: self.disambiguator,
            interface: self.interface,
        }
    }
}

impl Artifact {
    /// Whether the artifact is a source core's, whose language items
    /// stand for the library's. A bootstrap-profile library's carries a
    /// source descriptor for its templates alone.
    pub fn is_source_core(&self) -> bool {
        (self.source.as_deref()).is_some_and(|profile| {
            profile != crate::metadata::profiles::BOOTSTRAP_PROFILE
                && profile != crate::metadata::profiles::ROW_ZERO_PROFILE
                && profile != LIBRARY_PROFILE
                && profile != host::PROFILE
        })
    }

    /// Whether the artifact is a procedural-macro crate's ([`host`]).
    pub fn hosts_macros(&self) -> bool {
        self.source.as_deref() == Some(host::PROFILE)
    }

    /// Whether the artifact is a provider's ([`is_providing`]): its unit defines its concrete functions for its clients and
    /// shares its type identities with them.
    pub fn provides(&self) -> bool {
        self.source.as_deref().is_some_and(is_providing)
    }

    /// Admits the artifact at `path`, a file of its own or a library
    /// archive's member. The bytes before the templates are read at
    /// once; a template is read when an instance asks for it
    /// ([`Artifact::template`]): most of a source core's file is
    /// templates its client never instantiates.
    pub fn open(path: &Path) -> Result<Artifact, String> {
        let reads = Extent::open(path)?;
        // The preamble and directory first: they say where the
        // templates start.
        let first = reads.first()?;
        let eager = match Artifact::preamble(&first) {
            Ok(p) if p.sections[section::LATE[0]].0 as usize >= first.len() => {
                u64::from(p.sections[section::LATE[0]].0).min(reads.len)
            }
            _ => reads.len,
        };
        // Fresh pages are zero already; growing `first` would clear them.
        let mut bytes = vec![0; eager as usize];
        let (start, rest) = bytes.split_at_mut(first.len());
        start.copy_from_slice(&first);
        reads.read(rest, first.len() as u64)?;
        let stat = reads.stat;
        let file = (eager < reads.len).then_some((reads.file, reads.base));
        let admitted = Artifact::admit_from(bytes, file, reads.len);
        let mut artifact = admitted.map_err(|Malformed(m)| m.to_owned())?;
        artifact.path = path.to_owned();
        artifact.stat = stat;
        Ok(artifact)
    }

    /// The identity of the artifact at `path`, without admitting it, if a
    /// crate for `platform` can use it.
    pub fn identify(path: &Path, platform: Platform) -> Result<Identity, String> {
        let bytes = Extent::open(path)?.first()?;
        let p = Artifact::preamble(&bytes).map_err(|Malformed(m)| m.to_owned())?;
        usable((&p.name, p.platform, p.source.as_deref()), platform)?;
        Ok(p.identity())
    }

    /// Its identity and build.
    pub fn stamp(path: &Path) -> Result<(Identity, Build), String> {
        let bytes = Extent::open(path)?.first()?;
        let p = Artifact::preamble(&bytes).map_err(|Malformed(m)| m.to_owned())?;
        let build = p.build;
        Ok((p.identity(), build))
    }

    /// A reader of the sections of the artifact at `path`.
    fn sections_of(path: &Path) -> Result<impl Fn(usize) -> Result<Vec<u8>, String>, String> {
        let extent = Extent::open(path)?;
        let p = Artifact::preamble(&extent.first()?).map_err(|Malformed(m)| m.to_owned())?;
        Ok(move |s: usize| {
            let (at, len) = p.sections[s];
            let mut bytes = vec![0; len as usize];
            extent.read(&mut bytes, u64::from(at)).map(|()| bytes)
        })
    }

    /// The name of declaration `ordinal` of the artifact at `path`, for a
    /// report.
    pub fn name_in(path: &Path, ordinal: u32) -> Option<String> {
        let read = Artifact::sections_of(path).ok()?;
        let (heads, names) = (read(section::HEADS).ok()?, read(section::NAMES).ok()?);
        let head = heads.as_chunks::<HEAD_BYTES>().0.get(ordinal as usize)?;
        let table = 4 + 4 * word(head, 4)? as usize;
        let (start, end) = (word(&names, table)?, word(&names, table + 4)?);
        let text = names.get(8 + 4 * word(&names, 0)? as usize..)?;
        let name = text.get(start as usize..end as usize)?;
        Some(String::from_utf8_lossy(name).into_owned())
    }

    /// The tables of the artifact at `path` that are asked by key.
    pub fn tables(path: &Path) -> Result<asked::Tables, String> {
        let read = Artifact::sections_of(path)?;
        Ok(asked::Tables {
            instances: read(section::INSTANCES)?,
            lines: read(section::LINES)?,
            bodies: read(section::BODIES)?,
            hashes: read(section::HASHES)?,
        })
    }

    /// Probes the artifact at `path` for its identity, container format and
    /// (when it is a linked dylib) its recorded dependency link formats.
    pub fn probe(path: &Path) -> Result<Probe, String> {
        let extent = Extent::open(path)?;
        let bytes = extent.first()?;
        let p = Artifact::preamble(&bytes).map_err(|Malformed(m)| m.to_owned())?;
        let hosts_macros = p.source.as_deref() == Some(host::PROFILE);
        let dylib_deps = if extent.container == extent::Container::Object && !hosts_macros {
            let read_sec = |s: usize| -> Result<Vec<u8>, String> {
                let (at, len) = p.sections[s];
                let mut buf = vec![0u8; len as usize];
                extent.read(&mut buf, u64::from(at))?;
                Ok(buf)
            };
            let deps_buf = read_sec(section::DEPS)?;
            let dep_ids = read_dep_ids(&mut Reader::new(&deps_buf, 0), &p.name, &p.disambiguator)
                .map_err(|Malformed(m)| m.to_owned())?;
            let formats_buf = read_sec(section::DYLIB_DEPS)?;
            let formats = link::read_dylib_deps(&mut Reader::new(&formats_buf, 0), dep_ids.len())
                .map_err(|Malformed(m)| m.to_owned())?;
            formats.map(|fs| dep_ids.into_iter().zip(fs).collect())
        } else {
            None
        };
        Ok(Probe {
            build: p.build,
            identity: p.identity(),
            container: extent.container,
            hosts_macros,
            dylib_deps,
        })
    }

    /// The graph indices of dependencies linked whenever this artifact is
    /// linked: none for a procedural-macro host, all `deps` when usage
    /// information was not recorded (`!self.uses_recorded`), and otherwise the
    /// dependencies named in `self.link.uses` (empty means none used).
    pub fn linked_deps(&self) -> impl Iterator<Item = u32> + '_ {
        let all = if self.hosts_macros() || self.uses_recorded {
            &[][..]
        } else {
            &self.deps[..]
        };
        let recorded = if self.hosts_macros() || !self.uses_recorded {
            &[][..]
        } else {
            &self.link.uses[..]
        };
        all.iter().copied().chain(
            recorded
                .iter()
                .filter_map(|&at| self.deps.get(at as usize).copied()),
        )
    }

    pub fn identity(&self) -> Identity {
        Identity {
            name: self.name.clone(),
            disambiguator: self.disambiguator.clone(),
            interface: self.interface,
        }
    }

    /// Whether the artifact is the crate `id` names, whichever its interface.
    pub fn is(&self, id: &Identity) -> bool {
        self.name == id.name && self.disambiguator == id.disambiguator
    }

    /// The preamble of an artifact's first bytes: its identity, source
    /// profile and section directory.
    fn preamble(bytes: &[u8]) -> WResult<Preamble> {
        let mut r = Reader::new(bytes, 0);
        if r.take(8)? != MAGIC {
            return Err(Malformed("metadata magic or schema mismatch"));
        }
        let code = r.u32()?;
        let platform = Platform::ALL.into_iter().find(|p| p.code() == code);
        let platform = platform.ok_or(Malformed("metadata target mismatch"))?;
        if r.u8()? != ABI {
            return Err(Malformed(
                "compiled for another version of the Rust ABI; build it again",
            ));
        }
        // The version word is a source provider's row version, else the
        // ordinary profile's base word (the reference's messages).
        let version = r.u16()?;
        let (name, disambiguator) = identity(&mut r)?;
        if version != VERSION && version != GENERATED_ROW {
            return Err(Malformed(match r.u8()? {
                1 => UNSUPPORTED_ROW,
                _ => "invalid metadata base profile",
            }));
        }
        let source = match r.u8()? {
            0 => None,
            1 => Some(r.str()?.to_owned()),
            _ => return Err(Malformed("invalid metadata source descriptor")),
        };
        if version != schema_word(source.as_deref()) {
            return Err(Malformed(UNSUPPORTED_ROW));
        }
        let build = read_build(&mut r)?;
        let interface = read_build(&mut r)?;
        // The directory: the sections follow it, contiguous and in
        // their file order ([`section::physical`]), to the artifact's
        // end.
        let mut sections = [(0u32, 0u32); section::COUNT];
        for s in &mut sections {
            *s = (r.u32()?, r.u32()?);
        }
        let mut at = r.pos() as u64;
        for s in section::physical() {
            let (offset, len) = sections[s];
            if u64::from(offset) != at {
                return Err(Malformed("invalid metadata section directory"));
            }
            at += u64::from(len);
        }
        Ok(Preamble {
            platform,
            name,
            disambiguator,
            source,
            build,
            interface,
            sections,
            end: at,
        })
    }

    /// Admits an artifact of `len` bytes: the header, identity and every
    /// table's framing. `bytes` is all of it, or with `file` what
    /// precedes its templates.
    fn admit_from(
        bytes: Vec<u8>,
        file: Option<(std::fs::File, u64)>,
        len: u64,
    ) -> WResult<Artifact> {
        let Preamble {
            platform,
            name,
            disambiguator,
            source,
            build,
            interface,
            sections,
            end,
        } = Artifact::preamble(&bytes)?;
        if end > len {
            return Err(wire::TRUNCATED);
        }
        if end < len {
            return Err(Malformed("trailing metadata bytes"));
        }
        let held = match file {
            Some(_) => u64::from(sections[section::LATE[0]].0),
            None => len,
        };
        if bytes.len() as u64 != held {
            return Err(wire::TRUNCATED);
        }
        let part = |s: usize| {
            let (at, len) = sections[s];
            Reader::new(&bytes[..(at + len) as usize], at as usize)
        };
        let mut r = part(section::DEPS);
        let dep_ids = read_dep_ids(&mut r, &name, &disambiguator)?;
        if !r.is_done() {
            return Err(Malformed("invalid metadata section"));
        }
        // The fixed tables hold whole records; a record is read, and
        // checked, when a phase asks for it.
        let whole = |s: usize, width: u32| sections[s].1.is_multiple_of(width);
        let names = part(section::NAMES).u32()?;
        let names_ok = (u64::from(names) + 2) * 4 <= u64::from(sections[section::NAMES].1);
        if !whole(section::HEADS, HEAD_BYTES as u32)
            || !whole(section::TYPE_INDEX, 4)
            || !whole(section::BODY_TYPE_INDEX, 4)
            || !whole(section::BODIES, bodies::ROW as u32)
            || !whole(section::HASHES, 8)
            || !whole(section::NAMESPACE, BINDING_BYTES as u32)
            || !whole(section::TRAIT_MEMBERS, 8)
            || !whole(section::IMPLS_BY_TRAIT, index::IMPL_BYTES as u32)
            || !whole(section::IMPLS_BY_HEAD, index::IMPL_BYTES as u32)
            || !whole(section::MEMBER_OWNERS, index::OWNER_BYTES as u32)
            || !whole(section::HELD_SYMBOLS, 4)
            || !names_ok
        {
            return Err(Malformed("invalid metadata section"));
        }
        let mut artifact = Artifact {
            platform,
            name,
            disambiguator,
            source,
            roles: Vec::new(),
            stability: OnceLock::new(),
            primitive_members: OnceLock::new(),
            extensions: Vec::new(),
            edition: Default::default(),
            macros: Vec::new(),
            macro_bindings: Vec::new(),
            deprecated: Vec::new(),
            site_files: OnceLock::new(),
            dep_ids,
            deps: Vec::new(),
            sections,
            decls: sections[section::HEADS].1 / HEAD_BYTES as u32,
            names,
            closure_count: word(part(section::CLOSURES).rest(), 0).unwrap_or(0),
            legacy: OnceLock::new(),
            link: link::Link::default(),
            uses_recorded: true,
            dylib_deps: None,
            path: PathBuf::new(),
            stat: Default::default(),
            build,
            interface,
            fixed: false,
            read: asked::Read::default(),
            bytes: Box::default(),
            file,
        };
        let done = |r: &Reader<'_>| match r.is_done() {
            true => Ok(()),
            false => Err(Malformed("invalid metadata section")),
        };
        let mut r = part(section::ROLES);
        artifact.roles = read_roles(&mut r, &artifact)?;
        done(&r)?;
        let mut r = part(section::LINK);
        (artifact.link, artifact.uses_recorded) = link::Link::read_section(&mut r)?;
        done(&r)?;
        let mut r = part(section::DYLIB_DEPS);
        artifact.dylib_deps = link::read_dylib_deps(&mut r, artifact.dep_ids.len())?;
        done(&r)?;
        artifact.bytes = bytes.into_boxed_slice();
        let mut r = artifact.section_reader(section::EXTENSIONS);
        let n = r.count(12)?;
        let mut extensions: Vec<((u32, u32), Vec<MemberRecord>)> = Vec::new();
        for _ in 0..n {
            let owner = (r.u32()?, r.u32()?);
            let members = nominal::read_members(&mut r)?;
            if !(1..=artifact.dep_ids.len()).contains(&(owner.0 as usize))
                || extensions.last().is_some_and(|e| e.0 >= owner)
            {
                return Err(Malformed("invalid metadata inherent member"));
            }
            artifact.check_members(&members)?;
            extensions.push((owner, members));
        }
        done(&r)?;
        artifact.extensions = extensions;
        let is_module = |o: u32| {
            artifact
                .head_at(o)
                .is_some_and(|h| h.kind == DeclKind::Module)
        };
        let mut r = artifact.section_reader(section::MACROS);
        let (edition, macros, macro_bindings, deprecated) = macros::read(
            &mut r,
            &is_module,
            (artifact.decls as usize, artifact.dep_ids.len()),
        )?;
        done(&r)?;
        artifact.edition = edition;
        artifact.macros = macros;
        artifact.macro_bindings = macro_bindings;
        artifact.deprecated = deprecated;
        Ok(artifact)
    }

    /// Checks every record that admission leaves to the client's use.
    fn verify(&self) -> WResult<()> {
        self.decode_stability()?;
        self.decode_site_files()?;
        self.decode_primitive_members()?;
        self.decode_legacy()?;
        self.check_tables()?;
        self.check_heads()?;
        self.check_indexes()?;
        self.check_instances()?;
        self.check_bodies()
    }

    fn section_reader(&self, s: usize) -> Reader<'_> {
        let (at, len) = self.sections[s];
        Reader::new(&self.bytes[..(at + len) as usize], at as usize)
    }

    /// Section `s` as `read` decodes it, kept in `slot` from its first use.
    fn decoded<'a, T>(
        &'a self,
        slot: &'a OnceLock<T>,
        s: usize,
        read: impl FnOnce(&mut Reader<'_>) -> WResult<T>,
    ) -> WResult<&'a T> {
        if let Some(value) = slot.get() {
            return Ok(value);
        }
        let mut r = self.section_reader(s);
        let value = read(&mut r)?;
        match r.is_done() {
            true => Ok(slot.get_or_init(|| value)),
            false => Err(Malformed("invalid metadata section")),
        }
    }

    fn decode_stability(&self) -> WResult<&marks::Stability> {
        self.decoded(&self.stability, section::STABILITY, |r| {
            marks::Stability::read(r, self.decls)
        })
    }

    fn decode_site_files(&self) -> WResult<&Vec<Box<str>>> {
        self.decoded(&self.site_files, section::FILES, |r| {
            let n = r.count(4)?;
            let mut files = r.list(n, |r| r.str().map(Box::from))?;
            let mut r = self.section_reader(section::BODY_FILES);
            while !r.is_done() {
                files.push(r.str()?.into());
            }
            Ok(files)
        })
    }

    fn decode_primitive_members(&self) -> WResult<&Vec<(u32, Vec<MemberRecord>)>> {
        self.decoded(&self.primitive_members, section::PRIMITIVES, |r| {
            let n = r.count(8)?;
            let mut owners: Vec<(u32, Vec<MemberRecord>)> = Vec::with_capacity(n as usize);
            for _ in 0..n {
                let code = r.u32()?;
                let members = nominal::read_members(r)?;
                if code >= 64 || owners.last().is_some_and(|p| p.0 >= code) {
                    return Err(Malformed("invalid metadata inherent member"));
                }
                self.check_members(&members)?;
                owners.push((code, members));
            }
            Ok(owners)
        })
    }

    fn decode_legacy(&self) -> WResult<&marks::Legacy> {
        self.decoded(&self.legacy, section::LEGACY, |r| {
            marks::Legacy::read(r, self)
        })
    }

    pub fn stability(&self) -> &marks::Stability {
        self.decode_stability()
            .unwrap_or_else(|error| refuse(error))
    }

    /// How many of its files are the declarations'.
    fn declared_files(&self) -> u32 {
        word(self.section(section::FILES), 0).unwrap_or(0)
    }

    pub fn site_files(&self) -> &[Box<str>] {
        self.decode_site_files()
            .unwrap_or_else(|error| refuse(error))
    }

    pub fn primitive_members(&self) -> &[(u32, Vec<MemberRecord>)] {
        (self.decode_primitive_members()).unwrap_or_else(|error| refuse(error))
    }

    pub fn legacy(&self) -> &marks::Legacy {
        self.decode_legacy().unwrap_or_else(|error| refuse(error))
    }

    /// Whether the legacy section has a record, without decoding it.
    pub fn has_legacy(&self) -> bool {
        self.sections[section::LEGACY].1 > 8
    }

    /// Checks the tables a client reads without decoding a payload: the
    /// self-check ([`verifies`]). Each name is a string, each type record
    /// names earlier ones, each head's parent is an earlier module and
    /// its payload starts in the payloads, each binding names a published
    /// module and a declaration of its graph.
    fn check_tables(&self) -> WResult<()> {
        for id in 0..self.names {
            self.name_at(id)?;
        }
        let ndeps = self.dep_ids.len() as u32;
        for index in 0..self.type_count() {
            check_type(&self.type_record(index)?, index, ndeps)?;
        }
        let payloads = self.sections[section::PAYLOADS].1;
        for (ordinal, head) in self.heads().enumerate() {
            // A parent module precedes its declarations.
            let parent_ok = head.parent == ROOT
                || ((head.parent as usize) < ordinal
                    && self.head(head.parent).kind == DeclKind::Module);
            if !parent_ok {
                return Err(Malformed("invalid declaration parent"));
            }
            if head.payload > payloads || head.name >= self.names {
                return Err(TRUNCATED_PAYLOAD);
            }
            let kinds = match head.kind {
                DeclKind::Opaque => OPAQUE_KINDS.len(),
                DeclKind::Hidden => HIDDEN_KINDS.len(),
                DeclKind::Function => 1 << 8,
                DeclKind::Const => usize::from(HEAD_INLINE_CONST) + 1,
                _ => 1,
            };
            if usize::from(head.sub) >= kinds {
                return Err(Malformed("invalid hidden declaration kind"));
            }
        }
        for b in self.bindings() {
            let module_ok = b.module == ROOT
                || (self.head_at(b.module)).is_some_and(|h| h.kind == DeclKind::Module);
            if !module_ok {
                return Err(Malformed("invalid published module"));
            }
            let local_ok = b.ordinal == ROOT || b.ordinal < self.decls;
            let primitive = b.krate == PRIMITIVE;
            let bad = b.name >= self.names && !b.unnamed
                || b.unnamed && (b.name != 0 || b.value_ns || b.private || primitive)
                || b.private && self.source.is_none()
                || primitive
                    && (b.value_ns || b.ordinal as usize >= crate::names::PRIMITIVES.len())
                || !primitive
                    && (b.krate > ndeps
                        || (b.krate == 0 && !local_ok)
                        || (b.value_ns && b.ordinal == ROOT));
            if bad {
                return Err(Malformed("invalid metadata binding"));
            }
        }
        Ok(())
    }

    /// How many declarations the artifact publishes.
    pub fn decl_count(&self) -> u32 {
        self.decls
    }

    /// Section `s`'s bytes.
    #[inline]
    fn section(&self, s: usize) -> &[u8] {
        let (at, len) = self.sections[s];
        &self.bytes[at as usize..(at + len) as usize]
    }

    /// Raw bytes of the fixed-width `HEADS` table.
    #[inline]
    pub fn heads_bytes(&self) -> &[u8] {
        self.section(section::HEADS)
    }

    /// Declaration `ordinal`'s head, if the artifact has that many.
    pub fn head_at(&self, ordinal: u32) -> Option<Head> {
        let at = ordinal as usize * HEAD_BYTES;
        let b = self.section(section::HEADS).get(at..at + HEAD_BYTES)?;
        let kind = match DeclKind::of(b[0]) {
            Ok(kind) => kind,
            Err(error) => refuse(error),
        };
        let word = |at: usize| u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
        Some(Head {
            kind,
            sub: b[1],
            flags: b[2],
            value_ns: b[2] & HEAD_VALUE != 0,
            name: word(4),
            parent: word(8),
            payload: word(12),
            link: word(16),
        })
    }

    /// The head of declaration `ordinal`, if that is published.
    fn published(&self, ordinal: u32) -> Option<Head> {
        self.head_at(ordinal)
            .filter(|head| head.payload != UNPUBLISHED)
    }

    /// Declaration `ordinal`'s head; a record naming a declaration the
    /// artifact lacks stops the client.
    pub fn head(&self, ordinal: u32) -> Head {
        match self.head_at(ordinal) {
            Some(head) => head,
            None => refuse(Malformed("invalid metadata declaration")),
        }
    }

    /// The heads, in ordinal order.
    #[inline]
    pub fn heads(&self) -> impl Iterator<Item = Head> + '_ {
        (self
            .section(section::HEADS)
            .as_chunks::<HEAD_BYTES>()
            .0
            .iter())
        .map(|b| {
            let kind = match DeclKind::of(b[0]) {
                Ok(kind) => kind,
                Err(error) => refuse(error),
            };
            let word = |at: usize| u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
            Head {
                kind,
                sub: b[1],
                flags: b[2],
                value_ns: b[2] & HEAD_VALUE != 0,
                name: word(4),
                parent: word(8),
                payload: word(12),
                link: word(16),
            }
        })
    }

    #[inline]
    pub fn binding_count(&self) -> usize {
        self.section(section::NAMESPACE).len() / BINDING_BYTES
    }

    #[inline]
    pub fn trait_member_count(&self) -> usize {
        self.section(section::TRAIT_MEMBERS).len() / 8
    }

    /// How many names it has, and the bytes of their text at most.
    pub fn name_sizes(&self) -> (usize, usize) {
        (self.names as usize, self.section(section::NAMES).len())
    }

    /// The namespace's bindings, each module's together.
    #[inline]
    pub fn bindings(&self) -> impl Iterator<Item = Binding> + '_ {
        (self
            .section(section::NAMESPACE)
            .as_chunks::<BINDING_BYTES>()
            .0
            .iter())
        .map(|b| {
            let word = |at: usize| u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
            let name = word(4);
            Binding {
                module: word(0),
                value_ns: name & BINDING_VALUE != 0,
                private: name & BINDING_PRIVATE != 0,
                unnamed: name & BINDING_UNNAMED != 0,
                name: name & !(BINDING_VALUE | BINDING_PRIVATE | BINDING_UNNAMED),
                krate: word(8),
                ordinal: word(12),
            }
        })
    }

    /// Each trait's functions and constants, in trait and member order: the
    /// trait's and the member's ordinals.
    #[inline]
    pub fn trait_members(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        (self
            .section(section::TRAIT_MEMBERS)
            .as_chunks::<8>()
            .0
            .iter())
        .map(|b| {
            (
                u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                u32::from_le_bytes([b[4], b[5], b[6], b[7]]),
            )
        })
    }

    /// Checks each head's payload record: the self-check ([`verifies`]).
    /// A client otherwise trusts what its provider proved and decodes a
    /// payload when it names the declaration ([`Artifact::decl`]).
    fn check_heads(&self) -> WResult<()> {
        let ntypes = self.type_count();
        for (ordinal, head) in self.heads().enumerate() {
            let ty_ok = |t: u32| if t < ntypes { Ok(()) } else { Err(BAD_TYPE) };
            let own = (ordinal as u32, 0);
            match self.decode(&head)? {
                Decl::Module | Decl::Foreign => {}
                Decl::Function {
                    sig,
                    body,
                    params,
                    preds,
                    regions,
                    results,
                    ..
                } => {
                    ty_ok(sig)?;
                    self.check_results(ordinal as u32, &results)?;
                    self.check_outlives(regions.early.len() as u32, &regions.outlives)?;
                    if params.iter().any(|p| {
                        self.head_at(p.ordinal)
                            .is_none_or(|h| h.kind != DeclKind::Hidden)
                    }) {
                        return Err(Malformed("invalid metadata type parameter"));
                    }
                    preds
                        .iter()
                        .try_for_each(|p| p.targs.iter().try_for_each(|&t| ty_ok(t)))?;
                    if !matches!(self.type_record(sig), Ok(TypeRecord::Function { .. })) {
                        return Err(BAD_TYPE);
                    }
                    if let BodyRef::Template = body
                        && (self.source.is_none() || !self.has_body(own))
                    {
                        return Err(Malformed("invalid metadata body template"));
                    }
                }
                Decl::Struct {
                    fields,
                    members,
                    params,
                    regions,
                    ..
                } => {
                    fields.iter().try_for_each(|f| ty_ok(f.ty))?;
                    self.check_outlives(regions.variances.len() as u32, &regions.outlives)?;
                    (regions.preds.iter().flat_map(|p| p.targs.iter()))
                        .try_for_each(|&t| ty_ok(t))?;
                    let hidden =
                        |o: u32| self.head_at(o).is_some_and(|h| h.kind == DeclKind::Hidden);
                    if !params.iter().all(|p| hidden(p.ordinal)) {
                        return Err(Malformed("invalid metadata type parameter"));
                    }
                    self.check_members(&members)?;
                }
                // An enum's variants and members (version 11).
                Decl::Enum {
                    variants,
                    members,
                    params,
                    regions,
                    ..
                } => {
                    self.check_outlives(regions.variances.len() as u32, &regions.outlives)?;
                    (regions.preds.iter().flat_map(|p| p.targs.iter()))
                        .try_for_each(|&t| ty_ok(t))?;
                    let hidden =
                        |o: u32| self.head_at(o).is_some_and(|h| h.kind == DeclKind::Hidden);
                    if !params.iter().all(|p| hidden(p.ordinal)) {
                        return Err(Malformed("invalid metadata type parameter"));
                    }
                    self.check_members(&members)?;
                    self.check_enum(ordinal as u32, &variants)?;
                }
                Decl::Variant { owner, index } => {
                    self.check_variant(ordinal as u32, owner, index)?
                }
                // Its trait is an earlier trait head.
                Decl::AssocType {
                    owner,
                    preds,
                    family,
                    ..
                } => {
                    if let Some(f) = family {
                        self.check_outlives(1 << 16, &f.outlives)?;
                        (f.preds.iter())
                            .try_for_each(|p| p.targs.iter().try_for_each(|&t| ty_ok(t)))?;
                    }
                    if owner as usize >= ordinal || self.head(owner).kind != DeclKind::Trait {
                        return Err(Malformed("invalid metadata associated type"));
                    }
                    preds
                        .iter()
                        .try_for_each(|p| p.targs.iter().try_for_each(|&t| ty_ok(t)))?;
                }
                Decl::Const {
                    ty,
                    value,
                    init,
                    params,
                    regions,
                    ..
                } => {
                    ty_ok(ty)?;
                    self.check_outlives(regions.early.len() as u32, &regions.outlives)?;
                    if !params.iter().all(|p| {
                        self.head_at(p.ordinal)
                            .is_some_and(|h| h.kind == DeclKind::Hidden)
                    }) {
                        return Err(Malformed("invalid metadata type parameter"));
                    }
                    // A value or an initializer template (version 24), the
                    // latter a source core's.
                    // A source core's trait constant may be its declaration
                    // alone.
                    let template_ok = !init || self.source.is_some() && self.has_body(own);
                    if value.is_none() && !init && self.source.is_none() || !template_ok {
                        return Err(Malformed("invalid metadata constant"));
                    }
                }
                Decl::Static { ty, init, .. } => {
                    ty_ok(ty)?;
                    if init && (self.source.is_none() || !self.has_body(own)) {
                        return Err(Malformed("invalid metadata static"));
                    }
                }
                Decl::Alias { ty, params, .. } => {
                    ty_ok(ty)?;
                    if !params.iter().all(|p| {
                        self.head_at(p.ordinal)
                            .is_some_and(|h| h.kind == DeclKind::Hidden)
                    }) {
                        return Err(Malformed("invalid metadata type parameter"));
                    }
                }
                // A trait's and an impl's parameters are hidden heads,
                // their members functions.
                Decl::Trait {
                    self_ordinal,
                    params,
                    supers,
                    wheres,
                    outlives,
                    lifetimes,
                    members,
                    assoc,
                    consts,
                    inherent,
                    verdict,
                    ..
                } => {
                    let hidden =
                        |o: u32| self.head_at(o).is_some_and(|h| h.kind == DeclKind::Hidden);
                    // Its constants are constant or opaque heads (version 24).
                    let constant = |o: &u32| {
                        self.head_at(*o)
                            .is_some_and(|h| matches!(h.kind, DeclKind::Const | DeclKind::Opaque))
                    };
                    if !consts.iter().all(constant) {
                        return Err(Malformed("invalid metadata trait"));
                    }
                    self.check_outlives(lifetimes, &outlives)?;
                    let named = |&o: &u32| matches!(self.head_at(o).map(|h| self.decode(&h)), Some(Ok(Decl::AssocType { owner, .. })) if owner as usize == ordinal);
                    if !assoc.iter().all(named) {
                        return Err(Malformed("invalid metadata trait"));
                    }
                    let function = |o: u32| {
                        self.head_at(o).is_some_and(|h| {
                            matches!(
                                h.kind,
                                DeclKind::Function | DeclKind::Hidden | DeclKind::Opaque
                            )
                        })
                    };
                    let verdict_ok = verdict.is_none_or(|((krate, o), code)| {
                        (krate != 0 || o < self.decl_count())
                            && usize::from(code) < crate::types::object::VERDICTS
                    });
                    if !hidden(self_ordinal)
                        || !params.iter().all(|p| hidden(p.ordinal))
                        || !members
                            .iter()
                            .all(|&(m, flags)| function(m) && flags < 2 * MEMBER_PROVIDED)
                        || !verdict_ok
                    {
                        return Err(Malformed("invalid metadata trait"));
                    }
                    supers
                        .iter()
                        .chain(&wheres)
                        .try_for_each(|p| p.targs.iter().try_for_each(|&t| ty_ok(t)))?;
                    self.check_members(&inherent)?;
                }
                Decl::Impl {
                    tref,
                    params,
                    preds,
                    outlives,
                    lifetimes,
                    members,
                    assoc,
                    consts,
                    parent,
                    ..
                } => {
                    let declared = |o: u32| {
                        matches!(self.head_at(o).map(|h| h.kind), Some(DeclKind::AssocType))
                    };
                    let constant = |o: u32| {
                        self.head_at(o).is_some_and(|h| {
                            matches!(
                                h.kind,
                                DeclKind::Const | DeclKind::Opaque | DeclKind::Hidden
                            )
                        })
                    };
                    self.check_outlives(lifetimes, &outlives)?;
                    // Its trait's declarations are checked with the
                    // graph when the trait is another crate's.
                    let foreign = tref.krate != 0;
                    if !consts.iter().all(|&(d, own)| {
                        (foreign || constant(d)) && (own == u32::MAX || constant(own))
                    }) {
                        return Err(Malformed("invalid metadata impl"));
                    }
                    if !assoc.iter().all(|&(d, own, t, _)| {
                        (foreign || declared(d)) && own < self.decl_count() && t < self.type_count()
                    }) {
                        return Err(Malformed("invalid metadata impl"));
                    }
                    // Its parent is another impl.
                    if let Some((0, parent)) = parent
                        && !matches!(self.head_at(parent).map(|h| h.kind), Some(DeclKind::Impl))
                    {
                        return Err(Malformed("invalid metadata impl"));
                    }
                    let hidden =
                        |o: u32| self.head_at(o).is_some_and(|h| h.kind == DeclKind::Hidden);
                    let member = |o: u32| {
                        o == u32::MAX
                            || self.head_at(o).is_some_and(|h| {
                                matches!(
                                    h.kind,
                                    DeclKind::Function | DeclKind::Hidden | DeclKind::Opaque
                                )
                            })
                    };
                    if tref.targs.is_empty()
                        || !params.iter().all(|p| hidden(p.ordinal))
                        || !members
                            .iter()
                            .all(|&(t, m)| (foreign || member(t)) && member(m))
                    {
                        return Err(Malformed("invalid metadata impl"));
                    }
                    tref.targs
                        .iter()
                        .chain(preds.iter().flat_map(|p| p.targs.iter()))
                        .try_for_each(|&t| ty_ok(t))?;
                }
                Decl::Opaque { .. } | Decl::Hidden { .. } => {}
                Decl::Inherent { self_ty, preds, .. } => {
                    ty_ok(self_ty)?;
                    (preds.iter().flat_map(|p| p.targs.iter())).try_for_each(|&t| ty_ok(t))?;
                }
                // A constructor's struct has its shape.
                Decl::Constructor { owner } => {
                    let shaped = |h: &Head| h.kind == DeclKind::Struct;
                    let ok = self
                        .head_at(owner)
                        .filter(|h| shaped(h))
                        .map(|h| self.decode(&h));
                    if !matches!(
                        ok,
                        Some(Ok(Decl::Struct {
                            shape: crate::syntax::Shape::Tuple | crate::syntax::Shape::Unit,
                            ..
                        }))
                    ) {
                        return Err(Malformed("invalid metadata constructor"));
                    }
                }
            }
        }
        Ok(())
    }

    /// The payload of declaration `ordinal`.
    /// The deprecation in effect of declaration `ordinal` and its note
    /// (version 17).
    pub fn deprecation(&self, ordinal: u32) -> Option<Option<&str>> {
        let at = self
            .deprecated
            .binary_search_by_key(&ordinal, |&(o, _)| o)
            .ok()?;
        Some(self.deprecated[at].1.as_deref())
    }

    pub fn decl(&self, ordinal: u32) -> Decl<'_> {
        // The record is decoded, and its framing checked, when named.
        let head = self.head_at(ordinal);
        match head.map(|head| self.decode(&head)) {
            Some(Ok(decl)) => decl,
            Some(Err(error)) => refuse(error),
            None => refuse(Malformed("invalid metadata declaration")),
        }
    }

    /// The linker symbol's bytes of a function or static declaration,
    /// which both payloads start with, read without decoding the rest
    /// (a client reserves its graph's exact `rg.` names).
    pub fn symbol(&self, head: &Head) -> Option<&[u8]> {
        if !matches!(head.kind, DeclKind::Function | DeclKind::Static) {
            return None;
        }
        Reader::new(self.section(section::PAYLOADS), head.payload as usize)
            .bytes()
            .ok()
    }

    /// Function `ordinal`'s body and whether it is a `const fn`, read
    /// without its signature.
    pub fn function_body(&self, ordinal: u32) -> Option<(BodyRef<'_>, bool)> {
        let head = self.head_at(ordinal)?;
        if head.kind != DeclKind::Function {
            return None;
        }
        let mut r = Reader::new(self.section(section::PAYLOADS), head.payload as usize);
        match read_front(&mut r) {
            Ok(front) => Some((front.body, front.is_const())),
            Err(error) => refuse(error),
        }
    }

    fn decode(&self, head: &Head) -> WResult<Decl<'_>> {
        let mut r = Reader::new(self.section(section::PAYLOADS), head.payload as usize);
        Ok(match head.kind {
            DeclKind::Module => Decl::Module,
            DeclKind::Foreign => Decl::Foreign,
            DeclKind::Function => {
                let Front {
                    symbol,
                    sig,
                    mode,
                    tracked,
                    site,
                    features,
                    opaque,
                    must_use,
                    body,
                } = read_front(&mut r)?;
                let params = read_params(&mut r)?;
                let (intrinsic, fallback_intrinsic) = match r.u8()? {
                    0 => (false, false),
                    1 => (true, false),
                    2 => (false, true),
                    _ => return Err(Malformed("invalid metadata flag")),
                };
                let preds = read_preds(&mut r)?;
                let regions = nominal::read_item_regions(&mut r)?;
                let results = match opaque {
                    true => results::read(&mut r)?,
                    false => Vec::new(),
                };
                Decl::Function {
                    symbol,
                    sig,
                    is_const: mode == 1 || mode == 3,
                    comptime: mode == 2,
                    promotable: mode == 3,
                    tracked,
                    site,
                    features,
                    must_use,
                    body,
                    params,
                    intrinsic,
                    fallback_intrinsic,
                    preds,
                    regions,
                    results,
                }
            }
            DeclKind::Struct => nominal::read_struct(&mut r)?,
            DeclKind::Enum => nominal::read_enum(&mut r)?,
            DeclKind::Variant => nominal::read_variant(&mut r)?,
            DeclKind::AssocType => Decl::AssocType {
                owner: r.u32()?,
                bits: r.u8()?,
                supers: r.u8()?,
                preds: read_preds(&mut r)?,
                outlives: read_regions(&mut r)?,
                family: nominal::read_family(&mut r)?,
            },
            DeclKind::Const => Decl::Const {
                ty: r.u32()?,
                value: if r.bool()? { Some(r.bytes()?) } else { None },
                init: r.bool()?,
                params: read_params(&mut r)?,
                regions: nominal::read_item_regions(&mut r)?,
                leaves: if r.bool()? { Some(r.bytes()?) } else { None },
            },
            DeclKind::Alias => Decl::Alias {
                ty: r.u32()?,
                params: read_params(&mut r)?,
                lifetimes: r.u32()?,
            },
            DeclKind::Static => {
                let (symbol, ty) = (r.str()?, r.u32()?);
                let flags = r.u8()?;
                if flags > 15 {
                    return Err(Malformed("invalid metadata static flags"));
                }
                Decl::Static {
                    symbol,
                    ty,
                    mutable: flags & 1 != 0,
                    foreign: flags & 2 != 0,
                    value: match flags & 4 != 0 {
                        true => Some(r.bytes()?),
                        false => None,
                    },
                    init: flags & 8 != 0,
                }
            }
            DeclKind::Opaque => Decl::Opaque { missing: r.str()? },
            DeclKind::Hidden => Decl::Hidden {},
            DeclKind::Inherent => Decl::Inherent {
                self_ty: r.u32()?,
                count: r.u32()?,
                preds: read_preds(&mut r)?,
            },
            DeclKind::Constructor => Decl::Constructor { owner: r.u32()? },
            DeclKind::Trait | DeclKind::TraitAlias => {
                let self_ordinal = r.u32()?;
                let auto = r.bool()?;
                let unsafety = r.bool()?;
                // Its flags (version 16): `const`, deny explicit impls, and
                // that `on_unimplemented` directives (version 41) and a
                // `#[must_use]` contract (version 46) follow.
                let flags = r.u8()?;
                let (is_const, deny_explicit) = (flags & 1 != 0, flags & 2 != 0);
                let lifetimes = r.u32()?;
                if lifetimes >= 1 << 16 || flags > 15 {
                    return Err(Malformed("invalid metadata trait"));
                }
                let params = read_params(&mut r)?;
                let supers = read_preds(&mut r)?;
                let wheres = read_preds(&mut r)?;
                let outlives = nominal::read_outlives(&mut r)?;
                let n = r.count(5)?;
                let members = r.list(n, |r| Ok((r.u32()?, r.u8()?)))?;
                let n = r.count(4)?;
                let assoc = r.list(n, |r| r.u32())?;
                let n = r.count(4)?;
                let consts = r.list(n, |r| r.u32())?;
                let inherent = nominal::read_members(&mut r)?;
                let verdict = match r.bool()? {
                    true => Some(((r.u32()?, r.u32()?), r.u8()?)),
                    false => None,
                };
                let n = if flags & 4 != 0 { r.count(5)? } else { 0 };
                let directives = r.list(n, |r| Ok((r.bool()?, r.str()?.to_owned())))?;
                let must_use = match flags & 8 != 0 {
                    true => read_must_use(&mut r)?,
                    false => None,
                };
                Decl::Trait {
                    self_ordinal,
                    auto,
                    unsafety,
                    is_const,
                    deny_explicit,
                    lifetimes,
                    params,
                    supers,
                    wheres,
                    outlives,
                    members,
                    assoc,
                    consts,
                    inherent,
                    verdict,
                    directives,
                    must_use,
                }
            }
            DeclKind::Impl => {
                let tref = read_pred(&mut r)?;
                let (negative, reserved) = match r.u8()? {
                    0 => (false, false),
                    1 => (true, false),
                    2 => (false, true),
                    _ => return Err(Malformed("invalid metadata trait impl")),
                };
                let is_const = r.bool()?;
                let lifetimes = r.u32()?;
                if lifetimes >= 1 << 16 {
                    return Err(Malformed("invalid metadata trait impl"));
                }
                let params = read_params(&mut r)?;
                let preds = read_preds(&mut r)?;
                let outlives = nominal::read_outlives(&mut r)?;
                let n = r.count(4)?;
                let blind = r.list(n, |r| r.u32())?;
                let n = r.count(8)?;
                let members = r.list(n, |r| Ok((r.u32()?, r.u32()?)))?;
                let n = r.count(16)?;
                let assoc = r.list(n, |r| Ok((r.u32()?, r.u32()?, r.u32()?, read_params(r)?)))?;
                let n = r.count(8)?;
                let consts = r.list(n, |r| Ok((r.u32()?, r.u32()?)))?;
                let parent = match (r.u32()?, r.u32()?) {
                    (u32::MAX, _) => None,
                    parent => Some(parent),
                };
                Decl::Impl {
                    tref,
                    negative,
                    reserved,
                    is_const,
                    lifetimes,
                    params,
                    preds,
                    outlives,
                    blind,
                    members,
                    assoc,
                    consts,
                    parent,
                }
            }
        })
    }

    /// Name `id`: the section is the names' count, their end offsets,
    /// then their bytes.
    fn name_at(&self, id: u32) -> WResult<&str> {
        let s = self.section(section::NAMES);
        if id >= self.names {
            return Err(BAD_NAME);
        }
        let table = 4 + 4 * id as usize;
        let ends = word(s, table).zip(word(s, table + 4)).ok_or(BAD_NAME)?;
        let text = s.get(8 + 4 * self.names as usize..).ok_or(BAD_NAME)?;
        let name = text.get(ends.0 as usize..ends.1 as usize);
        (name.and_then(|name| std::str::from_utf8(name).ok())).ok_or(BAD_NAME)
    }

    /// Interns all names of the artifact in one pass, validating the
    /// contiguous `NAMES` text buffer as UTF-8 once instead of per name.
    pub fn intern_names(
        &self,
        interner: &mut crate::names::intern::Interner,
    ) -> Vec<crate::names::intern::NameId> {
        let n = self.names as usize;
        let s = self.section(section::NAMES);
        let text_at = 8 + 4 * n;
        let Some(text_bytes) = s.get(text_at..) else {
            refuse(BAD_NAME);
        };
        let Ok(text) = std::str::from_utf8(text_bytes) else {
            refuse(BAD_NAME);
        };
        let (first, ends) = s[4..text_at].as_chunks::<4>().0.split_at(1);
        match interner.intern_table(text, u32::from_le_bytes(first[0]), ends) {
            Some(names) => names,
            None => refuse(BAD_NAME),
        }
    }

    /// Name `id`: a head's or a binding's.
    pub fn name(&self, id: u32) -> &str {
        match self.name_at(id) {
            Ok(name) => name,
            Err(error) => refuse(error),
        }
    }

    /// A role's spelling, which admission read.
    pub fn role_spelling(&self, role: &Role) -> &str {
        Reader::new(&self.bytes, role.spelling as usize)
            .str()
            .expect("an admitted role")
    }

    /// Type record `index`.
    pub fn type_record(&self, index: u32) -> WResult<TypeRecord> {
        if index & bodies::OF_BODIES != 0 {
            return self.body_type_record(index & !bodies::OF_BODIES);
        }
        let at = word(self.section(section::TYPE_INDEX), 4 * index as usize).ok_or(BAD_TYPE)?;
        read_type(&mut Reader::new(self.section(section::TYPES), at as usize))
    }

    pub fn type_count(&self) -> u32 {
        self.sections[section::TYPE_INDEX].1 / 4
    }
}

const BAD_TYPE: Malformed = Malformed("invalid metadata type reference");
const BAD_NAME: Malformed = Malformed("invalid metadata string");
const TRUNCATED_PAYLOAD: Malformed = Malformed("truncated metadata payload");

/// What a function's payload starts with: all of it before its parameters.
struct Front<'a> {
    symbol: &'a str,
    sig: u32,
    /// Whether it is `const`, compile-time only or promotable.
    mode: u8,
    tracked: bool,
    site: Option<(u32, u32, u32)>,
    features: Option<crate::isa::features::FnFeatures>,
    /// Whether opaque results follow.
    opaque: bool,
    must_use: MustUse<'a>,
    body: BodyRef<'a>,
}

impl Front<'_> {
    fn is_const(&self) -> bool {
        self.mode == 1 || self.mode == 3
    }
}

fn read_front<'a>(r: &mut Reader<'a>) -> WResult<Front<'a>> {
    let symbol = r.str()?;
    let sig = r.u32()?;
    let mode = r.u8()?;
    let tracked = mode & TRACKED != 0;
    let site = match mode & SITED {
        0 => None,
        _ => Some((r.u32()?, r.u32()?, r.u32()?)),
    };
    let features = match mode & TARGET_FEATURES {
        0 => None,
        _ => {
            let (lo, hi) = (r.u64()?, r.u64()?);
            let set = crate::isa::features::Features(u128::from(lo) | u128::from(hi) << 64);
            let safe = r.bool()?;
            Some(crate::isa::features::FnFeatures { set, safe })
        }
    };
    let opaque = mode & RESULTS != 0;
    let mode = mode & !(TRACKED | TARGET_FEATURES | SITED | RESULTS);
    if mode > 3 {
        return Err(Malformed("invalid metadata flag"));
    }
    let must_use = read_must_use(r)?;
    let body = match r.u8()? {
        0 => BodyRef::None,
        1 => BodyRef::Template,
        2 => BodyRef::Refused(r.str()?),
        _ => return Err(Malformed("invalid metadata flag")),
    };
    Ok(Front {
        symbol,
        sig,
        mode,
        tracked,
        site,
        features,
        opaque,
        must_use,
        body,
    })
}

/// A `#[must_use]` contract: tag 0 (none), 1 (no message) or 2 and the
/// message.
fn read_must_use<'a>(r: &mut Reader<'a>) -> WResult<MustUse<'a>> {
    Ok(match r.u8()? {
        0 => None,
        1 => Some(None),
        2 => Some(Some(r.str()?)),
        _ => return Err(Malformed("invalid metadata flag")),
    })
}

/// A generic declaration's type parameters ([`ParamRecord`]).
fn read_params(r: &mut Reader<'_>) -> WResult<Vec<ParamRecord>> {
    let n = r.count(15)?;
    r.list(n, |r| {
        let (ordinal, kind, bits, const_prim, const_ty, default) =
            (r.u32()?, r.u8()?, r.u8()?, r.u8()?, r.u32()?, r.u32()?);
        if kind >= 1 << 2 {
            return Err(Malformed("invalid metadata parameter"));
        }
        let typed = const_prim == CONST_TYPED;
        if !matches!(const_prim, NOT_CONST | CONST_TYPED)
            && const_prim as usize >= crate::names::PRIMITIVES.len()
        {
            return Err(Malformed("invalid metadata parameter"));
        }
        if typed == (const_ty == NO_DEFAULT) {
            return Err(Malformed("invalid metadata parameter"));
        }
        Ok(ParamRecord {
            ordinal,
            sized: kind & 1 != 0,
            synthetic: kind & 2 != 0,
            bits,
            const_prim,
            const_ty,
            default,
        })
    })
}

/// Writes type parameters as [`read_params`] reads them.
pub fn write_params(w: &mut wire::Writer, params: &[ParamRecord]) {
    w.u32(params.len() as u32);
    for p in params {
        w.u32(p.ordinal);
        w.u8(u8::from(p.sized) | u8::from(p.synthetic) << 1);
        w.u8(p.bits);
        w.u8(p.const_prim);
        w.u32(p.const_ty);
        w.u32(p.default);
    }
}

fn read_pred(r: &mut Reader<'_>) -> WResult<PredRecord> {
    let (krate, ordinal) = (r.u32()?, r.u32()?);
    let args = read_regions(r)?;
    let n = r.count(4)?;
    let targs = r.list(n, |r| r.u32())?;
    let constness = r.u8()?;
    if constness > crate::syntax::BOUND_CONST {
        return Err(Malformed("invalid metadata predicate constness"));
    }
    Ok(PredRecord {
        krate,
        ordinal,
        args,
        targs,
        constness,
    })
}

/// Lifetime arguments: a varint count, then each one's rotated raw region,
/// `'static` or bound ([`region_ok`]).
fn read_regions(r: &mut Reader<'_>) -> WResult<Vec<u32>> {
    let n = r.vcount(1)?;
    let args = r.list(n, |r| r.vregion())?;
    match args.iter().all(|&a| region_ok(a)) {
        true => Ok(args),
        false => Err(Malformed("invalid metadata region")),
    }
}

fn write_regions(w: &mut wire::Writer, args: &[u32]) {
    w.vu32(args.len() as u32);
    args.iter().for_each(|&a| w.vregion(a));
}

fn read_preds(r: &mut Reader<'_>) -> WResult<Vec<PredRecord>> {
    let n = r.count(5)?;
    r.list(n, |r| read_pred(r))
}

/// Writes trait predicates as [`read_preds`] reads them.
pub fn write_preds(w: &mut wire::Writer, preds: &[PredRecord]) {
    w.u32(preds.len() as u32);
    preds.iter().for_each(|p| write_pred(w, p));
}

pub fn write_pred(w: &mut wire::Writer, p: &PredRecord) {
    w.u32(p.krate);
    w.u32(p.ordinal);
    write_regions(w, &p.args);
    w.u32(p.targs.len() as u32);
    p.targs.iter().for_each(|&t| w.u32(t));
    w.u8(p.constness);
}

/// Writes `must_use` as [`read_must_use`] reads it.
pub fn write_must_use(w: &mut wire::Writer, must_use: MustUse<'_>) {
    match must_use {
        None => w.u8(0),
        Some(None) => w.u8(1),
        Some(Some(message)) => {
            w.u8(2);
            w.str(message);
        }
    }
}

/// A crate identity: a valid crate name and disambiguator.
fn identity(r: &mut Reader<'_>) -> WResult<(String, String)> {
    let name = r.str()?;
    let disambiguator = r.str()?;
    if !crate::metadata::profiles::is_crate_name(name)
        || !crate::metadata::profiles::is_disambiguator(disambiguator)
    {
        return Err(Malformed("invalid crate identity"));
    }
    Ok((name.to_owned(), disambiguator.to_owned()))
}

fn read_build(r: &mut Reader<'_>) -> WResult<Build> {
    Ok(u128::from(r.u64()?) | u128::from(r.u64()?) << 64)
}

fn read_dep_ids(r: &mut Reader<'_>, name: &str, disambiguator: &str) -> WResult<Vec<Identity>> {
    let ndeps = r.count(8)?;
    let mut dep_ids = Vec::with_capacity(ndeps as usize);
    for _ in 0..ndeps {
        let (dep, of) = identity(r)?;
        let known = |d: &Identity| d.name == dep && d.disambiguator == of;
        if dep_ids.iter().any(known) || (dep == name && of == disambiguator) {
            return Err(Malformed("duplicate dependency identity"));
        }
        dep_ids.push(Identity {
            name: dep,
            disambiguator: of,
            interface: read_build(r)?,
        });
    }
    Ok(dep_ids)
}

fn read_type(r: &mut Reader<'_>) -> WResult<TypeRecord> {
    Ok(match r.u8()? {
        tag::NEVER => TypeRecord::Never,
        tag::PRIM => TypeRecord::Prim(r.u8()?),
        tag::TUPLE => {
            let n = r.vcount(1)?;
            TypeRecord::Tuple(r.list(n, |r| r.vu32())?)
        }
        tag::ARRAY => TypeRecord::Array(r.vu32()?, r.vu64()?),
        tag::SLICE => TypeRecord::Slice(r.vu32()?),
        tag::FOREIGN => TypeRecord::Foreign {
            krate: r.vu32()?,
            ordinal: r.vu32()?,
        },
        tag::CLOSURE => {
            let (krate, closure) = (r.vu32()?, (r.vu32()?, r.vu32()?));
            let args = read_regions(r)?;
            let n = r.vcount(1)?;
            let targs = r.list(n, |r| r.vu32())?;
            TypeRecord::Closure {
                krate,
                closure,
                args,
                targs,
            }
        }
        tag::OPAQUE => {
            let (krate, ordinal, index) = (r.vu32()?, r.vu32()?, r.vu32()?);
            let args = read_regions(r)?;
            let n = r.vcount(1)?;
            let targs = r.list(n, |r| r.vu32())?;
            TypeRecord::Opaque {
                krate,
                ordinal,
                index,
                args,
                targs,
            }
        }
        tag::PATTERN => {
            let base = r.vu32()?;
            let n = r.vcount(2)?;
            TypeRecord::Pattern(base, r.list(n, |r| Ok((r.vbits()?, r.vbits()?)))?)
        }
        tag::POINTER => TypeRecord::Pointer(r.bool()?, r.vu32()?),
        tag::REFERENCE => TypeRecord::Reference(r.bool()?, r.vregion()?, r.vu32()?),
        tag::FUNCTION => {
            let binders = u16::try_from(r.vu32()?).map_err(|_| BAD_TYPE)?;
            let is_unsafe = r.bool()?;
            let conv = usize::from(r.u8()?);
            let c_abi =
                crate::types::ty::Conv::ALL[conv.min(crate::types::ty::Conv::ALL.len() - 1)];
            let n = r.vcount(1)?;
            let params = r.list(n, |r| r.vu32())?;
            TypeRecord::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result: r.vu32()?,
            }
        }
        tag::ADT => {
            let (krate, ordinal) = (r.vu32()?, r.vu32()?);
            let args = read_regions(r)?;
            let n = r.vcount(1)?;
            let targs = r.list(n, |r| r.vu32())?;
            TypeRecord::Adt {
                krate,
                ordinal,
                args,
                targs,
            }
        }
        tag::FN_ITEM => {
            let (krate, ordinal, sig) = (r.vu32()?, r.vu32()?, r.vu32()?);
            let args = read_regions(r)?;
            let n = r.vcount(1)?;
            let targs = r.list(n, |r| r.vu32())?;
            TypeRecord::FnItem {
                krate,
                ordinal,
                sig,
                args,
                targs,
            }
        }
        tag::PARAM => TypeRecord::Param {
            ordinal: r.vu32()?,
            index: r.vu32()?,
            sized: r.bool()?,
        },
        tag::CONST_PARAM => TypeRecord::ConstParam {
            ordinal: r.vu32()?,
            index: r.vu32()?,
            ty: r.vu32()?,
        },
        tag::CONST_VALUE => {
            let ty = r.vu32()?;
            TypeRecord::ConstValue {
                ty,
                bits: r.vbits()?,
            }
        }
        tag::CONST_AGGREGATE => TypeRecord::ConstAggregate {
            ty: r.vu32()?,
            position: r.vu32_opt()?,
        },
        tag::ARRAY_N => TypeRecord::ArrayN {
            elem: r.vu32()?,
            len: r.vu32()?,
        },
        tag::PROJECTION => {
            let assoc = (r.vu32()?, r.vu32()?);
            let owner = (r.vu32()?, r.vu32()?);
            let args = read_regions(r)?;
            let n = r.vcount(1)?;
            let targs = r.list(n, |r| r.vu32())?;
            TypeRecord::Projection {
                assoc,
                owner,
                args,
                targs,
            }
        }
        tag::DYN => {
            let principal = match r.bool()? {
                true => Some((r.vu32()?, r.vu32()?)),
                false => None,
            };
            let binders = r.vu32()?;
            let idents = |r: &mut Reader<'_>| -> WResult<Vec<(u32, u32)>> {
                let n = r.vcount(2)?;
                r.list(n, |r| Ok((r.vu32()?, r.vu32()?)))
            };
            let assoc = idents(r)?;
            let autos = idents(r)?;
            let args = read_regions(r)?;
            let n = r.vcount(1)?;
            let targs = r.list(n, |r| r.vu32())?;
            TypeRecord::Dyn {
                principal,
                binders,
                assoc,
                autos,
                args,
                targs,
                region: r.vregion()?,
            }
        }
        _ => return Err(Malformed("invalid metadata type record")),
    })
}

/// Checks that record `index` names only earlier records, valid
/// primitives and regions, and declared dependencies.
fn check_type(record: &TypeRecord, index: u32, ndeps: u32) -> WResult<()> {
    let earlier = |t: u32| if t < index { Ok(()) } else { Err(BAD_TYPE) };
    match record {
        TypeRecord::Never => Ok(()),
        &TypeRecord::Prim(p) if (p as usize) < crate::names::PRIMITIVES.len() => Ok(()),
        TypeRecord::Prim(_) => Err(BAD_TYPE),
        TypeRecord::Tuple(items) => items.iter().try_for_each(|&t| earlier(t)),
        &TypeRecord::Array(elem, _) | &TypeRecord::Slice(elem) | &TypeRecord::Pointer(_, elem) => {
            earlier(elem)
        }
        TypeRecord::Pattern(base, ranges) if ranges.len() <= 2 => earlier(*base),
        TypeRecord::Pattern(..) => Err(BAD_TYPE),
        &TypeRecord::Reference(_, region, referent) => {
            // `'static` or a bound region.
            if region != 0 && region & 1 << 31 == 0 {
                return Err(Malformed("invalid metadata region"));
            }
            earlier(referent)
        }
        TypeRecord::Function { params, result, .. } => {
            params.iter().try_for_each(|&t| earlier(t))?;
            earlier(*result)
        }
        TypeRecord::Adt { krate, targs, .. } if *krate <= ndeps => {
            targs.iter().try_for_each(|&t| earlier(t))
        }
        TypeRecord::Adt { .. } => Err(BAD_TYPE),
        TypeRecord::Foreign { krate, .. } if *krate <= ndeps => Ok(()),
        TypeRecord::Foreign { .. } => Err(BAD_TYPE),
        TypeRecord::Closure { krate, targs, .. } if *krate <= ndeps => {
            targs.iter().try_for_each(|&t| earlier(t))
        }
        TypeRecord::Closure { .. } => Err(BAD_TYPE),
        TypeRecord::Opaque { krate, targs, .. } if *krate <= ndeps => {
            targs.iter().try_for_each(|&t| earlier(t))
        }
        TypeRecord::Opaque { .. } => Err(BAD_TYPE),
        TypeRecord::FnItem {
            krate, sig, targs, ..
        } if *krate <= ndeps => {
            earlier(*sig)?;
            targs.iter().try_for_each(|&t| earlier(t))
        }
        TypeRecord::FnItem { .. } => Err(BAD_TYPE),
        TypeRecord::Param { .. } => Ok(()),
        // A const term's type is a primitive's record.
        &TypeRecord::ConstParam { ty, .. }
        | &TypeRecord::ConstValue { ty, .. }
        | &TypeRecord::ConstAggregate { ty, .. } => earlier(ty),
        &TypeRecord::ArrayN { elem, len } => {
            earlier(elem)?;
            earlier(len)
        }
        TypeRecord::Projection {
            assoc,
            owner,
            targs,
            ..
        } if assoc.0 <= ndeps && owner.0 == assoc.0 && !targs.is_empty() => {
            targs.iter().try_for_each(|&t| earlier(t))
        }
        TypeRecord::Projection { .. } => Err(BAD_TYPE),
        // `'static` or bound regions; identities of declared crates.
        TypeRecord::Dyn {
            principal,
            binders,
            assoc,
            autos,
            args,
            targs,
            region,
        } => {
            let crate_ok = |&(krate, _): &(u32, u32)| krate <= ndeps;
            let ok = principal.iter().chain(assoc).chain(autos).all(crate_ok)
                && args
                    .iter()
                    .chain(std::iter::once(region))
                    .all(|&r| region_ok(r))
                && *binders < 1 << 16
                && (principal.is_some()
                    || (args.is_empty() && targs.is_empty() && assoc.is_empty()))
                && assoc.len() <= targs.len();
            if !ok {
                return Err(BAD_TYPE);
            }
            targs.iter().try_for_each(|&t| earlier(t))
        }
    }
}

/// The role bindings of a source core: each names one of its own
/// declarations, once per tag and spelling.
fn read_roles(r: &mut Reader<'_>, artifact: &Artifact) -> WResult<Vec<Role>> {
    let n = r.count(13)?;
    let mut roles: Vec<Role> = Vec::with_capacity(n as usize);
    let mut spellings: crate::names::FxSet<(u8, &str)> =
        crate::names::FxSet::with_capacity_and_hasher(n as usize, Default::default());
    for _ in 0..n {
        let tag = r.u8()?;
        let spelling = r.pos() as u32;
        let word = r.str()?;
        let krate = r.u32()?;
        let ordinal = r.u32()?;
        if !matches!(tag, DIAGNOSTIC_ROLE | LANG_ROLE) || artifact.source.is_none() {
            return Err(Malformed("invalid metadata role binding"));
        }
        if krate != 0 {
            return Err(Malformed(match tag {
                DIAGNOSTIC_ROLE => "source diagnostic identity belongs to a foreign provider",
                _ => "imported language role belongs to a foreign provider artifact",
            }));
        }
        if ordinal >= artifact.decl_count() || !spellings.insert((tag, word)) {
            return Err(Malformed("invalid metadata role binding"));
        }
        roles.push(Role {
            tag,
            spelling,
            ordinal,
        });
    }
    Ok(roles)
}

/// Stops the client at a malformed record met after admission, with
/// admission's diagnostic.
pub fn refuse(Malformed(message): Malformed) -> ! {
    crate::diagnostics::error(message);
    crate::diagnostics::exit(crate::diagnostics::EXIT_ERROR)
}
