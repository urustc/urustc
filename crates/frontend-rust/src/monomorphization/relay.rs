//! Direct calls through relays: an imported generic function marked
//! `#[inline]` that only passes its arguments unchanged to another
//! function and returns its result. A client compiled apart calls the
//! relay's target itself, at every optimization level and whatever its
//! provider was built with: the relay is recognized by its instance's
//! body, which the library's ordinary metadata carries. The instance
//! stays for the relay's other uses (a function pointer to it).
//!
//! An instance is a relay when its body is one path that reads each
//! parameter once, in order, as the arguments of its one call and returns
//! the call's result. The two functions then take and return the same
//! types by the same calling convention, and nothing is destroyed: the
//! parameters moved into the call. A whole reborrow (`&mut *s`) passes
//! the same reference.

use super::Walk;
use crate::bodies::{BodyKind, Place, ProjKind, Role, Rvalue, StmtKind, Term};
use crate::lints::linkage::{HINT_ALWAYS, HINT_INLINE, HINT_NEVER};
use crate::metadata::Decl;
use crate::names::{DefKind, FxMap, NONE};
use crate::types::ty::{self, TyId, TyKind};

/// A call: its body's first value and its own, indices of the crate's.
#[derive(Clone, Copy)]
pub(super) struct Call {
    pub start: u32,
    pub at: u32,
}

/// What a value of a relay's body holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    Parameter(u32),
    Function,
    Result,
    Unit,
}

/// Per instance, the last call its chain of relays makes; none for an
/// instance that is no relay.
type Ends = FxMap<u32, Option<Call>>;

