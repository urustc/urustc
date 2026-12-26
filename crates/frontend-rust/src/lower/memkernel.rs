//! The C library's memory functions ([`MEMORY_KERNELS`]): `memcpy`,
//! `memmove`, `memset` and `memcmp` for a copy, a fill or a comparison
//! whose length the unit does not unroll ([`super::memintrinsic`]). The
//! backend knows them by name: a length it finds constant is expanded in
//! place, another is the library's vector loop, where a loop of loads
//! and stores written here was a byte at a time (a self-built compiler
//! spent a tenth of its instructions in such loops).
//!
//! A function's name is taken as a float kernel's is ([`super::link`]):
//! declared here when new, a compatible foreign declaration's otherwise;
//! either is stated to have C linkage, without which the name means
//! nothing to the backend ([`crate::lowered::Program::c_library`]).
//! A unit that defines the name itself, or declares it with another
//! signature, is not given a call of it: its definition's body may be
//! the very copy being lowered. The caller then writes its loop.

use super::Lower;
use crate::lowered::{Function, Inst, MEMORY_KERNELS, Operand, SYM_MEMORY, Sym, memory_signature};

/// A memory function's state in [`super::Demand::memory`]: not yet
/// asked for, the C library's here, or another's.
const UNASKED: u8 = 0;
const USABLE: u8 = 1;
const REFUSED: u8 = 2;

impl Lower<'_> {
    /// A call of memory function `k` with its three `operands`; `None`
    /// when the name is not the C library's in this unit.
    pub(super) fn memory_kernel_call(
        &mut self,
        k: usize,
        operands: [Operand; 3],
    ) -> Option<Operand> {
        let sym = SYM_MEMORY + k as u32;
        if !self.demand_memory(sym) {
            return None;
        }
        self.p.args.extend_from_slice(&operands);
        let call = self.call_site(Operand::Sym(sym), 3, u32::MAX, false);
        let dst = self.temp();
        self.emit(Inst::Call {
            dst,
            ret: MEMORY_KERNELS[k].2,
            call,
        });
        Some(Operand::Temp(dst))
    }

    /// Demands memory function `sym`: whether the unit may call it. It
    /// is declared unless a compatible declaration already took its
    /// name.
    pub(super) fn demand_memory(&mut self, sym: Sym) -> bool {
        let k = (sym - SYM_MEMORY) as usize;
        if self.demand.memory[k] == UNASKED {
            self.demand.memory[k] = match self.link_memory(sym) {
                Some(declare) => {
                    if declare {
                        self.demand.queue.push_back(sym);
                    }
                    USABLE
                }
                None => REFUSED,
            };
        }
        self.demand.memory[k] == USABLE
    }

    /// Memory function `sym`'s declaration.
    pub(super) fn memory_kernel(&mut self, sym: Sym) {
        let (params, result) = memory_signature(sym, self.platform);
        let at = self.p.types.len() as u32;
        self.p.types.extend_from_slice(&params);
        self.p.functions.push(Function {
            sym,
            params: at,
            param_count: params.len() as u32,
            slots: at + params.len() as u32,
            slot_count: 0,
            ret: result,
            objs: self.p.objs.len() as u32,
            noreturn: false,
            entry: false,
            blocks: self.p.blocks.len() as u32,
            blocks_end: self.p.blocks.len() as u32,
            declare: true,
            abi: u32::MAX,
            weak: false,
        });
    }
}
