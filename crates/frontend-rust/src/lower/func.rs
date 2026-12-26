//! One body's lowering: slots for sized locals, reachable blocks in
//! iterative reverse postorder (an unwind edge's successors are its next
//! and resume blocks), then unreachable blocks, the cleanup chains and
//! landing pads ([`super::unwind`]) and the shared panic block.
//!
//! Every body value becomes at most one operand: literals stay inline,
//! reads load their slot (all value reads snapshot it), and zero-sized
//! values (`()`, `!`, function items) have none. A function item is only
//! demanded when a call or a reification names it.

use super::aggr::Repr;
use super::{LResult, Lower, LowerError, Native, UNSUPPORTED, native};
use crate::bodies::{BodyKind, Place, Role, Rvalue, StmtKind, Term as BodyTerm};
use crate::configuration::Platform;
use crate::literal::FloatTy;
use crate::lowered::{CallSite, Classes, Inst, LitKind, Operand, TailFact, Term, Ty};
use crate::names::NONE;
use crate::syntax::NodeId;
use crate::types::ty::{self, TyId, TyKind};
use crate::types::{CastKind, Scalar};

/// Reusable per-function state.
#[derive(Default)]
pub struct Scratch {
    /// Whether the current closure body takes no environment (a
    /// zero-sized one is not passed).
    pub omit_env: bool,
    pub temps: u32,
    pub labels: u32,
    /// The shared panic block, once a check needs it.
    pub panic: u32,
    pub slot_types: Vec<crate::lowered::Ty>,
    /// The descriptors of the object slots, in slot order.
    pub slot_objs: Vec<(u64, u32)>,
    /// The function's first block in the program.
    pub blocks: u32,
    pub cur: u32,
    pub first: u32,
    /// The operand of each body value.
    pub vals: Vec<Option<Operand>>,
    /// The slot of each body local, or [`NONE`].
    pub local_slots: Vec<u32>,
    /// The object slot holding each aggregate body value, or [`NONE`].
    pub val_slots: Vec<u32>,
    /// The address of each formed projection.
    pub proj_addrs: Vec<super::aggr::At>,
    /// Where each slice or `str` projection's length lives.
    pub proj_meta: Vec<super::wide::Meta>,
    /// The array or slice address and index of each zero-sized element
    /// whose address is formed only when needed ([`super::aggr::Addr::Element`]).
    pub elements: Vec<(super::aggr::At, Operand)>,
    /// The base address and offset of each zero-sized field at a nonzero
    /// offset, formed only when needed ([`super::aggr::Addr::Field`]).
    pub fields: Vec<(super::aggr::At, u64)>,
    pub visited: Vec<bool>,
    pub order: Vec<u32>,
    pub stack: Vec<(u32, u8)>,
    /// Whether each body local is made live on an executable path.
    pub used_locals: Vec<bool>,
    /// Whether each body local is borrowed in place.
    pub borrowed: Vec<bool>,
    /// Whether each body projection is borrowed or holds a borrowed
    /// projection.
    pub borrowed_projs: Vec<bool>,
    /// Whether each body value is never read (a constant a zero-length
    /// repeat names).
    pub unused: Vec<bool>,
    /// Whether each body value is the base temporary of a promoted
    /// borrow's projections.
    pub promoted_bases: Vec<bool>,
    /// Borrowed scalar temporaries stored at their definitions
    /// ([`super::spill`]): whether any is, which are, the definition
    /// block of each candidate, and the blocks of unknown reachability.
    pub any_stored: bool,
    pub temp_borrows: Vec<u32>,
    /// The candidates that are pattern inputs a by-reference capture
    /// borrows (`Bodies::placed`): stored at their definitions.
    pub temp_refs: Vec<u32>,
    pub stored: Vec<bool>,
    pub temp_defs: Vec<u32>,
    pub unknown: Vec<bool>,
    pub use_scratch: Vec<u32>,
    /// Where the body's object values are made ([`super::direct`]).
    pub direct: super::direct::Direct,
    /// The slot the next call's object result goes to, or [`NONE`].
    pub call_home: u32,
    /// The statement being lowered, and its body block.
    pub at: u32,
    pub block: u32,
    /// Whether that call's object stays in a register ([`super::held`]).
    pub call_held: bool,
    /// The body being lowered and its first flag slot.
    pub body: usize,
    pub flag_base: u32,
    /// Whether a glue procedure is being emitted.
    pub in_glue: bool,
    /// Whether the body has a C-ABI signature, and its object call
    /// results so far ([`super::cabi`]).
    pub c_abi: bool,
    pub c_objs: u32,
    /// The role of a variadic body's argument list.
    pub variadic: Option<Role>,
    /// A variadic call's tail scalars, by argument index.
    pub tail_scalars: Vec<(u32, Ty)>,
    /// A tracked body's hidden caller location parameter.
    pub location: Option<u32>,
    /// Per block, whether it runs on into the next ordered one, and
    /// whether the last lowered did.
    pub runs_on: Vec<bool>,
    pub running: bool,
    /// The body's landing pads.
    pub eh: super::unwind::Eh,
    /// The statement being lowered: its frame and node, where a failed
    /// check's runtime panic is located ([`super::runtime`]).
    pub site: Option<(Frame, u32)>,
    /// The generated body's activation being lowered
    /// ([`super::generated`]).
    pub activation: super::generated::Activation,
    /// Cached single-store `Role::Merge` summary for the current body,
    /// built lazily on first promoted-merge lookup and shared across all
    /// promoted roots of the body ([`super::consteval::BodyMerges`]).
    pub merges: Option<super::consteval::BodyMerges>,
}

/// A call's target.
enum Callee {
    /// A function item: a direct call of `rg.<def>`.
    Item(u32),
    /// A function pointer value.
    Pointer(Operand),
}

/// The current body's arena bases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub file: u32,
    pub locals: usize,
    pub values: usize,
    pub blocks: usize,
    pub projections: usize,
    pub result: TyId,
}

