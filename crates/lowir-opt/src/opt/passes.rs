use super::function_ir_h::*;
use super::ir_symbol_model_h::{GSM_READONLY, LLM_C, SBM_INTERNAL, SBM_STRONG};
use super::lowir_instruction_h::{BlockId, InstId, Instruction, SlotId, SymbolId, Value, kNoId};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::{
    DataItem, FunctionBody, Global, Parameter, Program, Signature, SymbolKind,
};
use super::lowir_types_h::Type;
use super::optimizer_h::OptimizerStats;
use crate::compat::nullable_owned::NullableOwned;
use crate::compat::{BadAlloc, vector};
use std::cell::Cell;

/// One canonical nonzero-sized static per named C++ pass. Rust function
/// addresses need not be unique or stable across codegen units, whereas a
/// static object's identity is stable. The descriptor allocates no heap state;
/// its nullable reference has the source function pointer's one-word layout.
pub struct PassFunction {
    pub run: fn(&mut FunctionContext<'_>) -> Result<bool, BadAlloc>,
}
pub type Pass = &'static PassFunction;

// C++ compares nullable function pointers, including nullptr == nullptr.
fn same_pass(a: Option<Pass>, b: Option<Pass>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => std::ptr::eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Settled {
    pub pass: Option<Pass>,
    pub version: u32,
    pub reported: bool,
}

/// Safe body accessor trait for pass records borrowing a `FunctionContext`.
pub trait HeldBody {
    fn body(&self) -> &FunctionBody;
    fn body_mut(&mut self) -> &mut FunctionBody;
}

/// Safe exclusive wrapper over `FunctionContext` exposing scoped body and CFG
/// projections without giving out raw context mutability.
#[repr(transparent)]
pub(super) struct HeldFunction<'p, 'ctx> {
    context: &'p mut FunctionContext<'ctx>,
}

impl<'p, 'ctx> HeldFunction<'p, 'ctx> {
    #[inline(always)]
    pub(super) fn new(context: &'p mut FunctionContext<'ctx>) -> Self {
        Self { context }
    }

    #[inline(always)]
    pub(super) fn lent_body(&self) -> &FunctionBody {
        &self.context.body
    }

    #[inline(always)]
    pub(super) fn lent_body_mut(&mut self) -> &mut FunctionBody {
        &mut self.context.body
    }

    #[inline(always)]
    pub(super) fn context(&self) -> &FunctionContext<'ctx> {
        self.context
    }

    #[inline(always)]
    pub(super) fn body_with_block_map(&mut self) -> (&mut FunctionBody, &[BlockId]) {
        (&mut self.context.body, &self.context.block_of)
    }

    #[inline(always)]
    pub(super) fn body_with_cfg(&mut self) -> (&mut FunctionBody, &Cfg) {
        (&mut self.context.body, &self.context.cfg)
    }

    #[inline(always)]
    pub(super) fn body_with_block_map_mut(&mut self) -> (&FunctionBody, &mut Vec<BlockId>) {
        (&self.context.body, &mut self.context.block_of)
    }

    #[inline(always)]
    pub(super) fn block_map_mut(&mut self) -> &mut [BlockId] {
        &mut self.context.block_of
    }

    #[inline(always)]
    pub(super) fn stats_mut(&mut self) -> &mut OptimizerStats {
        self.context.stats
    }

    #[inline(always)]
    pub(super) fn ensure_cfg(&mut self) -> Result<(), BadAlloc> {
        self.context.ensure_cfg().map(|_| ())
    }

    #[inline(always)]
    pub(super) fn edit_c_function(
        &mut self,
        name: &[u8],
    ) -> Result<(SymbolId, Option<UnresolvedCFunction<'_>>), BadAlloc> {
        self.context.edit_c_function(name)
    }

    #[inline(always)]
    pub(super) fn restore_definition_order(&mut self) -> Result<bool, BadAlloc> {
        restore_definition_order(self.context)
    }

    #[inline(always)]
    pub(super) fn invalidate_cfg(&mut self) {
        self.context.invalidate_cfg();
    }

    #[inline(always)]
    pub(super) fn invalidate_block_of(&mut self) {
        self.context.invalidate_block_of();
    }

    #[inline(always)]
    pub(super) fn entry_block_of(
        &mut self,
        pass: Option<Pass>,
        fresh: bool,
    ) -> Result<(), BadAlloc> {
        self.context.entry_block_of(pass, fresh).map(|_| ())
    }

    #[inline(always)]
    pub(super) fn ensure_cfg_light(&mut self) -> Result<(), BadAlloc> {
        self.context.ensure_cfg_light().map(|_| ())
    }

    #[inline(always)]
    pub(super) fn reborrow(&mut self) -> HeldFunction<'_, 'ctx> {
        HeldFunction::new(self.context)
    }

    #[inline(always)]
    pub(super) fn entry_uses(&mut self, pass: Option<Pass>, fresh: bool) -> Result<(), BadAlloc> {
        self.context.entry_uses(pass, fresh).map(|_| ())
    }

    #[inline(always)]
    pub(super) fn invalidate_uses(&mut self) {
        self.context.invalidate_uses();
    }

    #[inline(always)]
    pub(super) fn unsign_tested_division(
        &mut self,
        block: BlockId,
        inst: &mut super::lowir_instruction_h::Instruction,
    ) -> Result<bool, BadAlloc> {
        super::integer_patterns_h::unsign_tested_division(self.context, block, inst)
    }

    #[inline(always)]
    pub(super) fn rpo(&self) -> &[BlockId] {
        &self.context.cfg.rpo
    }
}

impl HeldBody for HeldFunction<'_, '_> {
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        &self.context.body
    }

    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        &mut self.context.body
    }
}

