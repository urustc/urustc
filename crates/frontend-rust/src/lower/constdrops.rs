//! Destruction on the constant machine ([`super::machine`]): a type with a
//! `const` destructor is destroyed during evaluation as at run time.
//!
//! A `drop` statement runs its elaborated op ([`crate::drops`]) on the
//! place's storage, under the activation's drop flags; a call of core's
//! drop glue runs its referent's recipe. Both queue on their activation
//! what is left to destroy, the next last: each entry is a value and its
//! recipe, an aggregate's fields once its own destructor returned (which
//! may have changed an enum's variant), or a run of elements, so a long
//! array costs one entry. The activation runs its queue before its next
//! statement; a custom destructor is a call as any other.
//!
//! An object's destructor (through its table), a `Box`'s and a packed
//! field's are outside the machine.

use super::Lower;
use super::consteval::{Base, CPlace, EResult, Eval, NO_LEN, Raw, Stop, Value, push_len};
use super::data::{Permit, Target, Write};
use crate::bodies::Place;
use crate::configuration::Platform;
use crate::drops::{Op, RecipeKind};
use crate::lowered::is_instance;
use crate::names::NONE;
use crate::types::ty::{TyId, TyKind};

/// What an activation has left to destroy.
#[derive(Clone, Copy)]
pub(super) enum Pending {
    /// The value at a place through glue `.0`.
    Value(u32, CPlace),
    /// Its fields, its own destructor done.
    Fields(u32, CPlace),
    /// The array elements `next..end` at a place through glue `recipe`.
    Elements {
        recipe: u32,
        at: CPlace,
        next: u64,
        end: u64,
    },
}

/// What running one entry does next.
pub(super) enum Destroyed {
    Done,
    /// A destructor body to run on this `&mut self`.
    Call(usize, Value),
}

/// An activation's destruction state: its drop flags (none in most
/// bodies) and what is left to destroy, the next last.
#[derive(Default)]
pub(super) struct Drops {
    pub flags: Vec<bool>,
    pub queue: Vec<Pending>,
}

impl Drops {
    fn holds(&self, flag: u32) -> bool {
        flag == NONE || self.flags[flag as usize]
    }
}

