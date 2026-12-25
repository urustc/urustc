//! Concrete instances: the demanded instantiations of generic bodies,
//! discovered after every template proof and before lowering.
//!
//! Discovery is a depth-first walk with an explicit stack from the
//! entry (then the unit's other roots), over the values of each concrete
//! body in body order: a value of a generic function item type demands
//! the instance its use-site identity names, and a value naming an
//! ordinary function, constant or static visits that body once. A new
//! instance takes the next index after the ordinary concrete bodies and
//! is walked at once (preorder), so the numbering is the construction
//! order, never a rendering of types. A repeated identity reuses its
//! first instance; at most [`MAX_ACTIVE`] instances of one declaration
//! may be on the walk at once, and [`MAX_INSTANCES`] overall.
//!
//! A use's identity is its complete instance identity: the item with its
//! early lifetime arguments and its type and const arguments, regions
//! included. Type checking's argument types are region-insensitive, so
//! the regions come from the region check's retained facts: the region
//! type the use's path evaluated (its early arguments and each argument
//! region a fresh variable of the template body), canonical
//! ([`crate::regions::ident`]): each variable a requirement path makes
//! outlive `'static` is `'static` and every other region a token of its
//! graph number. Inside an instance, the use's parameters are the
//! instance's arguments with their regions erased, so two calls `D(&mut
//! a, 7u8)` and `D(&mut b, 8u8)` are two instances, while one call in a
//! template is one instance for every instance of the template whose
//! arguments differ only in regions. A use without facts (a unit test's
//! crate) is identified by its erased type. A trait member use that
//! selects an impl's member keeps the trait use's regions: its identity
//! under the instance's arguments, opaque types revealed (their hidden
//! types' regions `'static`), binds the impl's parameters by matching the
//! impl's trait arguments, an unmatched one erased
//! (`Walk::member_identity`; `trait-method-value-lifetime- copies`).
//! Lowering finds a use's instance by its value ([`Mono::of_value`]).
//!
//! After a body's values, its selected cleanup dependencies follow: the
//! glue recipes its plan's destructions run, the last first, each by its
//! components (the custom destructor, then the fields' recipes in
//! order). A generic aggregate's destructor demands the method instance
//! of its recipe's identity, regions included ([`crate::regions::ident`],
//! the same canonical regions as a use's); an ordinary destructor's body
//! is walked once.
//!
//! An instance's body is a copy of its template's BodyIR with every type
//! substituted and its regions erased (one memoized substitution per
//! instance), and each const parameter read replaced by its scalar
//! value. The copies are appended to the crate's bodies, so the
//! destruction planner and the lowering consume them as ordinary bodies.

mod callable;
mod callmember;
mod destroy;
mod generated;
mod implcall;
mod object;
mod relay;
pub mod share;
mod trace;
pub mod views;

pub use callable::CALLABLE_SLOT;
pub use object::{ObjectTable, ObjectUse};
pub use share::External;
use share::Sharing;
pub use trace::{Event, Trace};

use crate::bodies::{Bodies, BodyKind, Place, ProjKind, Rvalue, StmtKind};
use crate::drops::{Op, Plan};
use crate::drops::{RecipeKind, Recipes};
use crate::lower::{LResult, LowerError};
use crate::names::{Crate, DefKind, FxMap, NONE};
use crate::regions::facts::Retained;
use crate::regions::ident::Idents;
use crate::regions::rty::RTy;
use crate::types::ty::{self, List, Subst, TyId, TyKind};
use crate::types::{Bits, Scalar, Typed};

/// The most instances of one declaration active on the walk at once.
pub const MAX_ACTIVE: u32 = 128;
/// The most instantiated bodies overall (the floor; [`Bounds`]).
pub const MAX_INSTANCES: usize = 100_000;
/// The most values the dependency walk may visit (the floor).
pub const MAX_WORK: u64 = 1_000_000;

/// The walk's resource bounds: instantiation's, or linear in the walked
/// graph's size for a larger one (a whole-source graph: the compiler's
/// own demands 188k instances and 6.7M work from 58k bodies and 1.5M
/// values, 3.2 and 4.6 per unit), so a bound still stops a runaway
/// demand, never a large input's proportionate one.
#[derive(Clone, Copy)]
pub(crate) struct Bounds {
    pub instances: usize,
    pub work: u64,
    /// The graph's templates and their values.
    bodies: usize,
    values: u64,
}

impl Bounds {
    /// The bounds for `b`: wider for a crate Cargo builds, which may use
    /// many instances of a library's few bodies.
    fn of(k: &Crate, b: &Bodies) -> Bounds {
        Bounds {
            instances: (k.room(MAX_INSTANCES as u64) as usize).max(8 * b.bodies.len()),
            work: k.room(MAX_WORK).max(16 * b.values.len() as u64),
            bodies: b.bodies.len(),
            values: b.values.len() as u64,
        }
    }

    /// Counts a template of `values` values decoded at a demand
    /// ([`Walk::absorb`]) in the walked graph.
    fn grow(&mut self, values: usize) {
        self.bodies += 1;
        self.values += values as u64;
        self.instances = self.instances.max(8 * self.bodies);
        self.work = self.work.max(16 * self.values);
    }
}

const GROWING: &str = "recursive generic instantiation exceeds 128 active instances";
const TOO_LONG: &str = "generic instantiation exceeds the type length limit";
const TOO_MANY: &str = "generic instantiation exceeds its instance limit";
const WORK_LIMIT: &str = "generic instantiation exceeds its work limit";
const UNRESOLVED_MEMBER: &str =
    "trait obligation requires an unambiguous matching assumption or implementation";
const CLEANUP_LIMIT: &str = "cleanup dependency discovery exceeds its work limit";
const RECURSIVE_OPAQUE: &str = "recursive type has infinite size";

/// One concrete instance.
#[derive(Clone, Copy, Debug)]
pub struct Instance {
    pub def: u32,
    /// The instance's body, or [`NONE`] for a constructor.
    pub body: u32,
    /// Its index in the concrete body list (`rg.D.iB`).
    pub index: u32,
    /// The instance's erased function item type.
    pub item: TyId,
    /// Its identity arguments, which its body's identities take: its
    /// type and const arguments as erased region types.
    pub ident: List,
}

/// A closure call adapter: it takes its subject by the call trait's
/// receiver (`&S` for `Fn`, `&mut S` for `FnMut`, `S` for `FnOnce`),
/// reaches the closure through the subject's `depth` references and
/// calls the closure's body `closure`.
#[derive(Clone, Copy, Debug)]
pub struct Adapter {
    pub trait_kind: u8,
    pub subject: TyId,
    pub closure: u32,
    pub depth: u32,
    /// The drop recipe of an owned subject the adapter destroys after
    /// the call, or [`NONE`].
    pub drop: u32,
    /// Whether an owned subject is passed by its address: a source
    /// core's `FnOnce` object slot, which moves the subject out of the
    /// object's data ([`Walk::call_once_slot`]).
    pub indirect: bool,
}

/// The selected instances.
#[derive(Default)]
pub struct Mono {
    /// The imported functions called by their providers' symbols, each
    /// with the signature its declaration lowers ([`Walk::body`]).
    pub declared: FxMap<u32, TyId>,
    /// The closure call adapters by instance.
    pub adapters: FxMap<u32, Adapter>,
    /// Whether an instance reads an aggregate const parameter's value,
    /// which [`Walk::scalar`] cannot materialize.
    pub aggregate_const: bool,
    pub instances: Vec<Instance>,
    /// A generic function item type of a concrete body to its first
    /// instance (a use without its value's entry).
    pub of_type: FxMap<TyId, u32>,
    /// A demanding function item value (its index in the crate's values)
    /// to its instance.
    pub of_value: FxMap<u32, u32>,
    /// The first instance body.
    pub first_body: u32,
    /// Per body before `first_body`, whether it is a template.
    pub template: Vec<bool>,
    /// Per body from `first_body`, its instance.
    pub body_instances: Vec<u32>,
    /// A glue recipe of a generic aggregate to its destructor's instance.
    pub drop_of: FxMap<u32, u32>,
    /// The instances of generic associated constants: the selected
    /// constant and its copied initializer body. Instance `i` reads as
    /// the constant `k.defs.len() + i`.
    pub const_inits: Vec<(u32, u32)>,
    /// The initializer instance of each imported static whose value
    /// travels as one that a constant may read, by static.
    pub static_inits: crate::names::FxMap<u32, u32>,
    /// Each instance's selected arguments, by instance: a source core's
    /// template reads the instance as its generic constant over them
    /// ([`crate::metadata::template`]).
    pub const_args: Vec<List>,
    /// The object uses of body values, by value index.
    pub objects: FxMap<u32, ObjectUse>,
    /// The concrete types' object tables, in discovery order.
    pub tables: Vec<ObjectTable>,
    /// Per library comparison instance, its procedure's demands.
    pub lib_callees: FxMap<u32, LibProc>,
    /// `(concrete, object)` (regions erased) to its table.
    pub table_of: FxMap<(TyId, TyId), u32>,
    /// Per object (regions erased), its slots.
    pub layouts: FxMap<TyId, Vec<object::Slot>>,
    /// Per object (regions erased) of a crate compiled apart, its
    /// views.
    pub views: FxMap<TyId, Vec<views::View>>,
    /// Per called `(object, slot)` whose method takes `self` by a struct
    /// (`Box<Self>`, `Pin<&mut Self>`): that struct over a sized type,
    /// how the slot's procedures take it.
    pub receivers: FxMap<(TyId, u32), TyId>,
    /// Per procedure of a vtable slot whose impl tracks its caller, its
    /// function item type: the slot of an untracked trait method holds
    /// its reification shim.
    pub tracked_slots: FxMap<u32, TyId>,
    /// A callee value of a type with its own callable impl (by value
    /// index) to the impl method's procedure and the arguments' tuple
    /// type ([`implcall`]).
    pub impl_calls: FxMap<u32, (u32, TyId)>,
    /// A `type_id` callee value (by value index) to its type argument's
    /// identity hash under the instance's identity arguments
    /// ([`crate::types::typeid`]): erasure merges what identities keep
    /// apart (`for<'a> fn(&'a u8)` and `fn(&'static u8)`).
    pub type_ids: FxMap<u32, u128>,
    /// Per drop glue callee value ([`crate::types::Typed::drop_glue`]), the
    /// recipe destroying its referent, or [`NONE`] when none runs code.
    pub drop_glue: FxMap<u32, u32>,
    /// Per drop glue callee value of a slice whose elements' destruction
    /// runs code, the element recipe and stride: its call destroys each
    /// element over the wide pointer's length. A recipe that takes the
    /// pointer's metadata (the slice's own, a struct's with an unsized
    /// tail: the language profile) is called with it.
    pub slice_glue: FxMap<u32, (u32, u64)>,
    /// Per drop glue callee value of an object or an object-tailed
    /// struct, the referent type and its sized fields' recipes
    /// ([`crate::drops::Recipes::object_tail_parts`]): the call destroys
    /// those, then the tail through the wide pointer's table's destructor
    /// entry (`Rc<dyn Tr>`'s `drop_in_place(&mut inner.value)`).
    pub object_glue: FxMap<u32, (TyId, Vec<u32>)>,
    /// The `Clone::clone` callee values of a `Copy` closure, tuple or
    /// function: the call copies its referent. A closure or tuple with
    /// captures or elements of other types (rustc-demangle's
    /// `from_fn(move || ..)` over a `Map`) lists each such leaf, which
    /// the copy's field then takes ([`CloneLeaf`]).
    pub copy_clones: FxMap<u32, Vec<CloneLeaf>>,
    /// The instance of std's `lang_start::<T>` the entry calls, or
    /// [`NONE`].
    pub entry_start: u32,
    /// The instances that a library the unit is linked with has compiled
    /// ([`share`]): the unit declares them.
    pub external: FxMap<u32, External>,
    /// The other instances that have a key, a library's to list for its
    /// clients.
    pub keys: Vec<(u64, u32)>,
    /// The number of ordinary concrete bodies: the first instance's
    /// number.
    pub ordinary: u32,
    /// The walk's collection trace ([`trace`]).
    pub trace: Trace,
    /// `main`'s instance when it defines an opaque result (`fn main()
    /// -> impl Termination`, lowered only as an instance), or [`NONE`].
    pub entry_main: u32,
}

/// std's start function the entry roots: `start::<result>`, whose
/// `result` implements `termination` (rustc's E0277 for `main`).
#[derive(Clone, Copy, Debug)]
pub struct StartRoot {
    pub start: u32,
    pub result: TyId,
    pub termination: u32,
}

/// The reference's message for a `main` result without a `Termination`
/// implementation.
const NOT_TERMINATION: &str = "main result does not implement the actual Source Termination trait";

/// A field of rustc's builtin `Clone` of a closure or tuple that is not
/// `Copy`.
#[derive(Default)]
pub struct CloneLeaf {
    /// Its path of field indices through nested closures and tuples.
    pub path: Box<[u32]>,
    /// Its type's `Clone::clone`.
    pub target: u32,
    /// What its unwinding destroys under `--panic=unwind`: the fields
    /// cloned before it, a nested tuple as one once complete, in order,
    /// each the recipe of its destruction and its offset.
    pub cloned: Vec<(u32, u64)>,
}

/// The leaves of a builtin `Clone` found so far, and the next one's path
/// and the fields cloned before it ([`CloneLeaf`]).
#[derive(Default)]
struct CloneLeaves {
    leaves: Vec<CloneLeaf>,
    path: Vec<u32>,
    cloned: Vec<(u32, u64)>,
}

impl Mono {
    /// Each constant instance's selected constant and arguments, by
    /// instance ([`Mono::const_args`]).
    pub fn const_instances(&self) -> Vec<(u32, List)> {
        self.const_inits
            .iter()
            .zip(&self.const_args)
            .map(|(&(selected, _), &args)| (selected, args))
            .collect()
    }

    /// The instance of a body at or after [`Mono::first_body`].
    pub fn body_instance(&self, at: usize) -> Option<u32> {
        let i = (at as u32).checked_sub(self.first_body)?;
        Some(self.body_instances[i as usize])
    }
}

/// A library comparison instance's procedure's demands.
#[derive(Clone, Debug)]
pub struct LibProc {
    pub body: crate::types::CmpBody,
    /// The procedures its body calls in order
    /// ([`crate::types::Typed::cmp_callees`]): an ordinary definition or
    /// [`crate::lowered::SYM_INST`] plus an instance.
    pub callees: Vec<u32>,
    /// The drop recipe of a by-value helper's `Self` that needs drop (its
    /// unchosen inputs are dropped), else [`NONE`].
    pub drop: u32,
}

struct Frame {
    body: u32,
    next: u32,
    /// The walked instance, or [`NONE`].
    inst: u32,
    /// Without an instance, the identity arguments of the constant
    /// instance it walks (its selected erased arguments), else empty.
    ident: List,
    /// Its trace segment, once walked ([`trace`]); [`NONE`] before.
    seg: u32,
    /// The pending constants' count when its walk began: those past it
    /// are its own, evaluated at its end.
    const_mark: u32,
    /// The constant key of a body's constant it evaluates, or [`NONE`]
    /// once its object uses are deferred to its user.
    constant: u32,
    /// The trace segment of the object table it is selecting, or
    /// [`NONE`] ([`trace`]).
    table_seg: u32,
    /// Once the values are walked, the recipes whose cleanup dependencies
    /// remain (the last first).
    cleanup: Option<Vec<u32>>,
    /// Once a use needs them, the source node of each of the body's
    /// values.
    sources: Option<Vec<u32>>,
    /// The object tables the body unsizes to and the upcasts it first
    /// demands, selected once its values are walked.
    objects: Option<Box<object::ObjectEnd>>,
    /// The generic closure instances its calls demand (value, closure,
    /// type), demanded after its other demands, the last first.
    closures: Vec<(usize, u32, TyId, u32)>,
    /// Whether its concrete closures' adapters are demanded.
    adapted: bool,
    /// Whether the constant evaluator may run its body
    /// ([`Walk::evaluated`]).
    konst: bool,
    /// The recipes its drop glue calls destroy by, whose cleanup
    /// dependencies follow its own drops'.
    glue: Vec<u32>,
    /// For a library comparison instance's procedure, its callees left
    /// to demand, each walked before the next.
    library: Option<Box<LibFrame>>,
}

