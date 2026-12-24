//! What a generic call expects of its arguments.
//!
//! The type expected of the call's result decides variables of the callee, and
//! each formal with those in place is what its argument is checked against
//! (rustc's `expected_inputs_for_expected_output`), before the arguments
//! themselves decide anything.

use super::TResult;
use super::body::Body;
use super::infer::{Shape, T, VarKind, View, canon_items};
use super::ty::{self, Region, TyKind};

impl Body<'_, '_> {
    /// [`Body::expected_inputs`] once the callee's own goals decided the
    /// inputs its result does not name: `E::from(p)` for `E<dyn Tr>` with
    /// `impl<'a, T: ?Sized> From<&'a T> for E<T>` alone takes `&dyn Tr`
    /// (rustc resolves the callee's obligations before it reads the
    /// expectation). A method's are read again as its arguments' goals
    /// decide them ([`Body::method_arguments`]).
    pub(super) fn decided_inputs(
        &mut self,
        (result, expected): (T, T),
        params: &[T],
    ) -> TResult<Vec<Option<T>>> {
        let inputs = self.expected_inputs(result, expected, params);
        // (A result still a projection relates no input to it.)
        if self.goals.is_empty()
            || inputs.len() != params.len()
            || result.as_canon().is_some()
            || self.inf.is_own_projection_var(result)
            || !self.guides_coercion(expected)
        {
            return Ok(inputs);
        }
        let mut tried = false;
        for (at, &param) in params.iter().enumerate() {
            if inputs[at].is_none() && matches!(self.view(param), View::Var(_)) {
                self.progress_goals_for(param)?;
                tried = true;
            }
        }
        Ok(match tried {
            true => self.expected_inputs(result, expected, params),
            false => inputs,
        })
    }

    /// Whether expectation `expected` holds a type an argument coerces to:
    /// a pointer, a function pointer or an unsized type. Any other says of
    /// an input what unifying the result with it does.
    pub(super) fn guides_coercion(&mut self, expected: T) -> bool {
        let mut stack = vec![expected];
        while let Some(t) = stack.pop() {
            let t = self.inf.shallow(t);
            let view = self.view(t);
            let types = &self.cx.out.types;
            match view {
                View::Reference(..)
                | View::Pointer(..)
                | View::Function { .. }
                | View::Slice(_) => return true,
                View::Tuple(children) | View::Adt(_, children) => {
                    let n = self.inf.child_count(children, types);
                    stack.extend((0..n).map(|at| self.inf.child(children, types, at)));
                }
                View::Array(elem, _) | View::ArrayN(elem, _) => stack.push(elem),
                _ if t.as_canon() == Some(ty::STR) || self.inf.object_targs(t, types).is_some() => {
                    return true;
                }
                _ => {}
            }
        }
        false
    }

