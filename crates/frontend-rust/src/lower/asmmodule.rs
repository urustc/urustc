//! Module and naked assembly (PA42). A `global_asm!` block, a module
//! constant's initializer ([`crate::expand`]'s `asmargs`), is never
//! evaluated: it lowers once to its `assembly` definition and an
//! `assembly_global @asmN(ARGS)` line after the functions. A naked
//! function is its declaration and an `assembly_function` whose one
//! block invokes its `naked_asm!` block and is unreachable after it, as
//! the reference writes them. Both blocks' operands are `const` and
//! `sym` only ([`crate::types::asm`]): immediates and symbols, so their
//! invocations need no code; the values before the call (inline
//! constants, function items) only give their operands.

use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::bodies::{Rvalue, StmtKind};
use crate::lowir::{AsmUse, Function, Inst, ObjAbi, Ty};
use crate::names::NONE;
use crate::syntax::asm_option;

impl Lower<'_> {
    /// Whether constant `def`'s initializer is a `global_asm!` block.
    pub(super) fn is_global_asm(&self, def: u32) -> bool {
        let at = self.init_of.get(def as usize).copied().unwrap_or(NONE);
        if at == NONE || self.typed.asms.is_empty() {
            return false;
        }
        let blocks = self.b.ranges(at as usize)[3].clone();
        let values = self.b.ranges(at as usize)[1].start;
        let entry = self.b.blocks[blocks.start];
        self.b.stmts[entry.first as usize..entry.end as usize]
            .iter()
            .any(|stmt| match stmt.kind {
                StmtKind::Value(id) => self.asm_kind(values, id) & asm_option::GLOBAL != 0,
                _ => false,
            })
    }

    /// The module options of value `id` (of the body whose values start
    /// at `values`) when it calls an assembly block, else 0.
    fn asm_kind(&self, values: usize, id: u32) -> u16 {
        let Rvalue::Call { callee, .. } = self.b.values[values + id as usize].rvalue else {
            return 0;
        };
        match self.b.values[values + callee as usize].rvalue {
            Rvalue::Asm(record) => self
                .typed
                .asms
                .get(record as usize)
                .map_or(0, |r| r.options & (asm_option::GLOBAL | asm_option::NAKED)),
            _ => 0,
        }
    }

    /// Lowers constant `def`'s `global_asm!` block as an `assembly_global`
    /// invocation.
    pub(super) fn global_asm(&mut self, def: u32) -> LResult<()> {
        let at = self.init_of[def as usize] as usize;
        let record = self.b.bodies[at];
        let [locals, values, _, blocks, projections] = self.b.ranges(at);
        let frame = Frame {
            file: record.source.0,
            locals: locals.start,
            values: values.start,
            blocks: blocks.start,
            projections: projections.start,
            result: record.result,
        };
        self.begin();
        self.f.body = at;
        self.reset_values(values.len(), projections.len());
        let u = self.module_asm(frame, asm_option::GLOBAL)?;
        self.p.assembly_globals.push(u);
        Ok(())
    }

    /// When body `at` is a naked function's: its declaration, of the
    /// signature types the caller pushed, and its body `frame`'s
    /// `naked_asm!` block as its assembly function.
    pub(super) fn naked_body(
        &mut self,
        frame: Frame,
        at: usize,
        (params, count, ret): (u32, u32, Option<Ty>),
        (objs, ret_obj): (u32, Option<ObjAbi>),
    ) -> LResult<bool> {
        let record = self.b.bodies[at];
        if record.closure != NONE || !self.typed.naked.contains_key(&record.def) {
            return Ok(false);
        }
        let sym = match self.mono.body_instance(at) {
            Some(i) => crate::lowir::SYM_INST + i,
            None => record.def,
        };
        let ret = ret.unwrap_or(Ty::Void);
        let u = self.module_asm(frame, asm_option::NAKED)?;
        let at = self.p.types.len() as u32;
        self.p.functions.push(Function {
            sym,
            params,
            param_count: count,
            slots: at,
            slot_count: 0,
            ret,
            objs: self.p.objs.len() as u32,
            noreturn: false,
            entry: false,
            blocks: self.p.blocks.len() as u32,
            blocks_end: self.p.blocks.len() as u32,
            declare: true,
            abi: u32::MAX,
            weak: false,
        });
        self.record_fn_abi(objs, ret_obj, false);
        let function = self.p.functions.len() as u32 - 1;
        self.p.assembly_functions.insert(function, u);
        Ok(true)
    }

    /// The invocation of `frame`'s body's assembly block of module option
    /// `kind`: the entry block's values before it give its operands, and
    /// neither they nor the call may need code.
    fn module_asm(&mut self, frame: Frame, kind: u16) -> LResult<AsmUse> {
        let entry = self.b.blocks[frame.blocks];
        let first = self.p.insts.len();
        for at in entry.first..entry.end {
            let stmt = self.b.stmts[at as usize];
            let StmtKind::Value(id) = stmt.kind else {
                continue;
            };
            let value = self.b.values[frame.values + id as usize];
            if let Rvalue::Call {
                signature,
                callee,
                args,
            } = value.rvalue
                && self.asm_kind(frame.values, id) & kind != 0
                && let Rvalue::Asm(record) = self.b.values[frame.values + callee as usize].rvalue
            {
                self.asm_call(frame, (signature, record), args, stmt.source)?;
                let Some(&[Inst::AsmCall { asm, args, count }]) = self.p.insts.get(first..) else {
                    return Err(self.error(frame, stmt.source, UNSUPPORTED));
                };
                self.p.insts.truncate(first);
                return Ok(AsmUse { asm, args, count });
            }
            let operand = self.rvalue(frame, id, stmt.source)?;
            self.f.vals[id as usize] = operand;
        }
        let root = self.b.bodies[self.f.body].source.1;
        Err(self.error(frame, root, UNSUPPORTED))
    }
}
