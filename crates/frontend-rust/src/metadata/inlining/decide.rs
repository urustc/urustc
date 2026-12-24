//! What a body's calls answer at run time, or in a constant.

use super::draft::Draft;
use crate::bodies::{Rvalue, StmtKind};
use crate::names::{Crate, NONE};
use crate::types::ty::{TyId, TyKind};
use crate::types::{Scalar, Typed};

/// When a body runs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Time {
    /// In a client's program or in one of its constants.
    Any,
    Program,
    Constant,
}

impl Draft {
    /// Makes a call of `const_eval_select` the one that it selects at
    /// `time`, and the answer of `ub_checks` known.
    pub fn decide(&mut self, k: &Crate, typed: &Typed, time: Time) {
        if time == Time::Any {
            return;
        }
        for at in 0..self.blocks.len() {
            for n in 0..self.blocks[at].stmts.len() {
                let StmtKind::Value(v) = self.blocks[at].stmts[n].kind else {
                    continue;
                };
                let Rvalue::Call { callee, args, .. } = self.values[v as usize].rvalue else {
                    continue;
                };
                let Some(def) = self.function(callee) else {
                    continue;
                };
                if !crate::lower::intrinsic_decl(k, typed, def) {
                    continue;
                }
                let decided = match k.name(k.defs[def as usize].name) {
                    "ub_checks" => {
                        self.scalars.push(Scalar::Bool(time == Time::Constant));
                        Some(Rvalue::Scalar(self.scalars.len() as u32 - 1))
                    }
                    "const_eval_select" => self.selected(typed, args, time),
                    _ => None,
                };
                if let Some(rvalue) = decided {
                    self.values[v as usize].rvalue = rvalue;
                }
            }
        }
    }

    /// The call that `const_eval_select` with argument list `args` is at
    /// `time`: of one of its functions, on the fields of its tuple.
    fn selected(&mut self, typed: &Typed, args: u32, time: Time) -> Option<Rvalue> {
        let list = |d: &Draft, args: u32| {
            let args = args as usize;
            d.args[args + 1..=args + d.args[args] as usize].to_vec()
        };
        let &[tuple, constant, program] = &list(self, args)[..] else {
            return None;
        };
        let fields = match self.values[self.is(tuple) as usize].rvalue {
            Rvalue::Unit => Vec::new(),
            Rvalue::Aggregate {
                variant: NONE,
                args,
            } => list(self, args),
            _ => return None,
        };
        let callee = match time {
            Time::Constant => constant,
            _ => program,
        };
        let item: TyId = self.values[self.is(callee) as usize].ty;
        let TyKind::FnItem { sig: signature, .. } = typed.types.kind(item) else {
            return None;
        };
        let args = self.args.len() as u32;
        self.args.push(fields.len() as u32);
        self.args.extend(fields);
        Some(Rvalue::Call {
            signature,
            callee,
            args,
        })
    }
}
