//! Raw memory lowering's library intrinsics: the `ptr` module's memory
//! functions and `atomic::AtomicU32`, declarations name resolution
//! publishes without syntax.
//!
//! Each `ptr` function is `unsafe fn NAME<T>(...)` over one implicitly
//! sized `T`: `read`, `read_unaligned` and `read_volatile` take `*const
//! T` and return `T`; `write`, `write_unaligned` and `write_volatile`
//! take `*mut T` and `T`; `copy` and `copy_nonoverlapping` take `*const
//! T`, `*mut T` and a `usize` count; `write_bytes` takes `*mut T`, a `u8`
//! fill and a count. All but the volatile pair are `const fn`s.
//!
//! `AtomicU32` is a struct with one library-private `u32` field and
//! interior mutability, neither `Copy` nor `Clone`; its `new` is the
//! record's constructor (a `const fn(u32) -> AtomicU32`). Its methods
//! take `&self` (one late-bound lifetime) and the atomic `Ordering`s, and
//! the typer meets them as the aggregate's inherent members (the
//! aggregate stands for its own impl owner).
//!
//! The typer states every published one at its start, after the library
//! aggregates and before the library traits, in [`DECLARATION_ORDER`]
//! (the reference's types view: its intrinsic table's order, which
//! interleaves the two families).

use super::adt::{Adt, Field};
use super::drops::SelfInfo;
use super::library::LIBRARY_PRIVATE;
use super::ty::{self, List, Region, TyId, TyKind};
use super::{Cx, TResult};
use crate::names::NONE;
use crate::names::library::{ATOMIC_METHODS, PTR_FNS};
use crate::syntax::Shape;

/// One published library function: a `ptr` function or an atomic method
/// by its index.
#[derive(Clone, Copy)]
enum Intrinsic {
    Ptr(usize),
    Atomic(usize),
}

/// The reference's declaration order of the published functions.
const DECLARATION_ORDER: [Intrinsic; 22] = {
    use Intrinsic::{Atomic, Ptr};
    [
        Ptr(0),     // read_volatile
        Ptr(1),     // write_volatile
        Atomic(0),  // load
        Atomic(1),  // store
        Atomic(2),  // swap
        Atomic(3),  // fetch_add
        Atomic(4),  // compare_exchange
        Atomic(5),  // compare_exchange_weak
        Atomic(6),  // fetch_sub
        Atomic(7),  // fetch_and
        Atomic(8),  // fetch_or
        Atomic(9),  // fetch_xor
        Atomic(10), // fetch_nand
        Ptr(2),     // read
        Ptr(3),     // write
        Atomic(11), // fetch_min
        Atomic(12), // fetch_max
        Ptr(4),     // read_unaligned
        Ptr(5),     // write_unaligned
        Ptr(6),     // copy_nonoverlapping
        Ptr(7),     // copy
        Ptr(8),     // write_bytes
    ]
};