/// A library comparison instance's walk: its callees
/// ([`crate::types::Typed::cmp_callees`]) demanded in order, the last
/// first in `callees`, the procedures they name so far in `syms`.
struct LibFrame {
    inst: u32,
    body: crate::types::CmpBody,
    callees: Vec<TyId>,
    syms: Vec<u32>,
    /// Once the callees are demanded, the drop recipe's cleanup
    /// dependencies left to discover.
    cleanup: Option<(u32, Vec<u32>)>,
}

impl Frame {
    fn new(body: u32, inst: u32) -> Frame {
        Frame {
            body,
            next: 0,
            inst,
            ident: List::EMPTY,
            seg: NONE,
            const_mark: 0,
            constant: NONE,
            table_seg: NONE,
            cleanup: None,
            sources: None,
            objects: None,
            closures: Vec::new(),
            adapted: false,
            konst: false,
            glue: Vec::new(),
            library: None,
        }
    }
}

struct Walk<'a> {
    k: &'a Crate,
    typed: &'a mut Typed,
    b: &'a mut Bodies,
    out: Mono,
    /// Per definition, its ordinary or template body, or [`NONE`].
    body_of: Vec<u32>,
    init_of: Vec<u32>,
    /// Per closure, its body.
    closure_body: Vec<u32>,
    visited: Vec<bool>,
    /// A destructor's `(method, aggregate identity)` to instance.
    identity: FxMap<(u32, RTy), u32>,
    /// A use's identity (a function item region type) to instance.
    items: FxMap<RTy, u32>,
    /// A generic closure's erased type to instance, and whether its
    /// demand is split from its adapters' ([`Self::split`]).
    closure_items: FxMap<(TyId, bool), u32>,
    /// Per instance, the closures among its type arguments whose demand
    /// under it the reference keys apart from a call adapter's
    /// ([`crate::regions::ident::Idents::split_closures`]).
    split: FxMap<u32, Vec<u32>>,
    /// A closure call adapter's call trait and erased subject to instance.
    adapter_items: FxMap<(u8, TyId), u32>,
    /// The identities' region types over the region check's retained
    /// facts.
    id: Idents<'a>,
    /// Per definition, its instances on the walk.
    active: FxMap<u32, u32>,
    /// The written out length of each type, for its limit.
    lengths: crate::types::length::Lengths,
    /// The ordinal of each const parameter definition.
    const_index: FxMap<u32, u32>,
    /// How many of [`Typed::imported_templates`] are bodies, and the
    /// imported definitions whose bodies were demanded ([`Walk::body`]).
    absorbed: usize,
    asked: FxMap<u32, ()>,
    /// The types scanned for an object type ([`Walk::objects`]).
    scanned: usize,
    /// The current instance's substitution memo.
    memo: FxMap<TyId, TyId>,
    /// The arguments last substituted and the parts done under them.
    kept: (Vec<TyId>, crate::types::ty::Kept),
    /// The member each trait member item selected
    /// ([`Walk::resolve_member`]).
    resolved: FxMap<TyId, TyId>,

    /// The instance type of each template type under each argument list
    /// a body was copied with ([`Walk::copied_ty`]): the bodies of one
    /// impl share their template types and their instances' arguments.
    shared: FxMap<(TyId, List), TyId>,
    /// Reusable scratch buffers for [`Walk::copy_body`].
    copy_args: Vec<TyId>,
    assoc_args: Vec<TyId>,
    /// A selected associated constant, its erased arguments and whether
    /// an imported template reads it to its instance key (an imported
    /// constant's reads by its provider's templates share an instance
    /// of their own, as the reference's do, version 24).
    const_keys: FxMap<(u32, List, bool), u32>,
    /// The associated constant initializers demanded, walked after the
    /// roots in demand order.
    const_walks: Vec<u32>,
    /// A constant instance's copied body to its identity arguments.
    const_idents: FxMap<u32, List>,
    /// A constant instance's copied body to its constant key.
    const_key_of: FxMap<u32, u32>,
    /// Each pending initializer's place in `const_walks` (a demand moves
    /// it: [`Walk::queue_const`]); the first demand's body evaluates it
    /// ([`trace`]).
    const_pos: FxMap<u32, u32>,
    /// The pending constants' count when the frame walking now began.
    const_floor: u32,
    /// The trace segment of the frame walking now, and the instances
    /// recorded in the trace so far.
    seg: u32,
    traced: u32,
    /// The compile-time function values of the walked `const_eval_select`
    /// calls (body, instance, value), demanded after every other walk for
    /// constant evaluation alone (lowering demands the runtime one), and
    /// how many are ([`Walk::compile_time_arms`]).
    const_arms: Vec<(u32, u32, usize)>,
    arms_done: usize,
    /// The calls that name imported instances, in a client compiled
    /// apart ([`relay`]).
    direct_calls: Vec<relay::Call>,
    /// The value [`Walk::walk_arm`] demands as a call's.
    forced: usize,
    /// Whether the constant evaluator may run the walked frame's body
    /// ([`Walk::evaluated`]): it then needs the bodies of the functions
    /// the frame names, a provider-compiled one's too.
    konst: bool,
    ordinary: u32,
    work: u64,
    pub(crate) bounds: Bounds,
    /// A deferred aggregate instantiation failure.
    error: Option<LowerError>,
    /// The callee values of the walked bodies' calls.
    callees: FxMap<u32, ()>,
    /// The function items assembly blocks name by `sym`, demanded where
    /// they are evaluated (rustc collects an `InlineAsm` terminator's
    /// `SymFn` operand as a function use).
    asm_syms: FxMap<u32, ()>,
    plan: &'a mut Plan,
    drop_scratch: crate::drops::Scratch,
    copy: crate::ownership::CopyTable,
    /// The recipes whose cleanup dependencies are discovered.
    expanded: FxMap<u32, ()>,
    cleanup_work: u64,
    /// Each opaque declaration's hidden type as an identity (regions
    /// `'static`), imported once on first use.
    hidden: Vec<RTy>,
    /// Per object, the objects its upcasts demand, in demand order, and
    /// its tables in creation order.
    upcasts: FxMap<TyId, Vec<TyId>>,
    tables_of: FxMap<TyId, Vec<u32>>,
    /// Per object, method and trait arguments ([`object::Slot::args`]),
    /// its slot.
    slot_of: FxMap<(TyId, u32, crate::types::ty::List), u32>,
    /// Per auto trait and concrete type, whether it holds (a vacant
    /// slot's where-clause, decided once).
    autos: FxMap<(u32, TyId), bool>,
    /// Per source trait, concrete goal and impl depth, whether a vacant
    /// slot's where-clause selects an impl whose conditions hold (a goal
    /// DAG's shared subgoals are decided once).
    holds: FxMap<(u32, List, u32), bool>,
    /// The table whose slots are being selected and its object closure's
    /// applications at its concrete type (instantiated once per table).
    table_apps: (u32, Vec<List>),
    /// Whether the program has an object type at all: a program without
    /// one skips every object use check.
    objects: bool,
    /// Whether the session unwinds (`--panic=unwind`).
    unwind: bool,
    /// [`Session::checks`] and [`Session::copies`].
    checks: bool,
    copies: bool,
    /// What the unit shares instances by, if it does.
    sharing: Option<Sharing>,
    /// Per type, whether its destruction reaches an `AsyncDrop` impl
    /// ([`destroy`]).
    async_drops: FxMap<TyId, bool>,
}

/// Whether a unit shares instances with other crates ([`share`]).
#[derive(Clone, Copy)]
pub enum Share<'a> {
    No,
    /// With the libraries it is linked with.
    Program,
    /// And with its own clients, as the library of this name and
    /// disambiguator.
    Library(&'a str, &'a str),
}

impl Share<'_> {
    fn of(self, k: &Crate, modes: (bool, bool)) -> Option<Sharing> {
        let library = match self {
            Share::No => return None,
            Share::Program => None,
            Share::Library(name, disambiguator) => Some((name, disambiguator)),
        };
        Some(Sharing::new(k, library, modes))
    }
}

/// What the session decides of the instances.
#[derive(Clone, Copy)]
pub struct Session<'a> {
    /// Whether instances are keyed by their erased types.
    pub erased: bool,
    /// Whether it unwinds (`--panic=unwind`).
    pub unwind: bool,
    /// Whether its integer arithmetic checks for overflow: a provided
    /// function that inherits the choice is an instance where its
    /// provider made another.
    pub checks: bool,
    /// Whether it is optimized: it compiles its own copies of the small
    /// provided functions it calls ([`crate::metadata::HEAD_COPIED`]).
    pub copies: bool,
    pub share: Share<'a>,
}

/// What a unit's instances are demanded from.
pub struct Roots<'a> {
    /// The functions it must hold, the entry first.
    pub demanded: &'a [u32],
    /// Those it provides to other crates.
    pub provided: &'a [u32],
    pub start: Option<StartRoot>,
}

/// Selects and builds the concrete instances demanded from the roots.
pub fn instantiate(
    k: &Crate,
    typed: &mut Typed,
    b: &mut Bodies,
    plan: &mut Plan,
    retained: Option<&mut Retained>,
    Session {
        erased,
        unwind,
        checks,
        copies,
        share,
    }: Session<'_>,
    Roots {
        demanded: roots,
        provided,
        start,
    }: Roots<'_>,
) -> LResult<Mono> {
    let mut own = None;
    let retained = match retained {
        Some(retained) => retained,
        None => own.insert(Retained::empty()),
    };
    let mut canon = crate::regions::ident::Canon::default();
    let mut id = match erased {
        true => retained.erased_idents(&mut canon),
        false => retained.idents(),
    };
    plan.settle(k, typed, b)?;
    let copy = crate::ownership::CopyTable::new(typed);
    let mut drop_scratch = crate::drops::Scratch::default();
    crate::drops::plan_bodies_into(
        k,
        typed,
        b,
        plan,
        &copy,
        &mut id,
        List::EMPTY,
        &mut drop_scratch,
        false,
    )?;
    let n = b.bodies.len();
    let mut body_of = vec![NONE; k.defs.len()];
    let mut init_of = vec![NONE; k.defs.len()];
    let mut template = vec![false; n];
    let mut closure_body = vec![NONE; typed.closures.recs.len()];
    let mut ordinary = 0;
    let functions = typed.function_constants();
    for (at, body) in b.bodies.iter().enumerate() {
        // A function defining an opaque result is lowered only as
        // instances, like a generic one.
        let generic = !typed.params_of(body.def).is_empty()
            || matches!(body.kind, BodyKind::Function { .. }) && typed.reveals_result(body.def);
        // An imported source-core body is a template: its client calls
        // demand instances of it.
        let generic = generic || k.imported.contains(body.def);
        // So is a generated body ([`generated`]).
        let generic = generic
            || body.closure != NONE
                && typed.types.closures[body.closure as usize]
                    .generated
                    .is_some();
        template[at] = generic;
        // An associated constant's initializer is evaluated on demand,
        // not an ordinary concrete body, unless its value is a function's
        // address (`definition-readiness/generic-callable-*`). An
        // outlined inline constant's body is a constant's
        // ([`crate::bodies::InlineBody`]), keyed after the definitions; a
        // non-generic holder's is an ordinary concrete body, as a named
        // constant's is.
        if body.inline != NONE {
            ordinary += u32::from(!generic);
            continue;
        }
        ordinary += u32::from(
            !generic && (!typed.is_assoc_const(k, body.def) || functions.contains_key(&body.def)),
        );
        // A closure's body is its own, not its owner's.
        if body.closure != NONE {
            closure_body[body.closure as usize] = at as u32;
            continue;
        }
        if let Some(slot) = match body.kind {
            BodyKind::Function { .. } => body_of.get_mut(body.def as usize),
            BodyKind::Initializer(_) => init_of.get_mut(body.def as usize),
        } {
            *slot = at as u32;
        }
    }
    // So are the const arguments with a lifetime proof, and the
    // reference's suppressed inline constants (`known-zero`).
    ordinary += typed.lifetime_anons;
    ordinary += b.inlines.iter().filter(|i| i.suppressed).count() as u32;
    // Non-generic tuple constructors are ordinary concrete bodies too (an
    // imported struct's are instances; a source client's own are numbered
    // here though their uses are instances: [`source_client`]).
    ordinary += own_constructors(k, typed);
    let mut const_index = FxMap::default();
    for p in &typed.params {
        if let TyKind::ConstParam { index, .. } = typed.types.kind(p.term) {
            const_index.insert(p.def, index);
        }
    }
    let scanned = typed.types.len();
    let objects =
        (0..scanned).any(|t| matches!(typed.types.kind(t as TyId), TyKind::Dynamic { .. }));
    let absorbed = typed.imported_templates.len();
    // The outlined inline constants are the first constant keys after
    // the definitions: each reads as its body, or as an instance of it.
    let mut const_inits = Vec::new();
    for ib in &b.inlines {
        init_of.push(ib.body);
        const_inits.push((ib.holder, ib.body));
    }
    let const_args = vec![List::EMPTY; const_inits.len()];
    let bounds = Bounds::of(k, b);
    let sharing = share.of(k, (checks, unwind));
    let sources = sharing.iter().flat_map(|s| s.sources());
    typed.asked.0 = sources.copied().collect();
    typed.form_instances(true);
    typed.types.keep_erased();
    let mut walk = Walk {
        k,
        typed,
        b,
        unwind,
        checks,
        copies,
        sharing,
        out: Mono {
            first_body: n as u32,
            template,
            entry_start: NONE,
            entry_main: NONE,
            const_inits,
            static_inits: Default::default(),
            const_args,
            ordinary,
            trace: Trace {
                segments: vec![Vec::new()],
                ..Trace::default()
            },
            ..Mono::default()
        },
        body_of,
        init_of,
        closure_body,
        visited: vec![false; n],
        identity: FxMap::default(),
        items: FxMap::default(),
        closure_items: FxMap::default(),
        split: FxMap::default(),
        adapter_items: FxMap::default(),
        id,
        active: FxMap::default(),
        lengths: Default::default(),
        const_index,
        absorbed,
        asked: FxMap::default(),
        scanned,
        memo: FxMap::default(),
        kept: Default::default(),
        resolved: FxMap::default(),
        shared: FxMap::default(),
        copy_args: Vec::new(),
        assoc_args: Vec::new(),
        const_keys: FxMap::default(),
        const_walks: Vec::new(),
        const_idents: FxMap::default(),
        const_key_of: FxMap::default(),
        const_pos: FxMap::default(),
        const_floor: 0,
        seg: 0,
        traced: 0,
        const_arms: Vec::new(),
        arms_done: 0,
        direct_calls: Vec::new(),
        forced: usize::MAX,
        konst: false,
        ordinary,
        work: 0,
        bounds,
        error: None,
        callees: FxMap::default(),
        asm_syms: FxMap::default(),
        plan,
        drop_scratch,
        copy,
        expanded: FxMap::default(),
        cleanup_work: 0,
        hidden: Vec::new(),
        upcasts: FxMap::default(),
        tables_of: FxMap::default(),
        slot_of: FxMap::default(),
        autos: FxMap::default(),
        holds: FxMap::default(),
        table_apps: (NONE, Vec::new()),
        objects,
        async_drops: FxMap::default(),
    };
    for (n, &root) in roots.iter().enumerate() {
        let at = walk.body(root)?;
        if at != NONE && !walk.templated(at) {
            walk.walk(at)?;
        }
        // std's entry: `lang_start::<T>` follows `main`, as rustc's
        // collector roots the start function after the entry. A `main`
        // defining an opaque result is its own instance first.
        if n == 0
            && let Some(start) = start
        {
            if at != NONE && walk.templated(at) && walk.typed.params_of(root).is_empty() {
                walk.out.entry_main = walk.main_instance(root)?;
            }
            walk.out.entry_start = walk.entry_start(start)?;
        }
    }
    // A constant's or static's initializer is evaluated on demand, after the
    // functions' instances (`mixed-variance-still-infers-local-lifetime`),
    // the last demanded first (the reference's numbering).
    while let Some(at) = walk.next_const(0) {
        walk.walk(at)?;
    }
    // Every closed constant and static initializer is evaluated, used or
    // not: an unused one's demands are walked last, so their instances
    // number after every used one's. An imported one is a template.
    for def in k.own_defs() {
        if !matches!(k.defs[def as usize].kind, DefKind::Const | DefKind::Static)
            || walk.typed.is_assoc_const(k, def)
        {
            continue;
        }
        let at = walk.init_of[def as usize];
        if at == NONE || walk.templated(at) || walk.visited[at as usize] {
            continue;
        }
        walk.walk(at)?;
        while let Some(at) = walk.next_const(0) {
            walk.walk(at)?;
        }
    }
    // A `const_eval_select` call's compile-time function is instantiated
    // last, its instances numbered after every other (the reference's
    // runtime numbering), for the constant evaluator to call.
    walk.compile_time_arms()?;
    // A source core's provided functions are walked last: their
    // instances number after every one the unit's own roots demand.
    for &root in provided {
        let at = walk.body(root)?;
        if at != NONE && !walk.templated(at) {
            walk.walk(at)?;
            while let Some(at) = walk.next_const(0) {
                walk.walk(at)?;
            }
        }
    }
    walk.compile_time_arms()?;
    if let Some(error) = walk.error {
        return Err(error);
    }
    walk.forward_relays();
    let Walk { typed, out, .. } = walk;
    typed.form_instances(false);
    typed
        .instantiate_own_records()
        .map_err(|e| LowerError::new(e.file, e.offset, e.message))?;
    crate::types::layout::extend(&typed.types, &typed.adts, k, &mut typed.layouts)
        .map_err(|e| LowerError::new(e.file, e.offset, e.message))?;
    Ok(out)
}