/// A pass that borrows its body through the live context without keeping a
/// second body identity. Both projections keep the pass borrowed.
pub(super) trait ContextBody<'ctx> {
    fn context(&self) -> &FunctionContext<'ctx>;
    fn context_mut(&mut self) -> &mut FunctionContext<'ctx>;

    #[inline(always)]
    fn body<'borrow>(&'borrow self) -> &'borrow FunctionBody
    where
        'ctx: 'borrow,
    {
        &self.context().body
    }

    #[inline(always)]
    fn body_mut<'borrow>(&'borrow mut self) -> &'borrow mut FunctionBody
    where
        'ctx: 'borrow,
    {
        &mut self.context_mut().body
    }
}

/// The program operations used when a pass emits an internal readonly global.
/// The held program can own the context's active function body. This view
/// never lends or replaces that body, nor gives out the program itself.
pub(super) struct GlobalDataEdit<'a>(&'a mut Program);

impl<'a> GlobalDataEdit<'a> {
    pub(super) fn new(program: &'a mut Program) -> Self {
        Self(program)
    }

    /// Fails while an earlier function can still change what this visit
    /// would find in the tables all functions share.
    pub(super) fn in_turn(&self) -> Result<(), BadAlloc> {
        if self.0.waits_for_turn() {
            Err(BadAlloc)
        } else {
            Ok(())
        }
    }

    pub(super) fn intern(&mut self, spelling: &[u8]) -> Result<NameId, BadAlloc> {
        self.0.intern_name(spelling)
    }

    pub(super) fn find_symbol(&self, name: NameId) -> SymbolId {
        self.0.find_symbol(name)
    }

    pub(super) fn symbol_for(&mut self, name: NameId) -> Result<SymbolId, BadAlloc> {
        self.0.symbol_for(name)
    }

    pub(super) fn data_len(&self) -> usize {
        self.0.data_items.len()
    }

    pub(super) fn push_data(&mut self, item: DataItem) -> Result<(), BadAlloc> {
        self.0.data_items.add(item)
    }

    pub(super) fn publish(&mut self, symbol: SymbolId, global: &Global) -> Result<(), BadAlloc> {
        let program = &mut *self.0;
        program.declare_global(symbol, SymbolKind::GlobalDefinition, global)?;
        program.symbols[symbol as usize].metadata.facts.binding = SBM_INTERNAL;
        program.symbols[symbol as usize].metadata.facts.storage = GSM_READONLY;
        Ok(())
    }
}

/// Own the only declaration edit after querying an unresolved C symbol.
pub(super) struct UnresolvedCFunction<'a> {
    program: &'a mut Program,
    body: &'a FunctionBody,
    symbol: SymbolId,
    name: NameId,
}

