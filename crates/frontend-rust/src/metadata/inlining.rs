//! Small functions expanded in the bodies a library publishes.
//!
//! A function of the standard library mostly calls smaller ones, down to
//! `NonNull::cast` and `mem::transmute`. A client that instantiates it
//! instantiates each of those too, for every type, and an unoptimized one
//! calls them all. So an optimized provider expands the small ones where
//! they are called before it publishes its bodies, once for all clients
//! (rustc's MIR inliner does it for the same reason). The provider's own
//! code is compiled from its bodies as written.
//!
//! A body is expanded after those it calls, so a callee is whole when it is
//! spliced into a caller. A call inside a cycle of calls stays where the
//! cycle was entered. Another crate's bodies arrive expanded.
//!
//! A call goes on into the callee's blocks. A parameter that is read once,
//! or only through its fields and referent, is the argument's value; any
//! other is a local that holds it ([`Held`]). The result is the value that
//! the callee returns, or that of a local where it returns in several
//! places. What unwinds out of the callee goes on in the call's cleanup.
//!
//! A statement keeps the place it was written at ([`Body::nodes`]): a
//! caller location, a failed check and a promoted borrow are those of the
//! function it comes from. What a function that tracks its caller calls
//! reports the call instead, so its calls take the place of the one that it
//! replaces. The body of such a function reports its caller's throughout,
//! and one that reports its own places is not expanded there.
//!
//! A constant may run the body of a `const fn`, where the library checks what
//! its unsafe functions require. A program does not, so its functions take
//! another version of that body, without the checks ([`Time`]).

mod decide;
mod draft;
mod reduce;
mod splice;

use std::rc::Rc;

use crate::bodies::{
    Block, Bodies, BodyKind, IMPORTED_FILE, Local, Projection, Rvalue, Stmt, StmtKind, Term, Value,
    ViewBind,
};
use crate::lints::linkage::{HINT_ALWAYS, HINT_COLD, HINT_INLINE, HINT_NEVER, Linkage};
use crate::names::{Crate, DefKind, FxMap, NONE};
use crate::types::conv::Conv;
use crate::types::ty::{TyId, TyKind};
use crate::types::{self, Scalar, Typed};
use decide::Time;
use draft::{Draft, Source};

/// The most an expanded function costs ([`Body::cost`]): one without a
/// hint, and one marked `#[inline]`.
const COST: u32 = 8;
const INLINE_COST: u32 = 16;
/// The most a body grows by.
const GROWTH: u32 = 400;
/// How far other crates' bodies are expanded for a program in one another,
/// and the most that one costs before.
const DEPTH: u32 = 8;
const PROGRAM_COST: u32 = 64;

/// A published body: a template's arenas
/// ([`crate::bodies::Template`]), each index relative to the body.
#[derive(Clone, Default)]
pub struct Body {
    pub locals: Vec<Local>,
    pub values: Vec<Value>,
    pub scalars: Vec<Scalar>,
    pub args: Vec<u32>,
    pub stmts: Vec<Stmt>,
    pub blocks: Vec<Block>,
    pub projections: Vec<Projection>,
    pub view_binds: Vec<ViewBind>,
    /// The file and node each statement node, from 1, was written at.
    pub nodes: Vec<(u32, u32)>,
    /// The file and literal of each text value.
    pub texts: Vec<(u32, u32)>,
    /// What an instance costs where it is called: about its instructions,
    /// a call's and its arguments' several.
    cost: u32,
    /// Whether it has an unwind edge.
    unwinds: bool,
    /// Whether it may not be spliced: it guards or suspends, or runs
    /// assembly.
    whole: bool,
    reports: Reports,
}

/// What of a body reports the place it is at.
#[derive(Clone, Copy, Default)]
struct Reports {
    /// The call of a function that tracks its caller, or may.
    calls: bool,
    /// A check that may fail.
    checks: bool,
    /// Arithmetic that may overflow, which is checked or not as
    /// [`Overflow`] has it.
    overflows: bool,
}

/// Whether a body's arithmetic checks overflow.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Overflow {
    Checked,
    Wraps,
    /// As its client's does.
    Inherits,
}