/// The number of the crate's non-generic tuple constructors.
fn own_constructors(k: &Crate, typed: &Typed) -> u32 {
    let mut count = 0;
    let adts = &typed.adts;
    for (r, a) in adts.adts.iter().enumerate() {
        let generic = match typed.types.kind(a.ty) {
            TyKind::Adt { def, .. } => !typed.params_of(def).is_empty() || k.imported.contains(def),
            _ => false,
        };
        if generic || adts.template_of(r as u32) != r as u32 {
            continue;
        }
        for v in &adts.variants[a.first as usize..(a.first + a.count) as usize] {
            count += u32::from(v.ctor != NONE && v.shape == crate::syntax::Shape::Tuple);
        }
    }
    count
}

/// Stops the client at an instance of imported function `def` whose
/// template its provider refused, or at a read of an imported constant
/// it could not transport ([`crate::types::imported`] declares a
/// trait's and a type's members without stopping).
fn refuse_imported(k: &Crate, def: u32) {
    use crate::metadata::{BodyRef, Decl};
    let missing = match k.imported.decl(def) {
        Some((
            _,
            Decl::Function {
                body: BodyRef::Refused(missing),
                ..
            }
            | Decl::Opaque { missing, .. },
        )) => missing,
        _ => return,
    };
    crate::diagnostics::give_up(missing);
}

