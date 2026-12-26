//! Intrinsic helper procedures (`iteration/mutable-collections`): a call
//! of a memory intrinsic is `call @rg.intrinsic.NAME.tN`, a procedure of
//! its own with `[binding=internal]`. `N` is the helper's zero-based
//! order of first demand in the unit, across intrinsic names (the
//! operator typing handout's naming rule): each distinct helper takes
//! the next number when lowering first demands it
//! ([`Lower::demand_intrinsic`]: a call or reification in procedure
//! order, a constant's inlined address at its use, and a static's
//! relocation when the data is named after the queue drains), and
//! repeated uses share it. A helper is made earlier, while a constant
//! naming it is evaluated; interned types play no part in the number.
//!
//! A helper's identity is the callee's function item type, as the
//! reference keys it: a `ptr` function or atomic method by the lowering's
//! item type, so `read::<&'1 u32>` and `read::<&'2 u32>` of one body are
//! two helpers while two bodies' `read::<&'1 u32>` share one (raw memory
//! lowering), and operator typing's `ptr::read` in an `IterMut::next`
//! instance by its element with regions erased (`[&dyn Tr; 2]` looped
//! twice names one).

use super::{Lower, Sym};
use crate::lowered::{Inst, Operand, Term, Ty};
use crate::names::{FxMap, NONE};
use crate::types::ty::{List, Region, TyId, TyKind, Types};

/// The lowering's intrinsic helpers.
pub(super) struct Helpers {
    /// Per helper, its procedure.
    pub(super) procs: Vec<Proc>,
    /// The helpers demanded so far: the next demanded helper's number.
    pub(super) demanded: u32,
    /// By function item type (the lowering's), its raw memory lowering
    /// helper.
    pub(super) items: FxMap<TyId, u32>,
    /// By element type with regions erased ([`Helpers::keys`]), the
    /// helper of operator typing's slice `read`.
    reads: FxMap<TyId, u32>,
    /// The table of the erased element types.
    keys: Types,
}

impl Default for Helpers {
    fn default() -> Helpers {
        Helpers {
            procs: Vec::new(),
            demanded: 0,
            items: FxMap::default(),
            reads: FxMap::default(),
            keys: Types::new(),
        }
    }
}

/// An intrinsic procedure.
#[derive(Clone, Copy)]
pub(super) enum Proc {
    /// Operator typing's `ptr::read` of a `(size, align)` object in an
    /// `IterMut` body.
    SliceRead(u64, u32),
    /// A `ptr` function ([`crate::names::library::PTR_FNS`] index) over
    /// its element type (the lowering's table), raw memory lowering.
    Ptr(usize, TyId),
    /// An atomic method ([`crate::names::library::ATOMIC_METHODS`]
    /// index), raw memory lowering.
    Atomic(usize),
}

impl Lower<'_> {
    /// A call of `ptr::read` of a `size`-byte object at `src` into `dst`
    /// from an `IterMut::next` body over elements `elem`: its helper, one
    /// per element with regions erased (`empty-zst`'s two loops call
    /// one).
    pub(super) fn read_intrinsic(
        &mut self,
        (size, align): (u64, u32),
        elem: TyId,
        (dst, src): (Operand, Operand),
    ) {
        let x = erased(&mut self.helpers.keys, &self.typed.types, elem);
        let known = x.and_then(|x| self.helpers.reads.get(&x).copied());
        let k = match known {
            Some(k) => k,
            None => {
                let k = self.p.symbols.intrinsics.len() as u32;
                self.p.symbols.intrinsics.push(("read", NONE));
                self.helpers.procs.push(Proc::SliceRead(size, align));
                if let Some(x) = x {
                    self.helpers.reads.insert(x, k);
                }
                self.demand_intrinsic(crate::lowered::SYM_INTRINSIC + k);
                k
            }
        };
        let sym = crate::lowered::SYM_INTRINSIC + k;
        self.p.args.extend_from_slice(&[dst, src]);
        let call = self.call_site(Operand::Sym(sym), 2, u32::MAX, false);
        self.emit(Inst::Call {
            dst: 0,
            ret: Ty::Void,
            call,
        });
    }

    /// Intrinsic procedure `sym`: operator typing's `read(dst, src)`
    /// copies the object; raw memory lowering's are
    /// [`Lower::pa28_procedure`]'s.
    pub(super) fn intrinsic_procedure(&mut self, sym: Sym) -> super::LResult<()> {
        let (size, align) = match self.helpers.procs[(sym - crate::lowered::SYM_INTRINSIC) as usize]
        {
            Proc::SliceRead(size, align) => (size, align),
            proc => return self.pa28_procedure(sym, proc),
        };
        self.begin();
        let first = self.p.types.len() as u32;
        self.push_result_place();
        self.p.types.push(Ty::Ptr);
        self.copy_obj(size, align, Operand::Param(1), Operand::Param(0));
        self.terminate(Term::ReturnVoid);
        self.finish(sym, first, 2, Ty::Void, false, false);
        Ok(())
    }
}

