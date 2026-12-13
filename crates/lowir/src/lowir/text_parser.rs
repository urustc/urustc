//! Translation of dev/src/lowir/text_parser.h.
//!
//! Non-inline bodies belong to the separately frozen text_parser.cpp and
//! text_parser_body.cpp mappings. Their declarations are catalogued below;
//! their source-faithful bodies and constructor are now registered separately.

use super::lowir_assembly_h::AssemblyModule;
use super::lowir_builder_h::BodyBuilder;
use super::lowir_debug_info_h::DebugInfo;
use super::lowir_instruction_h::{BlockId, InstId, SlotId, SymbolId, TempId, Value};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::{FunctionBody, Program};
use super::lowir_text_lexer_h::{Lexer, Token, TokenKind};
use super::lowir_types_h::Type;
use crate::compat::bit_vector::BitVector;
use crate::compat::byte_string::ByteString;
use crate::compat::byte_string::StringError;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WordClass {
    None,
    Keyword,
    Type,
    Unary,
    Binary,
    Compare,
    Convert,
    Vector,
    NamedLiteral,
    Opcode,
    Fact,
    IndexBounds,
    ExceptionAbi,
    Storage,
}

pub(super) const kNamedSuffixShift: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct WordInfo {
    pub(super) word_class: WordClass,
    pub(super) value: u8,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MetadataContext {
    GlobalDeclaration,
    GlobalDefinition,
    FunctionDeclaration,
    FunctionDefinition,
    CallSignature,
}

pub struct Failure {
    pub message: ByteString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Position {
    pub(super) source: u32,
    pub(super) line: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct LocalName {
    pub(super) epoch: u32,
    pub(super) temp: TempId,
    pub(super) slot: SlotId,
    pub(super) block: BlockId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct BodyLines {
    pub(super) function: SymbolId,
    pub(super) source: u32,
    pub(super) first: u32,
}

// C++ Program& program_ and Lexer* lexer_ are not members: Parse holds the
// program and, during a parse call, that call's stack Lexer.
pub struct Parser {
    pub(super) debug_positions_: Vec<Position>,
    pub(super) source_: u32,
    pub(super) sources_: Vec<ByteString>,
    pub(super) words_: Vec<WordInfo>,
    pub(super) metadata_keys_: Vec<u8>,
    pub(super) scratch_: ByteString,
    pub(super) symbol_uses_: Vec<Position>,
    pub(super) unit_seen_: bool,
    pub(super) assemblies_: Vec<u32>,
    pub(super) scope_base_: u32,
    pub(super) debug_base_: u32,
    pub(super) alias_defined_: BitVector,
    pub(super) parameter_marks_: Vec<u32>,
    pub(super) parameter_epoch_: u32,
    // C++ result_classes_ and result_type_ point into the signature that
    // parse_signature is reading, around its one parse_metadata call, and
    // are null otherwise. result_classes_ is &signature.boundary.result_classes
    // and that call's boundary is &signature.boundary, so true here means the
    // boundary argument's result_classes. signature.result is not written
    // while they are set, so result_type_ holds its value.
    pub(super) result_classes_: bool,
    pub(super) result_type_: Option<Type>,
    pub(super) locals_: Vec<LocalName>,
    pub(super) epoch_: u32,
    pub(super) temp_uses_: Vec<u32>,
    pub(super) block_uses_: Vec<u32>,
    pub(super) operand_scratch_: Vec<Value>,
    pub(super) terminated_: bool,
    // C++ std::vector<std::pair<FunctionBody*, InstId>>. The body is named by
    // the symbol parse_body built it for: finish finds it again in the
    // Program it is given, so no body pointer outlives a parse call.
    pub(super) calls_with_literals_: Vec<(SymbolId, InstId)>,
    pub(super) inst_lines_: Vec<u32>,
    pub(super) body_lines_: Vec<BodyLines>,
}

/// One Parser::parse call: the parser, its Program and the Lexer that the
/// C++ keeps on parse's stack and observes through lexer_. parse moves the
/// parser's members in for the call and back on every path, so they stay
/// direct members as with the C++ this; no owner is dropped or reallocated.
pub(super) struct Parse<'a> {
    pub(super) parser: Parser,
    pub(super) program: &'a mut Program,
    pub(super) lexer: Lexer<'a>,
}

impl Parse<'_> {
    pub(super) fn token(&self) -> &Token {
        self.lexer.current()
    }

    pub(super) fn advance(&mut self) -> Result<(), StringError> {
        self.lexer.advance(&mut self.program.names)
    }

    pub(super) fn at(&self, kind: TokenKind) -> bool {
        self.token().kind == kind
    }

    // The C++ binds DebugInfo& debug = *program_.debug once the info exists.
    pub(super) fn debug(&self) -> &DebugInfo {
        self.program.debug.get().unwrap()
    }

    pub(super) fn debug_mut(&mut self) -> &mut DebugInfo {
        self.program.debug.get_mut().unwrap()
    }

    // The C++ binds AssemblyModule& module = *program_.assembly once the
    // module exists.
    pub(super) fn module(&self) -> &AssemblyModule {
        self.program.assembly.get().unwrap()
    }

    pub(super) fn module_mut(&mut self) -> &mut AssemblyModule {
        self.program.assembly.get_mut().unwrap()
    }

    // C++ FunctionBuilder::body() lends the alive body through the builder.
    pub(super) fn body<'b>(builder: &'b mut BodyBuilder<'_>) -> &'b FunctionBody {
        builder.body_ref()
    }

    pub(super) fn body_mut<'b>(builder: &'b mut BodyBuilder<'_>) -> &'b mut FunctionBody {
        builder.body_mut()
    }
}

// Rust drops fields forwards; C++ destroys members in reverse declaration
// order. Release owned members explicitly at the original parser boundary.
impl Drop for Parser {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.body_lines_));
        drop(std::mem::take(&mut self.inst_lines_));
        drop(std::mem::take(&mut self.calls_with_literals_));
        drop(std::mem::take(&mut self.operand_scratch_));
        drop(std::mem::take(&mut self.block_uses_));
        drop(std::mem::take(&mut self.temp_uses_));
        drop(std::mem::take(&mut self.locals_));
        drop(std::mem::take(&mut self.parameter_marks_));
        drop(std::mem::replace(
            &mut self.alias_defined_,
            BitVector::new(),
        ));
        drop(std::mem::take(&mut self.symbol_uses_));
        drop(std::mem::replace(&mut self.scratch_, ByteString::new()));
        drop(std::mem::take(&mut self.metadata_keys_));
        drop(std::mem::take(&mut self.words_));
        drop(std::mem::take(&mut self.sources_));
        drop(std::mem::take(&mut self.assemblies_));
        drop(std::mem::take(&mut self.debug_positions_));
    }
}

