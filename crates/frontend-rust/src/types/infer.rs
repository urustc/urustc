//! Per-body inference storage (PA9): type variables, the incomplete
//! shapes that contain them, unification and resolution to canonical
//! types.
//!
//! A [`T`] is either a canonical [`TyId`] or, with [`LOCAL`] set, an index
//! into the body's shape arena. A shape is a variable or a structure whose
//! children are `T`s. Shapes exist only while a body is checked; resolution
//! interns the complete structures into the shared canonical table.
//! Variables form a union-find forest whose roots carry their kind and
//! binding. Unification is structural and never recursive in the host
//! stack: it works through an explicit pair stack with an occurs check
//! on every binding.

mod decision;

use super::ty::{List, Region, TyId, TyKind, Types};
use crate::names::{FxMap, NONE};
use crate::short::Short;

/// A canonical type or a body-local shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct T(pub u32);

pub const LOCAL: u32 = 1 << 31;

impl T {
    pub fn canon(ty: TyId) -> T {
        debug_assert!(ty < LOCAL);
        T(ty)
    }

    pub fn as_canon(self) -> Option<TyId> {
        (self.0 & LOCAL == 0).then_some(self.0)
    }
}

/// The kind of an inference variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarKind {
    General,
    Int,
    Float,
}

/// A body-local shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Var(u32),
    /// Children are `items.0..items.1` of the child arena.
    Tuple(u32, u32),
    Array(T, u64),
    /// An array whose length is a const term (PA18): a canonical
    /// [`TyKind::ConstParam`] or a variable bound to a const term.
    ArrayN(T, T),
    /// A known `usize` length met by a length variable: interned as its
    /// value term on resolution.
    Len(u64),
    Slice(T),
    /// A pattern type over a local base (PA31, [`TyKind::Pattern`]).
    Pattern(T, u32),
    Pointer(bool, T),
    Reference(bool, Region, T),
    Function {
        binders: u32,
        is_unsafe: bool,
        c_abi: super::ty::Conv,
        params: (u32, u32),
        result: T,
    },
    /// A struct or enum with canonical region arguments and local type
    /// and const arguments, children `targs.0..targs.1` (PA18).
    Adt {
        def: u32,
        args: List,
        targs: (u32, u32),
    },
    /// A function item with local type and const arguments and its
    /// signature instantiated with them (PA18).
    FnItem {
        def: u32,
        sig: T,
        args: List,
        targs: (u32, u32),
    },
    /// An opaque application with canonical region arguments and local
    /// type arguments, children `targs.0..targs.1`, interned as it
    /// resolves (PA21: the semantic view's generalization of an opaque
    /// value, which the reference interns at writeback or as a goal
    /// commits, `guarantees/static-scalar`; over a numeric variable,
    /// `guarantees/type-capture`).
    Opaque {
        id: u32,
        args: List,
        targs: (u32, u32),
    },
    /// A closure or generated body over pending type arguments of its
    /// enclosing definition, children `targs.0..targs.1` (PA43: an
    /// imported function's published result is its body's own closure
    /// type, `base::ready(7)` with `T` open), interned as it resolves.
    Closure {
        id: u32,
        args: List,
        targs: (u32, u32),
    },
    /// A trait object of shape `shape` with canonical lifetime arguments
    /// and bound and local principal type arguments and equality values,
    /// children `targs.0..targs.1` (PA23: a generic signature's `&dyn
    /// A<T>` at a call, an impl header's `dyn A<T>` at a selection),
    /// interned as it resolves. Rigid, as an object is: two meet by their
    /// arguments under one shape.
    Dynamic {
        shape: List,
        args: List,
        targs: (u32, u32),
        region: Region,
    },
}

#[derive(Clone, Copy, Debug)]
struct Var {
    parent: u32,
    kind: VarKind,
    /// The target of a never coercion: falls back to `!`.
    diverging: bool,
    value: Option<T>,
    /// The goal serial when the variable was created, lowered to a bound
    /// variable's when a binding puts it in that variable's value (a
    /// root's is its class's earliest): no goal pushed before it can name
    /// the variable ([`Infer::born`]).
    born: u32,
    /// A pending projection waits on the variable: binding or merging it
    /// wakes those ([`Infer::woken`]).
    watched: bool,
    /// The projection whose variable is in the root's class
    /// ([`NO_PROJECTION`], or [`MANY_PROJECTIONS`] after merging two).
    projection: u32,
    /// The variable was created as a projection's own (not merged with
    /// one later): an application over it is nested in that projection.
    own_projection: bool,
    /// A pending opaque application's variable is in the root's class
    /// ([`Infer::opaque_met`]).
    opaque: bool,
    /// A waiting opaque application stalls on the variable: binding or
    /// merging it wakes those ([`Infer::opaque_stalls`]).
    opaque_watch: bool,
    /// The node of the first trait goal that decided the root's class: a
    /// type that disagrees with its value leaves that goal unmet
    /// ([`super::body::Body`]'s `decided_site`).
    decided: u32,
    /// The root's class met an operator's other operand while unknown: that
    /// it is a number is a guess ([`Infer::guess`]).
    guessed: bool,
}

/// Set in [`Var::decided`]'s node when it is a closure's, whose body gave
/// the variable's value.
pub(super) const CLOSURE: u32 = 1 << 31;
/// Of a decision ([`Infer::decided_step`]): the goal's selection gave the
/// value through a projection ([`Projection::given`]).
pub(super) const GIVEN: u32 = 1 << 30;
/// Set in [`Var::decided`]'s node when the goal is a callable bound that a
/// function meets, whose signature gave the variable's value.
pub(super) const CALLABLE: u32 = 1 << 29;
/// [`Infer::decided_step`] of a projection's variable.
pub(super) const NORMALIZED: u32 = u32::MAX - 1;

/// [`Var::projection`] of a class holding no projection's variable.
const NO_PROJECTION: u32 = u32::MAX;
/// [`Var::projection`] of a class holding several.
const MANY_PROJECTIONS: u32 = u32::MAX - 1;

/// A structural view of a type, canonical or local.
#[derive(Clone, Copy, Debug)]
pub enum View {
    Var(u32),
    Never,
    Prim,
    Tuple(Children),
    Array(T, u64),
    ArrayN(T, T),
    /// A type or const parameter or a const value term other than a
    /// `usize` value: equal only to itself.
    Rigid,
    /// A `usize` value term.
    Len(u64),
    Slice(T),
    /// A pattern type: its base and pattern (PA31).
    Pattern(T, u32),
    Pointer(bool, T),
    Reference(bool, Region, T),
    /// A function pointer; its binders, like every region, never decide
    /// unification.
    Function {
        is_unsafe: bool,
        c_abi: super::ty::Conv,
        params: Children,
        result: T,
    },
    /// A function item: its definition, signature and type arguments.
    FnItem(u32, T, Children),
    /// A struct or enum, by definition and type arguments: equal only to
    /// itself, whatever its region arguments.
    Adt(u32, Children),
    /// A closure's anonymous type (PA24), by its id: always canonical
    /// (its arguments are its enclosing body's identity).
    Closure(u32),
}

/// Children of a viewed tuple or function: a canonical list or a local
/// child range.
#[derive(Clone, Copy, Debug)]
pub enum Children {
    Canon(List),
    Local(u32, u32),
}

/// `m` as [`Mismatch::Projection`] when exactly one of `a` and `b` is a
/// rigid projection, or a rigid trait result (PA21: rustc's projection of
/// the synthesized associated type). Two rigid projections are aliases
/// related through their items and inputs, merely distinct when those
/// differ (PA20 release repair: `pending-projections/unrelated-variant-
/// error`, `repair-probes/rigid.txt`).
/// The canonical types of `items`, each canonical.
fn canon_items(items: &[T]) -> Short<TyId, 16> {
    let mut out = Short::new(0);
    out.extend(items.iter().map(|t| t.0));
    out
}

fn projection_mismatch(m: Mismatch, a: T, b: T, types: &Types) -> Mismatch {
    let rigid = |t: T| {
        t.as_canon()
            .is_some_and(|c| matches!(types.kind(c), TyKind::Projection { .. }))
    };
    let result = |t: T| {
        t.as_canon().is_some_and(
            |c| matches!(types.kind(c), TyKind::Opaque { id, .. } if types.is_trait_result(id)),
        )
    };
    let opaque = |t: T| {
        t.as_canon()
            .is_some_and(|c| matches!(types.kind(c), TyKind::Opaque { .. }))
    };
    match m {
        Mismatch::Types if rigid(a) != rigid(b) => Mismatch::Projection,
        // Two opaque types are merely distinct (`distinct-methods`).
        Mismatch::Types if result(a) && !opaque(b) || result(b) && !opaque(a) => {
            Mismatch::TraitResult
        }
        m => m,
    }
}

/// How canonical `a` and `b` disagree on a function pointer binder: its
/// count (distinct types) or which positions its regions bind (an
/// invalid region identity); regions bound outside the types are not
/// compared, other structure is unification's.
pub fn binders_differ(types: &Types, a: TyId, b: TyId) -> Option<Mismatch> {
    binder_walk(types, a, b, true)
}

/// [`binders_differ`] for the arguments of the rigid projections `a` and
/// `b` (equal up to regions) place side by side: where those must be
/// equal types (an impl method's signature against its trait's).
pub(super) fn projection_binders_differ(types: &Types, a: TyId, b: TyId) -> Option<Mismatch> {
    binder_walk(types, a, b, false)
}

/// [`binders_differ`] for the signatures of two callable objects, whose
/// own binders are the objects' and relate by subtyping (the region
/// checker's).
fn signature_binders_differ(types: &Types, a: TyId, b: TyId) -> Option<Mismatch> {
    let parts = |t: TyId| match types.kind(t) {
        TyKind::Function { params, result, .. } => Some((types.list(params), result)),
        _ => None,
    };
    let (Some((p, r)), Some((q, s))) = (parts(a), parts(b)) else {
        return binders_differ(types, a, b);
    };
    if p.len() != q.len() {
        return Some(Mismatch::Types);
    }
    let pairs = p.iter().copied().zip(q.iter().copied());
    (pairs.chain([(r, s)])).find_map(|(x, y)| binders_differ(types, x, y))
}

/// The binder disagreement of `a` and `b`, compared everywhere when
/// `strict`, else only inside rigid projections' type arguments (whose
/// own binders alone are compared: the enclosing signature's lifetimes
/// are the region check's).
fn binder_walk(types: &Types, a: TyId, b: TyId, strict: bool) -> Option<Mismatch> {
    // `(a, b, depth, base)`: `base` the depth comparison starts at.
    let mut stack = vec![(a, b, 0u32, strict.then_some(0u32))];
    while let Some((a, b, depth, base)) = stack.pop() {
        if a == b {
            continue;
        }
        let inner = |r: Region| match base {
            Some(base) => r.as_bound().filter(|&(d, _)| d < depth - base),
            None => None,
        };
        let regions = |x: List, y: List| {
            let (x, y) = (types.list(x), types.list(y));
            base.is_some()
                && (x.len() != y.len()
                    || x.iter()
                        .zip(y)
                        .any(|(&p, &q)| inner(Region::from_raw(p)) != inner(Region::from_raw(q))))
        };
        let mut children = |x: List, y: List, depth: u32, base: Option<u32>| {
            stack.extend(
                types
                    .list(x)
                    .iter()
                    .zip(types.list(y))
                    .map(|(&p, &q)| (p, q, depth, base)),
            );
        };
        match (types.kind(a), types.kind(b)) {
            (
                TyKind::Function {
                    binders: m,
                    params: p,
                    result: r,
                    ..
                },
                TyKind::Function {
                    binders: n,
                    params: q,
                    result: s,
                    ..
                },
            ) => {
                if base.is_some() && (m != n || types.list(p).len() != types.list(q).len()) {
                    return Some(Mismatch::Types);
                }
                children(p, q, depth + 1, base);
                stack.push((r, s, depth + 1, base));
            }
            (
                TyKind::Reference {
                    region: r,
                    referent: x,
                    ..
                },
                TyKind::Reference {
                    region: s,
                    referent: y,
                    ..
                },
            ) => {
                if inner(r) != inner(s) {
                    return Some(Mismatch::Binders);
                }
                stack.push((x, y, depth, base));
            }
            (
                TyKind::Projection {
                    args: r, targs: x, ..
                },
                TyKind::Projection {
                    args: s, targs: y, ..
                },
            ) => {
                if regions(r, s) {
                    return Some(Mismatch::Binders);
                }
                children(x, y, depth, Some(base.unwrap_or(depth)));
            }
            (
                TyKind::Adt {
                    args: r, targs: x, ..
                },
                TyKind::Adt {
                    args: s, targs: y, ..
                },
            )
            | (
                TyKind::Opaque {
                    args: r, targs: x, ..
                },
                TyKind::Opaque {
                    args: s, targs: y, ..
                },
            ) => {
                if regions(r, s) {
                    return Some(Mismatch::Binders);
                }
                children(x, y, depth, base);
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) => children(x, y, depth, base),
            (TyKind::Array { elem: x, .. }, TyKind::Array { elem: y, .. })
            | (TyKind::ArrayN { elem: x, .. }, TyKind::ArrayN { elem: y, .. })
            | (TyKind::Slice(x), TyKind::Slice(y))
            | (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. }) => {
                stack.push((x, y, depth, base))
            }
            _ => {}
        }
    }
    None
}

/// Why two types do not unify.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mismatch {
    Types,
    Occurs,
    /// Distinct types one of which is a rigid projection: an equality
    /// the body's assumptions do not prove (PA20).
    Projection,
    /// Distinct types one of which is a rigid trait result (PA21).
    TraitResult,
    /// Types whose function pointer binders bind different positions
    /// where types must be equal (PA21).
    Binders,
}

