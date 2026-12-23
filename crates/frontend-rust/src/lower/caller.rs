//! Caller locations (PA31): a procedure that tracks its caller
//! (`#[track_caller]`, [`crate::types::Typed::tracked`]) takes a hidden
//! last `ptr` parameter, the `&Location` of its caller. A call of one
//! passes the caller's own parameter when the caller tracks too, else
//! its call site's location: a read-only global of the `panic_location`
//! struct per call site (a generic body's instances share it), `{ path
//! pointer, path length, line, column }` over the NUL-terminated path
//! text (one text target per path, materialized with the pending ones).
//! `caller_location` is the body's own parameter, or its site's global
//! in an untracked body. The constant machine passes the same values
//! ([`super::machine`]): one object per site, apart from the runtime
//! globals, as the reference keeps them.
//!
//! A site is the call statement's node: an imported template's are
//! located by its provider ([`crate::bodies::Site`]), the crate's own by
//! the expansion state (the cause of a macro's syntax, a method call's
//! name, [`crate::expand::location`]).

use super::data::{Target, Write};
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::lowir::{Inst, Operand, SYM_VIRTUAL, Ty};
use crate::names::NONE;
use crate::types::ty::{self, TyKind};

/// What locates the call sites of a crate's bodies.
pub struct Sites<'a> {
    /// The crate's own files.
    pub expansion: &'a crate::expand::State,
    /// Per imported template file (`IMPORTED_FILE + n`): its provider's
    /// graph crate and its sites by node.
    pub imported: Vec<(u32, Vec<crate::bodies::Site>)>,
}

impl<'a> Sites<'a> {
    /// The sites of the crate's files and of imported `templates`, in
    /// their file order.
    pub fn new(
        expansion: &'a crate::expand::State,
        templates: &[crate::bodies::Template],
    ) -> Sites<'a> {
        let imported = templates
            .iter()
            .map(|t| (t.origin.0, t.sites.clone()))
            .collect();
        Sites {
            expansion,
            imported,
        }
    }
}

/// A location's site outside the profile: no `Location` struct of the
/// expected shape, or no recorded position.
const NO_LOCATION: &str = UNSUPPORTED;
/// A reification of an imported tracked function.
const REIFY_IMPORTED: &str = "caller location requires its original source declaration";
/// A reification of the crate's own tracked function.
const REIFY_SOURCE: &str = "source tracked function reification requires its caller-location ABI";

/// The source core's check of checked body `at` of `b` (PA31): a
/// reification of one of the crate's tracked functions (a coercion or
/// a cast of its item to a function pointer) is rejected, as the
/// reference's, after the body's loan check and before the next body's:
/// at the body's root, or at the input for a body over type or const
/// parameters (probes `student.tests/pa31/loop182/probes/o*.rs`). A
/// client's reification of an imported one is its lowering's
/// ([`Lower::reify_tracked`]). A whole graph (a source core with
/// guests) reifies through a shim instead ([`Lower::reified_shim`]).
pub fn reified_tracked(
    k: &crate::names::Crate,
    typed: &crate::types::Typed,
    b: &crate::bodies::Bodies,
    at: usize,
) -> crate::types::TResult<()> {
    use crate::bodies::Rvalue;
    if typed.callers.tracked.is_empty() || k.hosted {
        return Ok(());
    }
    let [_, values, ..] = b.ranges(at);
    let base = values.start;
    let reified = b.values[values].iter().any(|v| match v.rvalue {
        Rvalue::Reify(item) | Rvalue::Cast { value: item, .. } => matches!(
            typed.types.kind(b.values[base + item as usize].ty),
            TyKind::FnItem { def, .. } if typed.callers.tracked.contains_key(&def) && !k.imported.contains(def)
        ),
        _ => false,
    });
    if !reified {
        return Ok(());
    }
    let record = &b.bodies[at];
    if !typed.params_of(record.def).is_empty() {
        return Err(crate::types::TypeError::new(super::INPUT, 0, REIFY_SOURCE));
    }
    let (file, node) = record.source;
    let offset = k.files[file as usize]
        .ast
        .node(crate::syntax::NodeId::from_index(node))
        .span
        .lo;
    Err(crate::types::TypeError::new(file, offset, REIFY_SOURCE))
}