impl UnresolvedCFunction<'_> {
    pub(super) fn parameter_len(&self) -> usize {
        self.program.parameters.len()
    }

    pub(super) fn body(&self) -> &FunctionBody {
        self.body
    }

    pub(super) fn push_parameter(&mut self, param: Parameter) -> Result<(), BadAlloc> {
        self.program.parameters.add(param)
    }

    pub(super) fn publish(self, signature: &Signature) -> Result<SymbolId, BadAlloc> {
        let program = self.program;
        let signature = program.add_signature(signature)?;
        program.declare_function(self.symbol, SymbolKind::FunctionDeclaration, signature)?;
        let metadata = &mut program.symbols[self.symbol as usize].metadata;
        metadata.facts.binding = SBM_STRONG;
        metadata.facts.linkage = LLM_C;
        metadata.object = self.name;
        Ok(self.symbol)
    }
}

/// Inline `FunctionBody` wrapper at offset 0 of `FunctionContext` implementing
/// `Deref`/`DerefMut<Target = FunctionBody>` so `&*context.body` and
/// `context.body.field` compile identically to `&mut FunctionBody` with zero
/// pointer indirection.
#[repr(transparent)]
#[derive(Default)]
pub struct InlineBody(pub FunctionBody);

impl std::ops::Deref for InlineBody {
    type Target = FunctionBody;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for InlineBody {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// Exclusive per-function optimization context owning `body` inline at offset 0
/// (eliminating the extra pointer indirection across every pass) while safely
/// borrowing `program`, `stats`, and optional pass-driver side tables.
pub struct FunctionContext<'a> {
    pub body: InlineBody,
    program: &'a mut Program,
    pub symbol: SymbolId,
    pub stats: &'a mut OptimizerStats,
    pub level: i32,
    pub costs: super::target_model_h::OptimizationModel,
    bit_tables: Option<&'a mut super::bit_recurrences_h::BitTablePool>,
    return_table_names: Option<&'a mut u32>,
    pub split_integer_reductions: bool,
    pub verify: bool,
    verify_dump: Option<&'a [u8]>,
    pub cfg: Cfg,
    pub cfg_valid: bool,
    pub cfg_light: bool,
    pub eh_read: Cell<u32>,
    pub eh_found: Cell<bool>,
    nounwind: Option<&'a mut Vec<u8>>,
    unwritten: Option<&'a mut Vec<u8>>,
    sealed: Option<&'a Vec<u8>>,
    pub version: u32,
    pub settled: Vec<Settled>,
    pub kept_body: Option<Pass>,
    pub running: Option<Pass>,
    pub ordered_version: u32,
    /// Selects formed something that simplifying values folds.
    pub selects_fold: bool,
    pub float_selects: bool,
    pub conditional_float_fields_from: SlotId,
    pub passed: Vec<u32>,
    pub passed_stamp: u32,
    pub uses: Vec<u32>,
    pub block_of: Vec<BlockId>,
    pub block_of_version: u32,
    pub uses_version: u32,
    pub block_of_size: usize,
    pub uses_size: usize,
    pub left_ordered: bool,
    /// The last dead code removal took nothing that memory forwarding reads.
    pub dead_values_only: bool,
}

/// The original loop trial's program and statistics. The only demand it lends
/// is CFG construction for another, separately borrowed body.
pub(super) struct LoopTrial<'a> {
    program: &'a mut Program,
    symbol: SymbolId,
    stats: &'a mut OptimizerStats,
    level: i32,
}

/// RAII wrapper that moves a caller's `FunctionBody` inline into a
/// `FunctionContext` (offset 0, zero pointer indirection) and moves it back
/// into the caller's slot before the `FunctionContext` drops its scratch tables.
pub struct BorrowedBodyContext<'a> {
    pub context: FunctionContext<'a>,
    target: &'a mut FunctionBody,
}

impl<'a> BorrowedBodyContext<'a> {
    #[inline(always)]
    pub fn new(
        p: &'a mut Program,
        s: SymbolId,
        b: &'a mut FunctionBody,
        st: &'a mut OptimizerStats,
        l: i32,
    ) -> Self {
        let taken = std::mem::take(b);
        Self {
            context: FunctionContext::new_with_body(p, s, taken, st, l),
            target: b,
        }
    }
}

impl Drop for BorrowedBodyContext<'_> {
    #[inline(always)]
    fn drop(&mut self) {
        *self.target = std::mem::take(&mut self.context.body.0);
    }
}

