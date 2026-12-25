//! Method calls and overloaded operators: the selected callee, the
//! receiver dereferenced and borrowed as type checking selected, then
//! the arguments. An overloaded operator is a method call of its left
//! (or only) operand, by value, its right operand the argument; an
//! overloaded compound assignment's receiver is its place's mutable
//! autoref.

use super::{NEVER, Place, Val, Walk, constant};
use crate::names::NONE;
use crate::regions::rty;
use crate::syntax::NodeId;
use crate::types::Fact;
use crate::types::ty::{Region, TyKind};

/// An autoref yet to be made: the place it borrows.
#[derive(Clone, Copy)]
pub(super) struct Held {
    pub place: Place,
    pub mutable: bool,
}

impl Walk<'_, '_> {
    /// A method call: its selected callee, the receiver dereferenced
    /// and borrowed as type checking selected, then the arguments.
    pub(super) fn method_call(&mut self, node: NodeId, receiver: NodeId, args: &[NodeId]) -> Val {
        let (c, v, direct) = self.adjusted_receiver(node, receiver, true);
        let first = self.constant_use(v.place);
        self.sig_node = node.index();
        let (ty, rest) = self.call_with(node, c, args, false, Some((receiver, v, direct)), None);
        if let Some(held) = self.held_autoref.take() {
            self.make_autoref(node, held, v.ty);
        }
        Val {
            ty,
            place: super::constant(first && rest && self.promoted_call(c)),
        }
    }

    /// An overloaded comparison: `PartialEq::eq(&left, &right)`, its
    /// left operand the receiver's autoref, then its right operand's
    /// autoref, whose borrow is recorded at the operand.
    pub(super) fn comparison_call(&mut self, node: NodeId, left: NodeId, right: NodeId) -> Val {
        let (c, v, direct) = self.method_receiver(node, left);
        let r = self.eval(right, None);
        if r.ty == NEVER {
            self.reachable = false;
        }
        let pa9 = self.rx.typed.node_types[self.file as usize][right.index() as usize];
        let at = crate::regions::facts::operand_node(self.ast, right, |node| {
            self.note(node).is_some_and(|n| n.promoted())
        });
        let arg = self.autoref(at, (pa9, Some(right)), r, (false, true));
        self.sig_node = node.index();
        self.autoref_arg = Some(arg);
        let (ty, _) = self.call_with(node, c, &[], false, Some((left, v, direct)), None);
        self.autoref_arg = None;
        Val {
            ty,
            place: Place::Local,
        }
    }

    /// A `for` loop: `IntoIterator::into_iter(iter)` (the loop node's
    /// call, its source by value), then in the loop
    /// `Iterator::next(&mut iterator)` (the pattern node's call, the
    /// hidden iterator's mutable autoref recorded there), whose `Some`
    /// payload the pattern binds, then the body.
    pub(super) fn for_loop(&mut self, node: NodeId, pat: NodeId, iter: NodeId, body: NodeId) {
        self.promotes_calls = false;
        // `IntoIterator::into_iter(iter)`: its formal is an inference
        // variable at the coercion, so a mutable reference moves into it
        // unreborrowed (the reference's; `iteration/mutable-reference`),
        // and its type relates covariantly to `Self` (so `&'s C<'a>` may
        // shorten `'a` to `'s` for `impl<'x> IntoIterator for &'x C<'x>`).
        let (c, v, _) = self.method_receiver(node, iter);
        self.sig_node = node.index();
        let (iterator, _) = self.call_with(node, c, &[], false, Some((iter, v, false)), None);
        if let Some(rec) = self.rx.rec.as_mut() {
            rec.for_results.insert(node.index(), iterator);
        }
        self.frames.push(super::Frame {
            node: node.index(),
            target: Some(crate::types::ty::UNIT),
            values: Vec::new(),
            broke: false,
            done: Default::default(),
            leaves: None,
        });
        let callee = self
            .facts(pat)
            .iter()
            .find_map(|&(_, f)| match f {
                Fact::Method { callee, .. } => Some(callee),
                _ => None,
            })
            .expect("type checking selected `next`");
        let TyKind::FnItem { def, targs, .. } = self.rx.typed.types.kind(callee) else {
            unreachable!("a method item");
        };
        let c = self.method_item(pat, def, targs);
        if let Some(rec) = self.rx.rec.as_mut() {
            rec.insert_callee(pat.index(), c);
        }
        let held = Val {
            ty: iterator,
            place: Place::Local,
        };
        let receiver = self.autoref(pat, (crate::names::NONE, None), held, (true, false));
        self.sig_node = pat.index();
        let (option, _) = self.call_with(pat, c, &[], false, Some((pat, receiver, false)), None);
        if let Some(rec) = self.rx.rec.as_mut() {
            rec.for_results.insert(pat.index(), option);
        }
        let item = match self.rx.rt.kind(option) {
            TyKind::Adt { targs, .. } => self.rx.rt.list(targs).first().copied(),
            _ => None,
        };
        if let Some(item) = item {
            self.bind(pat, item, Place::Local);
            self.reborrow_items(pat);
        }
        self.expr(body, None);
        self.frames.pop();
    }

