#pragma once

#include "opt/function_ir.h"
#include "opt/optimizer.h"

// The optimizer's function passes (opt/optimizer.h). Each takes the body
// of one function definition, reports whether it changed anything, and
// leaves a valid body; analyses are rebuilt by the pass that needs them.
namespace opt {

void canonicalize_object_aliases(lowir::Program& program);

// Canonicalize implicit slot reads before value and memory analyses run.
lowir::Value materialize_slot_read(lowir::FunctionBody& body, lowir::BlockId block, lowir::InstId& prev,
	lowir::Value slot, lowir::Type type, uint32_t location);
void materialize_slot_values(lowir::FunctionBody& body, lowir::BlockId block, lowir::InstId& prev, lowir::InstId id);
void materialize_storage_arguments(lowir::Program& program, lowir::FunctionBody& body);

// Keep small integer-class values scalar across calls and returns, while
// preserving the original ABI and exact object storage bounds.
void scalarize_aggregate_boundaries(lowir::Program& program);

struct BitTablePool;

// Constant stack requests executed at most once per call can use fixed
// frame storage, preserving repeated dynamic allocations in cycles.
bool materialize_fixed_allocations(const lowir::Program& program, lowir::FunctionBody& body);
void scope_dynamic_allocations(lowir::FunctionBody& body);

struct FunctionContext
{
	FunctionContext(lowir::Program& p, lowir::SymbolId s, OptimizerStats& st, int l)
		: program(p), symbol(s), body(*p.functions[p.symbols[s].detail].body), stats(st), level(l),
		  costs(target_model::optimization_model(p.target))
	{}

	FunctionContext(lowir::Program& p, lowir::SymbolId s, lowir::FunctionBody& b, OptimizerStats& st, int l)
		: program(p), symbol(s), body(b), stats(st), level(l), costs(target_model::optimization_model(p.target))
	{}