impl Walk<'_> {
    /// Walks concrete body `root` and everything it demands.
    fn walk(&mut self, root: u32) -> LResult<()> {
        if (root as usize) < self.visited.len() {
            if self.visited[root as usize] {
                return Ok(());
            }
            self.visited[root as usize] = true;
        }
        let mut frame = Frame::new(root, NONE);
        frame.ident = self.const_idents.get(&root).copied().unwrap_or(List::EMPTY);
        self.walk_frame(root, frame)
    }

    /// The identity arguments `frame`'s template identities take: its
    /// instance's, or its constant instance's (a generic associated or
    /// inline constant's copy names `ident::<T>` under its own
    /// arguments, not the first copy's).
    fn ident_args(&self, frame: &Frame) -> List {
        match frame.inst {
            NONE => frame.ident,
            inst => self.out.instances[inst as usize].ident,
        }
    }

    /// Instantiates the compile-time functions of the `const_eval_select`
    /// calls walked since the last call.
    fn compile_time_arms(&mut self) -> LResult<()> {
        while self.arms_done < self.const_arms.len() {
            let (body, inst, v) = self.const_arms[self.arms_done];
            self.arms_done += 1;
            self.walk_arm(body, inst, v)?;
            while let Some(at) = self.next_const(0) {
                self.walk(at)?;
            }
        }
        Ok(())
    }

    /// Demands value `v` of body `body` (instance `inst`), a
    /// `const_eval_select` call's compile-time function, as a call's
    /// callee, and walks what it demands.
    fn walk_arm(&mut self, body: u32, inst: u32, v: usize) -> LResult<()> {
        let mut frame = Frame::new(body, inst);
        self.forced = v;
        self.const_floor = self.const_walks.len() as u32;
        self.konst = self.evaluated(body);
        let next = self.visit(&mut frame, v);
        self.forced = usize::MAX;
        match next? {
            Some(next) => self.walk_frame(next.body, next),
            None => Ok(()),
        }
    }

    /// Demands std's start function `start` (`lang_start`) at `main`'s
    /// result type `result` and walks it: the instance the entry calls
    /// with `main`, identified by its erased item type as a source
    /// graph's uses are. A result without a `termination` impl is the
    /// input's error, as the reference reports it.
    fn entry_start(
        &mut self,
        StartRoot {
            start,
            result,
            termination,
        }: StartRoot,
    ) -> LResult<u32> {
        // An imported std's brings its `Termination` trait and that
        // trait's implementations with its own bounds.
        if self.k.imported.contains(start) {
            self.demand(start)?;
        }
        // `fn main() -> impl Termination` is its hidden type's start.
        let result = self.typed.reveal(result);
        // The result's type selects a `Termination` impl (its
        // where-clauses are the instance's own obligations).
        if termination != NONE && self.typed.select_concrete(termination, &[result]).is_none() {
            return Err(LowerError::new(crate::lower::INPUT, 0, NOT_TERMINATION));
        }
        let template = match self.k.imported.contains(start) {
            true => self.typed.def_type(start),
            false => self.typed.param_names.fns.get(&start).copied(),
        };
        let Some(template) = template.filter(|_| {
            self.body_of
                .get(start as usize)
                .is_some_and(|&at| at != NONE)
        }) else {
            return Err(self.def_error(start, crate::lower::UNSUPPORTED));
        };
        self.memo.clear();
        let item = self.ty(template, &[result]);
        self.memo.clear();
        self.root_instance(start, item)
    }

    /// `main`'s instance when it defines an opaque result: its item
    /// type's, as a call of it would demand.
    fn main_instance(&mut self, main: u32) -> LResult<u32> {
        let Some(item) = self.typed.def_type(main) else {
            return Err(self.def_error(main, crate::lower::UNSUPPORTED));
        };
        self.root_instance(main, item)
    }

    /// The instance of function `def` at item type `item` an entry
    /// roots, identified by its erased item type as a source graph's
    /// uses are, and walked when new.
    fn root_instance(&mut self, def: u32, item: TyId) -> LResult<u32> {
        let ident = self.id.erased(self.typed, item);
        if let Some(&i) = self.items.get(&ident) {
            return Ok(i);
        }
        let TyKind::FnItem { targs, .. } = self.typed.types.kind(item) else {
            return Err(self.def_error(def, crate::lower::UNSUPPORTED));
        };
        self.items.insert(ident, self.out.instances.len() as u32);
        self.out
            .of_type
            .entry(item)
            .or_insert(self.out.instances.len() as u32);
        let (i, frame) = self.reserve(def, targs, item)?;
        if let Some(frame) = frame {
            self.walk_frame(frame.body, frame)?;
        }
        Ok(i)
    }

    /// Walks frame `first` (of body `root`) and everything it demands.
    fn walk_frame(&mut self, root: u32, mut first: Frame) -> LResult<()> {
        let (base, floor) = (self.seg, self.const_floor);
        self.mark_callees(&mut first);
        let mut stack = vec![first];
        while !stack.is_empty() {
            self.enter_top(&mut stack, base);
            let frame = stack.last_mut().expect("a walked frame");
            if let Some(lib) = frame.library.as_mut() {
                match self.library_step(root, lib)? {
                    Some(mut next) => {
                        self.mark_callees(&mut next);
                        stack.push(next);
                    }
                    None => {
                        stack.pop();
                    }
                }
                continue;
            }
            let values = self.b.values_of(frame.body as usize);
            if frame.next as usize >= values.len() {
                // A body's constants are evaluated at its end, before its
                // object uses, cleanup and closures, the last demanded
                // first ([`trace`]).
                if let Some(at) = self.next_const(frame.const_mark) {
                    if let Some(mut next) = self.const_frame(at) {
                        self.mark_callees(&mut next);
                        stack.push(next);
                    }
                    continue;
                }
                // A constant's object uses are its user's, and so are
                // the tables its value names ([`trace`]).
                let constant = matches!(
                    self.b.bodies[frame.body as usize].kind,
                    BodyKind::Initializer(_)
                );
                let pending = frame.objects.as_ref().is_some_and(|o| !o.done());
                let defer = frame.constant != NONE || constant && pending;
                let n = stack.len();
                if n > 1 && defer {
                    let (users, last) = stack.split_at_mut(n - 1);
                    object::defer_objects(&mut last[0], &mut users[n - 2], constant);
                    continue;
                } else if pending
                    && let Some(mut next) =
                        self.object_end(stack.last_mut().expect("the walked frame"))?
                {
                    self.mark_callees(&mut next);
                    stack.push(next);
                    continue;
                }
                let frame = stack.last_mut().expect("the walked frame");
                let mut pending = match frame.cleanup.take() {
                    Some(pending) => pending,
                    None => {
                        let mut roots = std::mem::take(&mut frame.glue);
                        roots.reverse();
                        roots.extend(self.cleanup_roots(frame.body));
                        roots
                    }
                };
                let next = self.cleanup_step(root, &mut pending)?;
                let frame = stack.last_mut().expect("the walked frame");
                if let Some(mut next) = next {
                    frame.cleanup = Some(pending);
                    self.mark_callees(&mut next);
                    stack.push(next);
                    continue;
                }
                // The reference demands a body's generic closure instances
                // after its cleanup's, the last call's first, each walked
                // before the next (`generic-captures/returned-opaque`).
                frame.cleanup = Some(pending);
                if !frame.adapted {
                    frame.adapted = true;
                    self.concrete_adapters(&frame.closures)?;
                }
                if let Some((v, id, ty, borrows)) = frame.closures.pop() {
                    // An instance's call of a concrete closure walks its
                    // ordinary body here too (`projected-inherent-headers/
                    // call-result`: `step`'s `into_try` instance before
                    // the closure body's constructor).
                    let at = self.closure_body[id as usize];
                    let concrete = matches!(
                        self.typed.types.kind(ty),
                        TyKind::Closure {
                            targs: List::EMPTY,
                            ..
                        }
                    );
                    if concrete && at != NONE && !self.templated(at) {
                        let next = match self.visited[at as usize] {
                            true => {
                                self.revisit(at);
                                None
                            }
                            false => {
                                self.visited[at as usize] = true;
                                Some(Frame::new(at, NONE))
                            }
                        };
                        if let Some(mut next) = next {
                            self.mark_callees(&mut next);
                            stack.push(next);
                        }
                        continue;
                    }
                    let split = self
                        .split
                        .get(&frame.inst)
                        .is_some_and(|ids| ids.contains(&id));
                    let next = self.closure_instance(Some(v), id, ty, split)?.1;
                    let second = self.closure_adapter(v, id, true, borrows, split.then_some(ty))?;
                    for mut next in [second, next].into_iter().flatten() {
                        self.mark_callees(&mut next);
                        stack.push(next);
                    }
                    continue;
                }
                if frame.inst != NONE {
                    let def = self.out.instances[frame.inst as usize].def;
                    *self.active.get_mut(&def).expect("an active instance") -= 1;
                }
                stack.pop();
                continue;
            }
            let v = values.start + frame.next as usize;
            frame.next += 1;
            self.work += 1;
            if self.work > self.bounds.work {
                return Err(self.body_error(root as usize, WORK_LIMIT));
            }
            if let Some(mut next) = self.visit(frame, v)? {
                self.mark_callees(&mut next);
                stack.push(next);
            }
        }
        self.trace_flush();
        (self.seg, self.const_floor) = (base, floor);
        Ok(())
    }

    /// Makes the top of `stack` the frame walking now: the first time,
    /// its walk is recorded in the segment of the walked frame below it
    /// (`base` at the bottom; a sibling pushed with it waits its turn) as
    /// a new segment of its own ([`trace`]).
    fn enter_top(&mut self, stack: &mut [Frame], base: u32) {
        let n = stack.len();
        self.konst = stack[n - 1].konst;
        // A frame selecting an object table records in its segment.
        let recording = |f: &Frame| match f.table_seg {
            NONE => f.seg,
            table => table,
        };
        let below = stack[..n - 1]
            .iter()
            .rev()
            .map(recording)
            .find(|&seg| seg != NONE)
            .unwrap_or(base);
        let top = &mut stack[n - 1];
        if top.seg != NONE {
            let seg = recording(top);
            if self.seg != seg {
                self.trace_flush();
                self.seg = seg;
            }
            self.const_floor = top.const_mark;
            return;
        }
        self.trace_flush();
        let trace = &mut self.out.trace;
        let seg = trace.segments.len() as u32;
        trace.segments.push(Vec::new());
        top.seg = seg;
        top.const_mark = self.const_walks.len() as u32;
        self.const_floor = top.const_mark;
        let event = match top.constant {
            NONE => Event::Walk(seg),
            key => {
                trace.const_seg.insert(key, seg);
                Event::Const(key, seg)
            }
        };
        trace.segments[below as usize].push(event);
        match &top.library {
            Some(lib) => trace.inst_seg.insert(lib.inst, seg),
            None if top.inst != NONE => trace.inst_seg.insert(top.inst, seg),
            None => trace.body_seg.insert(top.body, seg),
        };
        self.seg = seg;
    }

    /// Starts a segment inside the one recording now and records in it.
    pub(super) fn begin_segment(&mut self) -> u32 {
        self.trace_flush();
        let trace = &mut self.out.trace;
        let seg = trace.segments.len() as u32;
        trace.segments.push(Vec::new());
        trace.segments[self.seg as usize].push(Event::Walk(seg));
        self.seg = seg;
        seg
    }

    /// Ends the segment recording now: `seg` records again.
    pub(super) fn end_segment(&mut self, seg: u32) {
        self.trace_flush();
        self.seg = seg;
    }

    /// Queues initializer `at` for the end of the body demanding it. A
    /// constant pending for this body's end that it demands again moves
    /// last: the reference evaluates the last demanded first
    /// (`r2`..`r8`, statics `r18`, instances `r16`); one pending for a
    /// body below stays there (`r9`..`r11`).
    fn queue_const(&mut self, at: u32) {
        if let Some(&pos) = self.const_pos.get(&at) {
            if pos < self.const_floor {
                return;
            }
            self.const_walks[pos as usize] = NONE;
        }
        self.const_pos.insert(at, self.const_walks.len() as u32);
        self.const_walks.push(at);
    }

    /// The last pending constant past `floor`, taken from the queue.
    fn next_const(&mut self, floor: u32) -> Option<u32> {
        while self.const_walks.len() > floor as usize {
            let at = self.const_walks.pop().expect("a pending constant");
            if at != NONE {
                self.const_pos.remove(&at);
                return Some(at);
            }
        }
        None
    }

    /// Records the instances reserved since the last record in the
    /// segment walking now.
    fn trace_flush(&mut self) {
        let n = self.out.instances.len() as u32;
        let seg = &mut self.out.trace.segments[self.seg as usize];
        seg.extend((self.traced..n).map(Event::Reserve));
        self.traced = n;
    }

    /// Records a demand of ordinary body `at`, walked before.
    pub(super) fn revisit(&mut self, at: u32) {
        if let Some(&seg) = self.out.trace.body_seg.get(&at) {
            self.trace(Event::Revisit(seg));
        }
    }

    /// Records `event` in the segment walking now.
    fn trace(&mut self, event: Event) {
        self.trace_flush();
        self.out.trace.segments[self.seg as usize].push(event);
    }

    /// The frame evaluating initializer `at` as its first demanding
    /// body's constant, unless it was walked before.
    fn const_frame(&mut self, at: u32) -> Option<Frame> {
        if let Some(walked) = self.visited.get_mut(at as usize)
            && std::mem::replace(walked, true)
        {
            return None;
        }
        let mut frame = Frame::new(at, NONE);
        frame.ident = self.const_idents.get(&at).copied().unwrap_or(List::EMPTY);
        let body = &self.b.bodies[at as usize];
        frame.constant = match self.const_key_of.get(&at) {
            Some(&key) => key,
            None if body.inline != NONE => self.k.defs.len() as u32 + body.inline,
            None => body.def,
        };
        Some(frame)
    }

    /// The compile-time and runtime function arguments of a call whose
    /// callee (value `callee` of the body starting at value `start`) is
    /// the declared intrinsic `const_eval_select`.
    fn eval_select_arms(&self, start: usize, callee: u32, args: u32) -> Option<(u32, u32)> {
        let TyKind::FnItem { def, .. } = self
            .typed
            .types
            .kind(self.b.values[start + callee as usize].ty)
        else {
            return None;
        };
        let select = crate::lower::is_eval_select(self.k, self.typed, def);
        (select && self.b.args[args as usize] == 3).then(|| {
            (
                self.b.args[args as usize + 2],
                self.b.args[args as usize + 3],
            )
        })
    }

    /// Marks the callee values of frame `frame`'s body's calls: a called
    /// item is used at its call, after the arguments (rustc's MIR order).
    /// Its unsizings' tables are listed first, to be selected when its
    /// values are walked.
    fn mark_callees(&mut self, frame: &mut Frame) {
        if frame.library.is_some() {
            return;
        }
        frame.konst = self.evaluated(frame.body);
        let values = self.b.values_of(frame.body as usize);
        self.work += values.len() as u64;
        for v in values.clone() {
            match self.b.values[v].rvalue {
                Rvalue::Call { callee, args, .. } => {
                    let callee = values.start + callee as usize;
                    self.callees.insert(callee as u32, ());
                    if let Rvalue::Asm(_) = self.b.values[callee].rvalue {
                        self.mark_asm_syms(values.start, args);
                    }
                }
                Rvalue::Borrow(place) if self.objects => self.object_scan(frame, v, place),
                // (A reference cast's rvalue operand is retyped in place.)
                Rvalue::Cast {
                    kind: crate::types::CastKind::PointerToPointer,
                    value: operand,
                }
                | Rvalue::Constrain(operand)
                    if self.objects =>
                {
                    self.object_cast(frame, v, operand)
                }
                Rvalue::Cast {
                    kind: crate::types::CastKind::Unsize,
                    value: operand,
                } if self.objects => self.object_struct_cast(frame, v, operand),
                _ => {}
            }
        }
    }

    /// Marks an assembly call's function item arguments (its `sym`
    /// operands; `const` operands are integers).
    fn mark_asm_syms(&mut self, start: usize, args: u32) {
        let n = self.b.args[args as usize] as usize;
        for k in 0..n {
            let v = start + self.b.args[args as usize + 1 + k] as usize;
            if let TyKind::FnItem { .. } = self.typed.types.kind(self.b.values[v].ty) {
                self.asm_syms.insert(v as u32, ());
            }
        }
    }

    /// The body value `v` of `frame` demands, if any is new.
    fn visit(&mut self, frame: &mut Frame, v: usize) -> LResult<Option<Frame>> {
        // An object use is recorded; a borrowed static is still demanded
        // (`&*P` of `static P: &dyn A`, `&V` unsized to an object).
        if self.objects {
            self.object_visit(frame, v);
        }
        let body = frame.body;
        let value = self.b.values[v];
        let start = self.b.bodies[body as usize].values as usize;
        let call = v;
        let direct = matches!(value.rvalue, Rvalue::Call { .. });
        // A function item is demanded where it is called or reified, or
        // cast to its address (`g::<u32> as *const u8`).
        let (v, used) = match value.rvalue {
            // `const_eval_select` calls its runtime function
            // (`lower::evalselect`): that item is the call's demand;
            // the compile-time one's is deferred ([`Walk::walk_arm`]).
            Rvalue::Call { callee, args, .. } => match self.eval_select_arms(start, callee, args) {
                Some((comptime, runtime)) => {
                    self.const_arms
                        .push((body, frame.inst, start + comptime as usize));
                    (start + runtime as usize, true)
                }
                None => (start + callee as usize, true),
            },
            _ if v == self.forced || self.asm_syms.contains_key(&(v as u32)) => (v, true),
            Rvalue::Reify(operand)
            | Rvalue::Cast {
                kind: crate::types::CastKind::FunctionPointer,
                value: operand,
            } => (start + operand as usize, true),
            Rvalue::Cast {
                kind:
                    crate::types::CastKind::PointerToPointer | crate::types::CastKind::PointerToInteger,
                value: operand,
            } if matches!(
                self.typed
                    .types
                    .kind(self.b.values[start + operand as usize].ty),
                TyKind::FnItem { .. }
            ) =>
            {
                (start + operand as usize, true)
            }
            _ if self.callees.contains_key(&(v as u32)) => return Ok(None),
            _ => (v, false),
        };
        let value = self.b.values[v];
        // A named constant's or static's initializer is walked after the
        // functions' instances, like an associated constant's.
        let deferred = |w: &mut Self, def: u32| {
            let at = w.init_of.get(def as usize).copied().unwrap_or(NONE);
            if at != NONE && !w.templated(at) && !w.visited[at as usize] {
                w.queue_const(at);
            }
            Ok(None)
        };
        match value.rvalue {
            Rvalue::Constant(def)
                if self.k.imported.contains(def)
                    && self.k.defs[def as usize].kind == DefKind::Const =>
            {
                return self.imported_constant(frame.body, v, def, List::EMPTY);
            }
            // A generated body's value is its frame, whose storage its
            // instance decides.
            Rvalue::Aggregate { .. } if self.typed.types.generated(value.ty).is_some() => {
                return Ok(self.generated_instance(None, value.ty)?.1);
            }
            Rvalue::Constant(def) => return deferred(self, def),
            Rvalue::Read(Place::Static(def)) | Rvalue::Borrow(Place::Static(def))
                if frame.konst && self.k.imported.contains(def) =>
            {
                return self.imported_static(def);
            }
            Rvalue::Assoc { def, args } => return self.assoc_constant(frame.body, v, def, args),
            Rvalue::Read(Place::Static(def)) | Rvalue::Borrow(Place::Static(def)) => {
                return deferred(self, def);
            }
            // A projection of a local may still be a called function
            // item (`p[1](x)` of `[A::f; 2]`).
            Rvalue::Read(Place::Projection(p)) | Rvalue::Borrow(Place::Projection(p))
                if let Some(def) = self.static_base(body, p) =>
            {
                if frame.konst && self.k.imported.contains(def) {
                    return self.imported_static(def);
                }
                return deferred(self, def);
            }
            _ => {}
        }
        // A callable bound's call borrows its callee: the function item
        // is the borrowed value's referent.
        let (item_ty, borrows) = self.callable_item(value.ty);
        // A called closure's body is walked once; a generic one's
        // instance is demanded at its call, then the call's adapter.
        if let TyKind::Closure { id, targs, .. } = self.typed.types.kind(item_ty)
            && used
        {
            if let Some(next) = self.owning_call((call, v), item_ty)? {
                return Ok(next);
            }
            // A closure of a function lowered only as instances (one
            // defining an opaque result) is an instance too.
            let at = self.closure_body[id as usize];
            let concrete = targs == List::EMPTY && at != NONE && !self.templated(at);
            // A concrete body's call takes its adapter here; the closure's
            // body is walked after the body's other demands, the last
            // use's first, as an instance's is (the reference's numbering:
            // `c(1); id(&1u8)` demands `id::<&u8>` before the closure
            // body's `id::<u32>`).
            if concrete && frame.inst == NONE {
                self.closure_adapter(v, id, false, borrows, None)?;
                frame.closures.push((v, id, item_ty, borrows));
                return Ok(None);
            }
            // An instance's concrete closure takes its adapter and its
            // body walk after the instance's other demands
            // (`sibling-closure-inputs/ok-or-else-map-err`: `Res::Err`'s
            // instance before the adapter of the `f()` it wraps).
            frame.closures.push((v, id, item_ty, borrows));
            return Ok(None);
        }
        let TyKind::FnItem { def, .. } = self.typed.types.kind(item_ty) else {
            // A called aggregate calls its own callable impl.
            if used && call != v && matches!(self.typed.types.kind(item_ty), TyKind::Adt { .. }) {
                return self.impl_call(call, v);
            }
            return Ok(None);
        };
        if !used {
            return Ok(None);
        }
        // A trait member selects its impl's member or its default body;
        // the value then names that callable.
        let mut member = None;
        if self.typed.traits.member_of.contains_key(&def) {
            // A call through an object's shim: an object's own
            // closure's method dispatches (rustc prefers the object
            // candidate to an impl).
            if borrows == 0 && self.object_call(v, item_ty)? {
                return Ok(None);
            }
            // A generated body's own member is the body.
            if let Some(body) = self.resumed_body(def, item_ty) {
                return Ok(self.generated_instance(Some(v), body)?.1);
            }
            let resolved = self.resolve_member(item_ty)?;
            let resolved = resolved
                .or_else(|| self.builtin_provided(def, item_ty))
                .or_else(|| self.callable_item_member(def, item_ty));
            let Some(resolved) = resolved else {
                // rustc's own `Clone` of a `Copy` closure, tuple or
                // function: lowering copies the referent. A callable
                // bound's call borrows the item (`map(T::clone)` in
                // `Cloned::fold` calls `&mut clone::<(Span, Kind)>`): its
                // argument is the same reference.
                if self.copy_clone(def, item_ty) {
                    self.out.copy_clones.insert(v as u32, Vec::new());
                    return Ok(None);
                }
                if let Some(leaves) = self.builtin_clone(frame, def, item_ty)? {
                    self.out.copy_clones.insert(v as u32, leaves);
                    return Ok(None);
                }
                return Err(self.body_error(frame.body as usize, UNRESOLVED_MEMBER));
            };
            if borrows == 0 && resolved != item_ty {
                member = Some((def, resolved));
            }
            self.b.values[v].ty = self.rewrap(value.ty, borrows, resolved);
        }
        let value = self.b.values[v];
        let (item_ty, _) = self.callable_item(value.ty);
        let TyKind::FnItem { def, targs, .. } = self.typed.types.kind(item_ty) else {
            return Ok(None);
        };
        // A raw memory lowering intrinsic is no instance: lowering names
        // its procedure; nor is a declared one: lowering expands its
        // kernel.
        if self.k.is_intrinsic_fn(def) || crate::lower::declared_intrinsic(self.k, def) {
            if used && self.k.name(self.k.defs[def as usize].name) == "type_id" {
                self.type_id(frame, v);
            }
            return Ok(None);
        }
        // Core's drop glue is no instance either: lowering destroys the
        // referent by its recipe.
        if def == self.typed.drop_glue && def != NONE && self.drop_glue(frame, v, targs)? {
            return Ok(None);
        }
        // An optimized client's direct call of a small provided function
        // is its own copy's; the function's other uses, and so its type,
        // name its provider's procedure.
        let copied = direct && self.copies(def);
        // A non-generic library method (`Range<u8>`'s `next`) has no
        // body: it is an instance of its library procedure.
        if targs == List::EMPTY
            && !copied
            && !self.typed.reveals_result(def)
            && !self.is_library_method(def)
            && !self.k.atomic_new(def)
            && !self.imported_template(def)?
        {
            // An imported function without a template is its provider's
            // declaration; a refused template stops the client.
            if self.k.imported.contains(def) {
                refuse_imported(self.k, def);
            }
            let at = self.body(def)?;
            return Ok(self.ordinary_frame(at));
        }
        // A selected member's identity is built only for an instance (a
        // non-generic member is its ordinary body).
        let member = member.and_then(|(trait_member, resolved)| {
            self.member_identity(frame, v, trait_member, resolved)
        });
        let plain = borrows == 0 && member.is_none();
        let ident = match (borrows, member) {
            (0, Some(member)) => member,
            (0, None) => self.use_identity(frame, v),
            _ => self
                .callable_identity(frame, call, def)
                .unwrap_or_else(|| self.id.erased(self.typed, item_ty)),
        };
        let i = match self.items.get(&ident) {
            Some(&i) => i,
            None => self.out.instances.len() as u32,
        };
        self.out.of_value.insert(v as u32, i);
        if direct && self.k.imported.contains(def) && self.k.separate() {
            let (start, at) = (start as u32, call as u32);
            self.direct_calls.push(relay::Call { start, at });
        }
        if !copied {
            self.out.of_type.entry(value.ty).or_insert(i);
        }
        if (i as usize) < self.out.instances.len() {
            self.trace(Event::Use(i));
            return self.again(i);
        }
        let erased = self.typed.types.erase_regions(item_ty);
        if !copied {
            self.out.of_type.entry(erased).or_insert(i);
        }
        let TyKind::FnItem { targs, .. } = self.typed.types.kind(erased) else {
            unreachable!("erasure keeps a function item");
        };
        self.items.insert(ident, i);
        let split = match plain {
            true => self.use_splits(frame, v, def, targs),
            false => Vec::new(),
        };
        if !split.is_empty() {
            self.split.insert(i, split);
        }
        let (i, frame) = self.reserve(def, targs, erased)?;
        match frame {
            None if self.is_library_method(def) => Ok(Some(self.library_frame(i)?)),
            frame => Ok(frame),
        }
    }

    /// Whether `def` is an imported function with a body template or an
    /// imported struct's constructor, or a source client's own
    /// constructor: each use is an instance, as the reference numbers it.
    fn imported_template(&mut self, def: u32) -> LResult<bool> {
        let imported = self.k.imported.contains(def);
        if imported && self.body(def)? != NONE {
            return Ok(true);
        }
        let ctor = (self.typed.adts.variant_of.get(&def))
            .is_some_and(|&v| self.typed.adts.variants[v as usize].ctor == def);
        // A source client's own constructors are instances too.
        Ok(ctor && (imported || source_client(self.k)))
    }

    /// Whether body `at` is a template: lowered only as its instances.
    /// A body decoded at a demand ([`Walk::absorb`]) is one.
    fn templated(&self, at: u32) -> bool {
        self.out.template.get(at as usize).is_none_or(|&t| t)
    }

    /// Const parameter `def`'s index among its owner's parameters.
    fn const_index(&mut self, def: u32) -> u32 {
        if let Some(&index) = self.const_index.get(&def) {
            return index;
        }
        // A parameter declared with a body decoded at a demand.
        let index = match (self.typed.param_terms.get(&def)).map(|&t| self.typed.types.kind(t)) {
            Some(TyKind::ConstParam { index, .. }) => index,
            _ => unreachable!("a const parameter"),
        };
        self.const_index.insert(def, index);
        index
    }

    /// The body of function `def`, or [`NONE`]: an imported one's
    /// template is decoded at its first demand, with the declarations it
    /// names (a client pays for the bodies it instantiates).
    fn body(&mut self, def: u32) -> LResult<u32> {
        // A function its provider compiled is its symbol: only a body the
        // constant evaluator may run needs its template, and one that
        // checks overflow as its client does, or calls such code, where
        // the provider did otherwise.
        let imported = &self.k.imported;
        if !self.konst
            && imported.provided(def)
            && !(imported.follows_checks(def) && imported.checks_overflow(def) != self.checks)
            && (self.out.declared.contains_key(&def) || !self.promotes(def))
        {
            self.declare_provided(def);
            return Ok(NONE);
        }
        self.decoded(def)
    }

    /// Whether the constant evaluator may run function `def` for a call
    /// in any body: a borrow of the call's result may be promoted
    /// ([`crate::lower`]).
    fn promotes(&self, def: u32) -> bool {
        self.k.imported.const_fn(def) && self.typed.is_promotable(self.k, def)
    }

    /// Whether a direct call of provided `def` calls the client's own
    /// copy ([`Session::copies`]).
    fn copies(&self, def: u32) -> bool {
        self.copies && !self.konst && self.k.imported.copied(def)
    }

    /// The body of function `def`, or [`NONE`], a provided function's
    /// template included.
    fn decoded(&mut self, def: u32) -> LResult<u32> {
        let imported = self.k.imported.contains(def);
        let at = self.body_of.get(def as usize).copied().unwrap_or(NONE);
        if at != NONE || !imported {
            return Ok(at);
        }
        self.demand(def)?;
        let at = self.body_of[def as usize];
        if at == NONE {
            self.declare_provided(def);
        }
        Ok(at)
    }

    /// Records imported function `def`'s signature as its provider's
    /// procedure takes it: its declared one with each projection its
    /// impl's definition and no regions, the types lowering declares
    /// the symbol with.
    fn declare_provided(&mut self, def: u32) {
        if self.out.declared.contains_key(&def) {
            return;
        }
        let item = self.typed.def_type(def);
        let Some(TyKind::FnItem { sig, .. }) = item.map(|item| self.typed.types.kind(item)) else {
            return;
        };
        let sig = self.typed.normalize(sig);
        let sig = match self.typed.types.has_trait_results(sig) {
            true => self.typed.reveal(sig),
            false => sig,
        };
        let sig = self.typed.types.erase_regions(sig);
        self.out.declared.insert(def, sig);
    }

    /// Whether the constant evaluator may run body `at`: a constant's
    /// initializer, an inline constant's body, a `const fn`'s body (a
    /// const impl's member's too), or a closure's of one of them.
    fn evaluated(&self, at: u32) -> bool {
        let body = &self.b.bodies[at as usize];
        if body.inline != NONE || matches!(body.kind, BodyKind::Initializer(_)) {
            return true;
        }
        let def = body.def;
        if self.k.imported.contains(def) {
            return self.k.imported.const_fn(def);
        }
        let Some(d) = self.k.defs.get(def as usize) else {
            return false;
        };
        if d.kind != DefKind::Function {
            return true;
        }
        self.typed.const_callable(self.k, def)
    }

    /// The initializer body of constant `def`, or [`NONE`]: an imported
    /// one's as [`Walk::body`].
    fn init(&mut self, def: u32) -> LResult<u32> {
        let at = self.init_of.get(def as usize).copied().unwrap_or(NONE);
        if at != NONE || !self.k.imported.contains(def) {
            return Ok(at);
        }
        self.demand(def)?;
        Ok(self.init_of[def as usize])
    }

    /// The callable trait member function item `item` selects
    /// ([`Typed::resolve_member`]); an impl's member declared for it
    /// brings declarations as a demanded body does.
    fn resolve_member(&mut self, item: TyId) -> LResult<Option<TyId>> {
        if let Some(&resolved) = self.resolved.get(&item) {
            return Ok(Some(resolved));
        }
        let before = self.typed.decoding.demanded_members;
        let resolved = self.typed.resolve_member(item);
        if self.typed.decoding.demanded_members != before {
            self.absorb()?;
        }
        // One impl's member answers an item wherever it is called.
        if let Some(resolved) = resolved {
            self.resolved.insert(item, resolved);
        }
        Ok(resolved)
    }

    /// Demands imported `def`'s body, once.
    fn demand(&mut self, def: u32) -> LResult<()> {
        if self.asked.insert(def, ()).is_some() {
            return Ok(());
        }
        self.typed.demand_body(def);
        self.absorb()
    }

    /// Makes the templates decoded since the last demand bodies: each a
    /// template whose source file is its own, laid out and planned as
    /// the ones typing decoded were before the walk.
    fn absorb(&mut self) -> LResult<()> {
        // The declarations a demand states bring closures and object
        // types of their own.
        (self.closure_body).resize(self.typed.closures.recs.len(), NONE);
        let types = &self.typed.types;
        self.objects |= (self.scanned..types.len())
            .any(|t| matches!(types.kind(t as TyId), TyKind::Dynamic { .. }));
        self.scanned = types.len();
        if self.absorbed == self.typed.imported_templates.len() {
            return Ok(());
        }
        while self.absorbed < self.typed.imported_templates.len() {
            let n = self.absorbed;
            self.absorbed += 1;
            let t = &self.typed.imported_templates[n];
            let values = t.values.len();
            let at = self.b.append(t, crate::bodies::IMPORTED_FILE + n as u32) as u32;
            let body = self.b.bodies[at as usize];
            // A body past the walk's first is an instance's unless noted.
            self.out.body_instances.push(NONE);
            self.plan.late_templates.insert(at as usize, ());
            self.bounds.grow(values);
            if body.closure != NONE {
                self.closure_body[body.closure as usize] = at;
                continue;
            }
            let slot = match body.kind {
                BodyKind::Function { .. } => &mut self.body_of[body.def as usize],
                BodyKind::Initializer(_) => &mut self.init_of[body.def as usize],
            };
            *slot = at;
        }
        // Their types' records and layouts and their destructions, as
        // those of the templates typing decoded.
        let typed = &mut *self.typed;
        crate::drops::settle::extend(self.k, typed)
            .map_err(|e| LowerError::new(e.file, e.offset, e.message))?;
        self.copy.note_unions(typed, self.plan.dropck.len());
        self.plan.dropck.extend(typed);
        self.plan.settle(self.k, typed, self.b)?;
        let (k, typed, b, copy) = (self.k, &*self.typed, &*self.b, &self.copy);
        crate::drops::plan_bodies_into(
            k,
            typed,
            b,
            self.plan,
            copy,
            &mut self.id,
            List::EMPTY,
            &mut self.drop_scratch,
            false,
        )
    }

    /// Whether `def` is a library method whose instances are library
    /// procedures: a comparison method or an iteration impl's.
    fn is_library_method(&self, def: u32) -> bool {
        self.k.library.cmp_method(def).is_some()
            || (def != NONE && self.typed.iter_methods.contains(&def))
            || self.typed.range_next_index(def).is_some()
            || self.typed.slice_method_index(def).is_some()
            || (def != NONE && self.typed.clone_methods.contains(&def))
    }

    /// The walk of library comparison instance `i`'s procedure: the
    /// procedures its body calls ([`crate::types::Typed::cmp_callees`]),
    /// demanded in order by [`Walk::library_step`]. A derived `eq`'s `Self`
    /// is laid out first: its fields are its instance record's.
    fn library_frame(&mut self, i: u32) -> LResult<Frame> {
        let item = self.out.instances[i as usize].item;
        let ordering = self.k.library.ordering_enum;
        let body = self.typed.cmp_body(item, ordering);
        if body == crate::types::CmpBody::Derived
            && let TyKind::FnItem { targs, .. } = self.typed.types.kind(item)
            && let Some(&self_ty) = self.typed.types.list(targs).first()
        {
            self.lay_out(self_ty)?;
        }
        let mut callees = self.typed.cmp_callees(item, ordering);
        callees.reverse();
        let syms = Vec::with_capacity(callees.len());
        let mut frame = Frame::new(NONE, NONE);
        frame.library = Some(Box::new(LibFrame {
            inst: i,
            body,
            callees,
            syms,
            cleanup: None,
        }));
        Ok(frame)
    }

    /// Demands library frame `lib`'s callees in order until one needs a
    /// walk, which is returned and walked before the next callee (as a
    /// body's calls are): an ordinary body is walked once, an instance
    /// reserved once by its erased identity (a library one's callees then
    /// walked). Once all are demanded, records the procedures and returns
    /// `None`.
    fn library_step(&mut self, root: u32, lib: &mut LibFrame) -> LResult<Option<Frame>> {
        while let Some(callee) = lib.callees.pop() {
            let resolved = self
                .resolve_member(callee)?
                .map(|r| self.typed.types.erase_regions(r));
            let Some((erased, def, targs)) =
                resolved.and_then(|erased| match self.typed.types.kind(erased) {
                    TyKind::FnItem { def, targs, .. } => Some((erased, def, targs)),
                    _ => None,
                })
            else {
                return Err(
                    self.def_error(self.out.instances[lib.inst as usize].def, UNRESOLVED_MEMBER)
                );
            };
            if targs == List::EMPTY
                && !self.typed.reveals_result(def)
                && !self.is_library_method(def)
            {
                lib.syms.push(def);
                let at = self.body(def)?;
                if at != NONE && !self.templated(at) && !self.visited[at as usize] {
                    self.visited[at as usize] = true;
                    return Ok(Some(Frame::new(at, NONE)));
                }
                continue;
            }
            let ident = self.id.erased(self.typed, erased);
            if let Some(&known) = self.items.get(&ident) {
                lib.syms.push(crate::lowered::SYM_INST + known);
                continue;
            }
            self.items.insert(ident, self.out.instances.len() as u32);
            let (n, frame) = self.reserve(def, targs, erased)?;
            self.out.of_type.entry(erased).or_insert(n);
            lib.syms.push(crate::lowered::SYM_INST + n);
            match frame {
                None if self.is_library_method(def) => return Ok(Some(self.library_frame(n)?)),
                None => {}
                frame => return Ok(frame),
            }
        }
        // A by-value helper drops its unchosen inputs: its `Self`'s
        // destructors are walked after its callees.
        if lib.cleanup.is_none() {
            let item = self.out.instances[lib.inst as usize].item;
            let mut drop = NONE;
            if let Some(t) = self.typed.cmp_by_value_self(item) {
                drop = self.recipe_of(t)?;
            }
            lib.cleanup = Some((drop, vec![drop]));
        }
        let (drop, pending) = lib.cleanup.as_mut().expect("the cleanup set");
        if let Some(frame) = self.cleanup_step(root, pending)? {
            return Ok(Some(frame));
        }
        let proc = LibProc {
            body: lib.body,
            callees: std::mem::take(&mut lib.syms),
            drop: *drop,
        };
        self.out.lib_callees.insert(lib.inst, proc);
        Ok(None)
    }

    /// Selects the concrete associated constant use `v` of body `body`
    /// (`def` over `args`): it then reads as the selected constant, or
    /// as the instance of a generic one under the selected arguments
    /// (one per identity), whose copied initializer is walked once.
    fn assoc_constant(
        &mut self,
        body: u32,
        v: usize,
        def: u32,
        args: List,
    ) -> LResult<Option<Frame>> {
        let items: Vec<TyId> = self.typed.types.list(args).to_vec();
        let erased: Vec<TyId> = items
            .into_iter()
            .map(|t| self.typed.types.erase_regions(t))
            .collect();
        let args = self.typed.types.intern_list(&erased);
        let Some((selected, sargs)) = self.typed.select_const(def, args) else {
            return Err(self.body_error(body as usize, UNRESOLVED_MEMBER));
        };
        let init = self.init_of.get(selected as usize).copied().unwrap_or(NONE);
        // An imported constant's initializer is a template (version 24):
        // each is evaluated as its client's instance.
        let imported = self.k.imported.contains(selected);
        if imported {
            return self.imported_constant(body, v, selected, sargs);
        }
        if sargs == List::EMPTY || init == NONE || !self.templated(init) {
            self.b.values[v].rvalue = Rvalue::Constant(selected);
            if init != NONE && !self.templated(init) && !self.visited[init as usize] {
                self.queue_const(init);
            }
            return Ok(None);
        }
        self.const_instance(v, (selected, sargs, false), init)
    }

    /// The instance of imported constant `def` over `sargs` that value
    /// `v` reads (version 24): its provider's value, else its
    /// initializer template's instance; one it could not transport
    /// stops the client.
    fn imported_constant(
        &mut self,
        body: u32,
        v: usize,
        def: u32,
        sargs: List,
    ) -> LResult<Option<Frame>> {
        let init = self.init(def)?;
        if init == NONE {
            refuse_imported(self.k, def);
            self.b.values[v].rvalue = Rvalue::Constant(def);
            return Ok(None);
        }
        let templated = self.k.imported.contains(self.b.bodies[body as usize].def);
        self.const_instance(v, (def, sargs, templated), init)
    }

    /// Demands the initializer of imported static `def`, which a constant
    /// reads, when its value travels as one: walked once, as a constant's
    /// instance.
    fn imported_static(&mut self, def: u32) -> LResult<Option<Frame>> {
        if self.out.static_inits.contains_key(&def) {
            return Ok(None);
        }
        let init = self.init(def)?;
        if init == NONE {
            return Ok(None);
        }
        let (_, at) = self.const_copy(def, List::EMPTY, init)?;
        self.out.static_inits.insert(def, at);
        self.queue_const(at);
        Ok(None)
    }

    /// The instance of constant `selected`'s template initializer `init`
    /// over `sargs` that value `v` reads, copied once per arguments and
    /// walked after the functions' instances.
    fn const_instance(
        &mut self,
        v: usize,
        (selected, sargs, templated): (u32, List, bool),
        init: u32,
    ) -> LResult<Option<Frame>> {
        if let Some(&key) = self.const_keys.get(&(selected, sargs, templated)) {
            self.b.values[v].rvalue = Rvalue::Constant(key);
            let at = self.out.const_inits[key as usize - self.k.defs.len()].1;
            if !self.visited.get(at as usize).copied().unwrap_or(false) {
                self.queue_const(at);
            }
            return Ok(None);
        }
        let (key, at) = self.const_copy(selected, sargs, init)?;
        self.const_keys.insert((selected, sargs, templated), key);
        self.b.values[v].rvalue = Rvalue::Constant(key);
        self.queue_const(at);
        Ok(None)
    }

    /// A copy of constant `selected`'s template initializer `init` over
    /// `sargs`: the constant it is read as, and its body.
    fn const_copy(&mut self, selected: u32, sargs: List, init: u32) -> LResult<(u32, u32)> {
        let key = (self.k.defs.len() + self.out.const_inits.len()) as u32;
        let at = self.copy_body(init as usize, sargs);
        self.out.body_instances.push(NONE);
        self.out.const_inits.push((selected, at));
        self.out.const_args.push(sargs);
        let items: Vec<TyId> = self.typed.types.list(sargs).to_vec();
        let items: Vec<RTy> = items
            .into_iter()
            .map(|t| self.id.erased(self.typed, t))
            .collect();
        let ident = self.id.rt.t.intern_list(&items);
        self.const_idents.insert(at, ident);
        self.const_key_of.insert(at, key);
        self.plan_copy(ident)?;
        Ok((key, at))
    }

    /// The instance of generic closure `id` of type `ty` its called value
    /// `v` demands: one per erased closure type.
    fn closure_instance(
        &mut self,
        v: Option<usize>,
        id: u32,
        ty: TyId,
        split: bool,
    ) -> LResult<(u32, Option<Frame>)> {
        let erased = self.typed.types.erase_regions(ty);
        let i = match self.closure_items.get(&(erased, split)) {
            Some(&i) => i,
            None => self.out.instances.len() as u32,
        };
        if let Some(v) = v {
            self.out.of_value.insert(v as u32, i);
        }
        if (i as usize) < self.out.instances.len() {
            return Ok((i, None));
        }
        self.closure_items.insert((erased, split), i);
        self.out.of_type.entry(erased).or_insert(i);
        let TyKind::Closure { targs, .. } = self.typed.types.kind(erased) else {
            unreachable!("erasure keeps a closure");
        };
        let (_, frame) = self.reserve(crate::lowered::SYM_CLOSURE + id, targs, erased)?;
        Ok((i, frame))
    }

    /// The adapters of an instance's calls `calls` of concrete closures,
    /// in call order, after the instance's other demands and before its
    /// closures' walks (`receiver-adapters/noninjective-output`,
    /// `sibling-closure-inputs/ok-or-else-map-err`).
    fn concrete_adapters(&mut self, calls: &[(usize, u32, TyId, u32)]) -> LResult<()> {
        for &(v, id, ty, borrows) in calls {
            let at = self.closure_body[id as usize];
            let concrete = matches!(
                self.typed.types.kind(ty),
                TyKind::Closure {
                    targs: List::EMPTY,
                    ..
                }
            );
            if concrete && at != NONE && !self.templated(at) {
                self.closure_adapter(v, id, false, borrows, None)?;
            }
        }
        Ok(())
    }

    /// The adapter a call of closure `id` through callee value `v` needs:
    /// one through another call trait than the closure's kind, or through
    /// references to the closure. One instance per call trait and erased
    /// subject type, numbered after the closure's own instance. A new
    /// adapter of a split demand (`split`, the closure type) calls the
    /// closure's unsplit instance, demanded after it; its frame is
    /// returned.
    fn closure_adapter(
        &mut self,
        v: usize,
        id: u32,
        instance: bool,
        borrows: u32,
        split: Option<TyId>,
    ) -> LResult<Option<Frame>> {
        let value = self.b.values[v];
        let (trait_kind, subject) = match (value.rvalue, self.typed.types.kind(value.ty)) {
            (
                Rvalue::Borrow(_),
                TyKind::Reference {
                    mutable, referent, ..
                },
            ) => (u8::from(mutable), referent),
            _ => (2, value.ty),
        };
        let inner = borrows - u32::from(trait_kind != 2);
        if inner == 0 && trait_kind == self.typed.types.closures[id as usize].kind {
            return Ok(None);
        }
        // A closure capturing nothing takes no environment: every call
        // trait and reference calls its body directly
        // (`callable-results/array-result`).
        if self.typed.closures.recs[id as usize].captures.is_empty() {
            return Ok(None);
        }
        let mut next = None;
        let mut closure = match instance {
            false => crate::lowered::SYM_CLOSURE + id,
            true => crate::lowered::SYM_INST + self.out.of_value[&(v as u32)],
        };
        let erased = self.typed.types.erase_regions(subject);
        let i = match self.adapter_items.get(&(trait_kind, erased)) {
            Some(&i) => i,
            None => {
                let i = self.out.instances.len() as u32;
                self.adapter_items.insert((trait_kind, erased), i);
                self.out.instances.push(Instance {
                    def: crate::lowered::ADAPTER_DEF + u32::from(trait_kind),
                    body: NONE,
                    index: self.ordinary + i,
                    item: erased,
                    ident: List::EMPTY,
                });
                // An owned subject is destroyed after the call
                // (`receiver-adapters/once-drops-owned-environment`).
                let drop = match trait_kind == 2 && inner == 0 {
                    true => self.recipe_of(erased)?,
                    false => NONE,
                };
                // A split demand's adapter demands the closure again under
                // its own key, numbered after the adapter (the reference's
                // `closure.0.i7` after `adapter.FnOnce.i6`, with `i5`
                // reserved: `callable-results/capture-generic-owned`).
                if let Some(ty) = split {
                    let (second, frame) = self.closure_instance(None, id, ty, false)?;
                    closure = crate::lowered::SYM_INST + second;
                    next = frame;
                }
                self.out.adapters.insert(
                    i,
                    Adapter {
                        trait_kind,
                        subject: erased,
                        closure,
                        depth: inner,
                        drop,
                        indirect: false,
                    },
                );
                i
            }
        };
        self.out.of_value.insert(v as u32, i);
        Ok(next)
    }

    /// The template body of `def` (a closure's for a closure symbol), or
    /// [`NONE`].
    fn template_of(&mut self, def: u32) -> LResult<u32> {
        if crate::lowered::is_closure(def) {
            return Ok(self.closure_body[(def - crate::lowered::SYM_CLOSURE) as usize]);
        }
        self.decoded(def)
    }

    /// Erased arguments `targs` as an instance's identity arguments.
    fn erased_args(&mut self, targs: List) -> List {
        let mut items = self.typed.types.list(targs).to_vec();
        for t in &mut items {
            *t = self.id.erased(self.typed, *t);
        }
        self.id.rt.t.intern_list(&items)
    }

    /// Reserves the new instance of `def` under erased arguments `targs`
    /// and copies its template body; the frame walks it.
    fn reserve(&mut self, def: u32, targs: List, item: TyId) -> LResult<(u32, Option<Frame>)> {
        if self.out.instances.len() >= self.bounds.instances {
            return Err(self.def_error(def, TOO_MANY));
        }
        let active = self.active.entry(def).or_insert(0);
        *active += 1;
        let message = match *active > MAX_ACTIVE {
            true => Some(GROWING),
            false if self.lengths.exceeded(&self.typed.types, targs) => Some(TOO_LONG),
            false => None,
        };
        if let Some(message) = message {
            let at = self.template_of(def)?;
            return Err(match at {
                NONE => self.def_error(def, message),
                at => self.body_error(at as usize, message),
            });
        }
        let i = self.out.instances.len() as u32;
        let ident = self.erased_args(targs);
        self.out.instances.push(Instance {
            def,
            body: NONE,
            index: self.ordinary + i,
            item,
            ident,
        });
        let external = self.share(i, def, targs);
        let frame = match external && !self.konst && !self.promotes(def) {
            true => None,
            false => self.fill(i, def, targs)?,
        };
        *self.active.get_mut(&def).expect("just counted") -= 1;
        Ok((i, frame))
    }

    /// Copies the template body of `def` under erased arguments `targs`
    /// as instance `i`'s; the frame walks it.
    fn fill(&mut self, i: u32, def: u32, targs: List) -> LResult<Option<Frame>> {
        let template = self.template_of(def)?;
        let member = match template {
            NONE => self.callable_member(def, targs),
            _ => None,
        };
        if template == NONE && member.is_none() {
            refuse_imported(self.k, def);
        }
        let destroys = crate::lowered::is_closure(def)
            && self.typed.is_async_drop(def - crate::lowered::SYM_CLOSURE);
        let mut partial = Vec::new();
        let body = match (template, member) {
            (NONE, None) => return Ok(None),
            (NONE, Some(kind)) => {
                self.out.body_instances.push(i);
                self.callable_body(def, targs, kind)?
            }
            (t, _) => {
                let at = match destroys {
                    true => {
                        let (at, open) = self.destroying_body(t as usize, targs)?;
                        partial = open;
                        at
                    }
                    false => self.copy_body(t as usize, targs),
                };
                self.out.body_instances.push(i);
                at
            }
        };
        let instance = &mut self.out.instances[i as usize];
        instance.body = body;
        let ident = instance.ident;
        self.plan_copy(ident)?;
        if !partial.is_empty() {
            let subject = self.typed.types.list(targs)[0];
            self.plan_partial(body, &partial, subject)?;
        }
        *self.active.entry(def).or_insert(0) += 1;
        Ok(Some(Frame::new(body, i)))
    }

    /// Lays out the copied body's new types and plans its destructions
    /// (its values' identities under the identity arguments `ident`).
    fn plan_copy(&mut self, ident: List) -> LResult<()> {
        if let Some(error) = self.error.take() {
            return Err(error);
        }
        let typed = &mut *self.typed;
        crate::types::layout::extend(&typed.types, &typed.adts, self.k, &mut typed.layouts)
            .map_err(|e| LowerError::new(e.file, e.offset, e.message))?;
        self.plan.settle(self.k, typed, self.b)?;
        let (k, typed, b, copy) = (self.k, &*self.typed, &*self.b, &self.copy);
        crate::drops::plan_bodies_into(
            k,
            typed,
            b,
            self.plan,
            copy,
            &mut self.id,
            ident,
            &mut self.drop_scratch,
            false,
        )
    }

    /// The recipes body `at`'s planned destructions run, in statement
    /// order (walked last first).
    fn cleanup_roots(&self, at: u32) -> Vec<u32> {
        let mut out = Vec::new();
        let Some(record) = self.plan.bodies.get(at as usize) else {
            return out;
        };
        let (lo, hi) = record.drops;
        let mut ops: Vec<Op> = self.plan.drops[lo as usize..hi as usize]
            .iter()
            .rev()
            .map(|&(_, op)| op)
            .collect();
        while let Some(op) = ops.pop() {
            match op {
                Op::Whole { recipe, .. } | Op::Interval { recipe, .. } => out.push(recipe),
                Op::Box { first, recipe, .. } => {
                    out.push(recipe);
                    ops.push(self.plan.parts[first as usize].op);
                }
                Op::Fields { first, end }
                | Op::Variants { first, end, .. }
                | Op::Elements { first, end } => {
                    let parts = &self.plan.parts[first as usize..end as usize];
                    ops.extend(parts.iter().rev().map(|p| p.op));
                }
                Op::Nothing => {}
            }
        }
        out
    }

    /// Discovers the cleanup dependencies of the `pending` recipes until
    /// a destructor body must be walked first.
    fn cleanup_step(&mut self, root: u32, pending: &mut Vec<u32>) -> LResult<Option<Frame>> {
        while let Some(n) = pending.pop() {
            self.cleanup_work += 1;
            if self.cleanup_work > self.bounds.work {
                return Err(self.body_error(root as usize, CLEANUP_LIMIT));
            }
            if n == NONE || self.expanded.insert(n, ()).is_some() {
                continue;
            }
            let recipes = &self.plan.recipes;
            pending.extend(recipes.parts_of(n).iter().rev());
            if let RecipeKind::Adt(adt) | RecipeKind::Tailed(adt) = recipes.list[n as usize].kind {
                let a = self.typed.adts.adts[adt as usize];
                if a.drop != NONE
                    && let Some(frame) = self.destructor(n, adt, a.drop)?
                {
                    return Ok(Some(frame));
                }
            }
        }
        Ok(None)
    }

    /// The destructor `method` of recipe `n` of aggregate record `adt`:
    /// an ordinary body walked once, or the instance of a generic impl's
    /// method that the recipe's identity selects.
    fn destructor(&mut self, n: u32, adt: u32, method: u32) -> LResult<Option<Frame>> {
        let at = self.body(method)?;
        if at == NONE {
            return Ok(None);
        }
        if !self.templated(at) {
            if std::mem::replace(&mut self.visited[at as usize], true) {
                return Ok(None);
            }
            return Ok(Some(Frame::new(at, NONE)));
        }
        let adts = &self.typed.adts;
        // A source core's non-generic destructor is a template in its
        // client too (`core.o` holds no instance of it).
        let order = match adts.drop_args.get(&adts.template_of(adt)) {
            Some(order) => order.as_slice(),
            None if self.k.imported.contains(method) => &[],
            None => return Ok(None),
        };
        let TyKind::Adt { targs, .. } = self.typed.types.kind(adts.adts[adt as usize].ty) else {
            return Ok(None);
        };
        let args = self.typed.types.list(targs).to_vec();
        let impl_args: Vec<TyId> = order.iter().map(|&o| args[o as usize]).collect();
        let targs = self.typed.types.intern_list(&impl_args);
        // The aggregate's identity (its regions included) selects the
        // instance.
        let whole = self.plan.recipes.list[n as usize].ident;
        if let Some(&i) = self.identity.get(&(method, whole)) {
            self.out.drop_of.insert(n, i);
            return self.again(i);
        }
        self.identity
            .insert((method, whole), self.out.instances.len() as u32);
        let (i, frame) = self.reserve(method, targs, NONE)?;
        self.out.drop_of.insert(n, i);
        Ok(frame)
    }
}

