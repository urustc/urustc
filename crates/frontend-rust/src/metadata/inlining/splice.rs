//! One call replaced by its function's body.

use super::Body;
use super::draft::{Draft, Part, list_of, renamed, renamed_kind, with_list};
use crate::bodies::{
    Local, Place, ProjKind, Projection, Role, Rvalue, Stmt, StmtKind, Term, Value,
};
use crate::names::{FxMap, NONE};
use crate::types::ty::{self, Subst, TyId, TyKind};
use crate::types::{Bits, Scalar, Typed};

/// What a parameter of the callee is in the caller.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    /// The argument's value.
    Value(u32),
    /// A local that the argument is stored to.
    Local(u32),
}

/// Replaces call `v`, statement `at` of block `block`, by the blocks of
/// `callee` over `targs`, and gives the caller's next statement in that
/// block. The caller is unchanged where it refuses. The calls of a callee
/// that `tracks` its caller report the place of `v`.
pub fn splice(
    typed: &mut Typed,
    d: &mut Draft,
    (block, at, v): (u32, usize, u32),
    (callee, tracks): (&Body, bool),
    targs: &[TyId],
) -> Option<usize> {
    let mut returns = 0;
    for part in &callee.blocks {
        match part.term {
            Term::Return(NONE) => return None,
            Term::Return(_) => returns += 1,
            _ => {}
        }
    }
    let edge = d.edge(block, at);
    if returns == 0 || callee.unwinds && edge.is_none() {
        return None;
    }
    let params = parameters(typed, callee, targs)?;
    let Rvalue::Call { args, .. } = d.values[v as usize].rvalue else {
        return None;
    };
    let args = args as usize;
    let args: Vec<u32> = d.args[args + 1..=args + d.args[args] as usize]
        .iter()
        .map(|&arg| d.is(arg))
        .collect();
    let mut splice = Splice {
        typed,
        targs,
        params,
        held: Vec::new(),
        locals: Vec::new(),
        values: d.values.len() as u32,
        projections: d.projections.len() as u32,
        nodes: d.nodes.len() as u32,
        place: match tracks {
            true => d.blocks[block as usize].stmts[at].source,
            false => NONE,
        },
    };
    splice.hold(d, callee, &args);
    splice.arenas(d, callee);
    Some(splice.blocks(d, (block, at, v), callee, (returns, edge)))
}

/// The scalar or parameter each const parameter that `callee` reads is, or
/// `None` where one is no scalar yet.
fn parameters(typed: &Typed, callee: &Body, targs: &[TyId]) -> Option<FxMap<u32, Constant>> {
    let mut found = FxMap::default();
    for value in &callee.values {
        let Rvalue::Constant(def) = value.rvalue else {
            continue;
        };
        let Some(&term) = typed.param_terms.get(&def) else {
            continue;
        };
        let TyKind::ConstParam { index, .. } = typed.types.kind(term) else {
            continue;
        };
        let &arg = targs.get(index as usize)?;
        let constant = match typed.types.kind(arg) {
            TyKind::ConstParam { def, .. } => Constant::Parameter(def),
            _ if !ty::is_scalar_param(value.ty) => return None,
            _ => {
                let (_, bits) = typed.types.as_value(arg)?;
                Constant::Scalar(match value.ty {
                    ty::BOOL => Scalar::Bool(bits != 0),
                    ty::CHAR => Scalar::Char(char::from_u32(bits as u32)?),
                    _ => Scalar::Integer(Bits::new(bits)),
                })
            }
        };
        found.insert(def, constant);
    }
    Some(found)
}

#[derive(Clone, Copy)]
enum Constant {
    Scalar(Scalar),
    Parameter(u32),
}

struct Splice<'a> {
    typed: &'a mut Typed,
    targs: &'a [TyId],
    params: FxMap<u32, Constant>,
    /// By parameter.
    held: Vec<Held>,
    /// The caller's local of each local of the callee, or [`NONE`].
    locals: Vec<u32>,
    /// The first numbers of the callee's in the caller.
    values: u32,
    projections: u32,
    nodes: u32,
    /// The place that the callee's calls report, or [`NONE`] for their own.
    place: u32,
}

impl Draft {
    /// Where an unwind out of the call at statement `at` of `block` goes:
    /// its cleanup and the body's resume block.
    pub fn edge(&self, block: u32, at: usize) -> Option<(u32, u32)> {
        let part = &self.blocks[block as usize];
        let calls = |s: &Stmt| match s.kind {
            StmtKind::Value(v) => matches!(self.values[v as usize].rvalue, Rvalue::Call { .. }),
            StmtKind::Drop { .. } => true,
            _ => false,
        };
        match part.term {
            Term::Unwind {
                cleanup, resume, ..
            } if !part.stmts[at + 1..].iter().any(calls) => Some((cleanup, resume)),
            _ => None,
        }
    }
}