/// The inference state of one body.
#[derive(Default)]
pub struct Infer {
    shapes: Vec<Shape>,
    children: Vec<T>,
    vars: Vec<Var>,
    /// The shape index that stands for each variable.
    var_shape: Vec<u32>,
    /// Scratch pair stack for unification.
    pairs: Vec<(T, T)>,
    /// Scratch stack of the occurs check.
    occurs_stack: Vec<T>,
    /// Scratch set of the local types a long occurs check walked.
    occurs_seen: FxMap<T, ()>,
    /// Per shape, its canonical type once resolved, or [`UNRESOLVED`].
    /// Valid only once defaults are applied, when bindings are final.
    resolved: Vec<TyId>,
    /// Scratch of resolution: open shapes with their next child, and the
    /// child types of the structure being interned.
    resolve_stack: Vec<(u32, u32)>,
    items: Vec<TyId>,
    /// While a probe is open, each variable record before its first
    /// change (PA19's isolated candidate equations).
    undo: Vec<(u32, Var)>,
    /// The open probes' marks.
    probes: Vec<Probe>,
    /// The shapes whose resolution was memoized while a probe was open:
    /// a rollback forgets those since its probe opened (they may rest
    /// on its bindings), and keeps the earlier ones, whose variables it
    /// cannot unbind. Forgetting the whole memo instead made every probe
    /// cost the body's shapes.
    resolved_log: Vec<u32>,
    /// The shapes whose resolution was memoized since
    /// [`Self::rebind_regions`] last forgot them all: it forgets only
    /// these (N deferred picks rebinding in one body stay linear).
    memo_log: Vec<u32>,
    /// The body's trait goals pushed so far: the next goal's serial
    /// (PA19, [`super::solve::Goal::serial`]).
    pub goal_serial: u32,
    /// The node of the trait goal a pass selects (`NONE + 1` encoded as 0:
    /// none), which decides the older variables bound or merged meanwhile
    /// ([`Var::decided`]).
    pub deciding: u32,
    /// The associated type projections an instantiation met, each
    /// standing for a fresh variable until the body normalizes it (PA20;
    /// rustc's `normalize` with a projection obligation). Settled ones
    /// stay, marked `done`, so a probe's mark keeps its meaning.
    pub projections: Vec<Projection>,
    /// The uses' projections settled while their implementation left a
    /// trait argument open ([`super::body::Body`]'s `open_result`).
    pub open_results: Vec<u32>,
    /// The first projection no normalization pass has examined.
    pub projection_scan: u32,
    /// The node of the coercion or unification being made (`NONE + 1`
    /// encoded as 0: none): a pending projection's variable bound there
    /// records it ([`Projection::bound`]).
    pub site: u32,
    /// The pending projections each watched root variable stalls
    /// (rustc's `stalled_on`): a pass revisits them only once that
    /// variable is bound or merged, so a body of projections pending on
    /// later statements stays linear.
    pub stalled: FxMap<u32, Vec<u32>>,
    /// The watched variables bound or merged since the last pass (a
    /// rolled-back binding wakes spuriously; the pass checks the
    /// variable before revisiting).
    pub woken: Vec<u32>,
    /// Pending projections of one associated type whose variables merged,
    /// for the next normalization pass ([`Body::meet_families`]).
    ///
    /// [`Body::meet_families`]: super::body::Body
    pub met: Vec<(u32, u32)>,
    /// Whether two classes holding pending opaque applications'
    /// variables merged since the body last met them
    /// ([`super::body::Body::meet_pending_opaques`]; a rolled-back merge
    /// sets it spuriously).
    pub opaque_met: bool,
    /// The waiting opaque applications (their variables' shapes) each
    /// watched root variable stalls, as [`Self::stalled`] does
    /// projections: a settling pass revisits one only once a variable it
    /// waits on is bound or merged, so N applications waiting on later
    /// statements stay linear ([`super::body::Body::settle_opaques`]).
    pub opaque_stalls: FxMap<u32, Vec<u32>>,
    /// The watched variables bound or merged since the last settling
    /// pass (a rolled-back binding wakes spuriously).
    pub opaque_woken: Vec<u32>,
    /// The stalled applications, out of [`Self::opaques`] (which holds
    /// the others in creation order), by their variables' shapes.
    pub parked: FxMap<u32, (T, u32, List, Vec<T>, bool)>,
    /// The parked applications a wake released, back in [`Self::opaques`]
    /// at the next full settling pass.
    pub released: Vec<u32>,
    /// At least the largest region variable a parked application's
    /// lifetime arguments name.
    pub parked_region: u32,
    /// The first projection a pass visited over each closed application
    /// `(def, args, targs)` (its arguments canonical): an identical later
    /// one shares its variable instead of instantiating the definition
    /// again (a definition naming a projection twice would otherwise
    /// double the body's projections per level). Filled outside probes
    /// only, so no rollback reaches it.
    pub closed: FxMap<(u32, List, Vec<TyId>, u32), u32>,
    /// The impl whose definition settled each first closed application
    /// ([`Infer::closed`]): an equality a later one closes onto it meets
    /// that definition in binder structure ([`super::eqshape`]).
    pub closed_picks: FxMap<u32, u32>,
    /// The type arguments a use gave closed to the item whose equality
    /// is each projection, by index, where its value names parameters
    /// (outside probes): the value's binder structure is compared with
    /// them ([`super::eqshape`]).
    pub equality_args: FxMap<u32, Vec<TyId>>,
    /// The semantic view's variable class (root) of each projection an
    /// identical earlier one closed, mapped to that one's: an
    /// application over either is the same closed application
    /// ([`Infer::closed`]). Filled outside probes only.
    pub same_class: FxMap<u32, u32>,
    /// The complete normal form of each closed associated equality
    /// projection an impl selection normalized to bind its parameters
    /// (`Body::bind_impl_equalities`), by declaration and canonical
    /// inputs, valid while the type table's rollback generation is
    /// `equality_generation`: a chain of N impls that bind through each
    /// other normalized its tail once per level (cubic in N).
    pub equality_normals: FxMap<(u32, Vec<TyId>), TyId>,
    pub equality_generation: u32,
    /// The greatest type the memo names (a key input or a normal form):
    /// a rollback to an extent above it keeps the memo valid
    /// (`Body::keep_equality_normals`).
    pub equality_max: TyId,
    /// While set, [`Self::instantiate`] keeps an aggregate over the
    /// template's parameters a local shape even when its arguments are
    /// canonical: the semantic view interns a struct expression's field
    /// types as the body resolves them (PA20 `field-normalization/nested`).
    pub lazy_aggregates: bool,
    /// With [`Self::lazy_aggregates`], references, slices and pointers
    /// stay local shapes too (a quantified goal's types, PA21).
    pub lazy_shapes: bool,
    /// While set, [`Self::instantiate`] moves a canonical argument's
    /// free bound regions under the function binders it is inserted
    /// below, as [`Types::subst`] does (the semantic view's `for` loop
    /// callee over a parameter's declared type, PA26 loop 160).
    pub shift_args: bool,
    /// The function binders [`Self::instantiate`] is under.
    binder: u32,
    /// The fn pointer binders [`Self::instantiate`] is under: an item
    /// signature's own function type is not one (its lifetimes are the
    /// item's, `bound(0, i)` in its parameters).
    pointer_depth: u32,
    /// The binder region count of the innermost fn pointer instantiated.
    pointer_scope: u32,
    /// An instantiation interning no closed projection application (a
    /// goal argument its goal's visit interns whole,
    /// [`super::body::Body::pointer_goal_proof`]).
    pub quiet_closed: bool,
    /// Set for a signature whose whole result is a projection its use
    /// maps to its normal form: the application is not interned
    /// ([`super::body::Body::early_use`]).
    pub quiet_result: bool,
    /// Set while [`Self::instantiate`] enters a function item's signature.
    item_signature: bool,
    /// While set (the semantic view, outside probes), unification leaves
    /// a pending projection's own variable unbound: the value it met is
    /// kept in [`Self::deferred`] until the projection's normalization
    /// binds it (`Body::flush_deferred`; linear: keyed by projection).
    pub defer_projections: bool,
    /// Diverging variables fall back to `()`, not `!`: the body belongs
    /// to a crate before edition 2024 (rustc's `DivergingFallbackBehavior::
    /// ToUnit` by the session edition, PA34).
    pub unit_fallback: bool,
    /// The deferred values by projection (index into `projections`).
    deferred: FxMap<u32, Vec<T>>,
    /// The opaque applications instantiated over pending arguments
    /// (PA21): each one's variable, declaration, region arguments and type
    /// arguments, settled once the arguments are known
    /// ([`super::body::Body::settle_opaques`]), and whether a defining
    /// body's identity application of it is its hidden variable (not in
    /// an item's signature).
    pub opaques: Vec<(T, u32, List, Vec<T>, bool)>,
    /// The opaque declarations the body being checked defines, each with
    /// its hidden type's variable and its identity type arguments (its
    /// owner's parameters): a use of one there over them is that variable
    /// (rustc's defining scope; PA21). A use over other arguments is
    /// another type (`f(n - 1, true)` in `f<T>`, PA21 `recursive-results/
    /// changed`).
    pub defining: Vec<(u32, T, List)>,
}

/// A projection `<targs[0] as owner<..>>::def` that variable `var`
/// stands for, its type arguments local.
#[derive(Clone, Debug)]
pub struct Projection {
    pub var: T,
    pub def: u32,
    pub owner: u32,
    pub args: List,
    pub targs: Vec<T>,
    /// Normalized (outside a probe), its variable unified.
    pub done: bool,
    /// The definitions substituted on the way to this projection (a
    /// written one is 0); bounded by rustc's recursion limit.
    pub depth: u32,
    /// The written projection's node in the body ([`NONE`] for one a
    /// signature or definition brought): where the impl its settlement
    /// selects reports unmet requirements.
    pub node: u32,
    /// The annotation that wrote it through an alias, or the field access
    /// whose field's type it is ([`NONE`] when unknown or
    /// [`Projection::node`]): where a projection no impl can
    /// normalize is reported once inference stops.
    pub site: u32,
    /// The coercion or unification that bound its variable while it was
    /// pending ([`NONE`] if none): where a normal form that disagrees is
    /// reported.
    pub bound: u32,
    /// The path whose item instantiation brought it ([`NONE`] for
    /// another): where the semantic view's quantified proof of its impl
    /// selection allocates its regions.
    pub use_at: u32,
    /// The value path or method call whose instantiation brought it, in
    /// every view ([`NONE`] for another): where conflicting assumed
    /// equalities are reported ([`super::Cx::conflicting_equality`]).
    pub brought: u32,
    /// The use whose requirement brought it, in every view, through the
    /// definitions substituted since ([`NONE`] for another): where its
    /// normal form disagrees when nothing bound it.
    pub origin: u32,
    /// Met where its aggregate's normalized storage gives it (a field
    /// access, PA20): the semantic view maps its impl's lifetimes to the
    /// goal's without a proof of its own.
    pub mapped: bool,
    /// The use whose where-clause goal brought it as a subject ([`NONE`]
    /// otherwise): the semantic view normalizes it under fresh regions at
    /// that node ([`super::body::Body`]'s goal proof, `loop103/m3`).
    pub goal_at: u32,
    /// An associated equality's projection ([`super::body::Body`]'s
    /// `push_equality`): at a use ([`Projection::goal_at`]) the semantic
    /// view proves it at the use's node as an annotation site's
    /// (`loop103/e4`: identity rows, the impl's regions, the header's
    /// pairs, then the value).
    pub equality: bool,
    /// An equality an impl selected for a use requires, not the use
    /// itself ([`super::solve::Goal::top`]): it fails as the obligation.
    pub condition: bool,
    /// An argument the selection of the goal at [`Projection::origin`]
    /// gives its trait (an implementation's header's, an open opaque
    /// type's bound's): another normal form leaves that goal unmet
    /// ([`Infer::give_from`]).
    pub given: bool,
    /// A quantified associated equality's (`for<'a> T: A<'a, Out = X>`):
    /// a normal form other than the value leaves the bound unproved
    /// rather than mistyped (reference `equality-wrong-impl-result`); an
    /// object's member's bound's likewise.
    pub quantified: bool,
    /// An equality, or a projection its normal form names: a normal form
    /// other than the value fails as the body ends
    /// ([`super::body::Body::unmet_equality`]).
    pub equated: bool,
    /// An associated equality's written value, in its predicate's item's
    /// form ([`NONE`] for another): the definition that settles it meets
    /// it in binder structure too ([`super::eqshape`]).
    pub value: u32,
    /// The function binders enclosing it in the type an instantiation
    /// brought it in: the semantic view proves an application once per
    /// binder level (`callable-projections/self-capture`: `fn(Self::Out)
    /// -> Self::Out` and `Self::Out` are two quantified proofs).
    pub binder: u32,
    /// The fn pointer binders enclosing it where it was written or
    /// instantiated: a bound region of its arguments below this depth is
    /// a pointer's (`for<'a> fn(<W<u8> as A<'a>>::Out)`), at or above it
    /// the function's own lifetime (`let p: <u8 as A<'a>>::Out`)
    /// ([`Infer::projection_binds`]).
    pub pointers: u32,
    /// The binder region count of the innermost fn pointer enclosing it
    /// (0 outside one): the semantic view's proof scope of its pointer
    /// (PA21 `nested-callable-projection`).
    pub scope: u32,
}

/// The arena lengths and undo depth when a probe opened.
#[derive(Clone, Copy, Debug)]
struct Probe {
    shapes: u32,
    children: u32,
    vars: u32,
    undo: u32,
    resolved: u32,
    projections: u32,
    opaques: u32,
}

/// A shape not yet resolved.
const UNRESOLVED: TyId = u32::MAX;
/// A shape [`Infer::resolve`] is resolving: met again below itself, the
/// structure is cyclic (a defining body's hidden type naming its own
/// variable) and has no type.
const RESOLVING: TyId = u32::MAX - 1;

/// What resolution knows of a type.
enum Known {
    Ty(TyId),
    /// A local structure still to resolve.
    Pending(u32),
    /// An unbound variable.
    Unbound,
}

impl Infer {
    /// Opens a probe: later bindings can be rolled back
    /// ([`Self::rollback`]) or kept ([`Self::commit`]). Probes nest.
    pub fn probe(&mut self) {
        self.probes.push(Probe {
            shapes: self.shapes.len() as u32,
            children: self.children.len() as u32,
            vars: self.vars.len() as u32,
            undo: self.undo.len() as u32,
            resolved: self.resolved_log.len() as u32,
            projections: self.projections.len() as u32,
            opaques: self.opaques.len() as u32,
        });
    }

    /// Marks the projections from `from` on that no inner path or call
    /// brought as brought by `node` ([`Projection::brought`]).
    pub fn bring_from(&mut self, from: usize, node: u32) {
        for p in &mut self.projections[from..] {
            if p.brought == NONE {
                p.brought = node;
            }
        }
    }

    /// Marks the projections from `from` on as given by the goal under
    /// selection, if one is ([`Projection::given`]).
    pub fn give_from(&mut self, from: usize) {
        if self.deciding != 0 {
            for p in &mut self.projections[from..] {
                p.given = true;
                p.origin = self.deciding - 1;
            }
        }
    }

    /// Whether a normalization pass has projections to visit: ones no
    /// pass examined, or ones a woken variable stalls.
    pub fn has_projection_work(&self) -> bool {
        (self.projection_scan as usize) < self.projections.len()
            || !self.woken.is_empty()
            || !self.met.is_empty()
    }

    /// The projections a normalization pass visits, in creation order:
    /// the unexamined ones and those stalled on a variable bound or
    /// merged since (a spurious wake from a rolled-back binding keeps its
    /// watchers).
    pub fn projection_work(&mut self) -> Vec<u32> {
        let len = self.projections.len() as u32;
        let mut work: Vec<u32> = (self.projection_scan..len).collect();
        self.projection_scan = len;
        for var in std::mem::take(&mut self.woken) {
            let Some(v) = self.vars.get(var as usize) else {
                continue;
            };
            if v.parent == var && v.value.is_none() {
                continue;
            }
            if let Some(stalled) = self.stalled.remove(&var) {
                work.extend(stalled);
            }
        }
        work.sort_unstable();
        work.dedup();
        work
    }

    /// Stalls projection `at` on variable `var` until it is bound or
    /// merged.
    pub fn watch(&mut self, var: u32, at: u32) {
        let root = self.root(var);
        self.vars[root as usize].watched = true;
        self.stalled.entry(root).or_default().push(at);
    }

    /// Whether a probe is open.
    pub fn probing(&self) -> bool {
        !self.probes.is_empty()
    }

    /// The undo log's length: unchanged by an operation that binds
    /// nothing in an open probe.
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// Undoes everything since the innermost open probe.
    pub fn rollback(&mut self) {
        let p = self.probes.pop().expect("an open probe");
        while self.undo.len() > p.undo as usize {
            let (var, old) = self.undo.pop().expect("an undo record");
            if (var as usize) < self.vars.len() {
                self.vars[var as usize] = old;
            }
        }
        for shape in self.resolved_log.drain(p.resolved as usize..) {
            if let Some(memo) = self.resolved.get_mut(shape as usize) {
                *memo = UNRESOLVED;
            }
        }
        self.shapes.truncate(p.shapes as usize);
        self.children.truncate(p.children as usize);
        self.vars.truncate(p.vars as usize);
        self.var_shape.truncate(p.vars as usize);
        self.projections.truncate(p.projections as usize);
        self.projection_scan = self.projection_scan.min(p.projections);
        self.opaques.truncate(p.opaques as usize);
    }

    /// Records variable `var` before a change while a probe is open.
    fn save(&mut self, var: u32) {
        if !self.probes.is_empty() {
            self.undo.push((var, self.vars[var as usize]));
        }
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.probes.clear();
        self.resolved_log.clear();
        self.memo_log.clear();
        self.shapes.clear();
        self.children.clear();
        self.vars.clear();
        self.var_shape.clear();
        self.resolved.clear();
        self.goal_serial = 0;
        self.deciding = 0;
        self.projections.clear();
        self.open_results.clear();
        self.projection_scan = 0;
        self.stalled.clear();
        self.woken.clear();
        self.met.clear();
        self.closed.clear();
        self.closed_picks.clear();
        self.equality_args.clear();
        self.same_class.clear();
        self.equality_normals.clear();
        self.equality_max = 0;
        self.deferred.clear();
        self.opaques.clear();
        self.defining.clear();
        self.opaque_stalls.clear();
        self.opaque_woken.clear();
        self.parked.clear();
        self.released.clear();
        self.parked_region = 0;
    }

