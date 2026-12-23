//! Landing pads and cleanup (PA40): a body's unwind edges
//! ([`crate::bodies::Term::Unwind`] and [`crate::bodies::Term::Cleanup`])
//! as the reference lowers them.
//!
//! A call with an edge runs in a handler region: `eh_cleanup ^pad` in a
//! body that can unwind (Rust or an unwinding C ABI under
//! `--panic=unwind`), else `eh_try ^pad`. The region holds the call and
//! its result's copy; its pad, one for each place calls unwind to and
//! emitted after the body's other blocks, saves the exception in an unwinding body (`exception`, `eh_end`, a
//! store to the resume slot) or catches it (`eh_catch_all, 1`) and goes
//! to the edge's cleanup chain or the resume block. The resume block
//! resumes the exception through `_Unwind_Resume`, or aborts.
//!
//! Each cleanup chain with anything to do is a block after the body's
//! others, numbered in its edge's block order before the labels lowering
//! allocates: its destruction runs in an `eh_try` region whose handler
//! aborts (a destructor unwinding during cleanup), then it goes to the
//! resume block.
//!
//! In an unwinding session the destruction before a cleanup point is a
//! drop group: each destructor call is tested against the group's pending
//! exception slot (cleared at the group's first destruction). Before an
//! exception, the call runs in a cleanup region whose pad records the
//! exception and continues with the next destruction; after one, in a
//! catch region whose handler aborts. After the group a pending exception
//! continues through the cleanup point's chain.
//!
//! That is a course unit's cleanup. The bodies of a hosted one share
//! theirs between their calls ([`super::cleanup`]).

use super::cleanup::{Lists, NOTHING, UNREAD};
use super::func::Frame;
use super::runtime::Panic;
use super::{LResult, Lower};
use crate::bodies::{StmtKind, Term as BodyTerm};
use crate::drops::Op;
use crate::lowir::{Inst, Operand, Pred, SYM_UNWIND_RESUME, Term, Ty};
use crate::names::{FxMap, NONE};

/// A block a drop group emits after its checks.
#[derive(Clone, Copy, Debug)]
pub enum Deferred {
    /// A destructor's cleanup pad: records the exception, then `join`.
    Recover { label: u32, join: u32 },
    /// A destructor's handler after an exception: aborts.
    Handler { label: u32 },
    /// The body's shared abort block.
    Abort { label: u32 },
}

/// How the destructor calls being lowered go on when they unwind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Group {
    /// As any call.
    #[default]
    None,
    /// Each is tested against the group's pending exception.
    Pending,
    /// Each is the next step of list [`Eh::rest`].
    Shared,
}

/// A body's landing pad state.
#[derive(Default)]
pub struct Eh {
    /// Whether the body can unwind.
    pub unwinds: bool,
    /// The resume block, or [`NONE`].
    pub resume: u32,
    /// The exception slot the resume block reads, once needed.
    pub resume_slot: u32,
    /// The current drop group's pending exception slot.
    pub pending: u32,
    /// The current drop group's handlers' abort block, once needed.
    pub abort: u32,
    /// Per cleanup chain block (ascending), its label or [`NONE`], or its
    /// list once made ([`super::cleanup`]).
    pub chains: Vec<(u32, u32)>,
    /// The first chain block.
    pub first_chain: u32,
    /// The pads to emit: label and cleanup target.
    pub pads: Vec<(u32, u32)>,
    /// The pad of each cleanup target that has one.
    pad_of: FxMap<u32, u32>,
    /// The pads of builtin `Clone` leaves after others (see
    /// [`super::clones`]).
    pub clones: Vec<super::clones::ClonePad>,
    /// The cleanup target of the call being lowered, until its region
    /// begins; then whether the region is open.
    pub target: u32,
    pub open: bool,
    /// What group the current block's destruction is, and whether it has
    /// begun.
    pub group: Group,
    pub group_open: bool,
    /// The cleanup the body's calls share, and the list of the destructor
    /// calls being lowered.
    pub lists: Lists,
    pub rest: u32,
    pub deferred: Vec<Deferred>,
}

