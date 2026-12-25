//! Declaration elaboration: type syntax to canonical types.
//!
//! Lowering follows resolved definitions: a type name is a primitive or an
//! alias, whose target is elaborated once on first use. An alias open on
//! the elaboration path is a cycle. Function binders (`for<...>` and a
//! function item's lifetime parameters) are frames on a stack; a bound
//! region is numbered by its first appearance in its signature, so unused
//! binders vanish and alpha-equivalent signatures share one type. Elision
//! collects the distinct lifetimes written within each input parameter of
//! the innermost signature, never through aliases or nested function
//! pointers.

use super::callsugar::Name;
use super::foreign::Callable;
use super::generics::Omitted;
use super::infer::{Infer, Shape, T};
use super::sigprobe::{BoundStep, SigProbe};
use super::ty::{self, List, Region, TyId, TyKind, Types};
use super::{
    ALIAS_OPEN, Cx, Generics, LifetimeParam, Predicate, Subject, TResult, TypeError, UNSUPPORTED,
};
use crate::names::{DefKind, FxMap, NONE, Ns};
use crate::syntax::{GenericKind, ItemKind, Kind, ListId, LitValue, NodeId, TyFlavor};

/// A `for<..>` binder's lifetimes and the frame count when it opened.
pub type Quantifier = (Vec<u32>, usize);

pub const PLACEHOLDER: &str = "inference placeholders are not allowed in item signatures";
pub(super) const CYCLE: &str = "recursive type alias";
pub(super) const OUTPUT_LIFETIME: &str = "cannot infer an output lifetime from these parameters";
const UNCONSTRAINED: &str = "function pointer output lifetime is unconstrained by its inputs";
/// A callable bound's output names a binder lifetime its inputs do not
/// (rustc's E0582 on the sugar's `Output` binding).
pub(super) const CALL_OUTPUT: &str = "call output lifetime is unconstrained by the trait inputs";
const MISSING_LIFETIME: &str = "missing lifetime specifier";
pub const LIFETIME_COUNT: &str = "incorrect number of lifetime arguments";
const LIFETIME_SYNTAX: &str = "invalid lifetime syntax";
pub const ARRAY_LENGTH: &str = "array length must be usize";
/// Parenthesized arguments on a type or a user trait (rustc E0214,
/// E0658): only the callable traits take them.
pub(super) const PAREN_ARGS: &str = "parenthesized generic arguments require a callable trait";
const ITEM_TYPE: &str = "constant and static types must be well-formed and sized";
pub const NO_DEFINITION: &str = "item requires a definition";
const NEVER_POSITION: &str = "the never type can only appear in function return types";
const IMPL_BOUND: &str = "impl Trait requires at least one trait bound";
/// A trait object omits a parameter whose default names `Self` (rustc
/// E0393): the object erases `Self`.
const OBJECT_SELF_DEFAULT: &str = "object arguments cannot depend on an erased Self default";
/// The internal signal of a deferred alias; never reported.
const DEFERRED: &str = "alias elaboration deferred";

/// The lowering depth beyond which an alias first used inside another
/// alias's target is deferred. Type syntax nests at most the expression
/// parser's nesting budget, so the native stack holds a bounded number
/// of lowering frames however long a chain is.
const ALIAS_DEPTH: u32 = 512;

/// Alias elaboration progress.
pub struct Aliases {
    /// The lowering recursion depth.
    depth: u32,
    /// The aliases being elaborated on the native stack.
    open: u32,
    /// The alias whose elaboration was deferred, or [`NONE`].
    deferred: u32,
    /// The open aliases a deferral unwound, innermost first.
    unwound: Vec<u32>,
}

impl Aliases {
    pub fn new() -> Aliases {
        Aliases {
            depth: 0,
            open: 0,
            deferred: NONE,
            unwound: Vec::new(),
        }
    }
}

/// Where a type is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// A function signature: no placeholders.
    Signature,
    /// An alias target: no placeholders and no top-level elision.
    Alias,
    /// A constant or static type: elided lifetimes are `'static`.
    Static,
    /// A body annotation: placeholders are inference variables.
    Body,
}

/// Elision state of one signature binder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Elision {
    None,
    /// The single lifetime of the only parameter that has lifetimes: a
    /// region of this frame's binder or `'static`.
    Region(RegionAt),
    /// An inherent method's `&self`-form receiver lifetime, which every
    /// elided output lifetime takes (rustc's `find_lifetime_for_self`).
    Receiver(RegionAt),
    Error,
}

/// A signature's output elision carried into a declaration frame: an
/// opaque result's bound constraints (`impl Get<Item = &u8>`) lower their
/// values apart, the elided lifetime the signature's (rustc's
/// return-position elision covers the whole `impl` type). A value's own
/// opaque type (`impl Get<Item = impl Debug>`) captures the signature's
/// input lifetimes, the elided ones too.
#[derive(Clone, Copy, Debug)]
pub struct CarriedElision {
    region: Option<RegionAt>,
    /// The signature frame's [`Frame::input_count`].
    inputs: u32,
}

/// A region relative to the frames: `'static`, `(frame, index)`, or the
/// lifetime of a quantifier around them by its definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RegionAt {
    Static,
    Bound(u32, u32),
    Quantified(u32),
}

struct Frame {
    /// The lifetime definitions the binder declares and their assigned
    /// indices (`NONE` until first use).
    lifetimes: Vec<(u32, u32)>,
    count: u32,
    /// The distinct lifetimes of the input parameter being lowered, two
    /// at most (elision only asks whether there is a single one).
    candidates: Option<Vec<RegionAt>>,
    elision: Elision,
    in_output: bool,
    /// The number of indices assigned while lowering the inputs.
    input_count: u32,
    /// A named lifetime of this binder used only in the output.
    unconstrained: bool,
    /// A declaration's frame (an aggregate's, an alias's, a function's
    /// predicates or a body's annotations): every lifetime has its index,
    /// and an elided lifetime is a fresh body region or an error.
    declared: bool,
    /// A function pointer type's binder.
    pointer: bool,
}

/// An aggregate a body writes over arguments it infers, `binders` function
/// pointer binders deep.
#[derive(Clone, Copy)]
pub struct OpenUse {
    pub node: NodeId,
    pub binders: u32,
    pub t: T,
}

/// An aggregate use a lowering records: the aggregate, its type and const
/// arguments, its lifetime arguments, and the function pointer and object
/// binders enclosing it. A projection `<X as Tr>::Out` in a declaration
/// records its trait application `X: Tr` (`def` the trait) at its own node
/// (`projection`): it must hold for the type to be well formed.
pub struct NominalUse {
    pub def: u32,
    pub targs: Vec<TyId>,
    pub regions: Vec<Region>,
    pub binders: u32,
    pub projection: u32,
    /// The associated type a projection use names (`NONE` otherwise).
    pub member: u32,
    /// The type syntax the use is written at (`NONE` for one an alias's
    /// expansion or a family brings): a body's deferred built-in failure
    /// is reported there ([`super::builtinwf`]).
    pub node: u32,
}

/// A closed alias annotation whose target `original` holds projections
/// over body regions, lowered at path `node` as `ty`, the projections
/// pending at indices `projections` ([`Lower::alias_sites`]).
#[derive(Clone, Copy)]
pub struct AliasSite {
    pub node: u32,
    pub original: TyId,
    pub projections: (u32, u32),
    pub ty: T,
    /// An alias without type parameters: its target is proved once, its
    /// lifetime arguments (`lifetimes`, raw regions) opened by fresh
    /// regions equal to them ([`Body::site_proof_at`]; `let x: X<'_>`
    /// for `type X<'a> = <S as A<'a>>::Out` proves `2 = 1, 2 = 3`).
    /// Else the substituted target is proved, then proved again as the
    /// written use.
    pub single: bool,
    /// Whether the alias itself writes the target out, naming none of its
    /// parameters.
    pub written: bool,
    /// The view retains the path ([`super::Cx::retains_alias`]).
    pub retained: bool,
    pub lifetimes: List,
}

/// One lowering: its mode, binder frames, the body's inference storage
/// and the node types it records.
pub struct Lower<'l> {
    pub file: u32,
    pub mode: Mode,
    /// The definition whose body writes the type (`NONE` elsewhere): its
    /// where clauses size parameters there.
    pub owner: u32,
    frames: Vec<Frame>,
    pub infer: Option<&'l mut Infer>,
    /// `(node, type)` of every lowered type node.
    pub nodes: &'l mut Vec<(u32, T)>,
    /// The result type syntax of the innermost function signature or
    /// pointer type being lowered: the one place `!` may be written
    /// without the `never_type` feature (the Reference's
    /// `type.never.constraint`; `-> (!)` is not that place).
    pub(super) result: Option<NodeId>,
    /// `(node, region id)` of each fresh region an elided lifetime of a
    /// body annotation created.
    pub fresh: Vec<(u32, u32)>,
    /// A function signature's aggregate uses `(aggregate, arguments)`
    /// with concrete arguments, checked against the aggregates' bounds
    /// after the function's assumptions.
    pub nominal: Option<Vec<NominalUse>>,
    /// A generic parameter default is being lowered: a parameter's
    /// shorthand projection cannot see its bounds there.
    pub default: bool,
    /// An impl header's `Self` and its target, lowered in the header's
    /// frame, while its trait reference lowers.
    pub impl_self: Option<(u32, TyId)>,
    /// The semantic view's closed body annotation projections over body
    /// regions, `(projection node, projection, pending index)`: the body
    /// normalizes each in a proof at its node.
    pub sites: Vec<(u32, TyId, u32)>,
    /// The semantic view's signature normalization as the signature
    /// lowers ([`super::sigprobe`]).
    pub probe: Option<Box<super::sigprobe::SigProbe>>,
    /// [`Self::probe`] while a qualified type lowers: its chain's
    /// innermost projection may probe at once ([`Cx::probe_innermost`]).
    pub held: Option<Box<super::sigprobe::SigProbe>>,
    /// The semantic view's closed alias annotations whose targets hold
    /// projections over body regions: the body proves them at the alias
    /// path (projection).
    pub alias_sites: Vec<AliasSite>,
    /// The aggregates with trait predicates written over inferred arguments
    /// in a context that checks aggregate uses, with the function pointer
    /// binders around each: a body checks it once it knows those
    /// ([`super::body::Body::defer_open`]).
    pub open_uses: Vec<OpenUse>,
    /// `(node, count)`: the annotation pass's regions at a node this
    /// lowering reused so far (a path eliding two lifetimes numbers
    /// them consecutively at the path).
    reused: crate::names::FxMap<u32, u32>,
    /// The semantic view's declaration lowering whose composite nodes
    /// intern their normal form first ([`Cx::normal_first`]).
    pub firsts: Option<Firsts>,
    /// A body's written type, whose closed projections the annotation pass
    /// proves at their sites ([`Self::sites`], [`Self::alias_sites`]) even
    /// without regions; an expression path's normalize at their node (`<()
    /// as A>::Out::MAX`).
    pub annotation: bool,
    /// A closure's written input or result, whose aggregates' bounds
    /// require nothing of the body's lifetimes ([`Cx::check_body_uses`]).
    pub closure: bool,
    /// The semantic view's rigid projections over a function's
    /// parameters this body lowering met outside fn pointers, by node,
    /// in order ([`Body::annotation_queries`], projection).
    pub queried: Vec<(u32, TyId)>,
    /// The regions of the body's trait assumptions while the annotation
    /// pass lowers an annotation: each rigid projection, and each
    /// aggregate path over one, is a query opening them
    /// ([`Cx::annotation_query`]); `None` otherwise.
    pub query_env: Option<std::rc::Rc<super::prepass::QueryEnv>>,
    /// `(node, region, original, opened)` of each region those queries
    /// opened, in creation order: equal to its original, or (`opened`, a
    /// quantified equality's binder region, [`Cx::quantified_query`]) the
    /// original equal to it.
    pub queries: Vec<(u32, u32, Region, bool)>,
    /// The open `for<..>` binder of a quantified predicate: its lifetimes
    /// in declaration order and the frame count when it opened. Its
    /// lifetime `i`, `k` function binders down, lowers to `bound(QDEPTH +
    /// k, i)` ([`super::quantified`]).
    pub quantifier: Option<Quantifier>,
    /// The quantifiers (and whether canonical) around the objects whose
    /// principals are being lowered, outermost first: each object's binder
    /// is one level more to them ([`Lower::open_object`]).
    pub outer: Vec<(Option<Quantifier>, bool)>,
    /// A source callable bound's or object principal's parenthesized
    /// arguments: their elided lifetimes are its binder's
    /// ([`super::callsugar`]).
    pub sugar: Option<super::callsugar::Sugar>,
    /// Whether that binder lowers in its canonical form (the semantic
    /// view's): its own lifetimes at the binder, `bound(k, i)`, and the
    /// enclosing frames' one binder further out.
    pub canonical: bool,
    /// The object lifetime default the enclosing type gives the type
    /// being lowered (a reference's region for its referent); any other
    /// type constructor clears it.
    pub object_default: Option<Region>,
    /// The object lifetime defaults of the container whose type arguments
    /// lower next ([`Cx::container_defaults`]), taken by them.
    pub containers: Option<std::rc::Rc<[Option<Region>]>>,
    /// The container lifetime parameter an object took as placeholder
    /// default ([`super::object::CONTAINER_DEPTH`]), and the type argument
    /// positions holding such objects with theirs.
    pub container_hit: Option<u32>,
    pub container_fixups: Vec<(usize, u32)>,
    /// The aggregate path whose type arguments lower next, and its
    /// lifetime arguments once a default of its took them
    /// ([`Cx::default_lifetimes`]).
    pub path_lifetimes: Option<(NodeId, u32)>,
    pub path_regions: Option<Vec<Region>>,
    /// Whether the semantic view's body lowering met a projection.
    pub projected: bool,
    /// The second lowering of a body's written type, whose projections
    /// stay as written ([`super::writtennode`]).
    pub as_written: Option<super::writtennode::AsWritten>,
}

/// A declaration lowering's normal forms (an alias's, a constant's
/// type): the impl whose own projections its member's type names,
/// whether a type naming a type parameter makes impls ready (not an
/// alias's: its parameters have no assumptions to prove an impl's
/// where-clauses, `structured-identity-result`), and each lowered
/// part's normal form by written type.
#[derive(Default)]
pub struct Firsts {
    pub imp: Option<u32>,
    pub params: bool,
    normals: crate::names::FxMap<TyId, TyId>,
}

impl Firsts {
    pub fn new(imp: Option<u32>, params: bool) -> Firsts {
        Firsts {
            imp,
            params,
            normals: crate::names::FxMap::default(),
        }
    }

    /// Whether type `t` is normalized with impls made ready.
    fn ready(&self, types: &super::ty::Types, t: TyId) -> bool {
        self.params || !types.has_params(t)
    }
}

impl<'l> Lower<'l> {
    /// Whether the innermost frame lowers a signature's output.
    pub fn in_output(&self) -> bool {
        self.frames.last().is_some_and(|f| f.in_output)
    }

    /// The number of binder frames open.
    pub fn frame_depth(&self) -> usize {
        self.frames.len()
    }

    /// The frame of region `bound(depth, index)`: whether it is a
    /// declaration's, a function pointer's, and the lifetime definition
    /// holding the index (`None`: elided).
    pub fn frame_region(&self, depth: u32, index: u32) -> Option<(bool, bool, Option<u32>)> {
        let at = self.frames.len().checked_sub(1 + depth as usize)?;
        let frame = &self.frames[at];
        let def = frame
            .lifetimes
            .iter()
            .find(|slot| slot.1 == index)
            .map(|slot| slot.0);
        Some((frame.declared, frame.pointer, def))
    }

    /// The innermost frame's lifetimes and their indices.
    pub fn frame_lifetimes(&self) -> Vec<(u32, u32)> {
        self.frames
            .last()
            .map(|f| f.lifetimes.clone())
            .unwrap_or_default()
    }

    /// The regions an opaque result captures (edition 2024): the
    /// innermost frame's named lifetimes in declaration order (one not
    /// yet used takes the next index), then its elided input lifetimes.
    pub fn capture_regions(&mut self) -> Vec<Region> {
        let Some(frame) = self.frames.last_mut() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for slot in &mut frame.lifetimes {
            if slot.1 == NONE {
                slot.1 = frame.count;
                frame.count += 1;
            }
            out.push(slot.1);
        }
        let named = out.clone();
        out.extend((0..frame.input_count).filter(|i| !named.contains(i)));
        out.into_iter().map(|i| Region::bound(0, i)).collect()
    }

    /// The function pointer binders enclosing the type being lowered.
    pub fn pointer_binders(&self) -> u32 {
        self.frames.iter().filter(|f| f.pointer).count() as u32
    }