    /// The by-value bindings of a loop's pattern that hold a reference
    /// take a region of their own, which the item's outlives: the body
    /// may assign them a shorter borrow (`iteration/loop-binding`). A
    /// binding of another type keeps the item's regions, as the
    /// reference does.
    fn reborrow_items(&mut self, pat: NodeId) {
        let mut defs = Vec::new();
        match self.rx.typed.patterns.root(self.file, pat.index()) {
            Some(root) => self.pattern_defs(root, &mut defs),
            None => {
                let def = self.direct_binding(pat);
                let ty = def.and_then(|def| self.locals.get(&def).copied());
                let is_mut = self.mutable_binding(pat);
                defs.extend(
                    def.zip(ty)
                        .map(|(def, ty)| (def, pat.index(), ty, false, is_mut)),
                );
            }
        }
        for (def, node, ty, by_ref, is_mut) in defs {
            if by_ref {
                continue;
            }
            if let TyKind::Reference {
                mutable, referent, ..
            } = self.rx.rt.kind(ty)
            {
                let region = rty::region(self.var());
                let local = self.rx.rt.t.intern(TyKind::Reference {
                    mutable,
                    region,
                    referent,
                });
                self.rx.relate(ty, local, super::Variance::Co, node);
                self.locals.insert(def, local);
            } else if is_mut {
                let local = self.fresh_binding(ty, node);
                if local != ty {
                    self.locals.insert(def, local);
                }
            }
        }
    }

    /// Whether overloaded comparison `node` selected a library rule over
    /// one type (the orders of arrays and slices, a deriving aggregate):
    /// its use needs equate `Self`'s and `Rhs`'s regions at the operator
    /// ([`crate::types::NEED_USE`]).
    pub(super) fn same_type_comparison(&self, node: NodeId) -> bool {
        let key = crate::names::node_key(self.file, node.index());
        self.rx
            .typed
            .use_needs
            .get(&key)
            .is_some_and(|needs| needs.iter().any(|n| n.2 == crate::types::NEED_USE))
    }

    /// A method call's selected callee and its receiver dereferenced and
    /// borrowed as type checking selected; whether it is passed as is.
    pub(super) fn method_receiver(
        &mut self,
        node: NodeId,
        receiver: NodeId,
    ) -> (rty::RTy, Val, bool) {
        self.adjusted_receiver(node, receiver, false)
    }

    /// [`Walk::method_receiver`]; with `hold` its autoref is left to the
    /// call ([`Walk::held_autoref`]), whose signature's regions come first.
    fn adjusted_receiver(
        &mut self,
        node: NodeId,
        receiver: NodeId,
        hold: bool,
    ) -> (rty::RTy, Val, bool) {
        let (callee, derefs, borrow) = self
            .facts(node)
            .iter()
            .find_map(|&(_, f)| match f {
                Fact::Method {
                    callee,
                    derefs,
                    borrow,
                    ..
                } => Some((callee, derefs, borrow)),
                _ => None,
            })
            .expect("type checking selected the method");
        // The builtin range index calls no item.
        let item = match self.rx.typed.types.kind(callee) {
            TyKind::FnItem { def, targs, .. } => {
                let c = self.method_item(node, def, targs);
                if let Some(rec) = self.rx.rec.as_mut() {
                    rec.insert_callee(node.index(), c);
                }
                Some((def, c))
            }
            _ => None,
        };
        let mut v = self.eval(receiver, None);
        if v.ty == NEVER {
            self.reachable = false;
        }
        // Overloaded `Deref` steps start the dereferences at the last
        // one's referent.
        let stepped = self.receiver_steps(node, v);
        let mut pa9 = self.rx.typed.node_types[self.file as usize][receiver.index() as usize];
        if let Some((referent, stepped)) = stepped {
            (v, pa9) = (stepped, referent);
        }
        for _ in 0..derefs {
            if let Some(pointee) = self.boxed_value(v) {
                v = pointee;
                continue;
            }
            let TyKind::Reference {
                mutable,
                region,
                referent,
            } = self.rx.rt.kind(v.ty)
            else {
                break;
            };
            v = Val {
                ty: referent,
                place: self.deref_place(v.place, region, mutable),
            };
        }
        if let Some((def, c)) = item {
            self.receiver_regions(def, c, v.ty);
        }
        let direct = derefs == 0 && stepped.is_none();
        if borrow != 0 {
            for _ in 0..derefs {
                if pa9 != crate::names::NONE {
                    pa9 = match self.rx.typed.types.kind(pa9) {
                        TyKind::Reference { referent, .. } => referent,
                        TyKind::Adt { def, targs, .. } if def == self.rx.k.owned_box_def() => {
                            self.rx.typed.types.list(targs)[0]
                        }
                        _ => pa9,
                    };
                }
            }
            let mutable = borrow == 2;
            let operand = (pa9, direct.then_some(receiver));
            let held = Held {
                place: self.autoref_place(operand, v, mutable),
                mutable,
            };
            v.place = constant(!mutable && self.constant_use(held.place));
            if hold {
                self.held_autoref = Some(held);
            } else {
                v.ty = self.make_autoref(node, held, v.ty);
            }
        }
        let c = item.map_or(crate::names::NONE, |(_, c)| c);
        (c, v, direct && borrow == 0)
    }