/// `ty` of `from` (the lowering's table) in table `to`, its regions
/// erased (`'^0`); `None` for a kind not tracked (a const-generic array,
/// a parameter, projection or opaque type, which no instance holds).
fn erased(to: &mut Types, from: &Types, ty: TyId) -> Option<TyId> {
    let erased_region = Region::bound(0, 0);
    let all = |to: &mut Types, list: List| {
        from.list(list)
            .iter()
            .map(|&t| erased(to, from, t))
            .collect::<Option<Vec<TyId>>>()
    };
    let regions = |to: &mut Types, list: List| {
        to.intern_list(&vec![erased_region.raw(); from.list(list).len()])
    };
    let kind = match from.kind(ty) {
        TyKind::Never | TyKind::Foreign { .. } | TyKind::Prim(_) => return Some(ty),
        TyKind::Tuple(items) => {
            let items = all(to, items)?;
            return Some(to.tuple(&items));
        }
        TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } => TyKind::Array {
            elem: erased(to, from, elem)?,
            len_lo,
            len_hi,
        },
        TyKind::Slice(elem) => TyKind::Slice(erased(to, from, elem)?),
        TyKind::Pattern { base, pat } => TyKind::Pattern {
            base: erased(to, from, base)?,
            pat: to.pattern_from(from, pat),
        },
        TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
            mutable,
            pointee: erased(to, from, pointee)?,
        },
        TyKind::Reference {
            mutable, referent, ..
        } => TyKind::Reference {
            mutable,
            region: erased_region,
            referent: erased(to, from, referent)?,
        },
        TyKind::Adt { def, args, targs } => {
            let items = all(to, targs)?;
            TyKind::Adt {
                def,
                args: regions(to, args),
                targs: to.intern_list(&items),
            }
        }
        TyKind::ConstValue { ty: scalar, value } => {
            let scalar = erased(to, from, scalar)?;
            return Some(to.const_value(scalar, from.value(value)));
        }
        // Function pointers, items, closures and objects too, each region
        // erased (`[fn() -> u64; 2]` or `[&dyn Tr; 2]` looped over twice
        // named two `read` procedures, the reference one).
        TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params,
            result,
        } => {
            let params = all(to, params)?;
            let result = erased(to, from, result)?;
            return Some(to.function_abi(u32::from(binders), &params, result, is_unsafe, c_abi));
        }
        TyKind::FnItem {
            def,
            sig,
            args,
            targs,
        } => {
            let args = match args == from.item_marker {
                true => to.item_marker,
                false => regions(to, args),
            };
            let sig = erased(to, from, sig)?;
            let items = all(to, targs)?;
            TyKind::FnItem {
                def,
                sig,
                args,
                targs: to.intern_list(&items),
            }
        }
        TyKind::Closure { id, args, targs } => {
            let items = all(to, targs)?;
            TyKind::Closure {
                id,
                args: regions(to, args),
                targs: to.intern_list(&items),
            }
        }
        TyKind::Dynamic {
            shape, args, targs, ..
        } => {
            let shape = to.intern_list(from.list(shape));
            let items = all(to, targs)?;
            TyKind::Dynamic {
                shape,
                args: regions(to, args),
                targs: to.intern_list(&items),
                region: erased_region,
            }
        }
        TyKind::ArrayN { .. }
        | TyKind::Param { .. }
        | TyKind::ConstParam { .. }
        | TyKind::Projection { .. }
        | TyKind::Opaque { .. } => return None,
    };
    Some(to.intern(kind))
}