impl<'a> std::ops::Deref for BorrowedBodyContext<'a> {
    type Target = FunctionContext<'a>;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.context
    }
}

impl<'a> std::ops::DerefMut for BorrowedBodyContext<'a> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.context
    }
}

/// Closure-free RAII context that detaches `program.functions[detail].body`,
/// places the `FunctionBody` inline at offset 0 of `FunctionContext`, and
/// restores the body to `program` on drop before `FunctionContext` drops its
/// scratch tables. Keeps callers as single top-level symbols with no closure
/// outlines.
pub struct DetachedContext<'a> {
    pub context: FunctionContext<'a>,
    detail: usize,
    owner: NullableOwned<FunctionBody>,
}

impl<'a> DetachedContext<'a> {
    #[inline(always)]
    pub fn new(
        program: &'a mut Program,
        symbol: SymbolId,
        stats: &'a mut OptimizerStats,
        level: i32,
    ) -> Self {
        let detail = program.symbols[symbol as usize].detail as usize;
        let mut owner = std::mem::take(&mut program.functions[detail].body);
        let body = std::mem::take(owner.get_mut().expect("missing function body"));
        Self {
            context: FunctionContext::new_with_body(program, symbol, body, stats, level),
            detail,
            owner,
        }
    }
}

impl Drop for DetachedContext<'_> {
    #[inline(always)]
    fn drop(&mut self) {
        if let Some(slot) = self.owner.get_mut() {
            *slot = std::mem::take(&mut self.context.body.0);
        }
        self.context.program.functions[self.detail].body = std::mem::take(&mut self.owner);
    }
}

impl<'a> std::ops::Deref for DetachedContext<'a> {
    type Target = FunctionContext<'a>;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.context
    }
}

impl<'a> std::ops::DerefMut for DetachedContext<'a> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.context
    }
}

pub(super) struct LoopTrialBody<'a>(BorrowedBodyContext<'a>);

/// The outer pass invalidates these scalars before destroying the trial.
pub(super) struct LoopVersions<'a> {
    block_of: &'a mut u32,
    uses: &'a mut u32,
}

impl LoopVersions<'_> {
    pub(super) fn invalidate(&mut self) {
        *self.block_of = u32::MAX;
        *self.uses = u32::MAX;
    }
}

impl LoopTrial<'_> {
    pub(super) fn for_body<'b>(&'b mut self, body: &'b mut FunctionBody) -> LoopTrialBody<'b> {
        LoopTrialBody(BorrowedBodyContext::new(
            self.program,
            self.symbol,
            body,
            self.stats,
            self.level,
        ))
    }
}

impl LoopTrialBody<'_> {
    pub(super) fn cfg_and_body(&mut self) -> Result<(&Cfg, &mut FunctionBody), BadAlloc> {
        let (cfg, body) = self.0.context.ensure_cfg_and_body()?;
        Ok((cfg, body))
    }
}

/// Temporarily take the owned body of `symbol` out of `program` so the caller
/// can borrow `program` and `body` disjointly and safely, unconditionally
/// restoring the body on exit or unwind in exact drop order.
#[inline(always)]
pub fn with_function_body<R>(
    program: &mut Program,
    symbol: SymbolId,
    f: impl FnOnce(&mut Program, &mut FunctionBody) -> R,
) -> R {
    let detail = program.symbols[symbol as usize].detail as usize;
    struct RestoreBody<'p> {
        program: &'p mut Program,
        detail: usize,
        owner: NullableOwned<FunctionBody>,
    }
    impl Drop for RestoreBody<'_> {
        #[inline(always)]
        fn drop(&mut self) {
            self.program.functions[self.detail].body = std::mem::take(&mut self.owner);
        }
    }
    let owner = std::mem::take(&mut program.functions[detail].body);
    let mut guard = RestoreBody {
        program,
        detail,
        owner,
    };
    let body = guard.owner.get_mut().expect("missing function body");
    f(guard.program, body)
}