impl Lower<'_> {
    /// Whether procedure `sym` (a definition or an instance) tracks its
    /// caller.
    pub(super) fn tracks(&self, sym: u32) -> bool {
        if self.typed.callers.tracked.is_empty()
            || crate::lowir::is_closure(sym)
            || crate::lowir::is_intrinsic(sym)
        {
            return false;
        }
        if crate::lowir::is_virtual(sym) {
            return self.objects.tracked.contains_key(&(sym - SYM_VIRTUAL));
        }
        self.typed.callers.tracked.contains_key(&self.sym_def(sym))
    }

    /// The definition of procedure `sym`: a definition, an instance or a
    /// tracked trait method's object shim.
    fn sym_def(&self, sym: u32) -> u32 {
        if crate::lowir::is_virtual(sym) {
            return self.objects.tracked[&(sym - SYM_VIRTUAL)];
        }
        match crate::lowir::is_instance(sym) {
            true => self.mono.instances[(sym - crate::lowir::SYM_INST) as usize].def,
            false => sym,
        }
    }

    /// The vtable entry of slot callable `sym` whose trait method does not
    /// track its caller: its reification shim when the impl's does, as
    /// rustc's vtables have.
    pub(super) fn reified_slot(&mut self, sym: u32) -> u32 {
        if !self.tracks(sym) {
            return sym;
        }
        let item = self.mono.tracked_slots.get(&sym).copied();
        let shim = item.and_then(|item| self.reified_shim(sym, item));
        shim.unwrap_or(sym)
    }

    /// Rejects a reification of procedure `sym` in `frame`'s body when
    /// it tracks its caller: a function pointer passes no location. As
    /// the reference's, the error is the reifying body's (probes
    /// `student.tests/pa31/loop182/probes/k*.rs`, `dc.rs`).
    pub(super) fn reify_tracked(&self, frame: Frame, sym: u32) -> LResult<()> {
        if !self.tracks(sym) {
            return Ok(());
        }
        let message = match self.k.imported.contains(self.sym_def(sym)) {
            true => REIFY_IMPORTED,
            false => REIFY_SOURCE,
        };
        Err(self.error(frame, self.b.bodies[self.f.body].source.1, message))
    }

    /// The procedure a whole graph's function pointer to tracked
    /// procedure `target` (function item type `item`) names (PA35, std's
    /// `EMPTY_PANIC = begin_panic::<&str> as fn(..)`): its reification
    /// shim `rg.reified.N` (numbered in demand order, one per target),
    /// which passes the location of the target's definition, as rustc's
    /// `ReifyShim` and the reference's (probes
    /// `student.tests/pa35/probes/tracked-reify/*`). `None` outside a
    /// whole graph or for an untracked target.
    pub(super) fn reified_shim(&mut self, target: u32, item: ty::TyId) -> Option<u32> {
        if !self.k.hosted || !self.tracks(target) {
            return None;
        }
        if let Some(&sym) = self.objects.reified.get(&target) {
            return Some(sym);
        }
        let TyKind::FnItem { sig, .. } = self.typed.types.kind(item) else {
            return None;
        };
        let n = self.p.symbols.virtuals.len() as u32;
        let sym = crate::lowir::SYM_VIRTUAL + n;
        let number = self.objects.reified.len() as u32;
        self.p
            .symbols
            .virtuals
            .push((crate::lowir::REIFIED, number));
        // Every virtual shim has its signature and depth entries: later
        // object and callable shims are numbered by these (std's
        // `catch_unwind` after `fn() = tracked`, PA35 audit probe
        // `tracked-reify/s2c.rs`).
        self.objects.signatures.push((sig, NONE));
        self.objects.depths.push(NONE);
        self.objects.reified.insert(target, sym);
        self.objects.reified_of.insert(n, (target, sig));
        self.demand.queue.push_back(sym);
        Some(sym)
    }

    /// Lowers reification shim `n` ([`Lower::reified_shim`]): its
    /// signature's inputs (after an aggregate result's out pointer), then
    /// the definition's location, passed to the target.
    pub(super) fn reified_procedure(&mut self, n: u32) -> LResult<()> {
        let unsupported = || super::LowerError::new(0, 0, UNSUPPORTED);
        let (target, sig) = self.objects.reified_of[&n];
        let TyKind::Function { params, result, .. } = self.typed.types.kind(sig) else {
            return Err(unsupported());
        };
        let result_repr = self.repr(result).ok_or_else(unsupported)?;
        let mut kinds = Vec::new();
        for &p in self.typed.types.list(params) {
            kinds.push(self.repr(p).ok_or_else(unsupported)?.abi());
        }
        let def = self.sym_def(target);
        self.begin();
        let first = self.p.types.len() as u32;
        let out = result_repr.out_pointer();
        if out {
            self.p.types.push(Ty::Ptr);
        }
        self.p.types.extend(kinds.into_iter().flatten());
        let count = self.p.types.len() as u32 - first;
        let location = self.definition_location(def)?;
        self.p.args.extend((0..count).map(Operand::Param));
        self.p.args.push(location);
        self.demand_proc(target);
        let call = self.call_site(Operand::Sym(target), count + 1, u32::MAX, false);
        let noreturn = result == ty::NEVER;
        let ret = match out {
            true => Ty::Void,
            false => result_repr.abi().unwrap_or(Ty::Void),
        };
        let dst = if ret == Ty::Void { 0 } else { self.temp() };
        self.emit(Inst::Call { dst, ret, call });
        self.terminate(match (noreturn, ret) {
            (true, _) => crate::lowir::Term::Unreachable,
            (false, Ty::Void) => crate::lowir::Term::ReturnVoid,
            (false, ty) => crate::lowir::Term::Return {
                ty,
                value: Operand::Temp(dst),
            },
        });
        self.finish(
            crate::lowir::SYM_VIRTUAL + n,
            first,
            count,
            ret,
            noreturn,
            false,
        );
        Ok(())
    }

    /// The address of definition `def`'s location global (its item's
    /// site), shared with calls located there.
    pub(super) fn definition_location(&mut self, def: u32) -> LResult<Operand> {
        // An imported one's is its provider's, by its definition.
        let d = &self.k.defs[def as usize];
        let imported = self.k.imported.contains(def);
        let key = match imported {
            true => (NONE, def),
            false => (d.file, d.node),
        };
        let global = match self.data.site_globals.get(&key) {
            Some(&global) => global,
            None => {
                let at = match imported {
                    true => self.k.imported.definition_site(def),
                    false => self.locate(key.0, key.1, true),
                };
                let writes = self
                    .located_value(at)
                    .map_err(|m| super::LowerError::new(0, 0, m))?;
                let global = self.data_global(writes, self.typed.callers.location);
                self.data.site_globals.insert(key, global);
                global
            }
        };
        let dst = self.temp();
        self.emit(Inst::DataAddr { dst, data: global });
        Ok(Operand::Temp(dst))
    }

    /// Whether function item type `item` is the `caller_location`
    /// intrinsic's.
    pub(super) fn is_caller_location(&self, item: ty::TyId) -> bool {
        matches!(self.typed.types.kind(item), TyKind::FnItem { def, .. } if self.k.name(self.k.defs[def as usize].name) == "caller_location")
    }

    /// Whether function body `at` tracks its caller.
    pub(super) fn body_tracks(&self, at: usize) -> bool {
        let record = &self.b.bodies[at];
        record.closure == NONE && self.typed.callers.tracked.contains_key(&record.def)
    }

    /// The member of a callable trait that the call at `node` of value
    /// `callee` runs, when it is through a callable bound: its body is
    /// generic over the callee. A tracked function called so reports
    /// that member's definition, as rustc's `FnPtrShim` does.
    pub(super) fn callable_member(&self, frame: Frame, callee: u32, node: u32) -> Option<u32> {
        use crate::bodies::Rvalue;
        use crate::types::traits::Lang;
        if matches!(
            self.b.values[frame.values + callee as usize].rvalue,
            Rvalue::Function(_)
        ) {
            return None;
        }
        let types = &self.typed.types;
        let bound = if frame.file >= crate::bodies::IMPORTED_FILE {
            // Its provider places every other call that may track.
            let (_, sites) =
                (self.sites?.imported).get((frame.file - crate::bodies::IMPORTED_FILE) as usize)?;
            sites.binary_search_by_key(&node, |s| s.node).is_err()
        } else {
            let record = &self.b.bodies[self.f.body];
            let template = match record.closure {
                NONE => *self.body_of.get(record.def as usize)?,
                id => *self.closure_body.get(id as usize)?,
            };
            if template == NONE || template as usize == self.f.body {
                return None;
            }
            let [_, values, ..] = self.b.ranges(template as usize);
            let mut ty = self.b.values[values.start + callee as usize].ty;
            while let TyKind::Reference { referent, .. } = types.kind(ty) {
                ty = referent;
            }
            !matches!(types.kind(ty), TyKind::FnItem { .. })
        };
        if !bound {
            return None;
        }
        // The innermost reference the item is called through says which.
        let mut lang = Lang::FnOnce;
        let mut ty = self.b.values[frame.values + callee as usize].ty;
        while let TyKind::Reference {
            referent, mutable, ..
        } = types.kind(ty)
        {
            lang = match mutable {
                true => Lang::FnMut,
                false => Lang::Fn,
            };
            ty = referent;
        }
        let traits = &self.typed.traits;
        let &at = traits.of_def.get(&traits.lang_trait(lang)?)?;
        traits.decls[at as usize].members.first().copied()
    }

    /// The location a call at `node` of `frame`'s body passes: the
    /// body's own when it tracks, else its site's global.
    pub(super) fn location_operand(&mut self, frame: Frame, node: u32) -> LResult<Operand> {
        self.site_operand(frame, node, true)
    }

    /// The location a failed check of the expression at `node` reports:
    /// the expression's start (an index's bound names the whole `a[i]`,
    /// rustc's `Assert` span), the body's own when it tracks. A node is
    /// a check's or a call's site, never both, so they share the cache.
    pub(super) fn check_location(&mut self, frame: Frame, node: u32) -> LResult<Operand> {
        self.site_operand(frame, node, false)
    }

    fn site_operand(&mut self, frame: Frame, node: u32, call: bool) -> LResult<Operand> {
        if let Some(param) = self.f.location {
            return Ok(Operand::Param(param));
        }
        let key = (frame.file, node);
        let global = match self.data.site_globals.get(&key) {
            Some(&global) => global,
            None => {
                let writes = self
                    .location_value(frame.file, node, call)
                    .map_err(|m| self.error(frame, node, m))?;
                let global = self.data_global(writes, self.typed.callers.location);
                self.data.site_globals.insert(key, global);
                global
            }
        };
        let dst = self.temp();
        self.emit(Inst::DataAddr { dst, data: global });
        Ok(Operand::Temp(dst))
    }

    /// The constant machine's location of the call at `node` of `file`:
    /// a pointer to its site's object, one per site.
    pub(super) fn location_pointer(
        &mut self,
        file: u32,
        node: u32,
    ) -> Result<Vec<Write>, &'static str> {
        let target = match self.data.site_objects.get(&(file, node)) {
            Some(&target) => target,
            None => {
                let value = self.location_value(file, node, true)?;
                let target = self.target(Target::Object(
                    std::rc::Rc::new(value),
                    self.typed.callers.location,
                ));
                self.data.site_objects.insert((file, node), target);
                target
            }
        };
        Ok(vec![Write::reloc(0, target, 0).immutable()])
    }

    /// The `Location` value of the call at `node` of `file`: its path
    /// text's address and length, line and column at the struct's
    /// field offsets.
    fn location_value(
        &mut self,
        file: u32,
        node: u32,
        call: bool,
    ) -> Result<Vec<Write>, &'static str> {
        let at = self.locate(file, node, call);
        self.located_value(at)
    }

    /// The `Location` value of path, line and column `at`.
    fn located_value(
        &mut self,
        at: Option<(String, u32, u32)>,
    ) -> Result<Vec<Write>, &'static str> {
        let t = self.typed.callers.location;
        let offsets = self.location_offsets(t).ok_or(NO_LOCATION)?;
        let (path, line, column) = at.ok_or(NO_LOCATION)?;
        let mut text = path.into_bytes();
        let len = text.len() as u128;
        text.push(0);
        let target = self.target(Target::Text(text.into_boxed_slice()));
        let mut writes = vec![Write::reloc(offsets[0], target, 0)];
        let scalar = |offset, bytes, bits| Write {
            offset,
            bytes,
            bits,
        };
        writes.extend(
            [
                scalar(offsets[0] + 8, 8, len),
                scalar(offsets[1], 4, u128::from(line)),
                scalar(offsets[2], 4, u128::from(column)),
            ]
            .into_iter()
            .filter(|w| w.bits != 0),
        );
        Ok(writes)
    }

    /// The offsets of `Location` type `t`'s path, line and column
    /// fields, when its first three fields are a wide pointer and two
    /// `u32`s.
    fn location_offsets(&self, t: ty::TyId) -> Option<[u64; 3]> {
        if t == NONE {
            return None;
        }
        let TyKind::Adt { def, .. } = self.typed.types.kind(t) else {
            return None;
        };
        let adts = &self.typed.adts;
        let adt = adts.adts[*adts.of_def.get(&def)? as usize];
        let v = adts.variants[adt.first as usize];
        let field = |i: u32| adts.fields[(v.first + i) as usize].ty;
        if adt.count != 1
            || v.count < 3
            || field(1) != ty::U32
            || field(2) != ty::U32
            || self.typed.layouts.get(field(0)).size != 16
        {
            return None;
        }
        Some([0, 1, 2].map(|i| self.typed.layouts.offset(t, i)))
    }

    /// The path, line and column of the call (else the check) at `node`
    /// of `file`.
    fn locate(&mut self, file: u32, node: u32, call: bool) -> Option<(String, u32, u32)> {
        let sites = self.sites?;
        if file >= crate::bodies::IMPORTED_FILE {
            let (krate, list) = sites
                .imported
                .get((file - crate::bodies::IMPORTED_FILE) as usize)?;
            let site = list[list.binary_search_by_key(&node, |s| s.node).ok()?];
            let path = self
                .k
                .imported
                .artifact(*krate)
                .site_files()
                .get(site.file as usize)?;
            return Some((path.to_string(), site.line, site.column));
        }
        let unit = self.k.files.get(file as usize)?;
        let node = crate::syntax::NodeId::from_index(node);
        let offset = match call {
            true => crate::expand::location::call_offset(&unit.ast, &unit.text, node),
            false => unit.ast.node(node).span.lo,
        };
        let (path, line, column) =
            sites
                .expansion
                .caller_location(self.k, file, offset, &mut self.lines);
        Some((path.to_owned(), line, column))
    }
}
