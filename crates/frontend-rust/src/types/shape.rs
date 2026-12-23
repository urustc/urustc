//! Reference coercion shapes: whether two referents agree up to regions
//! (a reborrow's same-shape obligation) or unsize, split from `body.rs`
//! (projection).

use super::body::Body;
use super::infer::{T, View};
use super::ty::TyKind;

/// The argument pairs two structs share to their tails, and the two tails.
pub(super) type Tails<Target = T> = (Vec<(T, T)>, T, Target);

impl Body<'_, '_> {
    /// Whether `a` and `b` are the same type up to their references'
    /// regions, which a reborrow's same-shape obligation relates (fixture
    /// `references/accept-autoderef`: `&&S(7)` as `&'static &'static S`).
    pub(super) fn same_shape(&self, a: T, b: T) -> bool {
        if a == b {
            return true;
        }
        let (Some(a), Some(b)) = (a.as_canon(), b.as_canon()) else {
            return false;
        };
        let types = &self.cx.out.types;
        let mut stack = vec![(a, b)];
        while let Some((a, b)) = stack.pop() {
            if a == b {
                continue;
            }
            match (types.kind(a), types.kind(b)) {
                (
                    TyKind::Reference {
                        mutable: m,
                        referent: x,
                        ..
                    },
                    TyKind::Reference {
                        mutable: n,
                        referent: y,
                        ..
                    },
                ) if m == n => stack.push((x, y)),
                (TyKind::Slice(x), TyKind::Slice(y)) => stack.push((x, y)),
                (
                    TyKind::Array {
                        elem: x,
                        len_lo: l1,
                        len_hi: h1,
                    },
                    TyKind::Array {
                        elem: y,
                        len_lo: l2,
                        len_hi: h2,
                    },
                ) if (l1, h1) == (l2, h2) => stack.push((x, y)),
                (TyKind::Tuple(x), TyKind::Tuple(y)) => {
                    let (x, y) = (types.list(x), types.list(y));
                    if x.len() != y.len() {
                        return false;
                    }
                    stack.extend(x.iter().zip(y).map(|(&x, &y)| (x, y)));
                }
                // Arguments agree up to regions: `&S<[u8; 3]>` is not
                // `&S<[u8; 2]>` (`structural-unsizing../branch` joined
                // them at the first branch's type). (A literal's type leaves
                // its lifetimes out, `S { .. }` of `struct S<'a>`: it has
                // another erased type than the one written.)
                (
                    TyKind::Adt {
                        def: x, targs: a, ..
                    },
                    TyKind::Adt {
                        def: y, targs: b, ..
                    },
                ) if x == y => {
                    let (a, b) = (types.list(a), types.list(b));
                    if a.len() != b.len() {
                        return false;
                    }
                    for (&p, &q) in a.iter().zip(b) {
                        match (types.find_erased(p), types.find_erased(q)) {
                            (Some(p), Some(q)) if p == q => {}
                            _ => stack.push((p, q)),
                        }
                    }
                }
                // A rigid projection under other region arguments
                // (`<T as A<'a>>::Out` declared, `<T as A<'1>>::Out`
                // aliased) reborrows as a struct would.
                (
                    TyKind::Projection {
                        def: x, targs: a, ..
                    },
                    TyKind::Projection {
                        def: y, targs: b, ..
                    },
                ) if x == y && self.cx.semantics => {
                    let (a, b) = (types.list(a), types.list(b));
                    if a.len() != b.len() {
                        return false;
                    }
                    stack.extend(a.iter().zip(b).map(|(&x, &y)| (x, y)));
                }
                // Function pointers agree up to their binders' regions,
                // which the region checker's subtyping relates (`&Vec<for<
                // 'u, 'v> fn(&'u A<'v>)>` as `&Vec<for<'n> fn(&'n T)>`).
                (
                    TyKind::Function {
                        is_unsafe: u,
                        c_abi: c,
                        params: a,
                        result: x,
                        ..
                    },
                    TyKind::Function {
                        is_unsafe: v,
                        c_abi: d,
                        params: b,
                        result: y,
                        ..
                    },
                ) if u == v && c == d => {
                    let (a, b) = (types.list(a), types.list(b));
                    if a.len() != b.len() {
                        return false;
                    }
                    stack.push((x, y));
                    stack.extend(a.iter().zip(b).map(|(&x, &y)| (x, y)));
                }
                (
                    TyKind::Pointer {
                        mutable: m,
                        pointee: x,
                    },
                    TyKind::Pointer {
                        mutable: n,
                        pointee: y,
                    },
                ) if m == n => stack.push((x, y)),
                (
                    TyKind::Opaque {
                        id: x, targs: a, ..
                    },
                    TyKind::Opaque {
                        id: y, targs: b, ..
                    },
                )
                | (
                    TyKind::Closure {
                        id: x, targs: a, ..
                    },
                    TyKind::Closure {
                        id: y, targs: b, ..
                    },
                ) if x == y => {
                    let (a, b) = (types.list(a), types.list(b));
                    if a.len() != b.len() {
                        return false;
                    }
                    stack.extend(a.iter().zip(b).map(|(&x, &y)| (x, y)));
                }
                // Objects of one shape agree up to regions, the ones they
                // quantify too: the region checker relates them by
                // subtyping, as function pointers' binders.
                (
                    TyKind::Dynamic {
                        shape: x, targs: a, ..
                    },
                    TyKind::Dynamic {
                        shape: y, targs: b, ..
                    },
                ) if types.same_erased_shape(x, y) => {
                    let (a, b) = (types.list(a), types.list(b));
                    if a.len() != b.len() {
                        return false;
                    }
                    stack.extend(a.iter().zip(b).map(|(&x, &y)| (x, y)));
                }
                _ => return false,
            }
        }
        true
    }