impl Lower<'_> {
    pub(super) fn error(&self, frame: Frame, node: u32, message: &'static str) -> LowerError {
        // An imported body's nodes are its provider's.
        if frame.file >= crate::bodies::IMPORTED_FILE {
            return LowerError::new(0, 0, message);
        }
        let ast = &self.k.files[frame.file as usize].ast;
        let offset = ast.node(NodeId::from_index(node)).span.lo;
        LowerError::new(frame.file, offset, message)
    }

    pub(super) fn native_of(&self, t: TyId) -> Native {
        native(&self.typed.types, t)
    }

    /// The scalar type of `t`, or an error at `node` for a type outside
    /// the profile. `None` for zero-sized types.
    pub(super) fn scalar_ty(&self, frame: Frame, t: TyId, node: u32) -> LResult<Option<Ty>> {
        match self.native_of(t) {
            Native::Zero => Ok(None),
            Native::Scalar(ty) => Ok(Some(ty)),
            Native::Other => Err(self.error(frame, node, UNSUPPORTED)),
        }
    }

    /// Whether body `at`'s integer arithmetic wraps: the unit has no
    /// overflow checks, or the body's provider was compiled without them
    /// and it does not inherit its client's (rustc's assertions in a
    /// library's own bodies).
    fn wraps(&self, at: usize) -> bool {
        let record = &self.b.bodies[at];
        let template = record.source.0.checked_sub(crate::bodies::IMPORTED_FILE);
        let provider = template
            .zip(self.sites)
            .and_then(|(n, sites)| sites.imported.get(n as usize));
        // The unit's own body, or one the compiler makes.
        let Some(&(provider, _)) = provider else {
            return self.unchecked;
        };
        let checks = self.k.imported.artifact(provider).link.checks;
        let inherits = match record.closure {
            NONE => self.k.imported.inherits_checks(record.def),
            closure => self.typed.closures.recs[closure as usize].inherits,
        };
        self.unchecked || !checks && !inherits
    }

    /// Lowers body `at` as procedure `rg.<def>`.
    pub(super) fn body(&mut self, at: usize) -> LResult<()> {
        self.wrapping = self.wraps(at);
        if self.frames.bodies.contains_key(&(at as u32)) {
            return self.resumed(at);
        }
        let record = self.b.bodies[at];
        let [locals, values, _, blocks, projections] = self.b.ranges(at);
        let BodyKind::Function { signature } = record.kind else {
            unreachable!("only function bodies are demanded");
        };
        let frame = Frame {
            file: record.source.0,
            locals: locals.start,
            values: values.start,
            blocks: blocks.start,
            projections: projections.start,
            result: record.result,
        };
        self.begin();
        self.f.body = at;
        self.f.labels = blocks.len() as u32;
        let params = self.p.types.len() as u32;
        let TyKind::Function {
            params: list,
            result,
            c_abi: conv,
            ..
        } = self.typed.types.kind(signature)
        else {
            unreachable!("a function body has a function signature");
        };
        let c_abi = conv.is_c();
        // A C-ABI body passes its objects whole.
        self.f.c_abi = c_abi;
        let tail = Role::Parameter(self.typed.types.list(list).len() as u32);
        self.f.variadic = conv.is_variadic().then_some(tail);
        if conv.is_microsoft(self.platform) {
            self.c_signature(signature)
                .map_err(|message| LowerError::new(record.source.0, 0, message))?;
        }
        // Under `--panic=unwind` a Rust or unwinding C body unwinds
        // through its callers.
        let unwinds = self.unwind && (conv.is_rust() || conv.unwinds());
        let objs = self.p.abi_objs.len() as u32;
        let boundary = self.sig_repr(frame, result, record.source.1, c_abi)?;
        let result_repr = boundary.0;
        let ret_obj = Self::obj_abi(boundary).filter(|_| c_abi);
        if result_repr.out_pointer() && !c_abi {
            self.push_result(result);
        }
        let typed = self.typed;
        let inputs = typed.types.list(list);
        self.f.omit_env =
            record.closure != NONE && inputs.first().is_some_and(|&env| self.env_omitted(env));
        for &param in &inputs[usize::from(self.f.omit_env)..] {
            let boundary = self.sig_param(frame, param, record.source.1, c_abi)?;
            if !c_abi {
                self.state_param(param, boundary.0);
            }
            self.push_param(boundary, c_abi);
        }
        // A tracked body's caller location is its last parameter.
        if self.body_tracks(at) {
            self.f.location = Some(self.p.types.len() as u32 - params);
            self.p.types.push(Ty::Ptr);
        }
        let param_count = self.p.types.len() as u32 - params;
        let ret = if ret_obj.is_some() {
            Some(Ty::Obj)
        } else if result_repr.out_pointer() {
            None
        } else {
            result_repr.abi()
        };
        // Only paths execution can take keep storage: a local made live
        // only behind a false edge's imaginary successor has no slot.
        self.order(frame, blocks.len(), &[0]);
        self.runs_on(frame, blocks.len());
        self.eh_prepare(frame, blocks.len(), unwinds);
        self.survey(frame, at);
        let object = (result_repr.out_pointer() && !c_abi).then_some(result_repr);
        self.plan_direct(frame, at, object);
        self.local_places(frame, locals.clone())?;
        self.flag_slots(at);
        self.reset_values(values.len(), projections.len());
        // A naked function is its declaration and its block's assembly
        // function.
        if self.naked_body(frame, at, (params, param_count, ret), (objs, ret_obj))? {
            return Ok(());
        }
        let mut visited = std::mem::take(&mut self.f.visited);
        let lowered = (0..self.f.order.len())
            .try_for_each(|i| {
                let block = self.f.order[i];
                self.block(frame, block)
            })
            .map(|()| {
                // A block execution cannot reach, built for ownership
                // checks behind a false edge, is bare. (A hosted unit
                // has none.)
                if self.shares_cleanup() {
                    return;
                }
                let chain =
                    |block: u32| !self.f.eh.chains.is_empty() && block >= self.f.eh.first_chain;
                let bare: Vec<u32> = (0..blocks.len() as u32)
                    .filter(|&block| !visited[block as usize] && !chain(block))
                    .collect();
                for block in bare {
                    self.start(block);
                    self.terminate(Term::Unreachable);
                }
            });
        visited.fill(false);
        self.f.visited = visited;
        lowered?;
        self.eh_finish(frame)?;
        self.panic_block();
        let noreturn = result == ty::NEVER;
        let sym = match self.mono.body_instance(at) {
            Some(i) => crate::lowered::SYM_INST + i,
            None if record.closure != NONE => crate::lowered::SYM_CLOSURE + record.closure,
            None => record.def,
        };
        self.state_result(sym, result, ret);
        self.finish(
            sym,
            params,
            param_count,
            ret.unwrap_or(Ty::Void),
            noreturn,
            false,
        );
        self.record_fn_abi(objs, ret_obj, conv.is_variadic());
        Ok(())
    }

    /// Collects what the ordered blocks of body `at` do with its cells:
    /// the locals made live and those borrowed in place or destroyed, the
    /// borrowed projections and scalar temporaries, and the unread values.
    pub(super) fn survey(&mut self, frame: Frame, at: usize) {
        let [locals, values, _, blocks, projections] = self.b.ranges(at);
        let mut used = std::mem::take(&mut self.f.used_locals);
        used.clear();
        used.resize(locals.len(), false);
        // Borrowed scalar temporaries are candidates for definition
        // stores ([`super::spill`]).
        let mut temps = std::mem::take(&mut self.f.temp_borrows);
        temps.clear();
        let mut refs = std::mem::take(&mut self.f.temp_refs);
        refs.clear();
        for &block in &self.f.order {
            let b = self.b.blocks[frame.blocks + block as usize];
            for stmt in &self.b.stmts[b.first as usize..b.end as usize] {
                match stmt.kind {
                    StmtKind::Live(local) => used[local as usize] = true,
                    StmtKind::BindView(at) => {
                        if let Place::Temporary(t) = self.b.view_binds[at as usize].place
                            && self.scalar_temporary(frame, t)
                        {
                            temps.push(t);
                        }
                    }
                    _ => {}
                }
            }
        }
        self.mark_promoted_bases(frame, values.len());
        // A borrowed zero-sized local has stable storage of its own.
        let mut borrowed = std::mem::take(&mut self.f.borrowed);
        borrowed.clear();
        borrowed.resize(locals.len(), false);
        let mut unused = std::mem::take(&mut self.f.unused);
        unused.clear();
        unused.resize(values.len(), false);
        let mut within = std::mem::take(&mut self.f.borrowed_projs);
        within.clear();
        within.resize(projections.len(), false);
        for v in &self.b.values[values.clone()] {
            match v.rvalue {
                Rvalue::Borrow(place) => {
                    let mut at = place;
                    while let Place::Projection(p) = at
                        && !within[p as usize]
                    {
                        within[p as usize] = true;
                        at = self.b.projections[frame.projections + p as usize].base;
                    }
                    if let Some(local) = self.root_local(frame, place) {
                        borrowed[local as usize] = true;
                    } else if let Place::Temporary(t) = place
                        && self.scalar_temporary(frame, t)
                    {
                        temps.push(t);
                        if self
                            .b
                            .placed
                            .binary_search(&((frame.values + t as usize) as u32))
                            .is_ok()
                        {
                            refs.push(t);
                        }
                    }
                }
                // A zero-length repeat of a constant (through region
                // retypings) reads nothing.
                Rvalue::Repeat(operand)
                    if matches!(
                        self.typed.types.kind(v.ty),
                        TyKind::Array {
                            len_lo: 0,
                            len_hi: 0,
                            ..
                        }
                    ) =>
                {
                    let mut at = operand;
                    while let Rvalue::Constrain(inner) =
                        self.b.values[frame.values + at as usize].rvalue
                    {
                        at = inner;
                    }
                    if let Rvalue::Constant(_) | Rvalue::Assoc { .. } =
                        self.b.values[frame.values + at as usize].rvalue
                    {
                        let mut at = operand;
                        unused[at as usize] = true;
                        while let Rvalue::Constrain(inner) =
                            self.b.values[frame.values + at as usize].rvalue
                        {
                            at = inner;
                            unused[at as usize] = true;
                        }
                    }
                }
                _ => {}
            }
        }
        self.f.unused = unused;
        self.f.borrowed_projs = within;
        self.f.temp_borrows = temps;
        self.f.temp_refs = refs;
        self.mark_stored_temporaries(frame, values.len(), blocks.len());
        // A destroyed zero-sized local has stable aligned storage too.
        self.dropped_locals(frame, locals.len(), &mut borrowed);
        self.f.borrowed = borrowed;
        self.f.used_locals = used;
    }

    /// Gives each local a slot of its type, unless no ordered block makes
    /// it live: a generated body's saved one is its frame's.
    pub(super) fn local_places(
        &mut self,
        frame: Frame,
        locals: std::ops::Range<usize>,
    ) -> LResult<()> {
        self.f.local_slots.clear();
        let mut param = self.leading_params();
        for (index, at) in locals.enumerate() {
            let local = self.b.locals[at];
            if let Some(slot) = self.framed_local(index as u32) {
                self.f.local_slots.push(slot);
                continue;
            }
            if !self.f.used_locals[index] && !matches!(local.role, Role::Parameter(_))
                || self.passes(index)
                || self.f.omit_env && local.role == Role::Parameter(0)
            {
                self.f.local_slots.push(NONE);
                continue;
            }
            // An object passed by address is the callee's, and the one it
            // returns the caller's.
            let passed = self.param_object(local, &mut param);
            let returned = self
                .is_returned(index)
                .then_some(super::direct::RESULT_SLOT);
            let shared = self.made_for(frame, index).map(|_| super::direct::SHARED);
            if let Some(slot) = returned.or(passed).or(shared) {
                self.f.local_slots.push(slot);
                continue;
            }
            // A view of a zero-sized binding needs no address.
            if local.role == Role::View {
                let size = self.typed.layouts.get(local.ty).size;
                let slot = if size == 0 { NONE } else { self.slot(Ty::Ptr) };
                self.f.local_slots.push(slot);
                continue;
            }
            let slot = match self.repr_at(frame, local.ty, local.source)? {
                Repr::Zero if self.f.borrowed[index] => {
                    let align = self.typed.layouts.get(local.ty).align;
                    self.obj_slot(u64::from(align), align)
                }
                Repr::Zero => NONE,
                Repr::Scalar(ty) => self.slot(ty),
                Repr::Obj { size, align, .. } => self.obj_slot(size, align),
            };
            self.f.local_slots.push(slot);
        }
        self.share_slots(frame);
        Ok(())
    }

    /// Clears the per-value and per-projection scratch for a body of
    /// `values` values and `projections` projections.
    pub(super) fn reset_values(&mut self, values: usize, projections: usize) {
        self.f.vals.clear();
        self.f.vals.resize(values, None);
        self.f.val_slots.clear();
        self.f.val_slots.resize(values, NONE);
        self.f.proj_addrs.clear();
        let none = super::aggr::At {
            addr: super::aggr::Addr::None,
            align: 1,
        };
        self.f.proj_addrs.resize(projections, none);
        self.f.proj_meta.clear();
        self.f.elements.clear();
        self.f.fields.clear();
        self.f
            .proj_meta
            .resize(projections, super::wide::Meta::None);
    }

    /// A signature parameter's physical type: a C object whole (its
    /// boundary recorded), else its representation's.
    pub(super) fn push_param(&mut self, (repr, classes): (Repr, Classes), c_abi: bool) {
        match Self::obj_abi((repr, classes)) {
            Some(obj) if c_abi => {
                self.p.types.push(Ty::Obj);
                self.p.abi_objs.push(obj);
            }
            _ => {
                if let Some(ty) = repr.abi() {
                    self.p.types.push(ty);
                }
            }
        }
    }

    /// Records the last function's C-ABI facts when it has objects at
    /// its boundary or is variadic: its object parameters from
    /// `abi_objs[objs]` and object result.
    pub(super) fn record_fn_abi(
        &mut self,
        objs: u32,
        ret: Option<crate::lowered::ObjAbi>,
        variadic: bool,
    ) {
        if self.p.abi_objs.len() as u32 == objs && ret.is_none() && !variadic {
            return;
        }
        let at = self.p.fn_abis.len() as u32;
        self.p.fn_abis.push(crate::lowered::FnAbi {
            objs,
            ret,
            variadic,
        });
        if let Some(f) = self.p.functions.last_mut() {
            f.abi = at;
        }
    }

    /// The blocks `roots` reach, in reverse postorder.
    pub(super) fn order(&mut self, frame: Frame, count: usize, roots: &[u32]) {
        let blocks = &self.b.blocks[frame.blocks..frame.blocks + count];
        let f = &mut self.f;
        crate::bodies::reverse_postorder(blocks, roots, &mut f.visited, &mut f.stack, &mut f.order);
        if self.shares_cleanup() {
            // (Its pads resume: [`super::cleanup`].)
            let resumes = |block: u32| matches!(blocks[block as usize].term, BodyTerm::Resume);
            self.f.order.retain(|&block| !resumes(block));
        }
    }

    /// Finds the ordered blocks of a hosted body that run on into the
    /// next: it goes there alone, and nothing else does.
    fn runs_on(&mut self, frame: Frame, count: usize) {
        let hosted = self.whole_graph();
        let runs = &mut self.f.runs_on;
        runs.clear();
        runs.resize(count, false);
        if !hosted {
            return;
        }
        let blocks = &self.b.blocks[frame.blocks..frame.blocks + count];
        let mut ways = vec![0u32; count];
        let sole = |block: u32| match blocks[block as usize].term {
            BodyTerm::Jump(next)
            | BodyTerm::FalseEdge { real: next, .. }
            | BodyTerm::Unwind { next, .. }
            | BodyTerm::Cleanup { next, .. } => Some(next),
            _ => None,
        };
        for &block in &self.f.order {
            if let BodyTerm::Branch { then, els, .. } = blocks[block as usize].term {
                ways[then as usize] += 1;
                ways[els as usize] += 1;
            } else if let Some(next) = sole(block) {
                ways[next as usize] += 1;
            }
        }
        for pair in self.f.order.windows(2) {
            runs[pair[0] as usize] = sole(pair[0]) == Some(pair[1]) && ways[pair[1] as usize] == 1;
        }
    }

    pub(super) fn val(&self, frame: Frame, value: u32) -> (TyId, Option<Operand>) {
        let ty = self.b.values[frame.values + value as usize].ty;
        (ty, self.f.vals[value as usize])
    }

    /// The operand of a value that must have one.
    pub(super) fn operand(&self, frame: Frame, value: u32, node: u32) -> LResult<Operand> {
        self.f.vals[value as usize].ok_or_else(|| self.error(frame, node, UNSUPPORTED))
    }

    pub(super) fn block(&mut self, frame: Frame, block: u32) -> LResult<()> {
        let record = self.b.blocks[frame.blocks + block as usize];
        if !std::mem::take(&mut self.f.running) {
            self.start(block);
        }
        if block == 0 {
            self.prologue(frame)?;
            self.flag_events(crate::drops::ENTRY);
        }
        for at in record.first..record.end {
            let stmt = self.b.stmts[at as usize];
            self.f.site = Some((frame, stmt.source));
            (self.f.at, self.f.block) = (at, block);
            self.eh_before(frame, (at, block), record)?;
            let saved = self.load_stored(frame, block, Some(stmt.kind), record.term);
            if self.in_activation() {
                self.reform(frame, block, stmt)?;
            }
            match stmt.kind {
                StmtKind::Live(_)
                | StmtKind::Dead(_)
                | StmtKind::EndStorage { .. }
                | StmtKind::GuardStart
                | StmtKind::GuardSuccess { .. }
                | StmtKind::Mention(_)
                | StmtKind::FakeRead(_) => {}
                StmtKind::Drop { .. } => self.drop_stmt(frame, at)?,
                StmtKind::Store { place, value } => {
                    self.store_stmt(frame, (place, value), stmt.source)?;
                }
                StmtKind::Value(value) if self.f.unused[value as usize] || self.late(value) => {}
                StmtKind::Value(value) => {
                    let operand = self.rvalue(frame, value, stmt.source)?;
                    self.f.vals[value as usize] = operand;
                    if self.stored_temporary(value) {
                        self.store_temporary(frame, value, operand);
                    }
                    if self.in_activation() {
                        self.save_value(frame, value);
                    }
                }
                StmtKind::Project(id) if self.f.direct.whole(id) => {}
                StmtKind::Project(id) => self.project(frame, id, stmt.source)?,
                StmtKind::Select { proj, steps } => {
                    let mut chain = Vec::new();
                    self.b
                        .select_chain(frame.projections, proj, steps, &mut chain);
                    for id in chain {
                        self.project(frame, id, stmt.source)?;
                    }
                }
                StmtKind::BindView(at) => {
                    let crate::bodies::ViewBind { view, place, .. } =
                        self.b.view_binds[at as usize];
                    if self.f.local_slots[view as usize] == NONE
                        || self.zero_sized_place(frame, place)
                    {
                        continue;
                    }
                    let at = self.place_at(frame, Place::Local(view), stmt.source)?;
                    if let Some(address) = self.address(frame, place, stmt.source)? {
                        self.store_scalar_at(frame, Ty::Ptr, address, at);
                    }
                }
            }
            self.eh_after();
            self.f.site = None;
            self.flag_events(at);
            self.restore_stored(saved);
        }
        let saved = self.load_stored(frame, block, None, record.term);
        let term = match record.term {
            BodyTerm::Jump(target) | BodyTerm::FalseEdge { real: target, .. } => Term::Jump(target),
            BodyTerm::Branch { cond, then, els } => Term::Branch {
                cond: self.operand(frame, cond, record.source)?,
                then,
                els,
            },
            BodyTerm::Return(value) if self.in_activation() => {
                self.returned(frame, value, record.source)?
            }
            BodyTerm::Return(value) => self.return_term(frame, value, record.source)?,
            BodyTerm::Unreachable | BodyTerm::Open => Term::Unreachable,
            BodyTerm::Unwind { next, .. } => Term::Jump(next),
            BodyTerm::Cleanup { next, cleanup, .. } => {
                self.group_end(frame, cleanup);
                Term::Jump(next)
            }
            BodyTerm::Resume => self.resume_term(),
            BodyTerm::Suspend { value, .. } => {
                self.suspended(frame, block, value, record.source)?
            }
            BodyTerm::Cancelled => Term::ReturnVoid,
        };
        self.restore_stored(saved);
        if self.in_activation() {
            self.end_reformed();
        } else if self.f.runs_on.get(block as usize) == Some(&true) {
            self.f.running = true;
            return Ok(());
        }
        self.terminate(term);
        Ok(())
    }

    /// Stores `value` in `place`, unless that is a local without storage.
    pub(super) fn store_stmt(
        &mut self,
        frame: Frame,
        (place, value): (Place, u32),
        node: u32,
    ) -> LResult<()> {
        if let Place::Local(local) = place
            && self.f.local_slots[local as usize] == NONE
        {
            return Ok(());
        }
        let at = self.place_at(frame, place, node)?;
        let v = self.b.values[frame.values + value as usize];
        self.store_value(frame, v.ty, value, at, node)
    }

    /// The local `place` projects in place (no dereference), if any.
    pub(super) fn root_local(&self, frame: Frame, mut place: Place) -> Option<u32> {
        loop {
            match place {
                Place::Local(local) => return Some(local),
                Place::Projection(p) => {
                    let proj = self.b.projections[frame.projections + p as usize];
                    if let crate::bodies::ProjKind::Deref { .. } = proj.kind {
                        return None;
                    }
                    place = proj.base;
                }
                Place::Static(_) | Place::Temporary(_) => return None,
            }
        }
    }

    /// Whether `place` has a zero-sized type, so its view needs no
    /// address.
    fn zero_sized_place(&self, frame: Frame, place: Place) -> bool {
        let ty = self.place_type(frame, place);
        ty != NONE && self.typed.layouts.get(ty).size == 0
    }

    pub(super) fn rvalue(
        &mut self,
        frame: Frame,
        value: u32,
        node: u32,
    ) -> LResult<Option<Operand>> {
        let v = self.b.values[frame.values + value as usize];
        let rvalue = match v.rvalue {
            Rvalue::Borrow(Place::Projection(p)) if self.f.direct.whole(p) => self
                .copied(frame, value, &self.f.direct)
                .map_or(v.rvalue, Rvalue::Read),
            rvalue => rvalue,
        };
        Ok(match rvalue {
            Rvalue::Resumed => self.resumed_input(frame, value, node)?,
            // An assembly block is its call's callee ([`super::asm`]).
            Rvalue::Unit | Rvalue::Function(_) | Rvalue::Validate(_) | Rvalue::Asm(_) => None,
            // A wide float literal is its bits in a slot.
            Rvalue::Scalar(at)
                if let Scalar::Float(_, bits) = self.b.scalars[at as usize]
                    && super::wide_float_ty(v.ty).is_some() =>
            {
                self.f.val_slots[value as usize] = self.wide_float_slot(v.ty, bits.get());
                None
            }
            Rvalue::Scalar(at) => {
                Some(self.scalar(frame, self.b.scalars[at as usize], v.ty, node)?)
            }
            // A generic receiver's temporary is a scalar in this
            // instance: its value is read as it is.
            Rvalue::Read(Place::Temporary(t))
                if self.f.vals[t as usize].is_some()
                    && self.f.val_slots[t as usize] == NONE
                    && matches!(self.repr_at(frame, v.ty, node)?, Repr::Scalar(_)) =>
            {
                self.f.vals[t as usize]
            }
            // A zero-sized read of a static reads nothing: its storage is
            // not demanded (the reference names no global for `let x =
            // UNIT_STATIC;`, local or imported).
            Rvalue::Read(Place::Static(_))
                if matches!(self.repr_at(frame, v.ty, node)?, Repr::Zero) =>
            {
                None
            }
            // A by-value object (a source core's `FnOnce` object callee)
            // is its wide pointer: the place's address and table.
            Rvalue::Read(place)
                if matches!(self.typed.types.kind(v.ty), TyKind::Dynamic { .. }) =>
            {
                let data = self
                    .address(frame, place, node)?
                    .ok_or_else(|| self.error(frame, node, UNSUPPORTED))?;
                self.f.val_slots[value as usize] = self.wide_borrow(frame, place, data, node)?;
                None
            }
            Rvalue::Read(place) if self.holds_value(value) => {
                Some(self.read_held(frame, (v.ty, place), node)?)
            }
            Rvalue::Read(place) => {
                let at = self.place_at(frame, place, node)?;
                let home = self.home_slot(value);
                let (operand, slot) = self.read_into(frame, v.ty, at, home, node)?;
                self.f.val_slots[value as usize] = slot;
                operand
            }
            Rvalue::Aggregate { .. } | Rvalue::Call { .. }
                if let Some((variant, args)) = self.built(frame, value) =>
            {
                let operands = self.args_of(args).to_vec();
                let slot = match self.home_slot(value) {
                    NONE => self.construct(frame, v.ty, variant, &operands, node)?,
                    home => self.construct_in(frame, (v.ty, variant), &operands, home, node)?,
                };
                self.f.val_slots[value as usize] = slot;
                None
            }
            Rvalue::Repeat(operand) => {
                let slot = self.repeat(frame, v.ty, operand, self.home_slot(value), node)?;
                self.f.val_slots[value as usize] = slot;
                None
            }
            Rvalue::Constant(def) => {
                let (operand, slot) = self.constant(frame, def, v.ty, node)?;
                self.f.val_slots[value as usize] = slot;
                operand
            }
            // A concrete body's associated constants are selected
            // ([`crate::monomorphization`]).
            Rvalue::Aggregate { .. } | Rvalue::Assoc { .. } => {
                return Err(self.error(frame, node, UNSUPPORTED));
            }
            Rvalue::IsVariant { variant, place } => {
                Some(self.is_variant(frame, variant, place, node)?)
            }
            Rvalue::Len(place) => Some(self.place_len(frame, place, node)?),
            Rvalue::TextEq { place, text } => Some(self.text_eq(frame, place, text, node)?),
            Rvalue::Borrow(place) => {
                let address = match self.promoted_address(frame, place, node)? {
                    Some(address) => Some(address),
                    None => self.address(frame, place, node)?,
                };
                if !self.is_wide(v.ty) {
                    return Ok(address);
                }
                let data = address.ok_or_else(|| self.error(frame, node, UNSUPPORTED))?;
                self.f.val_slots[value as usize] =
                    match self.object_borrow(frame, (value, place), data, node)? {
                        Some(slot) => slot,
                        None => self.wide_borrow(frame, place, data, node)?,
                    };
                None
            }
            Rvalue::Text(lit) => {
                let (operand, slot) = self.text(frame, v.ty, lit, node)?;
                self.f.val_slots[value as usize] = slot;
                operand
            }
            // A region-only retyping is its operand's value; a change of
            // representation (an unsizing reborrow) is outside the
            // profile.
            Rvalue::Constrain(inner)
                if self.repr(v.ty).is_some()
                    && self.repr(v.ty)
                        == self.repr(self.b.values[frame.values + inner as usize].ty) =>
            {
                self.f.val_slots[value as usize] = self.f.val_slots[inner as usize];
                self.f.vals[inner as usize]
            }
            // A reference cast's unsizing of its operand's address.
            Rvalue::Constrain(inner) if self.is_wide(v.ty) => {
                self.wide_retype(frame, value, inner, node)?
            }
            Rvalue::Constrain(_) => {
                return Err(self.error(frame, node, UNSUPPORTED));
            }
            // An object's method reifies to its shim.
            Rvalue::Reify(item) => match self.virtual_address(frame, item, v.ty) {
                Some(address) => Some(address),
                None => Some(self.reify(frame, item, node)?),
            },
            Rvalue::Unary { .. } | Rvalue::Binary { .. } | Rvalue::Cast { .. }
                if let Some((operand, slot)) =
                    self.soft_operation(frame, (v.ty, v.rvalue), node)? =>
            {
                self.f.val_slots[value as usize] = slot;
                operand
            }
            Rvalue::Unary {
                negate,
                literal,
                operand,
            } => self.unary(frame, v.ty, negate, literal, operand, node)?,
            Rvalue::Binary { op, left, right } => {
                self.binary(frame, v.ty, op, left, right, node)?
            }
            Rvalue::Cast {
                kind: CastKind::EnumToInteger,
                value,
            } => Some(self.enum_cast(frame, v.ty, value, node)?),
            Rvalue::Cast {
                kind: CastKind::PointerToPointer,
                value: inner,
            } if self.is_wide(v.ty) => self.wide_cast(frame, value, inner, node)?,
            Rvalue::Cast {
                kind:
                    kind @ (CastKind::PointerToPointer
                    | CastKind::PointerToThin
                    | CastKind::PointerToInteger
                    | CastKind::IntegerToPointer),
                value: operand,
            } => self.pointer_cast(frame, operand, v.ty, kind, node)?,
            Rvalue::Cast {
                kind: CastKind::Unsize,
                value: inner,
            } => self.struct_unsize(frame, value, inner, node)?,
            Rvalue::Cast { kind, value } => self.cast(frame, v.ty, kind, value, node)?,
            Rvalue::Call {
                signature,
                callee,
                args,
            } => {
                self.f.call_home = self.home_slot(value);
                self.f.call_held = self.holds_value(value);
                let (mut operand, slot) = self.call(frame, signature, callee, args, node)?;
                self.f.call_home = NONE;
                self.f.call_held = false;
                if operand.is_none() && self.holds_value(value) {
                    operand = Some(self.load_held(v.ty, slot));
                }
                self.f.val_slots[value as usize] = slot;
                operand
            }
        })
    }

    /// The address of `place`; a zero-sized local gets a slot of its
    /// alignment, a zero-sized temporary a fresh one.
    fn address(&mut self, frame: Frame, place: Place, node: u32) -> LResult<Option<Operand>> {
        // A scalar temporary is stored in a slot of its own at each
        // borrow: borrows on separate paths (a guarded or-pattern's views
        // of an rvalue scrutinee) share the slot, and none dominates the
        // others.
        if let Place::Temporary(t) = place
            && let Some(operand) = self.f.vals[t as usize]
            && !self.stored_temporary(t)
        {
            let ty = self.b.values[frame.values + t as usize].ty;
            if let Repr::Scalar(native) = self.repr_at(frame, ty, node)? {
                let mut slot = self.f.val_slots[t as usize];
                if slot == NONE {
                    slot = self.slot(native);
                    self.f.val_slots[t as usize] = slot;
                }
                self.emit(Inst::Store {
                    ty: native,
                    value: operand,
                    slot,
                });
            }
        }
        let at = self.place_at(frame, place, node)?;
        Ok(Some(self.ptr(frame, at)))
    }

    /// Each sized parameter's native value enters its slot: a scalar or
    /// tag-only enum by a store, an object passed by address by a copy.
    fn prologue(&mut self, frame: Frame) -> LResult<()> {
        let c_abi = self.f.c_abi;
        let result = self.sig_repr(frame, frame.result, 0, c_abi)?.0;
        let mut param = u32::from(result.out_pointer() && !c_abi);
        for local in 0..self.f.local_slots.len() {
            let slot = self.f.local_slots[local];
            let l = self.b.locals[frame.locals + local];
            if !matches!(l.role, Role::Parameter(_)) || slot == NONE {
                continue;
            }
            // The caller passes a variadic tail's arguments, no list.
            if self.f.variadic == Some(l.role) {
                let list = self.slot_addr(slot);
                self.emit(Inst::VaStart { list });
                continue;
            }
            if self.f.omit_env && l.role == Role::Parameter(0) {
                continue;
            }
            // A generated body's environment is its frame, passed by
            // address whatever its size.
            if slot == super::generated::FRAME_SLOT {
                param += 1;
                continue;
            }
            match self.sig_param(frame, l.ty, l.source, c_abi)?.0 {
                Repr::Zero => continue,
                Repr::Scalar(ty) | Repr::Obj { abi: Some(ty), .. } => self.emit(Inst::Store {
                    ty,
                    value: Operand::Param(param),
                    slot,
                }),
                // The object is the local's.
                Repr::Obj { abi: None, .. }
                    if self.slot_param(slot) == Some(Operand::Param(param)) => {}
                Repr::Obj { abi: None, .. } => {
                    let dst = self.copy_slot(slot);
                    let obj = self.p.objs.len() as u32;
                    let layout = self.typed.layouts.get(l.ty);
                    self.p.objs.push((layout.size, layout.align));
                    self.emit(Inst::CopyObj {
                        obj,
                        src: Operand::Param(param),
                        dst,
                    });
                }
            }
            param += 1;
        }
        Ok(())
    }

    /// A return: a scalar, a tag-only enum's tag, or a copy of the value
    /// through the hidden output pointer.
    fn return_term(&mut self, frame: Frame, value: u32, node: u32) -> LResult<Term> {
        let c_abi = self.f.c_abi;
        Ok(match self.sig_repr(frame, frame.result, node, c_abi)?.0 {
            Repr::Zero => Term::ReturnVoid,
            // A C object result is returned whole from its slot.
            Repr::Obj { abi: None, .. } if c_abi => {
                let slot = self.f.val_slots[value as usize];
                Term::Return {
                    ty: Ty::Obj,
                    value: Operand::Slot(self.plain_slot(frame.result, slot)),
                }
            }
            Repr::Scalar(ty) => Term::Return {
                ty,
                value: self.operand(frame, value, node)?,
            },
            Repr::Obj { abi: Some(ty), .. } if let Some(value) = self.in_register(value) => {
                Term::Return { ty, value }
            }
            Repr::Obj { abi: Some(ty), .. } if self.late(value) => {
                let ptr = self.object_address(frame, value, node)?;
                Term::Return {
                    ty,
                    value: self.load_whole(frame.result, ty, ptr),
                }
            }
            Repr::Obj { abi: Some(ty), .. } => {
                let slot = self.f.val_slots[value as usize];
                Term::Return {
                    ty,
                    value: self.load(ty, slot),
                }
            }
            Repr::Obj { abi: None, .. }
                if self.f.val_slots[value as usize] == super::direct::RESULT_SLOT =>
            {
                Term::ReturnVoid
            }
            Repr::Obj { abi: None, .. } => {
                let slot = self.f.val_slots[value as usize];
                let src = self.copy_slot(slot);
                let layout = self.typed.layouts.get(frame.result);
                let obj = self.p.objs.len() as u32;
                self.p.objs.push((layout.size, layout.align));
                self.emit(Inst::CopyObj {
                    obj,
                    src,
                    dst: Operand::Param(0),
                });
                Term::ReturnVoid
            }
        })
    }

    /// The function's shared panic block, if a guard branched to it:
    /// the runtime abort, demanded once the body's callees are.
    pub(super) fn panic_block(&mut self) {
        if self.f.panic == NONE {
            return;
        }
        self.demand_special(crate::lowered::SYM_ABORT);
        self.start(self.f.panic);
        let call = self.call_site(Operand::Sym(crate::lowered::SYM_ABORT), 0, u32::MAX, true);
        self.emit(Inst::Call {
            dst: 0,
            ret: Ty::Void,
            call,
        });
        self.terminate(Term::Unreachable);
    }

    pub(super) fn load(&mut self, ty: Ty, slot: u32) -> Operand {
        let dst = self.temp();
        self.emit(Inst::Load { dst, ty, slot });
        Operand::Temp(dst)
    }

    /// A literal operand. A NaN other than the positive quiet one is
    /// stored as its bits in a slot and loaded as the float.
    pub(super) fn scalar(
        &mut self,
        frame: Frame,
        scalar: Scalar,
        t: TyId,
        node: u32,
    ) -> LResult<Operand> {
        Ok(match scalar {
            Scalar::Integer(bits) => {
                let width = ty::as_int(t).map_or(128, |int| int.bits(self.platform));
                let mask = if width == 128 {
                    u128::MAX
                } else {
                    (1u128 << width) - 1
                };
                self.p.int(bits.get() & mask)
            }
            Scalar::Bool(value) => Operand::Int(u32::from(value)),
            Scalar::Char(c) => Operand::Int(u32::from(c)),
            Scalar::Float(FloatTy::F32, bits) => {
                let bits = bits.get() as u32;
                if f32::from_bits(bits).is_nan() && bits != 0x7fc0_0000 {
                    let slot = self.slot(Ty::F32);
                    self.emit(Inst::Store {
                        ty: Ty::U32,
                        value: Operand::Int(bits),
                        slot,
                    });
                    self.load(Ty::F32, slot)
                } else {
                    self.p.lit(u128::from(bits), LitKind::F32)
                }
            }
            Scalar::Float(FloatTy::F64, bits) => {
                let bits = bits.get() as u64;
                if f64::from_bits(bits).is_nan() && bits != 0x7ff8_0000_0000_0000 {
                    let slot = self.slot(Ty::F64);
                    let value = self.p.int(u128::from(bits));
                    self.emit(Inst::Store {
                        ty: Ty::I64,
                        value,
                        slot,
                    });
                    self.load(Ty::F64, slot)
                } else {
                    self.p.lit(u128::from(bits), LitKind::F64)
                }
            }
            Scalar::Float(..) => return Err(self.error(frame, node, UNSUPPORTED)),
        })
    }

    /// Whether a closure body's environment receiver of type `env` is
    /// omitted: the closure captures nothing (a zero-sized capture is
    /// still passed, fork O's probes).
    pub(super) fn env_omitted(&self, env: TyId) -> bool {
        let env = match self.typed.types.kind(env) {
            TyKind::Reference { referent, .. } => referent,
            _ => env,
        };
        match self.typed.types.kind(env) {
            // A generated body's environment is its frame.
            TyKind::Closure { .. } if self.typed.types.generated(env).is_some() => false,
            TyKind::Closure { id, .. } => self.typed.closures.recs[id as usize].captures.is_empty(),
            _ => self.typed.layouts.get(env).size == 0,
        }
    }

    /// Passes call argument value `arg`: a scalar, an object's ABI
    /// scalar or its address; a zero-sized one occupies no parameter.
    pub(super) fn push_arg(
        &mut self,
        frame: Frame,
        arg: u32,
        node: u32,
        c_abi: bool,
    ) -> LResult<()> {
        let (t, operand) = self.val(frame, arg);
        // A by-value object is passed by its wide pointer's address, as
        // the object call shim takes it.
        if matches!(self.typed.types.kind(t), TyKind::Dynamic { .. }) {
            let dst = self.temp();
            self.emit(Inst::SlotAddr {
                dst,
                slot: self.f.val_slots[arg as usize],
            });
            self.p.args.push(Operand::Temp(dst));
            return Ok(());
        }
        let (repr, classes) = self.sig_param(frame, t, node, c_abi)?;
        match repr {
            Repr::Zero => {}
            Repr::Scalar(_) => {
                let operand = operand.ok_or_else(|| self.error(frame, node, UNSUPPORTED))?;
                self.p.args.push(operand);
            }
            Repr::Obj { abi, .. } => {
                let slot = self.f.val_slots[arg as usize];
                let operand = match abi {
                    Some(_) if let Some(value) = self.in_register(arg) => value,
                    Some(ty) if self.late(arg) => {
                        let ptr = self.object_address(frame, arg, node)?;
                        self.load_whole(t, ty, ptr)
                    }
                    Some(ty) => self.load(ty, slot),
                    // A C object is passed whole from its slot.
                    None if c_abi && classes != Classes::INDIRECT => {
                        Operand::Slot(self.plain_slot(t, slot))
                    }
                    None => self.argument_address(frame, t, arg, node)?,
                };
                self.p.args.push(operand);
            }
        }
        Ok(())
    }

    /// Passes a variadic tail argument under C's convention: a
    /// zero-sized one is dropped, an object's classes are the call's at
    /// its position.
    fn push_tail(&mut self, frame: Frame, arg: u32, node: u32, start: usize) -> LResult<()> {
        let t = self.val(frame, arg).0;
        // Any zero-sized value is dropped (a captureless closure too).
        if self.typed.layouts.get(t).size == 0 {
            return Ok(());
        }
        let (repr, classes) = self.sig_param(frame, t, node, true)?;
        let at = self.p.args.len();
        match repr {
            Repr::Obj { abi: None, .. } if classes != Classes::INDIRECT => {
                let tail = TailFact::Object(classes);
                self.p.tails.push(((at - start) as u32, tail));
            }
            Repr::Scalar(ty) => {
                // Elsewhere each argument has eight bytes, whatever its type.
                if self.platform == Platform::Wasm32Wasi {
                    self.p
                        .tails
                        .push(((at - start) as u32, TailFact::Scalar(ty)));
                }
                self.f.tail_scalars.push((at as u32, ty));
            }
            _ => {}
        }
        self.push_arg(frame, arg, node, true)
    }

    /// Copies each constant scalar of a variadic tail into a temporary
    /// once every argument is evaluated, as the reference passes them.
    fn copy_constant_tails(&mut self) {
        let scalars = std::mem::take(&mut self.f.tail_scalars);
        for &(at, ty) in &scalars {
            let a = self.p.args[at as usize];
            if matches!(a, Operand::Int(_) | Operand::Lit(_) | Operand::Null) {
                let dst = self.temp();
                self.emit(Inst::Copy { dst, ty, a });
                self.p.args[at as usize] = Operand::Temp(dst);
            }
        }
        self.f.tail_scalars = scalars;
        self.f.tail_scalars.clear();
    }

    /// The procedure symbol of a function item value: its definition's,
    /// or a generic item's instance.
    fn item_def(&self, frame: Frame, value: u32) -> Option<u32> {
        let ty = self.val(frame, value).0;
        self.item_sym(frame.values + value as usize, ty)
    }

    /// A callee value's type through the references a callable bound's
    /// call borrows it by, and their count.
    fn callee_referent(&self, frame: Frame, value: u32) -> (TyId, u32) {
        let mut ty = self.val(frame, value).0;
        let mut borrows = 0;
        while let TyKind::Reference { referent, .. } = self.typed.types.kind(ty) {
            ty = referent;
            borrows += 1;
        }
        (ty, borrows)
    }

    /// The procedure symbol of function item value `at` (an index of the
    /// crate's values) of type `ty`: a generic item's is the instance
    /// the value demanded.
    pub(super) fn item_sym(&self, at: usize, ty: TyId) -> Option<u32> {
        match self.typed.types.kind(ty) {
            // So is a function defining an opaque result, and a
            // non-generic library method (`Range<u8>`'s `next`).
            TyKind::FnItem { def, targs, .. }
                if targs != ty::List::EMPTY
                    || self.typed.reveals_result(def)
                    || self.typed.range_next_index(def).is_some()
                    || self.typed.slice_method_index(def).is_some()
                    || self.k.atomic_new(def) =>
            {
                let i = match self.mono.of_value.get(&(at as u32)) {
                    Some(i) => i,
                    None => self.mono.of_type.get(&ty)?,
                };
                Some(crate::lowered::SYM_INST + i)
            }
            // An imported source-core function's use is its instance,
            // as is a source client's own constructor's; a library's is
            // its provider's procedure.
            TyKind::FnItem { def, .. }
                if (self.k.imported.contains(def)
                    || (crate::monomorphization::source_client(self.k) && self.is_ctor(def)))
                    && let Some(&i) = self
                        .mono
                        .of_value
                        .get(&(at as u32))
                        .or_else(|| self.mono.of_type.get(&ty)) =>
            {
                Some(crate::lowered::SYM_INST + i)
            }
            TyKind::FnItem { def, .. } => Some(def),
            // A closure reified to a function pointer.
            TyKind::Closure { id, targs, .. }
                if targs == ty::List::EMPTY && self.closure_body[id as usize] != NONE =>
            {
                Some(crate::lowered::SYM_CLOSURE + id)
            }
            TyKind::Closure { .. } => {
                let i = self
                    .mono
                    .of_value
                    .get(&(at as u32))
                    .or_else(|| self.mono.of_type.get(&ty))?;
                Some(crate::lowered::SYM_INST + i)
            }
            _ => None,
        }
    }

    /// A function item's address: the item is demanded.
    pub(super) fn reify(&mut self, frame: Frame, item: u32, node: u32) -> LResult<Operand> {
        let sym = self.reify_sym(frame, item, node)?;
        Ok(self.procedure_address(sym))
    }

    /// `target`, or its address if the procedure that has its name has
    /// another signature: the call then states its own.
    fn callee_of_signature(&mut self, target: Callee) -> Callee {
        match target {
            Callee::Item(def) if self.clashing.contains_key(&def) => {
                Callee::Pointer(self.procedure_address(def))
            }
            _ => target,
        }
    }

    fn procedure_address(&mut self, sym: u32) -> Operand {
        let dst = self.temp();
        self.emit(Inst::Addr { dst, sym });
        Operand::Temp(dst)
    }

    /// The procedure a function item value `item` reifies to, demanded:
    /// its address's symbol ([`Lower::reify`]; an assembly `sym`
    /// operand's).
    pub(super) fn reify_sym(&mut self, frame: Frame, item: u32, node: u32) -> LResult<u32> {
        // A raw memory lowering intrinsic's address is its procedure's.
        let ty = self.val(frame, item).0;
        if let Some(sym) = self.pa28_sym(ty) {
            return Ok(sym);
        }
        let Some(def) = self.item_def(frame, item) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        // A whole graph's tracked procedure is reified through its
        // shim.
        if let Some(shim) = self.reified_shim(def, ty) {
            return Ok(shim);
        }
        self.reify_tracked(frame, def)?;
        // A C-ABI item's signature is in the C profile.
        if let TyKind::FnItem { sig, .. } = self.typed.types.kind(ty)
            && let TyKind::Function { c_abi, .. } = self.typed.types.kind(sig)
            && c_abi.is_c()
        {
            self.c_signature(sig)
                .map_err(|message| self.error(frame, node, message))?;
        }
        self.demand_body(frame, def, node)?;
        Ok(def)
    }

    pub(super) fn demand_body(&mut self, frame: Frame, def: u32, node: u32) -> LResult<()> {
        // An intrinsic is queued once it is made.
        if crate::lowered::is_intrinsic(def) {
            return Ok(());
        }
        if crate::lowered::is_instance(def) || crate::lowered::is_closure(def) {
            self.demand_proc(def);
            return Ok(());
        }
        if self.body_of.get(def as usize).is_none_or(|&at| at == NONE)
            && !self.is_ctor(def)
            && !self.k.foreign.contains_key(&def)
            && !self.k.imported.contains(def)
        {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        // A foreign declaration takes its linker name here.
        if self.k.foreign.contains_key(&def) {
            self.link_foreign_fn(def)?
                .map_err(|message| self.error(frame, node, message))?;
        }
        self.demand_proc(def);
        Ok(())
    }

    pub(super) fn call_site(
        &mut self,
        callee: Operand,
        count: u32,
        sig: u32,
        noreturn: bool,
    ) -> u32 {
        let (callee, sig) = match callee {
            Operand::Sym(sym) if let Some(params) = self.clashing_runtime(sym) => {
                let sig = self.p.types.len() as u32;
                self.p.types.extend(params);
                (self.procedure_address(sym), sig)
            }
            _ => (callee, sig),
        };
        let call = self.p.calls.len() as u32;
        self.p.calls.push(CallSite {
            callee,
            args: self.p.args.len() as u32 - count,
            count,
            sig,
            noreturn,
        });
        call
    }

    /// A call: direct for a function item callee (demanded here), else
    /// through the pointer with its signature. Zero-sized arguments
    /// occupy no parameter; an aggregate result's fresh slot is addressed
    /// first, as the hidden output pointer, and aggregate arguments pass
    /// the address of their evaluated values.
    fn call(
        &mut self,
        frame: Frame,
        signature: TyId,
        callee: u32,
        args: u32,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        // An inline assembly block's call is its template's invocation.
        if let Rvalue::Asm(record) = self.b.values[frame.values + callee as usize].rvalue {
            return self.asm_call(frame, (signature, record), args, node);
        }
        let TyKind::Function {
            params,
            result,
            c_abi: conv,
            ..
        } = self.typed.types.kind(signature)
        else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let c_abi = conv.is_c();
        // A C-ABI signature is in the C profile.
        if c_abi {
            self.c_signature(signature)
                .map_err(|message| self.error(frame, node, message))?;
        }
        // A function item callee has no operand; a pointer callee was
        // evaluated before the arguments. A callable bound's call
        // borrows its callee: the item or pointer behind the references.
        let (callee_ty, borrows) = self.callee_referent(frame, callee);
        // A direct volatile access is inline, as is a declared
        // intrinsic's kernel and core's drop glue.
        if let Some(lowered) = self.drop_glue_call(frame, callee, args, node)? {
            return Ok(lowered);
        }
        if let Some(lowered) = self.copy_clone_call(frame, (callee, result), args, node)? {
            return Ok(lowered);
        }
        if let Some(lowered) = self.inline_ptr_call(frame, callee_ty, args, node)? {
            return Ok(lowered);
        }
        if let Some(lowered) =
            self.declared_intrinsic_call(frame, (callee, callee_ty, result), args, node)?
        {
            return Ok(lowered);
        }
        if let Some(lowered) = self.spin_hint_call(frame, (callee_ty, result), args, node)? {
            return Ok(lowered);
        }
        if let Some(lowered) = self.library_vector_call((frame, node), callee_ty, args, result)? {
            return Ok(lowered);
        }
        // A value of a type with its own callable impl calls the impl's
        // member, its arguments passed as one tuple (rust-call).
        let own_impl = self
            .mono
            .impl_calls
            .get(&(frame.values as u32 + callee))
            .copied();
        // A closure's call is direct, its environment receiver first.
        let adapter = self
            .mono
            .of_value
            .get(&(frame.values as u32 + callee))
            .filter(|&i| self.mono.adapters.contains_key(i))
            .map(|&i| crate::lowered::SYM_INST + i);
        let closure = match self.typed.types.kind(callee_ty) {
            // (An async closure called through an ordinary callable bound
            // too: its own body gives another future.)
            _ if own_impl.is_some() => None,
            _ if adapter.is_some() => adapter,
            TyKind::Closure { id, targs, .. }
                if targs == ty::List::EMPTY && self.closure_body[id as usize] != NONE =>
            {
                Some(crate::lowered::SYM_CLOSURE + id)
            }
            // A generic closure's call names its instance.
            TyKind::Closure { .. } => {
                let i = self.mono.of_value.get(&(frame.values as u32 + callee));
                let i = i.or_else(|| self.mono.of_type.get(&callee_ty));
                Some(
                    crate::lowered::SYM_INST
                        + *i.ok_or_else(|| self.error(frame, node, UNSUPPORTED))?,
                )
            }
            _ => None,
        };
        // A callable object's call goes through its shim.
        let object = self
            .object_callable_kind(callee_ty)
            .map(|kind| self.callable_virtual(callee_ty, borrows, (signature, kind)));
        let shim = closure
            .or(object)
            .or_else(|| self.virtual_callee(frame, callee, signature));
        let intrinsic = shim.or_else(|| self.pa28_sym(callee_ty));
        let item = || self.item_sym(frame.values + callee as usize, callee_ty);
        let target = match own_impl.map(|(sym, _)| sym).or(intrinsic).or_else(item) {
            Some(def) => Callee::Item(def),
            None => {
                let mut pointer = self.operand(frame, callee, node)?;
                for _ in 0..borrows {
                    let dst = self.temp();
                    self.emit(Inst::LoadPtr {
                        dst,
                        ty: Ty::Ptr,
                        ptr: pointer,
                    });
                    pointer = Operand::Temp(dst);
                }
                Callee::Pointer(pointer)
            }
        };
        let boundary = self.sig_repr(frame, result, node, c_abi)?;
        let result_repr = boundary.0;
        // A C object result is the call's whole object.
        let ret_obj = Self::obj_abi(boundary).filter(|_| c_abi);
        let out_pointer = result_repr.out_pointer() && !c_abi;
        let held = std::mem::take(&mut self.f.call_held)
            && !c_abi
            && matches!(result_repr, Repr::Obj { abi: Some(_), .. });
        let out = match result_repr {
            Repr::Obj { .. } if held => NONE,
            Repr::Obj { size, align, .. } => self.call_slot(size, align),
            _ => NONE,
        };
        let count = self.b.args[args as usize] as usize;
        let start = self.p.args.len();
        // A call that may unwind runs in its handler region.
        self.eh_begin();
        if out_pointer {
            let address = self.slot_addr(out);
            self.p.args.push(address);
        }
        let receiver = self.f.val_slots[callee as usize];
        if object.is_some() && receiver != NONE {
            // A callable object's shim reads the object reference
            // through its address, whichever way it is reached.
            let address = self.slot_addr(receiver);
            self.p.args.push(address);
        } else if adapter.is_some()
            || closure.is_some() && !self.env_omitted(callee_ty)
            || object.is_some()
            || own_impl.is_some()
        {
            self.push_arg(frame, callee, node, false)?;
        }
        let count = match own_impl {
            Some((_, tuple)) => self.push_tuple(frame, tuple, args, node).map(|()| 0)?,
            None => count,
        };
        // A variadic call's tail follows its fixed parameters.
        let fixed = match conv.is_variadic() {
            true => self.typed.types.list(params).len(),
            false => count,
        };
        let tails = self.p.tails.len() as u32;
        for at in 0..count {
            let arg = self.b.args[args as usize + 1 + at];
            if at >= fixed {
                self.push_tail(frame, arg, node, start)?;
            } else {
                self.push_arg(frame, arg, node, c_abi)?;
            }
        }
        if count > fixed {
            self.copy_constant_tails();
        }
        // A tracked callee's caller location follows its arguments.
        if let Callee::Item(def) = target
            && self.tracks(def)
        {
            let location = match self.callable_member(frame, callee, node) {
                Some(member) => self.definition_location(member)?,
                None => self.location_operand(frame, node)?,
            };
            self.p.args.push(location);
        }
        let passed = (self.p.args.len() - start) as u32;
        let ret = if ret_obj.is_some() {
            Some(Ty::Obj)
        } else if out_pointer {
            None
        } else {
            result_repr.abi()
        };
        let noreturn = result == ty::NEVER;
        let objs = self.p.abi_objs.len() as u32;
        if let Callee::Item(def) = target
            && (shim.is_none() || closure.is_some())
        {
            self.demand_body(frame, def, node)?;
        }
        let (callee, sig) = match self.callee_of_signature(target) {
            Callee::Item(def) => (Operand::Sym(def), u32::MAX),
            Callee::Pointer(pointer) => {
                let sig = self.p.types.len() as u32;
                if out_pointer {
                    self.push_result_place();
                }
                let typed = self.typed;
                for &param in typed.types.list(params) {
                    let boundary = self.sig_param(frame, param, node, c_abi)?;
                    self.push_param(boundary, c_abi);
                }
                (pointer, sig)
            }
        };
        let fixed = if sig == u32::MAX {
            passed
        } else {
            self.p.types.len() as u32 - sig
        };
        let call = self.call_site(callee, passed, sig, noreturn && sig != u32::MAX);
        let variadic = conv.is_variadic();
        if ret_obj.is_some() || self.p.abi_objs.len() as u32 > objs || variadic {
            let tails = (tails, self.p.tails.len() as u32);
            let abi = crate::lowered::CallAbi {
                ret: ret_obj,
                objs,
                variadic,
                fixed,
                tails,
            };
            self.p.call_abis.push((call, abi));
        }
        if let Some(obj) = ret_obj {
            let dst = self.f.c_objs;
            self.f.c_objs += 1;
            self.emit(Inst::Call {
                dst,
                ret: Ty::Obj,
                call,
            });
            let at = self.copy_slot(out);
            let desc = self.p.objs.len() as u32;
            self.p.objs.push((obj.size, obj.align));
            self.emit(Inst::CopyObj {
                obj: desc,
                src: Operand::Obj(dst),
                dst: at,
            });
            return Ok((None, out));
        }
        let ret = ret.unwrap_or(Ty::Void);
        let dst = if ret == Ty::Void { 0 } else { self.temp() };
        self.emit(Inst::Call { dst, ret, call });
        if let Repr::Obj { abi: Some(ty), .. } = result_repr
            && !held
        {
            self.emit(Inst::Store {
                ty,
                value: Operand::Temp(dst),
                slot: out,
            });
            return Ok((None, out));
        }
        Ok(((ret != Ty::Void).then_some(Operand::Temp(dst)), out))
    }
}