    /// Whether an opaque application is pending, parked or not.
    pub fn has_opaques(&self) -> bool {
        !self.opaques.is_empty() || !self.parked.is_empty()
    }

    /// Parks waiting opaque application `entry`, stalled on variables
    /// `vars` ([`Self::opaque_stalls`]).
    pub fn park_opaque(
        &mut self,
        entry: (T, u32, List, Vec<T>, bool),
        vars: &[u32],
        types: &Types,
    ) {
        for &var in vars {
            let root = self.root(var);
            self.vars[root as usize].opaque_watch = true;
            self.opaque_stalls.entry(root).or_default().push(entry.0.0);
        }
        for &raw in types.list(entry.2) {
            if let Some(v) = Region::from_raw(raw).as_var() {
                self.parked_region = self.parked_region.max(v);
            }
        }
        self.parked.insert(entry.0.0, entry);
    }

    /// The parked applications the variables woken since the last call
    /// release (and those released before), in creation order.
    pub fn unpark_opaques(&mut self) -> Vec<(T, u32, List, Vec<T>, bool)> {
        for var in std::mem::take(&mut self.opaque_woken) {
            if let Some(entries) = self.opaque_stalls.remove(&var) {
                self.released.extend(entries);
            }
        }
        let mut out: Vec<(T, u32, List, Vec<T>, bool)> = Vec::new();
        for entry in std::mem::take(&mut self.released) {
            if let Some(e) = self.parked.remove(&entry) {
                out.push(e);
            }
        }
        out.sort_unstable_by_key(|e| e.0.0);
        out
    }

    /// The pending application whose variable is `t`, parked or not.
    pub fn opaque_entry(&self, t: T) -> Option<&(T, u32, List, Vec<T>, bool)> {
        self.opaques
            .iter()
            .rev()
            .find(|e| e.0 == t)
            .or_else(|| self.parked.get(&t.0))
    }

    fn push_shape(&mut self, shape: Shape) -> T {
        let id = self.shapes.len() as u32;
        self.shapes.push(shape);
        T(LOCAL | id)
    }

    pub fn new_var(&mut self, kind: VarKind) -> T {
        let id = self.vars.len() as u32;
        self.vars.push(Var {
            parent: id,
            kind,
            diverging: false,
            value: None,
            born: self.goal_serial,
            watched: false,
            projection: NO_PROJECTION,
            own_projection: false,
            opaque: false,
            opaque_watch: false,
            decided: NONE,
            guessed: false,
        });
        self.var_shape.push(self.shapes.len() as u32);
        self.push_shape(Shape::Var(id))
    }

    pub fn tuple(&mut self, items: &[T]) -> T {
        let start = self.children.len() as u32;
        self.children.extend_from_slice(items);
        self.push_shape(Shape::Tuple(start, self.children.len() as u32))
    }

    pub fn shape(&mut self, shape: Shape) -> T {
        self.push_shape(shape)
    }

    /// A local aggregate type.
    pub fn adt(&mut self, def: u32, args: List, targs: &[T]) -> T {
        let start = self.children.len() as u32;
        self.children.extend_from_slice(targs);
        self.push_shape(Shape::Adt {
            def,
            args,
            targs: (start, self.children.len() as u32),
        })
    }

    /// A local opaque application of canonical parts
    /// ([`Shape::Opaque`]).
    pub fn opaque(&mut self, id: u32, args: List, targs: &[T]) -> T {
        let start = self.children.len() as u32;
        self.children.extend_from_slice(targs);
        let end = self.children.len() as u32;
        self.push_shape(Shape::Opaque {
            id,
            args,
            targs: (start, end),
        })
    }

    /// The type arguments of closure type `t`, canonical or local
    /// ([`Shape::Closure`]).
    pub fn closure_targs(&mut self, t: T, types: &Types) -> Vec<T> {
        let t = self.shallow(t);
        match t.as_canon() {
            Some(c) => match types.kind(c) {
                TyKind::Closure { targs, .. } => {
                    types.list(targs).iter().map(|&x| T::canon(x)).collect()
                }
                _ => Vec::new(),
            },
            None => match self.shapes[(t.0 & !LOCAL) as usize] {
                Shape::Closure { targs, .. } => self.local_children(targs),
                _ => Vec::new(),
            },
        }
    }

    /// The parts of local opaque application `t` (or the one it is bound to).
    pub fn local_opaque(&mut self, t: T) -> Option<(u32, List, Vec<T>)> {
        let t = self.shallow(t);
        match self.local_shape(t)? {
            Shape::Opaque { id, args, targs } => Some((id, args, self.local_children(targs))),
            _ => None,
        }
    }

    /// The declaration and type arguments of opaque application `t`,
    /// canonical or local.
    fn opaque_targs(&self, t: T, types: &Types) -> Option<(u32, Vec<T>)> {
        match t.as_canon() {
            Some(c) => match types.kind(c) {
                TyKind::Opaque { id, targs, .. } => {
                    Some((id, types.list(targs).iter().map(|&x| T::canon(x)).collect()))
                }
                _ => None,
            },
            None => match self.shapes[(t.0 & !LOCAL) as usize] {
                Shape::Opaque { id, targs, .. } => Some((id, self.local_children(targs))),
                _ => None,
            },
        }
    }

    /// The type arguments of a local object (PA23 `&dyn A<T>`) or opaque
    /// application (PA44 `w(w(1))` for `fn w<T>(t: T) -> impl Sized`),
    /// which may be open though its view is rigid.
    pub fn rigid_targs(&self, t: T, types: &Types) -> Vec<T> {
        let object = self.object_targs(t, types);
        let opaque = || self.opaque_targs(t, types).map(|o| o.1);
        object.map(|o| o.1).or_else(opaque).unwrap_or_default()
    }

    /// A local trait object ([`Shape::Dynamic`]).
    pub fn dynamic(&mut self, (shape, args, region): (List, List, Region), targs: &[T]) -> T {
        let start = self.children.len() as u32;
        self.children.extend_from_slice(targs);
        let end = self.children.len() as u32;
        self.push_shape(Shape::Dynamic {
            shape,
            args,
            targs: (start, end),
            region,
        })
    }

    /// The shape and type arguments (principal arguments, then equality
    /// values) of object `t`, canonical or local.
    pub fn object_targs(&self, t: T, types: &Types) -> Option<(List, Vec<T>)> {
        match t.as_canon() {
            Some(c) => match types.kind(c) {
                TyKind::Dynamic { shape, targs, .. } => Some((
                    shape,
                    types.list(targs).iter().map(|&x| T::canon(x)).collect(),
                )),
                _ => None,
            },
            None => match self.shapes[(t.0 & !LOCAL) as usize] {
                Shape::Dynamic { shape, targs, .. } => Some((shape, self.local_children(targs))),
                _ => None,
            },
        }
    }

    /// Whether `t` is (bound to) a local opaque application.
    pub fn is_local_opaque(&mut self, t: T) -> bool {
        let t = self.shallow(t);
        t.as_canon().is_none()
            && matches!(self.shapes[(t.0 & !LOCAL) as usize], Shape::Opaque { .. })
    }

    /// A local function item type.
    pub fn fn_item(&mut self, def: u32, sig: T, args: List, targs: &[T]) -> T {
        let start = self.children.len() as u32;
        self.children.extend_from_slice(targs);
        self.push_shape(Shape::FnItem {
            def,
            sig,
            args,
            targs: (start, self.children.len() as u32),
        })
    }

