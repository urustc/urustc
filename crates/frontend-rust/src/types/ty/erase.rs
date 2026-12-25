//! Region erasure: a type with every region `'static`, interned or only
//! found. The two must give one type: a frame, an instance record and a
//! drop recipe are found by the erased type of what they were made for.
//!
//! The typer compares signatures erased, whatever their binders. From
//! [`Types::keep_erased`] on (monomorphization), a callable type keeps its
//! binder's region count, though its bound regions are `'static` too:
//! `dyn FnMut(&u8)` and the `dyn FnMut(A)` of an `A` that is `&u8` are two
//! types, which may select two impls.

use super::{List, REGIONS, Region, TyId, TyKind, Types};

/// No erased type known ([`Erased`]).
const UNKNOWN: TyId = TyId::MAX;

/// The erased types found so far, by type: each is made once, so that the
/// work is linear in the types, not in what each says when written out
/// (`((((A, B), C), D), E)`, or an argument named twice at each level). A
/// rollback forgets those found since its mark: their types may be gone.
#[derive(Default)]
pub(super) struct Erased {
    /// Whether callable types keep their binders' counts
    /// ([`Types::keep_erased`]).
    on: bool,
    of: Vec<TyId>,
    /// The types of `of`'s entries, in the order found.
    log: Vec<TyId>,
}

impl Erased {
    /// The extent a rollback returns to.
    pub(super) fn mark(&self) -> usize {
        self.log.len()
    }

    /// Forgets the entries found since `mark` and those of types from
    /// `kinds` on.
    pub(super) fn rollback(&mut self, mark: usize, kinds: usize) {
        for ty in self.log.drain(mark.min(self.log.len())..) {
            if let Some(slot) = self.of.get_mut(ty as usize) {
                *slot = UNKNOWN;
            }
        }
        self.of.truncate(kinds);
    }
}

impl Types {
    /// The items of `list`, each with its regions erased.
    fn erase_items(&mut self, list: List) -> super::table::Items {
        let mut items = super::table::Items::of(self.list(list));
        for at in 0..items.as_slice().len() {
            let item = items.as_slice()[at];
            items.as_mut_slice()[at] = self.erase_regions(item);
        }
        items
    }

    /// Lets a callable type's erased type have its binder's count from here
    /// on, which those found so far lack.
    pub fn keep_erased(&mut self) {
        for ty in self.erased.log.drain(..) {
            if let Some(slot) = self.erased.of.get_mut(ty as usize) {
                *slot = UNKNOWN;
            }
        }
        self.erased.on = true;
    }

    /// Whether erased callable types keep their binders' counts.
    pub fn keeps_binders(&self) -> bool {
        self.erased.on
    }

    /// `ty` with every region replaced by `'static`: the identity of a
    /// concrete instance's arguments, which regions never decide.
    pub fn erase_regions(&mut self, ty: TyId) -> TyId {
        if self.flags[ty as usize] & REGIONS == 0 {
            return ty;
        }
        // The walk lists the hidden types it meets.
        if !self.hidden.is_empty() {
            return self.erase_kind(ty);
        }
        if let Some(&done) = self.erased.of.get(ty as usize)
            && done != UNKNOWN
        {
            return done;
        }
        let done = self.erase_kind(ty);
        if ty as usize >= self.erased.of.len() {
            self.erased.of.resize(ty as usize + 1, UNKNOWN);
        }
        self.erased.of[ty as usize] = done;
        self.erased.log.push(ty);
        done
    }