/// Convenience wrapper for callers that do not attach extra side-table borrows
/// to the `FunctionContext`.
#[inline(always)]
pub fn with_function_context<R>(
    program: &mut Program,
    symbol: SymbolId,
    stats: &mut OptimizerStats,
    level: i32,
    f: impl FnOnce(&mut FunctionContext<'_>) -> R,
) -> R {
    with_function_body(program, symbol, |program, body| {
        let mut context = BorrowedBodyContext::new(program, symbol, body, stats, level);
        f(&mut context)
    })
}

impl<'a> FunctionContext<'a> {
    /// Insert a value and update block ownership before advancing the cursor.
    pub(super) fn emit_after(
        &mut self,
        block: BlockId,
        at: &mut InstId,
        inst: Instruction,
        r#type: Type,
    ) -> Result<Value, BadAlloc> {
        let body_ref = &mut *self.body;
        {
            let called = append_instruction(&mut *body_ref, inst);
            let id = crate::compat::cpp_try!(called);
            let result = crate::compat::cpp_try!(append_temp(&mut *body_ref, r#type, id));
            (&mut body_ref.instructions)[id as usize].result = result;
            insert_after(&mut *body_ref, block, *at, id);
            crate::compat::cpp_try!(vector::resize(
                &mut self.block_of,
                body_ref.instructions.len(),
                kNoId,
            ));
            self.block_of[id as usize] = block;
            *at = id;
            Ok(Value::temp((&body_ref.instructions)[id as usize].result))
        }
    }

    pub fn new_with_body(
        p: &'a mut Program,
        s: SymbolId,
        b: FunctionBody,
        st: &'a mut OptimizerStats,
        l: i32,
    ) -> Self {
        let costs = super::target_model_h::optimization_model(p.target);
        Self {
            body: InlineBody(b),
            program: p,
            symbol: s,
            stats: st,
            level: l,
            costs,
            bit_tables: None,
            return_table_names: None,
            split_integer_reductions: false,
            verify: false,
            verify_dump: None,
            cfg: Cfg::default(),
            cfg_valid: false,
            cfg_light: false,
            eh_read: Cell::new(0),
            eh_found: Cell::new(false),
            nounwind: None,
            unwritten: None,
            sealed: None,
            version: 0,
            settled: Vec::new(),
            kept_body: None,
            running: None,
            ordered_version: u32::MAX,
            selects_fold: false,
            float_selects: false,
            conditional_float_fields_from: kNoId,
            passed: Vec::new(),
            passed_stamp: 0,
            uses: Vec::new(),
            block_of: Vec::new(),
            block_of_version: u32::MAX,
            uses_version: u32::MAX,
            block_of_size: 0,
            uses_size: 0,
            left_ordered: false,
            dead_values_only: false,
        }
    }

    #[inline(always)]
    pub fn program(&self) -> &Program {
        self.program
    }

    #[inline(always)]
    pub fn program_mut(&mut self) -> &mut Program {
        self.program
    }

    #[inline(always)]
    pub fn program_and_body_mut(&mut self) -> (&mut Program, &mut FunctionBody) {
        (self.program, &mut self.body)
    }

    #[inline(always)]
    pub fn compact_body(&mut self) -> Result<(), BadAlloc> {
        compact_body(self.program.debug.get_mut(), self.symbol, &mut self.body)
    }

    /// Copy an existing C declaration's identity, or lend its unresolved
    /// slot and the body used to construct the declaration types.
    fn edit_c_function(
        &mut self,
        spelling: &[u8],
    ) -> Result<(SymbolId, Option<UnresolvedCFunction<'_>>), BadAlloc> {
        let program = &mut *self.program;
        let name = program.intern_name(spelling)?;
        let symbol = program.symbol_for(name)?;
        let known = &program.symbols[symbol as usize];
        if known.kind != SymbolKind::Unresolved {
            let id = if known.kind == SymbolKind::FunctionDeclaration
                && known.metadata.facts.linkage == LLM_C
            {
                symbol
            } else {
                kNoId
            };
            return Ok((id, None));
        }
        Ok((
            symbol,
            Some(UnresolvedCFunction {
                program,
                body: &self.body,
                symbol,
                name,
            }),
        ))
    }

    pub(super) fn edit_global_data(&mut self) -> GlobalDataEdit<'_> {
        GlobalDataEdit::new(self.program)
    }

    /// The name counter and global tables are independent owners. Returning
    /// them together preserves the table builder's collision/advance order.
    pub(super) fn edit_return_table_data(&mut self) -> (&mut u32, GlobalDataEdit<'_>) {
        let ordinal = self
            .return_table_names
            .as_deref_mut()
            .expect("return-table name counter");
        (ordinal, GlobalDataEdit::new(self.program))
    }

    pub(super) fn edit_global_data_and_stats(
        &mut self,
    ) -> (GlobalDataEdit<'_>, &mut OptimizerStats) {
        (GlobalDataEdit::new(self.program), self.stats)
    }

    pub(super) fn run_bit_recurrences(&mut self) -> Result<bool, BadAlloc> {
        let Some(pool) = self.bit_tables.take() else {
            return Ok(false);
        };
        let result = super::bit_recurrences_cpp::run_with_pool(self, pool);
        self.bit_tables = Some(pool);
        result
    }

    pub fn ensure_cfg(&mut self) -> Result<&mut Cfg, BadAlloc> {
        if !self.cfg_valid {
            if self.cfg_light {
                complete_cfg(&mut self.cfg)?;
            } else {
                let no_eh = self.no_eh();
                super::function_ir_cpp::build_cfg_with_no_eh(
                    self.program,
                    &self.body,
                    &mut self.cfg,
                    no_eh,
                )?;
            }
            self.cfg_valid = true;
            self.cfg_light = false;
        }
        Ok(&mut self.cfg)
    }

    pub fn ensure_cfg_light(&mut self) -> Result<&mut Cfg, BadAlloc> {
        if !self.cfg_valid && !self.cfg_light {
            let no_eh = self.no_eh();
            super::function_ir_cpp::build_cfg_light_with_no_eh(
                self.program,
                &self.body,
                &mut self.cfg,
                no_eh,
            )?;
            self.cfg_light = true;
        }
        Ok(&mut self.cfg)
    }

    // Threading a single join can require a fresh dominance tree. Limit
    // repeated walks of very large graphs, where even a few such edits
    // can cost more than the rest of the scalar optimizations.
    pub(super) fn large_scalar_graph(&self) -> bool {
        self.body.layout.len() > 1024
    }

    pub fn no_eh(&self) -> bool {
        // Only scalar scan state is mutated; every appended instruction is
        // inspected at most once.
        let body = &self.body;
        if body.instructions.len() < self.eh_read.get() as usize {
            self.eh_read.set(0);
            self.eh_found.set(false);
        }
        while !self.eh_found.get() && (self.eh_read.get() as usize) < body.instructions.len() {
            self.eh_found.set(is_eh_instruction(
                body.instructions[self.eh_read.get() as usize].op,
            ));
            self.eh_read.set(self.eh_read.get() + 1);
        }
        !self.eh_found.get()
    }

    pub fn ensure_dom(&mut self) -> Result<&DomChildren, BadAlloc> {
        Ok(&self.ensure_cfg()?.tree)
    }

    pub fn invalidate_cfg(&mut self) {
        self.cfg_light = false;
        self.cfg_valid = false;
    }

    fn has_block_map(&self) -> bool {
        self.block_of_version == self.version && self.block_of_size == self.body.instructions.len()
    }

    fn has_use_counts(&self) -> bool {
        self.uses_version == self.version && self.uses_size == self.body.temps.len()
    }

    pub(super) fn entry_uses_and_blocks(
        &mut self,
        this_pass: Option<Pass>,
        fresh: bool,
    ) -> Result<(), BadAlloc> {
        let share = fresh && same_pass(self.running, this_pass);
        if share && (self.has_use_counts() || self.has_block_map()) {
            self.entry_uses(this_pass, fresh)?;
            self.entry_block_of(this_pass, fresh)?;
        } else {
            super::function_ir_cpp::count_uses_and_map(
                &self.body,
                &mut self.uses,
                &mut self.block_of,
            )?;
            let version = if share { self.version } else { u32::MAX };
            self.uses_version = version;
            self.block_of_version = version;
            self.uses_size = self.body.temps.len();
            self.block_of_size = self.body.instructions.len();
        }
        Ok(())
    }

    pub fn entry_block_of(
        &mut self,
        this_pass: Option<Pass>,
        fresh: bool,
    ) -> Result<&Vec<BlockId>, BadAlloc> {
        let share = fresh && same_pass(self.running, this_pass);
        if !share || !self.has_block_map() {
            map_instruction_blocks(&self.body, &mut self.block_of)?;
            self.block_of_version = if share { self.version } else { u32::MAX };
            self.block_of_size = self.body.instructions.len();
        }
        Ok(&self.block_of)
    }

    pub fn entry_uses(
        &mut self,
        this_pass: Option<Pass>,
        fresh: bool,
    ) -> Result<&Vec<u32>, BadAlloc> {
        let share = fresh && same_pass(self.running, this_pass);
        if !share || !self.has_use_counts() {
            count_uses(&self.body, &mut self.uses)?;
            self.uses_version = if share { self.version } else { u32::MAX };
            self.uses_size = self.body.temps.len();
        }
        Ok(&self.uses)
    }

    pub fn invalidate_block_of(&mut self) {
        self.block_of_version = u32::MAX;
    }
    pub fn invalidate_uses(&mut self) {
        self.uses_version = u32::MAX;
    }

    /// Lend the original graph and body alongside the detached trial and
    /// the two invalidation scalars the outer pass writes on success.
    pub(super) fn ensure_cfg_and_loop_trial(
        &mut self,
    ) -> Result<(&Cfg, &mut FunctionBody, LoopTrial<'_>, LoopVersions<'_>), BadAlloc> {
        let symbol = self.symbol;
        let level = self.level;
        self.ensure_cfg()?;
        Ok((
            &self.cfg,
            &mut self.body,
            LoopTrial {
                program: self.program,
                symbol,
                stats: self.stats,
                level,
            },
            LoopVersions {
                block_of: &mut self.block_of_version,
                uses: &mut self.uses_version,
            },
        ))
    }

    /// ensure_cfg, with the lent body borrowed beside the graph it returns:
    /// the two are disjoint members, as the source's passes use them.
    pub fn ensure_cfg_and_body(&mut self) -> Result<(&mut Cfg, &mut FunctionBody), BadAlloc> {
        self.ensure_cfg()?;
        Ok((&mut self.cfg, &mut self.body))
    }
}

impl Drop for FunctionContext<'_> {
    fn drop(&mut self) {
        // C++ member destruction is in reverse declaration order.
        drop(std::mem::take(&mut self.block_of));
        drop(std::mem::take(&mut self.uses));
        drop(std::mem::take(&mut self.passed));
        drop(std::mem::take(&mut self.settled));
        drop(std::mem::take(&mut self.cfg));
    }
}

impl<'a> FunctionContext<'a> {
    #[inline(always)]
    pub fn set_nounwind(&mut self, nounwind: Option<&'a mut Vec<u8>>) {
        self.nounwind = nounwind;
    }
    #[inline(always)]
    pub fn set_unwritten(&mut self, unwritten: Option<&'a mut Vec<u8>>) {
        self.unwritten = unwritten;
    }
    #[inline(always)]
    pub fn set_sealed(&mut self, sealed: Option<&'a Vec<u8>>) {
        self.sealed = sealed;
    }
    #[inline(always)]
    pub fn set_bit_tables(&mut self, pool: Option<&'a mut super::bit_recurrences_h::BitTablePool>) {
        self.bit_tables = pool;
    }
    #[inline(always)]
    pub fn set_return_table_names(&mut self, names: Option<&'a mut u32>) {
        self.return_table_names = names;
    }
    #[inline(always)]
    pub fn set_verify_dump(&mut self, dump: Option<&'a [u8]>) {
        self.verify_dump = dump;
    }
    #[inline(always)]
    pub fn nounwind(&self) -> Option<&Vec<u8>> {
        self.nounwind.as_deref()
    }
    #[inline(always)]
    pub fn nounwind_mut(&mut self) -> Option<&mut Vec<u8>> {
        self.nounwind.as_deref_mut()
    }
    #[inline(always)]
    pub fn unwritten(&self) -> Option<&Vec<u8>> {
        self.unwritten.as_deref()
    }
    #[inline(always)]
    pub fn unwritten_mut(&mut self) -> Option<&mut Vec<u8>> {
        self.unwritten.as_deref_mut()
    }
    #[inline(always)]
    pub fn sealed(&self) -> Option<&Vec<u8>> {
        self.sealed
    }
    #[inline(always)]
    pub fn has_bit_tables(&self) -> bool {
        self.bit_tables.is_some()
    }
    #[inline(always)]
    pub(super) fn bit_tables_mut(&mut self) -> Option<&mut super::bit_recurrences_h::BitTablePool> {
        self.bit_tables.as_deref_mut()
    }
    #[inline(always)]
    pub fn has_return_table_names(&self) -> bool {
        self.return_table_names.is_some()
    }
    #[inline(always)]
    pub fn verify_dump(&self) -> Option<&[u8]> {
        self.verify_dump
    }
}

// Completed free pass declarations resolve to their separate frozen owners.
// Rust reexports preserve the original function identity without wrapper bodies.
pub use super::aggregate_slots_cpp::split_aggregate_slots;
pub use super::bit_recurrences_cpp::fold_bit_recurrences;
pub use super::cfg_cleanup_cpp::{cleanup_cfg, restore_definition_order};
pub use super::code_sinking_cpp::{place_steps, schedule_integer_values, sink_values};
pub use super::constant_propagation_cpp::propagate_constants;
pub use super::copy_coalescing_cpp::{coalesce_copies, name_returned_slot};
pub use super::counter_widening_cpp::{widen_accumulators, widen_counters};
pub use super::dead_code_cpp::remove_dead_code;
pub use super::eh_regions_cpp::{
    can_unwind, proves_nounwind, record_nounwind_calls, strip_dead_regions,
};
pub use super::guarded_records_cpp::split_guarded_record;
pub use super::jump_threading_cpp::{
    fold_nonzero_tests, specialize_phi_compares, split_branch_compares, split_or_branches,
    thread_jumps,
};
pub use super::long_latency_cpp::issue_long_latency;
pub use super::loop_interchange_cpp::interchange_loops;
pub use super::loop_literals_cpp::hold_loop_literals;
pub use super::loop_load_cache_cpp::{cache_loop_loads, forward_adjacent_loop_loads};
pub use super::loop_motion_cpp::hoist_loop_invariants;
pub use super::loop_passes_cpp::{
    hoist_loop_loads, remove_loops, unroll_loops, unroll_vector_loops, version_fill_loops,
};
pub use super::loop_rotation_cpp::{
    merge_loop_entries, merge_loop_latches, rotate_loops, separate_loop_nests,
};
pub use super::loop_unswitch_cpp::unswitch_loops;
pub use super::math_calls_cpp::{combine_sin_cos, guard_library_math_calls, simplify_math_call};
pub use super::memory_forwarding_cpp::forward_memory;
pub use super::select_formation_cpp::form_selects;
pub use super::slot_promotion_cpp::{promote_late_float_fields, promote_slots};
pub use super::store_motion_cpp::promote_loop_memory;
pub use super::strength_reduction_cpp::{reduce_strength, sink_counter_steps};
pub use super::switch_formation_cpp::form_switches;
pub use super::tail_recursion_cpp::eliminate_tail_recursion;
pub use super::value_simplify_cpp::simplify_values;
pub use super::wide_integers_cpp::expand_wide_integers;

pub use super::block_lanes_cpp::pack_block_lanes;

pub use super::loop_vectorizer_cpp::vectorize_loops;

pub use super::object_aliases_cpp::canonicalize_object_aliases;

pub use super::optimizer_cpp::materialize_storage_arguments;
pub use super::value_reads_cpp::{materialize_slot_read, materialize_slot_values};

pub use super::field_access_cpp::{join_field_moves, narrow_field_loads, narrow_field_stores};

pub use super::return_tables_cpp::{
    form_byte_result_tables, form_phi_result_tables, form_return_tables, guard_sparse_switches,
};

pub use super::test_merging_cpp::{join_branch_tests, merge_value_tests};

pub use super::null_edges_cpp::{drop_null_edges, predict_constant_edges};

pub use super::aggregate_boundaries_cpp::scalarize_aggregate_boundaries;

pub use super::address_sinking_cpp::sink_addresses;
pub use super::vector_literals_cpp::load_vector_literals;

pub use super::fixed_allocations_cpp::{materialize_fixed_allocations, scope_dynamic_allocations};

pub use super::counter_ranges_cpp::mark_no_wrap_counters;
pub use super::unsigned_ranges_cpp::mark_unsigned_ranges;

pub use super::loop_unrolling_cpp::{UNROLL_SHORT_LOOPS, unroll_short_loops};

pub fn unrolls_vector_loops(program: &super::lowir_program_h::Program) -> bool {
    !super::target_model_h::is_wasm(program.target)
}