impl Splice<'_> {
    fn ty(&mut self, ty: TyId) -> TyId {
        if self.targs.is_empty() || ty == NONE {
            return ty;
        }
        self.typed.types.subst(
            ty,
            Subst {
                regions: None,
                types: self.targs,
            },
        )
    }

    /// Decides what each parameter is, and adds the callee's locals.
    fn hold(&mut self, d: &mut Draft, callee: &Body, args: &[u32]) {
        let stored = stored(callee);
        self.held = args.iter().map(|&arg| Held::Value(arg)).collect();
        for (local, &stored) in callee.locals.iter().zip(&stored) {
            let role = match local.role {
                Role::Parameter(at) if !stored => {
                    debug_assert!((at as usize) < args.len());
                    self.locals.push(NONE);
                    continue;
                }
                Role::Parameter(at) => {
                    self.held[at as usize] = Held::Local(d.locals.len() as u32);
                    Role::Binding
                }
                role => role,
            };
            self.locals.push(d.locals.len() as u32);
            let ty = self.ty(local.ty);
            d.locals.push(Local {
                ty,
                role,
                def: NONE,
                parent: NONE,
                source: NONE,
                mutable: local.mutable,
            });
        }
    }

    fn local(&self, l: u32) -> u32 {
        self.locals[l as usize]
    }

    fn place(&self, callee: &Body, place: Place) -> Place {
        match place {
            Place::Local(l) => match (self.local(l), callee.locals[l as usize].role) {
                (NONE, Role::Parameter(at)) => match self.held[at as usize] {
                    Held::Value(v) => Place::Temporary(v),
                    Held::Local(l) => Place::Local(l),
                },
                (l, _) => Place::Local(l),
            },
            Place::Projection(p) => Place::Projection(p + self.projections),
            Place::Temporary(v) => Place::Temporary(v + self.values),
            Place::Static(def) => Place::Static(def),
        }
    }

    /// Adds the callee's values and projections.
    fn arenas(&mut self, d: &mut Draft, callee: &Body) {
        let base = self.values;
        for (at, value) in callee.values.iter().enumerate() {
            let ty = self.ty(value.ty);
            // A parameter that is its argument's value is read as that.
            if let Rvalue::Read(place @ Place::Local(_)) = value.rvalue
                && let Place::Temporary(arg) = self.place(callee, place)
            {
                d.same.push(arg);
                d.values.push(d.values[arg as usize]);
                continue;
            }
            d.same.push(base + at as u32);
            let rvalue = match value.rvalue {
                Rvalue::Scalar(at) => {
                    d.scalars.push(callee.scalars[at as usize]);
                    Rvalue::Scalar(d.scalars.len() as u32 - 1)
                }
                Rvalue::Text(at) => {
                    d.texts.push(callee.texts[at as usize]);
                    Rvalue::Text(d.texts.len() as u32 - 1)
                }
                Rvalue::Constant(def) => match self.params.get(&def) {
                    Some(&Constant::Scalar(scalar)) => {
                        d.scalars.push(scalar);
                        Rvalue::Scalar(d.scalars.len() as u32 - 1)
                    }
                    Some(&Constant::Parameter(def)) => Rvalue::Constant(def),
                    None => value.rvalue,
                },
                Rvalue::Assoc { def, args } => {
                    let args = self.typed.types.list(args).to_vec();
                    let args: Vec<TyId> = args.into_iter().map(|t| self.ty(t)).collect();
                    let args = self.typed.types.intern_list(&args);
                    Rvalue::Assoc { def, args }
                }
                Rvalue::Call {
                    signature,
                    callee: function,
                    args,
                } => {
                    let args = operands(d, callee, args, base);
                    Rvalue::Call {
                        signature: self.ty(signature),
                        callee: function + base,
                        args,
                    }
                }
                rvalue => {
                    let rvalue = match list_of(rvalue) {
                        Some(args) => with_list(rvalue, operands(d, callee, args, base)),
                        None => rvalue,
                    };
                    let place = &mut |p| self.place(callee, p);
                    renamed(rvalue, &mut |v| v + base, place)
                }
            };
            d.values.push(Value { ty, rvalue });
        }
        for &Projection {
            ty,
            base: from,
            kind,
        } in &callee.projections
        {
            let kind = match kind {
                ProjKind::Deref { mutable, .. } => ProjKind::Deref {
                    region: ty::Region::STATIC.raw(),
                    mutable,
                },
                kind => renamed_kind(kind, &mut |v| v + base),
            };
            let ty = self.ty(ty);
            let from = self.place(callee, from);
            d.projections.push(Projection {
                ty,
                base: from,
                kind,
            });
        }
        d.nodes.extend_from_slice(&callee.nodes);
    }

    /// Statement `stmt` of the callee, unless it only concerns what is no
    /// local in the caller. (A parameter's storage begins with its store.)
    fn stmt(&self, callee: &Body, d: &Draft, stmt: Stmt) -> Option<Stmt> {
        let source = match stmt.source {
            NONE => NONE,
            _ if self.place != NONE && calls(callee, stmt) => self.place,
            node => node + self.nodes,
        };
        let kind = match stmt.kind {
            StmtKind::Live(l) => match callee.locals[l as usize].role {
                Role::Parameter(_) => return None,
                _ => StmtKind::Live(self.local(l)),
            },
            StmtKind::Dead(l) => match self.local(l) {
                NONE => return None,
                l => StmtKind::Dead(l),
            },
            StmtKind::Value(v) => {
                let v = v + self.values;
                if d.same[v as usize] != v {
                    return None;
                }
                StmtKind::Value(v)
            }
            StmtKind::Store { place, value } => StmtKind::Store {
                place: self.place(callee, place),
                value: value + self.values,
            },
            StmtKind::Drop { place, replace } => StmtKind::Drop {
                place: self.place(callee, place),
                replace,
            },
            StmtKind::Project(p) => StmtKind::Project(p + self.projections),
            StmtKind::Select { proj, steps } => StmtKind::Select {
                proj: proj + self.projections,
                steps,
            },
            // A body with guards is not spliced, and storage ends one local
            // at a time.
            StmtKind::BindView(_)
            | StmtKind::GuardStart
            | StmtKind::GuardSuccess { .. }
            | StmtKind::EndStorage { .. }
            | StmtKind::Mention(_)
            | StmtKind::FakeRead(_) => unreachable!("an expanded body's statement"),
        };
        Some(Stmt { kind, source })
    }

    /// Puts the callee's statements and blocks in the place of the call,
    /// and gives the block's next statement of the caller's own.
    fn blocks(
        &self,
        d: &mut Draft,
        (block, at, v): (u32, usize, u32),
        callee: &Body,
        (returns, edge): (u32, Option<(u32, u32)>),
    ) -> usize {
        let call = d.blocks[block as usize].stmts[at].source;
        let mut rest = d.blocks[block as usize].stmts.split_off(at);
        let after = rest.split_off(1);
        let term = match (d.blocks[block as usize].term, edge) {
            // The edge was the call's.
            (Term::Unwind { next, .. }, Some(_)) => Term::Jump(next),
            (term, _) => term,
        };
        let here = |kind| Stmt { kind, source: call };
        // The parameters that are locals, in the caller's hands until here.
        let mut stmts = Vec::new();
        for (l, local) in callee.locals.iter().enumerate() {
            if let Role::Parameter(at) = local.role
                && let Held::Local(to) = self.held[at as usize]
            {
                debug_assert_eq!(self.local(l as u32), to);
                let value = self.argument(d, v, at);
                stmts.push(here(StmtKind::Live(to)));
                stmts.push(here(StmtKind::Store {
                    place: Place::Local(to),
                    value,
                }));
            }
        }
        let first = callee.blocks[0];
        let statements = |d: &Draft, block: &crate::bodies::Block| -> Vec<Stmt> {
            let stmts = &callee.stmts[block.first as usize..block.end as usize];
            stmts
                .iter()
                .filter_map(|&s| self.stmt(callee, d, s))
                .collect()
        };
        stmts.extend(statements(d, &first));
        if let Term::Return(result) = first.term {
            d.same[v as usize] = d.is(result + self.values);
            let part = &mut d.blocks[block as usize];
            part.stmts.extend(stmts);
            let next = part.stmts.len();
            part.stmts.extend(after);
            part.term = term;
            return next;
        }
        let base = d.blocks.len() as u32;
        // The callee's first block, which none leads back to, goes on in the
        // caller's; its number is that of what follows the call.
        let mut joined = Vec::new();
        let merge = match returns {
            1 => NONE,
            _ => {
                let ty = d.values[v as usize].ty;
                d.locals.push(Local {
                    ty,
                    role: Role::Merge,
                    def: NONE,
                    parent: NONE,
                    source: NONE,
                    mutable: true,
                });
                let merge = d.locals.len() as u32 - 1;
                d.values[v as usize].rvalue = Rvalue::Read(Place::Local(merge));
                stmts.insert(0, here(StmtKind::Live(merge)));
                joined.push(here(StmtKind::Value(v)));
                joined.push(here(StmtKind::Dead(merge)));
                merge
            }
        };
        joined.extend(after);
        let source = d.blocks[block as usize].source;
        d.blocks.push(Part {
            stmts: joined,
            term,
            source,
            spliced: false,
        });
        let to = |b: u32| b + base;
        let (cleanup, resume) = edge.unwrap_or((NONE, NONE));
        let unwound = |b: u32| match callee.term_of(b) {
            Term::Resume => cleanup,
            _ => to(b),
        };
        for (n, part) in callee.blocks.iter().enumerate() {
            let mut own = match n {
                0 => std::mem::take(&mut stmts),
                _ => statements(d, part),
            };
            let term = match part.term {
                Term::Jump(next) => Term::Jump(unwound(next)),
                Term::Branch { cond, then, els } => Term::Branch {
                    cond: cond + self.values,
                    then: to(then),
                    els: to(els),
                },
                Term::FalseEdge { real, .. } => Term::Jump(to(real)),
                Term::Return(result) => {
                    let result = d.is(result + self.values);
                    match merge {
                        NONE => d.same[v as usize] = result,
                        merge => own.push(here(StmtKind::Store {
                            place: Place::Local(merge),
                            value: result,
                        })),
                    }
                    Term::Jump(base)
                }
                Term::Unwind { next, cleanup, .. } => Term::Unwind {
                    next: to(next),
                    cleanup: unwound(cleanup),
                    resume,
                },
                Term::Cleanup { next, cleanup, .. } => Term::Cleanup {
                    next: to(next),
                    cleanup: unwound(cleanup),
                    resume,
                },
                // Nothing leads to the callee's own resume block now.
                Term::Resume | Term::Unreachable => Term::Unreachable,
                Term::Open | Term::Suspend { .. } | Term::Cancelled => {
                    unreachable!("an expanded body's block")
                }
            };
            let source = match part.source {
                NONE => NONE,
                node => node + self.nodes,
            };
            let part = Part {
                stmts: own,
                term,
                source,
                spliced: true,
            };
            match n {
                0 => {
                    let into = &mut d.blocks[block as usize];
                    into.stmts.extend(part.stmts);
                    into.term = part.term;
                }
                _ => d.blocks.push(part),
            }
        }
        usize::MAX
    }

    fn argument(&self, d: &Draft, v: u32, at: u32) -> u32 {
        let Rvalue::Call { args, .. } = d.values[v as usize].rvalue else {
            unreachable!("the call that is replaced");
        };
        d.args[(args + 1 + at) as usize]
    }
}

