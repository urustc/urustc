//! The source runtime's panics in an unwinding session (PA40): a failed
//! check (an index's bound, an integer operation's overflow or zero
//! divisor) calls core's panic function for it, which unwinds through
//! the statement's cleanup ([`super::unwind`]), as the reference's
//! whole-graph `std` does (`[11, 12][2]` calls `panic_bounds_check(2, 2,
//! &LOCATION)`, `255u8 + 1` calls `panic_const_add_overflow(&LOCATION)`).
//! A destructor unwinding during cleanup calls `panic_in_cleanup`, and an
//! unwind leaving a body that cannot unwind `panic_cannot_unwind`. Under
//! `--panic=abort` a failed check calls the same functions, whose panic
//! then aborts. Without the runtime a failed check aborts through the
//! body's shared panic block.

use super::{Lower, func::Frame};
use crate::lowir::{Inst, Operand, SYM_ABORT, Term, Ty};
use crate::names::NONE;

/// The runtime's panic functions, by [`Panic`]: core's language items.
pub const RUNTIME_PANICS: [&str; 18] = [
    "panic_bounds_check",
    "panic_const_add_overflow",
    "panic_const_sub_overflow",
    "panic_const_mul_overflow",
    "panic_const_div_overflow",
    "panic_const_rem_overflow",
    "panic_const_neg_overflow",
    "panic_const_shl_overflow",
    "panic_const_shr_overflow",
    "panic_const_div_by_zero",
    "panic_const_rem_by_zero",
    "panic_in_cleanup",
    "panic_cannot_unwind",
    "panic_const_async_fn_resumed",
    "panic_const_async_fn_resumed_panic",
    "panic_const_coroutine_resumed",
    "panic_const_coroutine_resumed_panic",
    "panic_const_gen_fn_none_panic",
];

/// A runtime panic ([`RUNTIME_PANICS`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panic {
    Bounds,
    Add,
    Sub,
    Mul,
    DivOverflow,
    RemOverflow,
    Neg,
    Shl,
    Shr,
    DivZero,
    RemZero,
    InCleanup,
    CannotUnwind,
    /// A generated body resumed after it returned or unwound (PA43).
    AsyncReturned,
    AsyncUnwound,
    CoroutineReturned,
    CoroutineUnwound,
    GenUnwound,
}

/// What a failed check reports: an index out of its bound (the index
/// and the bound), or an operation's constant panic.
#[derive(Clone, Copy, Debug)]
pub enum Check {
    Bounds(Operand, Operand),
    Panic(Panic),
}

impl Lower<'_> {
    /// The runtime's function for `panic`, once demanded, or [`NONE`]: a
    /// source body's, or (unwinding) an imported source core's. A failed
    /// check panics through a source body's under either strategy (the
    /// reference's `--panic=abort` whole-graph std calls
    /// `panic_const_add_overflow(&LOCATION)` too, and the message prints
    /// before the abort, as rustc's does), and so does a client of the
    /// compiled hosted libraries (PA46). An aborting client of a
    /// separately built core without them keeps the shared abort: the
    /// reference instantiates core's private `panic_bounds_check` there.
    /// A cleanup's panics arise only in an unwinding session.
    fn runtime_panic(&mut self, panic: Panic) -> u32 {
        let cleanup = matches!(panic, Panic::InCleanup | Panic::CannotUnwind);
        let def = match self.unwind || !cleanup {
            true => self
                .typed
                .runtime_panics
                .get(panic as usize)
                .copied()
                .unwrap_or(NONE),
            false => NONE,
        };
        let sourced = def != NONE
            && (self.body_of.get(def as usize).is_some_and(|&at| at != NONE)
                || (self.unwind || self.k.hosted) && self.k.imported.contains(def));
        if !sourced {
            return NONE;
        }
        self.demand_proc(def);
        def
    }

    /// Branches to the runtime's panic for `check` when `cond` holds, if
    /// the session unwinds through the runtime and the check belongs to
    /// a statement ([`super::func::Scratch::site`]): the panic block
    /// follows the branch (the call's location is the statement's, its
    /// caller's in a tracked body), then the statement continues. A check
    /// in a handler region without the runtime aborts in its own block,
    /// as no other region's path may meet it.
    pub(super) fn runtime_guard(&mut self, cond: Operand, check: Check) -> bool {
        let panic = match check {
            Check::Bounds(..) => Panic::Bounds,
            Check::Panic(panic) => panic,
        };
        let site = self.f.site.filter(|_| self.typed.callers.location != NONE);
        let def = match site {
            Some(_) => self.runtime_panic(panic),
            None => NONE,
        };
        if def == NONE && !self.f.eh.open {
            return false;
        }
        let (fail, next) = (self.label(), self.label());
        self.terminate(Term::Branch {
            cond,
            then: fail,
            els: next,
        });
        self.start(fail);
        match site {
            Some((frame, node)) if def != NONE => self.runtime_call(frame, node, def, check),
            _ => self.call_abort(),
        }
        self.terminate(Term::Unreachable);
        self.start(next);
        true
    }

    /// The call of the runtime's function for `panic` at `node`, else of
    /// the abort.
    pub(super) fn located_panic(&mut self, frame: Frame, node: u32, panic: Panic) {
        match self.runtime_panic(panic) {
            NONE => self.call_abort(),
            def => self.runtime_call(frame, node, def, Check::Panic(panic)),
        }
    }

    /// The call of runtime panic function `def` for `check` at `node`.
    fn runtime_call(&mut self, frame: Frame, node: u32, def: u32, check: Check) {
        let start = self.p.args.len();
        if let Check::Bounds(index, len) = check {
            self.p.args.extend([index, len]);
        }
        if self.tracks(def) {
            match self.check_location(frame, node) {
                Ok(location) => self.p.args.push(location),
                Err(_) => {
                    self.p.args.truncate(start);
                    self.call_abort();
                    return;
                }
            }
        }
        let passed = (self.p.args.len() - start) as u32;
        let call = self.call_site(Operand::Sym(def), passed, u32::MAX, true);
        self.emit(Inst::Call {
            dst: 0,
            ret: Ty::Void,
            call,
        });
    }

    /// A destructor's failure during cleanup (`panic_in_cleanup`), or
    /// an unwind out of a body that cannot unwind
    /// (`panic_cannot_unwind`): the runtime's panic when the session has
    /// it, else the abort.
    pub(super) fn cleanup_panic(&mut self, panic: Panic) {
        let def = self.runtime_panic(panic);
        if def == NONE {
            self.call_abort();
            return;
        }
        let call = self.call_site(Operand::Sym(def), 0, u32::MAX, true);
        self.emit(Inst::Call {
            dst: 0,
            ret: Ty::Void,
            call,
        });
    }

    /// The C runtime's `abort`.
    pub(super) fn call_abort(&mut self) {
        self.demand_special(SYM_ABORT);
        let call = self.call_site(Operand::Sym(SYM_ABORT), 0, u32::MAX, true);
        self.emit(Inst::Call {
            dst: 0,
            ret: Ty::Void,
            call,
        });
    }
}