impl Lower<'_> {
    /// The state of body `at` on entry.
    pub(super) fn const_drops(&self, at: usize) -> Drops {
        let mut drops = Drops::default();
        let count = self.plan.bodies.get(at).map_or(0, |b| b.flags);
        if count != 0 {
            drops.flags = vec![false; count as usize];
            self.const_flags(&mut drops, at, crate::drops::ENTRY);
        }
        drops
    }

    /// The flag stores after statement `stmt` of body `at` (or its entry).
    pub(super) fn const_flags(&self, drops: &mut Drops, at: usize, stmt: u32) {
        for e in self.plan.events_at(at, stmt) {
            drops.flags[e.flag as usize] = e.value;
        }
    }

    /// Queues the destructions of `drop` statement `stmt` of body `at` at
    /// `place`, of an activation at `e`.
    pub(super) fn const_drop(
        &mut self,
        (e, drops): (&mut Eval, &mut Drops),
        (at, stmt): (usize, u32),
        place: Place,
    ) -> EResult<()> {
        let Some(op) = self.plan.op(at, stmt) else {
            return Ok(());
        };
        self.home(e, place)?;
        let p = self.ev_place(e, place)?;
        let base = e.base(p.base);
        let first = drops.queue.len();
        let queued = self.queue_op((e, drops), CPlace { base, ..p }, op);
        if queued.is_err() {
            drops.queue.truncate(first);
        }
        drops.queue[first..].reverse();
        queued
    }

    /// Queues `op` on the value at `p`, in destruction order.
    fn queue_op(&mut self, (e, drops): (&Eval, &mut Drops), p: CPlace, op: Op) -> EResult<()> {
        let plan = self.plan;
        match op {
            Op::Whole { recipe, flag } => {
                if drops.holds(flag) {
                    drops.queue.push(Pending::Value(recipe, p));
                }
            }
            Op::Nothing => {}
            Op::Fields { first, end } | Op::Elements { first, end } => {
                for part in &plan.parts[first as usize..end as usize] {
                    self.queue_op((e, drops), within(p, part.offset), part.op)?;
                }
            }
            Op::Interval {
                lo,
                hi,
                recipe,
                flag,
            } => {
                if drops.holds(flag) {
                    drops.queue.push(Pending::Elements {
                        recipe,
                        at: p,
                        next: lo,
                        end: hi,
                    });
                }
            }
            Op::Variants { first, end, flag } => {
                if !drops.holds(flag) {
                    return Ok(());
                }
                let parts = &plan.parts[first as usize..end as usize];
                let Some(some) = parts.first() else {
                    return Ok(());
                };
                let adts = &self.typed.adts;
                let adt = adts.variants[some.offset as usize].adt;
                let t = adts.adts[adt as usize].ty;
                for part in parts {
                    if self.const_variant(e, part.offset as u32, p, t)? {
                        return self.queue_op((e, drops), p, part.op);
                    }
                }
            }
            Op::Box { .. } => return Err(Stop::Unsupported),
        }
        Ok(())
    }

    /// Whether the enum of type `t` at `p` holds variant `v`.
    fn const_variant(&mut self, e: &Eval, v: u32, p: CPlace, t: TyId) -> EResult<bool> {
        match self.sole_variant(t) {
            Some(only) => Ok(only == v),
            None => self.ev_is_variant(e, v, p, t),
        }
    }

    /// Queues what a call of drop glue through callee value `callee`
    /// (absolute) destroys at pointer `value`.
    pub(super) fn const_glue_call(
        &self,
        drops: &mut Drops,
        callee: u32,
        value: &Value,
    ) -> EResult<()> {
        let at = referent(value);
        let Some(&(recipe, _)) = self.mono.slice_glue.get(&callee) else {
            let recipe = self.mono.drop_glue[&callee];
            if self.mono.object_glue.contains_key(&callee) {
                return Err(Stop::Unsupported);
            }
            if recipe != NONE {
                drops.queue.push(Pending::Value(recipe, at));
            }
            return Ok(());
        };
        let len = value
            .part(self.word_size(), self.word_size())
            .ok_or(Stop::Unsupported)?;
        let len = super::consteval::bits_of(&len) as u64;
        drops
            .queue
            .push(match self.plan.recipes.list[recipe as usize].kind {
                RecipeKind::Slice | RecipeKind::Tailed(_) => {
                    Pending::Value(recipe, CPlace { len, ..at })
                }
                _ => Pending::Elements {
                    recipe,
                    at,
                    next: 0,
                    end: len,
                },
            });
        Ok(())
    }

    /// Runs entry `next` of an activation at `e`, queuing what follows it.
    pub(super) fn const_destroy(
        &mut self,
        (e, queue): (&Eval, &mut Vec<Pending>),
        next: Pending,
    ) -> EResult<Destroyed> {
        match next {
            Pending::Elements {
                recipe,
                at,
                next,
                end,
            } => {
                if next < end {
                    let elem = self.plan.recipes.list[recipe as usize].ty;
                    let offset = next * self.typed.layouts.get(elem).size;
                    queue.push(Pending::Elements {
                        recipe,
                        at,
                        next: next + 1,
                        end,
                    });
                    queue.push(Pending::Value(recipe, within(at, offset)));
                }
            }
            Pending::Fields(n, p) => self.queue_fields((e, queue), n, p)?,
            Pending::Value(n, p) => {
                let recipe = self.plan.recipes.list[n as usize];
                let (RecipeKind::Adt(adt) | RecipeKind::Tailed(adt)) = recipe.kind else {
                    self.queue_fields((e, queue), n, p)?;
                    return Ok(Destroyed::Done);
                };
                if let TyKind::Adt { def, .. } = self.typed.types.kind(recipe.ty)
                    && Some(def) == self.plan.recipes.box_def
                {
                    return Err(Stop::Unsupported);
                }
                let destructor = self.typed.adts.adts[adt as usize].drop;
                queue.push(Pending::Fields(n, p));
                if destructor != NONE {
                    let body = self.symbol_body(self.destructor_of(n, destructor));
                    if body == NONE {
                        return Err(Stop::Fault(crate::metadata::IMPORTED_BODY));
                    }
                    return Ok(Destroyed::Call(body as usize, address(p, self.platform)));
                }
            }
        }
        Ok(Destroyed::Done)
    }

    /// The body procedure symbol `sym` runs, or [`NONE`].
    pub(super) fn symbol_body(&self, sym: u32) -> u32 {
        match is_instance(sym) {
            true => self.mono.instances[(sym - crate::lowered::SYM_INST) as usize].body,
            false => self.body_of.get(sym as usize).copied().unwrap_or(NONE),
        }
    }

    /// Queues the parts of the value at `p` that glue `n` destroys: its
    /// fields' (an enum's active variant's) or its elements'.
    fn queue_fields(
        &mut self,
        (e, queue): (&Eval, &mut Vec<Pending>),
        n: u32,
        p: CPlace,
    ) -> EResult<()> {
        let (plan, typed) = (self.plan, self.typed);
        let recipe = plan.recipes.list[n as usize];
        let ty = recipe.ty;
        if typed.types.generated(ty).is_some() {
            return Err(Stop::Unsupported);
        }
        let mut parts = plan.recipes.parts_of(n).iter().copied();
        let first = queue.len();
        let elements = |recipe: u32, end: u64| Pending::Elements {
            recipe,
            at: CPlace { len: NO_LEN, ..p },
            next: 0,
            end,
        };
        match (recipe.kind, typed.types.kind(ty)) {
            (RecipeKind::Array, TyKind::Array { len_lo, len_hi, .. }) => {
                let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                queue.extend(parts.next().map(|recipe| elements(recipe, len)));
            }
            (RecipeKind::Slice, _) => {
                queue.extend(parts.next().map(|recipe| elements(recipe, p.len)));
            }
            (RecipeKind::Tuple, TyKind::Tuple(list)) => {
                self.queue_parts(queue, (ty, p), (0, typed.types.list(list)), &mut parts)?;
            }
            (RecipeKind::Tuple, TyKind::Closure { id, targs, .. }) => {
                let fields = typed.types.closure_env(id, targs).unwrap_or(&[]);
                self.queue_parts(queue, (ty, p), (0, fields), &mut parts)?;
            }
            (RecipeKind::Adt(adt), _) => {
                let a = typed.adts.adts[adt as usize];
                let start = typed.adts.variants[a.first as usize].first;
                for v in a.first..a.first + a.count {
                    let fields = typed.adts.variant_fields(v);
                    let types: Vec<TyId> = fields.iter().map(|f| f.ty).collect();
                    let at = typed.adts.variants[v as usize].first - start;
                    let held = queue.len();
                    self.queue_parts(queue, (ty, p), (at, &types), &mut parts)?;
                    // (Another variant's parts are passed over.)
                    if a.is_enum && queue.len() > held && !self.const_variant(e, v, p, ty)? {
                        queue.truncate(held);
                    }
                }
            }
            _ => return Err(Stop::Unsupported),
        }
        queue[first..].reverse();
        Ok(())
    }

    /// Queues fields `first..` of types `fields` of the `ty` value at `p`
    /// whose destruction runs code, each by the next of recipes `parts`.
    fn queue_parts(
        &self,
        queue: &mut Vec<Pending>,
        (ty, p): (TyId, CPlace),
        (first, fields): (u32, &[TyId]),
        parts: &mut impl Iterator<Item = u32>,
    ) -> EResult<()> {
        let layouts = &self.typed.layouts;
        for (i, &field) in (first..).zip(fields) {
            let inner = layouts.get(field);
            if !inner.needs_drop() {
                continue;
            }
            let recipe = parts.next().ok_or(Stop::Unsupported)?;
            if layouts.get(ty).align < inner.align {
                return Err(Stop::Unsupported);
            }
            queue.push(Pending::Value(recipe, within(p, layouts.offset(ty, i))));
        }
        Ok(())
    }

    /// Moves temporary `v`, whose destruction runs code, into an object:
    /// its storage for its borrows and its destruction.
    pub(super) fn temporary_home(&mut self, e: &mut Eval, v: u32) -> EResult<()> {
        let ty = self.b.values[e.frame.values + v as usize].ty;
        if !self.typed.layouts.get(ty).needs_drop() || e.temporaries.contains_key(&v) {
            return Ok(());
        }
        let value = e.vals.get(v).ok_or(Stop::Unsupported)?;
        let mut writes = value.to_vec();
        writes.sort_unstable_by_key(|w| w.offset);
        let target = self.target(Target::Object(Value::new(writes), ty));
        self.make_writable(target);
        e.temporaries.insert(v, target);
        Ok(())
    }
}