	lowir::Program& program;
	lowir::SymbolId symbol;
	lowir::FunctionBody& body;
	OptimizerStats& stats;
	int level;
	const target_model::OptimizationModel costs;
	BitTablePool* bit_tables = nullptr;
	// Pipeline-owned presentation counter, independent of declaration ids
	// so source and serialized-input optimization name tables alike.
	uint32_t* return_table_names = nullptr;
	bool verify = false;               // OptimizerOptions::verify_passes
	const char* verify_dump = nullptr; // OptimizerOptions::verify_dump, or null
	// The CFG and dominator-tree facts, shared by the passes until one
	// changes the graph (terminators, blocks, handler openers): passes that
	// only rewrite values keep them; the others invalidate them.
	Cfg cfg;
	bool cfg_valid = false;
	bool cfg_light = false; // edges and order current, dominators not (ensure_cfg_light)
	Cfg& ensure_cfg()
	{
		if (!cfg_valid)
		{
			if (cfg_light)
				complete_cfg(cfg);
			else
				build_cfg(program, body, cfg, no_eh());
			cfg_valid = true;
			cfg_light = false;
		}
		return cfg;
	}
	// The edges, flags and reverse postorder only, for a pass that reads no
	// dominator facts (CFG cleanup rebuilds after every step that changes
	// the graph).
	Cfg& ensure_cfg_light()
	{
		if (!cfg_valid && !cfg_light)
		{
			build_cfg_light(program, body, cfg, no_eh());
			cfg_light = true;
		}
		return cfg;
	}
	// The dominator tree (built with the CFG's dominance intervals).
	const DomChildren& ensure_dom() { return ensure_cfg().tree; }
	void invalidate_cfg() { cfg_valid = cfg_light = false; }
	// Whether the body has no EH instruction, linked or not: its
	// instructions are read once, and then those appended since (a pass
	// makes an EH instruction only as a new instruction, never of another
	// one in place, and a body is compacted when its context is done).
	// The CFG of such a body has no handler edge and no EH block, which its
	// builder then reads no block to learn.
	uint32_t eh_read = 0;
	bool eh_found = false;
	bool no_eh()
	{
		if (body.instructions.size() < eh_read)
		{
			eh_read = 0;
			eh_found = false;
		}
		for (; !eh_found && eh_read < body.instructions.size(); ++eh_read)
			eh_found = is_eh_instruction(body.instructions[eh_read].op);
		return !eh_found;
	}
	// Per symbol: a definition this optimization proved cannot unwind
	// (internal fact, re-derived from the same LowIR by any consumer).
	const std::vector<uint8_t>* nounwind = nullptr;
	// Per symbol: an internal global the unit never writes (find_unwritten_globals).
	const std::vector<uint8_t>* unwritten = nullptr;
	// Per symbol: an internal global that only its name reaches (find_sealed_globals).
	const std::vector<uint8_t>* sealed = nullptr;
	// The body's version: bumped by every pass that reports a change (and
	// by any other edit the driver makes), so a pass that left the body as
	// it was at this version is not run again until something changes,
	// its report repeated (run_pass in optimizer.cpp): each pass's result
	// depends on the body alone.
	uint32_t version = 0;
	struct Settled
	{
		bool (*pass)(FunctionContext&);
		uint32_t version;
		bool reported; // what it returned
	};
	std::vector<Settled> settled;
	// A pass that reports a change only for the driver's sake, the body as
	// it was (promote_slots naming slots nothing accesses: another round
	// follows), names itself here: run_pass keeps the version.
	bool (*kept_body)(FunctionContext&) = nullptr;
	// The pass run_pass is running (a pass another one calls sees its
	// caller here, and the version is then not yet the body's).
	bool (*running)(FunctionContext&) = nullptr;
	// A version whose body restore_definition_order found in order.
	uint32_t ordered_version = ~0u;
	// form_selects made a lane max of a value and its negation: a test of
	// that magnitude below zero is false now, which the driver has
	// simplify_values fold (scalar_fold.h, magnitude_below_zero).
	bool magnitude_formed = false;
	// O3's final pass: form_selects may choose between floating values in a
	// loop.
	bool float_selects = false;
	// The first field exposed by a late Arm aggregate split. Existing
	// fields retain the ordinary promotion policy.
	lowir::SlotId conditional_float_fields_from = lowir::kNoId;
	// Scratch shared by passes (sized on demand).
	std::vector<uint32_t> passed; // restore_definition_order's per-instruction stamps
	uint32_t passed_stamp = 0;
	std::vector<uint32_t> uses;
	std::vector<lowir::BlockId> block_of;
	// `block_of` and `uses` as a driver-run pass found them on entry, kept
	// for the next pass at the same version (and arena sizes).
	uint32_t block_of_version = ~0u, uses_version = ~0u;
	size_t block_of_size = 0, uses_size = 0;
	bool left_ordered = false; // the last restore_definition_order left the body in order
	const std::vector<lowir::BlockId>& entry_block_of(bool (*self)(FunctionContext&), bool fresh = true)
	{
		const bool share = fresh && running == self;
		if (!share || block_of_version != version || block_of_size != body.instructions.size())
		{
			map_instruction_blocks(body, block_of);
			block_of_version = share ? version : ~0u;
			block_of_size = body.instructions.size();
		}
		return block_of;
	}
	const std::vector<uint32_t>& entry_uses(bool (*self)(FunctionContext&), bool fresh = true)
	{
		const bool share = fresh && running == self;
		if (!share || uses_version != version || uses_size != body.temps.size())
		{
			count_uses(body, uses);
			uses_version = share ? version : ~0u;
			uses_size = body.temps.size();
		}
		return uses;
	}
	void invalidate_block_of() { block_of_version = ~0u; }
	void invalidate_uses() { uses_version = ~0u; }
};

// Folding, algebraic identities, copy propagation and dominator-scoped
// reuse of pure expressions (opt/value_simplify.cpp). O(instructions)
// per run with hashed expression keys.
bool simplify_values(FunctionContext& context);

// Removes unused pure instructions, nonvolatile loads and effect-free
// calls (readnone/readonly, unwind=no, not noreturn) by a use-count
// worklist. O(instructions + operands).
bool remove_dead_code(FunctionContext& context);

// Sparse conditional constant propagation over SSA and executable edges
// (Wegman and Zadeck), then rewrites constants, folds decided branches and
// drops phi inputs of dead edges. O(instructions + edges) lattice steps.
bool propagate_constants(FunctionContext& context);

// Control-flow cleanup: decided branches and switches, unreachable blocks,
// jump-only blocks, straight-line merges, empty diamonds, conditional edges
// into `unreachable`. Preserves handler targets. O(blocks + edges) per
// round, at most kCfgRounds rounds.
bool cleanup_cfg(FunctionContext& context);

// Memory forwarding over the dominator tree: a nonvolatile load reuses
// the value an earlier load read or a store wrote at the same address and
// type when no write that may alias intervenes (facts pass only to a block
// whose one predecessor is its immediate dominator). O(instructions x
// live facts), at most 64 facts.
bool forward_memory(FunctionContext& context);

// Adjacent nonvolatile scalar load/store pairs copying a contiguous range
// between storage that cannot overlap (distinct slots or globals, noalias
// parameters) merge into one copyobj. One scan, O(instructions).
bool coalesce_copies(FunctionContext& context);

// O2+, at the end of a function's pipeline (opt/copy_coalescing.cpp): the
// slot each copied return copies whole into the indirect result becomes
// that result (named return value) when its address only reaches memory
// operations and calls' indirect results, and the result is used only in
// returning blocks after the slot's last use there. O(instructions).
bool name_returned_slot(FunctionContext& context);
bool split_guarded_record(FunctionContext& context);

// Jump threading: a branch on the value its block's only predecessor just
// tested takes the known side; a predecessor whose phi inputs decide a
// small block's branch (whose values nothing else uses) jumps to the
// decided successor. O(blocks + edges) plus bounded per-edge evaluation.
bool thread_jumps(FunctionContext& context);
bool fold_nonzero_tests(FunctionContext& context);

// An edge that brings a null pointer to a phi whose block requires its
// object before anything can end the block is never taken
// (opt/null_edges.cpp). O(instructions).
bool drop_null_edges(FunctionContext& context);
// An edge that brings a phi a constant a predicted branch on it does not
// expect is rarely taken: the branch choosing the edge is predicted away
// from it (opt/null_edges.cpp). O(blocks) plus bounded tracing per branch.
bool predict_constant_edges(FunctionContext& context);

// Loop-invariant code motion (opt/loop_motion.cpp), O2+: pure instructions
// whose operands a loop does not compute move to its preheader, innermost
// loops first. An integer division that may trap moves only when the
// preheader's entry always reaches it. O(loops x blocks x instructions).
bool hoist_loop_invariants(FunctionContext& context);

// Store motion (opt/store_motion.cpp), O3: a location a loop without calls
// stores on every pass, which nothing else in the loop may touch, is loaded in
// the preheader, kept in a slot through the loop and stored on each exit.
// O(rounds x loops x accesses^2), accesses bounded per loop.
bool promote_loop_memory(FunctionContext& context);

// Loop removal (opt/loop_passes.cpp): a loop with one exit, tested as
// `iv != bound` on an induction variable, is bypassed when its body has
// no effect and nothing outside reads its values but the tested one (the
// bound at the exit); a top-tested loop storing one byte pattern through
// a pointer induction becomes a memset call in its preheader. One rewrite
// per CFG, at most four. O(blocks + edges + instructions) each.
bool remove_loops(FunctionContext& context);

// Loop counters that never wrap marked IF_NO_WRAP for the selector (O2+,
// last, after every transform: opt/loop_passes.cpp).
bool mark_no_wrap_counters(FunctionContext& context);
bool mark_unsigned_ranges(FunctionContext& context);

// Loop-invariant loads (O2+, after all inlining: opt/loop_passes.cpp): a
// load of an address the loop does not change, from memory nothing in the
// loop may write, moves to the preheader with its address steps.
bool hoist_loop_loads(FunctionContext& context);

// O3: carry a typed pointer load and its constant boundary through a small
// pointer-phi graph when loop stores cannot change it (loop_load_cache.cpp).
bool cache_loop_loads(FunctionContext& context);
bool forward_adjacent_loop_loads(FunctionContext& context);

// Loop rotation (O3, last, opt/loop_rotation.cpp): a header that only tests
// is copied into the latches and stays as the guard; its values go
// through slots for promote_slots to join again.
bool rotate_loops(FunctionContext& context);
// O3: a loop entered from several blocks is entered from one, which merges what
// they bring (a phi of the loop may then fold before rotation reads it).
bool merge_loop_entries(FunctionContext& context);
// O3: a loop nested at its outer loop's header gets a header of its own.
bool separate_loop_nests(FunctionContext& context);
// O3: join the back edges of small branchy loops before induction/rotation.
bool merge_loop_latches(FunctionContext& context);

// Loop vectorization (O3, last, opt/loop_vectorizer.cpp): a one-block counted
// loop also runs in sixteen-byte lanes before the scalar loop, which finishes.
bool vectorize_loops(FunctionContext& context);
// O3: adjacent floating stores of a block and what they store in lanes.
bool pack_block_lanes(FunctionContext& context);

// O3: a nest that folds sums over a stride, swapped so the new inner loop
// walks consecutive elements.
bool interchange_loops(FunctionContext& context);
// O3: a loop testing what it does not compute, copied with the test before it
// (opt/loop_unswitch.cpp).
bool unswitch_loops(FunctionContext& context);

// A product of a counter and a literal no addressing mode or `lea` gives
// becomes a counter of its own.
bool reduce_strength(FunctionContext& context);
// In a one-block loop, the step of a phi after the phi's last reader, so that
// the back edge copies nothing.
bool sink_counter_steps(FunctionContext& context);
// O2+: a short straight loop that leaves when an induction meets a bound
// runs its passes in groups of up to eight with one test, in a loop before
// it; the loop itself runs the passes left (opt/loop_unrolling.cpp).
bool unroll_short_loops(FunctionContext& context);
// O2+: pure instructions move down to the block nearest their readers that
// lies in no deeper loop (opt/code_sinking.cpp).
bool sink_values(FunctionContext& context);
// O2+, last: an address its own block only reads memory through is formed
// again where other blocks read it, so that its block's accesses hold it as
// their address expressions (opt/address_sinking.cpp).
bool sink_addresses(FunctionContext& context);
// O1+, after the last memory forwarding: a field of a loaded or stored
// word that has whole bytes (a bit-field in its storage unit, a byte of a
// flags word) is written (narrow_field_stores, first: the word's load
// then has no use) and read (narrow_field_loads) through those bytes
// alone, and a tested `(x >> c) & m` tests x's own bits.
bool narrow_field_stores(FunctionContext& context);
bool narrow_field_loads(FunctionContext& context);
// O2+, after them: two adjacent 32-bit members stored one after the other
// from the halves of one 64-bit value, or from loads of two adjacent
// members with no write between the loads, are stored as one 64-bit value
// (read by one load). O(instructions), with a bounded walk per pair.
bool join_field_moves(FunctionContext& context);

// Consume dying scalar integer operands derived from loads as soon as their
// definitions allow, within one block and without crossing memory effects or
// trapping operations.
// O(instructions + operands), with stable buckets for the new order.
bool schedule_integer_values(FunctionContext& context);
// After it: a counter's step `y = x + literal` stands after the last read
// of x in its block (x itself, or an address formed from it by literal
// offsets) when x is live nowhere after the block, so that y takes x's
// register. O(instructions), with a bounded walk of blocks per step.
bool place_steps(FunctionContext& context);
// O2+: a loop without calls reads its floating literals from registers
// (opt/loop_literals.cpp).
bool hold_loop_literals(FunctionContext& context);
// O2+: where the target reads floating literals from read-only data, a
// vector of literal lanes is read from there too (opt/vector_literals.cpp).
bool load_vector_literals(FunctionContext& context);
// O2+: in a block, the square roots and divisions that follow one an
// instruction is about to read start before it (opt/long_latency.cpp).
bool issue_long_latency(FunctionContext& context);
// O2+: an `int` counter that indexes memory, and the sums of it that do, read
// from a 64-bit counter (opt/counter_widening.cpp).
bool widen_counters(FunctionContext& context);
// O2+, after the loop passes: a recurrence narrower than 32 bits that its loop
// only adds to, multiplies, masks and shifts left stays wide through the loop,
// truncated where it is read outside (opt/counter_widening.cpp).
bool widen_accumulators(FunctionContext& context);
// O2+: a call of the function itself in tail position becomes a jump to its
// entry.
bool eliminate_tail_recursion(FunctionContext& context);
// O2+: `sin` and `cos` of one value become one `sincos`.
bool combine_sin_cos(FunctionContext& context);
// O2+: the call `id` of a C library math function the compiler can do itself
// becomes that instruction, after new ones inserted following `prev` (which
// ends at the last of them). Value simplification calls it
// (opt/math_calls.cpp).
bool simplify_math_call(FunctionContext& context, lowir::BlockId block, lowir::InstId& prev, lowir::InstId id);
// O2+: use instructions for safe square roots and fixed powers, retaining
// the library call where it can report an error (opt/math_calls.cpp).
bool guard_library_math_calls(FunctionContext& context);

// Fill loops of a run-time value whose bytes repeat call memset for long
// runs (O2+, after all inlining: opt/loop_passes.cpp).
bool version_fill_loops(FunctionContext& context);

// Switch formation (O2+, opt/switch_formation.cpp): a branch on a value
// against a literal and the blocks after it that only test that value,
// reached only from among them, become one switch on it (each outside
// target taking the values its edges carried, the largest set the
// default) when that has fewer runs of consecutive values per target than
// the tests it replaces. O(region blocks x ranges) per head.
bool form_switches(FunctionContext& context);

// O2+: switches whose cases return integer constants or one dominating
// pointer plus constant offsets use bounded readonly result tables. Keep
// defined defaults and side effects; data growth is linear in case operands.
bool form_return_tables(FunctionContext& context);
bool guard_sparse_switches(FunctionContext& context);
// O1+: dense constant case groups feeding one scalar phi use bounded result
// tables, retaining other case/default paths and first-match semantics.
bool form_phi_result_tables(FunctionContext& context);
bool form_byte_result_tables(FunctionContext& context);

// O2+, after the scalar rounds (opt/select_formation.cpp): a branch to a
// diamond or triangle whose arms only compute (at most two speculatable
// integer instructions each, no load, division or floating point) becomes
// a jump, the arms' instructions hoisted before it and the merge's
// differing phi inputs (at most two) `select`s on the branch condition.
// O(blocks + merge phis) per round.
bool form_selects(FunctionContext& context);
// O2+, after the selects (opt/test_merging.cpp): two tests of one integer
// value against literals become one where one says the same: `select c, a,
// 0` and `select c, 1, b` of two compares, `select c, k, (select d, k, l)`,
// and a branch to a block that only tests the value again and shares a
// target with it. The values that pass are one run of consecutive values
// (`x - low <= span`), two values one bit apart, or those with masked bits
// set or clear. A select of one bit or zero on a test of one bit is the
// tested bit moved to its place (a shift, a mask, an inversion or a
// conversion: three instructions at most), and the terms of an `or` tree
// that keep bits of one value keep them under one mask (`(x & a) | (x & b)`
// is `x & (a | b)`, at most eight terms). O(instructions).
bool merge_value_tests(FunctionContext& context);
// O2+, after the loop passes (opt/test_merging.cpp): a branch to a block
// that only computes a second test (a compare and at most one integer
// operation, nothing that can trap) and shares a target with it, where no
// one test replaces the two and neither branch states an expectation,
// computes both tests and branches on their results joined (`a | b`, or
// `a & b` for the other side; two values tested against zero as
// `(a | b) != 0`): one conditional jump for two. Not joined: a first test
// that mostly reaches the shared target, two equalities that reach it
// (`a == x | b == y`), and a test the enclosing loop does not compute.
// O(instructions) plus the loop forest.
bool join_branch_tests(FunctionContext& context);

// O3's closed chains of constant-polynomial bit steps become bounded
// readonly lookups, with a shared per-unit table budget.
bool fold_bit_recurrences(FunctionContext& context);

// O2+, the last pass: a compare used only as branch conditions, also in
// other blocks than its own, is recomputed before each such branch (one
// used once moves there; opt/jump_threading.cpp).
bool split_branch_compares(FunctionContext& context);
// O2+: a branch on an expanded equality memcmp against a literal tests its
// chunks one after the other (jump_threading.cpp).
bool split_or_branches(FunctionContext& context);
// O2+: a branch on a compare of a phi gives each predecessor its own
// compare of its incoming value (jump_threading.cpp).
bool specialize_phi_compares(FunctionContext& context);

// O3 full unrolling of one counted loop per function: at most four
// passes through a straight-line body, at most 64 cloned instructions.
bool unroll_loops(FunctionContext& context);
// Expand short loops that already operate on packed values.
bool unroll_vector_loops(FunctionContext& context);
// Whether the -O3 pipeline runs unroll_vector_loops after the vectorizer
// (Wasm keeps vector loops rolled), so that a short floating array loop can
// wait for the vectorizer instead of being unrolled first.
inline bool unrolls_vector_loops(const lowir::Program& program)
{
	return !target_model::is_wasm(program.target);
}

// Promotes scalar slots accessed only by direct nonvolatile loads and
// stores of their type to SSA values: phis at iterated dominance
// frontiers (never in handler blocks), renaming over the dominator tree.
// O(instructions + edges + inserted phis).
bool promote_slots(FunctionContext& context);
bool promote_late_float_fields(FunctionContext& context);

// Scalar replacement of address-taken slots: a slot whose address only
// reaches nonvolatile loads, stores, copyobj and zeroinit at constant
// offsets, or a call's indirect_result argument (the call fills a
// temporary, copied field by field after it), splits into one slot per
// typed field (agreeing accesses, fillers across copied spans, at most 16
// fields); copies and zeroing expand per field (object slots; an
// address-taken scalar slot keeps its accesses).
// The new slots are then promoted. O(instructions + fields).
bool split_aggregate_slots(FunctionContext& context);

// 128-bit integers as pairs of 64-bit halves (O2+, opt/wide_integers.cpp):
// logic, addition, subtraction, shifts, extensions, truncations, compares,
// selects, phis, loads and stores of i128 work on i64 halves, and i128
// slots accessed whole become two i64 slots; other uses keep i128 values
// put together from the halves. O(instructions).
bool expand_wide_integers(FunctionContext& context);

// Whether an instruction may transfer to an active handler, using the
// proven nonthrowing direct callees.
bool can_unwind(const FunctionContext& context, const lowir::Instruction& inst);

// Removes protected regions whose normal-path instructions cannot unwind
// (their openers and the eh_ends popping them); handlers become
// unreachable. Active-region stacks propagate once over ordinary edges;
// conflicting stacks keep every region. O(instructions + edges).
bool strip_dead_regions(FunctionContext& context);

// Whether the body has no EH instruction and nothing that can unwind.
bool proves_nounwind(const FunctionContext& context, bool exclude_assembly = false);
void record_nounwind_calls(
	lowir::Program& program, const std::vector<lowir::SymbolId>& functions, const std::vector<uint8_t>& nounwind);

// Reorders blocks into reverse postorder when an ordinary use precedes its
// definition in layout (after reuse across blocks); whether it did.
bool restore_definition_order(FunctionContext& context);

} // namespace opt
