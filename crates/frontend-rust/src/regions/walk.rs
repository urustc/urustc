//! The body walk: region types of a typed body in evaluation order and
//! the requirements its value flows create.
//!
//! An expression with a coercion target (a return or tail, an annotated
//! `let`, an argument, an assignment) is coerced where its value is
//! made: a reference target passes into block tails, groups and branches;
//! other targets are related where the coerced construct is. A reference
//! coercion between differing types (or into an annotation hole) relates
//! the types and reborrows through a fresh variable `R`: the reborrowed
//! reference's region outlives `R`, then each `&mut` deref of its place
//! up to the first shared one does, `R` outlives the target region, and
//! so does the source region again. A borrow `&place` outlives the local
//! region when the place is local storage, or the regions of the place's
//! derefs from the last up to the first shared one; static storage and
//! promoted constants add nothing. Borrow constraints, unlike relations,
//! exist only where evaluation is reachable.
//!
//! Fresh variables: a borrow's region after its operand; an unannotated
//! `let`'s free positions after its initializer; an annotation's elided
//! lifetimes when it is lowered; an item path's early arguments (or, for
//! explicit arguments, the body's universal aliases on first need); a
//! call's late-bound arguments; a join's free positions after its
//! branches. A function item's predicates are required at its path; a
//! lifetime written in a body path's arguments is the universal's alias,
//! and the aliases' equalities are required at the body's block after
//! the rest of the body. What trait selection requires of the function's
//! lifetimes (a body annotation's or a use's proof under the where
//! clauses) relates their aliases, and a generic constructor's argument
//! under a coercion target coerces to the target's argument in its
//! parameter's place, aliased, which the formal then equals.

mod alternatives;
mod annotnorm;
mod asm;
mod asyncclosure;
mod callable;
mod closure;
mod constuse;
mod copies;
mod derefcall;
mod destructure;
mod fieldnorm;
mod freshargs;
mod generated;
mod joins;
mod localwf;
mod method;
mod opening;
mod promotion;
mod range;
mod rawaddr;
mod tryop;
mod upvars;
mod userself;
mod usesig;
mod valuepath;
mod writtentypes;
pub use constuse::Premise;

use super::Rx;
use super::facts::{EpochMap, NodeFacts};
use super::graph::{self, LOCAL, Rg, STATIC};
use super::relate::Variance;
use super::rty::{self, RTy};
use crate::names::{DefKind, FxMap, NONE, Ns, node_key};
use crate::syntax::config::Configured;
use crate::syntax::{Ast, BinOp, Kind, ListId, NodeId, TyFlavor, UnOp};
use crate::types::select::{Capture, FieldSel, PatKind};
use crate::types::ty::{self, Region, TyKind};
use crate::types::{AdjustKind, Fact};
use copies::Site;

/// Where a value lives, for the constraints of a borrow of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// A temporary or local storage: the borrow is bounded locally.
    Local,
    /// Static storage (a static item, its fields and elements, or a
    /// lifetime-extended temporary of an initializer).
    Static,
    /// Static storage under an index rustc does not promote, whose value
    /// is no constant in a static's initializer either.
    StaticBase,
    /// A constant value eligible for promotion (rustc's promotable
    /// rvalues): a shared borrow of it, or a mutable one of an empty
    /// array, is `'static`. Reading static storage is constant only in a
    /// static's initializer ([`Walk::constant_use`]).
    Const,
    /// Constant storage under an index rustc does not promote (not a
    /// known in-bounds constant): a borrow of it is still promoted (a
    /// promotion candidate's projections are not validated), but its
    /// value is not constant.
    ConstBase,
    /// The referent of derefs: a range of [`Walk::derefs`] in projection
    /// order.
    Derefs(u32, u32),
    /// A part of a closure's captured binding that no capture holds whole
    /// ([`upvars::Upvars`]).
    Upvar(u32),
}

/// An evaluated expression.
#[derive(Clone, Copy, Debug)]
struct Val {
    ty: RTy,
    place: Place,
}

/// A loop or labeled block that `break` targets, by its node.
pub(super) struct Frame {
    node: u32,
    target: Option<RTy>,
    /// Without a target, the completing break values: their join (with
    /// a completing tail) is the construct's type.
    values: Vec<(NodeId, RTy)>,
    broke: bool,
    /// The completions that give the construct its value.
    done: Completed,
    /// A loop toward a reference target: its breaks' leaves and their
    /// held coercions, performed after the loop's join.
    leaves: Option<Box<LoopLeaves>>,
}

/// A loop's break leaves (node and type) and each one's held coercions.
type LoopLeaves = Vec<(NodeId, RTy, Vec<(Site, Val, bool)>)>;

/// The branches of a join that complete: their count and whether the
/// last one's value is constant.
#[derive(Default)]
struct Completed {
    count: u32,
    constant: bool,
}

impl Completed {
    fn add(&mut self, constant: bool, completes: bool) {
        if completes {
            self.count += 1;
            self.constant = constant;
        }
    }

    /// Constant when exactly one completion, a constant, assigns the
    /// value (rustc promotes a temporary assigned once).
    fn place(&self) -> Place {
        constant(self.count == 1 && self.constant)
    }
}

pub struct Walk<'r, 'a> {
    rx: &'r mut Rx<'a>,
    file: u32,
    /// Where the last search of the fact table ended ([`Walk::facts`]).
    fact_hint: std::cell::Cell<usize>,
    ast: &'a Ast,
    configured: &'a Configured,
    root: NodeId,
    ret: Option<RTy>,
    locals: EpochMap<RTy>,
    /// Bindings declared without an initializer or annotation whose type
    /// waits for their first assignment.
    deferred: Vec<u32>,
    reachable: bool,
    /// The universal aliases, once needed.
    aliases: Option<Vec<Rg>>,
    /// Type checking's annotation regions and their variables.
    annotated: FxMap<u32, Rg>,
    /// The variables of an annotation's inferred parts (`Pair<_>`): a
    /// reference coerced to one moves unless type checking reborrowed
    /// it (rustc coerces to the inference variable, reborrowing only
    /// once an earlier coercion resolved it).
    inferred: FxMap<Rg, ()>,
    /// The signatures of the closures whose bodies the walk visited, by
    /// closure id: their calls in this graph relate to the same regions.
    closure_sigs: FxMap<u32, RTy>,
    /// The environment regions of the closures a walked closure's
    /// signature names before the walk has met their expressions
    /// ([`Walk::returned_closures`]), which their values then take.
    declared: FxMap<u32, ty::List>,
    /// What the innermost generated body's `yield`s give and take.
    yields: Option<generated::Yields>,
    /// Callable bounds met by closures whose bodies the walk has yet to
    /// visit (a closure argument of the use), by closure id: the bound's
    /// signature and the use, related once the body's signature exists.
    pending_bounds: FxMap<u32, Vec<(RTy, u32)>>,
    /// The scope region and exterior of the closure body being walked
    /// ([`graph::Graph::scope`]), or `(LOCAL, NONE)`: a borrow of local
    /// storage is bounded by the scope.
    scope: (Rg, Rg),
    /// The captured bindings of the closure bodies being walked.
    upvars: upvars::Upvars,
    frames: Vec<Frame>,
    derefs: Vec<(Rg, bool)>,
    /// The value the last leaf coerced to a target had.
    leaf: Option<Val>,
    /// A reference-target join's target and the leaf coercions waiting
    /// for its leaf join.
    waiting: Option<Waiting>,
    /// The captured values' types of the closures this body creates, by
    /// closure expression, held to the body's end
    /// ([`Walk::release_captures`]).
    captured: Vec<(RTy, u32)>,
    /// The function whose body this is.
    owner: Option<u32>,
    /// Whether the next evaluated expression is extending (Reference
    /// `destructors.scope.lifetime-extension.exprs`): in a `let`
    /// initializer, an extended temporary lives to the end of the block;
    /// in a constant or static initializer, in static storage.
    extending: bool,
    /// Whether the next evaluated expression is in the place chain of an
    /// extending borrow's operand (fields, indexes, dereferences: rustc's
    /// `record_rvalue_scope`): an overloaded index there extends its
    /// base's temporary as a builtin one's root is.
    ext_place: bool,
    /// Whether an extended temporary lives in static storage (a constant
    /// or static initializer, outside its `let` statements).
    static_scope: bool,
    /// Whether a `const fn` call of constant arguments is promoted here: in
    /// an initializer up to its first branch ([`Walk::promoted_call`]).
    promotes_calls: bool,
    /// Whether the body is a static's initializer, outside its closures
    /// and inline constants: only another static's value may read a
    /// static, so only there does a promoted value (rustc's
    /// `validate_place`).
    reads_statics: bool,
    /// Whether the innermost block being walked is extending: its
    /// `super let` statements' storage and initializers extend as an
    /// enclosing `let`'s (rustc's `extended_super_lets`).
    block_ext: bool,
    /// A function-pointer target coerced around the next evaluated
    /// expression: the shape of the joins inside it.
    hint: Option<RTy>,
    /// The target an `if` whose value is coerced as a whole joins toward.
    join_target: Option<RTy>,
    /// The initializer's value node an annotated `let` coerces, which
    /// reborrows even a reference of the annotation's own region.
    let_value: u32,
    /// A generic callee's formal whose declared type is a bare type
    /// parameter: an argument coerced to it moves unless type checking
    /// reborrowed it (rustc coerces it to an inference variable, which
    /// an earlier argument may have resolved).
    moving: Option<RTy>,
    /// The last dereference of a constant reference, by node: a shared
    /// reborrow of it is a copy of the reference (rustc's
    /// `validate_rvalue` simplifies `&*r` to `r`), so constant.
    const_deref: u32,
    /// The type of the last zero-length repeat evaluated without a
    /// target: an empty aggregate whose element is a fresh copy of the
    /// operand's, related to nothing, which an unannotated binding adopts.
    fresh_empty: RTy,
    /// That repeat's node.
    fresh_node: u32,
    /// The constant use the last selected pattern's node was.
    const_pat: u32,
    /// The last body asked for, and its own value ([`Walk::const_site`]).
    own_value: (u32, u32),
    /// The use (a callee path or a method call) whose normalized
    /// signature the next [`Walk::call_with`] reads, or [`NONE`].
    sig_node: u32,
    /// The bits that select an overloaded receiver step's records apart
    /// from its call's ([`crate::types::step_key`]), or 0.
    use_step: u64,
    /// An overloaded comparison's borrowed right operand, the next
    /// [`Walk::call_with`]'s argument after the receiver.
    autoref_arg: Option<Val>,
    /// A dot call's receiver autoref, which the next
    /// [`Walk::call_with`] makes once it opened the signature.
    held_autoref: Option<method::Held>,
    /// The written type arguments of the use being read.
    written: valuepath::Written,
    /// Whether the callee has a written type argument.
    wrote: bool,
    /// Where the value being evaluated moves ([`Walk::moved_at`]).
    site: Site,
    /// Whether the call argument being evaluated has an expected type
    /// ([`Walk::expects`]).
    expected: bool,
    /// Whether the use whose type arguments are read next is a call's
    /// with an expected result.
    result_known: bool,
    /// The body's value when a call or a tuple, whose requirements the
    /// blame meets in an order of their own ([`graph::BodyValue`]).
    body_value: u32,
    /// The overloaded operator whose by-value operand passes to its
    /// method as its `Self`, uncoerced: a `&mut` operand moves (rustc's
    /// `check_overloaded_binop`), or [`NONE`].
    operand_self: u32,
    /// Per overloaded binary or index operator, by node, the fresh
    /// variables that replaced type checking's `'static` regions in its
    /// type arguments, until [`Walk::call_with`] pairs them with its
    /// operands' ([`Walk::pair_operand`]).
    operator_statics: FxMap<u32, Vec<Rg>>,
    /// An annotated `let`'s place initializer (groups peeled) that its
    /// pattern matches in place, or [`NONE`]: see [`Walk::matched_in_place`].
    in_place: u32,
    /// The type of the place matched in place before its coercion to the
    /// annotation: what the pattern matches (a `ref mut` borrows it).
    in_place_own: RTy,
    /// The bindings of the or-pattern being bound.
    alternatives: alternatives::Alternatives,
}

/// A reference-target join's target and its held leaf coercions (site,
/// value, reachability).
type Waiting = (RTy, Vec<(Site, Val, bool)>);

const NEVER: RTy = ty::NEVER;
const UNIT: RTy = ty::UNIT;

impl<'r, 'a> Walk<'r, 'a> {
    /// The walk of function `owner`'s body, or of an initializer's
    /// (`owner` `None`, no return target).
    pub fn new(
        rx: &'r mut Rx<'a>,
        file: u32,
        root: NodeId,
        ret: Option<RTy>,
        owner: Option<u32>,
    ) -> Walk<'r, 'a> {
        let k = rx.k;
        let source = &k.files[file as usize];
        let mut locals = std::mem::take(&mut rx.walk_locals);
        locals.reset();
        Walk {
            rx,
            file,
            fact_hint: Default::default(),
            ast: &source.ast,
            configured: &source.configured,
            root,
            ret,
            locals,
            deferred: Vec::new(),
            reachable: true,
            aliases: None,
            annotated: FxMap::default(),
            inferred: FxMap::default(),
            closure_sigs: FxMap::default(),
            declared: FxMap::default(),
            yields: None,
            pending_bounds: FxMap::default(),
            scope: (LOCAL, NONE),
            upvars: upvars::Upvars::default(),
            frames: Vec::new(),
            derefs: Vec::new(),
            leaf: None,
            waiting: None,
            captured: Vec::new(),
            owner,
            extending: false,
            ext_place: false,
            static_scope: false,
            promotes_calls: false,
            reads_statics: false,
            block_ext: false,
            hint: None,
            join_target: None,
            let_value: NONE,
            moving: None,
            const_deref: u32::MAX,
            fresh_empty: NONE,
            fresh_node: NONE,
            const_pat: NONE,
            own_value: (NONE, NONE),
            sig_node: NONE,
            use_step: 0,
            autoref_arg: None,
            held_autoref: None,
            written: valuepath::Written::default(),
            wrote: false,
            site: Site::at(root),
            expected: false,
            result_known: false,
            body_value: NONE,
            operand_self: NONE,
            operator_statics: FxMap::default(),
            in_place: NONE,
            in_place_own: UNIT,
            alternatives: alternatives::Alternatives::default(),
        }
    }

    /// Makes coercions to `target` moves, never reborrows (a defining
    /// body's opaque result).
    pub fn move_into(&mut self, target: RTy) {
        self.moving = Some(target);
    }

    /// The body: its root expression coerced to `target`.
    pub fn body(&mut self, root: NodeId, target: RTy) {
        if let Some(value) = self.result_node(root) {
            match self.ast.node(value).kind {
                Kind::Call { .. } | Kind::Tuple(_) if self.rx.rec.is_some() => {
                    self.body_value = value.index();
                }
                Kind::Field { .. } => self.pick_elements(value),
                _ => {}
            }
        }
        // A defining body's reference value moves into its opaque result
        // at the body (`false-static`: `{x}` of `impl Copy + 'static`
        // blames the block, not its tail; a tuple's elements still move
        // one by one).
        if self.moving == Some(target) && self.is_reference(target) {
            let v = self.eval(root, None);
            if v.ty == NEVER {
                self.reachable = false;
            }
            self.coerced(root, v, Some(target));
            return;
        }
        self.expr(root, Some(target));
    }

    /// Requires the binding requirements of the objects the closures this
    /// body creates capture, at each closure expression, after the body's
    /// other requirements (the reference blames a capture of an annotated
    /// object at its closure, over later uses and annotations of the
    /// body). A closure's own requirements stay its body's.
    pub(super) fn release_captures(&mut self) {
        for (ty, node) in std::mem::take(&mut self.captured) {
            self.rx.require_bindings(ty, node);
        }
    }

    /// An initializer's value: extending, so the temporaries it borrows
    /// in extending positions live in static storage (Reference
    /// `destructors.scope.lifetime-extension.static`).
    pub fn initializer(&mut self, root: NodeId, target: RTy, of_static: bool) {
        self.extending = true;
        self.reads_statics = of_static;
        self.static_scope = true;
        self.promotes_calls = true;
        self.expr(root, Some(target));
        self.static_scope = false;
    }

    /// A `let` initializer: extending, its extended temporaries living to
    /// the end of the block (`loans/storage-ends-...-004`: `let p =
    /// &value();`), not in static storage. A `super let`'s initializer
    /// extends only in an extending block, as the enclosing `let`'s does
    /// (rustc's `resolve_local`: `let a = { super let b = temp(); &b };`
    /// is `let a = &temp();`, `f({ super let b = temp(); &b })` is
    /// `f(&temp())`). A by-reference binding's initializer is an extending
    /// borrow's operand (rustc's `is_binding_pat`: `let ref x = *w();`).
    fn let_init(
        &mut self,
        init: NodeId,
        target: Option<RTy>,
        stmt: &crate::syntax::LetStmt,
    ) -> Val {
        let keep = stmt.super_let && self.static_scope && self.block_ext;
        let saved = std::mem::replace(&mut self.static_scope, keep);
        self.extending = !stmt.super_let || self.block_ext;
        let patterns = &self.rx.typed.patterns;
        self.ext_place = self.extending
            && (patterns.root(self.file, stmt.pat.index()))
                .is_some_and(|pat| patterns.is_binding_pat(pat));
        let v = self.eval(init, target);
        self.static_scope = saved;
        v
    }