    /// The expected inputs of a generic call under the expectation of its
    /// result (rustc's `expected_inputs_for_expected_output`): each
    /// formal with the parts of `expected` that the formal result's
    /// unbound variables meet structurally in their places
    /// ([`Body::bind_formal`]).
    pub(super) fn expected_inputs(
        &mut self,
        result: T,
        expected: T,
        params: &[T],
    ) -> Vec<Option<T>> {
        let mut binds: Vec<(u32, T)> = Vec::new();
        let mut objects: Vec<(u32, T)> = Vec::new();
        // The variables an unsized type decides.
        let mut unsized_vars: Vec<u32> = Vec::new();
        // Each pair is `under` function binders deep.
        let mut stack = vec![(result, expected, 0)];
        // Signatures nest at most the expression parser's nesting
        // budget.
        let mut budget = 4096u32;
        while let Some((f, e, under)) = stack.pop() {
            budget = budget.saturating_sub(1);
            if budget == 0 {
                break;
            }
            let pair = (self.view(f), self.view(e));
            // So is an object (alloc's `Box::new(err)` for `Box<dyn Error
            // + 'a>`: the argument keeps its type and the result unsizes),
            // one whose arguments are pending too.
            let object = matches!(pair.0, View::Var(_)) && {
                let e = self.inf.shallow(e);
                self.inf.object_targs(e, &self.cx.out.types).is_some()
            };
            // So is a struct whose tail is unsized (rustc's `rvalue_hint`
            // reads the struct tail: alloc's `Rc::new(RefCell::new(f))`
            // for `Rc<RefCell<dyn FnMut()>>`).
            let tailed = matches!(pair, (View::Var(_), View::Adt(..))) && self.unsized_tail(e);
            let types = &self.cx.out.types;
            match pair {
                (View::Var(_), View::Var(_)) => {}
                (View::Var(var), other) => {
                    if binds.iter().any(|b| b.0 == var) {
                        continue;
                    }
                    let Some(e) = self.out_of_binders(e, under) else {
                        continue;
                    };
                    binds.push((var, e));
                    // A closure argument still deduces its signature from
                    // the object (rustc's `deduce_closure_signature`:
                    // `Box::new(|a, b| a + b)` under `Box<dyn Fn(i32, i32)
                    // -> i32>`).
                    if object {
                        objects.push((var, e));
                    }
                    if object
                        || tailed
                        || matches!(other, View::Slice(_))
                        || e.as_canon() == Some(ty::STR)
                    {
                        unsized_vars.push(var);
                    }
                }
                (View::Adt(a, fa), View::Adt(b, ea)) if a == b => {
                    let n = self.inf.child_count(fa, types);
                    for at in 0..n.min(self.inf.child_count(ea, types)) {
                        let (f, e) = (self.inf.child(fa, types, at), self.inf.child(ea, types, at));
                        stack.push((f, e, under));
                    }
                }
                (View::Tuple(fa), View::Tuple(ea)) => {
                    let n = self.inf.child_count(fa, types);
                    if n == self.inf.child_count(ea, types) {
                        for at in 0..n {
                            stack.push((
                                self.inf.child(fa, types, at),
                                self.inf.child(ea, types, at),
                                under,
                            ));
                        }
                    }
                }
                (View::Reference(m, _, a), View::Reference(n, _, b)) if m == n => {
                    stack.push((a, b, under))
                }
                (View::Pointer(m, a), View::Pointer(n, b)) if m == n => stack.push((a, b, under)),
                (View::Slice(a), View::Slice(b)) => stack.push((a, b, under)),
                (
                    View::Function {
                        is_unsafe: ua,
                        c_abi: ca,
                        params: fa,
                        result: ra,
                    },
                    View::Function {
                        is_unsafe: ub,
                        c_abi: cb,
                        params: ea,
                        result: rb,
                    },
                ) if ua == ub && ca == cb => {
                    let n = self.inf.child_count(fa, types);
                    if n == self.inf.child_count(ea, types) {
                        let child = |list, at| self.inf.child(list, types, at);
                        stack.extend((0..n).map(|at| (child(fa, at), child(ea, at), under + 1)));
                        stack.push((ra, rb, under + 1));
                    }
                }
                (View::Array(a, n), View::Array(b, m)) if n == m => stack.push((a, b, under)),
                // A const-generic length meets the expected one
                // (`vec![..]` under `Vec<Box<dyn Shape>>` is
                // `box_assume_init_into_vec_unsafe::<T, N>`'s `[T; N]`).
                (View::ArrayN(a, n), View::Array(b, m)) => {
                    let len = T::canon(self.cx.out.types.const_value(ty::USIZE, u128::from(m)));
                    stack.extend([(a, b, under), (n, len, under)]);
                }
                (View::ArrayN(a, n), View::ArrayN(b, m)) => {
                    stack.extend([(a, b, under), (n, m, under)])
                }
                (View::Array(a, _), View::ArrayN(b, _)) => stack.push((a, b, under)),
                // Objects of one trait (`Box<dyn Fn(M)>` under `Box<dyn
                // Fn(u8)>`).
                _ => {
                    let (f, e) = (self.inf.shallow(f), self.inf.shallow(e));
                    if f.as_canon().is_none()
                        && let Some((shape, fa)) = self.inf.object_targs(f, types)
                        && let Some((other, ea)) = self.inf.object_targs(e, types)
                        && shape == other
                    {
                        let under = under + types.object_level(types.list(shape));
                        stack.extend(fa.into_iter().zip(ea).map(|(f, e)| (f, e, under)));
                    }
                }
            }
        }
        // rustc relates the expectation to the formal result by
        // subtyping, which generalizes its regions into fresh variables:
        // an input reference's region is no argument's own, so a
        // reference argument reborrows (`method-result-slice`: `x` as
        // `&'a [u8]` for `U` is `&*x`). The reference keeps a `'static`
        // one, so a `&'static` argument is copied (`captured-callback-
        // reference/payment`: `Outcome::Error("exhausted")` under
        // `Outcome<(), &'static str>`). The semantic view keeps its
        // records' regions.
        if !self.cx.semantics {
            for b in &mut binds {
                if let Some(t) = b.1.as_canon()
                    && let TyKind::Reference {
                        mutable,
                        referent,
                        region,
                    } = self.cx.out.types.kind(t)
                    && region != Region::STATIC
                {
                    let region = Region::AUTOREF;
                    b.1 = T::canon(self.cx.out.types.intern(TyKind::Reference {
                        mutable,
                        region,
                        referent,
                    }));
                }
            }
        }
        self.object_hints = params
            .iter()
            .map(|&p| match self.view(p) {
                View::Var(var) => objects.iter().find(|o| o.0 == var).map(|o| o.1),
                _ => None,
            })
            .collect();
        // Expected inputs that are ill formed guide nothing (rustc's
        // `check_argument_types` discards the expectation).
        if !unsized_vars.is_empty() && params.iter().any(|&p| self.sizes_any(p, &unsized_vars)) {
            return Vec::new();
        }
        let mut inputs = Vec::with_capacity(params.len());
        for &p in params {
            // An unsized expectation is no argument hint (rustc's
            // `ExpectRvalueLikeUnsized`: `Box::new(x)` for `Box<dyn Tr>`);
            // a pointer to one is (`V(&x)` for `V<dyn Tr>`).
            let input = self.bind_formal(p, &binds, (0, 0));
            inputs
                .push(input.filter(|&input| unsized_vars.is_empty() || !self.unsized_tail(input)));
        }
        inputs
    }