    /// The binders enclosing it, objects' too ([`NominalUse::binders`]).
    pub fn use_binders(&self) -> u32 {
        self.pointer_binders() + self.canonical_levels(0)
    }

    /// The binders between the item's frame (the outermost, holding its
    /// owner's lifetimes first) and the type being lowered: a
    /// declaration-level type written here shifts its bound regions by
    /// this many (as a Drop impl's `Self` does).
    pub fn item_depth(&self) -> u32 {
        // An object type's own binder is a canonical quantifier, not a
        // frame ([`Cx::region_at`]).
        self.frames.len().saturating_sub(1) as u32 + self.canonical_levels(0)
    }

    /// The canonical quantifiers opened inside frame `frame`: the binder
    /// levels between it and the current one that are no frames.
    fn canonical_levels(&self, frame: usize) -> u32 {
        let inside = |q: &Option<Quantifier>, canonical: bool| {
            u32::from(canonical && q.as_ref().is_some_and(|q| frame < q.1))
        };
        let outer = self
            .outer
            .iter()
            .map(|(q, canonical)| inside(q, *canonical));
        outer.sum::<u32>() + inside(&self.quantifier, self.canonical)
    }

    /// Opens the binder of an object whose principal lowers next, `own`
    /// its lifetimes: one level inside the quantifiers around it.
    pub(super) fn open_object(
        &mut self,
        own: Vec<u32>,
        sugar: Option<super::callsugar::Sugar>,
    ) -> Option<super::callsugar::Sugar> {
        let quantifier = self.quantifier.replace((own, self.frames.len()));
        self.outer.push((quantifier, self.canonical));
        self.canonical = true;
        let outer = self.sugar;
        self.sugar = sugar.or(outer.map(|s| s.nested()));
        outer
    }

    /// Closes the binder [`Lower::open_object`] opened; `sugar` is what it
    /// returned, `own` whether the object's arguments were parenthesized.
    /// The lifetimes the object elided stay taken. Returns how many are
    /// the object's own.
    pub(super) fn close_object(
        &mut self,
        sugar: Option<super::callsugar::Sugar>,
        own: bool,
    ) -> u32 {
        (self.quantifier, self.canonical) = self.outer.pop().expect("an open object");
        let inner = std::mem::replace(&mut self.sugar, sugar);
        match (&mut self.sugar, inner) {
            (_, Some(inner)) if own => return inner.count,
            (Some(outer), Some(inner)) => {
                (outer.count, outer.input) = (inner.count, inner.input);
            }
            _ => {}
        }
        0
    }

    /// The region of the quantified lifetime `def` of an open quantifier,
    /// how many others opened inside that one, and the frame count when it
    /// opened.
    fn quantified(&self, def: u32) -> Option<(Region, u32, usize)> {
        let current = (&self.quantifier, self.canonical);
        let outer = self
            .outer
            .iter()
            .rev()
            .map(|(q, canonical)| (q, *canonical));
        for (level, (q, canonical)) in std::iter::once(current).chain(outer).enumerate() {
            let Some((own, at)) = q else { continue };
            let Some(i) = own.iter().position(|&d| d == def) else {
                continue;
            };
            let k = (self.frames.len() - at + level) as u32;
            let d = match canonical {
                true => k,
                false => super::quantified::QDEPTH + k,
            };
            return Some((Region::bound(d, i as u32), level as u32, *at));
        }
        None
    }

    /// The current parameter's elision candidates so far (lifetimes
    /// lowered from a bound a shorthand projection reads are not written
    /// in the type and must not count: `fn(&T::Out) -> &T::Out` under
    /// `T: A<'a>` elides to the reference's lifetime alone).
    pub fn elision_mark(&self) -> Option<usize> {
        self.frames
            .last()
            .and_then(|f| f.candidates.as_ref())
            .map(Vec::len)
    }

    /// Forgets the elision candidates recorded since `mark`.
    pub fn elision_restore(&mut self, mark: Option<usize>) {
        if let (Some(len), Some(candidates)) = (
            mark,
            self.frames.last_mut().and_then(|f| f.candidates.as_mut()),
        ) {
            candidates.truncate(len);
        }
    }

    pub fn new(
        file: u32,
        mode: Mode,
        infer: Option<&'l mut Infer>,
        nodes: &'l mut Vec<(u32, T)>,
    ) -> Lower<'l> {
        Lower {
            file,
            mode,
            owner: NONE,
            frames: Vec::new(),
            infer,
            nodes,
            result: None,
            fresh: Vec::new(),
            nominal: None,
            default: false,
            impl_self: None,
            sites: Vec::new(),
            probe: None,
            held: None,
            alias_sites: Vec::new(),
            open_uses: Vec::new(),
            reused: crate::names::FxMap::default(),
            firsts: None,
            annotation: false,
            closure: false,
            queried: Vec::new(),
            query_env: None,
            queries: Vec::new(),
            quantifier: None,
            outer: Vec::new(),
            sugar: None,
            canonical: false,
            object_default: None,
            containers: None,
            container_hit: None,
            container_fixups: Vec::new(),
            path_lifetimes: None,
            path_regions: None,
            projected: false,
            as_written: None,
        }
    }

    /// How many annotation-pass regions at `node` this lowering reused
    /// before, counting this one.
    fn reuse(&mut self, node: u32) -> u32 {
        let count = self.reused.entry(node).or_insert(0);
        *count += 1;
        *count - 1
    }

    /// Pushes an impl header's frame: its named lifetimes keep their
    /// declaration indices and an elided one is a fresh index after them.
    pub fn push_impl_frame(&mut self, lifetimes: Vec<(u32, u32)>) {
        let mut frame = Frame::new(
            lifetimes
                .into_iter()
                .zip(0..)
                .map(|((d, _), i)| (d, i))
                .collect(),
        );
        frame.count = frame.lifetimes.len() as u32;
        self.frames.push(frame);
    }

    /// Pops the innermost frame: its lifetimes and index count.
    pub fn pop_frame(&mut self) -> (Vec<(u32, u32)>, u32) {
        let frame = self.frames.pop().expect("a pushed frame");
        (frame.lifetimes, frame.count)
    }

    /// The innermost frame's input lifetimes and its output elision, when
    /// that is `'static` or one of the frame's own regions.
    pub fn carried_elision(&self) -> Option<CarriedElision> {
        let last = self.frames.len().checked_sub(1)?;
        let frame = &self.frames[last];
        let region = match frame.elision {
            Elision::Region(at) | Elision::Receiver(at) => match at {
                RegionAt::Static => Some(at),
                RegionAt::Bound(own, index) if own as usize == last => {
                    Some(RegionAt::Bound(0, index))
                }
                RegionAt::Bound(..) | RegionAt::Quantified(_) => None,
            },
            Elision::None | Elision::Error => None,
        };
        Some(CarriedElision {
            region,
            inputs: frame.input_count,
        })
    }

    /// Makes `carried` the innermost (declaration) frame's elision and
    /// input lifetimes.
    pub fn carry_elision(&mut self, carried: Option<CarriedElision>) {
        let (Some(carried), Some(last)) = (carried, self.frames.len().checked_sub(1)) else {
            return;
        };
        let frame = &mut self.frames[last];
        frame.input_count = carried.inputs;
        frame.elision = match carried.region {
            Some(RegionAt::Bound(_, index)) => Elision::Region(RegionAt::Bound(last as u32, index)),
            Some(at) => Elision::Region(at),
            None => return,
        };
    }

    /// Makes the innermost (declaration) frame's elided lifetimes
    /// `'static`.
    pub fn elide_static(&mut self) {
        if let Some(frame) = self.frames.last_mut() {
            frame.elision = Elision::Region(RegionAt::Static);
        }
    }

    /// Pushes a declaration frame whose lifetimes have their indices.
    pub fn declare(&mut self, lifetimes: Vec<(u32, u32)>) {
        let mut frame = Frame::new(lifetimes);
        frame.count = frame.lifetimes.len() as u32;
        frame.declared = true;
        frame.in_output = true;
        self.frames.push(frame);
    }
}

/// The use of aggregate type `ty` alone, written at `node` under `binders`
/// function binders.
pub(super) fn own_application(
    types: &Types,
    ty: TyId,
    (node, binders): (NodeId, u32),
) -> Vec<NominalUse> {
    let TyKind::Adt { def, args, targs } = types.kind(ty) else {
        return Vec::new();
    };
    vec![NominalUse {
        def,
        targs: types.list(targs).to_vec(),
        regions: (types.list(args).iter())
            .map(|&r| Region::from_raw(r))
            .collect(),
        binders,
        projection: NONE,
        member: NONE,
        node: node.index(),
    }]
}

/// The aggregate applications in types `roots` (`binders` function
/// binders down), each shared part once, outermost first; those an object
/// type names are its own lowering's.
pub(super) fn applications(types: &Types, roots: &[TyId], binders: u32) -> Vec<NominalUse> {
    let mut stack: Vec<(TyId, u32)> = roots.iter().rev().map(|&t| (t, binders)).collect();
    let mut seen: FxMap<(TyId, u32), ()> = FxMap::default();
    let mut found = Vec::new();
    while let Some((t, binders)) = stack.pop() {
        if seen.insert((t, binders), ()).is_some() {
            continue;
        }
        let mut push = |list: List, binders: u32| {
            stack.extend(types.list(list).iter().rev().map(|&t| (t, binders)));
        };
        match types.kind(t) {
            TyKind::Adt { def, args, targs } => {
                if targs != List::EMPTY {
                    let regions = types.list(args).iter();
                    found.push(NominalUse {
                        def,
                        targs: types.list(targs).to_vec(),
                        regions: regions.map(|&r| Region::from_raw(r)).collect(),
                        binders,
                        projection: NONE,
                        member: NONE,
                        node: NONE,
                    });
                }
                push(targs, binders);
            }
            TyKind::Tuple(list) => push(list, binders),
            TyKind::Function { params, result, .. } => {
                stack.push((result, binders + 1));
                let params = types.list(params).iter().rev();
                stack.extend(params.map(|&t| (t, binders + 1)));
            }
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                stack.push((elem, binders))
            }
            TyKind::Pointer { pointee: inner, .. }
            | TyKind::Reference {
                referent: inner, ..
            } => stack.push((inner, binders)),
            _ => {}
        }
    }
    found
}

