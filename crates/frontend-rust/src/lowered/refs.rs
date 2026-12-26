//! What a program's functions and globals refer to, and the removal of
//! the ones that refer to a procedure the unit could not make (a source
//! core compiles its concrete functions for its clients, and one
//! outside the lowering profile stays its clients' template).
//!
//! A reference is a symbol or a data global named by an operand, an
//! address instruction, a call or a data relocation. A function or
//! global that refers to a missing procedure, directly or through
//! others, is dead: the writer skips it, so every symbol the written
//! unit names is one it defines or declares.

use super::{DataItem, Function, Global, Inst, Operand, Program, Sym, Term};
use crate::names::FxMap;

/// What an operand, instruction or data item names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ref {
    Sym(Sym),
    Data(u32),
}

impl Program {
    fn operand_ref(operand: Operand, out: &mut impl FnMut(Ref)) {
        match operand {
            Operand::Sym(sym) => out(Ref::Sym(sym)),
            Operand::Data(data) => out(Ref::Data(data)),
            Operand::Temp(_)
            | Operand::Param(_)
            | Operand::Int(_)
            | Operand::Lit(_)
            | Operand::Null
            | Operand::Slot(_)
            | Operand::Obj(_) => {}
        }
    }

    fn args_refs(&self, args: u32, count: u32, out: &mut impl FnMut(Ref)) {
        for &arg in &self.args[args as usize..(args + count) as usize] {
            Self::operand_ref(arg, out);
        }
    }

    fn inst_refs(&self, inst: Inst, out: &mut impl FnMut(Ref)) {
        match inst {
            Inst::Unary { a, .. }
            | Inst::Convert { a, .. }
            | Inst::Copy { a, .. }
            | Inst::NonNull { a, .. } => Self::operand_ref(a, out),
            Inst::Binary { a, b, .. } | Inst::Cmp { a, b, .. } | Inst::Vector { a, b, .. } => {
                Self::operand_ref(a, out);
                Self::operand_ref(b, out);
            }
            Inst::Store { value, .. } => Self::operand_ref(value, out),
            Inst::Addr { sym, .. } => out(Ref::Sym(sym)),
            Inst::DataAddr { data, .. } => out(Ref::Data(data)),
            Inst::Index { base, offset, .. }
            | Inst::Element { base, offset, .. }
            | Inst::IndexOf { base, offset, .. } => {
                Self::operand_ref(base, out);
                Self::operand_ref(offset, out);
            }
            Inst::LoadPtr { ptr, .. }
            | Inst::LoadVolatile { ptr, .. }
            | Inst::VaStart { list: ptr }
            | Inst::VaArg { list: ptr, .. }
            | Inst::Asm { ptr, .. } => Self::operand_ref(ptr, out),
            Inst::StorePtr { value, ptr, .. } | Inst::StoreVolatile { value, ptr, .. } => {
                Self::operand_ref(value, out);
                Self::operand_ref(ptr, out);
            }
            Inst::CopyObj { src, dst, .. } => {
                Self::operand_ref(src, out);
                Self::operand_ref(dst, out);
            }
            Inst::Atomic { at, .. } => {
                let op = self.atomics[at as usize];
                Self::operand_ref(op.ptr, out);
                Self::operand_ref(op.a, out);
                Self::operand_ref(op.b, out);
            }
            Inst::Fused { args, .. } => self.args_refs(args, 3, out),
            Inst::Pages { more, .. } => {
                if let Some(more) = more {
                    Self::operand_ref(more, out);
                }
            }
            Inst::AsmCall { args, count, .. } => self.args_refs(args, count, out),
            Inst::Call { call, .. } => {
                let site = self.calls[call as usize];
                Self::operand_ref(site.callee, out);
                self.args_refs(site.args, site.count, out);
            }
            Inst::Load { .. }
            | Inst::SlotAddr { .. }
            | Inst::EhTry { .. }
            | Inst::EhCleanup { .. }
            | Inst::EhEnd
            | Inst::EhCatchAll { .. }
            | Inst::Exception { .. } => {}
        }
    }

