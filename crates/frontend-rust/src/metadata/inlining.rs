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
//! function it comes from.

mod draft;
mod splice;

use std::rc::Rc;

use crate::bodies::{
    Block, Bodies, BodyKind, IMPORTED_FILE, Local, Projection, Rvalue, Stmt, Term, Value, ViewBind,
};
use crate::lints::linkage::{HINT_ALWAYS, HINT_COLD, HINT_INLINE, HINT_NEVER, Linkage};
use crate::names::{Crate, DefKind, FxMap, NONE};
use crate::types::conv::Conv;
use crate::types::ty::{TyId, TyKind};
use crate::types::{Scalar, Typed};
use draft::{Draft, Source};

/// The most an expanded function costs ([`Body::cost`]): one without a
/// hint, and one marked `#[inline]`.
const COST: u32 = 8;
const INLINE_COST: u32 = 16;
/// The most a body grows by.
const GROWTH: u32 = 400;

/// A published body: a template's arenas
/// ([`crate::bodies::Template`]), each index relative to the body.
#[derive(Default)]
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
}

/// The expanded bodies, by their number.
pub type Expanded = FxMap<u32, Rc<Body>>;

/// What the expansion needs to know beside the crate's bodies.
pub struct Request<'a> {
    /// The number of the crate's own bodies, before its instances.
    pub count: usize,
    pub linkage: &'a Linkage,
    /// By own body, whether its arithmetic checks overflow as its client's.
    pub inherits: &'a [bool],
    /// Whether the crate checks overflow.
    pub checks: bool,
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
    };
    for at in pass.callees_first() {
        pass.expand_body(at);
    }
    pass.done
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
    fn callees_first(&self) -> Vec<usize> {
        let mut order = Vec::new();
        let mut seen = vec![false; self.request.count];
        let mut stack: Vec<(usize, std::ops::Range<usize>)> = Vec::new();
        for root in 0..self.request.count {
            if !published(self.b, root) || std::mem::replace(&mut seen[root], true) {
                continue;
            }
            stack.push((root, self.b.values_of(root)));
            while let Some((at, values)) = stack.last_mut() {
                let next = values.find_map(|v| match self.b.values[v].rvalue {
                    Rvalue::Function(def) => {
                        let &callee = self.body_of.get(&def)?;
                        (!seen[callee as usize]).then_some(callee as usize)
                    }
                    _ => None,
                });
                match next {
                    Some(callee) => {
                        seen[callee] = true;
                        stack.push((callee, self.b.values_of(callee)));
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

    fn expand_body(&mut self, at: usize) {
        let Some(mut draft) = Draft::load(&Source::own(self.b, at)) else {
            return;
        };
        draft.simplify();
        let inherits = self.request.inherits[at];
        let mut grown = 0;
        let mut block = 0;
        while block < draft.blocks.len() {
            let mut from = 0;
            while let Some((stmt, v)) = draft.next_call(block, from) {
                from = stmt + 1;
                let Some((callee, targs)) = self.callee(&draft, v, inherits) else {
                    continue;
                };
                if grown + callee.cost > GROWTH {
                    continue;
                }
                let site = (block as u32, stmt, v);
                if let Some(next) = splice::splice(self.typed, &mut draft, site, &callee, &targs) {
                    grown += callee.cost;
                    from = next;
                }
            }
            block += 1;
        }
        draft.simplify();
        self.done.insert(at as u32, Rc::new(draft.finish()));
    }

    /// The body that call `v` of `draft` is expanded to and its type
    /// arguments, if its function is a small one.
    fn callee(&mut self, draft: &Draft, v: u32, inherits: bool) -> Option<(Rc<Body>, Vec<TyId>)> {
        let Rvalue::Call { callee, args, .. } = draft.values[v as usize].rvalue else {
            return None;
        };
        let callee = draft.values[callee as usize];
        let (Rvalue::Function(def), TyKind::FnItem { sig, targs, .. }) =
            (callee.rvalue, self.typed.types.kind(callee.ty))
        else {
            return None;
        };
        let TyKind::Function { c_abi, .. } = self.typed.types.kind(sig) else {
            return None;
        };
        if c_abi != Conv::Rust {
            return None;
        }
        let limit = self.limit(def, inherits)?;
        let body = match self.body_of.get(&def) {
            Some(at) => Rc::clone(self.done.get(at)?),
            None => self.import(def)?,
        };
        let params = draft.args[args as usize];
        if body.whole || body.cost > limit || !body.takes(params) {
            return None;
        }
        Some((body, self.typed.types.list(targs).to_vec()))
    }

    /// The most the body of function `def` may cost to be expanded in one
    /// that `inherits` its client's overflow checks or does not, or `None`
    /// for one that is always called.
    fn limit(&self, def: u32, inherits: bool) -> Option<u32> {
        let (k, typed) = (self.k, &*self.typed);
        let d = k.defs.get(def as usize)?;
        let imported = &k.imported;
        // A trait's member is selected by each instance.
        if d.kind != DefKind::Function
            || def == typed.drop_glue
            || typed.traits.member_of.contains_key(&def)
            || typed.callers.tracked.contains_key(&def)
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
        let (hints, follows) = match self.body_of.get(&def) {
            Some(&at) => (
                self.request.linkage.hints.get(&def).copied().unwrap_or(0),
                self.request.inherits[at as usize],
            ),
            None => {
                let (c, _) = imported.origin(def)?;
                if imported.artifact(c).link.checks != self.request.checks {
                    return None;
                }
                (imported.hints(def), imported.inherits_checks(def))
            }
        };
        if hints & (HINT_NEVER | HINT_COLD) != 0 || follows != inherits {
            return None;
        }
        Some(match hints & (HINT_INLINE | HINT_ALWAYS) {
            0 => COST,
            _ => INLINE_COST,
        })
    }

    /// Another crate's function `def`, whose provider expanded it.
    fn import(&mut self, def: u32) -> Option<Rc<Body>> {
        if let Some(known) = self.imported.get(&def) {
            return known.clone();
        }
        self.typed.demand_body(def);
        let body = self.typed.template_of.get(&def).and_then(|&at| {
            let template = &self.typed.imported_templates[at as usize];
            let draft = Draft::load(&Source::imported(template, IMPORTED_FILE + at))?;
            Some(Rc::new(draft.finish()))
        });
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

    /// The file and node of statement node `node`.
    pub fn origin(&self, node: u32) -> (u32, u32) {
        self.nodes[node as usize - 1]
    }

    fn term_of(&self, block: u32) -> Term {
        self.blocks[block as usize].term
    }
}