    /// Whether the type expected of the call a closure is an argument of
    /// states `result`, the closure's, or a part of it: its own call
    /// ([`Body::expected_result`]) has the pair.
    pub(super) fn states_result(&mut self, result: T) -> bool {
        let Some((formal, expected)) = self.expected_result.take() else {
            return false;
        };
        let hints = std::mem::take(&mut self.object_hints);
        let inputs = self.expected_inputs(formal, expected, &[result]);
        self.object_hints = hints;
        inputs.iter().any(Option::is_some)
    }

    /// Whether formal `formal` places one of `vars` where a type must be
    /// sized.
    fn sizes_any(&mut self, formal: T, vars: &[u32]) -> bool {
        let mut stack = vec![(formal, false)];
        while let Some((t, sized)) = stack.pop() {
            if t.as_canon().is_some() {
                continue;
            }
            match self.view(t) {
                View::Var(var) if sized && vars.contains(&var) => return true,
                View::Reference(_, _, inner) | View::Pointer(_, inner) => {
                    stack.push((inner, false))
                }
                View::Array(e, _) | View::ArrayN(e, _) | View::Slice(e) => stack.push((e, true)),
                View::Tuple(children) => {
                    let types = &self.cx.out.types;
                    let n = self.inf.child_count(children, types);
                    stack.extend((0..n).map(|at| (self.inf.child(children, types, at), true)));
                }
                View::Adt(def, children) => {
                    let params: Vec<u32> = self.cx.params_of(def).iter().map(|p| p.def).collect();
                    let (types, adts) = (&self.cx.out.types, &self.cx.out.records);
                    let n = self.inf.child_count(children, types);
                    stack.extend((0..n.min(params.len())).map(|at| {
                        let sized = super::tails::sized_param(types, adts, params[at]);
                        (self.inf.child(children, types, at), sized)
                    }));
                }
                _ => {}
            }
        }
        false
    }

    /// Formal input `formal` with the variables the expectation decided
    /// (`binds`) replaced, as local shapes, when it names one: rustc
    /// resolves every formal under the expected result, so a nested
    /// formal's argument sees its expectation too (`V(Some(&mut n))`
    /// under `V<&u8>` checks `Some(&mut n)` against `Option<&u8>`, and
    /// `&mut n` coerces to `&u8`). `None` when nothing is replaced.
    /// It is `depth` types deep, under `under` function binders.
    fn bind_formal(
        &mut self,
        formal: T,
        binds: &[(u32, T)],
        (depth, under): (u32, u32),
    ) -> Option<T> {
        // A canonical formal names no variable; signatures nest at most
        // a few levels deep where an expectation can still help.
        if formal.as_canon().is_some() || binds.is_empty() || depth > 64 {
            return None;
        }
        let inner = (depth + 1, under);
        match self.view(formal) {
            View::Var(var) => {
                let &(_, bound) = binds.iter().find(|b| b.0 == var)?;
                Some(self.under_binders(bound, under))
            }
            View::Tuple(children) => {
                let items = self.bind_children(children, binds, (depth, under))?;
                Some(self.inf.tuple(&items))
            }
            View::Adt(def, children) => {
                let args = self.inf.adt_args(formal, &self.cx.out.types)?;
                let items = self.bind_children(children, binds, (depth, under))?;
                Some(self.inf.adt(def, args, &items))
            }
            View::Reference(mutable, region, referent) => {
                let referent = self.bind_formal(referent, binds, inner)?;
                Some(self.inf.shape(Shape::Reference(mutable, region, referent)))
            }
            View::Pointer(mutable, pointee) => {
                let pointee = self.bind_formal(pointee, binds, inner)?;
                Some(self.inf.shape(Shape::Pointer(mutable, pointee)))
            }
            View::Array(element, n) => {
                let element = self.bind_formal(element, binds, inner)?;
                Some(self.inf.shape(Shape::Array(element, n)))
            }
            View::Slice(element) => {
                let element = self.bind_formal(element, binds, inner)?;
                Some(self.inf.shape(Shape::Slice(element)))
            }
            // A const-generic array's element and length (`vec![..]`
            // elements under `Vec<Box<dyn Shape>>` coerce to the object).
            View::ArrayN(element, len) => {
                let (e, n) = (
                    self.bind_formal(element, binds, inner),
                    self.bind_formal(len, binds, inner),
                );
                if e.is_none() && n.is_none() {
                    return None;
                }
                let (element, len) = (e.unwrap_or(element), n.unwrap_or(len));
                Some(match self.view(len) {
                    View::Len(n) => self.inf.shape(Shape::Array(element, n)),
                    _ => self.inf.shape(Shape::ArrayN(element, len)),
                })
            }
            View::Function {
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let inputs = self.bind_children(params, binds, (depth, under + 1));
                let output = self.bind_formal(result, binds, (depth + 1, under + 1));
                if inputs.is_none() && output.is_none() {
                    return None;
                }
                let inputs = inputs.unwrap_or_else(|| {
                    let types = &self.cx.out.types;
                    let count = self.inf.child_count(params, types);
                    (0..count)
                        .map(|at| self.inf.child(params, types, at))
                        .collect()
                });
                let binders = self.inf.binders(formal, &self.cx.out.types);
                let output = output.unwrap_or(result);
                Some((self.inf).function_abi(binders, &inputs, output, is_unsafe, c_abi))
            }
            _ => self.bind_object(formal, binds, (depth, under)),
        }
    }

