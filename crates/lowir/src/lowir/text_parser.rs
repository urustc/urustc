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
