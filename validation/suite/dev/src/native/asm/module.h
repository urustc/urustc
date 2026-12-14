#pragma once

#include "aarch64/assembler.h"
#include "asm/module_expand.h"
#include "asm/module_expression.h"
#include "lowir/program.h"
#include "native/asm/inline_module.h"
#include "native/asm/module_layout.h"
#include "native/asm/module_symbols.h"
#include "native/asm/module_unwind.h"

namespace native {

class AssemblyEnvironment;

class ModuleAssembler : private assembly::ExpressionSymbols, private assembly::ExpansionLayout
{
public:
	ModuleAssembler(object::ObjectFile& out, Target target, bool code16gcc = false);
	void bind_c_symbols(const lowir::Program& program, const std::vector<uint32_t>& mapping);
	void begin(asm_model::Dialect dialect);
	void module_start();
	void begin_raw(uint32_t symbol, const std::string& name, bool comdat, bool initial);
	void end_raw();
	void declare(const assembly::ModuleLine& line);
	void append(const assembly::ModuleLine& line);
	void append(std::vector<assembly::Instruction>& instructions, std::vector<uint32_t>* positions = nullptr);
	void expand(assembly::ModuleExpander& expander, const std::vector<assembly::ModuleLine>& lines);
	void track_stack(std::vector<int32_t>* changes) { stack_changes_ = changes; }
	void finish(std::vector<ModuleSubsection>* inline_subsections = nullptr);

private:
	class LiveExpressions;
	void emit_expanded(const assembly::ModuleLine& line) override { append(line); }
	uint64_t expansion_expression(const assembly::ModuleLine& line, uint32_t first) override;
	bool expansion_condition(const std::string& kind, const assembly::ModuleLine& line, uint32_t first) override;
	bool expansion_defined(const std::string& name) const override;
	void flush();
	void subsection(uint32_t number);
	void literal_pool(uint32_t section);
	uint32_t queue_literal(const aarch64::AssemblyWord& instruction, uint64_t site);
	void finish_subsections(std::vector<ModuleSubsection>* retained);
	void append_aarch64(const std::string& name, assembly::ModuleCursor& cursor);
	void emit_instructions(std::vector<assembly::Instruction>& instructions, std::vector<uint32_t>* output = nullptr);
	bool directive(const std::string& name, assembly::ModuleCursor& cursor);
	void section(const std::string& name, object::SectionKind kind, uint32_t merge_size = 0, bool merge_strings = false,
		bool note = false, bool inherit = false);
	void data(assembly::ModuleCursor& cursor, unsigned bytes);
	void wide_data(assembly::ModuleCursor& cursor);
	void finish_data();
	void finish_symbols();
	assembly::ModuleValue expression_symbol(assembly::ModuleCursor& cursor) override;
	void fold_difference(assembly::ModuleValue& value) const override;
	void fold_at(assembly::ModuleValue& value, uint32_t section, uint64_t at) const;
	void assign(uint32_t id, assembly::ModuleCursor& cursor);
	void strings(assembly::ModuleCursor& cursor, bool terminate);
	void include_binary(assembly::ModuleCursor& cursor);
	void repeat_fill(assembly::ModuleCursor& cursor);
	void alignment(assembly::ModuleCursor& cursor, bool power);
	void size(assembly::ModuleCursor& cursor);
	void type(assembly::ModuleCursor& cursor);
	void reserve(uint64_t count, uint8_t fill);
	void origin(assembly::ModuleCursor& cursor, bool explicit_fill);
	void stage(ModuleLayout::Fragment fragment);
	uint64_t offset() const;
	uint32_t symbol(assembly::ModuleCursor& cursor) { return symbols_.token(cursor); }
	uint32_t declared_symbol(assembly::ModuleCursor& cursor);
	object::ObjectFile& out_;
	Target target_;
	ModuleSymbols symbols_;
	ModuleLayout layout_;
	ModuleUnwind unwind_;
	assembly::Syntax syntax_;
	aarch64::AssemblyFeatures aarch64_features_;
	std::vector<int32_t>* stack_changes_ = nullptr;
	struct Literal
	{
		uint32_t symbol;
		uint32_t value_symbol;
		int64_t bits;
		unsigned width;
	};
	std::map<uint32_t, std::vector<Literal>> literal_pools_;
	uint32_t section_ = 0;
	uint32_t previous_ = 0;
	std::vector<uint32_t> section_stack_;
	std::map<std::pair<uint32_t, uint32_t>, uint32_t> subsections_;
	std::map<uint32_t, uint32_t> subsection_parents_;
	struct DataRelocation
	{
		uint64_t offset;
		uint64_t anchor;
		uint64_t addend;
		uint32_t section;
		uint32_t positive;
		uint32_t negative;
		unsigned bytes;
		uint32_t absolute_type;
		uint32_t expression;
	};
	std::vector<DataRelocation> data_relocations_;
	std::vector<assembly::ModuleExpression> data_expressions_;
	struct DeferredSymbolValue
	{
		uint32_t symbol;
		uint32_t section;
		uint64_t offset;
		assembly::ModuleValue value;
	};
	std::vector<DeferredSymbolValue> sizes_;
	std::vector<DeferredSymbolValue> absolute_definitions_;
	struct RawSize
	{
		uint32_t symbol;
		uint32_t section;
		uint64_t first;
		uint64_t end;
	};
	std::vector<RawSize> raw_sizes_;
	std::string code_;
	std::vector<assembly::SymbolUse> uses_;
	std::vector<uint32_t> code_lines_;
	uint32_t raw_symbol_ = 0;
	uint32_t raw_section_ = 0;
	uint32_t raw_first_ = 0;
	bool raw_initial_ = false;
	bool relax_local_jumps_ = false;
};

void emit_assembly_items(object::ObjectFile& out, const lowir::Program& program, Target target,
	const std::vector<uint32_t>& symbols, AssemblyEnvironment& environment, bool code16gcc);

} // namespace native