/// Whether `stmt` of `callee` calls a function it names.
fn calls(callee: &Body, stmt: Stmt) -> bool {
    let rvalue = |v: u32| callee.values[v as usize].rvalue;
    matches!(stmt.kind, StmtKind::Value(v)
        if matches!(rvalue(v), Rvalue::Call { callee, .. }
            if matches!(rvalue(callee), Rvalue::Function(_))))
}

/// The operands of list `at` of `callee`, as a list of `d`.
fn operands(d: &mut Draft, callee: &Body, at: u32, base: u32) -> u32 {
    let at = at as usize;
    let list = d.args.len() as u32;
    let count = callee.args[at];
    d.args.push(count);
    let from = &callee.args[at + 1..=at + count as usize];
    d.args.extend(from.iter().map(|&v| v + base));
    list
}

/// Per local of `callee`, whether it needs storage: a parameter that is
/// only read, whole or by its parts, or through the pointer it is, does not.
fn stored(callee: &Body) -> Vec<bool> {
    let mut stored = vec![false; callee.locals.len()];
    // The local whose own storage `place` is in.
    let root = |mut place: Place| loop {
        match place {
            Place::Local(l) => return Some(l),
            Place::Projection(p) => {
                let p = callee.projections[p as usize];
                if matches!(p.kind, ProjKind::Deref { .. }) {
                    return None;
                }
                place = p.base;
            }
            _ => return None,
        }
    };
    let mut keep = |place: Place| {
        if let Some(l) = root(place) {
            stored[l as usize] = true;
        }
    };
    for value in &callee.values {
        if let Rvalue::Borrow(place) = value.rvalue {
            keep(place);
        }
    }
    for stmt in &callee.stmts {
        if let StmtKind::Store { place, .. } | StmtKind::Drop { place, .. } = stmt.kind {
            keep(place);
        }
    }
    for (local, stored) in callee.locals.iter().zip(&mut stored) {
        *stored |= !matches!(local.role, Role::Parameter(_));
    }
    stored
}