    /// Whether a referent `a` unsizes to `b`: an array to a slice of its
    /// element (fixture `references/accept-index`), or a struct to the
    /// same struct whose tail parameter unsizes so and whose other
    /// arguments have the same shape (`factory-slice-context`), or whose
    /// actual final field does ([`Body::struct_tails`]).
    pub(super) fn unsizes(&mut self, a: T, b: T) -> bool {
        let (Some(mut a), Some(mut b)) = (a.as_canon(), b.as_canon()) else {
            return false;
        };
        loop {
            let types = &self.cx.out.types;
            match (types.kind(a), types.kind(b)) {
                // A sized type unsizes to an object, an object to one of
                // another shape (the coercion's goals decide,
                // [`Body::object_coercion`]).
                (TyKind::Dynamic { shape: x, .. }, TyKind::Dynamic { shape: y, .. }) => {
                    return x != y;
                }
                (_, TyKind::Dynamic { .. }) => {
                    return types.is_sized(a) || self.sized_by_clause(a);
                }
                // A const-generic length unsizes the same way (`&[T; N]`
                // as `&[T]`).
                (TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. }, TyKind::Slice(e)) => {
                    return self.same_shape(T::canon(elem), T::canon(e));
                }
                (
                    TyKind::Adt { def, targs: x, .. },
                    TyKind::Adt {
                        def: d, targs: y, ..
                    },
                ) if def == d && x != y => {
                    let Some(at) = self.cx.out.records.tail_param(types, def) else {
                        let (TyKind::Adt { args: ra, .. }, TyKind::Adt { args: rb, .. }) =
                            (types.kind(a), types.kind(b))
                        else {
                            return false;
                        };
                        match self.struct_tails(def, (ra, x), (rb, y)) {
                            Some((p, q)) => (a, b) = (p, q),
                            None => return false,
                        }
                        continue;
                    };
                    let (x, y) = (types.list(x), types.list(y));
                    let at = at as usize;
                    let others = x.iter().zip(y).enumerate().filter(|&(i, _)| i != at);
                    if x.len() != y.len()
                        || at >= x.len()
                        || others
                            .into_iter()
                            .any(|(_, (&p, &q))| !self.same_shape(T::canon(p), T::canon(q)))
                    {
                        return false;
                    }
                    (a, b) = (x[at], y[at]);
                }
                _ => return self.unsize_assumed(a, b),
            }
        }
    }

    /// Whether an assumption `a: Unsize<b>` gives the unsizing (rustc's
    /// `CoerceUnsized` impl for references, its `Unsize` goal proved by
    /// the where-clause: alloc's `ThinBox::new_unsize` under `T:
    /// Unsize<Dyn>`, `&value as &Dyn`).
    pub(super) fn unsize_assumed(&mut self, a: super::ty::TyId, b: super::ty::TyId) -> bool {
        let types = &self.cx.out.types;
        if !matches!(types.kind(a), TyKind::Param { .. })
            && !matches!(types.kind(b), TyKind::Param { .. })
        {
            return false;
        }
        let Some(def) = self
            .cx
            .demand_lang_trait(super::traits::Lang::Unsize, "unsize")
        else {
            return false;
        };
        let env = self.env();
        let types = &self.cx.out.types;
        env.iter().any(|r| {
            let l = types.list(r.targs);
            r.def == def
                && l.len() == 2
                && super::assoc::same_erased(types, l[0], a)
                && super::assoc::same_erased(types, l[1], b)
        })
    }

    /// An inferred referent `x` that unsizes to `y`, an array directly or
    /// a struct through its tail parameters: the other argument pairs to
    /// unify, then the array's and the slice's elements. `None` when the
    /// tails do not
    /// reach an array and a slice (the referents then unify whole, as
    /// rustc's coercion does when `Unsize` is ambiguous).
    pub(super) fn tail_unsizing(&mut self, mut x: T, mut y: T) -> Option<Tails> {
        let mut pairs = Vec::new();
        loop {
            match (self.view(x), self.view(y)) {
                (View::Array(e, _) | View::ArrayN(e, _), View::Slice(f)) => {
                    return Some((pairs, e, f));
                }
                (View::Adt(def, cx), View::Adt(d, cy)) if def == d => {
                    let Some(at) = self.cx.out.records.tail_param(&self.cx.out.types, def) else {
                        // A projected tail unsizes once both structs are
                        // known ([`Body::struct_tails`]).
                        let (rx, ry) = (self.resolve(x)?, self.resolve(y)?);
                        let types = &self.cx.out.types;
                        let (
                            TyKind::Adt {
                                args: ra, targs: a, ..
                            },
                            TyKind::Adt {
                                args: rb, targs: b, ..
                            },
                        ) = (types.kind(rx), types.kind(ry))
                        else {
                            return None;
                        };
                        let (p, q) = self.struct_tails(def, (ra, a), (rb, b))?;
                        (x, y) = (T::canon(p), T::canon(q));
                        continue;
                    };
                    let at = at as usize;
                    let types = &self.cx.out.types;
                    let n = self.inf.child_count(cx, types);
                    if at >= n || n != self.inf.child_count(cy, types) {
                        return None;
                    }
                    for i in (0..n).filter(|&i| i != at) {
                        pairs.push((self.inf.child(cx, types, i), self.inf.child(cy, types, i)));
                    }
                    (x, y) = (self.inf.child(cx, types, at), self.inf.child(cy, types, at));
                }
                _ => return None,
            }
        }
    }
}