    /// [`Types::erase_regions`] of a type that holds regions.
    fn erase_kind(&mut self, ty: TyId) -> TyId {
        let kind = match self.kind(ty) {
            TyKind::Never
            | TyKind::Foreign { .. }
            | TyKind::Prim(_)
            | TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. } => return ty,
            TyKind::Tuple(items) => {
                let items = self.erase_items(items);
                let items = items.as_slice();
                return self.tuple(items);
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.erase_regions(elem),
                len_lo,
                len_hi,
            },
            TyKind::ArrayN { elem, len } => TyKind::ArrayN {
                elem: self.erase_regions(elem),
                len,
            },
            TyKind::Slice(elem) => TyKind::Slice(self.erase_regions(elem)),
            TyKind::Pattern { base, pat } => TyKind::Pattern {
                base: self.erase_regions(base),
                pat,
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.erase_regions(pointee),
            },
            TyKind::Reference {
                mutable, referent, ..
            } => TyKind::Reference {
                mutable,
                region: Region::STATIC,
                referent: self.erase_regions(referent),
            },
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let params = self.erase_items(params);
                let params = params.as_slice();
                let result = self.erase_regions(result);
                let binders = if self.erased.on {
                    u32::from(binders)
                } else {
                    0
                };
                return self.function_abi(binders, params, result, is_unsafe, c_abi);
            }
            // An item's signature's own binder is its identity's: one
            // without lifetime arguments whose type arguments name no
            // region is itself (the reference: `opaque<'static, yes>` for
            // `fn yes(_: &u8) -> bool`, `callable-bound-item`).
            TyKind::FnItem { args, targs, .. } if self.keeps_item(args, targs) => return ty,
            TyKind::FnItem {
                def, sig, targs, ..
            } => {
                let items = self.erase_items(targs);
                let items = items.as_slice();
                let targs = self.intern_list(items);
                TyKind::FnItem {
                    def,
                    sig: self.erase_regions(sig),
                    args: List::EMPTY,
                    targs,
                }
            }
            // An aggregate keeps its lifetime arguments, `'static`
            // (`v/e`: the reference's erased `It<'static, T>`).
            TyKind::Adt { def, args, targs } => {
                let items = self.erase_items(targs);
                let items = items.as_slice();
                let regions = vec![Region::STATIC.raw(); self.list(args).len()];
                TyKind::Adt {
                    def,
                    args: self.intern_list(&regions),
                    targs: self.intern_list(items),
                }
            }
            // A projection keeps its trait's lifetime arguments, `'static`
            // (projection: selecting `impl<X> Need for X` for `<T as
            // A<'2>>::Out` interns `<T as A<'static>>::Out`).
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                let items = self.erase_items(targs);
                let items = items.as_slice();
                let regions = vec![Region::STATIC.raw(); self.list(args).len()];
                TyKind::Projection {
                    def,
                    owner,
                    args: self.intern_list(&regions),
                    targs: self.intern_list(items),
                }
            }
            TyKind::Opaque { id, args, targs } => {
                let items = self.erase_items(targs);
                let items = items.as_slice();
                let regions = vec![Region::STATIC.raw(); self.list(args).len()];
                TyKind::Opaque {
                    id,
                    args: self.intern_list(&regions),
                    targs: self.intern_list(items),
                }
            }
            // A closure's are its environment's in a published signature
            // ([`crate::regions::published`]): one type without them.
            TyKind::Closure { id, targs, .. } => {
                let items = self.erase_items(targs);
                let items = items.as_slice();
                let targs = self.intern_list(items);
                let _ = self.closure_fields(id, targs);
                TyKind::Closure {
                    id,
                    args: List::EMPTY,
                    targs,
                }
            }
            TyKind::Dynamic {
                shape, args, targs, ..
            } => {
                let items = self.erase_items(targs);
                let items = items.as_slice();
                let regions = vec![Region::STATIC.raw(); self.list(args).len()];
                let shape = self.erased_shape(shape);
                TyKind::Dynamic {
                    shape,
                    args: self.intern_list(&regions),
                    targs: self.intern_list(items),
                    region: Region::STATIC,
                }
            }
        };
        self.intern(kind)
    }

    /// [`Types::erase_regions`] of `ty` when every part of the erased
    /// type is already interned (no interning; `None` otherwise).
    pub fn find_erased(&self, ty: TyId) -> Option<TyId> {
        if self.flags[ty as usize] & REGIONS == 0 {
            return Some(ty);
        }
        let found = |items: &[u32]| self.find_list(items);
        let list = |l: List| -> Option<List> {
            let items = self.list(l).iter().map(|&t| self.find_erased(t));
            found(&items.collect::<Option<Vec<TyId>>>()?)
        };
        let statics = |l: List| found(&vec![Region::STATIC.raw(); self.list(l).len()]);
        let kind = match self.kind(ty) {
            TyKind::Tuple(items) => TyKind::Tuple(list(items)?),
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.find_erased(elem)?,
                len_lo,
                len_hi,
            },
            TyKind::ArrayN { elem, len } => TyKind::ArrayN {
                elem: self.find_erased(elem)?,
                len,
            },
            TyKind::Slice(elem) => TyKind::Slice(self.find_erased(elem)?),
            TyKind::Pattern { base, pat } => TyKind::Pattern {
                base: self.find_erased(base)?,
                pat,
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.find_erased(pointee)?,
            },
            TyKind::Reference {
                mutable, referent, ..
            } => TyKind::Reference {
                mutable,
                region: Region::STATIC,
                referent: self.find_erased(referent)?,
            },
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => TyKind::Function {
                binders: if self.erased.on { binders } else { 0 },
                is_unsafe,
                c_abi,
                params: list(params)?,
                result: self.find_erased(result)?,
            },
            TyKind::Adt { def, args, targs } => TyKind::Adt {
                def,
                args: statics(args)?,
                targs: list(targs)?,
            },
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => TyKind::Projection {
                def,
                owner,
                args: statics(args)?,
                targs: list(targs)?,
            },
            TyKind::Opaque { id, args, targs } => TyKind::Opaque {
                id,
                args: statics(args)?,
                targs: list(targs)?,
            },
            TyKind::Closure { id, targs, .. } => TyKind::Closure {
                id,
                args: List::EMPTY,
                targs: list(targs)?,
            },
            TyKind::Dynamic {
                shape, args, targs, ..
            } => TyKind::Dynamic {
                shape: match self.list(shape) {
                    _ if self.erased.on => shape,
                    [first, _, rest @ ..] => found(&[&[*first, 0], rest].concat())?,
                    _ => shape,
                },
                args: statics(args)?,
                targs: list(targs)?,
                region: Region::STATIC,
            },
            TyKind::FnItem { args, targs, .. } if self.keeps_item(args, targs) => return Some(ty),
            TyKind::FnItem {
                def, sig, targs, ..
            } => TyKind::FnItem {
                def,
                sig: self.find_erased(sig)?,
                args: List::EMPTY,
                targs: list(targs)?,
            },
            TyKind::Never
            | TyKind::Foreign { .. }
            | TyKind::Prim(_)
            | TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. } => return Some(ty),
        };
        self.find(kind)
    }

    /// Whether a function item of lifetime arguments `args` and type
    /// arguments `targs` is its own erased type ([`Types::erase_regions`]).
    fn keeps_item(&self, args: List, targs: List) -> bool {
        let regional = |&t: &TyId| self.flags[t as usize] & REGIONS != 0;
        (args == List::EMPTY || args == self.item_marker) && !self.list(targs).iter().any(regional)
    }

    /// `shape` with its binder's region count cleared, for the typer
    /// ([`Types::keep_erased`]).
    pub(super) fn erased_shape(&mut self, shape: List) -> List {
        let words = self.list(shape);
        if words[1] == 0 || self.erased.on {
            return shape;
        }
        let mut words = words.to_vec();
        words[1] = 0;
        self.intern_list(&words)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Conv, U8, UNIT};
    use super::*;

    /// [`Types::find_erased`] finds what [`Types::erase_regions`] made,
    /// for a type of every kind over a lifetime.
    #[test]
    fn found_is_erased() {
        let mut types = Types::new();
        let held = types.intern(TyKind::Reference {
            mutable: false,
            region: Region::var(3),
            referent: U8,
        });
        let (one, args) = (
            types.intern_list(&[held]),
            types.intern_list(&[Region::var(4).raw()]),
        );
        let bound = types.intern(TyKind::Reference {
            mutable: true,
            region: Region::bound(0, 0),
            referent: U8,
        });
        let bounds = types.intern_list(&[bound]);
        let sig = types.function_abi(1, &[bound], held, false, Conv::Rust);
        let shape = types.intern_list(&[9, 1, 5]);
        let kinds = [
            TyKind::Tuple(one),
            TyKind::array(held, 2),
            TyKind::Slice(held),
            TyKind::Pointer {
                mutable: false,
                pointee: held,
            },
            TyKind::Adt {
                def: 7,
                args,
                targs: one,
            },
            TyKind::Projection {
                def: 8,
                owner: 7,
                args,
                targs: one,
            },
            TyKind::Opaque {
                id: 0,
                args,
                targs: one,
            },
            TyKind::Closure {
                id: 0,
                args,
                targs: one,
            },
            TyKind::Dynamic {
                shape,
                args,
                targs: bounds,
                region: Region::var(5),
            },
            TyKind::FnItem {
                def: 6,
                sig,
                args,
                targs: one,
            },
            TyKind::FnItem {
                def: 6,
                sig,
                args: List::EMPTY,
                targs: List::EMPTY,
            },
        ];
        let mut made: Vec<TyId> = kinds.into_iter().map(|kind| types.intern(kind)).collect();
        made.extend([held, sig, U8, UNIT]);
        let nested = types.tuple(&made);
        for ty in made.into_iter().chain([nested]) {
            let erased = types.erase_regions(ty);
            assert_eq!(types.find_erased(ty), Some(erased), "{:?}", types.kind(ty));
        }
    }
}
