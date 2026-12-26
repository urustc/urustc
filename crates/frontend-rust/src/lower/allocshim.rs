//! rustc's default allocator shim: a whole graph whose program has no
//! `#[global_allocator]` but a `#![default_lib_allocator]` crate (std)
//! defines alloc's allocator entry points itself, as rustc's allocator
//! module does for `AllocatorKind::Default`. Each of alloc's foreign
//! declarations, once lowering demands it, is defined in place of its
//! declaration as a forwarding procedure:
//!
//! - `__rust_alloc`, `__rust_dealloc`, `__rust_realloc` and
//!   `__rust_alloc_zeroed` call std's `__rdl_*` of the same method, each
//!   `Alignment` argument (passed by its object's address) read as its
//!   word;
//! - `__rust_alloc_error_handler` calls `__rg_oom` when a crate defines
//!   `#[alloc_error_handler]` (std's `rust_oom`), else alloc's
//!   `__rdl_alloc_error_handler`;
//! - `__rust_no_alloc_shim_is_unstable_v2` returns.
//!
//! The procedures carry no slots, as the reference's (its `xid` graph:
//! `%t0 = load i64 %p1` then `call ptr @__rdl_alloc(%p0, %t0)`).

use super::aggr::Repr;
use super::{LResult, Lower, UNSUPPORTED};
use crate::lowered::{Inst, Operand, Term, Ty};
use crate::types::ty::{self, TyId, TyKind};

impl Lower<'_> {
    /// The procedure the default allocator shim forwards foreign
    /// declaration `def` to (`Some("")` for one that only returns), or
    /// `None` when `def` is no allocator entry point of a program with
    /// the default allocator.
    fn default_allocator_target(&self, def: u32) -> Option<&'static str> {
        let state = self.sites?.expansion;
        if !state.allocators.is_empty() || state.allocator_roots & 2 == 0 {
            return None;
        }
        Some(match self.p.symbols.named.get(&def)?.as_str() {
            "__rust_alloc" => "__rdl_alloc",
            "__rust_dealloc" => "__rdl_dealloc",
            "__rust_realloc" => "__rdl_realloc",
            "__rust_alloc_zeroed" => "__rdl_alloc_zeroed",
            "__rust_alloc_error_handler" if state.alloc_error_handler => "__rg_oom",
            "__rust_alloc_error_handler" => "__rdl_alloc_error_handler",
            "__rust_no_alloc_shim_is_unstable_v2" => "",
            _ => return None,
        })
    }

    /// Defines foreign declaration `def` as its default allocator shim
    /// when it is one; `false` leaves it a declaration.
    pub(super) fn allocator_shim(&mut self, def: u32) -> LResult<bool> {
        let Some(target) = self.default_allocator_target(def) else {
            return Ok(false);
        };
        let callee = match target {
            "" => None,
            name => match self.linked_definition(name) {
                Some(owner) => Some(owner),
                None => return Ok(false),
            },
        };
        let typed = self.typed;
        let item = (typed.def_type(def)).ok_or_else(|| self.def_error(def, UNSUPPORTED))?;
        let TyKind::FnItem { sig, .. } = typed.types.kind(item) else {
            return Err(self.def_error(def, UNSUPPORTED));
        };
        let TyKind::Function { params, result, .. } = typed.types.kind(sig) else {
            return Err(self.def_error(def, UNSUPPORTED));
        };
        let params: Vec<TyId> = typed.types.list(params).to_vec();
        let ret = match result {
            ty::UNIT | ty::NEVER => Ty::Void,
            t => match self.repr(t) {
                Some(Repr::Scalar(ty)) => ty,
                _ => return Err(self.def_error(def, UNSUPPORTED)),
            },
        };
        self.begin();
        let first = self.p.types.len() as u32;
        let mut args: Vec<Operand> = Vec::with_capacity(params.len());
        for t in params {
            let at = self.p.types.len() as u32 - first;
            match self.repr(t) {
                // A `NonNull<u8>` passes as its pointer.
                Some(Repr::Scalar(ty) | Repr::Obj { abi: Some(ty), .. }) => {
                    self.p.types.push(ty);
                    args.push(Operand::Param(at));
                }
                // An `Alignment` passes by its object's address.
                Some(Repr::Obj {
                    size, abi: None, ..
                }) if size == self.word_size() => {
                    self.p.types.push(Ty::Ptr);
                    let dst = self.temp();
                    self.emit(Inst::LoadPtr {
                        dst,
                        ty: self.word,
                        ptr: Operand::Param(at),
                    });
                    args.push(Operand::Temp(dst));
                }
                _ => return Err(self.def_error(def, UNSUPPORTED)),
            }
        }
        let count = self.p.types.len() as u32 - first;
        let noreturn = result == ty::NEVER;
        let mut value = None;
        if let Some(callee) = callee {
            self.demand_proc(callee);
            let passed = args.len() as u32;
            self.p.args.extend(args);
            let call = self.call_site(Operand::Sym(callee), passed, u32::MAX, false);
            let dst = if ret == Ty::Void { 0 } else { self.temp() };
            self.emit(Inst::Call { dst, ret, call });
            value = (ret != Ty::Void).then_some(Operand::Temp(dst));
        }
        self.terminate(match (noreturn && callee.is_some(), value) {
            (true, _) => Term::Unreachable,
            (false, Some(value)) => Term::Return { ty: ret, value },
            (false, None) => Term::ReturnVoid,
        });
        self.finish(def, first, count, ret, noreturn, false);
        Ok(true)
    }
}