    /// Records the pairs of method item `c`'s (of `def`) impl region
    /// variables and the regions of receiver type `recv` they stand for
    /// ([`crate::regions::facts::BodyFacts::receivers`]): its declared
    /// first formal's `Self` matched against `recv`, both past their
    /// references (a method's own parameters name only the receiver's
    /// borrow). Only the region identity reads them: the receiver still
    /// relates to its formal covariantly. Matching walks no function
    /// type, so the formal's depth-0 bound regions are the item's.
    fn receiver_regions(&mut self, def: u32, c: rty::RTy, recv: rty::RTy) {
        let TyKind::FnItem { args, .. } = self.rx.rt.kind(c) else {
            return;
        };
        if self.rx.rec.is_none() {
            return;
        }
        let vars = self.rx.region_args(args);
        if vars.is_empty() {
            return;
        }
        // The signature's own (depth 0) bound regions are the item's
        // parameters; its early ones are `vars` in order.
        let item = self.rx.item(def);
        let mut next = vars.iter();
        let map: Vec<Option<crate::regions::graph::Rg>> = self
            .rx
            .decls
            .early(item)
            .iter()
            .map(|&e| if e { next.next().copied() } else { None })
            .collect();
        let (rt, Some(rec)) = (&self.rx.rt, self.rx.rec.as_mut()) else {
            return;
        };
        let TyKind::Function { params, .. } = rt.kind(item.sig) else {
            return;
        };
        let Some(&formal) = rt.list(params).first() else {
            return;
        };
        let peel = |mut t: rty::RTy| {
            while let TyKind::Reference { referent, .. } = rt.kind(t) {
                t = referent;
            }
            t
        };
        let mut pair = |f: Region, r: Region| {
            if let Some((0, index)) = f.as_bound()
                && let Some(&Some(a)) = map.get(index as usize)
                && let Some(b) = rty::rg(r)
            {
                rec.receivers.push((a, b));
            }
        };
        pair_regions(rt, peel(formal), peel(recv), &mut pair);
    }

    /// Pairs the regions of overloaded operator `node`'s type arguments that
    /// replaced type checking's `'static` ([`Walk::method_item`]) in its
    /// formal `formal` with those of its operand's value type `actual` at the
    /// same positions ([`crate::regions::facts::BodyFacts::operands`]). Only
    /// the region identity reads them: such a region is `'static` there when
    /// its operand's is, so `"a" < "b"` twice is one instance (rustc's are
    /// region-erased; the reference's identity is its operands'), while the
    /// operand still relates to its formal as a subtype (`(x,) != (d,)` for
    /// `d: Option<&'static str>` needs no `'static` of `x`).
    pub(super) fn pair_operand(&mut self, node: NodeId, formal: rty::RTy, actual: rty::RTy) {
        let Some(statics) = self.operator_statics.get(&node.index()) else {
            return;
        };
        let (rt, Some(rec)) = (&self.rx.rt, self.rx.rec.as_mut()) else {
            return;
        };
        if formal == NONE || actual == NONE {
            return;
        }
        pair_regions(rt, formal, actual, &mut |f, r| {
            if let (Some(a), Some(b)) = (rty::rg(f), rty::rg(r))
                && statics.contains(&a)
            {
                rec.operands.push((a, b));
            }
        });
    }