    /// [`Walk::let_init`] of an annotated `let`: its value reborrows into
    /// a mutable reference annotation, a join's once more as a whole.
    fn annotated_init(&mut self, init: NodeId, ty: RTy, stmt: &crate::syntax::LetStmt) -> Val {
        let TyKind::Reference {
            mutable: true,
            region,
            ..
        } = self.rx.rt.kind(ty)
        else {
            return self.let_init(init, Some(ty), stmt);
        };
        let value = self.tail_leaf(init);
        let saved = std::mem::replace(&mut self.let_value, value.index());
        let v = self.let_init(init, Some(ty), stmt);
        self.let_value = saved;
        let joined = matches!(
            self.ast.node(value).kind,
            Kind::If { .. } | Kind::Match { .. } | Kind::Loop(_)
        );
        if joined
            && v.ty != NEVER
            && let Some(y) = rty::rg(region)
        {
            let r = self.var();
            self.require(r, y, init);
        }
        v
    }

    fn facts(&self, node: NodeId) -> &'a [(u64, Fact)] {
        let typed: &'a crate::types::Typed = self.rx.typed;
        let key = node_key(self.file, node.index());
        crate::types::facts::facts_near(&typed.facts, &self.fact_hint, key)
    }

    fn var(&mut self) -> Rg {
        self.rx.g.var()
    }

    /// The type and const arguments of the type checking type of `node`
    /// (a generic function item or aggregate), each region but `'static`
    /// a fresh variable: type checking's arguments are
    /// region-insensitive, and an aggregate's region arguments there are
    /// its declaration's bound placeholders, so the flows into the
    /// item's signature decide them. A path that wrote none has its
    /// `'static` ones fresh too ([`crate::types::infers_path_args`]).
    pub(super) fn fresh_targs(&mut self, node: NodeId) -> ty::List {
        let Some(ty) = super::node_type(self.rx.typed, self.file, node) else {
            return ty::List::EMPTY;
        };
        let typed = self.rx.typed;
        let (def, targs) = match typed.types.kind(ty) {
            TyKind::FnItem { def, targs, .. } | TyKind::Adt { def, targs, .. } => (def, targs),
            _ => return ty::List::EMPTY,
        };
        let named = typed.ref_of(self.file, node, crate::names::Ns::Value);
        let written = (self.facts(node).iter()).find_map(|&(_, f)| match f {
            Fact::WrittenArgs(written) => Some(written),
            _ => None,
        });
        let free = crate::types::infers_path_args(self.rx.k, self.ast.node(node).kind, named);
        self.result_known |= written.is_some();
        let inferred = if free { usize::MAX } else { 0 };
        let given = (inferred, written.unwrap_or(0));
        self.fresh_list_with(def, targs, given, &mut Vec::new())
    }

    fn require(&mut self, long: Rg, short: Rg, source: NodeId) {
        self.rx.g.require(long, short, source.index());
    }

    /// The type checking type of a node: its item parameters as the
    /// body's universals, its other free regions `'static`. (the bodies
    /// are region-insensitive, so an inferred type may carry the region
    /// of whichever value it was unified with.)
    fn node_type(&mut self, node: NodeId) -> RTy {
        match super::node_type(self.rx.typed, self.file, node) {
            Some(ty) => self.import_type(ty, &mut false),
            None => UNIT,
        }
    }

    /// Type checking type `ty` with its universals; another region is
    /// `'static` (`pending` set when one is an unresolved inference
    /// region).
    fn import_type(&mut self, ty: ty::TyId, pending: &mut bool) -> RTy {
        let typed = self.rx.typed;
        let universals = self.rx.g.universals;
        self.rx
            .rt
            .import(&typed.types, ty, &mut |r, depth| match r.as_bound() {
                Some((d, index)) if d == depth && index < universals => {
                    rty::region(graph::universal(index))
                }
                Some((d, _)) if d >= depth => Region::STATIC,
                Some(_) => r,
                None => {
                    *pending |= r != Region::STATIC;
                    Region::STATIC
                }
            })
    }

    /// A fresh copy of `pat`'s type checking type: the type of a
    /// binding declared without an initializer, before its assignments
    /// flow into it.
    fn fresh_pattern_type(&mut self, pat: NodeId) -> RTy {
        let ty = self.node_type(pat);
        let g = &mut self.rx.g;
        self.rx.rt.freshen(ty, &mut || g.var())
    }

    fn expr(&mut self, node: NodeId, target: Option<RTy>) -> RTy {
        let v = self.eval(node, target);
        if v.ty == NEVER {
            self.reachable = false;
        }
        v.ty
    }

    /// Requires the universal aliases' equalities at the body block,
    /// after every other requirement of the body (the blame search meets
    /// an argument's or a binding's requirement into an alias before
    /// the alias's own), and moves the walk's bindings into the retained
    /// records.
    pub fn retire(mut self) {
        self.release_captures();
        self.rx.rt.closure_args.clear();
        if let Some(aliases) = self.aliases.take() {
            let root = self.root;
            let start = self.rx.g.edges.len() as u32;
            for (i, a) in aliases.into_iter().enumerate() {
                let u = graph::universal(i as u32);
                self.require(u, a, root);
                self.require(a, u, root);
            }
            self.rx.g.alias_edges = (start, self.rx.g.edges.len() as u32);
        }
        if let Some(rec) = &mut self.rx.rec {
            rec.locals.extend_from_slice(&self.locals.entries);
        }
        self.locals.reset();
        self.rx.walk_locals = self.locals;
    }

    /// The retained records of `node`, when facts are retained.
    fn note(&mut self, node: NodeId) -> Option<&mut NodeFacts> {
        self.rx.rec.as_mut().map(|rec| rec.node(node.index()))
    }

    /// Records the type a coercion at `node` gives its value.
    fn note_coerced(&mut self, node: NodeId, ty: RTy) {
        if let Some(n) = self.note(node)
            && n.coerced == NONE
        {
            n.coerced = ty;
        }
    }

    /// Evaluates `node`, coerced to `target` when given, and records the
    /// value's region type for the loan check.
    fn eval(&mut self, node: NodeId, target: Option<RTy>) -> Val {
        if let Kind::Literal(_) = self.ast.node(node).kind
            && let Some(v) = self.scalar_literal(node, target)
        {
            return v;
        }
        let v = self.eval_node(node, target);
        if let Some(n) = self.note(node)
            && n.value == NONE
        {
            n.value = v.ty;
        }
        v
    }

    /// The value of number, character or `bool` literal `node`, unless its
    /// target needs a coercion. Its type has no region, so there is nothing
    /// to relate: only the walk's state and the node's record are as
    /// [`Walk::eval_node`] leaves them.
    fn scalar_literal(&mut self, node: NodeId, target: Option<RTy>) -> Option<Val> {
        let ty = super::node_type(self.rx.typed, self.file, node)?;
        if !ty::is_scalar(ty)
            || target.is_some_and(|t| t != ty)
            || self.waiting.is_some()
            || self.in_place != NONE
        {
            return None;
        }
        self.extending = false;
        self.ext_place = false;
        self.hint = None;
        self.join_target = None;
        let mut site = self.site_of(node);
        site.known |= self.expects(target);
        self.site = site;
        let v = Val {
            ty,
            place: Place::Const,
        };
        if target.is_some() {
            self.leaf = Some(v);
        }
        if let Some(n) = self.note(node) {
            n.value = ty;
            if target.is_some() && n.coerced == NONE {
                n.coerced = ty;
            }
        }
        Some(v)
    }

    fn eval_node(&mut self, node: NodeId, target: Option<RTy>) -> Val {
        let value = |ty| Val {
            ty,
            place: Place::Local,
        };
        // Only the extending children of an extending expression are
        // extending.
        let ext = std::mem::replace(&mut self.extending, false);
        let chain = std::mem::replace(&mut self.ext_place, false);
        let hint = self.hint.take();
        let join_target = self.join_target.take();
        let mut site = self.site_of(node);
        site.known |= self.expects(target);
        self.site = site;
        match self.ast.node(node).kind {
            // An async or `gen` block is its closure's value.
            Kind::Block { flavor, .. } if flavor.is_coroutine() => {
                let v = self.closure_value(node);
                self.leaf_coerced(node, v, target)
            }
            // An inline constant is an initializer of its own.
            Kind::Block {
                stmts,
                tail,
                flavor: crate::syntax::BlockFlavor::Const,
            } => {
                let promotes = std::mem::replace(&mut self.promotes_calls, false);
                let reads = std::mem::replace(&mut self.reads_statics, false);
                let scope = std::mem::replace(&mut self.static_scope, true);
                let v = self.block(node, stmts, tail, target, (true, hint));
                self.promotes_calls = promotes;
                self.reads_statics = reads;
                self.static_scope = scope;
                v
            }
            Kind::Block { stmts, tail, .. } => self.block(node, stmts, tail, target, (ext, hint)),
            Kind::Expansion { items, tail } => self.block(node, items, tail, target, (ext, hint)),
            Kind::Group(inner) => {
                self.extending = ext;
                self.ext_place = chain;
                self.hint = hint;
                self.pass(node, inner, target)
            }
            Kind::Attributed { owned, .. } => {
                self.extending = ext;
                self.hint = hint;
                self.eval(owned, target)
            }
            Kind::If { .. } => self.if_chain(node, target, ext, (hint, join_target)),
            Kind::Match { scrutinee, arms } => {
                self.leaves_moved(node, target);
                self.match_expr(node, (scrutinee, arms), target, (ext, hint))
            }
            Kind::Loop(body) => {
                self.leaves_moved(node, target);
                self.loop_expr(node, body, target, hint)
            }
            Kind::TryBlock(block) => self.try_block(node, block, target),
            Kind::While { cond, body } => {
                self.promotes_calls = false;
                self.expr(cond, None);
                let reach = self.reachable;
                self.frames.push(Frame {
                    node: node.index(),
                    target: Some(UNIT),
                    values: Vec::new(),
                    broke: false,
                    done: Completed::default(),
                    leaves: None,
                });
                self.expr(body, None);
                self.frames.pop();
                self.reachable = reach;
                self.coerced(node, value(UNIT), target)
            }
            Kind::For { pat, iter, body } => {
                let reach = self.reachable;
                self.for_loop(node, pat, iter, body);
                self.reachable = reach;
                self.coerced(node, value(UNIT), target)
            }
            Kind::Label { body, .. } => match self.ast.node(body).kind {
                Kind::Block { stmts, tail, .. } => {
                    self.leaves_moved(node, target);
                    self.leaves_moved(body, target);
                    self.labeled_block(body, stmts, tail, target, (ext, hint))
                }
                _ => self.eval(body, target),
            },
            // A returned place leaf toward a reference result is held to
            // the body's end, never by an enclosing join toward the same
            // type.
            Kind::Return(inner) => {
                if let Some(inner) = inner {
                    let held = self.waiting.take();
                    self.expr(inner, self.ret);
                    self.waiting = held;
                }
                value(NEVER)
            }
            Kind::Break { value: inner, .. } => {
                self.break_expr(node, inner);
                value(NEVER)
            }
            Kind::Continue(_) => value(NEVER),
            Kind::Repeat { value: operand, .. } => {
                let v = self.repeat(node, operand, target);
                self.site = site;
                self.leaf_coerced(node, v, target)
            }
            _ => {
                // A place chain continues into [`Walk::value`]'s fields,
                // indexes and dereferences.
                self.ext_place = chain;
                let v = self.value(node, ext, target);
                if !self.rx.typed.copy_needs.is_empty() {
                    self.copy_needs(node, v.ty);
                }
                // An overloaded index's value is its call's reference,
                // recorded by [`Walk::value`], as is a source core's
                // overloaded dereference's.
                let index_call = matches!(
                    self.ast.node(node).kind,
                    Kind::Index { .. }
                        | Kind::Field { .. }
                        | Kind::Unary {
                            op: UnOp::Deref,
                            ..
                        }
                ) && self
                    .facts(node)
                    .iter()
                    .any(|&(_, f)| matches!(f, Fact::Method { .. }));
                if !index_call && let Some(n) = self.note(node) {
                    n.value = v.ty;
                }
                if v.ty == NEVER {
                    self.reachable = false;
                }
                self.site = site;
                self.leaf_coerced(node, v, target)
            }
        }
    }

    /// The leaves of the join at `node` meet reference `target`
    /// themselves, so a mutable one moves out of the join.
    fn leaves_moved(&mut self, node: NodeId, target: Option<RTy>) {
        let mutable = |t| matches!(self.rx.rt.kind(t), TyKind::Reference { mutable: true, .. });
        if target.is_some_and(mutable)
            && let Some(n) = self.note(node)
        {
            n.set_moved();
        }
    }

    /// A leaf value coerced to its target; inside a reference-target
    /// join's branches the coercion waits for the join (rustc numbers
    /// the leaf join's regions first).
    fn leaf_coerced(&mut self, node: NodeId, v: Val, target: Option<RTy>) -> Val {
        if let Some(t) = target {
            self.leaf = Some(v);
            let site = self.site_of(node);
            if let Some((joined, waiting)) = &mut self.waiting
                && *joined == t
                && v.ty != NEVER
            {
                waiting.push((site, v, self.reachable));
                let place = match v.place {
                    place if v.ty == t => place,
                    place => constant(self.constant_use(place)),
                };
                return Val { ty: t, place };
            }
        }
        self.coerced(node, v, target)
    }

    /// `v` coerced to `target` at `node`, when given. A constant stays
    /// constant (a reborrow of a promoted reference is promotable); a
    /// place stays itself when no coercion applies.
    fn coerced(&mut self, node: NodeId, v: Val, target: Option<RTy>) -> Val {
        match target {
            Some(target) => {
                if self.in_place(node) {
                    self.in_place_own = v.ty;
                }
                self.note_coerced(node, target);
                self.coerce(node, v, target, false);
                let place = match v.place {
                    place if v.ty == target || self.in_place(node) => place,
                    place => constant(self.constant_use(place)),
                };
                Val { ty: target, place }
            }
            None => v,
        }
    }

    /// A construct whose value is its inner expression's: a reference
    /// target passes inward; another is coerced here.
    fn pass(&mut self, node: NodeId, inner: NodeId, target: Option<RTy>) -> Val {
        let site = self.site;
        self.site = site.inner(self.ast, inner);
        match target {
            // A tuple target reaches its elements' coercions (rustc's
            // expectation through the block to `check_expr_tuple`); a raw
            // pointer target its tail's pointer coercion
            // (`embedded-region`: `&x` as `*const &'static u8`).
            Some(t)
                if self.is_reference(t)
                    || self.is_tuple(t)
                    || self.raw_coercion(inner, t)
                    || self.constructs(inner)
                    || self.array_target(inner, t)
                    || self.branch_target(inner, t) =>
            {
                self.eval(inner, target)
            }
            _ => {
                // A function-pointer target shapes the joins inside
                // (rustc's merged type starts as the expectation).
                if let Some(t) = target {
                    self.hint = self.has_function(t).then_some(t);
                }
                self.join_target = target;
                let v = self.eval(inner, None);
                self.site = site;
                self.coerced(node, v, target)
            }
        }
    }

    /// Whether target `t` reaches the values `inner` branches or breaks
    /// with: a pointer's an `if`'s too, an array's or a nominal type's
    /// only a `match`'s or a loop's.
    fn branch_target(&self, inner: NodeId, t: RTy) -> bool {
        let pointer = match self.rx.rt.kind(t) {
            TyKind::Pointer { .. } | TyKind::Function { .. } => true,
            TyKind::Array { .. } | TyKind::ArrayN { .. } | TyKind::Adt { .. } => false,
            _ => return false,
        };
        match self.ast.node(self.peeled(inner)).kind {
            Kind::Match { .. } | Kind::Loop(_) => true,
            Kind::If { .. } => pointer,
            _ => false,
        }
    }

    /// Whether array target `t` reaches array or repeat expression
    /// `inner`'s elements ([`Walk::operand_hint`]: `f(&([&a; 2]))`).
    fn array_target(&self, inner: NodeId, t: RTy) -> bool {
        matches!(self.rx.rt.kind(t), TyKind::Array { .. }) && self.array_literal(inner)
    }

    /// Whether `node`'s value is a reference, or a raw pointer type
    /// checking converted (unsizing or weakening), that coerces to raw
    /// pointer type `target`.
    fn raw_coercion(&self, node: NodeId, target: RTy) -> bool {
        let typed = self.rx.typed;
        let converted = || {
            self.facts(node).iter().any(|&(_, f)| {
                matches!(
                    f,
                    Fact::Adjust {
                        kind: AdjustKind::RawPointer,
                        ..
                    }
                )
            })
        };
        matches!(self.rx.rt.kind(target), TyKind::Pointer { .. })
            && super::node_type(typed, self.file, node).is_some_and(|t| match typed.types.kind(t) {
                TyKind::Reference { .. } => true,
                TyKind::Pointer { .. } => converted(),
                _ => false,
            })
    }

    fn is_tuple(&self, ty: RTy) -> bool {
        matches!(self.rx.rt.kind(ty), TyKind::Tuple(list) if list != ty::List::EMPTY)
    }

    fn is_reference(&self, ty: RTy) -> bool {
        matches!(self.rx.rt.kind(ty), TyKind::Reference { .. })
    }

    /// Whether `ty` holds a function pointer.
    fn has_function(&self, ty: RTy) -> bool {
        let rt = &self.rx.rt;
        match rt.kind(ty) {
            TyKind::Function { .. } => true,
            TyKind::Tuple(items) => rt.list(items).iter().any(|&t| self.has_function(t)),
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => self.has_function(elem),
            TyKind::Pointer { pointee: inner, .. }
            | TyKind::Reference {
                referent: inner, ..
            } => self.has_function(inner),
            _ => false,
        }
    }

    /// A block: its statements, then its tail (extending when the block
    /// is). Its value is a temporary, constant when the tail's is (the
    /// statements still run: promotion keeps their evaluation).
    fn block(
        &mut self,
        node: NodeId,
        stmts: ListId,
        tail: Option<NodeId>,
        target: Option<RTy>,
        (ext, hint): (bool, Option<RTy>),
    ) -> Val {
        let start = self.reachable;
        let site = self.site;
        let outer = std::mem::replace(&mut self.block_ext, ext);
        for &raw in self.ast.list(stmts) {
            self.stmt(NodeId::from_index(raw));
        }
        self.block_ext = outer;
        self.site = site;
        let v = match tail {
            Some(tail) => {
                self.extending = ext;
                self.hint = hint.filter(|_| target.is_none());
                self.pass(node, tail, target)
            }
            None => {
                let ty = if start && !self.reachable {
                    NEVER
                } else {
                    UNIT
                };
                let unit = Val {
                    ty,
                    place: Place::Const,
                };
                self.coerced(node, unit, target)
            }
        };
        Val {
            ty: v.ty,
            place: constant(self.constant_use(v.place)),
        }
    }

    /// A labeled block: its value comes from its tail or its breaks,
    /// constant when exactly one of them completes, with a constant.
    /// A loop: its value comes from its breaks. Toward a reference
    /// target the breaks' coercions wait for the loop's join (see
    /// `loop_join`).
    fn stmt(&mut self, node: NodeId) {
        match self.ast.node(node).kind {
            Kind::Let(id) => self.let_stmt(node, *self.ast.let_stmt(id)),
            Kind::Statement { expr, .. } => {
                if crate::names::walk::active(self.ast, self.configured, expr).is_some() {
                    self.expr(expr, None);
                }
            }
            Kind::Item(_) | Kind::EmptyStatement => {}
            Kind::Attributed { owned, .. } => {
                if !crate::names::walk::is_disabled(self.configured, node) {
                    self.stmt(owned);
                }
            }
            Kind::Expansion { items, tail } => {
                for &raw in self.ast.list(items) {
                    self.stmt(NodeId::from_index(raw));
                }
                if let Some(tail) = tail {
                    self.expr(tail, None);
                }
            }
            _ => {
                self.expr(node, None);
            }
        }
    }

    fn let_stmt(&mut self, node: NodeId, stmt: crate::syntax::LetStmt) {
        // An extending block's `super let` lives as long as the enclosing
        // `let`'s bindings (BodyIR's storage of the binding).
        if stmt.super_let
            && self.block_ext
            && let Some(n) = self.note(node)
        {
            n.set_extended(true);
        }
        self.local_needs(stmt.pat);
        let mut place = Place::Local;
        let mut own = None;
        let ty = match stmt.ty {
            Some(ty_node) => {
                let template = self.annotation(ty_node, 0);
                let hole = self.rx.rt.has_hole(template);
                if !hole {
                    self.rx.require_wf(template, ty_node.index());
                }
                let saved = self.in_place;
                self.in_place = self.matched_in_place(stmt.pat, stmt.init);
                let ty = match stmt.init {
                    Some(init) if hole => {
                        let v = self.let_init(init, None, &stmt);
                        if v.ty == NEVER {
                            self.reachable = false;
                            template
                        } else {
                            let filled = self.fill_holes(template, v.ty);
                            self.rx.require_wf(filled, ty_node.index());
                            self.note_coerced(init, filled);
                            self.coerce(init, v, filled, true);
                            if v.place == Place::Const || self.in_place(init) {
                                place = v.place;
                            }
                            if self.in_place(init) {
                                own = Some(v.ty);
                            }
                            filled
                        }
                    }
                    Some(init) => {
                        self.in_place_own = template;
                        let v = self.annotated_init(init, template, &stmt);
                        if v.ty == NEVER {
                            self.reachable = false;
                        }
                        place = v.place;
                        if self.in_place != NONE && !self.constant_use(v.place) {
                            own = Some(self.in_place_own);
                        }
                        template
                    }
                    // The holes of a declaration take the binding's
                    // type, fresh, as an initializer's would.
                    None if hole => {
                        let fresh = self.fresh_pattern_type(stmt.pat);
                        let g = &mut self.rx.g;
                        let source = self.rx.rt.instantiate_all(fresh, &mut || g.var());
                        let filled = self.rx.rt.fill(template, source);
                        self.rx.require_wf(filled, ty_node.index());
                        filled
                    }
                    None => template,
                };
                self.in_place = saved;
                ty
            }
            None => match stmt.init {
                Some(init) => {
                    let v = self.let_init(init, None, &stmt);
                    // A place initializer binds in place (`let ref y =
                    // *x` borrows `*x`, `let ref y = S` the static), a
                    // constant one is promoted; any other value is a
                    // temporary.
                    place = v.place;
                    if v.ty == NEVER {
                        self.reachable = false;
                        NEVER
                    } else if self.adopts_empty(init, v)
                        || self.built_aggregate(init) && self.takes_whole(stmt.pat)
                        || self.shares_type(Some(stmt.pat), init, v.ty)
                    {
                        v.ty
                    } else {
                        let (fresh, at) = self.let_copy(stmt.pat, init, v.ty);
                        self.relate_binding(v.ty, fresh, at);
                        // A closure binding's environment regions equal its
                        // value's (invariant): later uses name them. An
                        // async closure's calls give many futures.
                        if let TyKind::Closure { id, args, .. } = self.rx.rt.kind(fresh)
                            && !self.rx.typed.types.closures[id as usize].is_call_future()
                        {
                            self.rx.rt.closure_args.insert(id, args);
                        }
                        // A copied reference holds its referent as the
                        // value's did.
                        if !self.is_reference(fresh) {
                            self.rx.require_wf(fresh, init.index());
                        }
                        self.note_coerced(init, fresh);
                        if fresh != v.ty
                            && let Some(n) = self.note(init)
                        {
                            n.set_relate();
                        }
                        if self.is_place_expr(init) {
                            own = Some(v.ty);
                        }
                        fresh
                    }
                }
                // A direct binding takes its type, by the value rules,
                // from its first assignment.
                None => match self.direct_binding(stmt.pat) {
                    Some(def) => {
                        self.deferred.push(def);
                        return;
                    }
                    None => self.fresh_pattern_type(stmt.pat),
                },
            },
        };
        // A constant initializer whose value needs dropping or whose base
        // has interior mutability is a temporary, as a borrow's operand is
        // ([`Walk::borrow`]): its `ref` bindings are not promoted (`let
        // ref a = G(1);` with `G: Drop`).
        if let Some(init) = stmt.init
            && matches!(place, Place::Const | Place::ConstBase)
        {
            let pa9 = self.rx.typed.node_types[self.file as usize][init.index() as usize];
            if pa9 != crate::names::NONE && self.rx.typed.layouts.get(pa9).needs_drop()
                || self.interior_base(init)
            {
                place = Place::Local;
            }
        }
        self.bind_own(stmt.pat, ty, own.unwrap_or(ty), place);
        if let Some(els) = stmt.els {
            self.promotes_calls = false;
            let reach = self.reachable;
            self.expr(els, None);
            self.reachable = reach;
        }
    }

    /// Binds a syntax pattern's bindings to the parts of `ty`, a value at
    /// `place`, through pattern checking's selected pattern.
    pub fn bind(&mut self, pat: NodeId, ty: RTy, place: Place) {
        self.bind_own(pat, ty, ty, place);
    }

    /// [`Walk::bind`] where the matched value's own type `own` is not
    /// `ty`: a `let` binds its initializer's fresh type, but a pattern
    /// matching a place initializer dereferences the place itself
    /// (rustc's MIR matches a place without copying it), so a reference
    /// the pattern dereferences gives its own region to the borrows of
    /// the bindings beneath it, and a `ref mut` binding's referent is the
    /// place's own type (`y = &mut place`: `let ref mut y = *z` with `z:
    /// &mut &'static u8` cannot return `&mut &'a u8`, as rustc rejects).
    fn bind_own(&mut self, pat: NodeId, ty: RTy, own: RTy, place: Place) {
        if let Some(root) = self.rx.typed.patterns.root(self.file, pat.index()) {
            return self.bind_pat(root, ty, own, place);
        }
        if let Some(def) = self.direct_binding(pat) {
            self.locals.insert(def, ty);
        }
    }

    /// The leaf of an annotated `let`'s place initializer that its pattern
    /// matches in place, or [`NONE`]: a pattern other than a by-value
    /// binding or a wildcard (`ref y`, `y @ _`, `&_`) matches the place
    /// without moving it, so a reference coercion of it reborrows without
    /// bounding the reborrow by the place, and `ref` bindings borrow the
    /// place itself (the course reference; rustc does not coerce for an
    /// explicit `ref` binding, `check_decl_initializer`). A wildcard
    /// discards the coerced value: `let _: &mut T = x` keeps its reborrow's
    /// `x:R` (`binders/invariant-shared`). The pattern matches the place's
    /// own type ([`Walk::bind_own`]): a deref takes the place's region
    /// (`let &ref y: &u8 = *z`, the reference's) and a `ref mut` borrows
    /// the place at its type.
    fn matched_in_place(&self, pat: NodeId, init: Option<NodeId>) -> u32 {
        let Some(mut init) = init.filter(|&init| self.is_place_expr(init)) else {
            return NONE;
        };
        if self.takes_whole(pat) {
            return NONE;
        }
        while let Kind::Group(inner) = self.ast.node(init).kind {
            init = inner;
        }
        init.index()
    }

    /// Whether `pat` binds or discards its value whole: a by-value binding
    /// or a wildcard.
    fn takes_whole(&self, pat: NodeId) -> bool {
        let patterns = &self.rx.typed.patterns;
        match patterns.root(self.file, pat.index()) {
            Some(root) => matches!(
                patterns.pats[root as usize].kind,
                PatKind::Wildcard
                    | PatKind::Bind {
                        capture: Capture::Value,
                        sub: NONE,
                        ..
                    }
            ),
            None => {
                let pat = self.peeled(pat);
                self.direct_binding(pat).is_some()
                    || matches!(self.ast.node(pat).kind, Kind::Wildcard)
            }
        }
    }

    /// Whether `node` (groups peeled) is the place initializer matched in
    /// place.
    fn in_place(&self, mut node: NodeId) -> bool {
        if self.in_place == NONE {
            return false;
        }
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        node.index() == self.in_place
    }

    /// Whether `node` is a place expression: a binding, a static, or a
    /// field, index or dereference projection.
    fn is_place_expr(&self, node: NodeId) -> bool {
        match self.ast.node(node).kind {
            Kind::Name | Kind::Path { .. } => {
                self.rx.typed.value_ref(self.file, node).is_some_and(|def| {
                    matches!(
                        self.rx.k.defs[def as usize].kind,
                        DefKind::Local | DefKind::Parameter | DefKind::Static
                    )
                })
            }
            Kind::Field { .. }
            | Kind::Index { .. }
            | Kind::Unary {
                op: UnOp::Deref, ..
            } => true,
            Kind::Group(inner) => self.is_place_expr(inner),
            _ => false,
        }
    }

    /// The binding a direct binding pattern (one without a selected
    /// pattern) declares.
    fn direct_binding(&self, pat: NodeId) -> Option<u32> {
        if self
            .rx
            .typed
            .patterns
            .root(self.file, pat.index())
            .is_some()
        {
            return None;
        }
        let mut node = pat;
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        self.facts(node).iter().find_map(|&(_, f)| match f {
            Fact::Binding(def) => Some(def),
            _ => None,
        })
    }

    /// The deferred binding a place expression names, removed from the
    /// deferred list.
    fn take_deferred(&mut self, node: NodeId) -> Option<u32> {
        let mut node = node;
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        let def = self.rx.typed.value_ref(self.file, node)?;
        let at = self.deferred.iter().position(|&d| d == def)?;
        Some(self.deferred.swap_remove(at))
    }

    /// The first assignment of a deferred binding: its value's type,
    /// fresh and related as an unannotated initializer's.
    fn assign_deferred(&mut self, def: u32, left: NodeId, right: NodeId) {
        let v = self.eval(right, None);
        let ty = if v.ty == NEVER {
            self.reachable = false;
            self.node_type(left)
        } else if self.adopts_empty(right, v) || self.shares_type(None, right, v.ty) {
            v.ty
        } else {
            // The view gives a deferred reference no region of its own.
            let fresh = match self.is_reference(v.ty) && self.rx.rec.is_some() {
                true => self.copied(v.ty),
                false => self.copied_part(v.ty),
            };
            let at = self.moved_at(right, v.ty);
            self.relate_binding(v.ty, fresh, at);
            if !self.is_reference(fresh) {
                self.rx.require_wf(fresh, right.index());
            }
            self.note_coerced(right, fresh);
            if fresh != v.ty
                && let Some(n) = self.note(right)
            {
                n.set_relate();
            }
            fresh
        };
        self.locals.insert(def, ty);
        self.eval(left, None);
    }

    /// Binds selected pattern `pat` to the parts of `ty` (the bindings'
    /// types) whose matched value has type `own` ([`Walk::bind_own`]).
    fn bind_pat(&mut self, pat: u32, ty: RTy, own: RTy, place: Place) {
        let typed: &'a crate::types::Typed = self.rx.typed;
        let p = typed.patterns.pats[pat as usize];
        self.pattern_const(p.node);
        match p.kind {
            PatKind::Wildcard | PatKind::Range(_) | PatKind::Text(_) => {}
            PatKind::Bind {
                def, capture, sub, ..
            } => {
                let mutable = capture == Capture::RefMut;
                let shared = self.alternatives.depth > 0;
                let local = match capture {
                    Capture::Value if shared => self.shared_value(def, ty, p.node),
                    Capture::Value => ty,
                    Capture::Ref | Capture::RefMut
                        if shared
                            && let Some(first) = self.shared_borrow(def, mutable, (ty, own)) =>
                    {
                        let place = self.borrowed(place, mutable, ty);
                        self.shared_region(p.node, first, place)
                    }
                    Capture::Ref | Capture::RefMut => {
                        let constant = matches!(place, Place::Const | Place::ConstBase);
                        let place = self.borrowed(place, mutable, ty);
                        let r = self.borrow_region(NodeId::from_index(p.node), place);
                        if let Some(n) = self.note(NodeId::from_index(p.node)) {
                            n.borrow = r;
                            n.set_const_ref(matches!(place, Place::Const | Place::ConstBase));
                        }
                        // A `ref mut` borrows the matched place itself, so
                        // its referent is the place's own type (invariant:
                        // rustc's `y = &mut place`); a shared `ref` may take
                        // the binding's copy, a supertype.
                        let referent = match capture {
                            Capture::RefMut if !constant => own,
                            _ => ty,
                        };
                        let local = self.rx.rt.t.intern(TyKind::Reference {
                            mutable,
                            region: rty::region(r),
                            referent,
                        });
                        if self.reachable {
                            self.rx.require_known_wf(local, p.node);
                        }
                        match shared {
                            true => self.shared_local(def, local, p.node),
                            false => local,
                        }
                    }
                };
                self.locals.insert(def, local);
                if sub != NONE {
                    self.bind_pat(sub, ty, own, place);
                }
            }
            PatKind::Deref { pat: inner, .. } => {
                if let TyKind::Reference {
                    mutable,
                    region,
                    referent,
                } = self.rx.rt.kind(ty)
                {
                    let own = match self.rx.rt.kind(own) {
                        TyKind::Reference { referent: o, .. } if own != ty => o,
                        _ => referent,
                    };
                    let place = self.deref_place(place, region, mutable);
                    self.bind_pat(inner, referent, own, place);
                }
            }
            PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                let written = self.written_pattern(NodeId::from_index(p.node), own);
                let ty = written.unwrap_or(ty);
                let args = self.adt_region_args(ty);
                let own_args = match own == ty {
                    true => Vec::new(),
                    false => self.adt_region_args(own),
                };
                for at in first..end {
                    let f = typed.patterns.fields[at as usize];
                    let node = NodeId::from_index(p.node);
                    let part = self.part(node, ty, f.sel, &args);
                    let own_part = match own == ty {
                        true => part,
                        false => self.part(node, own, f.sel, &own_args),
                    };
                    let index = match f.sel {
                        FieldSel::Tuple(at) | FieldSel::Nominal(at) => Some(at),
                        _ => None,
                    };
                    let place = self.field_place(place, ty, index);
                    self.bind_pat(f.pat, part, own_part, place);
                }
            }
            PatKind::Or { first, end } => self.bind_alternatives(first..end, ty, own, place),
        }
    }

    /// The bindings of selected pattern `pat` (an or-pattern's through its
    /// first alternative's): each definition, binding node, bound type
    /// and whether it captures by reference.
    fn pattern_defs(&self, pat: u32, out: &mut Vec<(u32, u32, RTy, bool)>) {
        let patterns = &self.rx.typed.patterns;
        let mut stack = vec![pat];
        while let Some(pat) = stack.pop() {
            let p = patterns.pats[pat as usize];
            match p.kind {
                PatKind::Bind {
                    def, sub, capture, ..
                } => {
                    if let Some(&ty) = self.locals.get(&def) {
                        out.push((def, p.node, ty, capture != Capture::Value));
                    }
                    if sub != NONE {
                        stack.push(sub);
                    }
                }
                PatKind::Deref { pat, .. } => stack.push(pat),
                PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                    stack.extend((first..end).map(|at| patterns.fields[at as usize].pat))
                }
                PatKind::Or { first, end } if first < end => {
                    stack.push(patterns.alts[first as usize])
                }
                _ => {}
            }
        }
    }

    /// The region arguments of aggregate `ty` (none for another type).
    fn adt_region_args(&mut self, ty: RTy) -> Vec<Rg> {
        match self.rx.rt.kind(ty) {
            TyKind::Adt { args, .. } => self.rx.region_args(args),
            _ => Vec::new(),
        }
    }

    /// The part of `ty` a pattern field of pattern `node` selects.
    fn part(&mut self, node: NodeId, ty: RTy, sel: FieldSel, args: &[Rg]) -> RTy {
        let elem = match self.rx.rt.kind(ty) {
            TyKind::Array { elem, .. } | TyKind::Slice(elem) => elem,
            _ => UNIT,
        };
        match sel {
            FieldSel::Tuple(i) => match self.rx.rt.kind(ty) {
                TyKind::Tuple(items) => self
                    .rx
                    .rt
                    .list(items)
                    .get(i as usize)
                    .copied()
                    .unwrap_or(UNIT),
                _ => UNIT,
            },
            FieldSel::Nominal(field) => {
                let targs = self.targs_of(ty);
                self.field_at(node, field, args, targs)
            }
            FieldSel::Index(_) | FieldSel::FromEnd(..) => elem,
            FieldSel::Subarray(lo, hi) => self.rx.rt.t.intern(TyKind::Array {
                elem,
                len_lo: hi - lo,
                len_hi: 0,
            }),
            FieldSel::Subslice(..) => self.rx.rt.t.intern(TyKind::Slice(elem)),
        }
    }

    /// A field's type under aggregate arguments `args` and type
    /// arguments `targs`.
    fn field_type(&mut self, field_ty: ty::TyId, args: &[Rg], targs: ty::List) -> RTy {
        let typed = self.rx.typed;
        let template = self.rx.rt.import_same(&typed.types, field_ty);
        self.rx.rt.substitute_all(template, args, targs)
    }

    /// The type arguments of an aggregate region type.
    fn targs_of(&self, ty: RTy) -> ty::List {
        match self.rx.rt.kind(ty) {
            TyKind::Adt { targs, .. } => targs,
            _ => ty::List::EMPTY,
        }
    }

    /// The field or element `index` of `ty` at field expression `node`.
    fn select(&mut self, node: NodeId, ty: RTy, index: Option<u32>) -> RTy {
        let Some(index) = index else {
            return UNIT;
        };
        match self.rx.rt.kind(ty) {
            TyKind::Tuple(items) => self
                .rx
                .rt
                .list(items)
                .get(index as usize)
                .copied()
                .unwrap_or(UNIT),
            TyKind::Adt { args, targs, .. } => {
                let args = self.rx.region_args(args);
                self.field_at(node, index, &args, targs)
            }
            _ => UNIT,
        }
    }

    /// The storage a borrow of a `ty` value at `place` refers to: a
    /// mutable borrow promotes only an empty array (rustc's
    /// `validate_ref`), so another constant is a temporary.
    fn borrowed(&self, place: Place, mutable: bool, ty: RTy) -> Place {
        let empty = matches!(
            self.rx.rt.kind(ty),
            TyKind::Array {
                len_lo: 0,
                len_hi: 0,
                ..
            }
        );
        match place {
            Place::Const if mutable && !empty => Place::Local,
            Place::ConstBase if mutable => Place::Local,
            place => place,
        }
    }

    /// A fresh borrow region of `place` with the constraints of its
    /// storage.
    fn borrow_region(&mut self, node: NodeId, place: Place) -> Rg {
        let r = self.var();
        self.constrain_borrow(r, node, place);
        r
    }

    /// The constraints of borrow region `r`'s storage at `place`.
    fn constrain_borrow(&mut self, r: Rg, node: NodeId, place: Place) {
        if !self.reachable {
            return;
        }
        match self.whole_place(place) {
            Place::Local => self.require(self.scope.0, r, node),
            Place::Static
            | Place::StaticBase
            | Place::Const
            | Place::ConstBase
            | Place::Upvar(_) => {}
            Place::Derefs(lo, hi) => {
                for at in (lo..hi).rev() {
                    let (x, mutable) = self.derefs[at as usize];
                    self.require(x, r, node);
                    if !mutable {
                        break;
                    }
                }
            }
        }
    }

    /// Whether a reference coerced at `node` to `target`, of region `y`,
    /// moves: the target is a bare type parameter's formal or an
    /// annotation's inferred part, and type checking did not reborrow it
    /// (the variable was unresolved).
    fn moves(&self, node: NodeId, target: RTy, y: Region) -> bool {
        (self.moving == Some(target) || rty::rg(y).is_some_and(|y| self.inferred.contains_key(&y)))
            && !self
                .facts(node)
                .iter()
                .any(|&(_, f)| matches!(f, Fact::Reborrow { .. }))
    }

    /// A reference coercion's view of `v` at `node`: the reference the
    /// source's first dereferences reach, at their place, when type
    /// checking counts more than one (a deref coercion: `&'a &'b &str` as
    /// `&&str` reborrows `**v` through the view `&'b &str` at `*v`); else
    /// `v` itself.
    fn coercion_view(&mut self, node: NodeId, v: Val) -> Val {
        let facts = self.facts(self.coerced_at(node));
        let derefs = facts.iter().find_map(|&(_, f)| match f {
            Fact::Reborrow { derefs, .. } => Some(derefs),
            _ => None,
        });
        // Overloaded `Deref` steps first: their dereferences start at
        // the last step's reference.
        let mut view = self.coercion_steps(node, v);
        for _ in 1..derefs.unwrap_or(1) {
            let TyKind::Reference {
                mutable,
                region,
                referent,
            } = self.rx.rt.kind(view.ty)
            else {
                break;
            };
            view = Val {
                ty: referent,
                place: self.deref_place(view.place, region, mutable),
            };
        }
        view
    }

    /// Whether the value of `node`, at `place`, reborrows into a mutable
    /// reference target of its own region: an annotated `let`'s, a cast's
    /// written type, an element of a tuple that names a type parameter and
    /// any its place keeps.
    fn reborrows_whole(&self, node: NodeId, place: Place) -> bool {
        self.let_value == node.index()
            || matches!(self.ast.node(node).kind, Kind::Cast { .. })
            || self.keeps_value(node, place)
    }

    /// Coerces `v` to `target` at `node`.
    fn coerce(&mut self, node: NodeId, v: Val, target: RTy, hole: bool) {
        let actual = v.ty;
        if actual == NEVER {
            return;
        }
        let source = node.index();
        let view = self.coercion_view(node, v);
        match (self.rx.rt.kind(view.ty), self.rx.rt.kind(target)) {
            (
                TyKind::Reference {
                    mutable,
                    region: x,
                    referent: a,
                },
                TyKind::Reference {
                    mutable: m,
                    region: y,
                    referent: b,
                },
            ) if (mutable == m || mutable && !m)
                && (actual != target || hole || mutable && self.reborrows_whole(node, v.place))
                && !self.moves(node, target, y) =>
            {
                // `&mut T` as `&U` relates its shared view.
                let shared = match mutable == m {
                    true => view.ty,
                    false => self.rx.rt.t.intern(TyKind::Reference {
                        mutable: false,
                        region: x,
                        referent: a,
                    }),
                };
                let before = self.rx.g.edges.len();
                let at = self.site_of(node).unsized_at();
                self.rx.relate_coerced(shared, target, source, at);
                self.callable_unsize(shared, target, at.object);
                self.object_needs(node, shared, target);
                let place = self.deref_place(view.place, x, mutable);
                // A place matched in place is not read (see
                // `matched_in_place`): its reborrow has no storage bound.
                let r = match self.in_place(node) {
                    true => self.var(),
                    false => self.borrow_region(node, place),
                };
                if let Some(n) = self.note(node)
                    && n.reborrow == NONE
                {
                    n.reborrow = r;
                }
                if let (Some(x), Some(y)) = (rty::rg(x), rty::rg(y)) {
                    self.require(r, y, node);
                    self.require(x, y, node);
                    self.rx.g.weaken(before, x, y);
                }
                // Type checking's selection records a struct unsizing
                // over a projected tail (`projected-marker-change`).
                let selected = self
                    .facts(node)
                    .iter()
                    .any(|&(_, f)| matches!(f, Fact::Reborrow { unsize: true, .. }));
                if selected || self.unsizes(a, b) {
                    self.rx.require_wf(target, source);
                }
            }
            // A mutable reference coerced to a raw pointer is reborrowed
            // (the raw reborrow) under a fresh region the pointer does
            // not keep (`pointer-coercions/reborrow`).
            (
                TyKind::Reference {
                    mutable: true,
                    region: x,
                    ..
                },
                TyKind::Pointer { .. },
            ) if view.ty == actual => {
                let at = self.site_of(node).unsized_at();
                self.rx.relate_coerced(actual, target, source, at);
                self.object_needs(node, actual, target);
                let place = self.deref_place(view.place, x, true);
                let r = self.borrow_region(node, place);
                if let Some(n) = self.note(node)
                    && n.reborrow == NONE
                {
                    n.reborrow = r;
                }
            }
            (TyKind::Reference { mutable: true, .. }, _) if actual == target => {
                if let Some(n) = self.note(node) {
                    n.set_moved();
                }
            }
            _ if actual != target => {
                // A nominal argument passes as it is: its call relates it.
                let passed = self.site_of(node).argument
                    && matches!(self.rx.rt.kind(actual), TyKind::Adt { .. });
                if !passed && let Some(n) = self.note(node) {
                    n.set_relate();
                }
                // A closure reifies as a pointer of its own signature.
                if let (TyKind::Closure { id, .. }, TyKind::Function { .. }) =
                    (self.rx.rt.kind(actual), self.rx.rt.kind(target))
                    && let Some(&sig) = self.closure_sigs.get(&id)
                {
                    self.rx.universe += 1;
                    self.rx.relate(sig, target, Variance::Co, source);
                }
                let at = self.moved_at(node, actual);
                let from = self.rx.g.edges.len();
                self.rx.relate_value_coerced(actual, target, at.index());
                self.moves_from(from, node, at);
                let at = self.site_of(node).unsized_at();
                self.callable_unsize(actual, target, at.object);
                self.object_needs(node, actual, target);
            }
            _ => {}
        }
    }

    /// Whether referent `a` unsizes to `b`: an array to a slice, directly
    /// or as the tails of a struct (the rule; `factory-slice-context`).
    fn unsizes(&self, mut a: RTy, mut b: RTy) -> bool {
        let typed = self.rx.typed;
        loop {
            match (self.rx.rt.kind(a), self.rx.rt.kind(b)) {
                (TyKind::Array { .. } | TyKind::ArrayN { .. }, TyKind::Slice(_)) => return true,
                (
                    TyKind::Adt { def, targs: x, .. },
                    TyKind::Adt {
                        def: d, targs: y, ..
                    },
                ) if def == d && x != y => {
                    let Some(at) = typed.adts.tail_param(&typed.types, def) else {
                        return false;
                    };
                    let (x, y) = (self.rx.rt.list(x), self.rx.rt.list(y));
                    match (x.get(at as usize), y.get(at as usize)) {
                        (Some(&p), Some(&q)) => (a, b) = (p, q),
                        _ => return false,
                    }
                }
                _ => return false,
            }
        }
    }

    /// A value expression: its type and place; `ext` when it is
    /// extending. A tuple or array coerces its elements to `target`'s.
    fn value(&mut self, node: NodeId, ext: bool, target: Option<RTy>) -> Val {
        let chain = std::mem::replace(&mut self.ext_place, false);
        let local = |ty| Val {
            ty,
            place: Place::Local,
        };
        match self.ast.node(node).kind {
            Kind::Literal(_) => Val {
                ty: self.node_type(node),
                place: Place::Const,
            },
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. } => self.path(node),
            Kind::Unary { op, operand } => match op {
                // A source core's overloaded one.
                UnOp::Deref if self.overloaded_deref(node) => {
                    self.ext_place = chain;
                    self.deref_call(node, operand, chain)
                }
                UnOp::Deref => {
                    self.ext_place = chain;
                    let v = self.eval(operand, None);
                    match self.rx.rt.kind(v.ty) {
                        TyKind::Reference {
                            mutable,
                            region,
                            referent,
                        } => {
                            if self.constant_use(v.place) {
                                self.const_deref = node.index();
                            }
                            Val {
                                ty: referent,
                                place: self.deref_place(v.place, region, mutable),
                            }
                        }
                        // A raw pointer's pointee has the pointer's
                        // regions; a borrow through it is unconstrained
                        // (rustc's reborrow walk stops at a raw
                        // dereference): `*p = &b` for `p: *mut &u8`.
                        TyKind::Pointer { pointee, .. } => {
                            let start = self.derefs.len() as u32;
                            Val {
                                ty: pointee,
                                place: Place::Derefs(start, start),
                            }
                        }
                        _ => match self.boxed_value(v) {
                            Some(pointee) => pointee,
                            None => local(self.node_type(node)),
                        },
                    }
                }
                // A borrow in an extending place chain extends too (`&*&make().0`).
                UnOp::Borrow | UnOp::BorrowMut => {
                    let hint = self.operand_hint(operand, target);
                    self.borrow(node, (operand, hint), op, ext || chain)
                }
                UnOp::RawConst | UnOp::RawMut => {
                    self.raw_borrow(node, operand, op == UnOp::RawMut, ext || chain)
                }
                // An overloaded one is a method call of its operand.
                UnOp::Negate | UnOp::Not
                    if self
                        .facts(node)
                        .iter()
                        .any(|&(_, f)| matches!(f, Fact::Method { .. })) =>
                {
                    self.operand_self = node.index();
                    self.method_call(node, operand, &[])
                }
                UnOp::Negate | UnOp::Not => {
                    let v = self.eval(operand, None);
                    Val {
                        ty: self.node_type(node),
                        place: constant(self.constant_use(v.place)),
                    }
                }
                // A `?`: its `branch` call and residual return.
                UnOp::Try
                    if self
                        .facts(node)
                        .iter()
                        .any(|&(_, f)| matches!(f, Fact::Method { .. })) =>
                {
                    self.try_op(node, operand)
                }
                UnOp::Await => self.await_op(node, operand),
                _ => {
                    self.eval(operand, None);
                    local(self.node_type(node))
                }
            },
            Kind::Binary { op, left, right } => self.binary(node, op, left, right),
            Kind::Cast { value, ty } => self.cast(node, (value, ty), ext),
            Kind::Call { callee, args } => self.call(node, callee, args, ext, target),
            Kind::MethodCall(id) => {
                let m = *self.ast.method(id);
                let args = self.arg_nodes(m.args);
                self.method_call(node, m.receiver, &args)
            }
            Kind::GenericMethodCall { receiver, args, .. } => {
                let args = self.arg_nodes(args);
                self.method_call(node, receiver, &args)
            }
            Kind::Field { value, .. } if self.overloaded_deref(node) => {
                self.ext_place = chain;
                self.field_through_deref(node, value, chain)
            }
            Kind::Field { value, .. } => {
                let v = self.auto_deref(node, value, chain);
                let index = self.facts(node).iter().find_map(|&(_, f)| match f {
                    Fact::Field(index) => Some(index),
                    _ => None,
                });
                Val {
                    ty: self.select(node, v.ty, index),
                    place: self.field_place(v.place, v.ty, index),
                }
            }
            Kind::Index { value, index } if self.ranged(node) => {
                self.ext_place = chain;
                self.range_index(node, value, index, chain)
            }
            // An overloaded index is the place `*index(&base, i)`: the
            // method call's reference, dereferenced.
            Kind::Index { value, index }
                if self
                    .facts(node)
                    .iter()
                    .any(|&(_, f)| matches!(f, Fact::Method { .. })) =>
            {
                self.ext_place = chain;
                let r = self.method_call(node, value, &[index]);
                // The node's call value (body construction's, at this
                // node) is the reference, not the place it
                // dereferences. In an extending borrow's place chain
                // its base's autoref extends the base's temporary
                // (`&make()[0]`).
                if let Some(n) = self.note(node) {
                    n.value = r.ty;
                    n.or_extended(chain);
                }
                match self.rx.rt.kind(r.ty) {
                    TyKind::Reference {
                        mutable,
                        region,
                        referent,
                    } => Val {
                        ty: referent,
                        place: self.deref_place(Place::Local, region, mutable),
                    },
                    _ => r,
                }
            }
            Kind::Index { value, index } => {
                let v = self.auto_deref(node, value, chain);
                self.expr(index, None);
                let (ty, len) = match self.rx.rt.kind(v.ty) {
                    TyKind::Array {
                        elem,
                        len_lo,
                        len_hi,
                    } => (elem, Some(u64::from(len_hi) << 32 | u64::from(len_lo))),
                    TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => (elem, None),
                    _ => (self.node_type(node), None),
                };
                let place = match v.place {
                    Place::Const if !self.constant_index(index, len) => Place::ConstBase,
                    Place::Static if !self.constant_index(index, len) => Place::StaticBase,
                    place => place,
                };
                Val { ty, place }
            }
            Kind::Tuple(items) => {
                let items = self.arg_nodes(items);
                // rustc's `check_expr_tuple` coerces each element to the
                // expected tuple's, unless type checking's expectation
                // was still an unresolved variable: then the tuple meets
                // its target as a whole (`impl-lifetimes/tuple-rhs`: a
                // tuple passed for a trait parameter's formal).
                let uncoerced = self.facts(node).iter().any(|&(_, f)| f == Fact::Uncoerced);
                let target = target.filter(|_| !uncoerced);
                let targets: Option<Vec<RTy>> = target.and_then(|t| match self.rx.rt.kind(t) {
                    TyKind::Tuple(list) => {
                        let list = self.rx.rt.list(list);
                        (list.len() == items.len()).then(|| list.to_vec())
                    }
                    _ => None,
                });
                let generic = target.is_some_and(|t| self.rx.rt.t.has_params(t));
                let result = self.body_value == node.index() && self.rx.g.result.is_none();
                let vals: Vec<Val> = items
                    .iter()
                    .enumerate()
                    .map(|(at, &item)| {
                        if result {
                            let start = self.rx.g.edges.len() as u32;
                            self.rx.g.elements.push(start);
                        }
                        self.extending = ext;
                        let target = targets.as_ref().map(|t| t[at]);
                        if generic {
                            self.let_value = item.index();
                        }
                        self.element(item, target)
                    })
                    .collect();
                if result {
                    let end = self.rx.g.edges.len() as u32;
                    self.rx.g.elements.push(end);
                    self.rx.g.result = Some(graph::BodyValue::Tuple);
                }
                let items: Vec<RTy> = vals.iter().map(|v| v.ty).collect();
                Val {
                    ty: self.rx.rt.t.tuple(&items),
                    place: constant(vals.iter().all(|v| self.constant_use(v.place))),
                }
            }
            Kind::Array(items) => {
                let items = self.arg_nodes(items);
                // The element type is the expected array's (rustc's
                // `check_expr_array` coerces each element to it), else a
                // fresh copy of the first live element's, which that
                // element reaches; the others are coerced to it (rustc's
                // MIR aggregate takes fresh regions). An array type
                // checking typed without an expectation
                // (`Fact::Uncoerced`) meets its target as a whole.
                let uncoerced = self.facts(node).iter().any(|&(_, f)| f == Fact::Uncoerced);
                let expected =
                    target
                        .filter(|_| !uncoerced)
                        .and_then(|t| match self.rx.rt.kind(t) {
                            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => Some(elem),
                            _ => None,
                        });
                let mut elem = expected;
                let mut all_constant = true;
                let alone = items.len() == 1;
                for item in items {
                    self.extending = ext;
                    // A constructor's call after the first element takes
                    // its type from it.
                    if expected.is_some() || elem.is_some() && self.constructs(item) {
                        let v = self.element(item, elem);
                        all_constant &= self.constant_use(v.place);
                        continue;
                    }
                    let v = self.operand(item);
                    all_constant &= self.constant_use(v.place);
                    match elem {
                        None if v.ty != NEVER => {
                            let fresh = match self.element_reborrow(item, v.ty) {
                                Some(fresh) => {
                                    self.coerce(item, v, fresh, false);
                                    fresh
                                }
                                // A sole element built here has its own
                                // regions already.
                                None if alone && self.built_value(item) => v.ty,
                                None => {
                                    let fresh = match alone {
                                        true if self.is_reference(v.ty) => self.copied(v.ty),
                                        true => self.copied_part(v.ty),
                                        false => {
                                            let g = &mut self.rx.g;
                                            self.rx.rt.freshen(v.ty, &mut || g.var())
                                        }
                                    };
                                    let at = self.moved_at(item, v.ty);
                                    self.rx.relate(v.ty, fresh, Variance::Co, at.index());
                                    self.moved_reborrow(item, fresh);
                                    fresh
                                }
                            };
                            elem = Some(fresh);
                        }
                        Some(e) => self.coerce(item, v, e, false),
                        None => {}
                    }
                }
                let ty = self.node_type(node);
                let place = constant(all_constant);
                let ty = match (elem, self.rx.rt.kind(ty)) {
                    (Some(elem), TyKind::Array { len_lo, len_hi, .. }) => {
                        self.rx.rt.t.intern(TyKind::Array {
                            elem,
                            len_lo,
                            len_hi,
                        })
                    }
                    (Some(elem), TyKind::ArrayN { len, .. }) => self.rx.rt.t.array_of(elem, len),
                    // Without elements, the regions of its element type are
                    // its own (type checking's are those of whichever value
                    // it met: `if c { &[] } else { list }`).
                    (None, _) => {
                        let g = &mut self.rx.g;
                        self.rx.rt.freshen(ty, &mut || g.var())
                    }
                    _ => ty,
                };
                Val { ty, place }
            }
            Kind::Struct { path, fields, base } => self.struct_expr(node, path, fields, base, ext),
            // A source client's `start..=end` is a call.
            Kind::Range {
                start: Some(start),
                end: Some(end),
                inclusive: true,
            } => self.range_call(node, [start, end]),
            Kind::Range { start, end, .. } => self.range_expr(node, [start, end], ext),
            // A let operand of a condition binds its pattern to the value,
            // as a match arm does (`pattern-loans/cases-001`: each
            // borrowed capture has a pattern-borrow region).
            Kind::LetCondition { pat, value } => {
                let v = self.eval(value, None);
                self.bind(pat, v.ty, v.place);
                local(self.node_type(node))
            }
            Kind::Closure { .. } => self.closure_value(node),
            Kind::Yield(value) => self.yield_expr(value),
            Kind::ConstClosure(inner) => self.closure_value(inner),
            Kind::InlineAsm { .. } => self.inline_asm(node),
            _ => local(self.node_type(node)),
        }
    }

    /// A borrow `&operand` or `&mut operand`. An extending borrow's
    /// operand is extending, and in an initializer its temporary lives
    /// in static storage. A shared borrow of a constant is constant. The
    /// reference type is required well-formed where reachable (the
    /// reference's: `let r = &x` with `x: &'a u8` requires `'a: R`), as
    /// a `ref` binding's is; its objects' bindings everywhere.
    fn borrow(
        &mut self,
        node: NodeId,
        (operand, hint): (NodeId, Option<RTy>),
        op: UnOp,
        ext: bool,
    ) -> Val {
        let mutable = op == UnOp::BorrowMut;
        self.extending = ext;
        self.ext_place = ext;
        let v = self.eval(operand, hint);
        if v.ty == NEVER {
            self.reachable = false;
        }
        let mut place = self.borrowed(v.place, mutable, v.ty);
        if mutable && self.projects(operand) && matches!(place, Place::Const | Place::ConstBase) {
            place = Place::Local;
        }
        // A value whose destruction runs code is never promoted (judged by
        // the value of the projection base, `&Value::Null` of an enum with
        // a destructor variant is), nor one whose projection base has
        // interior mutability (rustc's `validate_ref` qualifies the whole
        // temporary, `&PAIR.1` of an atomic's pair).
        if matches!(place, Place::Const | Place::ConstBase)
            && (self.drop_base(operand) || self.interior_base(operand))
        {
            place = Place::Local;
        }
        if ext && self.static_scope && place == Place::Local && !self.names_variable(operand) {
            place = Place::Static;
        }
        let mut inner = operand;
        while let Kind::Group(g) = self.ast.node(inner).kind {
            inner = g;
        }
        let copy = !mutable && self.const_deref == inner.index();
        let before = self.rx.g.edges.len();
        let r = self.borrow_region(node, place);
        // What the borrowed place requires is met after what flows into
        // the borrow's region later (`[&*r]` assigned `l`: at `l`).
        self.rx.g.bound_from(before);
        if let Some(n) = self.note(node) {
            n.borrow = r;
            n.set_promoted(matches!(place, Place::Const | Place::ConstBase));
            n.set_extended(ext);
        }
        let ty = self.rx.rt.t.intern(TyKind::Reference {
            mutable,
            region: rty::region(r),
            referent: v.ty,
        });
        // Unreachable, only its objects' bindings (the reference blames
        // an annotated object's binding at a later `&x` after `loop
        // {}`).
        match self.reachable {
            true => self.rx.require_known_wf(ty, node.index()),
            false => self.rx.require_bindings(ty, node.index()),
        }
        Val {
            ty,
            place: constant(copy || !mutable && self.constant_use(v.place)),
        }
    }

    /// The target of a borrow's array operand: rustc's `check_expr_addr_of`
    /// expects an expected reference's referent of an rvalue, and
    /// `check_expr_array` coerces each element to an expected array's or
    /// slice's element, as type checking does. A slice's is the array type
    /// of that element (`f(&[&a, &b])` for `&[&u8]`: the elements reborrow
    /// into the call's element type; `pattern-native/nested-slice`).
    /// Elements that have the expected type but for its regions build the
    /// array on their own, as without an expectation. A tuple's elements
    /// coerce to an expected tuple's (`f(&(x, 1))` for `&(&'a u8, u8)`).
    fn operand_hint(&mut self, operand: NodeId, target: Option<RTy>) -> Option<RTy> {
        let TyKind::Reference { referent, .. } = self.rx.rt.kind(target?) else {
            return None;
        };
        // A tuple's elements coerce to the expected ones, outside the view.
        if self.rx.rec.is_some()
            && let TyKind::Tuple(_) = self.rx.rt.kind(referent)
            && let Kind::Tuple(_) = self.ast.node(self.tail_leaf(self.peeled(operand))).kind
        {
            return Some(referent);
        }
        if !self.array_literal(operand) {
            return None;
        }
        let elem = match self.rx.rt.kind(referent) {
            TyKind::Array { elem, .. } | TyKind::Slice(elem) => elem,
            _ => return None,
        };
        if self.built_as(operand, elem) {
            return None;
        }
        if let TyKind::Array { .. } = self.rx.rt.kind(referent) {
            return Some(referent);
        }
        let ty = self.node_type(operand);
        let TyKind::Array { len_lo, len_hi, .. } = self.rx.rt.kind(ty) else {
            return None;
        };
        Some(self.rx.rt.t.intern(TyKind::Array {
            elem,
            len_lo,
            len_hi,
        }))
    }

    /// Whether `node` is an array or repeat expression, through
    /// parentheses (rustc's HIR has none: an expectation reaches it).
    fn array_literal(&self, mut node: NodeId) -> bool {
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        matches!(
            self.ast.node(node).kind,
            Kind::Array(_) | Kind::Repeat { .. }
        )
    }

    /// `[operand; n]`. With an array target the operand coerces to the
    /// target's element at the operand. A zero-length repeat is an empty
    /// array (rustc evaluates and drops the operand): its coercion keeps
    /// only the requirements that avoid the element's own regions (a
    /// higher-ranked failure stays at the operand), and two more copies
    /// of the element's regions follow it, related to nothing
    /// (`promotion/cases-071`: the borrow region is the operand's plus
    /// three). Without a target its operand coerces, by the value rules
    /// and related to nothing, to a fresh copy of its type: the empty
    /// aggregate's element, which an unannotated binding adopts
    /// (`loans/storage-ends-...-010`: that copy is live only at the
    /// repeat).
    fn repeat(&mut self, node: NodeId, operand: NodeId, target: Option<RTy>) -> Val {
        let typed = self.rx.typed;
        let pa9 = super::node_type(typed, self.file, node);
        // Type checking's element type is the operand's own unless an
        // expectation gave it another.
        let mut pending = match pa9.map(|ty| typed.types.kind(ty)) {
            Some(TyKind::Array { elem, .. }) => {
                Some(elem) == super::node_type(typed, self.file, operand)
            }
            _ => true,
        };
        let ty = match pa9 {
            Some(ty) => self.import_type(ty, &mut pending),
            None => UNIT,
        };
        // A symbolic length is never known empty.
        let (own, len_lo, len_hi, symbolic) = match self.rx.rt.kind(ty) {
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => (elem, len_lo, len_hi, None),
            TyKind::ArrayN { elem, len } => (elem, 1, 0, Some(len)),
            _ => return self.operand(operand),
        };
        let empty = len_lo == 0 && len_hi == 0;
        let mut fresh = false;
        // Without a target, type checking's element type is one when
        // determined and expected.
        let elem = match target.map(|t| self.rx.rt.kind(t)) {
            Some(TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. }) => Some(elem),
            Some(_) => None,
            None => (!pending).then_some(own),
        };
        let (v, elem) = match elem {
            Some(elem) if empty => {
                let v = self.operand(operand);
                let mark = self.rx.g.edges.len();
                self.note_coerced(operand, elem);
                self.coerce(operand, v, elem, false);
                let mut own = Vec::new();
                self.rx
                    .rt
                    .visit(elem, 0, &mut |region, _| own.extend(rty::rg(region)));
                let edges = &mut self.rx.g.edges;
                let kept: Vec<graph::Edge> = edges
                    .drain(mark..)
                    .filter(|e| !own.contains(&e.long) && !own.contains(&e.short))
                    .collect();
                edges.extend(kept);
                for _ in 0..2 {
                    let g = &mut self.rx.g;
                    self.rx.rt.freshen(elem, &mut || g.var());
                }
                (v, elem)
            }
            Some(elem) => (self.eval(operand, Some(elem)), elem),
            None => {
                let v = self.operand(operand);
                if !empty || v.ty == NEVER {
                    (v, v.ty)
                } else {
                    let g = &mut self.rx.g;
                    let elem = self.rx.rt.freshen(v.ty, &mut || g.var());
                    if elem != v.ty {
                        self.note_coerced(operand, elem);
                        if let Some(n) = self.note(operand) {
                            n.set_relate();
                        }
                        fresh = true;
                        self.unused_copies(operand, elem);
                    }
                    (v, elem)
                }
            }
        };
        if v.ty == NEVER {
            self.reachable = false;
        }
        let ty = match symbolic {
            Some(len) => self.rx.rt.t.intern(TyKind::ArrayN { elem, len }),
            None => self.rx.rt.t.intern(TyKind::Array {
                elem,
                len_lo,
                len_hi,
            }),
        };
        if fresh {
            self.fresh_empty = ty;
            self.fresh_node = node.index();
        }
        Val {
            ty,
            place: constant(empty || self.constant_use(v.place)),
        }
    }

    /// The element copies an untargeted zero-length repeat leaves unused
    /// after its operand's: two more, the first outliving the second (a
    /// same-shape coercion between them). Neither is a value's type, so
    /// neither is live ([`Self::adopts_empty`] adds a third).
    fn unused_copies(&mut self, operand: NodeId, elem: RTy) {
        let g = &mut self.rx.g;
        let long = self.rx.rt.freshen(elem, &mut || g.var());
        let g = &mut self.rx.g;
        let short = self.rx.rt.freshen(elem, &mut || g.var());
        self.rx.relate(long, short, Variance::Co, operand.index());
    }

    /// Whether an unannotated binding's initializer `init` is the last
    /// zero-length repeat without a target, through groups: its value's
    /// type is already a fresh copy related to nothing, so the binding
    /// takes it as is (no second copy, no coercion). A repeat type
    /// checking typed with an open element (`Fact::OpenElement`: `[&x;
    /// 0]` for `let x = 0`) leaves one more unused copy as the binding
    /// takes its type, the reference's interning once the type is known
    /// (`loans/storage-ends-...-010`: `let a=[&x;0];` numbers `a`'s
    /// region `g3`, three unused copies, then `let b=a;`'s `g7`; an
    /// expression statement or a borrowed repeat adds none).
    fn adopts_empty(&mut self, init: NodeId, v: Val) -> bool {
        let mut node = init;
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        let fresh = std::mem::replace(&mut self.fresh_empty, NONE);
        let adopted = fresh != NONE && fresh == v.ty && node.index() == self.fresh_node;
        if adopted
            && self
                .facts(node)
                .iter()
                .any(|&(_, f)| f == Fact::OpenElement)
        {
            let g = &mut self.rx.g;
            self.rx.rt.freshen(v.ty, &mut || g.var());
        }
        adopted
    }

    /// A tuple or array element: evaluated toward its expected type when
    /// the aggregate has one, else reborrowed into a fresh copy when
    /// type checking reborrowed it; a diverging one ends reachability.
    fn element(&mut self, item: NodeId, target: Option<RTy>) -> Val {
        if target.is_some() {
            let v = self.eval(item, target);
            if v.ty == NEVER {
                self.reachable = false;
            }
            return v;
        }
        let v = self.operand(item);
        match self.element_reborrow(item, v.ty) {
            Some(fresh) => self.coerced(item, v, Some(fresh)),
            None => self.element_general(item, v),
        }
    }

    /// A tuple element type checking typed without an expected type
    /// (`Fact::FreeElement`) takes a fresh copy of its type there, which
    /// the value reaches: the tuple holds it, and a `let` of the tuple
    /// keeps it ([`Walk::built_aggregate`]). Type checking generalized its
    /// references (an `equality` adjustment); an aggregate's region
    /// arguments are the region check's (`let w = (s, &b);` for `s: S<'_>`;
    /// BodyIR constrains it, as the reference). An annotation's tuple types
    /// its elements toward their expected types (`let y: (S<'a>, _) =
    /// (S(x), 1u8);`).
    fn element_general(&mut self, item: NodeId, v: Val) -> Val {
        let mut free = false;
        let mut equality = false;
        for &(_, f) in self.facts(item) {
            match f {
                Fact::FreeElement => free = true,
                Fact::Adjust {
                    kind: AdjustKind::Equality,
                    ..
                } => equality = true,
                _ => {}
            }
        }
        if !free
            || v.ty == NEVER
            || !equality && !self.holds_arguments(v.ty)
            || self.built_value(item)
        {
            return v;
        }
        let fresh = self.copied_part(v.ty);
        let at = self.body_site(item);
        let from = self.rx.g.edges.len();
        self.rx.relate(v.ty, fresh, Variance::Co, at.index());
        self.moves_from(from, item, at);
        self.note_coerced(item, fresh);
        if fresh != v.ty
            && let Some(n) = self.note(item)
        {
            n.set_relate();
        }
        Val {
            ty: fresh,
            place: v.place,
        }
    }

    /// For an aggregate element type checking reborrowed (coerced to its
    /// expected element, rustc's `check_expr_coercible_to_type`), a fresh
    /// copy of the reborrow's type for it to reborrow into, when it
    /// unsizes: MIR borrows the operand anew, so its loan has a region of
    /// its own rather than the source reference's. One of the value's own
    /// type is its copy ([`Walk::moved_reborrow`]). A smart pointer a
    /// later element unsized (`[Box::new(1), b]` with `b: Box<dyn
    /// Debug>`) reaches a copy of its unsized type.
    fn element_reborrow(&mut self, item: NodeId, ty: RTy) -> Option<RTy> {
        let reached = self.reshaped(item, ty)?;
        let g = &mut self.rx.g;
        Some(self.rx.rt.freshen(reached, &mut || g.var()))
    }

    /// The type of another shape type checking coerced value `item` of
    /// type `ty` to: a reborrow's, or a smart pointer's unsized one.
    fn reshaped(&mut self, item: NodeId, ty: RTy) -> Option<RTy> {
        let reached = self.facts(item).iter().find_map(|&(_, f)| match f {
            Fact::Reborrow { borrow, .. } => self.is_reference(ty).then_some(borrow),
            Fact::Adjust {
                kind: AdjustKind::Unsize,
                target,
            } => Some(target),
            _ => None,
        })?;
        if ty == NEVER {
            return None;
        }
        let reached = self.import_type(reached, &mut false);
        (self.rx.differs_beyond_regions(ty, reached)).then_some(reached)
    }

    /// An operand evaluated without a target; a diverging one ends
    /// reachability.
    fn operand(&mut self, node: NodeId) -> Val {
        let v = self.eval(node, None);
        if v.ty == NEVER {
            self.reachable = false;
        }
        v
    }

    fn binary(&mut self, node: NodeId, op: BinOp, left: NodeId, right: NodeId) -> Val {
        let local = |ty| Val {
            ty,
            place: Place::Local,
        };
        match op {
            BinOp::Assign => {
                if crate::types::destructure::destructures(self.ast, node).is_some() {
                    return self.destructure(left, right);
                }
                if let Some(def) = self.take_deferred(left) {
                    self.assign_deferred(def, left, right);
                    return local(UNIT);
                }
                let place = self.eval(left, None);
                self.site = Site::operand(right, node);
                self.expr(right, Some(place.ty));
                local(UNIT)
            }
            BinOp::And | BinOp::Or => {
                self.expr(left, None);
                self.promotes_calls = false;
                let reach = self.reachable;
                self.expr(right, None);
                self.reachable = reach;
                local(ty::BOOL)
            }
            // An overloaded operator is a method call of its left
            // operand; closure typing's compound assignment of a
            // primitive place keeps its own walk.
            _ if self
                .facts(node)
                .iter()
                .any(|&(_, f)| matches!(f, Fact::Method { .. })) =>
            {
                let (left_ty, right_ty) = (self.node_type(left), self.node_type(right));
                let primitive = matches!(self.rx.rt.kind(left_ty), TyKind::Prim(_))
                    && matches!(
                        self.rx.rt.kind(right_ty),
                        TyKind::Prim(_) | TyKind::Reference { .. }
                    );
                match crate::names::library::assign_index(op) {
                    Some(_) if primitive => self.assign_call(node, left, right),
                    _ if op.is_comparison() => self.comparison_call(node, left, right),
                    _ => {
                        self.operand_self = node.index();
                        self.method_call(node, left, &[right])
                    }
                }
            }
            _ => {
                let l = self.operand(left);
                let r = self.operand(right);
                let both = self.constant_use(l.place) && self.constant_use(r.place);
                Val {
                    ty: self.node_type(node),
                    place: constant(both && self.infallible(node, op, left, right, l.ty)),
                }
            }
        }
    }

    /// Whether a binary operation of constants is promotable (rustc's
    /// `validate_rvalue`): an integer division or remainder needs a
    /// literal divisor that is not zero, and with a signed `-1` a
    /// literal dividend that is not the minimum; comparisons of raw or
    /// function pointers and compound assignments are not promotable.
    fn infallible(&self, node: NodeId, op: BinOp, left: NodeId, right: NodeId, lhs: RTy) -> bool {
        match op {
            BinOp::Div | BinOp::Rem => {
                let typed = self.rx.typed;
                let int = super::node_type(typed, self.file, node).and_then(ty::as_int);
                let Some(int) = int else {
                    return true;
                };
                match self.constant_int(right) {
                    None | Some(0) => false,
                    Some(-1) if int.is_signed() => {
                        let min = i128::MIN >> (128 - int.bits());
                        self.constant_int(left).is_some_and(|v| v != min)
                    }
                    Some(_) => true,
                }
            }
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => !matches!(
                self.rx.rt.kind(lhs),
                TyKind::Pointer { .. } | TyKind::Function { .. } | TyKind::FnItem { .. }
            ),
            BinOp::Add
            | BinOp::Sub
            | BinOp::Mul
            | BinOp::BitXor
            | BinOp::BitAnd
            | BinOp::BitOr
            | BinOp::Shl
            | BinOp::Shr => true,
            _ => false,
        }
    }

    /// Whether an index is a constant below the array length `len`
    /// (rustc's `validate_place`: the index temporary is assigned a
    /// constant operand; parentheses, block tails and casts to the
    /// operand's own type pass it on).
    fn constant_index(&self, mut node: NodeId, len: Option<u64>) -> bool {
        let typed = self.rx.typed;
        let Some(len) = len else {
            return false;
        };
        loop {
            match self.ast.node(node).kind {
                Kind::Group(inner) => node = inner,
                Kind::Block {
                    tail: Some(tail), ..
                } => node = tail,
                Kind::Cast { value, .. }
                    if super::node_type(typed, self.file, node)
                        == super::node_type(typed, self.file, value) =>
                {
                    node = value
                }
                _ => break,
            }
        }
        self.constant_int(node)
            .is_some_and(|i| i >= 0 && (i as u128) < u128::from(len))
    }

    /// The value of a constant operand (rustc's `Operand::Constant`): an
    /// integer literal, a negated one or a constant item type checking
    /// evaluated.
    fn constant_int(&self, node: NodeId) -> Option<i128> {
        let typed = self.rx.typed;
        let ast = self.ast;
        let mut node = node;
        let mut negate = false;
        loop {
            match ast.node(node).kind {
                Kind::Group(inner) => node = inner,
                Kind::Unary {
                    op: UnOp::Negate,
                    operand,
                } if !negate => {
                    negate = true;
                    node = operand;
                }
                Kind::Literal(lit) => {
                    let crate::syntax::LitValue::Int(int) = *ast.literal(lit) else {
                        return None;
                    };
                    let v = i128::try_from(int.magnitude).ok()?;
                    return Some(if negate { -v } else { v });
                }
                Kind::Name | Kind::Path { .. } if !negate => {
                    let def = typed.value_ref(self.file, node)?;
                    return typed.operand_ints.get(&def).copied();
                }
                _ => return None,
            }
        }
    }

    fn cast(&mut self, node: NodeId, (value, ty_node): (NodeId, NodeId), ext: bool) -> Val {
        let target = self.annotation(ty_node, 0);
        self.extending = ext;
        let v = self.operand(value);
        self.written_wf(ty_node);
        self.site = Site::operand(crate::types::cast_operand(self.ast, value), node);
        // A pointer exposed as an integer is not promotable.
        let exposes = ty::as_int(target).is_some()
            && matches!(
                self.rx.rt.kind(v.ty),
                TyKind::Pointer { .. }
                    | TyKind::Reference { .. }
                    | TyKind::Function { .. }
                    | TyKind::FnItem { .. }
            );
        let out = Val {
            ty: target,
            place: constant(self.constant_use(v.place) && !exposes),
        };
        if v.ty == NEVER {
            return out;
        }
        let target = match (self.rx.rt.has_hole(target), self.rx.rt.kind(v.ty)) {
            (false, _) => target,
            // A cast between raw pointers relates no regions.
            (true, TyKind::Pointer { .. }) => {
                let g = &mut self.rx.g;
                let from = self.rx.rt.freshen(v.ty, &mut || g.var());
                self.rx.rt.fill(target, from)
            }
            (true, _) => self.fill_holes(target, v.ty),
        };
        let out = Val { ty: target, ..out };
        match (self.rx.rt.kind(v.ty), self.rx.rt.kind(target)) {
            (TyKind::FnItem { .. }, TyKind::Function { .. }) => {
                // The item's reification is one more universe.
                self.rx.universe += 1;
                self.rx.relate(v.ty, target, Variance::Co, value.index());
            }
            // A reference cast is its operand's coercion: the operand's
            // value has the target's type for the loan check. So is a
            // cast of any value that is no scalar (`Box::new(x) as
            // Box<dyn Tr + '_>`, `Some(&x) as Option<&u8>`).
            (TyKind::Reference { .. }, TyKind::Reference { .. })
            | (
                TyKind::Adt { .. }
                | TyKind::Tuple(_)
                | TyKind::Array { .. }
                | TyKind::ArrayN { .. }
                | TyKind::Closure { .. },
                TyKind::Adt { .. }
                | TyKind::Tuple(_)
                | TyKind::Array { .. }
                | TyKind::ArrayN { .. }
                | TyKind::Closure { .. },
            ) => {
                let operand = crate::types::cast_operand(self.ast, value);
                self.note_coerced(operand, target);
                self.coerce(operand, v, target, false)
            }
            (TyKind::Function { .. } | TyKind::Closure { .. }, TyKind::Function { .. }) => {
                self.coerce(value, v, target, false)
            }
            // A raw pointer's unsizing owes what the object's traits need.
            (TyKind::Pointer { .. }, TyKind::Pointer { .. }) => {
                self.object_needs(value, v.ty, target)
            }
            // A reference cast to a raw pointer coerces as at a coercion
            // site: its referent relates to the pointee (`&'a u8` as
            // `*const &'static u8` needs `'a: 'static`), a mutable one
            // reborrowed by the cast itself.
            (TyKind::Reference { referent, .. }, TyKind::Pointer { pointee, .. }) => {
                self.coerce(value, v, target, false);
                if let Some(n) = self.note(value) {
                    n.set_cast();
                }
                // An array's element pointer equates the element types
                // (rustc's array-pointer cast `demand_eqtype`;
                // `reference-array-lifetime`).
                if let TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } =
                    self.rx.rt.kind(referent)
                    && !matches!(
                        self.rx.rt.kind(pointee),
                        TyKind::Array { .. } | TyKind::ArrayN { .. } | TyKind::Slice(_)
                    )
                {
                    self.rx.relate(elem, pointee, Variance::Inv, value.index());
                }
            }
            _ => {}
        }
        out
    }

    /// A call. A tuple struct or variant constructor's arguments are
    /// extending when the call is, and constant arguments make a
    /// constant aggregate.
    fn call(
        &mut self,
        node: NodeId,
        callee: NodeId,
        args: ListId,
        ext: bool,
        target: Option<RTy>,
    ) -> Val {
        if let Some(adjust) = self.facts(node).iter().find_map(|&(_, f)| match f {
            Fact::Callable { borrow, derefs, .. } => Some((borrow, derefs)),
            _ => None,
        }) {
            return self.callable_call(node, callee, args, adjust);
        }
        let expected = self.site.known;
        if self.body_value == node.index() && self.rx.g.result.is_none() {
            let start = self.rx.g.edges.len() as u32;
            self.rx.g.result = Some(graph::BodyValue::Call(start));
        }
        self.result_known = expected;
        self.written.args = Some(args);
        self.written.value = self.body_value == node.index();
        self.wrote = false;
        let c = self.expr(callee, None);
        self.result_known = false;
        (self.written.args, self.written.value) = (None, false);
        // Only a path to the constructor builds an aggregate (rustc's
        // THIR); calling a value holding one is a call.
        let mut path = callee;
        while let Kind::Group(g) = self.ast.node(path).kind {
            path = g;
        }
        // `ManuallyDrop::new` is a call (its result is neither promoted
        // nor are its arguments extending, `constructor-promotion`).
        let constructor = self.rx.typed.value_ref(self.file, path).is_some_and(|def| {
            matches!(
                self.rx.k.defs[def as usize].kind,
                DefKind::Constructor | DefKind::Variant
            ) && !self.rx.k.library_new(def)
        }) && matches!(self.rx.rt.kind(c), TyKind::FnItem { .. });
        // (In the view, not from an argument whose type it gives itself.)
        let expect =
            target.filter(|_| constructor && (self.rx.rec.is_some() || self.expects(target)));
        self.sig_node = path.index();
        let args = self.arg_nodes(args);
        let known = std::mem::replace(&mut self.expected, expected);
        let ty = self.call_with(node, c, &args, ext && constructor, None, expect);
        self.expected = known;
        Val {
            ty: ty.0,
            place: constant(
                ty.1 && (constructor || !self.names_variable(path) && self.promoted_call(c)),
            ),
        }
    }

    /// Whether `target` is a type known before its value: not a bare type
    /// parameter's formal the value itself gives its type.
    fn expects(&self, target: Option<RTy>) -> bool {
        target.is_some() && (self.moving != target || self.expected)
    }

    /// [`super::Rx::predicate_pairs`] of the predicates `preds` of the
    /// item used at `node` but those type checking normalized there
    /// ([`crate::types::Typed::use_outlives`]).
    fn use_pred_pairs(
        &mut self,
        node: NodeId,
        preds: (u32, u32),
        full: &[Rg],
        targs: ty::List,
        out: &mut Vec<(Rg, Rg)>,
    ) {
        let typed = self.rx.typed;
        let Some(done) = typed
            .use_outlives
            .get(&(node_key(self.file, node.index()) | self.use_step))
        else {
            self.rx.predicate_pairs(preds, full, targs, out);
            return;
        };
        for at in preds.0..preds.1 {
            if !done.contains(&(at - preds.0)) {
                self.rx.predicate_pairs((at, at + 1), full, targs, out);
            }
        }
    }

    /// The region type of a method's function item under type
    /// checking's type arguments: fresh early regions and fresh
    /// argument regions.
    fn method_item(&mut self, node: NodeId, def: u32, targs: ty::List) -> RTy {
        let item = self.rx.item(def);
        let early: Vec<bool> = self.rx.decls.early(item).to_vec();
        let args = match self.written_lifetimes(node, def, &early) {
            Some(args) => args,
            None => {
                let args: Vec<Rg> = early.iter().filter(|&&e| e).map(|_| self.var()).collect();
                if let Some(rec) = self.rx.rec.as_mut() {
                    rec.per_use.extend_from_slice(&args);
                }
                args
            }
        };
        let mut next = args.iter();
        let full: Vec<Rg> = early
            .iter()
            .map(|&e| {
                if e {
                    *next.next().unwrap_or(&STATIC)
                } else {
                    STATIC
                }
            })
            .collect();
        let typed = self.rx.typed;
        let kind = self.ast.node(node).kind;
        let inferred =
            crate::types::inferred_args(self.use_step, kind, || typed.receiver_params(def));
        let mut statics = Vec::new();
        let targs = self.fresh_list_with(def, targs, (inferred, 0), &mut statics);
        self.written.def = def;
        if self.use_step == 0 {
            self.written_method_targs(node, def, targs);
        }
        if !statics.is_empty()
            && self.use_step == 0
            && self.rx.rec.is_some()
            && matches!(
                self.ast.node(node).kind,
                Kind::Binary { .. } | Kind::Index { .. }
            )
        {
            self.operator_statics.insert(node.index(), statics);
        }
        let mut pairs = Vec::new();
        self.use_pred_pairs(node, item.preds, &full, targs, &mut pairs);
        // A type parameter's outlives requirement (a type test: `T: 'a`,
        // `Self: 'a`) is the call's, as a path's is; the others are
        // required at the body block
        // (`supertrait-bindings/unrelated-binding`: an object's call
        // needing the trait's own `T: 'a` fails at the call).
        let root = self.root;
        for (long, short) in pairs {
            let at = match self.rx.g.is_param(long) {
                true => node,
                false => root,
            };
            self.require(long, short, at);
        }
        self.callable_uses(node, def, &full, targs);
        self.use_needs(node, &full, targs);
        if self.use_step == 0 {
            self.local_needs(node);
        }
        let raws: Vec<u32> = args.iter().map(|&a| rty::region(a).raw()).collect();
        let args = self.rx.rt.t.intern_list(&raws);
        self.rx.rt.t.intern(TyKind::FnItem {
            def,
            sig: NEVER,
            args,
            targs,
        })
    }

    /// The result type of a call of a `c` value (a method call's with
    /// its receiver `recv`) and whether every argument was constant. A
    /// generic constructor's call under a coercion target `expect` takes
    /// its expected inputs from it ([`Walk::expected_inputs`]).
    /// The nodes of a call's, tuple's or array's list `args`, without
    /// those configuration removed.
    pub(super) fn arg_nodes(&self, args: ListId) -> Vec<NodeId> {
        self.ast
            .list(args)
            .iter()
            .map(|&raw| NodeId::from_index(raw))
            .filter(|&node| crate::names::walk::active(self.ast, self.configured, node).is_some())
            .collect()
    }

    fn call_with(
        &mut self,
        node: NodeId,
        c: RTy,
        args: &[NodeId],
        ext: bool,
        recv: Option<(NodeId, Val, bool)>,
        expect: Option<RTy>,
    ) -> (RTy, bool) {
        // Per formal, whether its declared type is a bare type parameter
        // or a projection (moved unless type checking reborrowed into
        // it).
        let mut moved: Vec<bool> = Vec::new();
        // Per formal, the input its call's expectation gives it.
        let mut expected: Vec<Option<RTy>> = Vec::new();
        let sig_node = std::mem::replace(&mut self.sig_node, NONE);
        let opened = match self.rx.rt.kind(c) {
            TyKind::FnItem {
                def, args, targs, ..
            } if self.rx.item_declared(def) => {
                let item = self.rx.item(def);
                let early: Vec<bool> = self.rx.decls.early(item).to_vec();
                let args = self.rx.region_args(args);
                let mut next = args.iter();
                let map: Vec<Option<Rg>> = early
                    .iter()
                    .map(|&e| {
                        if e {
                            next.next().copied()
                        } else {
                            Some(self.rx.g.var())
                        }
                    })
                    .collect();
                let opened = self.rx.rt.open(item.sig, &map);
                // A signature normalized at the use.
                let full: Vec<Rg> = map.iter().map(|r| r.unwrap_or(STATIC)).collect();
                let normalized = match sig_node {
                    NONE => None,
                    at => self.use_sig(NodeId::from_index(at), &full, targs),
                };
                // The call's type arguments, with their own regions.
                let instantiated = match targs {
                    ty::List::EMPTY => opened,
                    targs => {
                        if let TyKind::Function { params, result, .. } = self.rx.rt.kind(opened) {
                            let rt = &self.rx.rt;
                            // A projection formal too: type checking
                            // reborrows into it only when its inputs were
                            // known at the coercion (`g(m, x)` with `fn
                            // g<T: A>(_: <T as A>::Out, _: T)` moves `m`,
                            // rustc E0382).
                            moved = rt
                                .list(params)
                                .iter()
                                .map(|&p| {
                                    matches!(
                                        rt.kind(p),
                                        TyKind::Param { .. } | TyKind::Projection { .. }
                                    )
                                })
                                .collect();
                            if let Some(t) = expect {
                                expected = self.expected_inputs(params, result, t);
                            }
                        }
                        let items: Vec<RTy> = self.rx.rt.list(targs).to_vec();
                        let s = ty::Subst {
                            regions: None,
                            types: &items,
                        };
                        self.rx.rt.t.subst(opened, s)
                    }
                };
                if item.applies && normalized.is_some() {
                    self.rx.require_applications(instantiated, node.index());
                }
                normalized.unwrap_or(instantiated)
            }
            TyKind::Function { binders, .. } => {
                let map: Vec<Option<Rg>> = (0..binders).map(|_| Some(self.var())).collect();
                let opened = self.rx.rt.open(c, &map);
                self.alias_universals(opened)
            }
            _ => {
                for &arg in args {
                    self.expr(arg, None);
                }
                return (self.node_type(node), false);
            }
        };
        let TyKind::Function { params, result, .. } = self.rx.rt.kind(opened) else {
            return (self.node_type(node), false);
        };
        let mut params: Vec<RTy> = self.rx.rt.list(params).to_vec();
        // The type arguments and each formal input are well formed at the
        // call, so an input's implied bounds hold there (rustc's
        // `check_argument_types`: `x = s.pl()` for `fn pl(&self) -> &u8`
        // on `W<'a>` keeps `'a` past `x`'s uses), when an argument does
        // not leave first.
        let formals = self.rx.g.edges.len();
        if let TyKind::FnItem { def, targs, .. } = self.rx.rt.kind(c) {
            self.arguments_wf(node, def, targs);
        }
        let own = usize::from(recv.is_some());
        for (at, &p) in params.iter().enumerate() {
            let arg = at.checked_sub(own).and_then(|at| args.get(at));
            let stated = arg.map_or(node, |&arg| arg);
            self.rx.require_known_wf(p, stated.index());
        }
        let formals = formals..self.rx.g.edges.len();
        let mut all_constant = true;
        // An overloaded comparison's operands relate to their formals at
        // the body block (the reference blames an unpaid impl lifetime of
        // `a == b` there, a method call's at the call), but at the
        // operator when a library rule over one type equates `Self` and
        // `Rhs` there (`[&mut &'a u8; 1] < [&mut &'b u8; 1]`).
        let site = match self.autoref_arg.is_some() && !self.same_type_comparison(node) {
            true => self.root,
            false => node,
        };
        let kind = self.ast.node(node).kind;
        let method = matches!(kind, Kind::MethodCall(_) | Kind::GenericMethodCall { .. });
        // A binary operator's by-value operands keep their own types and
        // relate to their formals at the body block too.
        let operand = self.operand_self == node.index();
        let binary = operand && matches!(kind, Kind::Binary { .. });
        let site = if binary { self.root } else { site };
        if let Some((receiver, mut v, direct)) = recv
            && !params.is_empty()
        {
            // A receiver passed as is coerces at its own node (a mutable
            // reference reborrows); an adjusted one relates to the formal.
            let formal = params.remove(0);
            if let Some(held) = self.held_autoref.take() {
                v.ty = self.make_autoref(node, held, v.ty);
                if self.rx.view
                    && let Some(rec) = &mut self.rx.rec
                {
                    rec.receiver_formals.insert(node.index(), formal);
                }
            }
            if !expected.is_empty() {
                expected.remove(0);
            }
            let own = moved.first() != Some(&true) || self.expected;
            self.site = Site::at(self.peeled(receiver)).of(receiver);
            self.site.argument = own || method;
            // A reference receiver passed as is is reborrowed at its own
            // node: the bindings of the objects it holds are required
            // there, unreachable too (the reference blames an annotated
            // object's binding at the call:
            // `supertrait-bindings/required-at-use`).
            if direct && matches!(self.rx.rt.kind(v.ty), TyKind::Reference { .. }) {
                self.rx.require_bindings(v.ty, receiver.index());
            }
            let from = self.rx.g.edges.len();
            match direct {
                true if operand => self.rx.relate(v.ty, formal, Variance::Co, site.index()),
                true => {
                    self.note_coerced(receiver, formal);
                    self.coerce(receiver, v, formal, false);
                }
                false => self.rx.relate(v.ty, formal, Variance::Co, site.index()),
            }
            if binary {
                self.rx.g.moves_from(from, graph::Moved::Lifetimes);
            }
            self.pair_operand(node, formal, v.ty);
            if !moved.is_empty() {
                moved.remove(0);
            }
        }
        // An overloaded comparison's right operand autoref relates to its
        // formal.
        if let Some(v) = self.autoref_arg.take()
            && !params.is_empty()
        {
            let formal = params.remove(0);
            self.rx.relate(v.ty, formal, Variance::Co, site.index());
            self.pair_operand(node, formal, v.ty);
        }
        let known = self.expected;
        let wrote = std::mem::replace(&mut self.wrote, false);
        // The view's formals whose type an earlier argument gave.
        let mut given: FxMap<RTy, ()> = FxMap::default();
        for (at, (&arg, &param)) in args.iter().zip(&params).enumerate() {
            self.extending = ext;
            // An argument with an expected input coerces to it, which the
            // formal then equals (rustc's `check_argument_types`).
            let input = expected.get(at).copied().flatten().unwrap_or(param);
            // A shared reference reborrows into an expected input while the
            // input's referent was open, and in the view always.
            let shared = matches!(
                self.rx.rt.kind(input),
                TyKind::Reference { mutable: false, .. }
            );
            let reborrows = shared
                && (self.rx.rec.is_none() && input != param
                    || (self.facts(arg).iter()).any(|&(_, f)| f == Fact::OpenReferent));
            let moving = moved
                .get(at)
                .is_some_and(|&m| m && !reborrows)
                .then_some(input);
            // An aggregate that gives a parameter its type moves at the
            // body block.
            self.site = Site::at(self.peeled(arg)).of(arg);
            self.site.argument = moving.is_none() || known || wrote || method;
            let v = if binary {
                let v = self.eval(arg, None);
                let from = self.rx.g.edges.len();
                self.rx.relate(v.ty, input, Variance::Co, site.index());
                self.rx.g.moves_from(from, graph::Moved::Lifetimes);
                v
            } else {
                if moving.is_some() && self.rx.rec.is_none() {
                    self.expected |= given.insert(input, ()).is_some();
                }
                let saved = std::mem::replace(&mut self.moving, moving);
                let v = self.eval(arg, Some(input));
                self.moving = saved;
                v
            };
            self.expected = known;
            if moving.is_some() && self.copies_aggregate(arg, v) {
                self.list_copy(input);
            }
            if input != param {
                self.rx.relate(param, input, Variance::Inv, arg.index());
            }
            if let Some(own) = self.note(arg).map(|n| n.value) {
                self.pair_operand(node, param, own);
            }
            // A formal object reference is well formed at the call
            // (rustc's argument WF: `read(r)` for `fn read<'a>(x: &'a (dyn
            // A + 'a))` and `trait A: 'static` needs `'a: 'static`).
            if let TyKind::Reference { referent, .. }
            | TyKind::Pointer {
                pointee: referent, ..
            } = self.rx.rt.kind(param)
                && matches!(self.rx.rt.kind(referent), TyKind::Dynamic { .. })
            {
                self.rx.require_wf(param, arg.index());
            }
            if v.ty == NEVER {
                self.reachable = false;
            }
            all_constant &= self.constant_use(v.place);
        }
        // A variadic tail's arguments have no formal: each is evaluated
        // as written, its value used by the call.
        for &arg in args.iter().skip(params.len()) {
            self.extending = ext;
            let v = self.eval(arg, None);
            if v.ty == NEVER {
                self.reachable = false;
            }
            all_constant &= self.constant_use(v.place);
        }
        self.operator_statics.remove(&node.index());
        if !self.reachable {
            self.rx.g.unreached(formals);
        }
        // A reference result's is its own signature's.
        match self.is_reference(result) {
            true => self.rx.require_known_wf(result, node.index()),
            false => self.rx.require_wf(result, node.index()),
        }
        (result, all_constant)
    }

    /// The expected inputs of a generic constructor whose declared
    /// formals are `params` and result `result` under its call's coercion
    /// target `expect` (rustc's `expected_inputs_for_expected_output`):
    /// a formal that is a bare type parameter takes the target's argument
    /// in the parameter's place, under the universal aliases (the
    /// reference types the constructor's type arguments from the
    /// expectation, `subject-oneway`: `Boxed(x)` under `Boxed<&'b u8>`
    /// takes `&'b u8` and `x` flows into `'b`'s alias).
    fn expected_inputs(&self, params: ty::List, result: RTy, expect: RTy) -> Vec<Option<RTy>> {
        let rt = &self.rx.rt;
        let (
            TyKind::Adt { def, targs, .. },
            TyKind::Adt {
                def: expected_def,
                targs: expected_targs,
                ..
            },
        ) = (rt.kind(result), rt.kind(expect))
        else {
            return Vec::new();
        };
        if def != expected_def {
            return Vec::new();
        }
        let (formal, actual) = (rt.list(targs), rt.list(expected_targs));
        rt.list(params)
            .iter()
            .map(|&p| match rt.kind(p) {
                TyKind::Param { .. } => formal
                    .iter()
                    .position(|&f| f == p)
                    .and_then(|k| actual.get(k).copied()),
                _ => None,
            })
            .collect()
    }

    /// `ty` with each universal replaced by its alias.
    pub(super) fn alias_universals(&mut self, ty: RTy) -> RTy {
        let mut found = false;
        self.rx.rt.visit(ty, 0, &mut |r, _| {
            if let Some(rg) = rty::rg(r) {
                found |= is_universal(rg);
            }
        });
        if !found {
            return ty;
        }
        let aliases = self.aliases();
        self.rx
            .rt
            .fold(rty::Src::Own, ty, 0, &mut |r, _| match rty::rg(r) {
                Some(rg) if is_universal(rg) => rty::region(aliases[universal_index(rg)]),
                _ => r,
            })
    }

    /// Takes the body's universal aliases created before the walk (for
    /// the body's annotation needs).
    pub fn adopt_aliases(&mut self, aliases: Vec<Rg>) {
        self.aliases = Some(aliases);
    }

    /// The body's universal aliases, created on first need: one variable
    /// per universal, equal to it at the body block ([`Walk::retire`]).
    pub(super) fn aliases(&mut self) -> Vec<Rg> {
        if let Some(aliases) = &self.aliases {
            return aliases.clone();
        }
        let aliases: Vec<Rg> = (0..self.rx.g.universals).map(|_| self.var()).collect();
        self.aliases = Some(aliases.clone());
        aliases
    }

    /// The explicit lifetime arguments of a path's last segment that has
    /// them (its type and const arguments are not lifetimes, so
    /// `id::<u8>` leaves its early lifetimes fresh). The universal index
    /// of a lifetime definition of the body's function. Requires at the
    /// body block what the use at `node` requires of its regions through
    /// its trait selections (`Typed::use_needs`): slot `1 + i` is item
    /// region `full[i]`, later slots the variables its type arguments
    /// took from `first` on, and `bound(0, j)` the alias of the body's
    /// universal `j` (the reference proves the use under its aliased
    /// assumptions: pa19 `lifetime-equality/body-oneway` blames the alias
    /// equality at the block, `subject-oneway` the argument flowing into
    /// the alias). A function item or tuple constructor path: its early
    /// arguments, explicit or fresh, with its predicates required at the
    /// path. An inherent member path requires its impl's `Self` type
    /// under the use's arguments to be well formed at the path (rustc
    /// proves the user `Self` type of a type-relative path well formed).
    /// Relates each written type argument of a path's last segment that
    /// names a lifetime to the use's type argument `targs` (rustc's user
    /// type of the path: `f::<&'a u8>` takes `&'a u8`, its lifetime the
    /// alias of the body's `'a`, as an explicit lifetime argument's is).
    /// An argument naming no lifetime keeps type checking's regions as
    /// fresh variables, so a use's own variables (and its instance
    /// identity) stay as they are. Relates the written type argument
    /// `arg` of the use at `node` to its fresh argument `item` when it
    /// names a lifetime. A written projection names its trait's lifetimes
    /// even unwritten (`T::Int` is `<T as Float<'a>>::Int` under `T:
    /// Float<'a>`): its regions are the use's (`mk::<T::Int>()`). Whether
    /// written generic argument `a` is a lifetime (a name spelled `'x`; a
    /// char constant `'c'` is a literal). A method call's written
    /// turbofish types (`s.get::<&'a u8>()`), its own trailing type
    /// arguments, related as a path's are. Explicit early arguments,
    /// written in the declaration order of the item's early parameters,
    /// in the parameters' index order (a function numbers its parameters
    /// by first appearance in its signature; definitions follow
    /// declaration order). A unit variant or struct value: the aggregate
    /// with explicit or fresh arguments. An explicit argument used
    /// directly (struct literals and unit variants): a universal itself.
    fn adt(&mut self, def: u32, args: &[Rg], targs: ty::List) -> RTy {
        let raws: Vec<u32> = args.iter().map(|&a| rty::region(a).raw()).collect();
        let args = self.rx.rt.t.intern_list(&raws);
        self.rx.rt.t.intern(TyKind::Adt { def, args, targs })
    }

    /// A struct expression: explicit or fresh aggregate arguments, each
    /// field coerced to its type (extending when the expression is). An
    /// update base supplies only the fields not given, each read from
    /// the base and related to the result's field (rustc's MIR copies
    /// `base.field`; the base's other arguments are unconstrained).
    fn struct_expr(
        &mut self,
        node: NodeId,
        path: NodeId,
        fields: ListId,
        base: Option<NodeId>,
        ext: bool,
    ) -> Val {
        let ty = self.node_type(node);
        let TyKind::Adt { def, .. } = self.rx.rt.kind(ty) else {
            return Val {
                ty,
                place: Place::Local,
            };
        };
        let args = self.path_lifetimes(path, def);
        let fields: Vec<(NodeId, NodeId)> =
            crate::names::walk::field_inits(self.ast, self.configured, fields).collect();
        let targs = self.fresh_targs(node);
        self.written_path(path);
        let ty = self.written_aggregate(path, (def, def), &args, targs);
        let mut written = std::mem::take(&mut self.written);
        self.local_needs(path);
        let mut given = Vec::with_capacity(fields.len());
        let mut all_constant = true;
        for (field, value) in fields {
            let index = self.facts(field).iter().find_map(|&(_, f)| match f {
                Fact::Field(index) => Some(index),
                _ => None,
            });
            let target = match index {
                Some(index) => {
                    given.push(index);
                    written.projected |= !written.vars.is_empty()
                        && super::ident::declared_field(self.rx.typed, def, index)
                            .is_some_and(|t| self.rx.typed.types.has_projections(t));
                    self.field_at(node, index, &args, targs)
                }
                None => UNIT,
            };
            self.extending = ext;
            let v = self.eval(value, Some(target));
            if v.ty == NEVER {
                self.reachable = false;
            }
            all_constant &= self.constant_use(v.place);
        }
        if targs != ty::List::EMPTY || !args.is_empty() {
            // The aggregate's predicates under its arguments (`S { x: &a
            // }` for `struct S<T: 'static>`).
            let raws: Vec<u32> = args.iter().map(|&a| rty::region(a).raw()).collect();
            let mut pairs = Vec::new();
            self.rx.adt_pairs(def, &raws, targs, &mut pairs);
            for (long, short) in pairs {
                self.require(long, short, node);
            }
        }
        // What its trait predicates' selections require.
        self.callable_uses(node, def, &args, targs);
        self.written = written;
        self.use_needs(node, &args, targs);
        self.written = valuepath::Written::default();
        if let Some(base) = base {
            let b = self.eval(base, None);
            if b.ty == NEVER {
                self.reachable = false;
            }
            // The base is read only for the fields not given.
            let reads = self.update_fields(node, base, b.ty, (&args, targs), &mut given);
            all_constant &= !reads || self.constant_use(b.place);
        }
        Val {
            ty,
            place: constant(all_constant),
        }
    }

    /// Relates each field a struct update reads from its base (of type
    /// `base_ty`) to the result's field under `args`; whether it reads
    /// any.
    fn update_fields(
        &mut self,
        node: NodeId,
        base: NodeId,
        base_ty: RTy,
        (args, targs): (&[Rg], ty::List),
        given: &mut [u32],
    ) -> bool {
        let typed = self.rx.typed;
        given.sort_unstable();
        let TyKind::Adt {
            args: from,
            targs: from_targs,
            ..
        } = self.rx.rt.kind(base_ty)
        else {
            return true;
        };
        let from = self.rx.region_args(from);
        let adt = super::node_type(typed, self.file, node)
            .and_then(|t| typed.adts.template_of_ty(&typed.types, t));
        let Some(adt) = adt else {
            return true;
        };
        let variant = typed.adts.adts[adt as usize].first;
        let fields = typed.adts.variants[variant as usize];
        let mut reads = false;
        for index in fields.first..fields.first + fields.count {
            if given.binary_search(&index).is_ok() {
                continue;
            }
            reads = true;
            let read = self.field_at(node, index, &from, from_targs);
            let written = self.field_at(node, index, args, targs);
            self.rx.relate(read, written, Variance::Co, base.index());
        }
        reads
    }

    /// An `if` chain. A target passes into every branch (rustc coerces
    /// each branch to the expectation); without one the branches join.
    /// Starts holding the leaf coercions of a join toward a reference
    /// target; the previous holder is returned. Performs the held leaf
    /// coercions in branch order (numbering their regions so,
    /// `shared-call-reborrow/branches`) and restores the previous holder.
    /// Their requirements are then ordered last branch first: of tied
    /// paths into the target the reference blames the last branch's (`if c
    /// {x} else {x}` as `&'static u8` at the second `x`,
    /// `quantified-dispatch/local-as-static`), a shorter path still first
    /// (`if c {x} else {&*x}` at the first). A join's branch, evaluated
    /// toward `target` (extending, and with the hint, when the join is).
    /// The value of a join whose branches are evaluated: the target, or
    /// the branches' join. It is constant when exactly one branch
    /// completes, with a constant (rustc promotes a temporary assigned
    /// once). The join of branches coerced to a reference target (fixture
    /// `declarations/enum-pattern`): once every branch is coerced, their
    /// leaf types join in a fresh copy of the first's, and each live
    /// reference leaf also reborrows into it. The join is a sink: the
    /// branches' own coercions carry the target's requirements. The join
    /// of a loop's breaks toward reference target `t`: the loop's merge
    /// type, a fresh copy of the target outliving it, then the breaks'
    /// leaf join as an `if`'s, even of a single break; the breaks' held
    /// coercions follow (`shared-call-reborrow/loop.rs`: three variables
    /// between the target and the break's reborrow, the first live with
    /// the target). The common type of branches without a reference
    /// target: a fresh copy of the hint or of the first's, which each
    /// distinct branch type reaches. A branch type checking reborrowed
    /// into the join (a match's later arm, [`crate::types`]' open join) is
    /// coerced into it from its place in `places`, after the join's own
    /// regions (the reference: `match c { true => &*a, false => &*b }`
    /// numbers both arms' borrows, the join, then the second's reborrow).
    /// A type annotation's region type: type checking's lowered type with
    /// its item parameters as universals and its fresh regions as
    /// variables, `_` a hole.
    fn annotation(&mut self, node: NodeId, depth: u32) -> RTy {
        // One whose projections type checking normalized keeping
        // regions.
        if depth == 0
            && let Some(ty) = self.annotation_norm(node)
        {
            return ty;
        }
        if !self.has_hole_syntax(node) {
            let typed = self.rx.typed;
            let Some(ty) = super::node_type(typed, self.file, node) else {
                return UNIT;
            };
            let inferred = self.inferred_lifetimes(node);
            let annotated = &mut self.annotated;
            let g = &mut self.rx.g;
            let unwritten = &mut self.inferred;
            let mut keys: FxMap<u32, Rg> = FxMap::default();
            // An inferred argument (`Option<_>`) can be a type type
            // checking names without its regions, a closure's or an
            // aggregate's.
            let rt = &mut self.rx.rt;
            (rt.fill, rt.fill_adts) = (inferred.is_some(), inferred.is_some());
            let annotated_ty = rt.import(&typed.types, ty, &mut |r, d| {
                // An inferred argument's regions are the value's own in
                // type checking (a moved parameter's universal, a
                // literal's `'static`); rustc's user type takes fresh
                // ones, one per region type checking unified.
                if let Some(written) = &inferred {
                    if r == Region::AUTOREF {
                        return rty::region(g.var());
                    }
                    let key = match r.as_bound() {
                        Some((at, index)) if at == d + depth && !written.contains(&index) => {
                            Some(index)
                        }
                        _ if r == Region::STATIC && !written.contains(&u32::MAX) => Some(u32::MAX),
                        _ => None,
                    };
                    if let Some(key) = key {
                        let rg = *keys.entry(key).or_insert_with(|| g.var());
                        unwritten.insert(rg, ());
                        return rty::region(rg);
                    }
                }
                map_region(r, d + depth, annotated, g)
            });
            (rt.fill, rt.fill_adts) = (false, false);
            return annotated_ty;
        }
        let typed = self.rx.typed;
        let own = super::node_type(typed, self.file, node).map(|ty| typed.types.kind(ty));
        match self.ast.node(node).kind {
            Kind::InferType => self.rx.rt.hole,
            Kind::Group(inner) => self.annotation(inner, depth),
            Kind::Type { flavor, children } => {
                let children: Vec<NodeId> = self
                    .ast
                    .list(children)
                    .iter()
                    .map(|&raw| NodeId::from_index(raw))
                    .collect();
                let last = *children.last().expect("type children");
                let kind = match (flavor, own) {
                    (TyFlavor::Tuple, _) => {
                        let items: Vec<RTy> = children
                            .iter()
                            .map(|&c| self.annotation(c, depth))
                            .collect();
                        return self.rx.rt.t.tuple(&items);
                    }
                    (TyFlavor::Slice, _) => TyKind::Slice(self.annotation(children[0], depth)),
                    (TyFlavor::Array, Some(TyKind::Array { len_lo, len_hi, .. })) => {
                        TyKind::Array {
                            elem: self.annotation(children[0], depth),
                            len_lo,
                            len_hi,
                        }
                    }
                    (TyFlavor::Array, Some(TyKind::ArrayN { len, .. })) => TyKind::ArrayN {
                        elem: self.annotation(children[0], depth),
                        len: self.import_type(len, &mut false),
                    },
                    (TyFlavor::PointerConst | TyFlavor::PointerMut, _) => TyKind::Pointer {
                        mutable: flavor == TyFlavor::PointerMut,
                        pointee: self.annotation(last, depth),
                    },
                    (TyFlavor::NotNull | TyFlavor::PatRange, Some(TyKind::Pattern { pat, .. })) => {
                        TyKind::Pattern {
                            base: self.annotation(children[0], depth),
                            pat,
                        }
                    }
                    (TyFlavor::Ref | TyFlavor::RefMut, Some(TyKind::Reference { region, .. })) => {
                        let annotated = &mut self.annotated;
                        let region = map_region(region, depth, annotated, &mut self.rx.g);
                        TyKind::Reference {
                            mutable: flavor == TyFlavor::RefMut,
                            region,
                            referent: self.annotation(last, depth),
                        }
                    }
                    _ => return self.rx.rt.hole,
                };
                self.rx.rt.t.intern(kind)
            }
            Kind::FunctionType(id) => {
                let fn_ty = *self.ast.fn_type(id);
                let Some(TyKind::Function {
                    binders, is_unsafe, ..
                }) = own
                else {
                    return self.rx.rt.hole;
                };
                let params: Vec<NodeId> = self
                    .ast
                    .list(fn_ty.params)
                    .iter()
                    .map(|&raw| NodeId::from_index(raw))
                    .collect();
                let mut types = Vec::with_capacity(params.len());
                for p in params {
                    let ty_node = match self.ast.node(p).kind {
                        Kind::FieldDef(field) => self.ast.field(field).ty,
                        _ => p,
                    };
                    types.push(self.annotation(ty_node, depth + 1));
                }
                let result = match fn_ty.result {
                    Some(result) => self.annotation(result, depth + 1),
                    None => UNIT,
                };
                self.rx
                    .rt
                    .t
                    .function(u32::from(binders), &types, result, is_unsafe)
            }
            _ => self.rx.rt.hole,
        }
    }

    /// For type syntax with a `_` among a path's arguments (`Pair<_>`,
    /// `S<'a, _>`) or an object's, the universal indices of the lifetimes
    /// it writes (`u32::MAX` for `'static`).
    fn inferred_lifetimes(&self, node: NodeId) -> Option<Vec<u32>> {
        let text = &self.rx.k.files[self.file as usize].text;
        let mut written = Vec::new();
        let mut inferred = false;
        let mut stack = vec![node];
        while let Some(node) = stack.pop() {
            let list = |list: ListId| self.ast.list(list).iter().map(|&r| NodeId::from_index(r));
            match self.ast.node(node).kind {
                Kind::InferType => inferred = true,
                Kind::Name => {
                    let name = &text[self.ast.node(node).span.range()];
                    if name == "'static" {
                        written.push(u32::MAX);
                    } else if name.starts_with('\'') && name != "'_" {
                        let def = self.rx.typed.ref_of(self.file, node, Ns::Lifetime);
                        if let Some(index) = def.and_then(|def| self.universal_of(def)) {
                            written.push(index as u32);
                        }
                    }
                }
                Kind::Group(inner) => stack.push(inner),
                Kind::Type { children, .. } => stack.extend(list(children)),
                Kind::Path { segments, .. } => stack.extend(list(segments)),
                Kind::Applied { args, output, .. } => {
                    stack.extend(list(args));
                    stack.extend(output);
                }
                // An object's (`&dyn A<_>`, `Box<dyn Iterator<Item = _>>`).
                Kind::TraitType { bounds, .. } => stack.extend(list(bounds)),
                Kind::Bound { value, .. } => stack.push(value),
                Kind::Constraint { eq, .. } => stack.extend(eq),
                Kind::FunctionType(id) => {
                    let fn_ty = *self.ast.fn_type(id);
                    for p in list(fn_ty.params) {
                        match self.ast.node(p).kind {
                            Kind::FieldDef(field) => stack.push(self.ast.field(field).ty),
                            _ => stack.push(p),
                        }
                    }
                    stack.extend(fn_ty.result);
                }
                _ => {}
            }
        }
        inferred.then_some(written)
    }

    /// Whether type syntax holds a `_`.
    fn has_hole_syntax(&self, node: NodeId) -> bool {
        let mut stack = vec![node];
        while let Some(node) = stack.pop() {
            match self.ast.node(node).kind {
                Kind::InferType => return true,
                Kind::Group(inner) => stack.push(inner),
                Kind::Type { children, .. } => stack.extend(
                    self.ast
                        .list(children)
                        .iter()
                        .map(|&r| NodeId::from_index(r)),
                ),
                Kind::FunctionType(id) => {
                    let fn_ty = *self.ast.fn_type(id);
                    for &raw in self.ast.list(fn_ty.params) {
                        match self.ast.node(NodeId::from_index(raw)).kind {
                            Kind::FieldDef(field) => stack.push(self.ast.field(field).ty),
                            _ => stack.push(NodeId::from_index(raw)),
                        }
                    }
                    if let Some(result) = fn_ty.result {
                        stack.push(result);
                    }
                }
                _ => {}
            }
        }
        false
    }
}