impl Eh {
    /// Begins a procedure that unwinds, or does not.
    pub fn begin(&mut self, unwinds: bool) {
        self.unwinds = unwinds;
        self.resume = NONE;
        self.resume_slot = NONE;
        self.pending = NONE;
        self.abort = NONE;
        self.chains.clear();
        self.pads.clear();
        self.pad_of.clear();
        self.clones.clear();
        self.target = NONE;
        self.open = false;
        self.group = Group::None;
        self.group_open = false;
        self.lists.clear();
        self.rest = NONE;
        self.deferred.clear();
    }
}

impl Lower<'_> {
    /// Prepares the landing pads of the body being lowered: its resume
    /// block and its chains' labels, before the labels lowering
    /// allocates.
    pub(super) fn eh_prepare(&mut self, frame: Frame, count: usize, unwinds: bool) {
        let mut eh = std::mem::take(&mut self.f.eh);
        eh.begin(unwinds);
        let blocks = &self.b.blocks[frame.blocks..frame.blocks + count];
        for (i, b) in blocks.iter().enumerate() {
            match b.term {
                BodyTerm::Resume => eh.resume = i as u32,
                BodyTerm::Unwind {
                    cleanup, resume, ..
                }
                | BodyTerm::Cleanup {
                    cleanup, resume, ..
                } if cleanup != resume => eh.chains.push((cleanup, NONE)),
                _ => {}
            }
        }
        eh.chains.sort_unstable();
        eh.chains.dedup();
        eh.first_chain = eh.chains.first().map_or(count as u32, |c| c.0);
        if self.shares_cleanup() {
            for chain in &mut eh.chains {
                chain.1 = UNREAD;
            }
            self.f.eh = eh;
            return;
        }
        let mut label = eh.first_chain;
        for chain in &mut eh.chains {
            if self.chain_lowers(frame, chain.0) {
                chain.1 = label;
                label += 1;
            }
        }
        if !eh.chains.is_empty() {
            self.f.labels = label;
        }
        self.f.eh = eh;
    }

    /// Forgets the cleanup chains no ordered block's edge goes to: a
    /// generated body's procedures each lower some of its blocks (PA43).
    pub(super) fn eh_prune(&mut self, frame: Frame) {
        let mut used: Vec<u32> = (self.f.order.iter())
            .filter_map(
                |&block| match self.b.blocks[frame.blocks + block as usize].term {
                    BodyTerm::Unwind { cleanup, .. } | BodyTerm::Cleanup { cleanup, .. } => {
                        Some(cleanup)
                    }
                    _ => None,
                },
            )
            .collect();
        used.sort_unstable();
        (self.f.eh.chains).retain(|chain| used.binary_search(&chain.0).is_ok());
    }

    /// Whether cleanup chain `block` lowers to any instruction.
    fn chain_lowers(&self, frame: Frame, block: u32) -> bool {
        let b = self.b.blocks[frame.blocks + block as usize];
        let body = self.f.body;
        (b.first..b.end).any(|at| {
            let op = match self.b.stmts[at as usize].kind {
                StmtKind::Drop { .. } => self.plan.op(body, at),
                _ => None,
            };
            op.is_some_and(|op| !matches!(op, Op::Nothing))
                || !self.plan.events_at(body, at).is_empty()
        })
    }

    /// The label an unwind edge's cleanup goes to: its chain's, or the
    /// resume block's.
    fn cleanup_label(&self, cleanup: u32) -> u32 {
        match self.f.eh.chains.binary_search_by_key(&cleanup, |c| c.0) {
            Ok(at) if self.f.eh.chains[at].1 != NONE => self.f.eh.chains[at].1,
            _ => self.f.eh.resume,
        }
    }

    /// Before statement `at` of a block ending in `term`: the call ending
    /// an unwind edge's block runs in a handler region, and a cleanup
    /// point's destruction is a drop group. A checked statement's region
    /// begins with it, holding its check ([`super::runtime`]).
    pub(super) fn eh_before(
        &mut self,
        frame: Frame,
        (at, block): (u32, u32),
        record: crate::bodies::Block,
    ) -> LResult<()> {
        match record.term {
            BodyTerm::Unwind { cleanup, .. } if at + 1 == record.end => {
                let checked = match self.b.stmts[at as usize].kind {
                    StmtKind::Value(v) => !matches!(
                        self.b.values[frame.values + v as usize].rvalue,
                        crate::bodies::Rvalue::Call { .. }
                    ),
                    StmtKind::Project(_) => true,
                    _ => return Ok(()),
                };
                self.f.eh.target = match self.shares_cleanup() {
                    true => self.edge_list(frame, cleanup),
                    false => self.cleanup_label(cleanup),
                };
                if checked {
                    self.eh_begin();
                }
            }
            BodyTerm::Cleanup { .. } if !self.f.eh.group_open => {
                let begins = matches!(self.b.stmts[at as usize].kind, StmtKind::Drop { .. })
                    && self
                        .plan
                        .op(self.f.body, at)
                        .is_some_and(|op| !matches!(op, Op::Nothing));
                if !begins {
                    return Ok(());
                }
                // Each group has its pending exception slot and abort
                // block.
                if let Some(list) = self.exit_list(frame, (at, block), record) {
                    self.f.eh.group = Group::Shared;
                    self.f.eh.rest = list;
                } else {
                    self.f.eh.pending = self.slot(Ty::Ptr);
                    self.f.eh.abort = NONE;
                    self.store(Ty::Ptr, Operand::Null, self.f.eh.pending);
                    self.f.eh.group = Group::Pending;
                }
                self.f.eh.group_open = true;
            }
            BodyTerm::Cleanup { .. } if self.f.eh.group == Group::Shared => {
                self.past_statement(at);
            }
            _ => {}
        }
        Ok(())
    }

    /// After a statement: a call's region ends.
    pub(super) fn eh_after(&mut self) {
        self.f.eh.target = NONE;
        if std::mem::take(&mut self.f.eh.open) {
            self.emit(Inst::EhEnd);
        }
    }

    /// Begins the handler region of the call being lowered, if it ends
    /// an unwind edge's block.
    pub(super) fn eh_begin(&mut self) {
        let target = std::mem::replace(&mut self.f.eh.target, NONE);
        // (An exception passes by a body with nothing to do for it.)
        if target == NONE || target == NOTHING && self.f.eh.unwinds {
            return;
        }
        let shared = self.f.eh.pad_of.get(&target).copied();
        let pad = shared.unwrap_or_else(|| {
            let pad = self.label();
            self.f.eh.pads.push((pad, target));
            self.f.eh.pad_of.insert(target, pad);
            pad
        });
        self.eh_region(pad);
    }

    /// Opens a call's handler region ([`Lower::eh_after`] ends it), whose
    /// pad is block `pad`.
    pub(super) fn eh_region(&mut self, pad: u32) {
        self.f.eh.open = true;
        self.emit(match self.f.eh.unwinds {
            true => Inst::EhCleanup { handler: pad },
            false => Inst::EhTry { handler: pad },
        });
    }

    /// A destructor call `call` in a drop group: tested against the
    /// group's pending exception.
    pub(super) fn group_call(&mut self, call: Inst) {
        let pending = self.load(Ty::Ptr, self.f.eh.pending);
        let failed = self.cmp(Pred::Ne, Ty::Ptr, pending, Operand::Null);
        let (clean, catch, recover, join, handler) = (
            self.label(),
            self.label(),
            self.label(),
            self.label(),
            self.label(),
        );
        self.terminate(Term::Branch {
            cond: failed,
            then: catch,
            els: clean,
        });
        self.start(clean);
        self.emit(match self.f.eh.unwinds {
            true => Inst::EhCleanup { handler: recover },
            false => Inst::EhTry { handler: recover },
        });
        self.emit(call);
        self.emit(Inst::EhEnd);
        self.terminate(Term::Jump(join));
        self.start(catch);
        self.emit(Inst::EhTry { handler });
        self.emit(call);
        self.emit(Inst::EhEnd);
        self.terminate(Term::Jump(join));
        let deferred = &mut self.f.eh.deferred;
        deferred.push(Deferred::Recover {
            label: recover,
            join,
        });
        deferred.push(Deferred::Handler { label: handler });
        self.start(join);
    }

    /// The end of a drop group before cleanup point `cleanup`: a pending
    /// exception continues through the point's chain, then the group's
    /// deferred blocks; execution continues in the returned block.
    pub(super) fn group_end(&mut self, frame: Frame, cleanup: u32) {
        let group = std::mem::take(&mut self.f.eh.group);
        if !std::mem::take(&mut self.f.eh.group_open) || group == Group::Shared {
            return;
        }
        let (pending, cont) = self.group_test();
        let slot = self.resume_slot();
        self.store(Ty::Ptr, pending, slot);
        let target = match self.shares_cleanup() {
            true => self.saved_entry(frame, cleanup),
            false => self.cleanup_label(cleanup),
        };
        self.terminate(Term::Jump(target));
        self.group_rest(cont);
    }

    /// Tests the group's pending exception: the branch to a block that
    /// continues it (started) and the block after the group.
    fn group_test(&mut self) -> (Operand, u32) {
        let pending = self.load(Ty::Ptr, self.f.eh.pending);
        let failed = self.cmp(Pred::Ne, Ty::Ptr, pending, Operand::Null);
        let (cont, resume) = (self.label(), self.label());
        self.terminate(Term::Branch {
            cond: failed,
            then: resume,
            els: cont,
        });
        self.start(resume);
        (pending, cont)
    }

    /// The group's deferred blocks, then block `cont`.
    fn group_rest(&mut self, cont: u32) {
        let mut at = 0;
        while let Some(&d) = self.f.eh.deferred.get(at) {
            at += 1;
            self.deferred(d);
        }
        self.f.eh.deferred.clear();
        self.start(cont);
    }

    /// Begins a glue procedure's drop group in an unwinding session (the
    /// reference's: each destructor of a value with component parts is
    /// tested against one pending exception, which resumes after them).
    pub(super) fn glue_group_begin(&mut self) {
        let pending = self.slot(Ty::Ptr);
        let eh = &mut self.f.eh;
        eh.unwinds = true;
        eh.abort = NONE;
        eh.deferred.clear();
        eh.group = Group::Pending;
        eh.group_open = true;
        eh.pending = pending;
        self.store(Ty::Ptr, Operand::Null, pending);
    }

    /// Ends a glue procedure's drop group: a pending exception resumes.
    pub(super) fn glue_group_end(&mut self) {
        self.f.eh.group = Group::None;
        self.f.eh.group_open = false;
        let (pending, cont) = self.group_test();
        let term = self.resume_with(pending);
        self.terminate(term);
        self.group_rest(cont);
    }

    fn deferred(&mut self, d: Deferred) {
        match d {
            Deferred::Recover { label, join } => {
                self.start(label);
                if !self.f.eh.unwinds {
                    self.emit(Inst::EhCatchAll { selector: 1 });
                }
                let exception = self.exception();
                if self.f.eh.unwinds {
                    self.emit(Inst::EhEnd);
                }
                self.store(Ty::Ptr, exception, self.f.eh.pending);
                self.terminate(Term::Jump(join));
            }
            Deferred::Handler { label } => {
                self.start(label);
                self.emit(Inst::EhCatchAll { selector: 1 });
                self.exception();
                if self.f.eh.abort == NONE {
                    let abort = self.label();
                    self.f.eh.abort = abort;
                    self.f.eh.deferred.push(Deferred::Abort { label: abort });
                }
                self.terminate(Term::Jump(self.f.eh.abort));
            }
            Deferred::Abort { label } => {
                self.start(label);
                self.cleanup_panic(Panic::InCleanup);
                self.terminate(Term::Unreachable);
            }
        }
    }

    /// Opens a closure call adapter's cleanup region around its call of
    /// the closure's body; returns the region's pad. The adapter unwinds
    /// (the Rust ABI) and has no landing pad state of its own.
    pub(super) fn adapter_region(&mut self) -> u32 {
        self.f.eh.unwinds = true;
        self.f.eh.resume_slot = NONE;
        self.f.eh.group = Group::None;
        let pad = self.label();
        self.emit(Inst::EhCleanup { handler: pad });
        pad
    }

    /// An adapter's pad (after its other blocks): the exception is saved,
    /// `cleanup` destroys the environment in a catch region whose handler
    /// panics in cleanup, then the exception resumes.
    pub(super) fn adapter_pad(
        &mut self,
        pad: u32,
        cleanup: impl FnOnce(&mut Self) -> LResult<()>,
    ) -> LResult<()> {
        self.start(pad);
        let exception = self.exception();
        self.emit(Inst::EhEnd);
        let shares = self.shares_cleanup();
        if !shares {
            let slot = self.resume_slot();
            self.store(Ty::Ptr, exception, slot);
        }
        let handler = self.label();
        self.emit(Inst::EhTry { handler });
        cleanup(self)?;
        self.emit(Inst::EhEnd);
        let term = match shares {
            true => self.resume_with(exception),
            false => self.resume_term(),
        };
        self.terminate(term);
        self.eh_aborts(handler);
        Ok(())
    }

    pub(super) fn exception(&mut self) -> Operand {
        let dst = self.temp();
        self.emit(Inst::Exception { dst, ty: Ty::Ptr });
        Operand::Temp(dst)
    }

    pub(super) fn resume_slot(&mut self) -> u32 {
        if self.f.eh.resume_slot == NONE {
            self.f.eh.resume_slot = self.slot(Ty::Ptr);
        }
        self.f.eh.resume_slot
    }

    /// The resume block: the exception resumes unwinding, or the body
    /// aborts.
    pub(super) fn resume_term(&mut self) -> Term {
        if !self.f.eh.unwinds {
            self.cleanup_panic(Panic::CannotUnwind);
            return Term::Unreachable;
        }
        let slot = self.resume_slot();
        let exception = self.load(Ty::Ptr, slot);
        self.resume_with(exception)
    }

    /// [`Lower::resume_term`] for the exception at hand.
    pub(super) fn resume_with(&mut self, exception: Operand) -> Term {
        if !self.f.eh.unwinds {
            self.cleanup_panic(Panic::CannotUnwind);
            return Term::Unreachable;
        }
        self.demand_special(SYM_UNWIND_RESUME);
        self.p.args.push(exception);
        let call = self.call_site(Operand::Sym(SYM_UNWIND_RESUME), 1, u32::MAX, true);
        self.emit(Inst::Call {
            dst: 0,
            ret: Ty::Void,
            call,
        });
        Term::Unreachable
    }

    /// The cleanup chains with anything to do, each followed by its
    /// handler, then the call pads.
    pub(super) fn eh_finish(&mut self, frame: Frame) -> LResult<()> {
        if self.shares_cleanup() {
            return self.finish_lists(Some(frame));
        }
        let chains = std::mem::take(&mut self.f.eh.chains);
        let lowered = chains
            .iter()
            .filter(|c| c.1 != NONE)
            .try_for_each(|&(block, label)| self.chain(frame, block, label));
        self.f.eh.chains = chains;
        lowered?;
        let pads = std::mem::take(&mut self.f.eh.pads);
        for &(pad, target) in &pads {
            self.eh_pad(pad);
            self.terminate(Term::Jump(target));
        }
        self.f.eh.pads = pads;
        self.clone_pads();
        Ok(())
    }

    /// Starts call pad `pad`: the exception is saved in an unwinding
    /// body, else caught.
    pub(super) fn eh_pad(&mut self, pad: u32) {
        self.start(pad);
        if self.f.eh.unwinds {
            let exception = self.exception();
            self.emit(Inst::EhEnd);
            let slot = self.resume_slot();
            self.store(Ty::Ptr, exception, slot);
        } else {
            self.emit(Inst::EhCatchAll { selector: 1 });
            self.exception();
        }
    }

    /// Handler block `handler` of a destruction during cleanup: a
    /// destructor that unwinds there aborts.
    pub(super) fn eh_aborts(&mut self, handler: u32) {
        self.start(handler);
        self.emit(Inst::EhCatchAll { selector: 1 });
        self.exception();
        self.cleanup_panic(Panic::InCleanup);
        self.terminate(Term::Unreachable);
    }

    fn chain(&mut self, frame: Frame, block: u32, label: u32) -> LResult<()> {
        let record = self.b.blocks[frame.blocks + block as usize];
        self.start(label);
        let handler = self.label();
        self.emit(Inst::EhTry { handler });
        for at in record.first..record.end {
            let stmt = self.b.stmts[at as usize];
            match stmt.kind {
                StmtKind::Drop { .. } => self.drop_stmt(frame, at)?,
                // (Async destruction's, PA44: what is left of the value
                // is reached from the frame.)
                StmtKind::Project(p) => self.project(frame, p, stmt.source)?,
                _ => {}
            }
            self.flag_events(at);
        }
        self.emit(Inst::EhEnd);
        self.terminate(Term::Jump(self.f.eh.resume));
        self.eh_aborts(handler);
        Ok(())
    }
}