impl Walk<'_> {
    /// The identity of the generic function item value `v` that `frame`
    /// uses: its region identity from the region check's facts (or its
    /// erased type), with an instance's parameters replaced by its
    /// identity arguments.
    fn use_identity(&mut self, frame: &mut Frame, v: usize) -> RTy {
        let ident = match self.region_identity(frame, v) {
            Some(ident) => ident,
            None => {
                let ty = self
                    .template_value_ty(frame, v)
                    .unwrap_or(self.b.values[v].ty);
                self.id.erased(self.typed, ty)
            }
        };
        let ident_args = self.ident_args(frame);
        if ident_args == List::EMPTY {
            return ident;
        }
        let ident = self.id.subst(ident, ident_args);
        self.id.normalized(self.typed, ident)
    }

    /// Without the region check's facts (a source crate's walk),
    /// instance `frame`'s template type of its copied function item
    /// value `v`: over the instance's parameters, which its identity
    /// arguments replace, as the copy's erased arguments cannot (they
    /// drop the binders of `for<'a> fn(&'a u8)`). `None` for another
    /// item.
    fn template_value_ty(&self, frame: &Frame, v: usize) -> Option<TyId> {
        if frame.inst == NONE || !self.id.bodies.is_empty() {
            return None;
        }
        let def = self.out.instances[frame.inst as usize].def;
        let template = self
            .body_of
            .get(def as usize)
            .copied()
            .filter(|&t| t != NONE)?;
        let at = self.b.bodies[template as usize].values as usize
            + v.checked_sub(self.b.bodies[frame.body as usize].values as usize)?;
        let ty = self.b.values.get(at)?.ty;
        let item = |t: TyId| match self.typed.types.kind(t) {
            TyKind::FnItem { def, .. } => Some(def),
            _ => None,
        };
        (item(ty).is_some() && item(ty) == item(self.b.values[v].ty)).then_some(ty)
    }

    /// Records `type_id` callee `v`'s type argument's identity hash.
    fn type_id(&mut self, frame: &mut Frame, v: usize) {
        let ident = self.use_identity(frame, v);
        if let TyKind::FnItem { targs, .. } = self.id.rt.kind(ident)
            && let &[t] = self.id.rt.list(targs)
        {
            let scope = crate::types::typeid::Scope::new(self.k, self.typed);
            let hash = crate::types::typeid::identity_hash(&self.id.rt.t, t, scope);
            self.out.type_ids.insert(v as u32, hash);
        }
    }

    /// Drop glue callee `v` over `targs`: the recipe of its sized
    /// referent type when its destruction runs code, discovered with
    /// the frame's cleanup; a slice's element recipe, an object's or
    /// object-tailed struct's table entry, or the recipe of another
    /// struct with an unsized tail. An unsized referent whose
    /// destruction runs no code takes the glue's instance, its empty
    /// body (`false`).
    fn drop_glue(&mut self, frame: &mut Frame, v: usize, targs: List) -> LResult<bool> {
        let &[t] = self.typed.types.list(targs) else {
            return Ok(false);
        };
        let t = self.typed.types.erase_regions(t);
        self.lay_out(t)?;
        let layout = self.typed.layouts.get(t);
        if !layout.is_sized() {
            let elem = match self.typed.types.kind(t) {
                TyKind::Slice(elem) => elem,
                TyKind::Dynamic { .. } => {
                    self.out.drop_glue.insert(v as u32, NONE);
                    self.out.object_glue.insert(v as u32, (t, Vec::new()));
                    return Ok(true);
                }
                _ if !Recipes::destroys(self.typed, t) => return Ok(false),
                _ => {
                    // Under `--panic=unwind` the struct's own glue
                    // destroys its fields and tail as one drop group.
                    let Some(fields) = Recipes::object_tail_parts(self.typed, t)
                        .filter(|fields| !self.unwind || fields.is_empty())
                    else {
                        let recipe = self.recipe_of(t)?;
                        frame.glue.push(recipe);
                        self.out.drop_glue.insert(v as u32, NONE);
                        self.out.slice_glue.insert(v as u32, (recipe, 0));
                        return Ok(true);
                    };
                    let recipes: Vec<u32> = fields
                        .into_iter()
                        .map(|f| self.recipe_of(f))
                        .collect::<LResult<_>>()?;
                    frame.glue.extend_from_slice(&recipes);
                    self.out.drop_glue.insert(v as u32, NONE);
                    self.out.object_glue.insert(v as u32, (t, recipes));
                    return Ok(true);
                }
            };
            self.lay_out(elem)?;
            let elem_layout = *self.typed.layouts.get(elem);
            if !elem_layout.needs_drop() {
                return Ok(false);
            }
            // Under `--panic=unwind` the slice's own glue destroys the
            // elements as one drop group, as the reference's
            // `rg.drop.N(ptr, len)` does; else they are destroyed in
            // place by their recipe.
            let subject = if self.unwind { t } else { elem };
            let recipe = self.recipe_of(subject)?;
            frame.glue.push(recipe);
            self.out.drop_glue.insert(v as u32, NONE);
            self.out
                .slice_glue
                .insert(v as u32, (recipe, elem_layout.size));
            return Ok(true);
        }
        let recipe = self.recipe_of(t)?;
        if recipe != NONE {
            frame.glue.push(recipe);
        }
        self.out.drop_glue.insert(v as u32, recipe);
        Ok(true)
    }

    /// Whether trait member `def` of function item `item_ty` is
    /// `Clone::clone` of a closure, tuple or function that is `Copy`,
    /// which no impl defines (rustc's builtin `Clone`).
    fn copy_clone(&self, def: u32, item_ty: TyId) -> bool {
        let Some(t) = self.clone_subject(def, item_ty) else {
            return false;
        };
        let types = &self.typed.types;
        let builtin = matches!(
            types.kind(t),
            TyKind::Closure { .. }
                | TyKind::Tuple(_)
                | TyKind::FnItem { .. }
                | TyKind::Function { .. }
        );
        builtin && self.typed.adts.is_copy(types, t)
    }

    /// Callee `item_ty` itself when it is a provided member of `Clone`
    /// but `clone` (`def`, `clone_from`) over a closure or tuple, whose
    /// `Clone` is rustc's builtin: no impl defines it, so the trait's
    /// default body is its instance, and its own `clone` call is the
    /// builtin one (`Vec<(String, String)>::clone_from` clones its
    /// elements by `<(String, String)>::clone_from`).
    fn builtin_provided(&self, def: u32, item_ty: TyId) -> Option<TyId> {
        let traits = &self.typed.traits;
        let clone = traits.lang_trait(crate::types::traits::Lang::Clone)?;
        if traits.member_of.get(&def) != traits.of_def.get(&clone)
            || self.k.name(self.k.defs[def as usize].name) == "clone"
        {
            return None;
        }
        let types = &self.typed.types;
        let TyKind::FnItem { targs, .. } = types.kind(item_ty) else {
            return None;
        };
        let &subject = types.list(targs).first()?;
        matches!(
            types.kind(subject),
            TyKind::Closure { .. } | TyKind::Tuple(_)
        )
        .then_some(item_ty)
    }

    /// The `Self` of callee `item_ty` when it is `Clone::clone` (`def`).
    fn clone_subject(&self, def: u32, item_ty: TyId) -> Option<TyId> {
        let traits = &self.typed.traits;
        let clone = traits.lang_trait(crate::types::traits::Lang::Clone)?;
        if traits.member_of.get(&def) != traits.of_def.get(&clone)
            || self.k.name(self.k.defs[def as usize].name) != "clone"
        {
            return None;
        }
        let types = &self.typed.types;
        let TyKind::FnItem { targs, .. } = types.kind(item_ty) else {
            return None;
        };
        types.list(targs).first().copied()
    }

    /// rustc's own `Clone::clone` (`def`, callee `item_ty`) of a closure
    /// or tuple that is not `Copy`: the leaves whose types' own `clone`
    /// (demanded and walked here) the copy's fields take, or `None` when
    /// one has none (the call is then unresolved).
    fn builtin_clone(
        &mut self,
        frame: &mut Frame,
        def: u32,
        item_ty: TyId,
    ) -> LResult<Option<Vec<CloneLeaf>>> {
        let Some(t) = self.clone_subject(def, item_ty) else {
            return Ok(None);
        };
        let t = self.typed.types.erase_regions(t);
        self.lay_out(t)?;
        let mut out = CloneLeaves::default();
        let found = self.clone_leaves(frame, (def, t), 0, &mut out)?;
        Ok(found.then_some(out.leaves))
    }

    /// Appends the leaves of builtin `Clone` subject `t` (a closure's
    /// captures, a tuple's elements), `at` bytes into the value, depth
    /// first as rustc's clone shim clones them: each field that is not
    /// `Copy` is its type's `clone`, or a nested closure or tuple's own
    /// leaves. `false` for another type or a field with no `Clone`.
    fn clone_leaves(
        &mut self,
        frame: &mut Frame,
        (def, t): (u32, TyId),
        at: u64,
        out: &mut CloneLeaves,
    ) -> LResult<bool> {
        let fields = match self.typed.types.kind(t) {
            TyKind::Closure { id, targs, .. } => self.typed.types.closure_fields(id, targs),
            TyKind::Tuple(items) => items,
            _ => return Ok(false),
        };
        let fields: Vec<TyId> = self.typed.types.list(fields).to_vec();
        for (index, f) in fields.into_iter().enumerate() {
            if self.typed.adts.is_copy(&self.typed.types, f) {
                continue;
            }
            let offset = at + self.typed.layouts.offset(t, index as u32);
            let before = out.cloned.len();
            out.path.push(index as u32);
            let (target, member) = self.member_target(def, &[f])?;
            if target != NONE {
                if let Some(member) = member {
                    self.walk_frame(member.body, member)?;
                }
                out.leaves.push(CloneLeaf {
                    path: out.path.as_slice().into(),
                    target,
                    cloned: out.cloned.clone(),
                });
            } else if !self.clone_leaves(frame, (def, f), offset, out)? {
                return Ok(false);
            }
            out.path.pop();
            out.cloned.truncate(before);
            let f = self.typed.types.erase_regions(f);
            self.lay_out(f)?;
            if self.unwind && self.typed.layouts.get(f).needs_drop() {
                let recipe = self.recipe_of(f)?;
                frame.glue.push(recipe);
                out.cloned.push((recipe, offset));
            }
        }
        Ok(true)
    }

    /// A callee type's function item through the references a callable
    /// bound's call borrows it by, and their count.
    fn callable_item(&self, mut ty: TyId) -> (TyId, u32) {
        let mut borrows = 0;
        while let TyKind::Reference { referent, .. } = self.typed.types.kind(ty) {
            ty = referent;
            borrows += 1;
        }
        (ty, borrows)
    }

    /// `ty` (`borrows` references to a function item) with `item` as
    /// its function item.
    fn rewrap(&mut self, ty: TyId, borrows: u32, item: TyId) -> TyId {
        if borrows == 0 {
            return item;
        }
        let TyKind::Reference {
            mutable,
            region,
            referent,
        } = self.typed.types.kind(ty)
        else {
            return item;
        };
        let inner = self.rewrap(referent, borrows - 1, item);
        self.typed.types.intern(TyKind::Reference {
            mutable,
            region,
            referent: inner,
        })
    }

    /// The identity of the function item callable-bound call `call` of
    /// `frame` borrows: the region type the region check recorded for the
    /// call's callee expression, under the instance's identity arguments,
    /// through its references.
    fn callable_identity(&mut self, frame: &mut Frame, call: usize, used: u32) -> Option<RTy> {
        let record = self.b.bodies[frame.body as usize];
        let at = self.id.facts_of(record.source)?;
        let b: &Bodies = self.b;
        let sources = frame
            .sources
            .get_or_insert_with(|| value_sources(b, frame.body));
        let node = sources[call - record.values as usize];
        let ast = &self.k.files[record.source.0 as usize].ast;
        let crate::syntax::Kind::Call { mut callee, .. } =
            ast.node(crate::syntax::NodeId::from_index(node)).kind
        else {
            return None;
        };
        while let crate::syntax::Kind::Group(inner) = ast.node(callee).kind {
            callee = inner;
        }
        let value = self.id.facts(at).node(callee.index())?.value;
        let mut ident = self.id.canonical_use(at, value);
        let ident_args = self.ident_args(frame);
        if ident_args != List::EMPTY {
            ident = self.id.subst(ident, ident_args);
            ident = self.id.normalized(self.typed, ident);
        }
        while let TyKind::Reference { referent, .. } = self.id.rt.kind(ident) {
            ident = referent;
        }
        let resolved = matches!(self.id.rt.kind(ident), TyKind::FnItem { def, .. } if def == used);
        resolved.then_some(ident)
    }

    /// The function item region type the region check recorded for the
    /// path of value `v` of `frame`'s body, with canonical regions.
    fn region_identity(&mut self, frame: &mut Frame, v: usize) -> Option<RTy> {
        let TyKind::FnItem { def: used, .. } = self.typed.types.kind(self.b.values[v].ty) else {
            return None;
        };
        self.region_identity_of(frame, v, used)
    }

    /// [`Self::region_identity`] of a use of item `used`.
    fn region_identity_of(&mut self, frame: &mut Frame, v: usize, used: u32) -> Option<RTy> {
        let (at, value) = self.use_value(frame, v, used)?;
        Some(self.id.canonical_use(at, value))
    }

    /// The facts body and region type the region check recorded for use
    /// `v` of item `used` in `frame`'s body.
    fn use_value(&mut self, frame: &mut Frame, v: usize, used: u32) -> Option<(u32, RTy)> {
        let record = self.b.bodies[frame.body as usize];
        let at = self.id.facts_of(record.source)?;
        let b: &Bodies = self.b;
        let sources = frame
            .sources
            .get_or_insert_with(|| value_sources(b, frame.body));
        let node = sources[v - record.values as usize];
        let facts = self.id.facts(at);
        // A path's value is its item; a dot call's callee shares the
        // call's node, whose method item the region check keeps apart.
        // A `for` loop's `next` callee's node is its pattern, whose
        // note has no value.
        let item = |ty: RTy| {
            ty != NONE && matches!(self.id.rt.kind(ty), TyKind::FnItem { def, .. } if def == used)
        };
        let value = match facts.node(node).map(|n| n.value) {
            Some(value) if item(value) => value,
            _ => facts.callee(node).filter(|&c| item(c))?,
        };
        Some((at, value))
    }

    /// The split closures ([`Self::split`]) of use `v` of item `def` over
    /// erased type arguments `targs`, computed only when one of them is a
    /// capturing closure.
    fn use_splits(&mut self, frame: &mut Frame, v: usize, def: u32, targs: List) -> Vec<u32> {
        let types = &self.typed.types;
        let closure = types.list(targs).iter().any(|&t| {
            let (mut t, mut depth) = (t, 0);
            while let TyKind::Reference { referent, .. } = types.kind(t)
                && depth < 64
            {
                (t, depth) = (referent, depth + 1);
            }
            matches!(types.kind(t), TyKind::Closure { id, .. } if !self.typed.closures.recs[id as usize].captures.is_empty())
        });
        let args = self.ident_args(frame);
        match closure.then(|| self.use_value(frame, v, def)).flatten() {
            Some((at, value)) => self.id.split_closures(at, value, args),
            None => Vec::new(),
        }
    }
}