    /// `template` with its type and const parameters replaced by `args`
    /// by ordinal, as local shapes where an argument is local. Regions
    /// are kept (they never decide unification); a parameter without an
    /// argument stays.
    pub fn instantiate(&mut self, types: &mut Types, template: TyId, args: &[T]) -> T {
        // A defining body's own opaque types are its hidden variables.
        // So are a use's trait results ([`super::body::Body::settle_opaques`]).
        let projections = types.has_projections(template)
            || types.has_trait_results(template)
            || !self.defining.is_empty() && types.has_opaques(template);
        if !types.has_params(template) && !projections {
            return T::canon(template);
        }
        if !projections && !self.lazy_aggregates && args.iter().all(|t| t.as_canon().is_some()) {
            let items = canon_items(args);
            let s = super::ty::Subst {
                regions: None,
                types: &items,
            };
            if self.shift_args && self.binder > 0 {
                return T::canon(types.subst_below(template, s, self.binder));
            }
            return T::canon(types.subst(template, s));
        }
        let list = |this: &mut Self, types: &mut Types, list: List| -> Short<T, 16> {
            let mut items = Short::new(T::canon(0));
            for at in 0..types.list(list).len() {
                let item = types.list(list)[at];
                items.push(this.instantiate(types, item, args));
            }
            items
        };
        match types.kind(template) {
            TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } => {
                match args.get(index as usize) {
                    Some(&arg) if self.shift_args && self.binder > 0 => arg
                        .as_canon()
                        .map_or(arg, |c| T::canon(types.shift(c, self.binder))),
                    Some(&arg) => arg,
                    None => T::canon(template),
                }
            }
            TyKind::Tuple(items) => {
                let items = list(self, types, items);
                self.local_or_canon_tuple(types, &items)
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let elem = self.instantiate(types, elem, args);
                let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                self.local_or_canon(types, Shape::Array(elem, len))
            }
            TyKind::ArrayN { elem, len } => {
                let elem = self.instantiate(types, elem, args);
                let len = self.instantiate(types, len, args);
                if let (Some(e), Some(l), false) =
                    (elem.as_canon(), len.as_canon(), self.lazy_aggregates)
                {
                    return T::canon(types.array_of(e, l));
                }
                self.push_shape(Shape::ArrayN(elem, len))
            }
            TyKind::Slice(elem) => {
                let elem = self.instantiate(types, elem, args);
                self.local_or_canon(types, Shape::Slice(elem))
            }
            TyKind::Pattern { base, pat } => {
                let base = self.instantiate(types, base, args);
                self.local_or_canon(types, Shape::Pattern(base, pat))
            }
            TyKind::Pointer { mutable, pointee } => {
                let pointee = self.instantiate(types, pointee, args);
                self.local_or_canon(types, Shape::Pointer(mutable, pointee))
            }
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => {
                let referent = self.instantiate(types, referent, args);
                self.local_or_canon(types, Shape::Reference(mutable, region, referent))
            }
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let pointer = u32::from(!std::mem::take(&mut self.item_signature));
                let quiet = std::mem::take(&mut self.quiet_result);
                self.binder += 1;
                self.pointer_depth += pointer;
                let scope = self.pointer_scope;
                if pointer > 0 {
                    self.pointer_scope = u32::from(binders);
                }
                let params = list(self, types, params);
                self.quiet_result = quiet;
                let result = self.instantiate(types, result, args);
                self.binder -= 1;
                self.pointer_depth -= pointer;
                self.pointer_scope = scope;
                if params.iter().all(|t| t.as_canon().is_some()) && result.as_canon().is_some() {
                    let items = canon_items(&params);
                    return T::canon(types.function_abi(
                        u32::from(binders),
                        &items,
                        result.0,
                        is_unsafe,
                        c_abi,
                    ));
                }
                self.function_abi(u32::from(binders), &params, result, is_unsafe, c_abi)
            }
            TyKind::Adt {
                def,
                args: r,
                targs,
            } => {
                let targs = list(self, types, targs);
                if !self.lazy_aggregates && targs.iter().all(|t| t.as_canon().is_some()) {
                    let items = canon_items(&targs);
                    let targs = types.intern_list(&items);
                    return T::canon(types.intern(TyKind::Adt {
                        def,
                        args: r,
                        targs,
                    }));
                }
                self.adt(def, r, &targs)
            }
            TyKind::FnItem {
                def,
                sig,
                args: r,
                targs,
            } => {
                // A use carries no declared item's marker.
                let r = if r == types.item_marker {
                    List::EMPTY
                } else {
                    r
                };
                // An item's signature keeps the defining body's own opaque
                // types: only its calls' results are their hidden
                // variables (the reference's item types, PA21).
                let defining = std::mem::take(&mut self.defining);
                let template_sig = sig;
                self.item_signature = true;
                let sig = self.instantiate(types, sig, args);
                self.item_signature = false;
                self.defining = defining;
                let template_targs = targs;
                let targs = list(self, types, targs);
                if sig.as_canon().is_some() && targs.iter().all(|t| t.as_canon().is_some()) {
                    let items = canon_items(&targs);
                    let targs = types.intern_list(&items);
                    // An unchanged item is itself, as a closed one is.
                    if !types.has_params(template)
                        && sig.0 == template_sig
                        && targs == template_targs
                    {
                        return T::canon(template);
                    }
                    return T::canon(types.intern(TyKind::FnItem {
                        def,
                        sig: sig.0,
                        args: r,
                        targs,
                    }));
                }
                self.fn_item(def, sig, r, &targs)
            }
            TyKind::Never
            | TyKind::Prim(_)
            | TyKind::Foreign { .. }
            | TyKind::ConstValue { .. } => T::canon(template),
            // A closure over its enclosing body's arguments (PA24), a
            // local type while one is pending ([`Shape::Closure`]).
            TyKind::Closure { id, args: r, targs } => {
                let targs = list(self, types, targs);
                if targs.iter().all(|t| t.as_canon().is_some()) {
                    let items = canon_items(&targs);
                    let targs = types.intern_list(&items);
                    let _ = types.closure_fields(id, targs);
                    return T::canon(types.intern(TyKind::Closure { id, args: r, targs }));
                }
                let start = self.children.len() as u32;
                self.children.extend_from_slice(&targs);
                let end = self.children.len() as u32;
                self.push_shape(Shape::Closure {
                    id,
                    args: r,
                    targs: (start, end),
                })
            }
            // An opaque application over closed arguments (PA21), the
            // hidden variable for the defining body's identity one; one
            // over a pending argument is a variable it settles once they
            // are known ([`super::body::Body::settle_opaques`]).
            TyKind::Opaque { id, args: r, targs } => {
                let targs = list(self, types, targs);
                if targs.iter().all(|t| t.as_canon().is_some()) {
                    let items = canon_items(&targs);
                    let targs = types.intern_list(&items);
                    if let Some(&(_, var, _)) =
                        self.defining.iter().find(|d| d.0 == id && d.2 == targs)
                    {
                        return var;
                    }
                    let app = types.intern(TyKind::Opaque { id, args: r, targs });
                    if !types.is_trait_result(id) {
                        return T::canon(app);
                    }
                }
                let var = self.new_var(VarKind::General);
                let hidden = !self.defining.is_empty();
                self.push_opaque((var, id, r, targs.to_vec(), hidden));
                var
            }
            // A trait object over pending arguments is local
            // ([`Shape::Dynamic`]).
            TyKind::Dynamic {
                shape,
                args: r,
                targs,
                region,
            } => {
                self.binder += 1;
                let targs = list(self, types, targs);
                self.binder -= 1;
                if targs.iter().all(|t| t.as_canon().is_some()) {
                    let items = canon_items(&targs);
                    let targs = types.intern_list(&items);
                    return T::canon(types.intern(TyKind::Dynamic {
                        shape,
                        args: r,
                        targs,
                        region,
                    }));
                }
                self.dynamic((shape, r, region), &targs)
            }
            TyKind::Projection {
                def,
                owner,
                args: r,
                targs,
            } => {
                let template_targs = targs;
                let quiet = std::mem::take(&mut self.quiet_result);
                let targs = list(self, types, targs);
                // A closed application is interned before its normal form
                // (the semantic view's type order, PA20).
                if self.quiet_closed || quiet {
                } else if targs.iter().all(|t| t.as_canon().is_some()) {
                    let items = canon_items(&targs);
                    let list = types.intern_list(&items);
                    types.intern(TyKind::Projection {
                        def,
                        owner,
                        args: r,
                        targs: list,
                    });
                } else if args.iter().all(|t| t.as_canon().is_some()) {
                    // So is one over a closed application's projection
                    // (`<<u8 as A>::Out as A>::Out`, `header-recursive-demand`).
                    let closed: Vec<TyId> = args.iter().map(|t| t.0).collect();
                    let s = super::ty::Subst {
                        regions: None,
                        types: &closed,
                    };
                    let items: Vec<TyId> = types.list(template_targs).to_vec();
                    let items: Vec<TyId> = items.into_iter().map(|t| types.subst(t, s)).collect();
                    let list = types.intern_list(&items);
                    types.intern(TyKind::Projection {
                        def,
                        owner,
                        args: r,
                        targs: list,
                    });
                }
                let var = self.new_var(VarKind::General);
                self.push_projection(Projection {
                    var,
                    def,
                    owner,
                    args: r,
                    targs: targs.to_vec(),
                    done: false,
                    depth: 0,
                    node: NONE,
                    site: NONE,
                    bound: NONE,
                    use_at: NONE,
                    brought: NONE,
                    origin: NONE,
                    mapped: false,
                    goal_at: NONE,
                    equality: false,
                    condition: false,
                    given: false,
                    quantified: false,
                    equated: false,
                    value: NONE,
                    binder: self.binder,
                    pointers: self.pointer_depth,
                    scope: self.pointer_scope,
                });
                var
            }
        }
    }

    fn local_or_canon_tuple(&mut self, types: &mut Types, items: &[T]) -> T {
        if !self.lazy_aggregates && items.iter().all(|t| t.as_canon().is_some()) {
            let items: Vec<TyId> = items.iter().map(|t| t.0).collect();
            return T::canon(types.tuple(&items));
        }
        self.tuple(items)
    }

    fn local_or_canon(&mut self, types: &mut Types, shape: Shape) -> T {
        let kind = match shape {
            Shape::Array(elem, len) => elem
                .as_canon()
                .filter(|_| !self.lazy_aggregates)
                .map(|elem| TyKind::array(elem, len)),
            Shape::Slice(elem) => elem
                .as_canon()
                .filter(|_| !self.lazy_shapes)
                .map(TyKind::Slice),
            Shape::Pattern(base, pat) => base
                .as_canon()
                .filter(|_| !self.lazy_shapes)
                .map(|base| TyKind::Pattern { base, pat }),
            Shape::Pointer(mutable, pointee) => pointee
                .as_canon()
                .filter(|_| !self.lazy_shapes)
                .map(|pointee| TyKind::Pointer { mutable, pointee }),
            Shape::Reference(mutable, region, referent) => referent
                .as_canon()
                .filter(|_| !self.lazy_shapes)
                .map(|referent| TyKind::Reference {
                    mutable,
                    region,
                    referent,
                }),
            _ => None,
        };
        match kind {
            Some(kind) => T::canon(types.intern(kind)),
            None => self.push_shape(shape),
        }
    }

    pub fn function(&mut self, binders: u32, params: &[T], result: T, is_unsafe: bool) -> T {
        self.function_abi(binders, params, result, is_unsafe, super::ty::Conv::Rust)
    }

    /// [`Infer::function`] with the calling convention.
    pub fn function_abi(
        &mut self,
        binders: u32,
        params: &[T],
        result: T,
        is_unsafe: bool,
        c_abi: super::ty::Conv,
    ) -> T {
        let start = self.children.len() as u32;
        self.children.extend_from_slice(params);
        self.push_shape(Shape::Function {
            binders,
            is_unsafe,
            c_abi,
            params: (start, self.children.len() as u32),
            result,
        })
    }

    /// Function pointer type `t` as an `unsafe` one, its binders,
    /// parameters, result and calling convention kept (rustc's
    /// `UnsafeFnPointer`/`ReifyFnPointer(Unsafe)` target); `t` itself if
    /// it is not a safe function pointer.
    pub fn as_unsafe(&mut self, t: T, types: &mut Types) -> T {
        self.with_safety(t, types, true)
    }

    /// Function signature `t` with its safety `is_unsafe`, the rest kept:
    /// [`Infer::as_unsafe`], or a safe function with target features
    /// reified where its caller has them (PA42, rustc's
    /// `adjust_target_feature_sig`); `t` itself if it has that safety or
    /// is no function signature.
    pub fn with_safety(&mut self, t: T, types: &mut Types, is_unsafe: bool) -> T {
        let t = self.shallow(t);
        match t.as_canon() {
            Some(ty) => match types.kind(ty) {
                TyKind::Function {
                    binders,
                    is_unsafe: from,
                    c_abi,
                    params,
                    result,
                } if from != is_unsafe => {
                    let params: Vec<TyId> = types.list(params).to_vec();
                    let binders = u32::from(binders);
                    T::canon(types.function_abi(binders, &params, result, is_unsafe, c_abi))
                }
                _ => t,
            },
            None => match self.shapes[(t.0 & !LOCAL) as usize] {
                Shape::Function {
                    binders,
                    is_unsafe: from,
                    c_abi,
                    params,
                    result,
                } if from != is_unsafe => {
                    let params: Vec<T> =
                        self.children[params.0 as usize..params.1 as usize].to_vec();
                    self.function_abi(binders, &params, result, is_unsafe, c_abi)
                }
                _ => t,
            },
        }
    }

    pub fn binders(&mut self, t: T, types: &Types) -> u32 {
        let t = self.shallow(t);
        match t.as_canon() {
            Some(ty) => match types.kind(ty) {
                TyKind::Function { binders, .. } => u32::from(binders),
                _ => 0,
            },
            None => match self.shapes[(t.0 & !LOCAL) as usize] {
                Shape::Function { binders, .. } => binders,
                _ => 0,
            },
        }
    }

    /// Appends `t`'s regions in preorder (as [`super::semantic::regions_of`]
    /// lists a canonical type's) without interning; whether `t` is
    /// complete (no unbound variable).
    pub fn regions_in(&mut self, t: T, types: &Types, out: &mut Vec<Region>) -> bool {
        let mut complete = true;
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            let t = self.shallow(t);
            if let Some(ty) = t.as_canon() {
                super::semantic::regions_of(types, ty, out);
                continue;
            }
            let at = stack.len();
            match self.shapes[(t.0 & !LOCAL) as usize] {
                Shape::Var(_) => complete = false,
                Shape::Reference(_, region, inner) => {
                    out.push(region);
                    stack.push(inner);
                }
                Shape::Adt {
                    args,
                    targs: (start, end),
                    ..
                } => {
                    out.extend(types.list(args).iter().map(|&raw| Region::from_raw(raw)));
                    stack.extend_from_slice(&self.children[start as usize..end as usize]);
                }
                Shape::Tuple(start, end) => {
                    stack.extend_from_slice(&self.children[start as usize..end as usize])
                }
                Shape::Function {
                    params: (start, end),
                    result,
                    ..
                } => {
                    stack.extend_from_slice(&self.children[start as usize..end as usize]);
                    stack.push(result);
                }
                Shape::Array(e, _)
                | Shape::ArrayN(e, _)
                | Shape::Slice(e)
                | Shape::Pointer(_, e)
                | Shape::Pattern(e, _) => stack.push(e),
                Shape::Opaque {
                    args,
                    targs: (start, end),
                    ..
                }
                | Shape::Closure {
                    args,
                    targs: (start, end),
                    ..
                } => {
                    out.extend(types.list(args).iter().map(|&raw| Region::from_raw(raw)));
                    stack.extend_from_slice(&self.children[start as usize..end as usize]);
                }
                // An object lists none, as a canonical one; its pending
                // arguments leave it incomplete.
                Shape::Dynamic {
                    targs: (start, end),
                    ..
                } => {
                    for at in start..end {
                        complete &=
                            self.regions_in(self.children[at as usize], types, &mut Vec::new());
                    }
                }
                Shape::Len(_) | Shape::FnItem { .. } => {}
            }
            // Children are visited in order.
            stack[at..].reverse();
        }
        complete
    }

    /// The region arguments and bound of local object type `t`.
    pub fn object_regions(&self, t: T) -> Option<(List, Region)> {
        match (t.as_canon(), self.shapes.get((t.0 & !LOCAL) as usize)) {
            (None, Some(&Shape::Dynamic { args, region, .. })) => Some((args, region)),
            _ => None,
        }
    }

    /// `t` with each region its removed binder binds (`depth` function
    /// binders up) as `regions[index]`: a late-bound instantiation.
    /// Canonical parts substitute in the table; local ones rebuild.
    pub fn instantiate_bound(
        &mut self,
        types: &mut Types,
        t: T,
        regions: &[Region],
        depth: u32,
    ) -> T {
        let t = self.shallow(t);
        let s = super::ty::Subst {
            regions: Some(regions),
            types: &[],
        };
        if let Some(ty) = t.as_canon() {
            return T::canon(types.subst_below(ty, s, depth));
        }
        let map = |this: &mut Self, types: &mut Types, x: T, d: u32| {
            this.instantiate_bound(types, x, regions, d)
        };
        match self.shapes[(t.0 & !LOCAL) as usize] {
            Shape::Tuple(start, end) => {
                let items: Vec<T> = self.children[start as usize..end as usize].to_vec();
                let items: Vec<T> = items
                    .into_iter()
                    .map(|x| map(self, types, x, depth))
                    .collect();
                self.tuple(&items)
            }
            Shape::Array(elem, len) => {
                let elem = map(self, types, elem, depth);
                self.shape(Shape::Array(elem, len))
            }
            Shape::ArrayN(elem, len) => {
                let elem = map(self, types, elem, depth);
                self.shape(Shape::ArrayN(elem, len))
            }
            Shape::Slice(elem) => {
                let elem = map(self, types, elem, depth);
                self.shape(Shape::Slice(elem))
            }
            Shape::Pattern(base, pat) => {
                let base = map(self, types, base, depth);
                self.shape(Shape::Pattern(base, pat))
            }
            Shape::Pointer(mutable, pointee) => {
                let pointee = map(self, types, pointee, depth);
                self.shape(Shape::Pointer(mutable, pointee))
            }
            Shape::Reference(mutable, region, referent) => {
                let region = match region.as_bound() {
                    Some((d, index)) if d == depth => regions
                        .get(index as usize)
                        .copied()
                        .unwrap_or(Region::STATIC),
                    _ => region,
                };
                let referent = map(self, types, referent, depth);
                self.shape(Shape::Reference(mutable, region, referent))
            }
            Shape::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let items: Vec<T> = self.children[params.0 as usize..params.1 as usize].to_vec();
                let items: Vec<T> = items
                    .into_iter()
                    .map(|x| map(self, types, x, depth + 1))
                    .collect();
                let result = map(self, types, result, depth + 1);
                self.function_abi(binders, &items, result, is_unsafe, c_abi)
            }
            Shape::Adt { def, args, targs } => {
                let items: Vec<T> = self.children[targs.0 as usize..targs.1 as usize].to_vec();
                let items: Vec<T> = items
                    .into_iter()
                    .map(|x| map(self, types, x, depth))
                    .collect();
                // Its region arguments too (a generic constructor's result,
                // `body-equivalent`).
                let raws: Vec<u32> = types
                    .list(args)
                    .iter()
                    .map(|&r| match Region::from_raw(r).as_bound() {
                        Some((d, index)) if d == depth => regions
                            .get(index as usize)
                            .copied()
                            .unwrap_or(Region::STATIC)
                            .raw(),
                        _ => r,
                    })
                    .collect();
                let args = if raws.as_slice() == types.list(args) {
                    args
                } else {
                    types.intern_list(&raws)
                };
                self.adt(def, args, &items)
            }
            // An object's arguments sit under its own binder.
            Shape::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let items: Vec<T> = self.children[targs.0 as usize..targs.1 as usize].to_vec();
                let items: Vec<T> = items
                    .into_iter()
                    .map(|x| map(self, types, x, depth + 1))
                    .collect();
                let bound = |r: Region, depth: u32| match r.as_bound() {
                    Some((d, index)) if d == depth => regions
                        .get(index as usize)
                        .copied()
                        .unwrap_or(Region::STATIC),
                    _ => r,
                };
                let raws: Vec<u32> = types
                    .list(args)
                    .iter()
                    .map(|&r| bound(Region::from_raw(r), depth + 1).raw())
                    .collect();
                let args = types.intern_list(&raws);
                self.dynamic((shape, args, bound(region, depth)), &items)
            }
            // A pending opaque application's variable takes them in a
            // new one (PA21 `trait-default-result`: `S.make()`'s result
            // `opaque<'1, S>` of `fn(&'a S) -> opaque<'a, S>`).
            Shape::Var(_) if self.has_opaques() => self.late_opaque(types, t, regions, depth),
            // Variables, lengths and function items keep their regions.
            _ => t,
        }
    }

    /// [`Infer::instantiate_bound`] of variable `t`: a pending opaque
    /// application whose lifetime arguments `depth` binders up are bound
    /// is a new pending application under `regions`; another is `t`.
    fn late_opaque(&mut self, types: &mut Types, t: T, regions: &[Region], depth: u32) -> T {
        // By its class: a trait result settled to its implementation's
        // pending application (`shared-method-input`: `<u8 as A>::f(&n)`
        // with `T` open) is that application's variable.
        let root = self.var_root(t);
        let entry = match self.opaque_entry(t) {
            Some(e) => Some(e.clone()),
            // Only a class holding a pending application's variable
            // ([`Var::opaque`]) can: the first such, in creation order.
            None if root.is_some_and(|r| self.vars[r as usize].opaque) => {
                let vars: Vec<T> = self
                    .opaques
                    .iter()
                    .map(|e| e.0)
                    .chain(self.parked.keys().map(|&k| T(k)))
                    .collect();
                let first = vars
                    .into_iter()
                    .filter(|&v| self.var_root(v) == root)
                    .min_by_key(|v| v.0);
                first.and_then(|v| self.opaque_entry(v).cloned())
            }
            None => None,
        };
        let Some((_, id, args, targs, hidden)) = entry else {
            return t;
        };
        let late = |r: u32| matches!(Region::from_raw(r).as_bound(), Some((d, _)) if d == depth);
        if !types.list(args).iter().any(|&r| late(r)) {
            return t;
        }
        let raws: Vec<u32> = types
            .list(args)
            .iter()
            .map(|&r| match Region::from_raw(r).as_bound() {
                Some((d, index)) if d == depth => regions
                    .get(index as usize)
                    .copied()
                    .unwrap_or(Region::STATIC)
                    .raw(),
                _ => r,
            })
            .collect();
        let args = types.intern_list(&raws);
        let var = self.new_var(VarKind::General);
        self.push_opaque((var, id, args, targs, hidden));
        var
    }

    /// Records pending opaque application `entry` (its variable a fresh
    /// one) in [`Self::opaques`].
    pub fn push_opaque(&mut self, entry: (T, u32, List, Vec<T>, bool)) {
        if let Shape::Var(var) = self.shapes[(entry.0.0 & !LOCAL) as usize] {
            let root = self.root(var);
            self.vars[root as usize].opaque = true;
        }
        self.opaques.push(entry);
    }

    /// The region arguments of an aggregate type, canonical or local.
    pub fn adt_args(&mut self, t: T, types: &Types) -> Option<List> {
        let t = self.shallow(t);
        if let Some(ty) = t.as_canon() {
            return match types.kind(ty) {
                TyKind::Adt { args, .. } => Some(args),
                _ => None,
            };
        }
        match self.shapes[(t.0 & !LOCAL) as usize] {
            Shape::Adt { args, .. } => Some(args),
            _ => None,
        }
    }

    pub fn child(&self, children: Children, types: &Types, at: usize) -> T {
        match children {
            Children::Canon(list) => T::canon(types.list(list)[at]),
            Children::Local(start, _) => self.children[start as usize + at],
        }
    }

    pub fn child_count(&self, children: Children, types: &Types) -> usize {
        match children {
            Children::Canon(list) => types.list(list).len(),
            Children::Local(start, end) => (end - start) as usize,
        }
    }

    /// How many variables were created.
    pub fn var_count(&self) -> u32 {
        self.vars.len() as u32
    }

    #[inline]
    pub fn root(&mut self, mut var: u32) -> u32 {
        let parent = self.vars[var as usize].parent;
        if parent == var {
            return var;
        }
        var = parent;
        while self.vars[var as usize].parent != var {
            let next = self.vars[var as usize].parent;
            let grand = self.vars[next as usize].parent;
            // A probe's merges may be undone: no path compression.
            if self.probes.is_empty() {
                self.vars[var as usize].parent = grand;
            }
            var = next;
        }
        var
    }

    /// Pushes pending projection `p`, recording it on its variable's
    /// class.
    pub fn push_projection(&mut self, p: Projection) {
        if let Some(Shape::Var(var)) = self.local_shape(p.var) {
            self.vars[var as usize].own_projection = true;
        }
        if let Some(root) = self.var_root(p.var) {
            self.save(root);
            let at = self.projections.len() as u32;
            let var = &mut self.vars[root as usize];
            var.projection = match var.projection {
                NO_PROJECTION => at,
                _ => MANY_PROJECTIONS,
            };
        }
        self.projections.push(p);
    }

    /// Whether `t`'s variable class (bound or not) holds the variable of
    /// a projection still pending: one recorded projection is checked
    /// directly, a merged class of several by a scan.
    pub fn pending_projection_var(&mut self, t: T) -> bool {
        let Some(root) = self.var_root(t) else {
            return false;
        };
        match self.vars[root as usize].projection {
            NO_PROJECTION => false,
            MANY_PROJECTIONS => (0..self.projections.len()).any(|at| {
                let p = self.projections[at].var;
                !self.projections[at].done && self.var_root(p) == Some(root)
            }),
            at => self.projections.get(at as usize).is_some_and(|p| !p.done),
        }
    }

    /// The pending projection `t`'s variable class records alone.
    pub fn pending_projection_at(&mut self, t: T) -> Option<usize> {
        let root = self.var_root(t)?;
        let at = self.vars[root as usize].projection;
        (at < MANY_PROJECTIONS && self.projections.get(at as usize).is_some_and(|p| !p.done))
            .then_some(at as usize)
    }

    /// [`Self::pending_projection_at`] of unbound variable `var`.
    pub fn pending_projection_of(&mut self, var: u32) -> Option<usize> {
        let root = self.root(var);
        let at = self.vars[root as usize].projection;
        (at < MANY_PROJECTIONS && self.projections.get(at as usize).is_some_and(|p| !p.done))
            .then_some(at as usize)
    }

    /// Whether a pending projection of `t`'s variable class names no
    /// bound region in its arguments, nor through a pending projection
    /// among its inputs (`<<W<u8> as A<'a>>::Out as B>::Out`).
    fn unbound_projection_free(&mut self, t: T, types: &Types) -> bool {
        let Some(root) = self.var_root(t) else {
            return false;
        };
        let ats: Vec<usize> = match self.vars[root as usize].projection {
            NO_PROJECTION => return false,
            MANY_PROJECTIONS => (0..self.projections.len())
                .filter(|&at| {
                    let v = self.projections[at].var;
                    !self.projections[at].done && self.var_root(v) == Some(root)
                })
                .collect(),
            at => vec![at as usize],
        };
        ats.into_iter().any(|at| !self.projection_binds(at, types))
    }

    /// Whether pending projection `at` names a bound region in its
    /// arguments or in a pending projection among its inputs, without
    /// interning.
    fn projection_binds(&mut self, at: usize, types: &Types) -> bool {
        let mut work = vec![at];
        let mut seen = vec![at];
        while let Some(at) = work.pop() {
            let Some(p) = self.projections.get(at) else {
                continue;
            };
            if p.done {
                continue;
            }
            // A function's own lifetime is no pointer's (`fn f<'a>(m: &'a
            // mut u8) { let p: <u8 as A<'a>>::Out = m; }` normalizes at
            // the coercion: eighth audit).
            let pointers = p.pointers;
            if types.list(p.args).iter().any(|&r| {
                Region::from_raw(r)
                    .as_bound()
                    .is_some_and(|(d, _)| d < pointers)
            }) {
                return true;
            }
            let mut stack = p.targs.clone();
            while let Some(t) = stack.pop() {
                match self.known(t) {
                    Known::Ty(_) => {}
                    Known::Unbound => {
                        if let Some(root) = self.var_root(t) {
                            let inner = self.vars[root as usize].projection;
                            if inner != NO_PROJECTION
                                && inner != MANY_PROJECTIONS
                                && !seen.contains(&(inner as usize))
                            {
                                seen.push(inner as usize);
                                work.push(inner as usize);
                            }
                        }
                    }
                    Known::Pending(shape) => {
                        let mut next = 0;
                        while let Some(child) = self.shape_child(shape, next) {
                            stack.push(child);
                            next += 1;
                        }
                    }
                }
            }
        }
        false
    }

    /// The projection whose variable `t` is, and whether it is
    /// normalized outside the current probes (its binding is its normal
    /// form); `None` for another variable.
    pub fn projection_state(&mut self, t: T) -> Option<(u32, bool)> {
        let root = self.var_root(t)?;
        let at = self.vars[root as usize].projection;
        if at == NO_PROJECTION || at == MANY_PROJECTIONS {
            return None;
        }
        self.projections.get(at as usize).map(|p| (at, p.done))
    }

    /// Whether values wait for pending projection `at`
    /// ([`Self::defer_projections`]).
    pub fn waiting_values(&self, at: usize) -> bool {
        self.deferred.contains_key(&(at as u32))
    }

    /// The pending projection binding variable `var` waits for
    /// ([`Self::defer_projections`]).
    fn defers(&mut self, var: u32, types: &Types) -> Option<u32> {
        if !self.defer_projections || !self.probes.is_empty() {
            return None;
        }
        let root = self.root(var);
        let at = self.vars[root as usize].projection;
        if at == NO_PROJECTION || at == MANY_PROJECTIONS {
            return None;
        }
        // Only a projection whose inputs are open waits (a closed one
        // normalizes as unified, `overrides/late-function-pointer`), and
        // not one over a fn pointer's bound region: its value keeps the
        // bound region it met (`ambient-reference-binder`: `for<'a>
        // fn(&'a u8)`).
        match self.projections.get(at as usize) {
            Some(p)
                if !p.done
                    && !types
                        .list(p.args)
                        .iter()
                        .any(|&r| Region::from_raw(r).as_bound().is_some()) =>
            {
                let targs = p.targs.clone();
                targs.into_iter().any(|t| self.has_unbound(t)).then_some(at)
            }
            _ => None,
        }
    }

    /// Whether `t` names a variable still unbound other than a pending
    /// projection's own (a nested projection's input is closed:
    /// `review85/a09`), without interning.
    fn has_unbound(&mut self, t: T) -> bool {
        if self.resolved.len() < self.shapes.len() {
            self.resolved.resize(self.shapes.len(), UNRESOLVED);
        }
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            let t = self.shallow(t);
            if t.as_canon().is_some() {
                continue;
            }
            match self.known(t) {
                Known::Ty(_) => {}
                Known::Unbound => {
                    let Shape::Var(var) = self.shapes[(t.0 & !LOCAL) as usize] else {
                        return true;
                    };
                    let root = self.root(var);
                    if self.vars[root as usize].projection == NO_PROJECTION {
                        return true;
                    }
                }
                Known::Pending(shape) => {
                    let mut next = 0;
                    while let Some(child) = self.shape_child(shape, next) {
                        stack.push(child);
                        next += 1;
                    }
                }
            }
        }
        false
    }

    /// The values deferred for projection `at`.
    pub fn take_deferred(&mut self, at: u32) -> Vec<T> {
        match self.deferred.is_empty() {
            true => Vec::new(),
            false => self.deferred.remove(&at).unwrap_or_default(),
        }
    }

    /// Every projection's deferred values, in projection order.
    pub fn take_all_deferred(&mut self) -> Vec<(u32, T)> {
        let mut all: Vec<(u32, Vec<T>)> = std::mem::take(&mut self.deferred).into_iter().collect();
        all.sort_unstable_by_key(|&(at, _)| at);
        all.into_iter()
            .flat_map(|(at, ts)| ts.into_iter().map(move |t| (at, t)))
            .collect()
    }

    /// The settled projection whose normal form variable `t` stands for,
    /// when its class records that one alone.
    pub fn normal_form_of(&mut self, t: T) -> Option<usize> {
        let root = self.var_root(t)?;
        let at = self.vars[root as usize].projection;
        (at < MANY_PROJECTIONS && self.projections.get(at as usize).is_some_and(|p| p.done))
            .then_some(at as usize)
    }

    /// Whether the class of variable `t` met several projections: of an
    /// equality's value, that another normal form gave it, rather than
    /// what its use was written with or is expected to give.
    pub fn meets_projections(&mut self, t: T) -> bool {
        let root = self.var_root(t);
        root.is_some_and(|root| self.vars[root as usize].projection == MANY_PROJECTIONS)
    }

    /// Whether `t` is a projection's own variable (bound or not): an
    /// application over it was written nested in that projection, not
    /// over a variable an equality later merged with one.
    pub fn is_own_projection_var(&self, t: T) -> bool {
        matches!(self.local_shape(t), Some(Shape::Var(var)) if self.vars[var as usize].own_projection)
    }

    /// The root of the variable whose shape `t` is (bound or not).
    pub fn var_root(&mut self, t: T) -> Option<u32> {
        if t.0 & LOCAL == 0 {
            return None;
        }
        match self.shapes[(t.0 & !LOCAL) as usize] {
            Shape::Var(var) => Some(self.root(var)),
            _ => None,
        }
    }

    /// The value of bound variable `t`, and the node of the trait goal that
    /// decided it ([`Var::decided`], or [`Projection::given`]; [`NONE`]
    /// without one, [`NORMALIZED`] for another projection's normal form).
    pub fn decided_step(&mut self, t: T) -> Option<(T, u32)> {
        let root = self.var_root(t)?;
        let var = &self.vars[root as usize];
        let by = match var.projection {
            NO_PROJECTION => var.decided,
            at => (self.projections.get(at as usize))
                .filter(|p| p.given)
                .map_or(NORMALIZED, |p| p.origin | GIVEN),
        };
        Some((var.value?, by))
    }

    /// Has root variable `var`, just bound to `value`, decided by the goal
    /// that decided `source`, a variable of that value.
    fn carry_decided(&mut self, mut source: T, value: T, var: u32) {
        if source == value {
            return;
        }
        let mut decided = NONE;
        while source != value
            && let Some((next, node)) = self.decided_step(source)
        {
            (source, decided) = (next, node);
        }
        if decided == NONE {
            return;
        }
        let root = self.root(var) as usize;
        if decided & CLOSURE == 0 || self.vars[root].decided == NONE {
            self.vars[root].decided = decided;
        }
    }

    /// The local shape `t` stands for (`None` for a canonical type).
    pub fn local_shape(&self, t: T) -> Option<Shape> {
        (t.0 & LOCAL != 0).then(|| self.shapes[(t.0 & !LOCAL) as usize])
    }

    /// A local shape's children `start..end`.
    pub fn local_children(&self, (start, end): (u32, u32)) -> Vec<T> {
        self.children[start as usize..end as usize].to_vec()
    }

    /// Whether `t` is an inference variable's shape (bound or not).
    pub fn is_var(&self, t: T) -> bool {
        t.0 & LOCAL != 0 && matches!(self.shapes[(t.0 & !LOCAL) as usize], Shape::Var(_))
    }

    /// Whether variable `t`, through its bindings, reaches a root
    /// variable `held` lists.
    pub fn reaches_var(&mut self, mut t: T, held: &crate::names::FxMap<u32, ()>) -> bool {
        if held.is_empty() {
            return false;
        }
        while t.0 & LOCAL != 0 {
            let Shape::Var(var) = self.shapes[(t.0 & !LOCAL) as usize] else {
                return false;
            };
            let root = self.root(var);
            if held.contains_key(&root) {
                return true;
            }
            match self.vars[root as usize].value {
                Some(value) => t = value,
                None => return false,
            }
        }
        false
    }

    /// Follows variable bindings to the outermost known structure: a
    /// canonical type, a local structure or an unbound root variable.
    #[inline(always)]
    pub fn shallow(&mut self, t: T) -> T {
        if t.0 & LOCAL == 0 {
            return t;
        }
        self.shallow_local(t)
    }

    fn shallow_local(&mut self, mut t: T) -> T {
        loop {
            let shape = (t.0 & !LOCAL) as usize;
            match self.shapes[shape] {
                Shape::Var(var) => {
                    let root = self.root(var);
                    match self.vars[root as usize].value {
                        Some(value) => {
                            if value.0 & LOCAL == 0 {
                                return value;
                            }
                            t = value;
                        }
                        None => return self.var_t(root),
                    }
                }
                Shape::Opaque { .. } | Shape::Dynamic { .. } => {
                    if !self.resolved.is_empty()
                        && let Some(&ty) = self.resolved.get(shape)
                        && ty != UNRESOLVED
                        && ty != RESOLVING
                    {
                        return T::canon(ty);
                    }
                    return t;
                }
                _ => return t,
            }
        }
    }

    /// The shape that stands for a root variable.
    #[inline]
    pub(super) fn var_t(&self, root: u32) -> T {
        T(LOCAL | self.var_shape[root as usize])
    }

    pub fn view(&mut self, t: T, types: &Types) -> View {
        let t = self.shallow(t);
        if let Some(ty) = t.as_canon() {
            return match types.kind(ty) {
                TyKind::Never => View::Never,
                TyKind::Tuple(list) => View::Tuple(Children::Canon(list)),
                TyKind::Prim(_) => View::Prim,
                TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                } => View::Array(T::canon(elem), u64::from(len_lo) | u64::from(len_hi) << 32),
                TyKind::Slice(elem) => View::Slice(T::canon(elem)),
                TyKind::Pattern { base, pat } => View::Pattern(T::canon(base), pat),
                TyKind::Pointer { mutable, pointee } => View::Pointer(mutable, T::canon(pointee)),
                TyKind::Reference {
                    mutable,
                    region,
                    referent,
                } => View::Reference(mutable, region, T::canon(referent)),
                TyKind::Function {
                    is_unsafe,
                    c_abi,
                    params,
                    result,
                    ..
                } => View::Function {
                    is_unsafe,
                    c_abi,
                    params: Children::Canon(params),
                    result: T::canon(result),
                },
                TyKind::FnItem {
                    def, sig, targs, ..
                } => View::FnItem(def, T::canon(sig), Children::Canon(targs)),
                TyKind::Adt { def, targs, .. } => View::Adt(def, Children::Canon(targs)),
                TyKind::Closure { id, .. } => View::Closure(id),
                TyKind::ArrayN { elem, len } => View::ArrayN(T::canon(elem), T::canon(len)),
                TyKind::ConstValue { ty, value } if ty == super::ty::USIZE => {
                    View::Len(types.value(value) as u64)
                }
                // A rigid projection (one a body could not normalize).
                TyKind::Param { .. }
                | TyKind::ConstParam { .. }
                | TyKind::ConstValue { .. }
                | TyKind::Projection { .. }
                | TyKind::Opaque { .. }
                | TyKind::Foreign { .. }
                | TyKind::Dynamic { .. } => View::Rigid,
            };
        }
        match self.shapes[(t.0 & !LOCAL) as usize] {
            Shape::Var(var) => View::Var(var),
            Shape::Tuple(start, end) => View::Tuple(Children::Local(start, end)),
            Shape::Array(elem, len) => View::Array(elem, len),
            Shape::ArrayN(elem, len) => View::ArrayN(elem, len),
            Shape::Len(len) => View::Len(len),
            Shape::Opaque { .. } | Shape::Dynamic { .. } => View::Rigid,
            Shape::Closure { id, .. } => View::Closure(id),
            Shape::Adt { def, targs, .. } => View::Adt(def, Children::Local(targs.0, targs.1)),
            Shape::FnItem {
                def, sig, targs, ..
            } => View::FnItem(def, sig, Children::Local(targs.0, targs.1)),
            Shape::Slice(elem) => View::Slice(elem),
            Shape::Pattern(base, pat) => View::Pattern(base, pat),
            Shape::Pointer(mutable, pointee) => View::Pointer(mutable, pointee),
            Shape::Reference(mutable, region, referent) => {
                View::Reference(mutable, region, referent)
            }
            Shape::Function {
                is_unsafe,
                c_abi,
                params,
                result,
                ..
            } => View::Function {
                is_unsafe,
                c_abi,
                params: Children::Local(params.0, params.1),
                result,
            },
        }
    }

    /// The kind of an unbound root variable.
    pub fn var_kind(&mut self, var: u32) -> VarKind {
        let root = self.root(var);
        self.vars[root as usize].kind
    }

    /// Marks the variable as the target of a never coercion.
    pub fn mark_diverging(&mut self, t: T) {
        if let View::Var(var) = self.view_shallow_var(t) {
            let root = self.root(var);
            self.save(root);
            self.vars[root as usize].diverging = true;
        }
    }

    fn view_shallow_var(&mut self, t: T) -> View {
        let t = self.shallow(t);
        match t.as_canon() {
            Some(_) => View::Never,
            None => match self.shapes[(t.0 & !LOCAL) as usize] {
                Shape::Var(var) => View::Var(var),
                _ => View::Never,
            },
        }
    }

    /// Unifies two types structurally.
    pub fn unify(&mut self, a: T, b: T, types: &Types) -> Result<(), Mismatch> {
        self.pairs.clear();
        self.pairs.push((a, b));
        while let Some((given, other)) = self.pairs.pop() {
            let a = self.shallow(given);
            let b = self.shallow(other);
            if a == b {
                continue;
            }
            if !self.defining.is_empty()
                && let Some(pair) = self.defining_pair(a, b, types)
            {
                self.pairs.extend(pair);
                continue;
            }
            let va = self.view(a, types);
            let vb = self.view(b, types);
            match (va, vb) {
                (View::Var(x), View::Var(y)) => self.merge(x, y)?,
                (View::Var(x), _) if let Some(at) = self.defers(x, types) => {
                    self.deferred.entry(at).or_default().push(b)
                }
                (_, View::Var(y)) if let Some(at) = self.defers(y, types) => {
                    self.deferred.entry(at).or_default().push(a)
                }
                (View::Var(x), _) => {
                    self.bind(x, b, vb, types)?;
                    self.carry_decided(other, b, x);
                }
                (_, View::Var(y)) => {
                    self.bind(y, a, va, types)?;
                    self.carry_decided(given, a, y);
                }
                // Rigid projections of one item meet by their type
                // arguments; their regions are the region checker's (a
                // function pointer's `<T as A<'a>>::Out` names `'a`
                // across its binder, PA20 `callable-projections`).
                (View::Rigid, View::Rigid) => {
                    match (self.rigid_kind(a, types), self.rigid_kind(b, types)) {
                        (
                            TyKind::Projection {
                                def,
                                owner,
                                targs: x,
                                ..
                            },
                            TyKind::Projection {
                                def: d,
                                owner: o,
                                targs: y,
                                ..
                            },
                        ) if def == d
                            && owner == o
                            && types.list(x).len() == types.list(y).len() =>
                        {
                            // Its arguments are equal types: one function
                            // pointer binder is not another (`fn(&'a u8)` is
                            // not `for<'b> fn(&'b u8)` there, PA21
                            // `nested-local`), as no region relation decides.
                            if let Some(m) = types
                                .list(x)
                                .iter()
                                .zip(types.list(y))
                                .find_map(|(&p, &q)| binders_differ(types, p, q))
                            {
                                return Err(m);
                            }
                            let pairs = types
                                .list(x)
                                .iter()
                                .zip(types.list(y))
                                .map(|(&p, &q)| (T::canon(p), T::canon(q)));
                            self.pairs.extend(pairs);
                        }
                        // Applications of one opaque declaration meet by their
                        // type arguments too (PA21: `y = f(&b)` for `y:
                        // opaque<'4>`, the call's `opaque<'5>`).
                        (TyKind::Opaque { id, .. }, TyKind::Opaque { id: j, .. }) if id == j => {
                            let (Some((_, x)), Some((_, y))) =
                                (self.opaque_targs(a, types), self.opaque_targs(b, types))
                            else {
                                return Err(Mismatch::Types);
                            };
                            self.pairs.extend(x.into_iter().zip(y));
                        }
                        // Trait objects of one shape meet by their arguments;
                        // their regions, the quantified ones among them, are
                        // the region checker's (PA23). Local ones
                        // ([`Shape::Dynamic`]) by their children.
                        (TyKind::Dynamic { shape, .. }, TyKind::Dynamic { shape: s, .. })
                            if types.same_erased_shape(shape, s) =>
                        {
                            let (Some((_, x)), Some((_, y))) =
                                (self.object_targs(a, types), self.object_targs(b, types))
                            else {
                                return Err(Mismatch::Types);
                            };
                            if x.len() != y.len() {
                                return Err(Mismatch::Types);
                            }
                            let callable = types.object_level(types.list(shape)) == 0;
                            let differ = |(p, q): (&T, &T)| {
                                let (p, q) = (p.as_canon()?, q.as_canon()?);
                                match callable {
                                    true => signature_binders_differ(types, p, q),
                                    false => binders_differ(types, p, q),
                                }
                            };
                            if let Some(m) = x.iter().zip(&y).find_map(differ) {
                                return Err(m);
                            }
                            self.pairs.extend(x.into_iter().zip(y));
                        }
                        _ => return Err(projection_mismatch(Mismatch::Types, a, b, types)),
                    }
                }
                // One closure's types meet by its type arguments.
                (View::Closure(x), View::Closure(y)) if x == y => {
                    let x = self.closure_targs(a, types);
                    let y = self.closure_targs(b, types);
                    self.pairs.extend(x.into_iter().zip(y));
                }
                _ => self
                    .unify_structure(va, vb, types)
                    .map_err(|m| projection_mismatch(m, a, b, types))?,
            }
        }
        Ok(())
    }

    /// A rigid type's kind: canonical, or a local opaque application's.
    pub fn rigid_kind(&self, t: T, types: &Types) -> TyKind {
        match t.as_canon() {
            Some(c) => types.kind(c),
            // Only its declaration is read.
            None => match self.shapes[(t.0 & !LOCAL) as usize] {
                Shape::Opaque { id, args, .. } => TyKind::Opaque {
                    id,
                    args,
                    targs: List::EMPTY,
                },
                Shape::Dynamic {
                    shape,
                    args,
                    region,
                    ..
                } => TyKind::Dynamic {
                    shape,
                    args,
                    targs: List::EMPTY,
                    region,
                },
                _ => TyKind::Never,
            },
        }
    }

    fn unify_structure(&mut self, va: View, vb: View, types: &Types) -> Result<(), Mismatch> {
        match (va, vb) {
            (View::Tuple(x), View::Tuple(y)) => self.unify_children(x, y, types),
            (View::Array(x, n), View::Array(y, m)) if n == m => {
                self.pairs.push((x, y));
                Ok(())
            }
            (View::ArrayN(x, n), View::ArrayN(y, m)) => {
                self.pairs.push((x, y));
                self.pairs.push((n, m));
                Ok(())
            }
            // A length term meets a known length (PA18).
            (View::ArrayN(x, n), View::Array(y, m)) | (View::Array(y, m), View::ArrayN(x, n)) => {
                let len = self.push_shape(Shape::Len(m));
                self.pairs.push((n, len));
                self.pairs.push((x, y));
                Ok(())
            }
            (View::Len(a), View::Len(b)) if a == b => Ok(()),
            (View::Slice(x), View::Slice(y)) => {
                self.pairs.push((x, y));
                Ok(())
            }
            (View::Pattern(x, p), View::Pattern(y, q)) if p == q => {
                self.pairs.push((x, y));
                Ok(())
            }
            (View::Pointer(m, x), View::Pointer(n, y)) if m == n => {
                self.pairs.push((x, y));
                Ok(())
            }
            // Regions never decide unification: PA15 relates the regions
            // of the types a body unifies or coerces.
            (View::Reference(m, _, x), View::Reference(n, _, y)) if m == n => {
                self.pairs.push((x, y));
                Ok(())
            }
            (
                View::Function {
                    is_unsafe: u1,
                    c_abi: a1,
                    params: p1,
                    result: r1,
                },
                View::Function {
                    is_unsafe: u2,
                    c_abi: a2,
                    params: p2,
                    result: r2,
                },
            ) if u1 == u2 && a1 == a2 => {
                self.unify_children(p1, p2, types)?;
                self.pairs.push((r1, r2));
                Ok(())
            }
            // An aggregate's region arguments never decide either; its
            // type arguments do.
            (View::Adt(a, x), View::Adt(b, y)) if a == b => self.unify_children(x, y, types),
            (View::FnItem(a, s, x), View::FnItem(b, t, y)) if a == b => {
                self.unify_children(x, y, types)?;
                self.pairs.push((s, t));
                Ok(())
            }
            // Distinct canonical types, or different structures.
            _ => Err(Mismatch::Types),
        }
    }

    fn unify_children(&mut self, x: Children, y: Children, types: &Types) -> Result<(), Mismatch> {
        let n = self.child_count(x, types);
        if n != self.child_count(y, types) {
            return Err(Mismatch::Types);
        }
        for at in 0..n {
            let a = self.child(x, types, at);
            let b = self.child(y, types, at);
            self.pairs.push((a, b));
        }
        Ok(())
    }

    fn merge(&mut self, x: u32, y: u32) -> Result<(), Mismatch> {
        let (x, y) = (self.root(x), self.root(y));
        if x == y {
            return Ok(());
        }
        let kind = match (self.vars[x as usize].kind, self.vars[y as usize].kind) {
            (VarKind::General, other) | (other, VarKind::General) => other,
            (a, b) if a == b => a,
            _ => return Err(Mismatch::Types),
        };
        let diverging = self.vars[x as usize].diverging || self.vars[y as usize].diverging;
        self.save(x);
        self.save(y);
        let born = self.vars[x as usize].born.min(self.vars[y as usize].born);
        let (px, py) = (
            self.vars[x as usize].projection,
            self.vars[y as usize].projection,
        );
        // A projection's variable merged with a numeric literal's is bound
        // there, as a written value would bind it (`let p: T::Out = 5;`
        // reports a rigid normal form at `5`, rustc's coercion site).
        let single = match (px, py) {
            (NO_PROJECTION, p) | (p, NO_PROJECTION) if p != MANY_PROJECTIONS => p,
            _ => NO_PROJECTION,
        };
        if single != NO_PROJECTION
            && kind != VarKind::General
            && self.site != 0
            && self.probes.is_empty()
            && let Some(p) = self.projections.get_mut(single as usize)
            && !p.done
            && p.bound == NONE
        {
            p.bound = self.site - 1;
        }
        // Two pending projections merged are distinct applications until
        // normalized: a normal form of one that disagrees with the
        // other's is reported at the use that brought it, else at the
        // unification that merged them (PA20 `pending-projections/
        // distinct-inputs`: `pick(first.out(), second.out())` over
        // `W<u8>` and `W<u32>` fails at `second.out()`; `repair-probes/
        // pending.txt` `e1`, `e2`, `e4`).
        if px < MANY_PROJECTIONS && py < MANY_PROJECTIONS && self.probes.is_empty() {
            let of = |at: u32| self.projections.get(at as usize).filter(|p| !p.done);
            if let (Some(p), Some(q)) = (of(px), of(py))
                && p.def == q.def
            {
                self.met.push((px, py));
            }
        }
        if px < MANY_PROJECTIONS
            && py < MANY_PROJECTIONS
            && self.site != 0
            && self.probes.is_empty()
        {
            for at in [px, py] {
                if let Some(p) = self.projections.get_mut(at as usize)
                    && !p.done
                    && p.bound == NONE
                {
                    p.bound = match p.brought {
                        NONE => self.site - 1,
                        brought => brought,
                    };
                }
            }
        }
        self.vars[x as usize].projection = match (px, py) {
            (NO_PROJECTION, p) | (p, NO_PROJECTION) => p,
            _ => MANY_PROJECTIONS,
        };
        if self.vars[x as usize].opaque && self.vars[y as usize].opaque {
            self.opaque_met = true;
        }
        if self.vars[x as usize].opaque_watch || self.vars[y as usize].opaque_watch {
            self.opaque_woken.extend([x, y]);
            self.vars[x as usize].opaque_watch = true;
        }
        self.vars[x as usize].opaque |= self.vars[y as usize].opaque;
        self.vars[x as usize].guessed |= self.vars[y as usize].guessed;
        if self.vars[x as usize].decided == NONE {
            // (An implementation's own variable takes what it meets.)
            let older = |v: u32| self.vars[v as usize].born < self.goal_serial;
            self.vars[x as usize].decided = match self.vars[y as usize].decided {
                NONE if self.deciding != 0 && older(x) && older(y) => self.deciding - 1,
                node => node,
            };
        }
        self.vars[y as usize].parent = x;
        if self.vars[y as usize].watched {
            self.woken.push(y);
        }
        self.vars[x as usize].kind = kind;
        self.vars[x as usize].diverging = diverging;
        self.vars[x as usize].born = born;
        Ok(())
    }

    /// Notes that `t`, unknown before, is what the other operand of an
    /// operator is: the operator's trait may take another type, so a bound
    /// it must meet decides nothing yet.
    pub fn guess(&mut self, t: T) {
        if let Some(root) = self.var_root(t) {
            self.save(root);
            self.vars[root as usize].guessed = true;
        }
    }

    /// Whether `var`'s class was guessed ([`Infer::guess`]).
    pub fn is_guessed(&mut self, var: u32) -> bool {
        let root = self.root(var);
        self.vars[root as usize].guessed
    }

    /// The goal serial when `var`'s class was created.
    pub fn born(&mut self, var: u32) -> u32 {
        let root = self.root(var);
        self.vars[root as usize].born
    }

    /// What equating resolved `a` and `b` means when one is an application
    /// of the defining body's own opaque type to its identity (a use its
    /// bounds gave a method, [`Body::defining_receiver`]): the hidden type
    /// is the other, `Some(None)` when it is the hidden variable already.
    /// An open variable takes the application.
    ///
    /// [`Body::defining_receiver`]: super::body::Body
    fn defining_pair(&mut self, a: T, b: T, types: &Types) -> Option<Option<(T, T)>> {
        let applied = |t: T| match types.kind(t.as_canon()?) {
            TyKind::Opaque { id, targs, .. } => Some((id, targs)),
            _ => None,
        };
        let (of, other) = match (applied(a), applied(b)) {
            (Some(of), None) => (of, b),
            (None, Some(of)) => (of, a),
            _ => return None,
        };
        let hidden = self.defining.iter().find(|d| (d.0, d.2) == of)?.1;
        let hidden = self.shallow(hidden);
        if hidden == other {
            return Some(None);
        }
        match self.view(other, types) {
            View::Var(_) => None,
            _ => Some(Some((hidden, other))),
        }
    }

    fn bind(&mut self, var: u32, value: T, view: View, types: &Types) -> Result<(), Mismatch> {
        let root = self.root(var);
        let ok = match self.vars[root as usize].kind {
            VarKind::General => true,
            VarKind::Int => {
                matches!(view, View::Prim)
                    && value
                        .as_canon()
                        .is_some_and(|ty| super::ty::as_int(ty).is_some())
            }
            VarKind::Float => {
                matches!(view, View::Prim)
                    && value
                        .as_canon()
                        .is_some_and(|ty| super::ty::as_float(ty).is_some())
            }
        };
        if !ok {
            return Err(Mismatch::Types);
        }
        if self.occurs(root, value, types) {
            return Err(Mismatch::Occurs);
        }
        self.save(root);
        self.vars[root as usize].value = Some(value);
        if self.deciding != 0 && self.vars[root as usize].decided == NONE {
            self.vars[root as usize].decided = self.deciding - 1;
        }
        if self.vars[root as usize].watched {
            self.woken.push(root);
        }
        if self.vars[root as usize].opaque_watch {
            self.opaque_woken.push(root);
        }
        let at = self.vars[root as usize].projection;
        if self.site != 0
            && self.probes.is_empty()
            && let Some(p) = self.projections.get_mut(at as usize)
            && !p.done
            && p.bound == NONE
        {
            p.bound = self.site - 1;
        }
        Ok(())
    }

    /// Whether root variable `var` occurs in `t`, the value it is about to
    /// take. The goals that name `var` name `t`'s variables from then on,
    /// so those take `var`'s creation serial when it is earlier.
    fn occurs(&mut self, var: u32, t: T, types: &Types) -> bool {
        if t.as_canon().is_some() {
            return false;
        }
        let mut stack = std::mem::take(&mut self.occurs_stack);
        stack.clear();
        stack.push(t);
        let found = self.occurs_in(var, &mut stack, types);
        self.occurs_stack = stack;
        found
    }

    fn occurs_in(&mut self, var: u32, stack: &mut Vec<T>, types: &Types) -> bool {
        let mut seen = std::mem::take(&mut self.occurs_seen);
        if !seen.is_empty() {
            seen.clear();
        }
        let found = self.occurs_walk(var, stack, &mut seen, types);
        self.occurs_seen = seen;
        found
    }

    /// [`Infer::occurs_in`]'s walk. Past 64 local types each is walked
    /// once: a value sharing a local type (`(T, T)` per level of `type
    /// Out = <G<(T, T)> as A>::Out`) took work exponential in its depth
    /// (tenth PA20 audit, `audit/review117/grow_g2`).
    fn occurs_walk(
        &mut self,
        var: u32,
        stack: &mut Vec<T>,
        seen: &mut FxMap<T, ()>,
        types: &Types,
    ) -> bool {
        let mut walked = 0u32;
        while let Some(t) = stack.pop() {
            let t = self.shallow(t);
            if t.as_canon().is_some() {
                continue;
            }
            walked += 1;
            if walked > 64 && seen.insert(t, ()).is_some() {
                continue;
            }
            match self.view(t, types) {
                View::Var(other) => {
                    let other = self.root(other);
                    if other == var {
                        return true;
                    }
                    let born = self.vars[var as usize].born;
                    if born < self.vars[other as usize].born {
                        self.save(other);
                        self.vars[other as usize].born = born;
                    }
                }
                View::Tuple(children) => {
                    for at in 0..self.child_count(children, types) {
                        stack.push(self.child(children, types, at));
                    }
                }
                View::Array(elem, _) | View::Slice(elem) | View::Pattern(elem, _) => {
                    stack.push(elem)
                }
                View::ArrayN(elem, len) => stack.extend([elem, len]),
                View::Pointer(_, inner) | View::Reference(_, _, inner) => stack.push(inner),
                View::Function { params, result, .. } => {
                    for at in 0..self.child_count(params, types) {
                        stack.push(self.child(params, types, at));
                    }
                    stack.push(result);
                }
                View::Adt(_, children) | View::FnItem(_, _, children) => {
                    for at in 0..self.child_count(children, types) {
                        stack.push(self.child(children, types, at));
                    }
                }
                View::Closure(_) => stack.extend(self.closure_targs(t, types)),
                View::Never | View::Prim | View::Rigid | View::Len(_) => {}
            }
        }
        false
    }

    /// Binds numeric variable `t`, if unbound, to its default (`i32` or
    /// `f64`), as [`Self::apply_defaults`] does; whether it did.
    pub fn default_numeric(&mut self, t: T) -> bool {
        let View::Var(var) = self.view_shallow_var(t) else {
            return false;
        };
        let var = self.root(var);
        let fallback = match self.vars[var as usize].kind {
            VarKind::Int => super::ty::I32,
            VarKind::Float => super::ty::F64,
            VarKind::General => return false,
        };
        self.save(var);
        self.vars[var as usize].value = Some(T::canon(fallback));
        if self.vars[var as usize].watched {
            self.woken.push(var);
        }
        if self.vars[var as usize].opaque_watch {
            self.opaque_woken.push(var);
        }
        true
    }

    /// [`Self::default_numeric`] of variable `var`.
    pub fn default_numeric_var(&mut self, var: u32) -> bool {
        let root = self.root(var);
        let t = self.var_t(root);
        self.default_numeric(t)
    }

    /// Binds the unbound general variable `var` to `ty` (under a probe:
    /// a stand-in no caller keeps, `Body::open_completion`). Numeric
    /// variables take their defaults.
    pub fn stand_in_var(&mut self, var: u32, ty: TyId) {
        let root = self.root(var);
        if self.vars[root as usize].value.is_some() || self.default_numeric_var(root) {
            return;
        }
        self.save(root);
        self.vars[root as usize].value = Some(T::canon(ty));
        if self.vars[root as usize].watched {
            self.woken.push(root);
        }
        if self.vars[root as usize].opaque_watch {
            self.opaque_woken.push(root);
        }
    }

    /// Binds every unbound variable to its default: `i32` for integer
    /// variables, `f64` for floating variables and `!` (`()` before
    /// edition 2024) for the targets of never coercions. Returns whether a
    /// general variable stays unbound.
    pub fn apply_defaults(&mut self) -> bool {
        let mut unresolved = false;
        for var in 0..self.vars.len() as u32 {
            if self.root(var) != var || self.vars[var as usize].value.is_some() {
                continue;
            }
            let fallback = match self.vars[var as usize].kind {
                VarKind::Int => super::ty::I32,
                VarKind::Float => super::ty::F64,
                VarKind::General if self.vars[var as usize].diverging => match self.unit_fallback {
                    true => super::ty::UNIT,
                    false => super::ty::NEVER,
                },
                VarKind::General => {
                    unresolved = true;
                    continue;
                }
            };
            self.vars[var as usize].value = Some(T::canon(fallback));
            if self.vars[var as usize].watched {
                self.woken.push(var);
            }
            if self.vars[var as usize].opaque_watch {
                self.opaque_woken.push(var);
            }
        }
        unresolved
    }

    /// The canonical type of `t` once its variables are bound. `None` when
    /// a variable is still unbound.
    ///
    /// Called only once defaults are applied. Each local structure is
    /// interned once, children first and left to right (the order of a
    /// recursive walk), and its type is memoized, so resolving every fact
    /// of a body costs its shapes once, without host recursion.
    pub fn resolve(&mut self, t: T, types: &mut Types) -> Option<TyId> {
        let t = self.shallow(t);
        if let Some(ty) = t.as_canon() {
            return Some(ty);
        }
        if self.resolved.len() < self.shapes.len() {
            self.resolved.resize(self.shapes.len(), UNRESOLVED);
        }
        let root = match self.known(t) {
            Known::Ty(ty) => {
                types.meet(ty);
                return Some(ty);
            }
            Known::Unbound => return None,
            Known::Pending(shape) => shape,
        };
        let mut stack = std::mem::take(&mut self.resolve_stack);
        stack.clear();
        stack.push((root, 0));
        self.resolved[root as usize] = RESOLVING;
        let resolved = loop {
            let (shape, next) = *stack.last().expect("an open shape");
            match self.shape_child(shape, next) {
                Some(child) => {
                    stack.last_mut().expect("an open shape").1 += 1;
                    match self.known(child) {
                        Known::Ty(RESOLVING) => break None,
                        Known::Ty(ty) => types.meet(ty),
                        Known::Pending(inner) => {
                            self.resolved[inner as usize] = RESOLVING;
                            stack.push((inner, 0));
                        }
                        Known::Unbound => break None,
                    }
                }
                None => {
                    let ty = self.intern_shape(shape, types);
                    self.resolved[shape as usize] = ty;
                    self.memo_log.push(shape);
                    if !self.probes.is_empty() {
                        self.resolved_log.push(shape);
                    }
                    stack.pop();
                    if stack.is_empty() {
                        break Some(ty);
                    }
                }
            }
        };
        // The shapes left open stay unresolved.
        for &(shape, _) in &stack {
            self.resolved[shape as usize] = UNRESOLVED;
        }
        self.resolve_stack = stack;
        resolved
    }

    /// `t` resolved where it sits `depth` function binders below the
    /// body: each variable's value, a body-level type, shifted under them
    /// (PA20 loop 126 `captured-outer-input`: `W<_>` under `fn(..)`, `_`
    /// bound to `&'b u8`, is `W<&^1:0 u8>`); written parts as they are.
    /// `None` while a variable is unbound.
    pub fn resolve_shifted(&mut self, t: T, depth: u32, types: &mut Types) -> Option<TyId> {
        self.shifted_at(t, depth, types, 256)
    }

    fn shifted_at(&mut self, t: T, depth: u32, types: &mut Types, fuel: u32) -> Option<TyId> {
        if depth == 0 || t.as_canon().is_some() || fuel == 0 {
            return self.resolve(t, types);
        }
        let shape = self.shapes[(t.0 & !LOCAL) as usize];
        let fuel = fuel - 1;
        let list = |inf: &mut Infer,
                    (start, end): (u32, u32),
                    depth: u32,
                    types: &mut Types|
         -> Option<Vec<TyId>> {
            (start..end)
                .map(|at| inf.children[at as usize])
                .collect::<Vec<T>>()
                .into_iter()
                .map(|c| inf.shifted_at(c, depth, types, fuel))
                .collect()
        };
        Some(match shape {
            Shape::Var(_) => {
                let value = self.shallow(t);
                if value.as_canon().is_none()
                    && matches!(self.shapes[(value.0 & !LOCAL) as usize], Shape::Var(_))
                {
                    return None;
                }
                let value = self.resolve(value, types)?;
                types.shift(value, depth)
            }
            Shape::Tuple(start, end) => {
                let items = list(self, (start, end), depth, types)?;
                types.tuple(&items)
            }
            Shape::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let items = list(self, params, depth + 1, types)?;
                let result = self.shifted_at(result, depth + 1, types, fuel)?;
                types.function_abi(binders, &items, result, is_unsafe, c_abi)
            }
            Shape::Adt { def, args, targs } => {
                let items = list(self, targs, depth, types)?;
                let targs = types.intern_list(&items);
                types.intern(TyKind::Adt { def, args, targs })
            }
            Shape::FnItem {
                def,
                sig,
                args,
                targs,
            } => {
                let items = list(self, targs, depth, types)?;
                let targs = types.intern_list(&items);
                let sig = self.shifted_at(sig, depth, types, fuel)?;
                types.intern(TyKind::FnItem {
                    def,
                    sig,
                    args,
                    targs,
                })
            }
            Shape::ArrayN(elem, len) => {
                let elem = self.shifted_at(elem, depth, types, fuel)?;
                let len = self.shifted_at(len, depth, types, fuel)?;
                types.array_of(elem, len)
            }
            Shape::Len(len) => types.as_value_term(len),
            Shape::Closure { id, args, targs } => {
                let items = list(self, targs, depth, types)?;
                let targs = types.intern_list(&items);
                types.intern(TyKind::Closure { id, args, targs })
            }
            Shape::Opaque { id, args, targs } => {
                let items = list(self, targs, 0, types)?;
                let targs = types.intern_list(&items);
                let ty = types.intern(TyKind::Opaque { id, args, targs });
                types.shift(ty, depth)
            }
            Shape::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let level = types.object_level(types.list(shape));
                let items = list(self, targs, depth + level, types)?;
                let targs = types.intern_list(&items);
                types.intern(TyKind::Dynamic {
                    shape,
                    args,
                    targs,
                    region,
                })
            }
            Shape::Array(elem, len) => {
                let elem = self.shifted_at(elem, depth, types, fuel)?;
                types.intern(TyKind::array(elem, len))
            }
            Shape::Slice(elem) => {
                let elem = self.shifted_at(elem, depth, types, fuel)?;
                types.intern(TyKind::Slice(elem))
            }
            Shape::Pattern(base, pat) => {
                let base = self.shifted_at(base, depth, types, fuel)?;
                types.intern(TyKind::Pattern { base, pat })
            }
            Shape::Pointer(mutable, pointee) => {
                let pointee = self.shifted_at(pointee, depth, types, fuel)?;
                types.intern(TyKind::Pointer { mutable, pointee })
            }
            Shape::Reference(mutable, region, referent) => {
                let referent = self.shifted_at(referent, depth, types, fuel)?;
                types.intern(TyKind::Reference {
                    mutable,
                    region,
                    referent,
                })
            }
        })
    }

    /// Rebinds the variables of `t` to the parts of canonical `ty` they
    /// stand for, where a variable's value differs from its part in
    /// regions alone (unification ignores regions; PA20 loop 126: a
    /// quantified proof's header match took `_ := &'2 u8`, its value
    /// mapping makes it `&'b u8`). Outside probes; resolutions made
    /// before are dropped.
    pub fn rebind_regions(&mut self, t: T, ty: TyId, types: &Types) {
        if !self.probes.is_empty() {
            return;
        }
        let mut changed = false;
        let mut stack = vec![(t, ty)];
        let mut fuel = 4096u32;
        while let Some((t, ty)) = stack.pop() {
            if t.as_canon().is_some() || fuel == 0 {
                continue;
            }
            fuel -= 1;
            match self.shapes[(t.0 & !LOCAL) as usize] {
                Shape::Var(var) => {
                    let root = self.root(var);
                    match self.vars[root as usize].value {
                        Some(value)
                            if value.as_canon().is_some_and(|v| {
                                v != ty && super::assoc::same_erased(types, v, ty)
                            }) =>
                        {
                            self.vars[root as usize].value = Some(T::canon(ty));
                            changed = true;
                        }
                        Some(value) if value.as_canon().is_none() => stack.push((value, ty)),
                        _ => {}
                    }
                }
                Shape::Tuple(start, end) => {
                    if let TyKind::Tuple(items) = types.kind(ty) {
                        let items = types.list(items);
                        if items.len() == (end - start) as usize {
                            stack.extend(
                                (start..end)
                                    .map(|at| self.children[at as usize])
                                    .zip(items.iter().copied()),
                            );
                        }
                    }
                }
                Shape::Adt { targs, .. } | Shape::Dynamic { targs, .. } => {
                    if let TyKind::Adt { targs: items, .. } | TyKind::Dynamic { targs: items, .. } =
                        types.kind(ty)
                    {
                        let items = types.list(items);
                        if items.len() == (targs.1 - targs.0) as usize {
                            stack.extend(
                                (targs.0..targs.1)
                                    .map(|at| self.children[at as usize])
                                    .zip(items.iter().copied()),
                            );
                        }
                    }
                }
                Shape::Reference(_, _, inner)
                | Shape::Pointer(_, inner)
                | Shape::Slice(inner)
                | Shape::Array(inner, _)
                | Shape::Pattern(inner, _) => match types.kind(ty) {
                    TyKind::Reference { referent: x, .. }
                    | TyKind::Pointer { pointee: x, .. }
                    | TyKind::Slice(x)
                    | TyKind::Array { elem: x, .. }
                    | TyKind::Pattern { base: x, .. } => {
                        stack.push((inner, x));
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        if changed {
            for shape in self.memo_log.drain(..) {
                if let Some(memo) = self.resolved.get_mut(shape as usize) {
                    *memo = UNRESOLVED;
                }
            }
        }
    }

    /// `t`'s canonical type when it is canonical or its local structure
    /// was resolved before ([`Self::resolve`] memoizes each structure it
    /// interns), without interning anything (PA20: the semantic view's
    /// goal keys after the body's writeback; `Some(4u8)`'s `Option<u8>`
    /// is local but resolved by then).
    pub fn resolved_ty(&mut self, t: T) -> Option<TyId> {
        let t = self.shallow(t);
        if let Some(ty) = t.as_canon() {
            return Some(ty);
        }
        if self.resolved.len() < self.shapes.len() {
            self.resolved.resize(self.shapes.len(), UNRESOLVED);
        }
        match self.known(t) {
            Known::Ty(ty) => Some(ty),
            _ => None,
        }
    }

    /// Whether `t` holds a reference through arrays, slices and tuples,
    /// as far as it is known, without interning it (PA20: the semantic
    /// view interns another local's type with the body's node types).
    pub fn holds_reference(&mut self, t: T, types: &Types) -> bool {
        self.holds(t, types, false)
    }

    /// Whether `t` holds a region anywhere, as far as it is known,
    /// without interning it.
    pub fn holds_regions(&mut self, t: T, types: &Types) -> bool {
        self.holds(t, types, true)
    }

    /// Whether unified `a` and `b` name the same regions, as far as they
    /// are known, without interning them (PA20: the semantic view's
    /// aggregate coercion between equal instances records nothing).
    pub fn same_regions(&mut self, a: T, b: T) -> bool {
        if self.resolved.len() < self.shapes.len() {
            self.resolved.resize(self.shapes.len(), UNRESOLVED);
        }
        let mut stack = vec![(a, b)];
        while let Some((a, b)) = stack.pop() {
            match (self.known(a), self.known(b)) {
                (Known::Ty(x), Known::Ty(y)) => {
                    if x != y {
                        return false;
                    }
                }
                (Known::Pending(x), Known::Pending(y)) => {
                    let (sx, sy) = (self.shapes[x as usize], self.shapes[y as usize]);
                    let pairs =
                        |this: &Self, p: (u32, u32), q: (u32, u32)| -> Option<Vec<(T, T)>> {
                            (p.1 - p.0 == q.1 - q.0).then(|| {
                                (0..p.1 - p.0)
                                    .map(|i| {
                                        (
                                            this.children[(p.0 + i) as usize],
                                            this.children[(q.0 + i) as usize],
                                        )
                                    })
                                    .collect()
                            })
                        };
                    let children = match (sx, sy) {
                        (
                            Shape::Adt {
                                args: r, targs: p, ..
                            },
                            Shape::Adt {
                                args: s, targs: q, ..
                            },
                        ) if r == s => pairs(self, p, q),
                        (
                            Shape::Dynamic {
                                args: r,
                                targs: p,
                                region: x,
                                ..
                            },
                            Shape::Dynamic {
                                args: s,
                                targs: q,
                                region: y,
                                ..
                            },
                        ) if r == s && x == y => pairs(self, p, q),
                        (Shape::Reference(m, r, x), Shape::Reference(n, s, y))
                            if m == n && r == s =>
                        {
                            Some(vec![(x, y)])
                        }
                        (Shape::Tuple(p0, p1), Shape::Tuple(q0, q1)) => {
                            pairs(self, (p0, p1), (q0, q1))
                        }
                        (Shape::Array(x, n), Shape::Array(y, m)) if n == m => Some(vec![(x, y)]),
                        (Shape::Slice(x), Shape::Slice(y)) => Some(vec![(x, y)]),
                        (Shape::Pattern(x, p), Shape::Pattern(y, q)) if p == q => {
                            Some(vec![(x, y)])
                        }
                        _ => None,
                    };
                    match children {
                        Some(c) => stack.extend(c),
                        None => return false,
                    }
                }
                (Known::Unbound, Known::Unbound) => {}
                _ => return false,
            }
        }
        true
    }

    /// [`Self::holds_reference`], or with `deep` any region: one of a
    /// reference, an aggregate's or item's arguments or a function type
    /// (its binders' included).
    fn holds(&mut self, t: T, types: &Types, deep: bool) -> bool {
        if self.resolved.len() < self.shapes.len() {
            self.resolved.resize(self.shapes.len(), UNRESOLVED);
        }
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            match self.known(t) {
                Known::Ty(ty) if deep => {
                    if types.has_regions(ty) {
                        return true;
                    }
                }
                Known::Ty(ty) => match types.kind(ty) {
                    TyKind::Reference { .. } => return true,
                    TyKind::Array { elem, .. }
                    | TyKind::Slice(elem)
                    | TyKind::Pattern { base: elem, .. } => stack.push(T::canon(elem)),
                    TyKind::Tuple(items) => {
                        stack.extend(types.list(items).iter().map(|&i| T::canon(i)))
                    }
                    _ => {}
                },
                Known::Pending(shape) => match self.shapes[shape as usize] {
                    Shape::Reference(..) => return true,
                    Shape::Array(elem, _)
                    | Shape::ArrayN(elem, _)
                    | Shape::Slice(elem)
                    | Shape::Pattern(elem, _) => stack.push(elem),
                    Shape::Tuple(start, end) => {
                        stack.extend_from_slice(&self.children[start as usize..end as usize])
                    }
                    _ if !deep => {}
                    Shape::Function { .. } => return true,
                    Shape::Adt { args, targs, .. }
                    | Shape::FnItem { args, targs, .. }
                    | Shape::Closure { args, targs, .. } => {
                        if args != List::EMPTY {
                            return true;
                        }
                        stack.extend_from_slice(&self.children[targs.0 as usize..targs.1 as usize]);
                    }
                    Shape::Pointer(_, pointee) => stack.push(pointee),
                    Shape::Opaque { args, targs, .. } => {
                        if args != List::EMPTY {
                            return true;
                        }
                        stack.extend_from_slice(&self.children[targs.0 as usize..targs.1 as usize]);
                    }
                    Shape::Dynamic { .. } => return true,
                    Shape::Var(_) | Shape::Len(_) => {}
                },
                Known::Unbound => {}
            }
        }
        false
    }

    /// Whether `t` holds an opaque type, as far as it is known, without
    /// interning it.
    pub fn holds_opaque(&mut self, t: T, types: &Types) -> bool {
        if self.resolved.len() < self.shapes.len() {
            self.resolved.resize(self.shapes.len(), UNRESOLVED);
        }
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            match self.known(t) {
                Known::Ty(ty) if types.has_opaques(ty) => return true,
                Known::Pending(shape)
                    if matches!(self.shapes[shape as usize], Shape::Opaque { .. }) =>
                {
                    return true;
                }
                Known::Pending(shape) => {
                    stack.extend((0..).map_while(|at| self.shape_child(shape, at)));
                }
                Known::Ty(_) | Known::Unbound => {}
            }
        }
        false
    }

    /// Whether `t` still holds an unbound variable, without interning it,
    /// other than a pending projection's over a bound region (its value
    /// is the coercion's, [`Self::holds_pending_projection`]) (PA20: a
    /// function item reified to a pointer that holds one opens its binder
    /// first).
    pub fn holds_unbound(&mut self, t: T, types: &Types) -> bool {
        if self.resolved.len() < self.shapes.len() {
            self.resolved.resize(self.shapes.len(), UNRESOLVED);
        }
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            match self.known(t) {
                Known::Ty(_) => {}
                Known::Unbound => {
                    if !self.pending_projection_var(t) || self.unbound_projection_free(t, types) {
                        return true;
                    }
                }
                Known::Pending(shape) => {
                    let mut at = 0;
                    while let Some(child) = self.shape_child(shape, at) {
                        stack.push(child);
                        at += 1;
                    }
                }
            }
        }
        false
    }

    /// Whether `t` holds the unbound variable of a pending projection
    /// over no bound region, without interning it (one over a fn
    /// pointer's region takes its value from the coercion, `for<'a>
    /// fn(<W<u8> as A<'a>>::Out)` keeps `for<'a> fn(&'a u8)`).
    pub fn holds_pending_projection(&mut self, t: T, types: &Types) -> bool {
        if self.resolved.len() < self.shapes.len() {
            self.resolved.resize(self.shapes.len(), UNRESOLVED);
        }
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            match self.known(t) {
                Known::Ty(_) => {}
                Known::Unbound => {
                    if self.pending_projection_var(t) && self.unbound_projection_free(t, types) {
                        return true;
                    }
                }
                Known::Pending(shape) => {
                    let mut at = 0;
                    while let Some(child) = self.shape_child(shape, at) {
                        stack.push(child);
                        at += 1;
                    }
                }
            }
        }
        false
    }

    fn known(&mut self, t: T) -> Known {
        let t = self.shallow(t);
        if let Some(ty) = t.as_canon() {
            return Known::Ty(ty);
        }
        let shape = t.0 & !LOCAL;
        match (self.shapes[shape as usize], self.resolved[shape as usize]) {
            (Shape::Var(_), _) => Known::Unbound,
            (_, UNRESOLVED) => Known::Pending(shape),
            (_, ty) => Known::Ty(ty),
        }
    }

    /// Child `at` of a local structure, in resolution order.
    fn shape_child(&self, shape: u32, at: u32) -> Option<T> {
        let range = |(start, end): (u32, u32)| {
            (at < end - start).then(|| self.children[(start + at) as usize])
        };
        match self.shapes[shape as usize] {
            Shape::Var(_) => unreachable!("unbound variables are not opened"),
            Shape::Tuple(start, end) => range((start, end)),
            Shape::Adt { targs, .. }
            | Shape::Opaque { targs, .. }
            | Shape::Closure { targs, .. }
            | Shape::Dynamic { targs, .. } => range(targs),
            Shape::FnItem { targs, sig, .. } => {
                range(targs).or_else(|| (at == targs.1 - targs.0).then_some(sig))
            }
            Shape::Len(_) => None,
            Shape::ArrayN(elem, len) => match at {
                0 => Some(elem),
                1 => Some(len),
                _ => None,
            },
            Shape::Array(inner, _)
            | Shape::Slice(inner)
            | Shape::Pattern(inner, _)
            | Shape::Pointer(_, inner)
            | Shape::Reference(_, _, inner) => (at == 0).then_some(inner),
            Shape::Function { params, result, .. } => {
                range(params).or_else(|| (at == params.1 - params.0).then_some(result))
            }
        }
    }

    /// Interns a local structure whose children are resolved.
    fn intern_shape(&mut self, shape: u32, types: &mut Types) -> TyId {
        let kind = match self.shapes[shape as usize] {
            Shape::Var(_) => unreachable!("unbound variables are not interned"),
            Shape::Tuple(start, end) => {
                let items = self.resolved_list((start, end));
                let ty = types.tuple(&items);
                self.items = items;
                return ty;
            }
            Shape::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let items = self.resolved_list(params);
                let result = self.resolved_child(result);
                let ty = types.function_abi(binders, &items, result, is_unsafe, c_abi);
                self.items = items;
                return ty;
            }
            Shape::Adt { def, args, targs } => {
                let items = self.resolved_list(targs);
                let targs = types.intern_list(&items);
                self.items = items;
                TyKind::Adt { def, args, targs }
            }
            Shape::FnItem {
                def,
                sig,
                args,
                targs,
            } => {
                let items = self.resolved_list(targs);
                let targs = types.intern_list(&items);
                self.items = items;
                TyKind::FnItem {
                    def,
                    sig: self.resolved_child(sig),
                    args,
                    targs,
                }
            }
            Shape::ArrayN(elem, len) => {
                let elem = self.resolved_child(elem);
                let len = self.resolved_child(len);
                return types.array_of(elem, len);
            }
            Shape::Len(len) => return types.as_value_term(len),
            Shape::Closure { id, args, targs } => {
                let items = self.resolved_list(targs);
                let targs = types.intern_list(&items);
                self.items = items;
                let _ = types.closure_fields(id, targs);
                TyKind::Closure { id, args, targs }
            }
            Shape::Opaque { id, args, targs } => {
                let items = self.resolved_list(targs);
                let targs = types.intern_list(&items);
                self.items = items;
                TyKind::Opaque { id, args, targs }
            }
            Shape::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let mut items = self.resolved_list(targs);
                // Its arguments sit under its own binder, which no
                // variable's value names (`&dyn A<?T>` of a source whose
                // impl `A<&'a u8> for S<'a>` decides `?T`).
                let level = types.object_level(types.list(shape));
                if level > 0 && items.iter().any(|&t| types.has_regions(t)) {
                    let children = self.local_children(targs);
                    for (item, child) in items.iter_mut().zip(children) {
                        if let Some(shifted) = self.resolve_shifted(child, level, types) {
                            *item = shifted;
                        }
                    }
                }
                let targs = types.intern_list(&items);
                self.items = items;
                TyKind::Dynamic {
                    shape,
                    args,
                    targs,
                    region,
                }
            }
            Shape::Array(elem, len) => TyKind::array(self.resolved_child(elem), len),
            Shape::Slice(elem) => TyKind::Slice(self.resolved_child(elem)),
            Shape::Pattern(base, pat) => TyKind::Pattern {
                base: self.resolved_child(base),
                pat,
            },
            Shape::Pointer(mutable, pointee) => TyKind::Pointer {
                mutable,
                pointee: self.resolved_child(pointee),
            },
            Shape::Reference(mutable, region, referent) => TyKind::Reference {
                mutable,
                region,
                referent: self.resolved_child(referent),
            },
        };
        types.intern(kind)
    }

    fn resolved_child(&mut self, t: T) -> TyId {
        match self.known(t) {
            Known::Ty(ty) => ty,
            Known::Pending(_) | Known::Unbound => unreachable!("children resolve first"),
        }
    }

    /// The resolved types of a child range, in the reusable item buffer;
    /// the caller returns the buffer to [`Infer::items`].
    fn resolved_list(&mut self, (start, end): (u32, u32)) -> Vec<TyId> {
        let mut items = std::mem::take(&mut self.items);
        items.clear();
        for at in start..end {
            let t = self.children[at as usize];
            items.push(self.resolved_child(t));
        }
        items
    }
}