/// The expanded bodies, by their number.
pub type Expanded = FxMap<u32, Rc<Body>>;

/// What the expansion needs to know beside the crate's bodies.
pub struct Request<'a> {
    /// The number of the crate's own bodies, before its instances.
    pub count: usize,
    pub linkage: &'a Linkage,
    /// Coherence head flags of local items (`HEAD_FUNDAMENTAL`).
    pub coherence: &'a FxMap<u32, u8>,
    /// By own body, whether its arithmetic checks overflow as its client's.
    pub inherits: &'a [bool],
    /// Whether the crate checks overflow.
    pub checks: bool,
}

/// The body that calls are expanded in.
#[derive(Clone, Copy)]
struct Caller {
    owner: u32,
    overflow: Overflow,
    /// Whether it tracks its caller.
    tracks: bool,
    time: Time,
}

/// A function that a call is expanded to.
struct Callee {
    body: Rc<Body>,
    targs: Vec<TyId>,
    tracks: bool,
}

struct Pass<'a> {
    k: &'a Crate,
    typed: &'a mut Typed,
    b: &'a Bodies,
    request: Request<'a>,
    /// The body of each function the crate defines.
    body_of: FxMap<u32, u32>,
    /// The crate's expanded bodies, and other crates'.
    done: Expanded,
    imported: FxMap<u32, Option<Rc<Body>>>,
    /// Those of the crate's `const fn`s as a program runs them, and other
    /// crates'.
    program: Expanded,
    imported_program: FxMap<u32, Rc<Body>>,
    /// How many of those it is within.
    depth: u32,
    members: FxMap<(u32, TyId), Option<TyId>>,
}

/// The bodies of `b` with their small calls expanded, by body.
pub fn expand(k: &Crate, typed: &mut Typed, b: &Bodies, request: Request<'_>) -> Expanded {
    let mut body_of = FxMap::default();
    for (at, body) in b.bodies[..request.count].iter().enumerate() {
        if published(b, at) && body.closure == NONE {
            body_of.insert(body.def, at as u32);
        }
    }
    let mut pass = Pass {
        k,
        typed,
        b,
        request,
        body_of,
        done: Expanded::default(),
        imported: FxMap::default(),
        program: Expanded::default(),
        imported_program: FxMap::default(),
        depth: 0,
        members: FxMap::default(),
    };
    for at in pass.callees_first() {
        pass.expand_body(at);
    }
    pass.done
}

/// Whether function `def` is an intrinsic, which an instance's own
/// instructions do.
fn free(k: &Crate, typed: &Typed, def: u32) -> bool {
    k.is_intrinsic_fn(def) || crate::lower::intrinsic_decl(k, typed, def)
}

/// Whether function `def` is an intrinsic that never unwinds.
fn quiet(k: &Crate, typed: &Typed, def: u32) -> bool {
    crate::lower::intrinsic_decl(k, typed, def)
        && k.name(k.defs[def as usize].name) != "const_eval_select"
}

/// Whether body `at` is a function's or a closure's of the crate's own.
fn published(b: &Bodies, at: usize) -> bool {
    let body = &b.bodies[at];
    matches!(body.kind, BodyKind::Function { .. })
        && body.inline == NONE
        && body.source.0 < IMPORTED_FILE
}