impl Walk<'_> {
    /// The identity of trait member use `v` of `frame` that selected
    /// impl member `resolved`: the region check's identity of the trait
    /// member's use under the instance's identity arguments, its opaque
    /// types revealed, with the impl's parameters bound by matching the
    /// impl's trait arguments against the use's (their regions kept), an
    /// unmatched one erased, then the member's own arguments. `None`
    /// without facts or when the match fails.
    fn member_identity(
        &mut self,
        frame: &mut Frame,
        v: usize,
        trait_member: u32,
        resolved: TyId,
    ) -> Option<RTy> {
        let TyKind::FnItem {
            def: member,
            targs: resolved_targs,
            ..
        } = self.typed.types.kind(resolved)
        else {
            return None;
        };
        let &imp = self.typed.traits.impl_member.get(&member)?;
        let mut ident = self.region_identity_of(frame, v, trait_member)?;
        let ident_args = self.ident_args(frame);
        if ident_args != List::EMPTY {
            ident = self.id.subst(ident, ident_args);
            ident = self.id.normalized(self.typed, ident);
        }
        ident = self.reveal_ident(ident);
        let TyKind::FnItem {
            targs: use_targs, ..
        } = self.id.rt.kind(ident)
        else {
            return None;
        };
        let use_targs: Vec<RTy> = self.id.rt.list(use_targs).to_vec();
        let (self_def, tref) = {
            let i = &self.typed.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let params: Vec<u32> = self
            .typed
            .params_of(self_def)
            .iter()
            .map(|p| p.def)
            .collect();
        let templates: Vec<TyId> = self.typed.types.list(tref.targs).to_vec();
        let n = templates.len();
        if use_targs.len() < n {
            return None;
        }
        let mut out = vec![NONE; params.len()];
        // The member's lifetimes the impl's header names take the use's
        // regions: two borrowed uses of `impl<'a> A for S<'a>`'s method
        // are two instances, as an inherent method's (the reference's;
        // `generic-storage/checked-split-empty-zst`).
        let lifetimes = self.typed.generics_of(member).0;
        let mut regions = vec![NONE; lifetimes.len()];
        // Its trait application's regions bind first: `<D<S> as
        // Convert<'static, u16>>::go` and `<D<S> as Convert<'_, u16>>::go`
        // for `impl<'de, A> Convert<'de, u16> for D<A>` are two instances,
        // and `data.variant::<u8>()` under `A: EA<'de>` in two instances
        // over `Access<'1>` and `Access<'2>` one, `impl<'de> EA<'de> for
        // Access<'de>`'s `'de` the caller's own (the reference's;
        // `projected-lifetime-headers/trait-argument`, `pending-
        // projections/region-mapped-variant`). A trait's lifetimes lead
        // its member's early ones.
        if let TyKind::FnItem { args: use_args, .. } = self.id.rt.kind(ident) {
            let use_args = self.id.rt.list(use_args);
            for (&tpl, &actual) in self.typed.types.list(tref.args).iter().zip(use_args) {
                if let Some((0, i)) = ty::Region::from_raw(tpl).as_bound()
                    && let Some(slot) = regions.get_mut(i as usize)
                    && *slot == NONE
                {
                    *slot = actual;
                }
            }
        }
        for (&tpl, &actual) in templates.iter().zip(&use_targs) {
            self.bind_rt(tpl, actual, &params, (&mut out, &mut regions));
        }
        let resolved_targs: Vec<TyId> = self.typed.types.list(resolved_targs).to_vec();
        if resolved_targs.len() != params.len() + use_targs.len() - n {
            return None;
        }
        for (i, slot) in out.iter_mut().enumerate() {
            if *slot == NONE {
                *slot = self.id.erased(self.typed, resolved_targs[i]);
            }
        }
        out.extend_from_slice(&use_targs[n..]);
        let base = self.id.erased(self.typed, resolved);
        let TyKind::FnItem {
            def, sig, mut args, ..
        } = self.id.rt.kind(base)
        else {
            return None;
        };
        if regions.iter().any(|&r| r != NONE) {
            let early: Vec<u32> = lifetimes
                .iter()
                .zip(&regions)
                .filter(|(p, _)| p.early)
                .map(|(_, &r)| {
                    if r == NONE {
                        ty::Region::STATIC.raw()
                    } else {
                        r
                    }
                })
                .collect();
            args = self.id.rt.t.intern_list(&early);
        }
        let targs = self.id.rt.t.intern_list(&out);
        Some(self.id.rt.t.intern(TyKind::FnItem {
            def,
            sig,
            args,
            targs,
        }))
    }

    /// Identity `ty` with its opaque types revealed: their hidden types
    /// (regions `'static`) under their identity arguments. A trait
    /// method's result stays: its impl decides it.
    fn reveal_ident(&mut self, ty: RTy) -> RTy {
        if self.typed.opaques.decls.is_empty() || !self.id.rt.t.has_opaques(ty) {
            return ty;
        }
        // (An import may have stated more since the last.)
        for at in self.hidden.len()..self.typed.opaques.decls.len() {
            let hidden = match self.typed.opaques.decls[at].hidden {
                NONE => NONE,
                _ if self.typed.types.is_trait_result(at as u32) => NONE,
                h => self.id.erased(self.typed, h),
            };
            self.hidden.push(hidden);
        }
        let hidden = &self.hidden;
        let of = |i: u32| hidden[i as usize];
        self.id.rt.t.reveal_with(ty, &of, 64)
    }

    /// Binds the impl parameters (`params`, by definition) template `tpl`
    /// names to the parts of identity `actual` they match, and its
    /// lifetimes (`bound(0, i)`) to the regions there.
    fn bind_rt(
        &self,
        tpl: TyId,
        actual: RTy,
        params: &[u32],
        (out, regions): (&mut [RTy], &mut [u32]),
    ) {
        let mut stack = vec![(tpl, actual)];
        let (types, rt) = (&self.typed.types, &self.id.rt);
        while let Some((t, a)) = stack.pop() {
            let lists = |l: List, m: List, stack: &mut Vec<(TyId, RTy)>| {
                let (l, m) = (types.list(l), rt.list(m));
                if l.len() == m.len() {
                    stack.extend(l.iter().copied().zip(m.iter().copied()));
                }
            };
            let mut region = |tpl: u32, actual: u32| {
                if let Some((0, i)) = ty::Region::from_raw(tpl).as_bound()
                    && let Some(slot) = regions.get_mut(i as usize)
                    && *slot == NONE
                {
                    *slot = actual;
                }
            };
            match (types.kind(t), rt.kind(a)) {
                (TyKind::Param { def, .. }, _) => {
                    if let Some(i) = params.iter().position(|&p| p == def)
                        && out[i] == NONE
                    {
                        out[i] = a;
                    }
                }
                (TyKind::Tuple(l), TyKind::Tuple(m)) => lists(l, m, &mut stack),
                (
                    TyKind::Adt {
                        def: d,
                        args: r,
                        targs: l,
                    },
                    TyKind::Adt {
                        def: e,
                        args: q,
                        targs: m,
                    },
                ) if d == e => {
                    let (r, q) = (types.list(r), rt.list(q));
                    if r.len() == q.len() {
                        r.iter().zip(q).for_each(|(&x, &y)| region(x, y));
                    }
                    lists(l, m, &mut stack)
                }
                (
                    TyKind::Reference {
                        region: x,
                        referent: l,
                        ..
                    },
                    TyKind::Reference {
                        region: y,
                        referent: m,
                        ..
                    },
                ) => {
                    region(x.raw(), y.raw());
                    stack.push((l, m));
                }
                (
                    TyKind::FnItem {
                        def: d, targs: l, ..
                    },
                    TyKind::FnItem {
                        def: e, targs: m, ..
                    },
                ) if d == e => lists(l, m, &mut stack),
                (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. })
                | (TyKind::Slice(x), TyKind::Slice(y))
                | (TyKind::Array { elem: x, .. }, TyKind::Array { elem: y, .. }) => {
                    stack.push((x, y))
                }
                _ => {}
            }
        }
    }
}