    /// The autoref recorded at `node` of value `v` of type checking type
    /// `pa9`, the value of `operand` when it is an expression's: a borrow
    /// of its place (constant storage promoted, as `&operand` is, unless
    /// its projection base's value needs destruction, or that base may
    /// hold interior-mutable storage: `C.fetch_add(1, SeqCst)` of `const
    /// C: AtomicU32` borrows a fresh temporary each time). A note another
    /// borrow at `node` keeps is not overwritten (an overloaded
    /// comparison's right operand `&x`).
    pub(super) fn autoref(
        &mut self,
        node: NodeId,
        operand: (crate::types::ty::TyId, Option<NodeId>),
        v: Val,
        (mutable, keep): (bool, bool),
    ) -> Val {
        let place = self.autoref_place(operand, v, mutable);
        let ty = self.borrow_place(node, Held { place, mutable }, v.ty, keep);
        Val {
            ty,
            place: constant(!mutable && self.constant_use(place)),
        }
    }

    /// A dot call's receiver autoref `held` of a value of type `ty`.
    pub(super) fn make_autoref(&mut self, node: NodeId, held: Held, ty: rty::RTy) -> rty::RTy {
        let ty = self.borrow_place(node, held, ty, false);
        // The autoref is a borrow: the bindings of the objects it holds
        // are required there, as `&receiver`'s well formedness is;
        // unreachable too, as the formals' are.
        self.rx.require_bindings(ty, node.index());
        ty
    }

    /// The place an autoref of value `v` borrows.
    fn autoref_place(
        &mut self,
        (pa9, operand): (crate::types::ty::TyId, Option<NodeId>),
        v: Val,
        mutable: bool,
    ) -> Place {
        let mut place = self.borrowed(v.place, mutable, v.ty);
        if mutable
            && operand.is_some_and(|o| self.projects(o))
            && matches!(place, Place::Const | Place::ConstBase)
        {
            place = Place::Local;
        }
        // An expression's value is judged by its projection base's value
        // (`V::N.tag()` of an enum with a destructor variant is promoted).
        let drops = match operand {
            Some(o) => self.drop_base(o),
            None => pa9 != crate::names::NONE && self.rx.typed.layouts.get(pa9).needs_drop(),
        };
        if matches!(place, Place::Const | Place::ConstBase)
            && (drops || operand.is_some_and(|o| self.interior_base(o)))
        {
            place = Place::Local;
        }
        place
    }

    /// Borrows `place`, holding a value of type `ty`, at `node`.
    fn borrow_place(
        &mut self,
        node: NodeId,
        Held { place, mutable }: Held,
        ty: rty::RTy,
        keep: bool,
    ) -> rty::RTy {
        let r = self.borrow_region(node, place);
        if let Some(n) = self.note(node)
            && (!keep || n.borrow == crate::names::NONE)
        {
            n.borrow = r;
            n.set_promoted(matches!(place, Place::Const | Place::ConstBase));
        }
        self.rx.rt.t.intern(TyKind::Reference {
            mutable,
            region: rty::region(r),
            referent: ty,
        })
    }
}

/// Calls `pair` with the regions at the same positions of region types
/// `formal` and `actual`, through references, aggregates (their lifetime
/// and type arguments), tuples, arrays and slices while their shapes
/// agree.
fn pair_regions(
    rt: &rty::RTypes,
    formal: rty::RTy,
    actual: rty::RTy,
    pair: &mut impl FnMut(Region, Region),
) {
    let mut stack = vec![(formal, actual)];
    while let Some((f, r)) = stack.pop() {
        match (rt.kind(f), rt.kind(r)) {
            (
                TyKind::Adt {
                    def: a,
                    args: fa,
                    targs: ft,
                },
                TyKind::Adt {
                    def: b,
                    args: ra,
                    targs: rta,
                },
            ) if a == b => {
                for (&x, &y) in rt.list(fa).iter().zip(rt.list(ra)) {
                    pair(Region::from_raw(x), Region::from_raw(y));
                }
                stack.extend(
                    rt.list(ft)
                        .iter()
                        .copied()
                        .zip(rt.list(rta).iter().copied()),
                );
            }
            (
                TyKind::Reference {
                    region: x,
                    referent: a,
                    ..
                },
                TyKind::Reference {
                    region: y,
                    referent: b,
                    ..
                },
            ) => {
                pair(x, y);
                stack.push((a, b));
            }
            (TyKind::Tuple(a), TyKind::Tuple(b)) => {
                stack.extend(rt.list(a).iter().copied().zip(rt.list(b).iter().copied()))
            }
            (TyKind::Array { elem: a, .. }, TyKind::Array { elem: b, .. })
            | (TyKind::ArrayN { elem: a, .. }, TyKind::ArrayN { elem: b, .. })
            | (TyKind::Slice(a), TyKind::Slice(b)) => stack.push((a, b)),
            _ => {}
        }
    }
}