impl Pass<'_> {
    /// The crate's functions and closures, each after those it calls.
    fn callees_first(&mut self) -> Vec<usize> {
        let mut order = Vec::new();
        let mut seen = vec![false; self.request.count];
        let mut stack: Vec<(usize, Vec<usize>)> = Vec::new();
        for root in 0..self.request.count {
            if !published(self.b, root) || std::mem::replace(&mut seen[root], true) {
                continue;
            }
            stack.push((root, self.calls(root)));
            while let Some((at, calls)) = stack.last_mut() {
                match calls.pop() {
                    Some(callee) if std::mem::replace(&mut seen[callee], true) => {}
                    Some(callee) => {
                        let calls = self.calls(callee);
                        stack.push((callee, calls));
                    }
                    None => {
                        order.push(*at);
                        stack.pop();
                    }
                }
            }
        }
        order
    }

    /// The crate's own functions that body `at` names.
    fn calls(&mut self, at: usize) -> Vec<usize> {
        let owner = self.b.bodies[at].def;
        let values = &self.b.values[self.b.values_of(at)];
        let own = |value: &Value| {
            let item = self.item(owner, value)?;
            let TyKind::FnItem { def, .. } = self.typed.types.kind(item) else {
                return None;
            };
            self.body_of.get(&def).map(|&at| at as usize)
        };
        values.iter().filter_map(own).collect()
    }

    /// The function item that function value `value` is at every instance:
    /// for a trait's member, that of the implementation it selects.
    fn item(&mut self, caller: u32, value: &Value) -> Option<TyId> {
        let Rvalue::Function(def) = value.rvalue else {
            return None;
        };
        if !self.typed.traits.member_of.contains_key(&def) {
            return Some(value.ty);
        }
        if let Some(&known) = self.members.get(&(caller, value.ty)) {
            return known;
        }
        let k = self.k;
        let coherence = self.request.coherence;
        let is_fundamental = |d: u32| {
            k.imported.fundamental(d)
                || coherence
                    .get(&d)
                    .is_some_and(|&f| f & super::HEAD_FUNDAMENTAL != 0)
        };
        let member = self
            .typed
            .settled_member(k, caller, value.ty, &is_fundamental);
        self.members.insert((caller, value.ty), member);
        member
    }

    fn expand_body(&mut self, at: usize) {
        let load = |b: &Bodies| Draft::load(&Source::own(b, at));
        let Some(draft) = load(self.b) else {
            return;
        };
        let own = &self.b.bodies[at];
        let constant = types::is_const_fn(self.k, self.typed, own.def);
        let mut caller = Caller {
            owner: own.def,
            overflow: self.overflow(self.request.inherits[at], self.request.checks),
            tracks: own.closure == NONE && self.tracks(own.def),
            time: if constant { Time::Any } else { Time::Program },
        };
        let mut body = self.expand(draft, caller);
        if constant && own.closure == NONE {
            let mut version = |time| {
                caller.time = time;
                let body = self.expand(load(self.b)?, caller);
                Some(Rc::new(body))
            };
            let program = version(Time::Program).expect("it loaded before");
            // One that always answers the same needs no more than that.
            if let Some(answer) = program.answer()
                && version(Time::Constant).is_some_and(|body| body.answer() == Some(answer))
            {
                body = Body::clone(&program);
            }
            self.program.insert(at as u32, program);
        }
        self.done.insert(at as u32, Rc::new(body));
    }

    /// `draft`, a body's of `caller`, with its small calls expanded.
    fn expand(&mut self, mut draft: Draft, caller: Caller) -> Body {
        let (k, typed) = (self.k, &*self.typed);
        draft.construct(typed, &|def| quiet(k, typed, def));
        draft.decide(k, typed, caller.time);
        draft.simplify(self.typed);
        let mut grown = 0;
        let mut block = 0;
        while block < draft.blocks.len() {
            let mut from = 0;
            while let Some((stmt, v)) = draft.next_call(block, from) {
                from = stmt + 1;
                let Some(callee) = self.callee(&draft, v, caller) else {
                    continue;
                };
                if grown + callee.body.cost > GROWTH {
                    continue;
                }
                let site = (block as u32, stmt, v);
                let Callee { body, targs, .. } = &callee;
                if let Some(next) =
                    splice::splice(self.typed, &mut draft, site, (body, callee.tracks), targs)
                {
                    grown += callee.body.cost;
                    from = next;
                }
            }
            block += 1;
        }
        draft.simplify(self.typed);
        self.finish(draft, caller.overflow)
    }

    fn finish(&self, draft: Draft, overflow: Overflow) -> Body {
        let mut body = draft.finish(&|def| free(self.k, self.typed, def));
        body.reports = self.reports(&body, overflow);
        body
    }

    fn overflow(&self, inherits: bool, checks: bool) -> Overflow {
        match (inherits, checks) {
            (true, _) => Overflow::Inherits,
            (false, true) => Overflow::Checked,
            (false, false) => Overflow::Wraps,
        }
    }

    /// How the arithmetic of function `def` checks overflow.
    fn overflow_of(&self, def: u32) -> Overflow {
        let imported = &self.k.imported;
        match (self.body_of.get(&def), imported.origin(def)) {
            (Some(&at), _) => {
                self.overflow(self.request.inherits[at as usize], self.request.checks)
            }
            (None, Some((provider, _))) => {
                let checks = imported.artifact(provider).link.checks;
                self.overflow(imported.inherits_checks(def), checks)
            }
            (None, None) => self.overflow(false, self.request.checks),
        }
    }

    /// What of `body` reports its place, whose arithmetic checks `overflow`.
    fn reports(&self, body: &Body, overflow: Overflow) -> Reports {
        let (traits, k) = (&self.typed.traits, self.k);
        let mut found = Reports::default();
        for s in &body.stmts {
            match s.kind {
                StmtKind::Value(v) => match body.values[v as usize] {
                    Value {
                        rvalue: Rvalue::Call { callee, .. },
                        ..
                    } => {
                        if let Rvalue::Function(def) = body.values[callee as usize].rvalue {
                            found.calls |= self.tracks(def)
                                || traits.member_of.contains_key(&def)
                                || crate::lower::caller_location(k, def);
                        }
                    }
                    value => {
                        let checks = |overflows| super::template::checks(value, overflows);
                        let (always, checked) = (checks(false), checks(true));
                        found.overflows |= checked && !always;
                        found.checks |= always || checked && overflow != Overflow::Wraps;
                    }
                },
                // An index checks its bound.
                StmtKind::Project(p) => {
                    let kind = body.projections[p as usize].kind;
                    found.checks |= kind.operands().next().is_some();
                }
                _ => {}
            }
        }
        found
    }

    fn tracks(&self, def: u32) -> bool {
        self.typed.callers.tracked.contains_key(&def)
    }

    /// The function that call `v` of `draft` is expanded to, if it is a
    /// small one.
    fn callee(&mut self, draft: &Draft, v: u32, caller: Caller) -> Option<Callee> {
        let Rvalue::Call { callee, args, .. } = draft.values[v as usize].rvalue else {
            return None;
        };
        let item = self.item(caller.owner, &draft.values[draft.is(callee) as usize])?;
        let TyKind::FnItem {
            def, sig, targs, ..
        } = self.typed.types.kind(item)
        else {
            return None;
        };
        let TyKind::Function { c_abi, .. } = self.typed.types.kind(sig) else {
            return None;
        };
        if c_abi != Conv::Rust {
            return None;
        }
        let limit = self.limit(def)?;
        let body = self.body(def, caller.time)?;
        let count = draft.args[args as usize];
        if body.whole
            || body.cost > limit
            || !body.takes(count)
            || body.reports.overflows && self.overflow_of(def) != caller.overflow
        {
            return None;
        }
        // The checks of a function that tracks its caller report its call,
        // which is no place of a check.
        let (tracks, reports) = (self.tracks(def), body.reports);
        if match (caller.tracks, tracks) {
            (true, false) => reports.calls || reports.checks,
            (false, true) => reports.checks,
            _ => false,
        } {
            return None;
        }
        // One that is called as a value reports its definition.
        let args = &draft.args[args as usize + 1..=(args + count) as usize];
        if args.iter().any(|&arg| {
            let value = draft.values[draft.is(arg) as usize].rvalue;
            matches!(value, Rvalue::Function(def) if self.tracks(def))
        }) {
            return None;
        }
        Some(Callee {
            body,
            targs: self.typed.types.list(targs).to_vec(),
            tracks,
        })
    }

    /// The most the body of function `def` may cost to be expanded, or
    /// `None` for one that is always called.
    fn limit(&self, def: u32) -> Option<u32> {
        let (k, typed) = (self.k, &*self.typed);
        let d = k.defs.get(def as usize)?;
        let imported = &k.imported;
        if d.kind != DefKind::Function
            || def == typed.drop_glue
            || typed.defines_opaque(def)
            || typed.naked.contains_key(&def)
            || typed.fn_features.contains_key(&def)
            || typed.async_fns.contains_key(&def)
            || k.foreign.contains_key(&def)
            || k.is_intrinsic_fn(def)
            || crate::lower::intrinsic_decl(k, typed, def)
        {
            return None;
        }
        let hints = match self.body_of.contains_key(&def) {
            true => self.request.linkage.hints.get(&def).copied().unwrap_or(0),
            false => {
                imported.origin(def)?;
                imported.hints(def)
            }
        };
        if hints & (HINT_NEVER | HINT_COLD) != 0 {
            return None;
        }
        Some(match hints & (HINT_INLINE | HINT_ALWAYS) {
            0 => COST,
            _ => INLINE_COST,
        })
    }

    /// The body of function `def`, for a caller that runs at `time`.
    fn body(&mut self, def: u32, time: Time) -> Option<Rc<Body>> {
        let program = time == Time::Program;
        if let Some(at) = self.body_of.get(&def) {
            let version = self.program.get(at).filter(|_| program);
            return version.or_else(|| self.done.get(at)).cloned();
        }
        let body = self.import(def)?;
        if !program || !self.k.imported.const_fn(def) || body.cost > PROGRAM_COST {
            return Some(body);
        }
        if let Some(known) = self.imported_program.get(&def) {
            return Some(Rc::clone(known));
        }
        if self.depth == DEPTH {
            return Some(body);
        }
        // (Within itself, it is as its provider expanded it.)
        self.imported_program.insert(def, body);
        let caller = Caller {
            owner: def,
            overflow: self.overflow_of(def),
            tracks: self.tracks(def),
            time,
        };
        let draft = self.imported_draft(def)?;
        self.depth += 1;
        let body = Rc::new(self.expand(draft, caller));
        self.depth -= 1;
        self.imported_program.insert(def, Rc::clone(&body));
        Some(body)
    }

    fn imported_draft(&self, def: u32) -> Option<Draft> {
        let &at = self.typed.template_of.get(&def)?;
        let template = &self.typed.imported_templates[at as usize];
        Draft::load(&Source::imported(template, IMPORTED_FILE + at))
    }

    /// Another crate's function `def`, whose provider expanded it.
    fn import(&mut self, def: u32) -> Option<Rc<Body>> {
        if let Some(known) = self.imported.get(&def) {
            return known.clone();
        }
        self.typed.demand_body(def);
        let body = self.imported_draft(def);
        let body = body.map(|draft| Rc::new(self.finish(draft, self.overflow_of(def))));
        self.imported.insert(def, body.clone());
        body
    }
}

impl Body {
    /// Whether it takes `count` parameters, a variadic tail not among them.
    fn takes(&self, count: u32) -> bool {
        let is = |l: &Local, at| l.role == crate::bodies::Role::Parameter(at);
        let taken = (self.locals.iter())
            .filter(|l| matches!(l.role, crate::bodies::Role::Parameter(_)))
            .count();
        taken == count as usize && (0..count).all(|at| self.locals.iter().any(|l| is(l, at)))
    }

    /// The truth that it gives at every call and does nothing else for.
    fn answer(&self) -> Option<bool> {
        let &[
            Block {
                term: Term::Return(v),
                ..
            },
        ] = &self.blocks[..]
        else {
            return None;
        };
        if v == NONE {
            return None;
        }
        match (self.values[v as usize].rvalue, &self.stmts[..]) {
            (Rvalue::Scalar(at), &[_]) => match self.scalars[at as usize] {
                Scalar::Bool(answer) => Some(answer),
                _ => None,
            },
            _ => None,
        }
    }

    /// The file and node of statement node `node`.
    pub fn origin(&self, node: u32) -> (u32, u32) {
        self.nodes[node as usize - 1]
    }

    fn term_of(&self, block: u32) -> Term {
        self.blocks[block as usize].term
    }
}