/// Replaces every opaque type of every body's types by its hidden type
/// ([`Typed::reveal`]) once the ownership checks are done, before the
/// destruction plan: the locals, values, call signatures, associated
/// constant arguments, projections and each body's result and signature;
/// the new types are laid out. Identities keep them unrevealed.
pub fn reveal_crate(k: &Crate, typed: &mut Typed, b: &mut Bodies) -> LResult<()> {
    if typed.finish_hidden().is_err() {
        return Err(LowerError::new(0, 0, RECURSIVE_OPAQUE));
    }
    // The instances of a crate that names no opaque type may still call
    // functions with one: those are revealed as they are imported.
    if typed.opaques.decls.is_empty() {
        return Ok(());
    }
    typed.publish_hidden();
    typed.reveal_imported();
    reveal_bodies(typed, b);
    let relayout = typed.reveal_fields() | typed.reveal_closures();
    // A revealed aggregate application (`H<u16>` for `H(mk())`) is an
    // instance of its own, as one written there would be (its
    // template's fields broke cleanup, drop-impl lookup and layout).
    typed
        .instantiate_own_records()
        .map_err(|e| LowerError::new(e.file, e.offset, e.message))?;
    if relayout {
        typed.layouts.reset();
    }
    crate::types::layout::extend(&typed.types, &typed.adts, k, &mut typed.layouts)
        .map_err(|e| LowerError::new(e.file, e.offset, e.message))
}