    /// Every symbol and data global function `f`'s blocks name.
    pub fn function_refs(&self, f: &Function, out: &mut impl FnMut(Ref)) {
        for block in &self.blocks[f.blocks as usize..f.blocks_end as usize] {
            for &inst in &self.insts[block.first as usize..block.end as usize] {
                self.inst_refs(inst, out);
            }
            match block.term {
                Term::Branch { cond, .. } => Self::operand_ref(cond, out),
                Term::Return { value, .. } => Self::operand_ref(value, out),
                Term::Jump(_) | Term::ReturnVoid | Term::Unreachable => {}
            }
        }
    }

    /// Every symbol and data global `global`'s items name.
    pub fn global_refs(&self, global: &Global, out: &mut impl FnMut(Ref)) {
        for &item in &self.data[global.items as usize..global.items_end as usize] {
            match item {
                DataItem::Addr { global, .. } => out(Ref::Data(global)),
                DataItem::Function(sym) => out(Ref::Sym(sym)),
                DataItem::Scalar { .. } | DataItem::Zero(_) => {}
            }
        }
    }

    /// Marks dead every function and global that names one of `missing`
    /// (procedures the unit did not make) or a data global holding one
    /// of `broken` (data items left unresolved), directly or through
    /// other functions and globals. Returns whether anything died.
    pub fn remove_users(&mut self, missing: &[Sym], broken: &[u32]) -> bool {
        // Users by what they name: a function is its index, a global
        // its index above the functions'.
        let functions = self.functions.len() as u32;
        let mut uses: Vec<(Ref, u32)> = Vec::new();
        if let Some(native) = &self.native {
            native.references(&mut uses);
        } else {
            for (at, f) in self.functions.iter().enumerate() {
                self.function_refs(f, &mut |r| uses.push((r, at as u32)));
                if let Some(&u) = self.assembly_functions.get(&(at as u32)) {
                    self.args_refs(u.args, u.count, &mut |r| uses.push((r, at as u32)));
                }
            }
        }
        for (at, g) in self.globals.iter().enumerate() {
            self.global_refs(g, &mut |r| uses.push((r, functions + at as u32)));
        }
        uses.sort_unstable();
        uses.dedup();
        let mut dead = vec![false; self.functions.len() + self.globals.len()];
        let mut work: Vec<Ref> = missing.iter().map(|&sym| Ref::Sym(sym)).collect();
        // A function made under a missing symbol is its own remnant.
        let missing_syms: FxMap<Sym, ()> = missing.iter().map(|&sym| (sym, ())).collect();
        for (at, f) in self.functions.iter().enumerate() {
            if !f.declare && missing_syms.contains_key(&f.sym) {
                dead[at] = true;
            }
        }
        for &item in broken {
            let holder = (self.globals.iter()).position(|g| (g.items..g.items_end).contains(&item));
            if let Some(g) = holder
                && !dead[self.functions.len() + g]
            {
                dead[self.functions.len() + g] = true;
                work.push(Ref::Data(g as u32));
            }
        }
        while let Some(target) = work.pop() {
            let first = uses.partition_point(|&(r, _)| r < target);
            for &(r, user) in &uses[first..] {
                if r != target {
                    break;
                }
                if dead[user as usize] {
                    continue;
                }
                dead[user as usize] = true;
                work.push(match user < functions {
                    true => Ref::Sym(self.functions[user as usize].sym),
                    false => Ref::Data(user - functions),
                });
            }
        }
        let mut any = false;
        for (at, _) in dead.iter().enumerate().filter(|&(_, &dead)| dead) {
            any = true;
            match at < self.functions.len() {
                true => self.dead_functions.insert(at as u32, ()),
                false => (self.dead_globals).insert((at - self.functions.len()) as u32, ()),
            };
        }
        any
    }

    /// The procedures the unit defines: each function made and not dead.
    pub fn defined(&self) -> FxMap<Sym, ()> {
        (self.functions.iter().enumerate())
            .filter(|&(at, f)| !f.declare && !self.dead_functions.contains_key(&(at as u32)))
            .map(|(_, f)| (f.sym, ()))
            .collect()
    }
}