impl Cx<'_> {
    /// Declares `struct AtomicU32 { value: u32 }` with its constructor
    /// `new` (stated with the library aggregates, after `ManuallyDrop`).
    pub(super) fn declare_atomic_u32(&mut self) -> TResult<()> {
        let def = self.k.library.atomic_u32;
        if def == NONE {
            return Ok(());
        }
        let ctor = def + 1;
        let ty = self.out.types.intern(TyKind::Adt {
            def,
            args: List::EMPTY,
            targs: List::EMPTY,
        });
        self.out.def_ty[def as usize] = ty;
        let at = self.out.records.adts.len() as u32;
        self.out.records.of_def.insert(def, at);
        let first = self.out.records.variants.len() as u32;
        self.out.records.adts.push(Adt {
            ty,
            is_enum: false,
            is_union: false,
            first,
            count: 1,
            repr: Default::default(),
            derives: 0,
            file: NONE,
            node: NONE,
            module: 0,
            castable: false,
            non_exhaustive: false,
            drop: NONE,
        });
        self.out.generics.entry(def).or_default();
        self.push_variant(at, def, ctor, Shape::Record, NONE, NONE);
        let field = Field {
            ty: ty::U32,
            access: LIBRARY_PRIVATE,
        };
        self.out.records.push_named_field(first, "value", field);
        self.constructor_type(ctor)
    }

    /// Declares the published `ptr` functions and atomic methods in the
    /// reference's order.
    pub(super) fn declare_intrinsics(&mut self) {
        let lib = &self.k.library;
        let (ptr_fns, atomic) = (lib.ptr_fns, lib.atomic_methods);
        let atomic_ty = match lib.atomic_u32 {
            NONE => NONE,
            def => self.out.def_ty[def as usize],
        };
        for intrinsic in DECLARATION_ORDER {
            match intrinsic {
                // A `read` a `for` loop published is stated with the
                // slice iterators.
                Intrinsic::Ptr(k)
                    if ptr_fns[k] != NONE && self.out.def_ty[ptr_fns[k] as usize] == NONE =>
                {
                    self.declare_ptr_fn(ptr_fns[k], k);
                }
                Intrinsic::Atomic(k) if atomic != NONE && atomic_ty != NONE => {
                    self.declare_atomic_method(atomic + k as u32, k, atomic_ty);
                }
                _ => {}
            }
        }
    }

    /// `unsafe fn NAME<T>(...)`: `T`, its pointers, the signature, then
    /// the item (whose identity arguments are `[T]`).
    fn declare_ptr_fn(&mut self, def: u32, k: usize) {
        let param = def + 1;
        let (t, decl) = self.slice_param(param, 0, false);
        self.slice_generics(def, &[decl]);
        let types = &mut self.out.types;
        let (params, result): (Vec<TyId>, TyId) = match PTR_FNS[k] {
            "read_volatile" | "read" | "read_unaligned" => {
                let src = types.intern(TyKind::Pointer {
                    mutable: false,
                    pointee: t,
                });
                (vec![src], t)
            }
            "write_volatile" | "write" | "write_unaligned" => {
                let dst = types.intern(TyKind::Pointer {
                    mutable: true,
                    pointee: t,
                });
                (vec![dst, t], ty::UNIT)
            }
            "copy_nonoverlapping" | "copy" => {
                let src = types.intern(TyKind::Pointer {
                    mutable: false,
                    pointee: t,
                });
                let dst = types.intern(TyKind::Pointer {
                    mutable: true,
                    pointee: t,
                });
                (vec![src, dst, ty::USIZE], ty::UNIT)
            }
            _ => {
                let dst = types.intern(TyKind::Pointer {
                    mutable: true,
                    pointee: t,
                });
                (vec![dst, ty::U8, ty::USIZE], ty::UNIT)
            }
        };
        let params = types.intern_list(&params);
        let sig = types.intern(TyKind::Function {
            binders: 0,
            is_unsafe: true,
            c_abi: super::ty::Conv::Rust,
            params,
            result,
        });
        let targs = types.intern_list(&[t]);
        self.out.def_ty[def as usize] = types.intern(TyKind::FnItem {
            def,
            sig,
            args: List::EMPTY,
            targs,
        });
    }

    /// Atomic method `def` ([`ATOMIC_METHODS`] index `k`) of `atomic`:
    /// `fn(&self, ...) -> ...` with its receiver's late-bound lifetime,
    /// an inherent member of the aggregate.
    fn declare_atomic_method(&mut self, def: u32, k: usize, atomic: TyId) {
        let ordering = match self.k.library.atomic_ordering {
            NONE => NONE,
            o => self.out.def_ty[o as usize],
        };
        let types = &mut self.out.types;
        let receiver = types.intern(TyKind::Reference {
            mutable: false,
            region: Region::bound(0, 0),
            referent: atomic,
        });
        let (params, result) = match ATOMIC_METHODS[k] {
            "load" => (vec![receiver, ordering], ty::U32),
            "store" => (vec![receiver, ty::U32, ordering], ty::UNIT),
            "compare_exchange" | "compare_exchange_weak" => {
                let result = self.k.library.result_enum;
                let args = types.intern_list(&[ty::U32, ty::U32]);
                let result = types.intern(TyKind::Adt {
                    def: result,
                    args: List::EMPTY,
                    targs: args,
                });
                (vec![receiver, ty::U32, ty::U32, ordering, ordering], result)
            }
            _ => (vec![receiver, ty::U32, ordering], ty::U32),
        };
        self.slice_method_lifetimes(def, NONE, true);
        self.out.generics.entry(def).or_default();
        self.slice_fn_item(def, (&params, result), 1, List::EMPTY);
        let owner = self.k.library.atomic_u32;
        self.out.inherent.members.insert(def, owner);
        self.out
            .inherent
            .of_impl
            .entry(owner)
            .or_default()
            .push(def);
        self.out.inherent.selfs.insert(
            owner,
            SelfInfo {
                template: atomic,
                count: 0,
            },
        );
        self.out.inherent.needs.entry(owner).or_default();
        let name = self.k.defs[def as usize].name;
        self.out
            .inherent
            .by_name
            .entry((owner, name.0))
            .or_default()
            .push((def, owner));
    }

    /// The [`ATOMIC_METHODS`] index of published atomic method `def`.
    pub fn atomic_method(&self, def: u32) -> Option<usize> {
        self.k.atomic_method_index(def)
    }
}