fn reveal_bodies(typed: &mut Typed, b: &mut Bodies) {
    fn reveal(typed: &mut Typed, ty: TyId) -> TyId {
        if ty == NONE { ty } else { typed.reveal(ty) }
    }
    for local in &mut b.locals {
        local.ty = reveal(typed, local.ty);
    }
    for value in &mut b.values {
        value.ty = reveal(typed, value.ty);
        match &mut value.rvalue {
            Rvalue::Call { signature, .. } => *signature = reveal(typed, *signature),
            Rvalue::Assoc { args, .. } if *args != List::EMPTY => {
                let items: Vec<TyId> = typed.types.list(*args).to_vec();
                let items: Vec<TyId> = items.into_iter().map(|t| typed.reveal(t)).collect();
                *args = typed.types.intern_list(&items);
            }
            _ => {}
        }
    }
    for p in &mut b.projections {
        p.ty = reveal(typed, p.ty);
    }
    for record in &mut b.bodies {
        record.result = reveal(typed, record.result);
        if let BodyKind::Function { signature } = &mut record.kind {
            *signature = reveal(typed, *signature);
        }
    }
}

/// The source node of each value of body `at`.
fn value_sources(b: &Bodies, at: u32) -> Vec<u32> {
    let [_, values, stmts, _, _] = b.ranges(at as usize);
    let mut out = vec![NONE; values.len()];
    for stmt in &b.stmts[stmts] {
        if let StmtKind::Value(v) = stmt.kind
            && let Some(slot) = out.get_mut(v as usize)
        {
            *slot = stmt.source;
        }
    }
    out
}

impl Walk<'_> {
    /// The static a projection chain of body `body` starts from.
    fn static_base(&self, body: u32, mut p: u32) -> Option<u32> {
        let first = self.b.bodies[body as usize].projections as usize;
        loop {
            match self.b.projections[first + p as usize].base {
                Place::Static(def) => return Some(def),
                Place::Projection(q) => p = q,
                _ => return None,
            }
        }
    }

    /// An error at body `at`'s root.
    fn body_error(&self, at: usize, message: &'static str) -> LowerError {
        LowerError::at_body(self.k, self.b, at, message)
    }

    /// An error at definition `def`'s item.
    fn def_error(&self, def: u32, message: &'static str) -> LowerError {
        let d = &self.k.defs[def as usize];
        if d.node == NONE || d.file == NONE {
            return LowerError::new(0, 0, message);
        }
        let ast = &self.k.files[d.file as usize].ast;
        let offset = ast.node(crate::syntax::NodeId::from_index(d.node)).span.lo;
        LowerError::new(d.file, offset, message)
    }

    /// The instance type of template type `t`.
    fn ty(&mut self, t: TyId, targs: &[TyId]) -> TyId {
        if t == NONE {
            return t;
        }
        if let Some(&done) = self.memo.get(&t) {
            return done;
        }
        let erased = self.instance_ty(t, targs);
        self.memo.insert(t, erased);
        erased
    }

    /// [`Walk::ty`] of a body copied under the arguments of list `list`.
    fn copied_ty(&mut self, t: TyId, targs: &[TyId], list: List) -> TyId {
        if t == NONE || t == ty::UNIT {
            return t;
        }
        if matches!(
            self.typed.types.kind(t),
            TyKind::Prim(_) | TyKind::Never | TyKind::Foreign { .. }
        ) {
            return t;
        }
        if let Some(&done) = self.shared.get(&(t, list)) {
            return done;
        }
        let erased = self.instance_ty(t, targs);
        self.shared.insert((t, list), erased);
        erased
    }

    fn instance_ty(&mut self, t: TyId, targs: &[TyId]) -> TyId {
        let s = Subst {
            regions: None,
            types: targs,
        };
        if self.kept.0 != targs {
            self.kept.0.clear();
            self.kept.0.extend_from_slice(targs);
            self.kept.1.clear();
        }
        let substituted = self.typed.types.subst_kept(t, s, &mut self.kept.1);
        // An instance's projections select their impls' definitions.
        let substituted = self.typed.normalize(substituted);
        // And its trait results their implementations.
        let substituted = match self.typed.types.has_trait_results(substituted) {
            true => self.typed.reveal(substituted),
            false => substituted,
        };
        let erased = self.typed.types.erase_regions(substituted);
        self.normalize_env(erased);
        erased
    }

    /// Appends the instance of template body `t` under `targs`.
    fn copy_body(&mut self, t: usize, targs: List) -> u32 {
        let mut args = std::mem::take(&mut self.copy_args);
        args.clear();
        args.extend_from_slice(self.typed.types.list(targs));
        let [locals, values, stmts, blocks, projections] = self.b.ranges(t);
        let mut record = self.b.bodies[t];
        let at = self.b.bodies.len() as u32;
        record.locals = self.b.locals.len() as u32;
        record.values = self.b.values.len() as u32;
        record.stmts = self.b.stmts.len() as u32;
        record.blocks = self.b.blocks.len() as u32;
        record.projections = self.b.projections.len() as u32;
        record.result = self.copied_ty(record.result, &args, targs);
        if let BodyKind::Function { signature } = record.kind {
            record.kind = BodyKind::Function {
                signature: self.copied_ty(signature, &args, targs),
            };
        }
        self.b.locals.reserve(locals.len());
        for l in locals {
            let mut local = self.b.locals[l];
            local.ty = self.copied_ty(local.ty, &args, targs);
            self.b.locals.push(local);
        }
        let mut has_variant = false;
        self.b.values.reserve(values.len());
        for v in values {
            let mut value = self.b.values[v];
            value.ty = self.copied_ty(value.ty, &args, targs);
            value.rvalue = match value.rvalue {
                Rvalue::Call {
                    signature,
                    callee,
                    args: list,
                } => Rvalue::Call {
                    signature: self.copied_ty(signature, &args, targs),
                    callee,
                    args: list,
                },
                Rvalue::Constant(def)
                    if self
                        .k
                        .defs
                        .get(def as usize)
                        .is_some_and(|d| d.kind == DefKind::Generic) =>
                {
                    let index = self.const_index(def);
                    self.out.aggregate_const |= !ty::is_scalar_param(value.ty);
                    self.scalar(args[index as usize], value.ty)
                }
                Rvalue::Assoc { def, args: list } => {
                    let mut items = std::mem::take(&mut self.assoc_args);
                    items.clear();
                    items.extend_from_slice(self.typed.types.list(list));
                    for item in &mut items {
                        *item = self.copied_ty(*item, &args, targs);
                    }
                    let interned = self.typed.types.intern_list(&items);
                    self.assoc_args = items;
                    Rvalue::Assoc {
                        def,
                        args: interned,
                    }
                }
                rvalue @ (Rvalue::Aggregate { .. } | Rvalue::IsVariant { .. }) => {
                    has_variant = true;
                    rvalue
                }
                rvalue => rvalue,
            };
            self.b.values.push(value);
        }
        let shift = record.stmts as i64 - stmts.start as i64;
        self.b.stmts.extend_from_within(stmts);
        self.b.blocks.reserve(blocks.len());
        for bl in blocks {
            let mut block = self.b.blocks[bl];
            block.first = (block.first as i64 + shift) as u32;
            block.end = (block.end as i64 + shift) as u32;
            self.b.blocks.push(block);
        }
        self.b.projections.reserve(projections.len());
        for p in projections {
            let mut proj = self.b.projections[p];
            proj.ty = self.copied_ty(proj.ty, &args, targs);
            if let ProjKind::Deref { mutable, .. } = proj.kind {
                proj.kind = ProjKind::Deref {
                    region: ty::Region::STATIC.raw(),
                    mutable,
                };
            }
            self.b.projections.push(proj);
        }
        self.copy_args = args;
        self.b.bodies.push(record);
        self.instance_variants(at as usize, has_variant);
        at
    }

    /// Maps the copied body `at`'s template variants to its aggregate
    /// instances' (after recording the instances of its new types).
    fn instance_variants(&mut self, at: usize, has_variant: bool) {
        if let Err(error) = self.typed.instantiate_own_records() {
            self.error
                .get_or_insert(LowerError::new(error.file, error.offset, error.message));
            return;
        }
        if !has_variant {
            return;
        }
        let [locals, values, _, _, projections] = self.b.ranges(at);
        let adts = &self.typed.adts;
        for v in values.clone() {
            let value = self.b.values[v];
            let rvalue = match value.rvalue {
                Rvalue::Aggregate { variant, args } => Rvalue::Aggregate {
                    variant: adts.variant_in(value.ty, variant),
                    args,
                },
                Rvalue::IsVariant { variant, place } => {
                    let ty = match place {
                        Place::Local(l) => self.b.locals[locals.start + l as usize].ty,
                        Place::Projection(p) => {
                            self.b.projections[projections.start + p as usize].ty
                        }
                        Place::Temporary(t) => self.b.values[values.start + t as usize].ty,
                        Place::Static(_) => NONE,
                    };
                    Rvalue::IsVariant {
                        variant: adts.variant_in(ty, variant),
                        place,
                    }
                }
                _ => continue,
            };
            self.b.values[v].rvalue = rvalue;
        }
    }

    /// A const parameter's value, substituted by `arg`, as a scalar of
    /// type `ty`.
    fn scalar(&mut self, arg: TyId, ty: TyId) -> Rvalue {
        let (_, bits) = self
            .typed
            .types
            .as_value(arg)
            .expect("a concrete const argument is a value");
        let scalar = match ty {
            ty::BOOL => Scalar::Bool(bits != 0),
            ty::CHAR => Scalar::Char(char::from_u32(bits as u32).unwrap_or('\0')),
            _ => Scalar::Integer(Bits::new(bits)),
        };
        let at = self.b.scalars.len() as u32;
        self.b.scalars.push(scalar);
        Rvalue::Scalar(at)
    }
}

/// Whether instance `i`'s arguments (its erased item type's) hold an
/// aggregate const value, which [`Walk::scalar`] cannot materialize.
pub fn aggregate_const_arg(types: &ty::Types, i: &Instance) -> bool {
    if i.item == NONE {
        return false;
    }
    let TyKind::FnItem { targs, .. } = types.kind(i.item) else {
        return false;
    };
    types.list(targs).iter().any(
        |&a| matches!(types.kind(a), TyKind::ConstValue { ty, .. } if !ty::is_scalar_param(ty)),
    )
}

/// Whether `k` is a source client: a `no_core` crate over a crate graph,
/// whose constructors' uses the reference instantiates as it does its
/// provider's templates, still counting them as ordinary bodies (a
/// source core's and an ordinary client's are ordinary bodies).
pub fn source_client(k: &Crate) -> bool {
    k.no_core && !k.imported.is_empty()
}