    /// [`Body::bind_formal`] of a trait object: a closure behind it reads its
    /// inputs there (`H(Box::new(|m| m.1))` under `H<(u8, u8)>` for `struct
    /// H<M>(Box<dyn Fn(M) -> u8>)`).
    fn bind_object(
        &mut self,
        formal: T,
        binds: &[(u32, T)],
        (depth, under): (u32, u32),
    ) -> Option<T> {
        let object = self.inf.shallow(formal);
        let (args, region) = self.inf.object_regions(object)?;
        let types = &self.cx.out.types;
        let (shape, targs) = self.inf.object_targs(object, types)?;
        let under = under + types.object_level(types.list(shape));
        let targs = self.bind_each(targs, binds, (depth, under))?;
        if targs.iter().any(|t| t.as_canon().is_none()) {
            return Some(self.inf.dynamic((shape, args, region), &targs));
        }
        let types = &mut self.cx.out.types;
        let targs = types.intern_list(&canon_items(&targs));
        Some(T::canon(types.intern(TyKind::Dynamic {
            shape,
            args,
            targs,
            region,
        })))
    }

    /// The children of a formal with [`Body::bind_formal`] applied to
    /// each, when it replaces any.
    fn bind_children(
        &mut self,
        children: super::infer::Children,
        binds: &[(u32, T)],
        (depth, under): (u32, u32),
    ) -> Option<Vec<T>> {
        let types = &self.cx.out.types;
        let items: Vec<T> = (0..self.inf.child_count(children, types))
            .map(|at| self.inf.child(children, types, at))
            .collect();
        self.bind_each(items, binds, (depth, under))
    }

    /// `items` with [`Body::bind_formal`] applied to each, when it replaces
    /// any.
    fn bind_each(
        &mut self,
        items: Vec<T>,
        binds: &[(u32, T)],
        (depth, under): (u32, u32),
    ) -> Option<Vec<T>> {
        let mut changed = false;
        let mut out = Vec::with_capacity(items.len());
        for t in items {
            match self.bind_formal(t, binds, (depth + 1, under)) {
                Some(b) => {
                    changed = true;
                    out.push(b);
                }
                None => out.push(t),
            }
        }
        changed.then_some(out)
    }

    /// A part `t` of an expectation, `under` function binders deep, as a
    /// type of the body, if it names none of those binders' lifetimes: a
    /// parameter never captures one. The semantic view keeps its regions.
    fn out_of_binders(&mut self, t: T, under: u32) -> Option<T> {
        let types = &mut self.cx.out.types;
        if under == 0 || self.cx.semantics || !self.inf.holds_regions(t, types) {
            return Some(t);
        }
        let ty = t.as_canon()?;
        (!types.binds_within(ty, under)).then(|| T::canon(types.unshift(ty, under)))
    }

    /// Type `t` of the body as a part `under` function binders deep: what
    /// is not known of it yet stands there as a variable does.
    fn under_binders(&mut self, t: T, under: u32) -> T {
        if under == 0 || self.cx.semantics || !self.inf.holds_regions(t, &self.cx.out.types) {
            return t;
        }
        if let Some(ty) = t.as_canon() {
            return T::canon(self.cx.out.types.shift(ty, under));
        }
        let placed = self.inf.new_var(VarKind::General);
        let _ = self.inf.unify(placed, t, &self.cx.out.types);
        placed
    }
}