impl Cx<'_> {
    /// The canonical type of `kind`, or a local shape when a child is
    /// local.
    fn make(&mut self, lower: &mut Lower<'_>, shape: Shape) -> T {
        let canon = |t: T| t.as_canon();
        let kind = match shape {
            Shape::Array(elem, len) => canon(elem).map(|elem| TyKind::array(elem, len)),
            Shape::Slice(elem) => canon(elem).map(TyKind::Slice),
            Shape::Pattern(base, pat) => canon(base).map(|base| TyKind::Pattern { base, pat }),
            Shape::Pointer(mutable, pointee) => {
                canon(pointee).map(|pointee| TyKind::Pointer { mutable, pointee })
            }
            Shape::Reference(mutable, region, referent) => {
                canon(referent).map(|referent| TyKind::Reference {
                    mutable,
                    region,
                    referent,
                })
            }
            Shape::ArrayN(elem, len) => canon(elem)
                .zip(canon(len))
                .map(|(elem, len)| TyKind::ArrayN { elem, len }),
            Shape::Var(_)
            | Shape::Tuple(..)
            | Shape::Function { .. }
            | Shape::Adt { .. }
            | Shape::FnItem { .. }
            | Shape::Opaque { .. }
            | Shape::Closure { .. }
            | Shape::Dynamic { .. }
            | Shape::Len(_) => {
                unreachable!("lists are made by make_list")
            }
        };
        match kind {
            Some(kind) => T::canon(self.normal_first(lower, kind)),
            None => lower
                .infer
                .as_mut()
                .expect("local children come from a body")
                .shape(shape),
        }
    }

    /// Interns canonical `kind`; in a [`Firsts`] lowering, its normal form
    /// (its parts' normal forms) first when it differs (the reference's
    /// declaration order: `(fn(<u8 as A>::Out), u8)` interns `fn(u8)`
    /// before `fn(<u8 as A>::Out)` and `(fn(u8), u8)` before the written
    /// tuple, `d2`, `w1`–`w3`). So does a signature whose probe normalized
    /// every part (`fn f(i: W<<u8 as A>::I>)` interns `W<u32>` first;
    /// `listing-rows/wrapper.txt`).
    fn normal_first(&mut self, lower: &mut Lower<'_>, kind: TyKind) -> TyId {
        let probed = lower.firsts.is_none() && lower.probe.as_ref().is_some_and(|p| !p.per_node);
        let parts = match (lower.firsts.is_some() || probed, kind) {
            (false, _) => Vec::new(),
            (_, TyKind::Tuple(items)) => self.out.types.list(items).to_vec(),
            (_, TyKind::Adt { targs, .. }) => self.out.types.list(targs).to_vec(),
            (_, TyKind::Function { params, result, .. }) => {
                let mut parts = self.out.types.list(params).to_vec();
                parts.push(result);
                parts
            }
            (
                _,
                TyKind::Array { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::ArrayN { elem, .. }
                | TyKind::Pattern { base: elem, .. },
            ) => vec![elem],
            (
                _,
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                },
            ) => vec![inner],
            _ => Vec::new(),
        };
        if !parts.iter().any(|&t| self.out.types.has_projections(t)) {
            return self.out.types.intern(kind);
        }
        let normals: Vec<TyId> = match &lower.probe {
            Some(p) if probed => {
                let types = &self.out.types;
                let known = |&t: &TyId| match types.has_projections(t) {
                    true => p.normal_of(t),
                    false => Some(t),
                };
                match parts.iter().map(known).collect() {
                    Some(normals) => normals,
                    None => return self.out.types.intern(kind),
                }
            }
            _ => parts.iter().map(|&t| self.first_normal(lower, t)).collect(),
        };
        let normal = (normals != parts).then(|| {
            let kind = match kind {
                TyKind::Tuple(_) => TyKind::Tuple(self.out.types.intern_list(&normals)),
                TyKind::Adt { def, args, .. } => TyKind::Adt {
                    def,
                    args,
                    targs: self.out.types.intern_list(&normals),
                },
                TyKind::Function {
                    binders,
                    is_unsafe,
                    c_abi,
                    ..
                } => {
                    let (result, params) = normals.split_last().expect("the result");
                    TyKind::Function {
                        binders,
                        is_unsafe,
                        c_abi,
                        params: self.out.types.intern_list(params),
                        result: *result,
                    }
                }
                TyKind::Array {
                    elem: _,
                    len_lo,
                    len_hi,
                } => TyKind::Array {
                    elem: normals[0],
                    len_lo,
                    len_hi,
                },
                TyKind::Slice(_) => TyKind::Slice(normals[0]),
                TyKind::Pattern { pat, .. } => TyKind::Pattern {
                    base: normals[0],
                    pat,
                },
                TyKind::ArrayN { len, .. } => TyKind::ArrayN {
                    elem: normals[0],
                    len,
                },
                TyKind::Pointer { mutable, .. } => TyKind::Pointer {
                    mutable,
                    pointee: normals[0],
                },
                TyKind::Reference {
                    mutable, region, ..
                } => TyKind::Reference {
                    mutable,
                    region,
                    referent: normals[0],
                },
                kind => kind,
            };
            self.out.types.intern(kind)
        });
        let ty = self.out.types.intern(kind);
        // A part left to the declaration's nodes leaves the whole to them
        // (`type F<T> = <W<<W<T> as A>::Out> as A>::Out`'s `W<..>` node
        // is `W<T>`).
        if let Some(f) = lower.firsts.as_mut()
            && parts
                .iter()
                .all(|t| f.normals.contains_key(t) || !self.out.types.has_projections(*t))
        {
            f.normals.insert(ty, normal.unwrap_or(ty));
        }
        if probed && let Some(p) = lower.probe.as_mut() {
            p.set_normal(ty, normal.unwrap_or(ty));
        }
        ty
    }

    /// The normal form of part `t` of a [`Firsts`] lowering, memoized; a
    /// part normalized without readiness is left to the declaration's
    /// nodes (after lowering).
    fn first_normal(&mut self, lower: &mut Lower<'_>, t: TyId) -> TyId {
        let Some(f) = lower.firsts.as_ref() else {
            return t;
        };
        if !self.out.types.has_projections(t) {
            return t;
        }
        if let Some(&n) = f.normals.get(&t) {
            return n;
        }
        // An alias's projection node its declaration probe normalized
        // ([`super::sigprobe`], projection).
        if let Some(n) = lower.probe.as_ref().and_then(|p| p.normal_of(t)) {
            if let Some(f) = lower.firsts.as_mut() {
                f.normals.insert(t, n);
            }
            return n;
        }
        if !f.ready(&self.out.types, t) {
            return t;
        }
        let imp = f.imp;
        let n = self.member_normal(t, imp, true);
        if let Some(f) = lower.firsts.as_mut() {
            f.normals.insert(t, n);
        }
        n
    }

    fn make_tuple(&mut self, lower: &mut Lower<'_>, items: &[T]) -> T {
        if items.iter().all(|t| t.as_canon().is_some()) {
            let items: Vec<TyId> = items.iter().map(|t| t.0).collect();
            if lower.firsts.is_some() {
                let list = self.out.types.intern_list(&items);
                return T::canon(self.normal_first(lower, TyKind::Tuple(list)));
            }
            self.probe_tuple(lower, &items);
            return T::canon(self.out.types.tuple(&items));
        }
        lower.infer.as_mut().expect("a body").tuple(items)
    }

    fn make_function(
        &mut self,
        lower: &mut Lower<'_>,
        binders: u32,
        params: &[T],
        result: T,
        (is_unsafe, c_abi): (bool, ty::Conv),
    ) -> T {
        if params.iter().all(|t| t.as_canon().is_some()) && result.as_canon().is_some() {
            let params: Vec<TyId> = params.iter().map(|t| t.0).collect();
            if lower.firsts.is_some() {
                let params = self.out.types.intern_list(&params);
                let binders = binders as u16;
                let kind = TyKind::Function {
                    binders,
                    is_unsafe,
                    c_abi,
                    params,
                    result: result.0,
                };
                return T::canon(self.normal_first(lower, kind));
            }
            return T::canon(
                self.out
                    .types
                    .function_abi(binders, &params, result.0, is_unsafe, c_abi),
            );
        }
        lower
            .infer
            .as_mut()
            .expect("a body")
            .function_abi(binders, params, result, is_unsafe, c_abi)
    }

    /// Lowers the type syntax at `node`.
    pub fn lower(&mut self, lower: &mut Lower<'_>, node: NodeId) -> TResult<T> {
        if self.semantics && !self.annotation_regions.unlisted.is_empty() {
            self.list_annotation(super::node_key(lower.file, node.index()));
        }
        // A qualified type's `Self` is probed after the qualified type
        // ([`super::sigprobe`]).
        let is_qualified = matches!(
            self.k.files[lower.file as usize].ast.node(node).kind,
            Kind::Qualified { .. }
        );
        let qualified = lower.probe.is_some() && is_qualified;
        if qualified {
            lower.held = lower.probe.take();
            self.hold_innermost(lower, node);
        }
        self.aliases.depth += 1;
        let written = lower.as_written.as_ref().map(|w| w.counts);
        let t = self.lower_node(lower, node);
        self.aliases.depth -= 1;
        if let (Some(before), Ok(t)) = (written, &t) {
            self.keep_written(lower, node, *t, before);
        }
        if qualified {
            lower.probe = lower.held.take();
            if t.is_ok() {
                self.probe_qualified_selfs(lower, node);
            }
        } else if is_qualified
            && lower.held.is_some()
            && let Ok(t) = t
            && let Some(c) = t.as_canon()
        {
            self.probe_innermost(lower, node, c);
        }
        if lower.probe.is_some()
            && let Ok(t) = t
            && let Some(c) = t.as_canon()
            && matches!(self.out.types.kind(c), TyKind::Projection { .. })
        {
            self.probe_projection(lower, node, c);
        }
        // A declaration's projection normalizes as it lowers, before its
        // enclosing types ([`Cx::normal_first`]).
        if lower.firsts.is_some()
            && let Ok(t) = t
            && let Some(c) = t.as_canon()
            && matches!(self.out.types.kind(c), TyKind::Projection { .. })
        {
            self.first_normal(lower, c);
        }
        t
    }

    fn lower_node(&mut self, lower: &mut Lower<'_>, node: NodeId) -> TResult<T> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        let object_default = lower.object_default.take();
        let t = match ast.node(node).kind {
            Kind::Name | Kind::Path { .. } if self.names_trait(file, node) => {
                self.lower_bare_object(lower, node, object_default)?
            }
            Kind::Name | Kind::Path { .. } => self.lower_path(lower, node)?,
            Kind::Qualified { .. } => self.lower_qualified_type(lower, node)?,
            Kind::Group(inner) => {
                lower.object_default = object_default;
                self.lower(lower, inner)?
            }
            Kind::NeverType => {
                if lower.result != Some(node) && !self.allows_never(file, node) {
                    return Err(self.error(file, node, NEVER_POSITION));
                }
                T::canon(ty::NEVER)
            }
            Kind::InferType => match lower.mode {
                Mode::Body => lower
                    .infer
                    .as_mut()
                    .expect("a body")
                    .new_var(super::infer::VarKind::General),
                _ => return Err(self.error(file, node, PLACEHOLDER)),
            },
            Kind::Type { flavor, children } => {
                let children: Vec<u32> = ast.list(children).to_vec();
                self.lower_flavor(lower, node, flavor, &children)?
            }
            Kind::FunctionType(id) => {
                let fn_ty = *ast.fn_type(id);
                self.lower_fn_type(lower, node, fn_ty)?
            }
            Kind::TraitType {
                is_impl: false,
                bounds,
            } => {
                self.object_defaults(file, node, bounds)?;
                self.lower_dynamic(lower, node, bounds, object_default)?
            }
            // A result's `impl` type has at most one `use<..>` bound,
            // checked first (the reference: before its trait bound
            // requirement).
            Kind::TraitType {
                is_impl: true,
                bounds,
            } if ast.impl_param(node).is_none()
                && let Some(second) = ast
                    .list(bounds)
                    .iter()
                    .map(|&raw| NodeId::from_index(raw))
                    .filter(|&b| matches!(ast.node(b).kind, Kind::PreciseCapture(_)))
                    .nth(1) =>
            {
                return Err(self.error(file, second, super::opaque::MULTIPLE_CAPTURES));
            }
            // An `impl` type names a trait
            // (`anonymous-inputs/lifetime-only`: `impl 'a`).
            Kind::TraitType {
                is_impl: true,
                bounds,
            } if self.lifetimes_only(file, bounds) => {
                return Err(self.error(file, node, IMPL_BOUND));
            }
            // A result's `impl` type is an opaque type ([`super::opaque`]).
            Kind::TraitType {
                is_impl: true,
                bounds,
            } if ast.impl_param(node).is_none() => self.lower_opaque(lower, node, bounds)?,
            // An argument-position `impl` type is its function's synthetic
            // parameter (`crate::names::apit`).
            Kind::TraitType { is_impl: true, .. } if let Some(generic) = ast.impl_param(node) => {
                let term = self
                    .def_at
                    .get(&crate::names::node_key(file, generic.index()))
                    .and_then(|def| self.out.param_terms.get(def));
                match term {
                    Some(&term) => T::canon(term),
                    None => return Err(self.error(file, node, UNSUPPORTED)),
                }
            }
            _ => return Err(self.error(file, node, UNSUPPORTED)),
        };
        lower.nodes.push((node.index(), t));
        Ok(t)
    }

    /// Rejects a `dyn` type whose trait bound omits a parameter with a
    /// default that names the trait's `Self` (the rest of trait objects
    /// is object typing).
    fn object_defaults(&mut self, file: u32, node: NodeId, bounds: ListId) -> TResult<()> {
        let bounds: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
        for raw in bounds {
            let bound = NodeId::from_index(raw);
            let Some(def) = self.user_trait_of(file, bound) else {
                continue;
            };
            let Kind::Bound { value, .. } = self.k.files[file as usize].ast.node(bound).kind else {
                continue;
            };
            let written = self
                .path_args(file, value)
                .into_iter()
                .filter(|&arg| !self.is_lifetime(file, arg) && !self.is_constraint(file, arg))
                .count();
            let params: Vec<super::generics::ParamDecl> = self.params_of(def).to_vec();
            let Some((first, own)) = params.split_first() else {
                continue;
            };
            let TyKind::Param { index, .. } = self.out.types.kind(first.term) else {
                continue;
            };
            for param in own.iter().skip(written) {
                if param.default == NONE || param.is_const() {
                    continue;
                }
                let template = self.param_default(def, param)?;
                if super::adt::mentions_param(&self.out.types, template, index) {
                    return Err(self.error(file, node, OBJECT_SELF_DEFAULT));
                }
            }
        }
        Ok(())
    }

    /// Whether path `node` is the bare keyword `Self`.
    fn is_self_keyword(&self, file: u32, node: NodeId) -> bool {
        let span = self.span(file, node);
        self.k.files[file as usize]
            .text
            .get(span.lo as usize..span.hi as usize)
            == Some("Self")
    }

    fn lower_path(&mut self, lower: &mut Lower<'_>, node: NodeId) -> TResult<T> {
        let file = lower.file;
        if let Some(segment) = self.paren_segment(file, node) {
            return Err(self.error(file, segment, PAREN_ARGS));
        }
        let Some(def) = self.reference(file, node, Ns::Type) else {
            // A type-relative `Self::Item`.
            let key = crate::names::node_key(file, node.index());
            if let Some(&base) = self
                .self_paths
                .get(&key)
                .or_else(|| self.param_paths.get(&key))
            {
                return self.lower_shorthand(lower, node, base);
            }
            // An aggregate's `S::A` (the inherent associated types).
            if let Some(&(base, module)) = self.type_paths.get(&key)
                && let Some(t) = self.inherent_type_path(lower, node, base, module)?
            {
                return Ok(t);
            }
            return Err(self.error(file, node, UNSUPPORTED));
        };
        match self.k.defs[def as usize].kind {
            // A builtin type takes no arguments (rustc's E0109; the
            // reference's lifetime count, `u32<i32>`).
            DefKind::Primitive if !self.path_args(file, node).is_empty() => {
                Err(self.error(file, node, LIFETIME_COUNT))
            }
            DefKind::Primitive => Ok(T::canon(self.out.def_ty[def as usize])),
            DefKind::Generic => match self.out.param_terms.get(&def) {
                Some(&term) if !self.path_args(file, node).is_empty() => {
                    let _ = term;
                    Err(self.error(file, node, UNSUPPORTED))
                }
                Some(&term) => Ok(T::canon(term)),
                None => Err(self.error(file, node, UNSUPPORTED)),
            },
            // `Trait::Item` names no implementation.
            DefKind::Alias if self.out.traits.assoc_of.contains_key(&def) => {
                Err(self.error(file, node, super::assoc::SHORTHAND))
            }
            DefKind::Alias => {
                let declared = self.alias_target(def)?;
                let template = declared;
                let written = self.path_args(file, node);
                let args = self.lifetime_args(lower, node, def)?;
                if self.params_of(def).is_empty() {
                    let template = match args.is_empty() {
                        true => template,
                        false => self.out.types.substitute(template, &args),
                    };
                    // Its target's projections are written here, as a
                    // generic alias's are (`type P = <NC as A>::Out` under
                    // `impl<T: Copy> A for T` was accepted at `let x: P`,
                    // `fn g(x: P)` and `struct H { f: P }`).
                    if lower.nominal.is_some() && self.out.types.has_projections(template) {
                        self.projection_uses_at(lower, node, template);
                    }
                    self.alias_uses(lower, template);
                    // A closed projection target normalizes in a body
                    // annotation as a generic alias's does (`type O =
                    // <u8 as A>::Out; let x: O`, `inspection/mixed`).
                    let target = (template, template == declared);
                    if let Some(t) =
                        self.body_alias_projection(lower, file, node, target, Some(&args))
                    {
                        return Ok(t);
                    }
                    return Ok(T::canon(template));
                }
                lower.containers = self.container_defaults(def).map(|c| {
                    c.iter()
                        .map(|d| {
                            d.map(|r| match r.as_bound() {
                                Some((super::object::CONTAINER_DEPTH, k))
                                    if (k as usize) < args.len() =>
                                {
                                    args[k as usize]
                                }
                                _ => r,
                            })
                        })
                        .collect()
                });
                let saved_regions = lower.path_regions.replace(args);
                lower.path_lifetimes = Some((node, def));
                let targs_res = self.type_args(lower, node, &written, def, Omitted::Default);
                let args = lower.path_regions.take().unwrap_or_default();
                lower.path_regions = saved_regions;
                let targs = targs_res?;
                let mark = lower
                    .infer
                    .as_ref()
                    .map_or(0, |infer| infer.projections.len());
                // Closed arguments substitute at once (`P<'_, u8>` interns
                // no `(T, &'1 u8)`), else the lifetimes first.
                let t = match args.is_empty() {
                    true => {
                        let first = lower
                            .infer
                            .as_ref()
                            .map_or(0, |infer| infer.projections.len() as u32);
                        let t = self.substitute_local(lower, template, &targs);
                        // An open target whose projections name a fn
                        // pointer's own regions is proved at the path too,
                        // in quantified proofs (`ambient-
                        // reference-binder`: `F<_>` for `type F<T> =
                        // for<'a> fn(<W<T> as A<'a>>::Out)`).
                        let end = lower
                            .infer
                            .as_ref()
                            .map_or(0, |infer| infer.projections.len() as u32);
                        let types = &self.out.types;
                        let binds = lower.infer.as_ref().is_some_and(|infer| {
                            infer.projections[first as usize..end as usize]
                                .iter()
                                .any(|p| {
                                    types.list(p.args).iter().any(|&raw| {
                                        Region::from_raw(raw)
                                            .as_bound()
                                            .is_some_and(|(d, _)| d < p.pointers)
                                    })
                                })
                        });
                        if self.semantics && lower.mode == Mode::Body && binds {
                            lower.alias_sites.push(AliasSite {
                                node: node.index(),
                                original: NONE,
                                projections: (first, end),
                                ty: t,
                                single: false,
                                written: false,
                                retained: false,
                                lifetimes: List::EMPTY,
                            });
                        }
                        t
                    }
                    false if targs.iter().all(|t| t.as_canon().is_some()) => {
                        let types: Vec<TyId> = targs.iter().map(|t| t.0).collect();
                        T::canon(self.out.types.subst(
                            template,
                            ty::Subst {
                                regions: Some(&args),
                                types: &types,
                            },
                        ))
                    }
                    false => {
                        let template = self.out.types.substitute(template, &args);
                        let first = lower
                            .infer
                            .as_ref()
                            .map_or(0, |infer| infer.projections.len() as u32);
                        let t = self.substitute_local(lower, template, &targs);
                        // The semantic view proves an open target's
                        // projections over body regions or the function's
                        // lifetimes at the path, as the body types it
                        // (`P<'_, _>`, `unique-reference-reborrow`; `P<'a,
                        // _>`'s first proof opens `'a`).
                        let end = lower
                            .infer
                            .as_ref()
                            .map_or(0, |infer| infer.projections.len() as u32);
                        let regions = super::semantic::has_region_vars(&self.out.types, template)
                            || args.iter().any(|r| r.as_bound().is_some());
                        if self.semantics && lower.mode == Mode::Body && end > first && regions {
                            lower.alias_sites.push(AliasSite {
                                node: node.index(),
                                original: NONE,
                                projections: (first, end),
                                ty: t,
                                single: false,
                                written: false,
                                retained: false,
                                lifetimes: List::EMPTY,
                            });
                        }
                        t
                    }
                };
                // A body annotation's projections through the alias report
                // here when no impl can normalize them
                // (`output-cannot-select-header`).
                if let Some(infer) = lower.infer.as_mut() {
                    for p in infer.projections.iter_mut().skip(mark) {
                        p.site = node.index();
                    }
                }
                // Its target's projections are written here.
                if lower.nominal.is_some()
                    && self.out.types.has_projections(template)
                    && let Some(c) = t.as_canon()
                {
                    self.projection_uses_at(lower, node, c);
                }
                if let Some(c) = t.as_canon() {
                    self.alias_uses(lower, c);
                }
                if let Some(c) = t.as_canon()
                    && let Some(t) =
                        self.body_alias_projection(lower, file, node, (c, c == template), None)
                {
                    return Ok(t);
                }
                Ok(t)
            }
            // An aggregate's `Self` in its own definition (`next: *const
            // Self`, `Wrap<U, Self>`): the aggregate over its own
            // parameters, its lifetimes the item frame's.
            DefKind::Struct | DefKind::Enum
                if self.out.def_ty[def as usize] != NONE && self.is_self_keyword(file, node) =>
            {
                let depth = lower.item_depth();
                let count = self.out.generics_of(def).0.len() as u32;
                let targs = self.identity_targs(def);
                if count == 0 && targs == List::EMPTY {
                    return Ok(T::canon(self.out.def_ty[def as usize]));
                }
                let regions: Vec<u32> = (0..count).map(|i| Region::bound(depth, i).raw()).collect();
                let args = self.out.types.intern_list(&regions);
                Ok(T::canon(self.out.types.intern(TyKind::Adt {
                    def,
                    args,
                    targs,
                })))
            }
            DefKind::Struct | DefKind::Enum if self.out.def_ty[def as usize] != NONE => {
                let written = self.path_args(file, node);
                let queried = lower.queried.len();
                // The type arguments first: their lifetimes take a
                // signature binder's indices before the path's own
                // (`W<'a, &'b u8>` numbers `'b` first:
                // `declaration-nominal-conditional-lifetime`).
                let saved_regions = lower.path_regions.take();
                let targs_res = match self.params_of(def).is_empty() {
                    true => Ok(Vec::new()),
                    false => {
                        lower.containers = self.container_defaults(def);
                        lower.path_lifetimes = Some((node, def));
                        self.type_args(lower, node, &written, def, Omitted::Default)
                    }
                };
                let own_regions = lower.path_regions.take();
                lower.path_regions = saved_regions;
                let mut targs = targs_res?;
                let args = match own_regions {
                    Some(args) => args,
                    None => self.lifetime_args(lower, node, def)?,
                };
                if !lower.container_fixups.is_empty() {
                    self.fill_container_defaults(lower, &mut targs, &args);
                }
                if args.is_empty() && targs.is_empty() {
                    return Ok(T::canon(self.out.def_ty[def as usize]));
                }
                // A signature's aggregate arguments meet the aggregate's
                // bounds once the function's assumptions are known.
                let binders = lower.use_binders();
                let known = targs.iter().all(|t| t.as_canon().is_some());
                let open = !known
                    && lower.nominal.is_some()
                    && (!self.out.traits.preds_of(def).is_empty()
                        || self.callables.contains_key(&def));
                if let Some(pending) = &mut lower.nominal
                    && !targs.is_empty()
                    && known
                {
                    pending.push(NominalUse {
                        def,
                        targs: targs.iter().map(|t| t.0).collect(),
                        regions: args.clone(),
                        binders,
                        projection: NONE,
                        member: NONE,
                        node: node.index(),
                    });
                }
                let raws: Vec<u32> = args.iter().map(|r| r.raw()).collect();
                let args = self.out.types.intern_list(&raws);
                let adt = self.make_adt(lower, def, args, &targs);
                // Its rigid projections are queried again at its path.
                if lower.queried.len() > queried {
                    self.aggregate_query(lower, node, queried);
                }
                if open && let Ok(t) = adt {
                    lower.open_uses.push(OpenUse { node, binders, t });
                }
                adt
            }
            // An impl header's `Self` in its trait reference is its
            // lowered target (`impl PartialEq<&Self> for CStr`).
            DefKind::SelfType
                if lower.frames.len() == 1
                    && lower.impl_self.is_some_and(|(own, _)| own == def) =>
            {
                Ok(T::canon(lower.impl_self.expect("checked").1))
            }
            // A Drop impl's `Self`: its target over the method binder's
            // first indices.
            DefKind::SelfType if !lower.frames.is_empty() => {
                // Under a canonical quantifier the header frame sits one
                // binder further out (as [`Cx::region_at`]'s frames).
                match self.drop_self_type(lower.item_depth(), def) {
                    Some(t) => Ok(T::canon(t)),
                    None => Err(self.error(file, node, UNSUPPORTED)),
                }
            }
            // An extern type: its own nominal type.
            DefKind::ForeignType => Ok(T::canon(self.out.types.intern(TyKind::Foreign { def }))),
            _ => Err(self.error(file, node, UNSUPPORTED)),
        }
    }

    /// An aggregate type with region arguments `args` and type
    /// arguments `targs`, local when an argument is.
    pub fn make_adt(
        &mut self,
        lower: &mut Lower<'_>,
        def: u32,
        args: ty::List,
        targs: &[T],
    ) -> TResult<T> {
        if targs.iter().all(|t| t.as_canon().is_some()) {
            let items: Vec<TyId> = targs.iter().map(|t| t.0).collect();
            let targs = self.out.types.intern_list(&items);
            return Ok(T::canon(
                self.normal_first(lower, TyKind::Adt { def, args, targs }),
            ));
        }
        let infer = lower
            .infer
            .as_mut()
            .expect("local arguments come from a body");
        Ok(infer.adt(def, args, targs))
    }

    /// The type an alias or aggregate prefix of a value path `A::<..>::V`
    /// denotes, or an alias that is a struct's own path `A::<..>`: the
    /// arguments of its segment, `back` from the last, omitted ones
    /// inferred.
    pub(super) fn alias_prefix(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        (alias, back): (u32, usize),
    ) -> TResult<T> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        let Kind::Path { segments, .. } = ast.node(node).kind else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        let segments = ast.list(segments);
        let own = segments.len().checked_sub(back);
        let written: Vec<NodeId> = match own {
            Some(at) => match ast.node(NodeId::from_index(segments[at])).kind {
                Kind::Applied { args, .. } => ast
                    .list(args)
                    .iter()
                    .map(|&raw| NodeId::from_index(raw))
                    .collect(),
                _ => Vec::new(),
            },
            None => Vec::new(),
        };
        let template = match self.k.defs[alias as usize].kind {
            DefKind::Alias => self.alias_target(alias)?,
            _ => self.identity_type(alias),
        };
        // A lifetime-only aggregate's identity carries its lifetimes too,
        // so the prefix's regions are the use's (`W::f` as `<W>::f`).
        let count = self.out.generics_of(alias).0.len() as u32;
        let template = match self.out.types.kind(template) {
            TyKind::Adt { def, args, targs } if count > 0 && args == ty::List::EMPTY => {
                let identity: Vec<u32> = (0..count).map(|i| Region::bound(0, i).raw()).collect();
                let args = self.out.types.intern_list(&identity);
                self.out.types.intern(TyKind::Adt { def, args, targs })
            }
            _ => template,
        };
        let segment = own.map(|at| segments[at]);
        let typed = !self.params_of(alias).is_empty();
        // An alias takes exactly its own parameters
        // (`alias-unexpected-argument`).
        if !typed
            && self.k.defs[alias as usize].kind == DefKind::Alias
            && !self.positional_args(file, &written).is_empty()
        {
            return Err(self.error(file, node, super::generics::VALUE_COUNT));
        }
        // The semantic view lowers a typed prefix's written types before its
        // elided lifetimes (`S::<&u8>::f`'s `&'1 u8`, then `S<'2, &'1 u8>`).
        let early = match self.semantics && typed {
            true => Some(self.type_args(lower, node, &written, alias, Omitted::Infer)?),
            false => None,
        };
        let fresh = lower.fresh.len();
        let args = self.lifetime_args_of(lower, node, alias, written.clone())?;
        // The semantic view's elided prefix lifetimes are the prefix
        // segment's (`qualified-existential-captures`: `S::get`).
        if self.semantics
            && let Some(segment) = segment
        {
            for entry in &mut lower.fresh[fresh..] {
                entry.0 = segment;
            }
        }
        if !typed {
            self.ready_prefix_owner(alias)?;
            let ty = match args.is_empty() {
                true => template,
                false => self.out.types.substitute(template, &args),
            };
            let settled = self.body_alias_projection(lower, file, node, (ty, true), None);
            return Ok(settled.unwrap_or(T::canon(ty)));
        }
        let targs = match early {
            Some(targs) => targs,
            None => self.type_args(lower, node, &written, alias, Omitted::Infer)?,
        };
        self.ready_prefix_owner(alias)?;
        // Known arguments substitute with the lifetimes at once (the
        // semantic view interns `S<'1, u8>` alone).
        if self.semantics && !args.is_empty() && targs.iter().all(|t| t.as_canon().is_some()) {
            let types: Vec<TyId> = targs.iter().map(|t| t.0).collect();
            return Ok(T::canon(self.out.types.subst(
                template,
                ty::Subst {
                    regions: Some(&args),
                    types: &types,
                },
            )));
        }
        let template = match args.is_empty() {
            true => template,
            false => self.out.types.substitute(template, &args),
        };
        Ok(self.substitute_local(lower, template, &targs))
    }

    /// The lifetime arguments written on a type-relative value path's
    /// prefix segment naming aggregate `base` (none written: `None`) and
    /// its type arguments, omitted ones inferred: the semantic view's
    /// inherent member path makes the elided lifetimes after its item
    /// (`Body::deferred_prefix`).
    pub(super) fn prefix_targs(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        base: u32,
    ) -> TResult<(Option<Vec<Region>>, Vec<T>)> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        let Kind::Path { segments, .. } = ast.node(node).kind else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        let segments = ast.list(segments);
        let written: Vec<NodeId> = match segments
            .len()
            .checked_sub(2)
            .map(|at| ast.node(NodeId::from_index(segments[at])).kind)
        {
            Some(Kind::Applied { args, .. }) => ast
                .list(args)
                .iter()
                .map(|&raw| NodeId::from_index(raw))
                .collect(),
            _ => Vec::new(),
        };
        let lifetimes = match written.iter().any(|&arg| self.is_lifetime(file, arg)) {
            true => Some(self.lifetime_args_of(lower, node, base, written.clone())?),
            false => None,
        };
        let targs = self.type_args(lower, node, &written, base, Omitted::Infer)?;
        self.ready_prefix_owner(base)?;
        Ok((lifetimes, targs))
    }

    /// Declares aggregate `alias`'s inherent impls when an early inherent
    /// member path's prefix names it ([`super::readiness::Readiness::prefix_owner`]).
    fn ready_prefix_owner(&mut self, alias: u32) -> TResult<()> {
        if self.ready.prefix_owner == Some(alias) {
            self.ready.prefix_owner = None;
            self.ready_inherent(alias)?;
        }
        Ok(())
    }

    /// The lifetime arguments of a type path naming generic `def`: its
    /// last segment's, each region of the use, or elided ones (an empty
    /// list elides too).
    pub(super) fn lifetime_args(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        def: u32,
    ) -> TResult<Vec<Region>> {
        let written = self.path_args(lower.file, node);
        self.lifetime_args_of(lower, node, def, written)
    }

    /// [`Self::lifetime_args`] of the arguments `written` on the segment
    /// naming `def` (a value path's prefix segment).
    fn lifetime_args_of(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        def: u32,
        written: Vec<NodeId>,
    ) -> TResult<Vec<Region>> {
        let count = self.out.generics_of(def).0.len();
        let typed = !self.params_of(def).is_empty();
        // A published library type without parameters takes no type
        // arguments (`AtomicU32<u8>`: the reference's arity error).
        let file = lower.file;
        if !typed
            && count == 0
            && self
                .k
                .defs
                .get(def as usize)
                .is_some_and(|d| d.file == NONE)
            && !written.is_empty()
            && !written.iter().any(|&arg| self.is_lifetime(file, arg))
        {
            return Err(self.error(file, node, super::generics::EXTRA));
        }
        // An alias projecting only under fn pointers proves it under their
        // binder, its `'_` elided at itself (`alias-callable`).
        let target = match self.k.defs.get(def as usize).map(|d| d.kind) {
            Some(DefKind::Alias) if self.semantics => self.out.def_ty[def as usize],
            _ => NONE,
        };
        let types = &self.out.types;
        let pointed = target != NONE
            && types.has_projections(target)
            && !types.projected_outside_pointers(target);
        self.lifetime_written(lower, node, count, typed, written, !pointed)
    }

    /// The `count` lifetime arguments family member segment `segment`
    /// writes in `written` (an empty list elides them).
    pub(super) fn family_lifetimes(
        &mut self,
        lower: &mut Lower<'_>,
        segment: NodeId,
        count: usize,
        written: Vec<NodeId>,
    ) -> TResult<Vec<Region>> {
        self.lifetime_written(lower, segment, count, true, written, false)
    }

    /// The `count` lifetime arguments of a trait path.
    pub(super) fn lifetime_list(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        count: usize,
    ) -> TResult<Vec<Region>> {
        let written = self.path_args(lower.file, node);
        self.lifetime_written(lower, node, count, true, written, false)
    }

    fn lifetime_written(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        count: usize,
        typed: bool,
        mut written: Vec<NodeId>,
        type_path: bool,
    ) -> TResult<Vec<Region>> {
        let file = lower.file;
        // A body annotation's `'_` is elided at the path of its aggregate
        // or alias (`S<'_>`, `P<'_, _>`, `S<'_, u8>`), a trait path's or a
        // family member's at itself (`<W<u8> as A<'_>>`, `T::Out<'_>`).
        let at_path = type_path
            && lower.mode == Mode::Body
            && lower.frames.last().is_none_or(|f| f.declared)
            && written.iter().any(|&arg| {
                &self.k.files[file as usize].text[self.span(file, arg).range()] == "'_"
            });
        // With type or const parameters, the leading lifetimes are the
        // lifetime arguments.
        if typed {
            let lifetimes = written
                .iter()
                .take_while(|&&arg| self.is_lifetime(file, arg))
                .count();
            written.truncate(lifetimes);
        }
        let mut args = Vec::with_capacity(count);
        if written.is_empty() {
            for _ in 0..count {
                args.push(self.region(lower, node, None)?);
            }
            return Ok(args);
        }
        // Without type or const parameters every argument is a lifetime's:
        // their count is checked first (`S<u8, u8>` of a lifetime-free `S`).
        if !typed && written.len() != count {
            return Err(self.error(file, node, LIFETIME_COUNT));
        }
        for &arg in &written {
            if !self.is_lifetime(file, arg) {
                return Err(self.error(file, arg, LIFETIME_SYNTAX));
            }
        }
        if written.len() != count {
            return Err(self.error(file, node, LIFETIME_COUNT));
        }
        for arg in written {
            let at = match at_path
                && &self.k.files[file as usize].text[self.span(file, arg).range()] == "'_"
            {
                true => node,
                false => arg,
            };
            args.push(self.region(lower, at, Some(arg))?);
        }
        Ok(args)
    }

    /// The first segment of path `node` whose generic arguments are
    /// parenthesized (`S(u8)`, `Tr(u8)`), if any.
    pub(super) fn paren_segment(&self, file: u32, node: NodeId) -> Option<NodeId> {
        let ast = &self.k.files[file as usize].ast;
        let segments = match ast.node(node).kind {
            Kind::Path { segments, .. } => ast.list(segments),
            _ => return None,
        };
        segments
            .iter()
            .map(|&raw| NodeId::from_index(raw))
            .find(|&s| matches!(ast.node(s).kind, Kind::Applied { paren: true, .. }))
    }

    /// The generic arguments written on a path's last segment.
    pub(super) fn path_args(&self, file: u32, node: NodeId) -> Vec<NodeId> {
        let ast = &self.k.files[file as usize].ast;
        let Kind::Path { segments, .. } = ast.node(node).kind else {
            return Vec::new();
        };
        let Some(&last) = ast.list(segments).last() else {
            return Vec::new();
        };
        match ast.node(NodeId::from_index(last)).kind {
            Kind::Applied { args, .. } => ast
                .list(args)
                .iter()
                .map(|&raw| NodeId::from_index(raw))
                .collect(),
            _ => Vec::new(),
        }
    }

    fn lower_flavor(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        flavor: TyFlavor,
        children: &[u32],
    ) -> TResult<T> {
        let child = |at: usize| NodeId::from_index(children[at]);
        Ok(match flavor {
            TyFlavor::Tuple => {
                let mut items = Vec::with_capacity(children.len());
                for at in 0..children.len() {
                    items.push(self.lower(lower, child(at))?);
                }
                self.make_tuple(lower, &items)
            }
            TyFlavor::Slice => {
                let elem = self.lower(lower, child(0))?;
                self.make(lower, Shape::Slice(elem))
            }
            TyFlavor::Array => {
                let elem = self.lower(lower, child(0))?;
                // `[T; _]`: the length is inferred.
                if let Kind::Wildcard = self.k.files[lower.file as usize].ast.node(child(1)).kind {
                    let (Mode::Body, Some(infer)) = (lower.mode, lower.infer.as_mut()) else {
                        return Err(self.error(lower.file, child(1), PLACEHOLDER));
                    };
                    let len = infer.new_var(super::infer::VarKind::General);
                    return Ok(self.make(lower, Shape::ArrayN(elem, len)));
                }
                match self.array_term(lower.file, child(1), node)? {
                    Ok(len) => self.make(lower, Shape::Array(elem, len)),
                    Err(term) => self.make(lower, Shape::ArrayN(elem, T::canon(term))),
                }
            }
            TyFlavor::PointerConst | TyFlavor::PointerMut => {
                let pointee = self.lower(lower, child(0))?;
                let mutable = flavor == TyFlavor::PointerMut;
                self.make(lower, Shape::Pointer(mutable, pointee))
            }
            TyFlavor::NotNull => {
                let base = self.lower(lower, child(0))?;
                self.not_null(lower.file, child(0), base)?;
                self.make(lower, Shape::Pattern(base, super::ty::NOT_NULL))
            }
            TyFlavor::PatRange => {
                let base = self.lower(lower, child(0))?;
                let pat = self.range_pattern(lower.file, child(0), child(1), base)?;
                self.make(lower, Shape::Pattern(base, pat))
            }
            TyFlavor::Ref | TyFlavor::RefMut => {
                let (lifetime, referent) = match children.len() {
                    2 => (Some(child(0)), child(1)),
                    _ => (None, child(0)),
                };
                let region = self.region(lower, node, lifetime)?;
                // A body's elided reference leaves its object's lifetime
                // to inference on its own (`let x: &dyn V = &n;` calls
                // `impl dyn V`'s methods); one a function pointer type's
                // elision binds is its default (`fn(&dyn D) -> &dyn B`,
                // fork).
                lower.object_default = match (lifetime, lower.mode) {
                    (None, Mode::Body) if region.as_bound().is_none() => None,
                    _ => Some(region),
                };
                let referent = self.lower(lower, referent);
                lower.object_default = None;
                let referent = referent?;
                let mutable = flavor == TyFlavor::RefMut;
                self.make(lower, Shape::Reference(mutable, region, referent))
            }
        })
    }

    /// An array length: a literal length (`Ok`), or a `usize` const
    /// parameter term (`Err`), bare or alone in a block.
    pub fn array_term(
        &mut self,
        file: u32,
        node: NodeId,
        array: NodeId,
    ) -> TResult<Result<u64, TyId>> {
        let ast = &self.k.files[file as usize].ast;
        let mut inner = node;
        if let Kind::Block {
            stmts,
            tail: Some(tail),
            ..
        } = ast.node(inner).kind
            && ast.list(stmts).is_empty()
        {
            inner = tail;
        }
        if let Kind::Name | Kind::Path { .. } = ast.node(inner).kind
            && let Some(def) = self.reference(file, inner, Ns::Value)
            && let Some(&term) = self.out.param_terms.get(&def)
        {
            return match self.out.types.kind(term) {
                TyKind::ConstParam { ty, .. } if ty == ty::USIZE => Ok(Err(term)),
                _ => Err(self.error(file, array, super::generics::LENGTH_TYPE)),
            };
        }
        match self.array_length(file, node) {
            Ok(len) => Ok(Ok(len)),
            Err(error) if error.message == UNSUPPORTED => {
                let use_at = self.first_param_use_at(file, node);
                match use_at {
                    Some(at) => Err(self.error(file, at, super::generics::CONST_GENERIC)),
                    None => Err(error),
                }
            }
            Err(error) => Err(error),
        }
    }

    /// An array length: an unsuffixed or `usize` integer literal, possibly
    /// grouped (`[T; (3)]`).
    pub fn array_length(&mut self, file: u32, node: NodeId) -> TResult<u64> {
        let ast = &self.k.files[file as usize].ast;
        let mut node = node;
        while let Kind::Group(inner) = ast.node(node).kind {
            node = inner;
        }
        let Kind::Literal(lit) = ast.node(node).kind else {
            // A parameter-free constant expression (a named or an
            // associated constant; a call or block the constant machine
            // runs) is an anonymous constant.
            if self.first_param_use_at(file, node).is_none() {
                let term = self.anon_value(file, node, ty::USIZE)?;
                return Ok(self
                    .out
                    .types
                    .as_value(term)
                    .map_or(0, |(_, bits)| bits as u64));
            }
            return Err(self.error(file, node, UNSUPPORTED));
        };
        match *ast.literal(lit) {
            LitValue::Int(int) => {
                if int.ty.is_some_and(|ty| ty != crate::literal::IntTy::Usize) {
                    return Err(self.error(file, node, ARRAY_LENGTH));
                }
                u64::try_from(int.magnitude).map_err(|_| {
                    self.error(file, node, "integer literal is out of range for its type")
                })
            }
            _ => Err(self.error(file, node, ARRAY_LENGTH)),
        }
    }

    /// The region of a reference type with lifetime syntax `lifetime`.
    pub(super) fn region(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        lifetime: Option<NodeId>,
    ) -> TResult<Region> {
        let named = lifetime.map(|name| (self.span(lower.file, name), name));
        self.region_at(lower, node, named)
    }

    /// [`Self::region`] for lifetime text `span` whose reference is
    /// recorded at node `name` (a receiver records its lifetime at the
    /// receiver).
    fn region_at(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        lifetime: Option<(crate::lexer::Span, NodeId)>,
    ) -> TResult<Region> {
        let file = lower.file;
        let mut written = match lifetime {
            Some((span, name)) => match &self.k.files[file as usize].text[span.range()] {
                "'static" => Some(Name::Static),
                "'_" => None,
                _ => match self.reference(file, name, Ns::Lifetime) {
                    Some(def) => Some(Name::Written(def)),
                    None => return Err(self.error(file, name, UNSUPPORTED)),
                },
            },
            None => None,
        };
        let depth = lower.frames.len();
        let quantified = match written {
            Some(Name::Written(def)) => lower.quantified(def),
            _ => None,
        };
        let sugar = lower.sugar.as_mut().filter(|s| s.depth == depth);
        // Neither a parenthesized signature's lifetimes nor those of a
        // binder in the input are the enclosing signature's to elide.
        let own = sugar.is_none() && quantified.is_none_or(|(_, _, opened)| opened < depth);
        if let Some(sugar) = sugar {
            match written {
                // (Nor is a binder's inside one of its inputs its own.)
                Some(name) if !sugar.output => {
                    if quantified.is_none_or(|(_, level, _)| level >= sugar.levels) {
                        sugar.names(name);
                    }
                }
                Some(_) => {}
                // A callable bound's elided input lifetime is its binder's.
                None => match sugar.elided() {
                    Some(Name::Elided(index)) => return Ok(sugar.region(index)),
                    Some(name) => written = Some(name),
                    None => return Err(self.error(file, node, OUTPUT_LIFETIME)),
                },
            }
        }
        let named = match written {
            None | Some(Name::Elided(_)) => None,
            Some(Name::Static) => Some(RegionAt::Static),
            Some(Name::Written(def)) => {
                let found = (lower.frames.iter())
                    .rposition(|frame| frame.lifetimes.iter().any(|&(d, _)| d == def));
                match (lower.quantified(def), found) {
                    (Some(_), _) => Some(RegionAt::Quantified(def)),
                    (None, Some(at)) => {
                        Some(RegionAt::Bound(at as u32, lower.frames[at].number(def)))
                    }
                    (None, None) => {
                        let name = lifetime.map_or(node, |(_, name)| name);
                        return Err(self.error(file, name, UNSUPPORTED));
                    }
                }
            }
        };
        let at = match named {
            Some(at) => at,
            None => match lower.frames.last_mut() {
                // A body annotation's elided lifetime is a fresh region.
                Some(frame) if frame.declared && lower.mode == Mode::Body => {
                    return Ok(self.fresh_region(lower, node));
                }
                Some(frame) if frame.declared => match frame.elision {
                    Elision::Region(at) => at,
                    _ => return Err(self.error(file, node, OUTPUT_LIFETIME)),
                },
                Some(frame) if !frame.in_output => {
                    let index = frame.count;
                    frame.count += 1;
                    RegionAt::Bound(lower.frames.len() as u32 - 1, index)
                }
                Some(frame) => match frame.elision {
                    Elision::Region(at) | Elision::Receiver(at) => at,
                    Elision::None | Elision::Error => {
                        return Err(self.error(file, node, OUTPUT_LIFETIME));
                    }
                },
                None => match lower.mode {
                    Mode::Static => RegionAt::Static,
                    Mode::Body => return Ok(self.fresh_region(lower, node)),
                    Mode::Alias | Mode::Signature => {
                        return Err(self.error(file, node, MISSING_LIFETIME));
                    }
                },
            },
        };
        if own
            && let Some(frame) = lower.frames.last_mut()
            && let Some(candidates) = &mut frame.candidates
            && candidates.len() < 2
            && !candidates.contains(&at)
        {
            candidates.push(at);
        }
        Ok(match at {
            RegionAt::Static => Region::STATIC,
            RegionAt::Quantified(def) => {
                lower
                    .quantified(def)
                    .expect("an open quantifier's lifetime")
                    .0
            }
            RegionAt::Bound(frame, index) => {
                // A canonical quantifier's binder sits between its
                // enclosing frames and the ones it opened.
                let outer = lower.canonical_levels(frame as usize);
                Region::bound(lower.frames.len() as u32 - 1 - frame + outer, index)
            }
        })
    }

    /// A fresh region for an elided lifetime of a body annotation; the
    /// body records its origin.
    /// A body annotation's alias target `c` with closed projections at
    /// alias path `node`: they normalize as the body's, their regions
    /// kept. `None` outside a body or without projections. Projections
    /// naming the function's type parameters normalize as a written
    /// qualified path's do ([`Cx::projection_type`]: `type P<T> = <T as
    /// A>::Out; let p: P<T> = x;` under `T: A<Out = u16>`). `written`:
    /// the target names no parameter of the alias.
    pub(super) fn body_alias_projection(
        &mut self,
        lower: &mut Lower<'_>,
        file: u32,
        node: NodeId,
        (c, written): (TyId, bool),
        single: Option<&[Region]>,
    ) -> Option<T> {
        if lower.mode != Mode::Body || !self.out.types.has_projections(c) {
            return None;
        }
        lower.projected = true;
        let retained = self.semantics && self.retains_alias(c, written);
        if let Some(t) = self.alias_as_written(lower, c, retained) {
            return Some(t);
        }
        // The semantic view retains the target and its normal form
        // (`shorthand/alias-use`); one over body regions is proved at the
        // path by the body, once (the annotation pass's proof is reused).
        if self.semantics && super::prepass::is_site(&self.out.types, c, lower.annotation) {
            if let Some(&(normal, _)) = self
                .annotation_regions
                .settled
                .get(&super::node_key(file, node.index()))
            {
                return Some(T::canon(normal));
            }
            let infer = lower.infer.as_mut().expect("a body annotation");
            let first = infer.projections.len() as u32;
            let ty = infer.instantiate(&mut self.out.types, c, &[]);
            let end = infer.projections.len() as u32;
            let raws: Vec<u32> = single.unwrap_or(&[]).iter().map(|r| r.raw()).collect();
            let lifetimes = self.out.types.intern_list(&raws);
            lower.alias_sites.push(AliasSite {
                node: node.index(),
                original: c,
                projections: (first, end),
                ty,
                single: single.is_some(),
                written,
                retained,
                lifetimes,
            });
            return Some(ty);
        }
        if self.semantics {
            let result = self.normalize_in(c, None);
            if retained {
                self.out.assoc.nodes.push(((file, node.index()), c, result));
            }
        }
        let infer = lower.infer.as_mut().expect("a body annotation");
        Some(infer.instantiate(&mut self.out.types, c, &[]))
    }

    pub(super) fn fresh_region(&mut self, lower: &mut Lower<'_>, node: NodeId) -> Region {
        // The annotation pass numbered it first ([`super::prepass`]), or
        // the first lowering of a type lowered again as written.
        let known = (lower.as_written.as_ref()).and_then(|w| w.first_region(node));
        if let Some(first) = known.or_else(|| self.assigned_region(lower.file, node)) {
            return Region::var(first + lower.reuse(node.index()));
        }
        let id = self.next_region;
        self.next_region += 1;
        lower.fresh.push((node.index(), id));
        self.record_annotation_region(lower.file, node, id);
        Region::var(id)
    }

    fn lower_fn_type(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        fn_ty: crate::syntax::FnType,
    ) -> TResult<T> {
        let file = lower.file;
        // The Rust ABI, written or not, C's, `extern` alone or `extern
        // "C"` (the convention, checked at coercions as the reference
        // does; `clone-foreign-pointer-reject`), or another the target
        // has ([`ty::Conv`]). Another is the reference's "unsupported
        // callable ABI" at its string.
        let conv = match fn_ty.abi {
            Some(abi) if self.is_rust_abi(file, abi) => ty::Conv::Rust,
            Some(abi) if self.rust_call_pointer(file, abi) => ty::Conv::RustCall,
            Some(abi) => match self.c_family(file, abi) {
                Some(conv) => conv,
                None => return Err(self.error(file, abi, super::foreign::UNSUPPORTED_ABI)),
            },
            None => ty::Conv::of(fn_ty.is_extern),
        };
        let ast = &self.k.files[file as usize].ast;
        let mut lifetimes = Vec::new();
        for &raw in ast.list(fn_ty.binders) {
            let generic = NodeId::from_index(raw);
            let def = self.def_at.get(&crate::names::node_key(file, raw)).copied();
            match (ast.node(generic).kind, def) {
                (Kind::Generic(id), Some(def)) if ast.generic(id).kind == GenericKind::Lifetime => {
                    lifetimes.push((def, NONE));
                }
                _ => return Err(self.error(file, generic, UNSUPPORTED)),
            }
        }
        let params: Vec<u32> = ast.list(fn_ty.params).to_vec();
        // A variadic tail needs C's convention, at the type.
        let variadic = params
            .last()
            .is_some_and(|&raw| matches!(ast.node(NodeId::from_index(raw)).kind, Kind::Variadic));
        let c_abi = match (conv.variadic(), variadic) {
            (Some(conv), true) => conv,
            (None, true) => {
                return Err(self.error(file, node, super::foreign::VARIADIC_CONVENTION));
            }
            (_, false) => conv,
        };
        let mut param_types = Vec::with_capacity(params.len());
        let mut frame = Frame::new(lifetimes);
        frame.pointer = true;
        lower.frames.push(frame);
        self.probe_pointer_enter(lower);
        for &raw in &params[..params.len() - usize::from(variadic)] {
            let field_node = NodeId::from_index(raw);
            let ast = &self.k.files[file as usize].ast;
            let Kind::FieldDef(field) = ast.node(field_node).kind else {
                return Err(self.error(file, field_node, UNSUPPORTED));
            };
            let ty_node = ast.field(field).ty;
            self.begin_param(lower);
            let t = self.lower(lower, ty_node)?;
            self.end_param(lower);
            param_types.push(t);
        }
        self.begin_output(lower);
        let result = match fn_ty.result {
            Some(result) => {
                lower.result = Some(result);
                self.lower(lower, result)?
            }
            None => T::canon(ty::UNIT),
        };
        let frame = lower.frames.pop().expect("the pushed frame");
        if frame.unconstrained || self.output_unconstrained(&param_types, result, frame.count) {
            return Err(self.error(file, node, UNCONSTRAINED));
        }
        self.probe_pointer_leave(
            lower,
            frame.count,
            &param_types,
            result,
            (fn_ty.is_unsafe, c_abi),
        );
        Ok(self.make_function(
            lower,
            frame.count,
            &param_types,
            result,
            (fn_ty.is_unsafe, c_abi),
        ))
    }

    /// The signature of a callable bound's parenthesized arguments
    /// `Fn(A, B) -> C` (the sugar): the function pointer `fn(A, B) -> C`
    /// would be, its binder holding the inputs' elided lifetimes
    /// (rustc's late-bound regions of the sugar), the output `()` when
    /// none is written.
    pub(super) fn lower_callable_sig(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        (inputs, output): (&[NodeId], Option<NodeId>),
        late: Vec<u32>,
    ) -> TResult<T> {
        let (params, result, count) =
            self.lower_callable_parts(lower, node, (inputs, output), late)?;
        Ok(self.make_function(lower, count, &params, result, (false, ty::Conv::Rust)))
    }

    /// [`Cx::lower_callable_sig`]'s inputs, output and binder region
    /// count, without its function type (the generic view's callable
    /// bound rows, [`super::callview`]).
    pub(super) fn lower_callable_parts(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        (inputs, output): (&[NodeId], Option<NodeId>),
        late: Vec<u32>,
    ) -> TResult<(Vec<T>, T, u32)> {
        let mut frame = Frame::new(late.into_iter().map(|d| (d, NONE)).collect());
        frame.pointer = true;
        lower.frames.push(frame);
        let mut params = Vec::with_capacity(inputs.len());
        for &input in inputs {
            self.begin_param(lower);
            let t = self.lower(lower, input)?;
            self.end_param(lower);
            params.push(t);
        }
        self.begin_output(lower);
        // The output is `FnOnce::Output`'s binding, not a function's return
        // type: `!` there is gated (rustc E0658).
        let result = match output {
            Some(result) => self.lower(lower, result)?,
            None => T::canon(ty::UNIT),
        };
        let frame = lower.frames.pop().expect("the pushed frame");
        if frame.unconstrained || self.output_unconstrained(&params, result, frame.count) {
            return Err(self.error(lower.file, node, CALL_OUTPUT));
        }
        Ok((params, result, frame.count))
    }

    /// Whether a function pointer's output names one of its `count`
    /// binder regions that no input names once aliases are expanded
    /// (rustc's E0581: `for<'a> fn(U<'a>) -> &'a u8` with `U<'a> = u8`).
    fn output_unconstrained(&self, params: &[T], result: T, count: u32) -> bool {
        if count == 0 {
            return false;
        }
        let mut uses = vec![0u8; count as usize];
        for (at, t) in params.iter().chain([&result]).enumerate() {
            let Some(ty) = t.as_canon() else {
                return false;
            };
            let class = if at < params.len() { INPUT } else { OUTPUT };
            self.mark_parameters(ty, class, &mut uses);
        }
        uses.iter().any(|&u| u & (INPUT | OUTPUT) == OUTPUT)
    }

    pub(super) fn begin_param(&mut self, lower: &mut Lower<'_>) {
        let frame = lower.frames.last_mut().expect("a signature frame");
        frame.candidates = Some(Vec::new());
    }

    pub(super) fn end_param(&mut self, lower: &mut Lower<'_>) {
        let frame = lower.frames.last_mut().expect("a signature frame");
        let candidates = frame.candidates.take().unwrap_or_default();
        if candidates.is_empty() {
            return;
        }
        frame.elision = match (frame.elision, candidates.as_slice()) {
            (Elision::Receiver(at), _) => Elision::Receiver(at),
            (Elision::None, &[only]) => Elision::Region(only),
            _ => Elision::Error,
        };
    }

    /// Ends an inherent method's `&self`-form receiver: its reference
    /// lifetime is the elided output lifetime.
    fn end_receiver(&mut self, lower: &mut Lower<'_>) {
        let frame = lower.frames.last_mut().expect("a signature frame");
        let candidates = frame.candidates.take().unwrap_or_default();
        if let &[only] = candidates.as_slice() {
            frame.elision = Elision::Receiver(only);
        }
    }

    /// Ends the typed receiver `t` of a method of impl or trait
    /// `self_def`: the elided output lifetime is the one lifetime of the
    /// references in it to something that names `Self` (`self: &Self`,
    /// `self: Pin<&mut Self>`; rustc's `find_lifetime_for_self`), whatever
    /// the other parameters name. Without exactly one it is a parameter as
    /// others are.
    fn end_typed_receiver(&mut self, lower: &mut Lower<'_>, t: TyId, self_def: u32) {
        let methods = self.out.inherent.selfs.contains_key(&self_def)
            || self.out.traits.selfs.contains_key(&self_def);
        let own = match methods {
            true => self.drop_self_type(0, self_def),
            false => None,
        };
        let only = own.and_then(|own| self.receiver_region(t, own));
        let innermost = lower.frames.len() as u32 - 1;
        let at = only.and_then(|region| match region.as_bound() {
            Some((depth, index)) => Some(RegionAt::Bound(innermost.checked_sub(depth)?, index)),
            None => (region == Region::STATIC).then_some(RegionAt::Static),
        });
        match at {
            Some(at) => {
                let frame = lower.frames.last_mut().expect("a signature frame");
                frame.candidates = None;
                frame.elision = Elision::Receiver(at);
            }
            None => self.end_param(lower),
        }
    }

    /// The one region of the references in receiver type `t` whose
    /// referents hold the method's `Self` type `own`.
    fn receiver_region(&self, t: TyId, own: TyId) -> Option<Region> {
        let mut found = Vec::new();
        self.references_to(t, own, &mut found);
        match found.as_slice() {
            &[only] => Some(only),
            _ => None,
        }
    }

    /// Adds the regions of the references in `t` to something that holds
    /// `own`; returns whether `t` holds it. (What a binder of the type's
    /// own surrounds has other regions.)
    fn references_to(&self, t: TyId, own: TyId, found: &mut Vec<Region>) -> bool {
        if t == own {
            return true;
        }
        let types = &self.out.types;
        let region = match types.kind(t) {
            TyKind::Function { .. } | TyKind::Dynamic { .. } => return false,
            TyKind::Reference { region, .. } => Some(region),
            _ => None,
        };
        let mut parts = Vec::new();
        types.parts(t, &mut parts);
        let mut holds = false;
        for part in parts {
            holds |= self.references_to(part, own, found);
        }
        if let (Some(region), true) = (region, holds)
            && !found.contains(&region)
        {
            found.push(region);
        }
        holds
    }

    fn begin_output(&mut self, lower: &mut Lower<'_>) {
        let frame = lower.frames.last_mut().expect("a signature frame");
        frame.in_output = true;
        frame.input_count = frame.count;
    }

    /// The target type of an alias, elaborated on first use.
    ///
    /// Elaboration recurses through the aliases a target names, so type
    /// IDs and errors follow the first-use walk. Within [`ALIAS_DEPTH`]
    /// lowering levels the recursion is real; beyond it the inner alias is
    /// deferred to [`Cx::alias_chain`]'s explicit stack and the open
    /// aliases restart once it is done. A restart repeats only interning
    /// of already interned types, so the result is the recursive one.
    pub fn alias_target(&mut self, def: u32) -> TResult<TyId> {
        let ty = self.alias_definition(def)?;
        // A use checks the dyn compatibility of the objects its target
        // names (rustc checks no unused alias).
        self.use_alias_objects(def)?;
        Ok(ty)
    }

    /// [`Cx::alias_target`] at the alias's definition: not a use.
    pub fn alias_definition(&mut self, def: u32) -> TResult<TyId> {
        match self.out.def_ty[def as usize] {
            ALIAS_OPEN => {
                let (file, node, _) = self.item_of(def);
                return Err(self.error(file, node, CYCLE));
            }
            // Another crate's alias has no source: its record states its
            // target. A const parameter's type can name one before the
            // imported declarations are stated (`struct Op<const C:
            // Code>;` with `type Code = std::ffi::c_uint;`).
            NONE if self.k.imported.contains(def) => {
                self.declare_import(def)?;
                return Ok(self.out.def_ty[def as usize]);
            }
            NONE => {}
            ty => return Ok(ty),
        }
        if self.aliases.open == 0 {
            return self.alias_chain(def);
        }
        if self.aliases.depth >= ALIAS_DEPTH {
            self.aliases.deferred = def;
            return Err(TypeError::new(NONE, 0, DEFERRED));
        }
        self.elaborate_alias(def)
    }

    /// Elaborates `def` and the aliases deferred beneath it.
    fn alias_chain(&mut self, def: u32) -> TResult<TyId> {
        let mut stack = vec![def];
        while let Some(&top) = stack.last() {
            match self.elaborate_alias(top) {
                Ok(_) => {
                    stack.pop();
                }
                Err(_) if self.aliases.deferred != NONE => {
                    // The unwound recursion, innermost first, stays open.
                    stack.extend(self.aliases.unwound.drain(..).rev());
                    stack.push(std::mem::replace(&mut self.aliases.deferred, NONE));
                }
                Err(error) => return Err(error),
            }
        }
        Ok(self.out.def_ty[def as usize])
    }

    /// Elaborates one alias target; an open alias is restarting.
    fn elaborate_alias(&mut self, def: u32) -> TResult<TyId> {
        let (file, node, item) = self.item_of(def);
        let ItemKind::TypeAlias { bounds, ty } = item.kind else {
            unreachable!("an alias definition is a type alias item");
        };
        // Its type parameters, once: a deferred alias is elaborated again.
        if self.params_of(def).is_empty() {
            self.declare_item_params(def)?;
        }
        if bounds != crate::syntax::ListId::EMPTY {
            return Err(self.error(file, node, UNSUPPORTED));
        }
        // An alias's lifetime parameters are early; its bounds and
        // where-clauses are not enforced (rustc's `type_alias_bounds`).
        let declared: Vec<(u32, u32)> = self
            .lifetime_params(file, item.generics)?
            .iter()
            .zip(0..)
            .map(|(&(d, _), index)| (d, index))
            .collect();
        if self.out.generics_of(def).0.is_empty() {
            let params = declared
                .iter()
                .map(|&(def, _)| LifetimeParam { def, early: true });
            self.record_generics(def, params, Vec::new());
        }
        let Some(target) = ty else {
            return Err(TypeError::new(
                file,
                self.span(file, node).hi,
                NO_DEFINITION,
            ));
        };
        self.out.def_ty[def as usize] = ALIAS_OPEN;
        let mut nodes = Vec::new();
        self.aliases.open += 1;
        let outer_alias = self.out.objects.alias.replace(def);
        let (t, firsts) = {
            let mut lower = Lower::new(file, Mode::Alias, None, &mut nodes);
            if !declared.is_empty() {
                lower.declare(declared);
            }
            if self.semantics {
                lower.firsts = Some(Firsts::new(None, false));
                // Its projection nodes are probed as a signature's, each
                // node's regions its own (`captured-outer-input`).
                let mut probe = SigProbe::new(def, None);
                probe.per_node = true;
                lower.probe = Some(probe);
            }
            (self.lower(&mut lower, target), lower.firsts.take())
        };
        self.out.objects.alias = outer_alias;
        self.aliases.open -= 1;
        let t = match t {
            Ok(t) => t,
            Err(error) => {
                if self.aliases.deferred != NONE && self.aliases.open > 0 {
                    self.aliases.unwound.push(def);
                }
                return Err(error);
            }
        };
        let ty = t.as_canon().expect("alias targets are canonical");
        // The semantic view normalizes an alias at its definition, impls
        // made ready on demand (`type P = <u8 as A>::Out` is `u8`, `e1`);
        // its uses still expand the written type.
        let firsts = firsts.unwrap_or_default();
        // Nodes the probe did not normalize (an inner one of a nested
        // projection) select as its nodes do: the alias's parameters have
        // no assumptions (`type F<T> = <W<<W<T> as A>::Out> as A>::Out`
        // keeps the inner node rigid for `impl<X: Copy> A for W<X>`).
        let unassumed = std::mem::replace(&mut self.out.unassumed, self.semantics);
        self.record_nodes_in(file, &nodes, Norms::Firsts(&firsts));
        self.out.def_ty[def as usize] = ty;
        if self.semantics && self.out.types.has_projections(ty) {
            let result = self.firsts_normal(&firsts, ty);
            self.retain_normal(def, ty, result);
        }
        self.out.unassumed = unassumed;
        self.set_node_type(file, node, ty);
        self.check_alias_uses(def, ty)?;
        Ok(ty)
    }

    pub(super) fn record_nodes(&mut self, file: u32, nodes: &[(u32, T)]) {
        self.record_nodes_in(file, nodes, Norms::Plain);
    }

    /// [`Self::record_nodes`], normalizing under assumptions (a
    /// signature's, keeping its regions) or in an impl when given.
    pub(super) fn record_nodes_in(&mut self, file: u32, nodes: &[(u32, T)], norms: Norms<'_>) {
        for &(node, t) in nodes {
            let ty = t.as_canon().expect("declaration types are canonical");
            // The plain types view lists a signature's types normalized.
            if let Norms::Keeping(env) = norms
                && self.types_view
            {
                let normal = self.normalize_keeping(ty, env);
                self.set_node_type(file, NodeId::from_index(node), normal);
                continue;
            }
            self.set_node_type(file, NodeId::from_index(node), ty);
            // The semantic view retains each source type naming a
            // projection with its normal form.
            if self.semantics && self.out.types.has_projections(ty) {
                let result = match norms {
                    Norms::Keeping(env) => {
                        self.signature_result_instances(ty);
                        self.normalize_keeping(ty, env)
                    }
                    Norms::Plain => self.normalize_in(ty, None),
                    Norms::Firsts(firsts) => self.firsts_normal(firsts, ty),
                };
                // A type whose projections are all under function
                // pointers is retained only when it normalizes to another
                // (`plain-projection`, `concrete-outlives`,
                // `captured-input-established-by-callable`).
                if result == ty && !self.out.types.projected_outside_pointers(ty) {
                    continue;
                }
                self.out.assoc.nodes.push(((file, node), ty, result));
            }
        }
    }

    /// Retains declaration `def`'s type `ty` when it names a projection,
    /// with its normal form (the semantic view's).
    pub(super) fn retain_definition(&mut self, def: u32, ty: TyId) {
        if self.semantics && self.out.types.has_projections(ty) {
            let result = self.normalize_in(ty, None);
            self.retain_normal(def, ty, result);
        }
    }

    /// Retains declaration `def`'s type `ty` with its normal form
    /// `result`: as a node's, a type whose projections are all under
    /// function pointers only when it normalizes to another
    /// (`ambient-reference-binder`).
    pub(super) fn retain_normal(&mut self, def: u32, ty: TyId, result: TyId) {
        if result != ty || self.out.types.projected_outside_pointers(ty) {
            self.out.assoc.defs.push((def, ty, result));
        }
    }

    /// Declared type `ty`'s normal form: from its [`Firsts`] lowering's
    /// memo, else [`Self::member_normal`].
    pub(super) fn firsts_normal(&mut self, firsts: &Firsts, ty: TyId) -> TyId {
        if !self.out.types.has_projections(ty) {
            return ty;
        }
        match firsts.normals.get(&ty) {
            Some(&n) => n,
            None => self.member_normal(ty, firsts.imp, firsts.ready(&self.out.types, ty)),
        }
    }

    /// The aggregate uses of `uses` that [`Cx::check_signature_sizes`]
    /// checks again: an argument whose size may change once every
    /// aggregate's fields are complete, or an unsized one (the
    /// aggregate's composite Sized where-clauses are recorded only after
    /// the signature's immediate check); not one naming a region of a
    /// function pointer binder around it (as [`Cx::tail_formed`]).
    pub(super) fn pending_nominal(&self, uses: &[NominalUse]) -> Box<[(u32, Box<[TyId]>)]> {
        let types = &self.out.types;
        let bound = |u: &NominalUse| {
            u.binders > 0
                && u.targs
                    .iter()
                    .any(|&t| super::sizecheck::names_bound(types, t, u.binders, 0))
        };
        uses.iter()
            .filter(|u| {
                u.projection == NONE
                    && !bound(u)
                    && u.targs
                        .iter()
                        .any(|&t| !types.is_sized(t) || super::sizecheck::size_pending(types, t))
            })
            .map(|u| (u.def, u.targs.clone().into_boxed_slice()))
            .collect()
    }

    /// Records, in a context checking aggregate uses, the applications in
    /// an alias's expanded target `ty`: rustc checks the expanded type at
    /// the use (`type A = P<[u8]>; fn f(x: &A)`, E0277; `type A = S<f32>`
    /// of `struct S<T: B>`), and the alias itself is never checked.
    fn alias_uses(&mut self, lower: &mut Lower<'_>, ty: TyId) {
        if lower.nominal.is_none() {
            return;
        }
        let binders = lower.use_binders();
        let found = applications(&self.out.types, &[ty], binders);
        if let Some(pending) = lower.nominal.as_mut() {
            pending.extend(found);
        }
    }

    /// The value of `def` when it is a constant or static item that has
    /// one, no associated constant.
    pub(super) fn item_value(&self, def: u32) -> Option<NodeId> {
        let kind = self.k.defs[def as usize].kind;
        if !matches!(kind, DefKind::Const | DefKind::Static) || self.const_owner(def).is_some() {
            return None;
        }
        match self.item_of(def).2.kind {
            ItemKind::Const { value, .. } | ItemKind::Static { value, .. } => value,
            _ => None,
        }
    }

    /// The type of a constant or static item.
    pub fn item_type(&mut self, def: u32) -> TResult<()> {
        // An associated constant's type is its owner's member's.
        if let Some(owner) = self.const_owner(def) {
            return self.assoc_const_decl(def, owner);
        }
        let (file, node, item) = self.item_of(def);
        let ty_node = match item.kind {
            ItemKind::Const { ty, .. } | ItemKind::Static { ty, .. } => ty,
            _ => unreachable!("a constant or static item"),
        };
        if item.generics != crate::syntax::ListId::EMPTY {
            return Err(self.error(file, node, UNSUPPORTED));
        }
        // Only an external static has no value and takes a safety.
        if let ItemKind::Static {
            safety,
            value: Some(_),
            ..
        } = item.kind
            && safety != crate::syntax::Safety::Default
        {
            let end = self.span(file, node).hi;
            return Err(TypeError::new(file, end, super::foreign::STATIC_SAFETY));
        }
        let mut nodes = Vec::new();
        let (t, firsts, nominal) = {
            let mut lower = Lower::new(file, Mode::Static, None, &mut nodes);
            lower.nominal = Some(Vec::new());
            if self.semantics {
                lower.firsts = Some(Firsts::new(None, true));
            }
            let t = self.lower(&mut lower, ty_node)?;
            let uses = lower.nominal.take().unwrap_or_default();
            // Its bounds are proved where its value is.
            let at = self.item_value(def).unwrap_or(ty_node);
            for u in &uses {
                self.obligation_at(def, file, (ty_node, at), u)?;
            }
            (t, lower.firsts.take(), self.pending_nominal(&uses))
        };
        let ty = t.as_canon().expect("item types are canonical");
        if !self.out.types.is_well_formed(ty) || !self.out.types.is_sized(ty) {
            return Err(self.error(file, node, ITEM_TYPE));
        }
        // Checked again once every aggregate's fields are complete (`static
        // S: B` before `struct B { t: [u8] }` completed).
        if super::sizecheck::size_pending(&self.out.types, ty) || !nominal.is_empty() {
            self.signature_sizes.push(super::sizecheck::SignatureSizes {
                def,
                file,
                node: node.index(),
                required: false,
                item: true,
                types: Box::new([ty]),
                nominal,
            });
        }
        // The semantic view's item type is its normal form, impls made
        // ready on demand as for a signature (`const C: <u8 as P>::Out`
        // is `V`).
        let firsts = firsts.unwrap_or_default();
        self.record_nodes_in(file, &nodes, Norms::Firsts(&firsts));
        let ty = match self.semantics {
            true => self.firsts_normal(&firsts, ty),
            false => ty,
        };
        self.out.def_ty[def as usize] = ty;
        self.set_node_type(file, node, ty);
        Ok(())
    }

    /// The signature and item type of a function.
    pub fn function_signature(&mut self, def: u32) -> TResult<()> {
        self.signature_with(def, None)
    }

    /// Interns a free function's parameter and result types as its
    /// signature lowers them, before its bounds' types (the semantic
    /// view's type order, `subject-equivalent`); members keep theirs.
    ///
    /// Its projection nodes are normalized as they lower
    /// ([`super::sigprobe`]); the first runs bound lowering `step`. The
    /// step if it did not run, and its error.
    pub(super) fn intern_signature_types(
        &mut self,
        def: u32,
        step: Option<BoundStep>,
    ) -> (Option<BoundStep>, Option<super::TypeError>) {
        let member = self.out.traits.member_of.contains_key(&def)
            || self.out.traits.impl_member.contains_key(&def)
            || self.out.inherent.members.contains_key(&def)
            || self.drops.members.contains_key(&def);
        if member {
            return (step, None);
        }
        let (file, _, item) = self.item_of(def);
        let ItemKind::Function(sig) = item.kind else {
            return (step, None);
        };
        let Ok(lifetimes) = self.lifetime_params(file, item.generics) else {
            return (step, None);
        };
        self.probed.insert(def, ());
        let ast = &self.k.files[file as usize].ast;
        let mut params: Vec<NodeId> = Vec::new();
        for &raw in ast.list(sig.params) {
            if let Kind::Parameter { ty: Some(t), .. } = ast.node(NodeId::from_index(raw)).kind
                && !matches!(ast.node(t).kind, Kind::Variadic)
            {
                params.push(t);
            }
        }
        let mut nodes = Vec::new();
        let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
        lower.nominal = Some(Vec::new());
        lower.frames.push(Frame::new(lifetimes));
        lower.probe = Some(SigProbe::new(def, step));
        // Elided lifetimes as the signature elides them.
        let mut lowered = true;
        for param in params {
            self.begin_param(&mut lower);
            if self.lower(&mut lower, param).is_err() {
                lowered = false;
                break;
            }
            self.end_param(&mut lower);
        }
        if lowered && let Some(result) = sig.result {
            self.begin_output(&mut lower);
            lower.result = Some(result);
            self.opaque_owner = def;
            let _ = self.lower(&mut lower, result);
            self.opaque_owner = NONE;
        }
        let mut probe = lower.probe.take().expect("the signature's probe");
        if let Some(env) = self.take_probe_env(&mut probe) {
            self.probe_envs.insert(def, env);
        }
        (probe.step, probe.error)
    }

    /// Runs function `def`'s deferred header elaboration
    /// ([`Cx::run_bound_step`]) once its signature lowers a type `t`
    /// naming a projection: the reference elaborates at a signature's
    /// first projection (`trait D { fn m<T: A>(_: &T, _: T::Out) }`
    /// interns `&T`, `<T as A>::Out`, then the where-clauses' implied
    /// `<<T as A>::Out as C>::Out`), else after its function type.
    fn elaborate_at_projection(&mut self, def: u32, t: TyId) {
        if self.out.types.has_projections(t)
            && let Some(order) = self.deferred_elaboration.remove(&def)
        {
            self.header_elaboration(def, &order);
        }
    }

    /// A Drop impl's method signature: the impl's parameters are its
    /// first binder indices, early bound, and its predicates follow the
    /// method's.
    pub fn drop_signature(&mut self, def: u32, frame: &super::drops::ImplFrame) -> TResult<()> {
        self.signature_with(def, Some(frame))
    }

    /// Lowers function `def`'s written result type. A free or inherent
    /// function's `impl` result is its opaque type; a trait member's is
    /// not supported.
    fn lower_result(
        &mut self,
        lower: &mut Lower,
        def: u32,
        drop: Option<&super::drops::ImplFrame>,
        result: NodeId,
    ) -> TResult<TyId> {
        // A trait member's is too: a trait method's declares the trait
        // result every impl method refines.
        let trait_member = self.out.traits.member_of.contains_key(&def)
            || self.out.traits.impl_member.contains_key(&def);
        if drop.is_none_or(|f| self.out.inherent.selfs.contains_key(&f.self_def) || trait_member) {
            self.opaque_owner = def;
        }
        let t = self.lower(lower, result);
        self.opaque_owner = NONE;
        Ok(t?.0)
    }

    fn signature_with(&mut self, def: u32, drop: Option<&super::drops::ImplFrame>) -> TResult<()> {
        let (file, node, item) = self.item_of(def);
        let ItemKind::Function(sig) = item.kind else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        let callable = self.callable(def, file, node, &item, sig)?;
        let ast = &self.k.files[file as usize].ast;
        let impl_count = drop.map_or(0, |frame| frame.count);
        let mut lifetimes = match drop {
            Some(frame) => frame.lifetimes.clone(),
            None => Vec::new(),
        };
        let outer_named = lifetimes.len();
        lifetimes.extend(self.lifetime_params(file, item.generics)?);
        let params: Vec<u32> = ast.list(sig.params).to_vec();
        let mut nodes = Vec::new();
        let mut param_types = Vec::with_capacity(params.len());
        // The semantic view probes a signature's normalization as it
        // lowers, once (a free function's as its types are interned).
        let probe = self.semantics && self.probed.insert(def, ()).is_none();
        let (binders, result, uses) = {
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.nominal = Some(Vec::new());
            if probe {
                lower.probe = Some(SigProbe::new(def, None));
            }
            // The plain types view interns each written type's normal form
            // before it (`&u16`, then `&<u8 as A>::Out`), an impl member's
            // own projections through its impl's definitions.
            if self.types_view {
                let imp = self.out.traits.impl_member.get(&def).copied();
                lower.firsts = Some(Firsts::new(imp, imp.is_some()));
            }
            let mut frame = Frame::new(lifetimes);
            frame.count = impl_count;
            lower.frames.push(frame);
            for raw in params {
                self.signature_param(&mut lower, def, file, drop, raw, &mut param_types)?;
            }
            self.begin_output(&mut lower);
            let result = match sig.result {
                Some(result) => {
                    lower.result = Some(result);
                    let t = self.lower_result(&mut lower, def, drop, result)?;
                    self.elaborate_at_projection(def, t);
                    t
                }
                None => ty::UNIT,
            };
            let result = match sig.is_async {
                true => self.declare_future(&mut lower, def, node, result)?,
                false => result,
            };
            if let Some(mut p) = lower.probe.take()
                && let Some(env) = self.take_probe_env(&mut p)
            {
                self.probe_envs.insert(def, env);
            }
            let frame = lower.frames.pop().expect("the signature frame");
            lifetimes = frame.lifetimes;
            (
                frame.count,
                result,
                lower.nominal.take().unwrap_or_default(),
            )
        };
        // A foreign declaration's SIMD types need `simd_ffi`.
        self.check_simd_ffi(def, file, sig, &param_types, result)?;
        // Its types' sizes are checked once every aggregate's fields are
        // ([`Cx::check_signature_sizes`]).
        let mut sized_types = param_types.clone();
        sized_types.push(result);
        // The C ABI's aggregate profile is checked where a call or
        // definition is lowered ([`crate::lower`]).
        if callable.c_abi.is_c() {
            self.c_abi.insert(def, ());
        }
        // The lifetimes a type's bound names first follow, inside the
        // signature's binder; lifetimes neither names follow outside it.
        let mut next = binders;
        for def in self.bound_lifetime_order(file, &item) {
            if let Some(slot) = lifetimes
                .iter_mut()
                .find(|slot| slot.0 == def && slot.1 == NONE)
            {
                slot.1 = next;
                next += 1;
            }
        }
        let binders = next;
        for slot in &mut lifetimes {
            if slot.1 == NONE {
                slot.1 = next;
                next += 1;
            }
        }
        let predicates = {
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.clone());
            let mut predicates = self.item_predicates(&mut lower, &item)?;
            self.function_assumptions(def, &mut lower, &item, &predicates, &param_types)?;
            for u in &uses {
                self.nominal_obligation(def, file, node, u)?;
            }
            let nominal = self.pending_nominal(&uses);
            // A required trait method has no body to size.
            let required = self.out.traits.member_of.contains_key(&def) && sig.body.is_none();
            self.signature_sizes.push(super::sizecheck::SignatureSizes {
                def,
                file,
                node: node.index(),
                required,
                item: false,
                types: sized_types.into_boxed_slice(),
                nominal,
            });
            if let Some(frame) = drop {
                predicates.extend(self.impl_predicates(&mut lower, frame)?);
            }
            predicates
        };
        let normal = self.normalize_signature(def, file, &nodes, &param_types, result)?;
        let mut uses = vec![0u8; next as usize];
        // The impl's parameters are early bound.
        for slot in uses.iter_mut().take(impl_count as usize) {
            *slot |= BOUND;
        }
        for (at, &ty) in param_types.iter().chain([&result]).enumerate() {
            let class = if at < param_types.len() {
                INPUT
            } else {
                OUTPUT
            };
            self.mark_parameters(ty, class, &mut uses);
        }
        for p in &predicates {
            if let Subject::Region(r) = p.subject {
                mark_region(r, 0, BOUND, &mut uses);
            }
            if let Subject::Type(ty) = p.subject {
                self.mark_parameters(ty, BOUND, &mut uses);
            }
            mark_region(p.bound, 0, BOUND, &mut uses);
        }
        // So is a lifetime a user-trait bound names.
        for def in self.trait_bound_lifetimes(file, &item) {
            if let Some(&(_, index)) = lifetimes.iter().find(|slot| slot.0 == def)
                && let Some(slot) = uses.get_mut(index as usize)
            {
                *slot |= BOUND;
            }
        }
        // A lifetime in a composite built-in bound's subject is early
        // bound too (rustc: any lifetime a where-clause names).
        if let Some(subjects) = self.out.records.fn_bounds.get(&def) {
            for &(ty, _) in subjects {
                self.mark_parameters(ty, BOUND, &mut uses);
            }
        }
        let params = (0..next).map(|index| LifetimeParam {
            def: lifetimes
                .iter()
                .find(|slot| slot.1 == index)
                .map_or(NONE, |slot| slot.0),
            early: is_early(uses[index as usize]),
        });
        self.record_generics(def, params, predicates);
        if impl_count != 0
            && let Some(generics) = self.out.generics.get_mut(&def)
        {
            generics.outer = impl_count;
        }
        self.record_early_order(def, &lifetimes[outer_named..]);
        self.record_unconstrained_late(def, binders, |i| uses[i as usize] == 0);
        // The normalized signature and item come first and are the
        // definition's type, the written one normalizes to it.
        let Callable { c_abi, is_unsafe } = callable;
        let normal_sig = normal.as_ref().map(|(ps, r)| {
            self.out
                .types
                .function_abi(binders, ps, *r, is_unsafe, c_abi)
        });
        let signature =
            self.out
                .types
                .function_abi(binders, &param_types, result, is_unsafe, c_abi);
        // A header elaboration its bounds deferred follows the function
        // type, before its early view ([`Cx::run_bound_step`]; `fn f<'a,
        // T: A<'a>>(y: &'a u8)` interns `for<'a> fn(&'a u8)`, the implied
        // `<T as A<'a>>::Out`, then `fn(&'^1 u8)`).
        if let Some(order) = self.deferred_elaboration.remove(&def) {
            self.header_elaboration(def, &order);
        }
        // The early view is the normalized signature's.
        match &normal {
            Some((ps, r)) => self.intern_early_view(def, &lifetimes, binders, ps, *r, callable),
            None => {
                self.intern_early_view(def, &lifetimes, binders, &param_types, result, callable)
            }
        }
        let targs = self.identity_targs(def);
        let args = self.declared_item_args();
        let normal_item = normal_sig.map(|sig| {
            self.out.types.intern(TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            })
        });
        let item_ty = self.out.types.intern(TyKind::FnItem {
            def,
            sig: signature,
            args,
            targs,
        });
        let item_ty = match normal_item {
            Some(n) => {
                self.out
                    .assoc
                    .nodes
                    .push(((file, node.index()), item_ty, n));
                self.out.assoc.declared_fns.insert(def, item_ty);
                n
            }
            None => item_ty,
        };
        self.out.def_ty[def as usize] = item_ty;
        self.set_node_type(file, node, item_ty);
        Ok(())
    }

    /// Lowers written parameter `raw` of function `def`'s signature
    /// into `param_types`: a typed parameter's type, or a Drop or
    /// inherent method's receiver (a variadic tail declares none).
    fn signature_param(
        &mut self,
        lower: &mut Lower<'_>,
        def: u32,
        file: u32,
        drop: Option<&super::drops::ImplFrame>,
        raw: u32,
        param_types: &mut Vec<TyId>,
    ) -> TResult<()> {
        let param = NodeId::from_index(raw);
        let ast = &self.k.files[file as usize].ast;
        let receiver = match ast.node(param).kind {
            Kind::Parameter { pat, ty: None } => super::drops::receiver_form(ast, pat)
                .map(|(mutable, lifetime)| (mutable, lifetime.map(|span| (span, pat)))),
            _ => None,
        };
        let inherent = drop.is_some_and(|f| {
            self.out.inherent.selfs.contains_key(&f.self_def)
                || self.out.traits.selfs.contains_key(&f.self_def)
        });
        // A variadic tail is the convention's.
        if super::foreign::is_variadic_param(ast, param) {
            return Ok(());
        }
        match (ast.node(param).kind, drop, receiver) {
            (
                Kind::Parameter {
                    ty: Some(ty_node),
                    pat,
                },
                _,
                _,
            ) => {
                self.begin_param(lower);
                let t = self.lower(lower, ty_node)?;
                self.elaborate_at_projection(def, t.0);
                match drop {
                    Some(frame) if param_types.is_empty() && self.is_self_binding(file, pat) => {
                        self.end_typed_receiver(lower, t.0, frame.self_def);
                    }
                    _ => self.end_param(lower),
                }
                param_types.push(t.0);
            }
            // A Drop receiver's lifetime is no elision candidate; an
            // inherent one's is the output's.
            (_, Some(frame), Some((mutable, named))) => {
                if inherent {
                    self.begin_param(lower);
                }
                let region = self.region_at(lower, param, named)?;
                if inherent {
                    self.end_receiver(lower);
                }
                let Some(referent) = self.drop_self_type(0, frame.self_def) else {
                    return Err(self.error(file, param, UNSUPPORTED));
                };
                param_types.push(self.out.types.intern(TyKind::Reference {
                    mutable,
                    region,
                    referent,
                }));
            }
            // An inherent method's value receiver.
            (Kind::Parameter { pat, ty: None }, Some(frame), None)
                if self.is_self_binding(file, pat) =>
            {
                let Some(own) = self.drop_self_type(0, frame.self_def) else {
                    return Err(self.error(file, param, UNSUPPORTED));
                };
                param_types.push(own);
            }
            _ => return Err(self.error(file, param, UNSUPPORTED)),
        }
        Ok(())
    }

    /// The semantic view normalizes a signature's types as it declares
    /// them, selecting impls on demand: the normal parameter and result
    /// types when they differ from the written ones.
    fn normalize_signature(
        &mut self,
        def: u32,
        file: u32,
        nodes: &[(u32, T)],
        param_types: &[TyId],
        result: TyId,
    ) -> TResult<Option<(Vec<TyId>, TyId)>> {
        let projected = nodes.iter().any(|&(_, t)| {
            t.as_canon()
                .is_some_and(|t| self.out.types.has_projections(t))
        });
        if !((self.semantics || self.types_view) && projected) {
            self.record_nodes(file, nodes);
            return Ok(None);
        }
        self.ready.signature = true;
        let mut env = self.assumptions(def);
        // The environment its probes computed: its written bounds (a
        // function with lifetimes records them after every signature)
        // and their applications' own results. Else the header's
        // elaboration, closed under its results as the assumptions are
        // (the trait checks that record supertraits run after every
        // signature, `default-method-body`).
        match self.probe_envs.remove(&def) {
            Some(probed) => {
                for r in probed {
                    if !env.contains(&r) {
                        env.push(r);
                    }
                }
            }
            None => {
                let header = self.header_env(def);
                env.extend(self.close_results(header));
            }
        }
        // Its concrete assumptions' traits are ready first
        // (`impl-method-conflict`'s `where Self: B`).
        let concrete: Vec<u32> = env
            .iter()
            .filter(|r| self.out.traits.of_def.contains_key(&r.def))
            .filter(|r| {
                !self
                    .out
                    .types
                    .list(r.targs)
                    .iter()
                    .any(|&t| self.out.types.has_params(t))
            })
            .map(|r| r.def)
            .collect();
        let readied = concrete.into_iter().try_for_each(|d| self.ready_trait(d));
        if readied.is_err() {
            self.ready.signature = false;
        }
        readied?;
        // Its projection nodes' fresh values were interned as it lowered.
        let quiet = std::mem::replace(&mut self.out.fresh_quiet, self.probed.contains_key(&def));
        self.record_nodes_in(file, nodes, Norms::Keeping(&env));
        let ps: Vec<TyId> = param_types
            .iter()
            .map(|&t| self.normalize_keeping(t, &env))
            .collect();
        let r = self.normalize_keeping(result, &env);
        self.out.fresh_quiet = quiet;
        self.ready.signature = false;
        if self.semantics {
            self.written_equalities(ps.iter().chain([&r]));
        }
        Ok((ps.as_slice() != param_types || r != result).then_some((ps, r)))
    }
}