impl Walk<'_> {
    /// Makes each direct call of a relay a call of the function its chain
    /// of relays ends at.
    pub(super) fn forward_relays(&mut self) {
        let mut ends = Ends::default();
        for call in std::mem::take(&mut self.direct_calls) {
            if let Some(end) = self.chain_end(&mut ends, call) {
                self.retarget(call, end);
            }
        }
    }

    /// The last call of the chain of relays call `call` starts, if it
    /// calls one.
    fn chain_end(&self, ends: &mut Ends, call: Call) -> Option<Call> {
        let (mut at, mut end) = (call, None);
        let mut path = Vec::new();
        while let Some(i) = self.called_instance(at) {
            if let Some(&known) = ends.get(&i) {
                // (No end is known of one on this path: a cycle's calls
                // may start at any of its relays.)
                end = known.or(end);
                break;
            }
            ends.insert(i, None);
            let Some(next) = self.relayed_call(i) else {
                break;
            };
            path.push(i);
            (at, end) = (next, Some(next));
        }
        for i in path {
            ends.insert(i, end);
        }
        end
    }

    /// Makes call `call` one of the function call `end` calls, whose
    /// types are the same.
    fn retarget(&mut self, call: Call, end: Call) {
        let (Some((v, _)), Some((target, signature))) =
            (self.callee_value(call), self.callee_value(end))
        else {
            return;
        };
        self.b.values[v as usize] = self.b.values[target as usize];
        if let Rvalue::Call { signature: own, .. } = &mut self.b.values[call.at as usize].rvalue {
            *own = signature;
        }
        match self.out.of_value.get(&target).copied() {
            Some(i) => self.out.of_value.insert(v, i),
            None => self.out.of_value.remove(&v),
        };
    }

    /// Call `call`'s callee value, an index of the crate's, and its
    /// signature.
    fn callee_value(&self, call: Call) -> Option<(u32, TyId)> {
        match self.b.values[call.at as usize].rvalue {
            Rvalue::Call {
                callee, signature, ..
            } => Some((call.start + callee, signature)),
            _ => None,
        }
    }

    /// The instance call `call` names by its function.
    fn called_instance(&self, call: Call) -> Option<u32> {
        let (v, _) = self.callee_value(call)?;
        match self.b.values[v as usize].rvalue {
            Rvalue::Function(_) => self.out.of_value.get(&v).copied(),
            _ => None,
        }
    }

    /// The call that instance `i`'s body passes its arguments on to, if
    /// it is a relay.
    fn relayed_call(&self, i: u32) -> Option<Call> {
        let instance = self.out.instances[i as usize];
        let (def, at) = (instance.def, instance.body);
        if at == NONE || !self.k.imported.contains(def) {
            return None;
        }
        let hints = self.k.imported.hints(def);
        if hints & (HINT_INLINE | HINT_ALWAYS) == 0 || hints & HINT_NEVER != 0 {
            return None;
        }
        let call = self.only_call(at as usize)?;
        self.relays_to(def, at as usize, call).then_some(call)
    }

    /// The call that body `at` passes its parameters to, each once and in
    /// order, and whose result it returns, doing nothing else.
    fn only_call(&self, at: usize) -> Option<Call> {
        let record = &self.b.bodies[at];
        let [locals, values, _, blocks, _] = self.b.ranges(at);
        let parameters = locals.len();
        // At most a read or a reborrow and its conversion of each
        // parameter and of the result, the callee, the call and two units.
        if values.len() > 3 * (parameters + 2)
            || (self.b.locals[locals].iter()).any(|l| !matches!(l.role, Role::Parameter(_)))
        {
            return None;
        }
        let mut held: Vec<Option<Held>> = vec![None; values.len()];
        let mut call = None;
        let mut block = 0;
        // (A path enters a block once.)
        for _ in blocks.clone() {
            let b = self.b.blocks[blocks.start + block as usize];
            for s in &self.b.stmts[b.first as usize..b.end as usize] {
                let v = match s.kind {
                    StmtKind::Live(_)
                    | StmtKind::Dead(_)
                    | StmtKind::EndStorage { .. }
                    | StmtKind::Project(_)
                    | StmtKind::Drop { .. } => continue,
                    StmtKind::Value(v) => v,
                    _ => return None,
                };
                let what = match self.b.values[values.start + v as usize].rvalue {
                    Rvalue::Unit => Held::Unit,
                    Rvalue::Function(_) => Held::Function,
                    Rvalue::Constrain(of) => held[of as usize]?,
                    Rvalue::Read(place) => self.held(at, &held, place)?,
                    Rvalue::Borrow(Place::Projection(p)) => {
                        let p = self.b.projections[(record.projections + p) as usize];
                        match p.kind {
                            ProjKind::Deref { .. } => self.held(at, &held, p.base)?,
                            _ => return None,
                        }
                    }
                    Rvalue::Call { callee, args, .. } => {
                        let first = args as usize + 1;
                        let count = self.b.args[args as usize] as usize;
                        let args = &self.b.args[first..first + count];
                        let ordered = (args.iter().enumerate())
                            .all(|(n, &a)| held[a as usize] == Some(Held::Parameter(n as u32)));
                        if call.is_some()
                            || held[callee as usize] != Some(Held::Function)
                            || count != parameters
                            || !ordered
                        {
                            return None;
                        }
                        let start = values.start as u32;
                        call = Some(Call {
                            start,
                            at: start + v,
                        });
                        Held::Result
                    }
                    _ => return None,
                };
                held[v as usize] = Some(what);
            }
            block = match b.term {
                Term::Jump(next) | Term::Unwind { next, .. } | Term::Cleanup { next, .. } => next,
                Term::Return(v) => {
                    // (A unit result is every unit value.)
                    let returned = match held[v as usize]? {
                        Held::Result => true,
                        Held::Unit => record.result == ty::UNIT,
                        _ => false,
                    };
                    // A moved parameter's drop destroys nothing.
                    return call.filter(|_| returned && self.cleanup_roots(at as u32).is_empty());
                }
                _ => return None,
            };
        }
        None
    }

    /// What `place`, a whole local or temporary of body `at`, holds.
    fn held(&self, at: usize, values: &[Option<Held>], place: Place) -> Option<Held> {
        match place {
            Place::Local(l) => {
                let l = self.b.bodies[at].locals + l;
                match self.b.locals[l as usize].role {
                    Role::Parameter(n) => Some(Held::Parameter(n)),
                    _ => None,
                }
            }
            Place::Temporary(v) => values[v as usize],
            _ => None,
        }
    }

    /// Whether call `call` of `def`'s instance body `at` is of a function
    /// that takes what `def` does as `def` does: the same types by the
    /// same calling convention, no caller location that `def` does not
    /// pass on, and no target features `def`'s caller may lack.
    fn relays_to(&self, def: u32, at: usize, call: Call) -> bool {
        let (Some((v, called)), BodyKind::Function { signature }) =
            (self.callee_value(call), self.b.bodies[at].kind)
        else {
            return false;
        };
        let types = &self.typed.types;
        let shape = |ty| match types.kind(ty) {
            TyKind::Function {
                c_abi,
                params,
                result,
                ..
            } => Some((c_abi, params, result)),
            _ => None,
        };
        let TyKind::FnItem {
            def: target, sig, ..
        } = types.kind(self.b.values[v as usize].ty)
        else {
            return false;
        };
        let conv = |ty| shape(ty).map(|(conv, ..)| conv);
        let tracked = |def| self.typed.callers.tracked.contains_key(&def);
        // (A variadic body relays none of its caller's further arguments.)
        shape(signature).is_some_and(|(conv, ..)| !conv.is_variadic())
            && shape(signature) == shape(called)
            && conv(signature) == conv(sig)
            && self.is_called_function(v, target)
            && (tracked(def) || !tracked(target))
            && !self.takes_features(def)
            && !self.takes_features(target)
    }

    /// Whether callee value `v` of function `def` calls a body or a
    /// symbol: no intrinsic, constructor or object's method.
    fn is_called_function(&self, v: u32, def: u32) -> bool {
        match self.out.of_value.get(&v) {
            Some(&i) => {
                self.out.instances[i as usize].body != NONE && !self.out.adapters.contains_key(&i)
            }
            None => {
                self.k.defs[def as usize].kind == DefKind::Function
                    && !self.typed.traits.member_of.contains_key(&def)
                    && !self.k.is_intrinsic_fn(def)
                    && !crate::lower::declared_intrinsic(self.k, def)
                    && def != self.typed.drop_glue
            }
        }
    }

    /// Whether imported function `def` has target features of its own.
    fn takes_features(&self, def: u32) -> bool {
        matches!(
            self.k.imported.decl(def),
            Some((
                _,
                Decl::Function {
                    features: Some(_),
                    ..
                }
            ))
        )
    }
}