/// An annotation region: an item parameter at its own level is its
/// universal, a type checking fresh region its variable (created on
/// first sight).
fn map_region(
    r: Region,
    depth: u32,
    annotated: &mut FxMap<u32, Rg>,
    g: &mut graph::Graph,
) -> Region {
    if let Some((d, index)) = r.as_bound() {
        // A lifetime the body has no universal for (an impl's, in an
        // associated constant's initializer) is `'static`, as
        // [`Walk::import_type`] takes it (`const K: usize = { let _f =
        // id::<T::Out>; 0 };` under `impl<'a, T: A<'a>>` indexed past
        // the body's aliases).
        return match d == depth {
            true if index < g.universals => rty::region(graph::universal(index)),
            true => Region::STATIC,
            false => r,
        };
    }
    match r.as_var() {
        Some(id) => {
            let rg = *annotated.entry(id).or_insert_with(|| g.var());
            rty::region(rg)
        }
        None => r,
    }
}

/// The place of a value computed from operands: constant (eligible
/// for promotion) when every operand is (rustc's promotable rvalues).
fn constant(constant: bool) -> Place {
    if constant { Place::Const } else { Place::Local }
}

fn is_universal(rg: Rg) -> bool {
    rg >> 28 == 1
}

fn universal_index(rg: Rg) -> usize {
    (rg & ((1 << 28) - 1)) as usize
}

/// Whether type text names a lifetime other than `'_`
/// (a `'x` not closed as a character literal).
fn names_lifetime(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut at = 0;
    while let Some(off) = text[at..].find('\'') {
        let start = at + off + 1;
        let end = start
            + bytes[start..]
                .iter()
                .take_while(|&&b| b == b'_' || b.is_ascii_alphanumeric())
                .count();
        let name = &text[start..end];
        let literal = bytes.get(end) == Some(&b'\'');
        if !literal && !name.is_empty() && name != "_" {
            return true;
        }
        at = if literal { end + 1 } else { end.max(start) };
    }
    false
}