#[cfg(test)]
mod tests {
    use super::super::ty::{self, TyKind, Types};
    use super::{Infer, Shape, T, VarKind};

    /// Resolution interns children first, left to right, as a recursive
    /// walk does, and a shared shape is interned once.
    #[test]
    fn resolution_order_and_sharing() {
        let mut types = Types::new();
        let mut infer = Infer::default();
        let int = infer.new_var(VarKind::Int);
        let slice = infer.shape(Shape::Slice(int));
        let pointer = infer.shape(Shape::Pointer(false, slice));
        let pair = infer.tuple(&[pointer, slice]);
        let f = infer.function(0, &[pair, int], pointer, false);
        assert!(!infer.apply_defaults());
        let base = types.len() as u32;
        let ty = infer.resolve(f, &mut types).expect("resolved");
        // [i32], *const [i32], (*const [i32], [i32]), the function.
        assert_eq!(ty, base + 3);
        assert_eq!(types.kind(base), TyKind::Slice(ty::I32));
        assert!(matches!(types.kind(base + 1), TyKind::Pointer { pointee, .. } if pointee == base));
        assert_eq!(infer.resolve(pair, &mut types), Some(base + 2));
        assert_eq!(types.len() as u32, base + 4);
    }

    /// A deep chain of local structures resolves without host recursion.
    #[test]
    fn deep_chain_resolves() {
        let mut types = Types::new();
        let mut infer = Infer::default();
        let mut t = infer.new_var(VarKind::General);
        let leaf = t;
        for _ in 0..200_000 {
            t = infer.function(0, &[t], T::canon(ty::UNIT), false);
        }
        infer
            .unify(leaf, T::canon(ty::U8), &types)
            .expect("unifies");
        assert!(!infer.apply_defaults());
        let ty = infer.resolve(t, &mut types).expect("resolved");
        assert_eq!(types.len(), 21 + 200_000);
        assert_eq!(ty as usize, types.len() - 1);
    }

    #[test]
    fn unbound_variable_does_not_resolve() {
        let mut types = Types::new();
        let mut infer = Infer::default();
        let var = infer.new_var(VarKind::General);
        let pair = infer.tuple(&[T::canon(ty::BOOL), var]);
        assert!(infer.apply_defaults());
        assert_eq!(infer.resolve(pair, &mut types), None);
    }
}