// Non-inline C++ declarations (bodies remain in their separate mapped files).
// explicit Parser(Program& program);
// void parse(const char* begin, const char* end, const std::string& source);
// void finish();
// bool at_word(const char* spelling) const;
// uint8_t parse_object_classes(Type type);
// WordInfo word(const Token& token) const;
// bool at_keyword(Keyword keyword) const;
// bool accept(TokenKind kind);
// bool accept_keyword(Keyword keyword);
// bool accept_word(WordClass word_class, unsigned value);
// void expect(TokenKind kind, const char* spelling);
// void expect_keyword(Keyword keyword);
// NameId expect_name(TokenKind kind, const char* what);
// std::string spelling(const Token& token) const;
// [[noreturn]] void fail(const std::string& message) const;
// [[noreturn]] void fail_at(Position position, const std::string& message) const;
// Position here() const;
// void define_words();
// void parse_top_level_item();
// SymbolId begin_symbol(NameId name, Position position);
// SymbolId reference_symbol(NameId name);
// void parse_global_declaration();
// void parse_global_definition();
// void parse_global_data(Global& global);
// void parse_function(bool definition);
// void parse_alias();
// void parse_equivalent_entry();
// void parse_storage_keyword(SymbolMetadata& metadata);
// Type parse_type();
// Type parse_object_type(const Token& token);
// uint64_t parse_positive(const char* text, uint32_t length) const;
// uint64_t parse_natural(const char* text, uint32_t length) const;
// void parse_span(uint64_t& bytes, unsigned& align_log2);
// Constant parse_constant(TypeKind context);
// int64_t parse_small_integer(const char* what);
// void parse_metadata(MetadataContext context, SymbolMetadata* symbol, BoundaryMetadata* boundary);
// void parse_metadata_item(
// MetadataContext context, SymbolMetadata* symbol, BoundaryMetadata* boundary, uint64_t& seen);
// void parse_symbol_value(MetadataKey key, MetadataContext context, SymbolMetadata& symbol);
// void parse_boundary_value(MetadataKey key, BoundaryMetadata& boundary);
// SignatureId parse_signature(MetadataContext context, SymbolMetadata* symbol);
// void parse_parameter(Signature& signature);
// void parse_parameter_metadata(Parameter& parameter);
// void check_signature(const Signature& signature, Position position);
// DebugLocation parse_debug_location();
// void parse_body(SymbolId function);
// void parse_slot(FunctionBuilder& builder);
// void parse_block_label(FunctionBuilder& builder);
// bool lacks_end(const FunctionBody& body) const;
// void finish_body(FunctionBuilder& builder, SymbolId function);
// LocalName& local(NameId name);
// TempId use_temp(FunctionBuilder& builder, NameId name);
// TempId define_temp(FunctionBuilder& builder, NameId name);
// SlotId use_slot(NameId name);
// BlockId use_block(FunctionBuilder& builder, NameId name);
// BlockId expect_block(FunctionBuilder& builder);
// Value parse_value(FunctionBuilder& builder, TypeKind context);
// Value parse_storage(FunctionBuilder& builder);
// Value parse_callee(FunctionBuilder& builder);
// bool at_value_start() const;
// MemoryOrder parse_order();
// void parse_instruction(FunctionBuilder& builder);
// void parse_rvalue(FunctionBuilder& builder, TempId result);
// bool parse_value_instruction(FunctionBuilder& builder, Opcode keyword, Instruction& inst, Type& result);
// bool parse_memory_instruction(FunctionBuilder& builder, Opcode keyword, Instruction& inst, Type& result);
// void parse_effect(FunctionBuilder& builder);
// bool parse_control_instruction(FunctionBuilder& builder, Opcode keyword, Instruction& inst);
// void parse_eh_instruction(FunctionBuilder& builder, Opcode keyword, Instruction& inst);
// void parse_call(FunctionBuilder& builder, Instruction& inst);
// void parse_phi(FunctionBuilder& builder, Instruction& inst);
// void parse_switch(FunctionBuilder& builder, Instruction& inst);
// void parse_index_metadata(Instruction& inst);
// void resolve_call_literals();
// bool find_key(const Token& token, MetadataKey* key) const;