/// The place `offset` bytes into `p`.
fn within(p: CPlace, offset: u64) -> CPlace {
    CPlace {
        offset: p.offset.wrapping_add(offset),
        ..p
    }
}

/// The place pointer value `value` addresses.
fn referent(value: &[Write]) -> CPlace {
    let word = value.iter().find(|w| w.offset == 0);
    let target = word.and_then(|w| Some((w.target()?, w.permit())));
    let (base, offset, permit) = match target {
        Some(((target, addend), permit)) => (Base::Target(target), addend, permit),
        None => {
            let address = word.map_or(0, |w| w.bits as u64);
            (Base::Address, address, Permit::ANY)
        }
    };
    CPlace {
        base,
        offset,
        len: NO_LEN,
        permit,
        raw: Raw::No,
    }
}

/// A `&mut` to place `p`, with its length when it has one.
fn address(p: CPlace, on: Platform) -> Value {
    let mut out = Vec::new();
    match p.base {
        Base::Target(target) => {
            out.push(Write::reloc(0, target, p.offset, on).permitted(p.permit));
        }
        _ if p.offset != 0 => out.push(Write {
            offset: 0,
            bytes: on.word() as u8,
            bits: u128::from(p.offset),
        }),
        _ => {}
    }
    if p.len != NO_LEN {
        push_len(&mut out, p.len, on);
    }
    Value::new(out)
}