/// [`Cx::mark_parameters`] classes of a parameter's appearances.
const INPUT: u8 = 1;
const OUTPUT: u8 = 2;
const BOUND: u8 = 4;

/// rustc's late-bound rule: a lifetime is early bound when a bound or
/// where-clause names it, or when the output names it and no input does.
fn is_early(uses: u8) -> bool {
    uses & BOUND != 0 || uses & (INPUT | OUTPUT) == OUTPUT
}

/// Marks the item parameter a region names `depth` function binders
/// inside the item.
fn mark_region(region: Region, depth: u32, class: u8, uses: &mut [u8]) {
    if let Some((d, index)) = region.as_bound()
        && d == depth
        && let Some(slot) = uses.get_mut(index as usize)
    {
        *slot |= class;
    }
}

impl Cx<'_> {
    /// The lifetime parameter definitions of a generics list, unnumbered;
    /// a type or const parameter is outside the profile.
    pub fn lifetime_params(&self, file: u32, generics: ListId) -> TResult<Vec<(u32, u32)>> {
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        let mut lifetimes = Vec::new();
        for &raw in ast.list(generics) {
            let Some(generic) =
                crate::names::walk::active(ast, &source.configured, NodeId::from_index(raw))
            else {
                continue;
            };
            let def = self
                .def_at
                .get(&crate::names::node_key(file, generic.index()))
                .copied();
            match (ast.node(generic).kind, def) {
                (Kind::Generic(id), Some(def)) if ast.generic(id).kind == GenericKind::Lifetime => {
                    lifetimes.push((def, NONE));
                }
                // Type and const parameters are declared separately.
                (Kind::Generic(_), Some(def)) if self.out.param_terms.contains_key(&def) => {}
                _ => return Err(self.error(file, generic, UNSUPPORTED)),
            }
        }
        Ok(lifetimes)
    }

    /// The outlives predicates of an item's lifetime bounds and
    /// where-clauses, in source order, lowered in its declaration frame.
    pub fn item_predicates(
        &mut self,
        lower: &mut Lower<'_>,
        item: &crate::syntax::Item,
    ) -> TResult<Vec<Predicate>> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        let mut predicates = Vec::new();
        for &raw in ast.list(item.generics) {
            let Kind::Generic(id) = ast.node(NodeId::from_index(raw)).kind else {
                continue;
            };
            let generic = *ast.generic(id);
            let def = self.def_at.get(&crate::names::node_key(file, raw)).copied();
            // A type parameter's inline lifetime bounds are type
            // predicates.
            if let Some(&term) = def.and_then(|def| self.out.param_terms.get(&def))
                && matches!(self.out.types.kind(term), TyKind::Param { .. })
            {
                for &bound in ast.list(generic.bounds) {
                    if self.is_trait_bound(file, NodeId::from_index(bound)) {
                        continue;
                    }
                    // An argument-position `impl` type's parameter.
                    if matches!(
                        ast.node(NodeId::from_index(bound)).kind,
                        Kind::PreciseCapture(_)
                    ) && ast.has_impl_params()
                        && ast.impl_param_source(NodeId::from_index(raw)).is_some()
                    {
                        return Err(self.error(
                            file,
                            NodeId::from_index(bound),
                            super::opaque::APIT_CAPTURE,
                        ));
                    }
                    let bound = self.bound_region(lower, NodeId::from_index(bound))?;
                    predicates.push(Predicate {
                        subject: Subject::Type(term),
                        bound,
                    });
                }
                continue;
            }
            let Some(subject) = def.and_then(|def| lower.declared_region(def)) else {
                continue;
            };
            for &bound in ast.list(generic.bounds) {
                let bound = self.bound_region(lower, NodeId::from_index(bound))?;
                predicates.push(Predicate {
                    subject: Subject::Region(subject),
                    bound,
                });
            }
        }
        for &raw in ast.list(item.where_clause) {
            let node = NodeId::from_index(raw);
            let ast = &self.k.files[file as usize].ast;
            let Kind::Where {
                has_binder,
                binders,
                subject,
                bounds,
            } = ast.node(node).kind
            else {
                return Err(self.error(file, node, UNSUPPORTED));
            };
            // A where-clause binder's lifetimes are the predicate's own
            // ([`super::quantified`]).
            if has_binder && !self.quantifiers {
                return Err(self.error(file, node, UNSUPPORTED));
            }
            let opened =
                has_binder.then(|| (self.binder_lifetimes(file, binders), lower.frame_depth()));
            let outer = match opened {
                Some(q) => lower.quantifier.replace(q),
                None => lower.quantifier.take(),
            };
            let done = self.where_predicates(lower, subject, bounds, &mut predicates);
            lower.quantifier = outer;
            done?;
        }
        Ok(predicates)
    }

    /// The outlives predicates of where-clause `subject: bounds`.
    fn where_predicates(
        &mut self,
        lower: &mut Lower<'_>,
        subject: NodeId,
        bounds: crate::syntax::ListId,
        predicates: &mut Vec<Predicate>,
    ) -> TResult<()> {
        let file = lower.file;
        {
            let ast = &self.k.files[file as usize].ast;
            let bounds: Vec<u32> = ast.list(bounds).to_vec();
            // Trait bounds are the parameters' built-in capabilities,
            // recorded when the parameters are declared.
            let bounds: Vec<u32> = bounds
                .into_iter()
                .filter(|&b| !self.is_trait_bound(file, NodeId::from_index(b)))
                .collect();
            if bounds.is_empty() {
                return Ok(());
            }
            let subject = if self.is_lifetime(file, subject) {
                Subject::Region(self.region(lower, subject, Some(subject))?)
            } else {
                // A quantified clause's subject is lowered canonically
                // in the semantic view.
                let canonical = self.semantics && lower.quantifier.is_some();
                let outer = std::mem::replace(&mut lower.canonical, canonical);
                let t = self.lower(lower, subject);
                lower.canonical = outer;
                let t = t?.as_canon().expect("declaration types are canonical");
                // The semantic view lists an outlives clause on any type
                // subject (`where u8: 'a`, `(u8, T): 'a`), as the
                // reference does.
                if self.semantics {
                    self.out
                        .semantic
                        .outlives_at
                        .insert(super::node_key(file, subject.index()), t);
                }
                Subject::Type(if canonical { self.env_subject(t) } else { t })
            };
            for bound in bounds {
                let bound = self.bound_region(lower, NodeId::from_index(bound))?;
                predicates.push(Predicate { subject, bound });
            }
        }
        Ok(())
    }

    /// The outlives predicates of a trait's or impl's header frame: its
    /// lifetime bounds and where-clauses, and a trait's lifetime
    /// supertraits as predicates of `Self` (`self_term`). Lowering
    /// failures are reported where the header is checked.
    pub(super) fn frame_predicates(
        &mut self,
        frame: &super::drops::ImplFrame,
        self_term: Option<TyId>,
    ) -> Vec<Predicate> {
        let file = self.k.defs[frame.self_def as usize].file;
        let mut nodes = Vec::new();
        let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
        lower.declare(frame.lifetimes.clone());
        let mut predicates = self
            .item_predicates(&mut lower, &frame.item)
            .unwrap_or_default();
        if let (Some(term), ItemKind::Trait { bounds, .. }) = (self_term, frame.item.kind) {
            let bounds: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
            for raw in bounds {
                let node = NodeId::from_index(raw);
                if self.is_trait_bound(file, node) {
                    continue;
                }
                if let Ok(bound) = self.bound_region(&mut lower, node) {
                    predicates.push(Predicate {
                        subject: Subject::Type(term),
                        bound,
                    });
                }
            }
        }
        predicates
    }

    /// Whether a bound names a trait rather than a lifetime.
    pub(super) fn is_trait_bound(&self, file: u32, bound: NodeId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        match ast.node(bound).kind {
            Kind::Bound { value, .. } => !self.is_lifetime(file, value),
            _ => false,
        }
    }

    /// The region of a lifetime bound; a trait bound is outside the
    /// profile.
    pub(super) fn bound_region(&mut self, lower: &mut Lower<'_>, bound: NodeId) -> TResult<Region> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        match ast.node(bound).kind {
            Kind::Bound {
                maybe: false,
                has_binder: false,
                value,
                ..
            } if self.is_lifetime(file, value) => self.region(lower, value, Some(value)),
            _ => Err(self.error(file, bound, UNSUPPORTED)),
        }
    }

    /// Whether a node is lifetime syntax (`'a`, `'static`, `'_`).
    /// Whether every bound of `bounds` is a lifetime.
    fn lifetimes_only(&self, file: u32, bounds: ListId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        ast.list(bounds)
            .iter()
            .all(|&raw| match ast.node(NodeId::from_index(raw)).kind {
                Kind::Bound { value, .. } => self.is_lifetime(file, value),
                // A `use<..>` bound names no trait either.
                kind => matches!(kind, Kind::PreciseCapture(_)),
            })
    }

    pub(super) fn is_lifetime(&self, file: u32, node: NodeId) -> bool {
        let text = &self.k.files[file as usize].text;
        matches!(self.k.files[file as usize].ast.node(node).kind, Kind::Name)
            && text[self.span(file, node).range()].starts_with('\'')
    }

    /// Marks the item parameters `ty` names outside its function pointers'
    /// own binders with `class`.
    /// Which of the first `count` item lifetimes `ty` names (a
    /// where-clause's view: projections' arguments included).
    pub(super) fn named_lifetimes(&self, ty: TyId, count: u32) -> Vec<bool> {
        let mut uses = vec![0u8; count as usize];
        self.mark_parameters(ty, BOUND, &mut uses);
        uses.into_iter().map(|u| u != 0).collect()
    }

    fn mark_parameters(&self, ty: TyId, class: u8, uses: &mut [u8]) {
        let types = &self.out.types;
        let mut stack = vec![(ty, 0u32)];
        while let Some((ty, depth)) = stack.pop() {
            match types.kind(ty) {
                TyKind::Reference {
                    region, referent, ..
                } => {
                    mark_region(region, depth, class, uses);
                    stack.push((referent, depth));
                }
                TyKind::Function { params, result, .. } => {
                    stack.extend(types.list(params).iter().map(|&p| (p, depth + 1)));
                    stack.push((result, depth + 1));
                }
                TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&t| (t, depth))),
                TyKind::Array { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => stack.push((elem, depth)),
                TyKind::Pointer { pointee, .. } => stack.push((pointee, depth)),
                TyKind::Adt { args, targs, .. } => {
                    for &raw in types.list(args) {
                        mark_region(Region::from_raw(raw), depth, class, uses);
                    }
                    stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
                }
                TyKind::ArrayN { elem, .. } => stack.push((elem, depth)),
                // The output and a where-clause name a projection's
                // lifetimes (rustc's `AllCollector`;
                // `method-lifetime-omitted`: `-> Self::Out<'a, 'b>` makes
                // both early, `method-where-not-use`: `where
                // Self::Out<'a>: Copy` makes `'a` early).
                TyKind::Projection { args, targs, .. } if class == OUTPUT || class == BOUND => {
                    for &raw in types.list(args) {
                        mark_region(Region::from_raw(raw), depth, class, uses);
                    }
                    stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
                }
                // The output names an opaque result's captured lifetimes
                // (rustc's `AllCollector`: an edition-2024 `impl Trait`
                // without `use<..>` captures every lifetime in scope, so
                // `fn f<'a>(x: &'static u8) -> impl Copy` makes `'a` early;
                // `use<'a>` names `'a`).
                TyKind::Opaque { args, .. } if class == OUTPUT => {
                    for &raw in types.list(args) {
                        mark_region(Region::from_raw(raw), depth, class, uses);
                    }
                }
                // A trait object names its lifetime bound and, under its
                // binder, its principal's lifetimes.
                TyKind::Dynamic {
                    shape,
                    args,
                    targs,
                    region,
                } => {
                    mark_region(region, depth, class, uses);
                    let inner = depth + types.object_level(types.list(shape));
                    for &raw in types.list(args) {
                        mark_region(Region::from_raw(raw), inner, class, uses);
                    }
                    stack.extend(types.list(targs).iter().map(|&t| (t, inner)));
                }
                // A projection constrains none of its lifetimes (rustc's
                // `ConstrainedCollector` skips projections).
                TyKind::Never
                | TyKind::Foreign { .. }
                | TyKind::Prim(_)
                | TyKind::FnItem { .. }
                | TyKind::Param { .. }
                | TyKind::ConstParam { .. }
                | TyKind::ConstValue { .. }
                | TyKind::Projection { .. }
                | TyKind::Opaque { .. }
                | TyKind::Closure { .. } => {}
            }
        }
    }

    /// Records an item's lifetime parameters and predicates when it has
    /// any.
    pub(super) fn record_generics(
        &mut self,
        def: u32,
        params: impl Iterator<Item = LifetimeParam>,
        predicates: Vec<Predicate>,
    ) {
        let out = &mut self.out;
        let first = out.lifetimes.len() as u32;
        out.lifetimes.extend(params);
        let preds = out.predicates.len() as u32;
        out.predicates.extend(predicates);
        let params = out.generics.get(&def).map_or((0, 0), |g| g.params);
        let generics = Generics {
            lifetimes: (first, out.lifetimes.len() as u32),
            outer: 0,
            predicates: (preds, out.predicates.len() as u32),
            variances: (0, 0),
            params,
        };
        if generics.lifetimes.0 != generics.lifetimes.1
            || generics.predicates.0 != generics.predicates.1
            || params.0 != params.1
        {
            out.generics.insert(def, generics);
        }
    }
}

impl Lower<'_> {
    /// The region of a declared lifetime in the innermost frame.
    fn declared_region(&self, def: u32) -> Option<Region> {
        let frame = self.frames.last()?;
        let &(_, index) = frame.lifetimes.iter().find(|slot| slot.0 == def)?;
        Some(Region::bound(0, index))
    }
}

impl Frame {
    fn new(lifetimes: Vec<(u32, u32)>) -> Frame {
        Frame {
            lifetimes,
            count: 0,
            candidates: None,
            elision: Elision::None,
            in_output: false,
            input_count: 0,
            unconstrained: false,
            declared: false,
            pointer: false,
        }
    }

    /// The index of declared lifetime `def`, the next one at its first use.
    fn number(&mut self, def: u32) -> u32 {
        let slot = (self.lifetimes.iter_mut())
            .find(|(d, _)| *d == def)
            .expect("the frame declares the lifetime");
        if slot.1 == NONE {
            slot.1 = self.count;
            self.count += 1;
            self.unconstrained |= self.in_output;
        }
        slot.1
    }
}

/// The signature of a function item type.
pub fn signature_of(types: &super::ty::Types, item: TyId) -> TyId {
    match types.kind(item) {
        TyKind::FnItem { sig, .. } => sig,
        _ => unreachable!("a function item type"),
    }
}

/// How [`Cx::record_nodes_in`] normalizes a declaration's source types.
#[derive(Clone, Copy)]
pub(super) enum Norms<'e> {
    /// Under no assumptions, impls ready as they are.
    Plain,
    /// Under a signature's assumptions, keeping its regions.
    Keeping(&'e [super::traits::TraitRef]),
    /// A declaration's, from its [`Firsts`] lowering's normal forms, else
    /// an impl's member's ([`Cx::firsts_normal`]).
    Firsts(&'e Firsts),
}
