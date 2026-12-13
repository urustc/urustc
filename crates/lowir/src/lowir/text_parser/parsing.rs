//! Translation of dev/src/lowir/text_parser.cpp.
use super::lowir_argument_facts_h::{
    object_classes_bytes, valid_object_classes, valid_parameter_shape, valid_this_return,
};
use super::lowir_assembly_h::AssemblyModule;
use super::lowir_builder_cpp::integer_literal;
use super::lowir_debug_info_h::DebugInfo;
use super::lowir_instruction_h::*;
use super::lowir_literals_h::*;
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::*;
use super::lowir_text_lexer_h::{Lexer, Token, TokenKind};
use super::lowir_text_parser_h::*;
use super::lowir_types_h::*;
use super::lowir_validator_h::{Diagnostic, apply_legacy_roles, describe, validate_program};
use crate::compat::bit_vector::BitVector;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::nullable_owned::NullableOwned;
use crate::compat::owned::Owned;
use crate::compat::{BadAlloc, RuntimeError, vector};
use std::ffi::CStr;

// C++'s Failure catch must not catch allocation/length exceptions.
pub enum Error {
    Failure(Failure),
    Allocation(BadAlloc),
    Length(RuntimeError),
}
impl From<BadAlloc> for Error {
    fn from(e: BadAlloc) -> Self {
        Self::Allocation(e)
    }
}
impl From<StringError> for Error {
    fn from(e: StringError) -> Self {
        match e {
            StringError::Allocation(e) => Self::Allocation(e),
            StringError::Length(e) => Self::Length(e),
        }
    }
}
pub(super) type ParseResult<T> = Result<T, Error>;

// Source expression categories matter to std::string allocation failures.
// Explicit std::string(prefix) + ... appends to that temporary. A literal +
// string temporary instead inserts into the right operand before appending.
macro_rules! message { ($a:expr, $($rest:expr),+ $(,)?) => {{
    let mut value = $crate::compat::byte_string::ByteString::from_bytes($a)?;
    $(value.append($rest)?;)+
    value
}}; }
macro_rules! prefix_message { ($prefix:expr, $owned:expr $(, $rest:expr)* $(,)?) => {{
    let mut value = $owned;
    value.insert_prefix($prefix)?;
    $(value.append($rest)?;)*
    value
}}; }
pub(super) use {message, prefix_message};

fn is_section_char(c: u8) -> bool {
    c.is_ascii_digit() || c.is_ascii_lowercase() || c.is_ascii_uppercase() || c == b'_' || c == b'.'
}
fn is_power_of_two(value: u64) -> bool {
    value != 0 && (value & value.wrapping_sub(1)) == 0
}
fn log2_of(value: u64) -> u32 {
    let mut log = 0;
    while (1u64 << log) < value {
        log += 1;
    }
    log
}

const _: () = assert!(kMetadataKeyCount <= 64);
fn key_bit(key: MetadataKey) -> u64 {
    1u64 << key.0
}

impl Parser {
    pub fn new(program: &mut Program) -> ParseResult<Self> {
        let mut parser = Self::members();
        crate::compat::cpp_try!(parser.define_words(program));
        Ok(parser)
    }
    // The members as the C++ member initializers and constructor initializer
    // list leave them; they allocate nothing. parse also leaves these in place
    // while its context holds the parser's members.
    fn members() -> Self {
        Self {
            debug_positions_: Vec::new(),
            unit_seen_: false,
            assemblies_: Vec::new(),
            scope_base_: 0,
            debug_base_: 0,
            source_: 0,
            sources_: Vec::new(),
            words_: Vec::new(),
            metadata_keys_: Vec::new(),
            scratch_: ByteString::new(),
            symbol_uses_: Vec::new(),
            alias_defined_: BitVector::new(),
            parameter_marks_: Vec::new(),
            parameter_epoch_: 0,
            result_classes_: false,
            result_type_: None,
            locals_: Vec::new(),
            epoch_: 0,
            temp_uses_: Vec::new(),
            block_uses_: Vec::new(),
            operand_scratch_: Vec::new(),
            terminated_: false,
            calls_with_literals_: Vec::new(),
            inst_lines_: Vec::new(),
            body_lines_: Vec::new(),
        }
    }
    pub(super) fn define_words(&mut self, program: &mut Program) -> ParseResult<()> {
        // The C++ lambda captures this; program is now an argument.
        let words = &mut self.words_;
        let mut define = move |program: &mut Program,
                               text: &[u8],
                               word_class: WordClass,
                               value: u32|
              -> ParseResult<()> {
            let name = crate::compat::cpp_try!(program.names.intern_bytes(text));
            if name as usize >= words.len() {
                crate::compat::cpp_try!(vector::resize(
                    words,
                    name.wrapping_add(1) as usize,
                    WordInfo {
                        word_class: WordClass::None,
                        value: 0,
                    },
                ));
            }
            words[name as usize] = WordInfo {
                word_class,
                value: value as u8,
            };
            Ok(())
        };
        for i in 0..kKeywordCount {
            crate::compat::cpp_try!(define(
                program,
                spelling_Keyword(Keyword(i as u8)).to_bytes(),
                WordClass::Keyword,
                i,
            ));
        }
        for i in 0..kExceptionAbiCount {
            crate::compat::cpp_try!(define(
                program,
                spelling_ExceptionAbi(ExceptionAbi(i as u8)).to_bytes(),
                WordClass::ExceptionAbi,
                i
            ));
        }
        for i in 0..kMetadataKeyCount {
            let text = spelling_MetadataKey(MetadataKey(i as u8)).to_bytes();
            let name = crate::compat::cpp_try!(program.names.intern_bytes(text));
            if name as usize >= self.metadata_keys_.len() {
                crate::compat::cpp_try!(vector::resize(
                    &mut self.metadata_keys_,
                    name.wrapping_add(1) as usize,
                    0,
                ));
            }
            self.metadata_keys_[name as usize] = (i + 1) as u8;
        }
        for i in 0..kOpcodeCount {
            crate::compat::cpp_try!(define(
                program,
                spelling_Opcode(Opcode(i as u8)).to_bytes(),
                WordClass::Opcode,
                i,
            ));
        }
        for i in 0..kUnaryOpCount {
            crate::compat::cpp_try!(define(
                program,
                spelling_UnaryOp(UnaryOp(i as u8)).to_bytes(),
                WordClass::Unary,
                i,
            ));
        }
        for i in 0..kBinaryOpCount {
            crate::compat::cpp_try!(define(
                program,
                spelling_BinaryOp(BinaryOp(i as u8)).to_bytes(),
                WordClass::Binary,
                i,
            ));
        }
        for i in 0..kComparePredicateCount {
            crate::compat::cpp_try!(define(
                program,
                spelling_ComparePredicate(ComparePredicate(i as u8)).to_bytes(),
                WordClass::Compare,
                i,
            ));
        }
        for i in 0..kConvertOpCount {
            crate::compat::cpp_try!(define(
                program,
                spelling_ConvertOp(ConvertOp(i as u8)).to_bytes(),
                WordClass::Convert,
                i,
            ));
        }
        for i in 0..kVectorOpCount {
            crate::compat::cpp_try!(define(
                program,
                spelling_VectorOp(VectorOp(i as u8)).to_bytes(),
                WordClass::Vector,
                i,
            ));
        }
        for fact in [IF_VOLATILE, IF_TYPED, IF_NO_WRAP, IF_EXACT, IF_NONNULL] {
            crate::compat::cpp_try!(define(
                program,
                spelling_InstructionFlag(fact).unwrap().to_bytes(),
                WordClass::Fact,
                fact.0 as u32,
            ));
        }
        crate::compat::cpp_try!(define(
            program,
            spelling_IndexBounds(IndexBounds::InBounds).to_bytes(),
            WordClass::IndexBounds,
            IndexBounds::InBounds.0 as u32
        ));
        for i in GSM_READONLY.0 as u32..kGlobalStorageModeCount {
            crate::compat::cpp_try!(define(
                program,
                spelling_GlobalStorageMode(GlobalStorageMode(i as u8)).to_bytes(),
                WordClass::Storage,
                i,
            ));
        }
        for kind in 0..TypeKind::Obj.0 as u32 {
            crate::compat::cpp_try!(define(
                program,
                spelling_TypeKind(TypeKind(kind as u8)).to_bytes(),
                WordClass::Type,
                kind,
            ));
        }
        let suffixes: [&[u8]; 5] = [b"", b"f", b"F", b"l", b"L"];
        let suffix_kinds = [0, 1, 1, 2, 2];
        for literal in 0..kNamedLiteralCount {
            let named = NamedLiteral(literal as u8);
            for word in [
                Some(spelling_NamedLiteral(named)),
                alternate_spelling(named),
            ] {
                let mut suffix = 0;
                while let Some(word) = word
                    && suffix < 5
                {
                    if suffix != 0 && named == NamedLiteral::Nullptr {
                        break;
                    }
                    let mut text =
                        crate::compat::cpp_try!(ByteString::from_bytes(word.to_bytes(),));
                    crate::compat::cpp_try!(text.append(suffixes[suffix]));
                    crate::compat::cpp_try!(define(
                        program,
                        text.as_bytes(),
                        WordClass::NamedLiteral,
                        literal | suffix_kinds[suffix] << kNamedSuffixShift,
                    ));
                    suffix += 1;
                }
            }
        }
        Ok(())
    }
}

impl Parse<'_> {
    pub(super) fn word(&self, token: &Token) -> WordInfo {
        if token.kind != TokenKind::Word || token.name as usize >= self.parser.words_.len() {
            return WordInfo {
                word_class: WordClass::None,
                value: 0,
            };
        }
        self.parser.words_[token.name as usize]
    }
    pub(super) fn at_keyword(&self, keyword: Keyword) -> bool {
        let info = self.word(self.token());
        info.word_class == WordClass::Keyword && info.value == keyword.0
    }
    pub(super) fn find_key(&self, token: &Token, key: &mut MetadataKey) -> bool {
        if token.kind != TokenKind::Word
            || token.name as usize >= self.parser.metadata_keys_.len()
            || self.parser.metadata_keys_[token.name as usize] == 0
        {
            return false;
        }
        *key = MetadataKey(self.parser.metadata_keys_[token.name as usize] - 1);
        true
    }
    pub(super) fn accept_word(&mut self, word_class: WordClass, value: u32) -> ParseResult<bool> {
        let info = self.word(self.token());
        if info.word_class != word_class || info.value as u32 != value {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.advance());
        Ok(true)
    }
    pub(super) fn accept(&mut self, kind: TokenKind) -> ParseResult<bool> {
        if !self.at(kind) {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.advance());
        Ok(true)
    }
    pub(super) fn accept_keyword(&mut self, keyword: Keyword) -> ParseResult<bool> {
        if !self.at_keyword(keyword) {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.advance());
        Ok(true)
    }
    pub(super) fn spelling(&self, token: &Token) -> Result<ByteString, StringError> {
        if token.kind == TokenKind::End {
            return ByteString::from_bytes(b"end of input");
        }
        let named = token.kind == TokenKind::Temp
            || token.kind == TokenKind::Slot
            || token.kind == TokenKind::Global
            || token.kind == TokenKind::Block;
        // Named text follows its sigil in the input.
        let bytes = self.lexer.bytes(
            if named {
                token.text.wrapping_sub(1)
            } else {
                token.text
            },
            if named {
                token.length.wrapping_add(1)
            } else {
                token.length
            } as usize,
        );
        ByteString::from_bytes(bytes)
    }
    pub(super) fn expect(&mut self, kind: TokenKind, text: &[u8]) -> ParseResult<()> {
        if !crate::compat::cpp_try!(self.accept(kind)) {
            return self.fail(
                message!(
                    b"expected '",
                    text,
                    b"', got '",
                    self.spelling(self.token())?.as_bytes(),
                    b"'"
                )
                .as_bytes(),
            );
        }
        Ok(())
    }
    pub(super) fn expect_keyword(&mut self, keyword: Keyword) -> ParseResult<()> {
        if !crate::compat::cpp_try!(self.accept_keyword(keyword)) {
            return self.fail(
                message!(
                    b"expected '",
                    spelling_Keyword(keyword).to_bytes(),
                    b"', got '",
                    self.spelling(self.token())?.as_bytes(),
                    b"'"
                )
                .as_bytes(),
            );
        }
        Ok(())
    }
    pub(super) fn expect_name(&mut self, kind: TokenKind, what: &[u8]) -> ParseResult<NameId> {
        if !self.at(kind) {
            return self.fail(
                message!(
                    b"expected ",
                    what,
                    b", got '",
                    self.spelling(self.token())?.as_bytes(),
                    b"'"
                )
                .as_bytes(),
            );
        }
        let name = self.token().name;
        crate::compat::cpp_try!(self.advance());
        Ok(name)
    }
    pub(super) fn here(&self) -> Position {
        Position {
            source: self.parser.source_,
            line: self.token().line,
        }
    }
    pub(super) fn fail<T>(&self, message: &[u8]) -> ParseResult<T> {
        if self.at(TokenKind::Invalid) {
            return self.parser.fail_at(
                self.here(),
                crate::compat::cpp_try!(ByteString::from_bytes(
                    self.token().problem.unwrap().to_bytes(),
                ))
                .as_bytes(),
            );
        }
        self.parser.fail_at(self.here(), message)
    }
}

impl Parser {
    pub(super) fn fail_at<T>(&self, position: Position, message: &[u8]) -> ParseResult<T> {
        let mut text = crate::compat::cpp_try!(ByteString::concat(message, b" at "));
        crate::compat::cpp_try!(text.append(self.sources_[position.source as usize].as_bytes()));
        crate::compat::cpp_try!(text.append(b":"));
        // to_string(uint32) has at most ten characters, fitting std::string SSO.
        let mut digits = [0u8; 10];
        let mut n = position.line;
        let mut at = 10;
        loop {
            at -= 1;
            digits[at] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        crate::compat::cpp_try!(text.append(&digits[at..]));
        Err(Error::Failure(Failure { message: text }))
    }
    pub fn parse(
        &mut self,
        program: &mut Program,
        input: &[u8],
        source: &ByteString,
    ) -> ParseResult<()> {
        self.debug_base_ = match program.debug.get() {
            None => 0,
            Some(debug) => (debug.types.len() - 1) as u32,
        };
        self.scope_base_ = match program.debug.get() {
            None => 0,
            Some(debug) => (debug.scopes.len() - 1) as u32,
        };
        self.source_ = self.sources_.len() as u32;
        crate::compat::cpp_try!(vector::push_string_copy(&mut self.sources_, source));
        // input is a ByteString's bytes, as the C++ begin..end is a string's
        // data(); Lexer::byte reads its terminator.
        let lexer = crate::compat::cpp_try!(Lexer::new(&mut program.names, input));
        // C++ publishes &lexer in lexer_ until the loop ends.
        let mut parse = Parse {
            parser: std::mem::replace(self, Self::members()),
            program,
            lexer,
        };
        let result = (|| -> ParseResult<()> {
            crate::compat::cpp_try!(parse.parse_target());
            while !parse.at(TokenKind::End) {
                crate::compat::cpp_try!(parse.parse_top_level_item());
            }
            Ok(())
        })();
        // The members return, on failure too; the placeholder owns nothing.
        *self = parse.parser;
        result
    }
}

impl Parse<'_> {
    pub(super) fn parse_target(&mut self) -> ParseResult<()> {
        use super::target_model_h as target;
        let mut incoming = target::Target::Linux;
        let mut abi = ExceptionAbi::Opaque;
        let explicit_target = crate::compat::cpp_try!(self.accept_keyword(Keyword::Target));
        if explicit_target {
            let mut found = false;
            for i in 0..target::kTargetCount {
                let candidate = target::Target(i as u8);
                if self.at(TokenKind::Word)
                    && self.spelling(self.token())?.as_bytes()
                        == target::lowir_spelling(candidate).to_bytes()
                {
                    incoming = candidate;
                    found = true;
                    break;
                }
            }
            if !found {
                return self.fail(ByteString::from_bytes(b"unknown target profile")?.as_bytes());
            }
            crate::compat::cpp_try!(self.advance());
            if crate::compat::cpp_try!(self.parse_small_integer(b"target profile version")) != 1 {
                return self.fail(
                    ByteString::from_bytes(b"unsupported target profile version")?.as_bytes(),
                );
            }
            if crate::compat::cpp_try!(self.accept(TokenKind::LBracket)) {
                crate::compat::cpp_try!(self.expect_keyword(Keyword::ExceptionAbi));
                crate::compat::cpp_try!(self.expect(TokenKind::Equals, b"="));
                let value = self.word(self.token());
                if value.word_class != WordClass::ExceptionAbi {
                    return self.fail(ByteString::from_bytes(b"unknown exception ABI")?.as_bytes());
                }
                abi = ExceptionAbi(value.value);
                crate::compat::cpp_try!(self.advance());
                crate::compat::cpp_try!(self.expect(TokenKind::RBracket, b"]"));
            }
            if abi != ExceptionAbi::Opaque
                && target::describe(incoming).architecture == target::Architecture::X86_64
            {
                return self.fail(
                    ByteString::from_bytes(b"exception ABI requires a Wasm or AArch64 target")?
                        .as_bytes(),
                );
            }
        }
        if (self.parser.unit_seen_ || self.program.explicit_target)
            && (self.program.target != incoming || self.program.exception_abi != abi)
        {
            return self
                .fail(ByteString::from_bytes(b"incompatible LowIR target profiles")?.as_bytes());
        }
        self.program.target = incoming;
        self.program.exception_abi = abi;
        self.program.explicit_target = self.program.explicit_target || explicit_target;
        self.parser.unit_seen_ = true;
        Ok(())
    }
    pub(super) fn parse_function_binding(&mut self, imported: bool) -> ParseResult<()> {
        let name = crate::compat::cpp_try!(self.expect_name(TokenKind::Global, b"bound function"));
        let mut binding = FunctionBinding {
            symbol: crate::compat::cpp_try!(self.reference_symbol(name)),
            imported,
            module: 0,
            name: 0,
        };
        if imported {
            if !self.at(TokenKind::String) {
                return self.fail(
                    ByteString::from_bytes(b"expected quoted import module name")?.as_bytes(),
                );
            }
            binding.module = self.token().name;
            crate::compat::cpp_try!(self.advance());
        }
        if !self.at(TokenKind::String) {
            return self
                .fail(ByteString::from_bytes(b"expected quoted binding field name")?.as_bytes());
        }
        binding.name = self.token().name;
        crate::compat::cpp_try!(self.advance());
        crate::compat::cpp_try!(vector::push(&mut self.program.function_bindings, binding));
        Ok(())
    }
    pub(super) fn parse_top_level_item(&mut self) -> ParseResult<()> {
        if crate::compat::cpp_try!(self.accept_keyword(Keyword::Declare)) {
            if crate::compat::cpp_try!(self.accept_keyword(Keyword::Global)) {
                crate::compat::cpp_try!(self.parse_global_declaration());
            } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::Function)) {
                crate::compat::cpp_try!(self.parse_function(false));
            } else {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(b"expected declaration kind",))
                        .as_bytes(),
                );
            }
        } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::Global)) {
            crate::compat::cpp_try!(self.parse_global_definition());
        } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::Function)) {
            crate::compat::cpp_try!(self.parse_function(true));
        } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::Alias)) {
            crate::compat::cpp_try!(self.parse_alias());
        } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::EquivalentEntry)) {
            crate::compat::cpp_try!(self.parse_equivalent_entry());
        } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::Import)) {
            crate::compat::cpp_try!(self.parse_function_binding(true));
        } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::Export)) {
            crate::compat::cpp_try!(self.parse_function_binding(false));
        } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::AssemblyGlobal)) {
            crate::compat::cpp_try!(self.parse_assembly_global());
        } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::AssemblyFunction)) {
            crate::compat::cpp_try!(self.parse_assembly_function());
        } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::Assembly)) {
            crate::compat::cpp_try!(self.parse_assembly());
        } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::DebugType)) {
            crate::compat::cpp_try!(self.parse_debug_type());
        } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::DebugScope)) {
            crate::compat::cpp_try!(self.parse_debug_scope());
        } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::DebugLocal)) {
            crate::compat::cpp_try!(self.parse_debug_local());
        } else {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"expected top-level LowIR item",))
                    .as_bytes(),
            );
        }
        Ok(())
    }
    pub(super) fn begin_symbol(
        &mut self,
        name: NameId,
        position: Position,
    ) -> ParseResult<SymbolId> {
        let symbol = crate::compat::cpp_try!(self.reference_symbol(name));
        if (&self.program.symbols)[symbol as usize].kind != SymbolKind::Unresolved {
            return self.parser.fail_at(
                position,
                message!(
                    b"duplicate top-level symbol: ",
                    self.program.spelling_cstr(name).to_bytes()
                )
                .as_bytes(),
            );
        }
        Ok(symbol)
    }
    pub(super) fn reference_symbol(&mut self, name: NameId) -> ParseResult<SymbolId> {
        let symbol = crate::compat::cpp_try!(self.program.symbol_for(name));
        if symbol as usize >= self.parser.symbol_uses_.len() {
            let here = self.here();
            crate::compat::cpp_try!(vector::resize(
                &mut self.parser.symbol_uses_,
                symbol.wrapping_add(1) as usize,
                here,
            ));
        }
        Ok(symbol)
    }
    pub(super) fn parse_storage_keyword(
        &mut self,
        metadata: &mut SymbolMetadata,
    ) -> ParseResult<()> {
        let info = self.word(self.token());
        if info.word_class == WordClass::Storage {
            metadata.facts.storage = GlobalStorageMode(info.value);
            crate::compat::cpp_try!(self.advance());
        }
        Ok(())
    }
    pub(super) fn parse_global_declaration(&mut self) -> ParseResult<()> {
        let position = self.here();
        let name = crate::compat::cpp_try!(self.expect_name(TokenKind::Global, b"global name"));
        let symbol = crate::compat::cpp_try!(self.begin_symbol(name, position));
        let mut metadata = SymbolMetadata::default();
        crate::compat::cpp_try!(self.parse_storage_keyword(&mut metadata));
        let mut global = Global {
            typed: false,
            r#type: Type::scalar(TypeKind::Void),
            init: GlobalInit::None,
            constant: Constant {
                kind: ValueKind(0),
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: kNoId,
            addend: 0,
            first_item: 0,
            item_count: 0,
        };
        if crate::compat::cpp_try!(self.accept(TokenKind::Colon)) {
            global.typed = true;
            global.r#type = crate::compat::cpp_try!(self.parse_type());
        }
        crate::compat::cpp_try!(self.parse_metadata(
            MetadataContext::GlobalDeclaration,
            Some(&mut metadata),
            None,
        ));
        crate::compat::cpp_try!(self.program.declare_global(
            symbol,
            SymbolKind::GlobalDeclaration,
            &global,
        ));
        (&mut self.program.symbols)[symbol as usize].metadata = metadata;
        Ok(())
    }
    pub(super) fn parse_global_definition(&mut self) -> ParseResult<()> {
        let position = self.here();
        let name = crate::compat::cpp_try!(self.expect_name(TokenKind::Global, b"global name"));
        let symbol = crate::compat::cpp_try!(self.begin_symbol(name, position));
        let mut metadata = SymbolMetadata::default();
        crate::compat::cpp_try!(self.parse_storage_keyword(&mut metadata));
        let mut global = Global {
            typed: false,
            r#type: Type::scalar(TypeKind::Void),
            init: GlobalInit(0),
            constant: Constant {
                kind: ValueKind(0),
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: kNoId,
            addend: 0,
            first_item: 0,
            item_count: 0,
        };
        if crate::compat::cpp_try!(self.accept(TokenKind::Colon)) {
            global.typed = true;
            global.r#type = crate::compat::cpp_try!(self.parse_type());
            crate::compat::cpp_try!(self.parse_metadata(
                MetadataContext::GlobalDefinition,
                Some(&mut metadata),
                None,
            ));
            crate::compat::cpp_try!(self.expect(TokenKind::Equals, b"="));
            if self.at(TokenKind::LBrace) {
                if !global.r#type.is_object() {
                    return self.fail(b"a structured global's storage type must be an object type");
                }
                crate::compat::cpp_try!(self.parse_global_data(&mut global));
            } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::Zero)) {
                global.init = GlobalInit::Zero;
            } else if crate::compat::cpp_try!(
                self.accept_word(WordClass::Opcode, Opcode::Addr.0 as u32)
            ) {
                global.init = GlobalInit::Address;
                let name = crate::compat::cpp_try!(
                    self.expect_name(TokenKind::Global, b"address initializer symbol")
                );
                global.address = crate::compat::cpp_try!(self.reference_symbol(name));
                if self.at(TokenKind::Plus) || self.at(TokenKind::Minus) {
                    let negative = self.at(TokenKind::Minus);
                    crate::compat::cpp_try!(self.advance());
                    global.addend = if negative {
                        crate::compat::cpp_try!(self.parse_small_integer(b"address addend"))
                            .wrapping_neg()
                    } else {
                        crate::compat::cpp_try!(self.parse_small_integer(b"address addend"))
                    };
                }
            } else {
                global.init = GlobalInit::Constant;
                global.constant =
                    crate::compat::cpp_try!(self.parse_constant(global.r#type.kind()));
            }
        } else {
            crate::compat::cpp_try!(self.parse_metadata(
                MetadataContext::GlobalDefinition,
                Some(&mut metadata),
                None,
            ));
            crate::compat::cpp_try!(self.expect(TokenKind::Equals, b"="));
            if !self.at(TokenKind::LBrace) {
                return self.fail(
                    crate::compat::cpp_try!(
                        ByteString::from_bytes(b"scalar global requires type",)
                    )
                    .as_bytes(),
                );
            }
            crate::compat::cpp_try!(self.parse_global_data(&mut global));
        }
        if global.init == GlobalInit::Data
            && global.item_count == 0
            && metadata.facts.storage != GSM_METADATA
            && metadata.facts.storage != GSM_METADATA_STRINGS
        {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"structured global must contain data",
                ))
                .as_bytes(),
            );
        }
        crate::compat::cpp_try!(self.program.declare_global(
            symbol,
            SymbolKind::GlobalDefinition,
            &global,
        ));
        (&mut self.program.symbols)[symbol as usize].metadata = metadata;
        Ok(())
    }
    pub(super) fn parse_global_data(&mut self, global: &mut Global) -> ParseResult<()> {
        crate::compat::cpp_try!(self.expect(TokenKind::LBrace, b"{"));
        global.init = GlobalInit::Data;
        global.first_item = self.program.data_items.len() as u32;
        while !crate::compat::cpp_try!(self.accept(TokenKind::RBrace)) {
            let mut item = DataItem {
                kind: DataItemKind(0),
                r#type: Type::scalar(TypeKind::Void),
                constant: Constant {
                    kind: ValueKind(0),
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                },
                address: kNoId,
                amount: 0,
            };
            if crate::compat::cpp_try!(self.accept_keyword(Keyword::Zero)) {
                item.kind = DataItemKind::Zero;
                if !self.at(TokenKind::Number) {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"expected positive integer",
                        ))
                        .as_bytes(),
                    );
                }
                item.amount =
                    crate::compat::cpp_try!(self.parse_positive(self.lexer.text(self.token())))
                        as i64;
                crate::compat::cpp_try!(self.advance());
            } else {
                item.r#type = crate::compat::cpp_try!(self.parse_type());
                if item.r#type.is_pointer()
                    && crate::compat::cpp_try!(
                        self.accept_word(WordClass::Opcode, Opcode::Addr.0 as u32)
                    )
                {
                    item.kind = if crate::compat::cpp_try!(self.accept_keyword(Keyword::Unaligned))
                    {
                        DataItemKind::UnalignedAddress
                    } else {
                        DataItemKind::Address
                    };
                    let name = crate::compat::cpp_try!(
                        self.expect_name(TokenKind::Global, b"address target")
                    );
                    item.address = crate::compat::cpp_try!(self.reference_symbol(name));
                    if self.at(TokenKind::Plus) || self.at(TokenKind::Minus) {
                        let negative = self.at(TokenKind::Minus);
                        crate::compat::cpp_try!(self.advance());
                        item.amount = if negative {
                            crate::compat::cpp_try!(self.parse_small_integer(b"address addend"))
                                .wrapping_neg()
                        } else {
                            crate::compat::cpp_try!(self.parse_small_integer(b"address addend"))
                        };
                    }
                } else {
                    item.kind = DataItemKind::Scalar;
                    item.constant =
                        crate::compat::cpp_try!(self.parse_constant(item.r#type.kind()));
                }
            }
            crate::compat::cpp_try!(vector::push(&mut self.program.data_items, item,));
        }
        global.item_count = (self.program.data_items.len() as u32).wrapping_sub(global.first_item);
        Ok(())
    }
    pub(super) fn parse_function(&mut self, definition: bool) -> ParseResult<()> {
        let position = self.here();
        let name = crate::compat::cpp_try!(self.expect_name(TokenKind::Global, b"function name"));
        let symbol = crate::compat::cpp_try!(self.begin_symbol(name, position));
        let mut metadata = SymbolMetadata::default();
        let mut signature = kNoId;
        if definition || self.at(TokenKind::LParen) {
            signature = crate::compat::cpp_try!(self.parse_signature(
                if definition {
                    MetadataContext::FunctionDefinition
                } else {
                    MetadataContext::FunctionDeclaration
                },
                Some(&mut metadata),
            ));
        } else {
            crate::compat::cpp_try!(self.parse_metadata(
                MetadataContext::FunctionDeclaration,
                Some(&mut metadata),
                None
            ));
        }
        crate::compat::cpp_try!(self.program.declare_function(
            symbol,
            if definition {
                SymbolKind::FunctionDefinition
            } else {
                SymbolKind::FunctionDeclaration
            },
            signature,
        ));
        (&mut self.program.symbols)[symbol as usize].metadata = metadata;
        if !definition {
            return Ok(());
        }
        if self.at(TokenKind::Debug) || self.at(TokenKind::Invalid) {
            let location = crate::compat::cpp_try!(self.parse_debug_location());
            let detail = (&self.program.symbols)[symbol as usize].detail;
            (&mut self.program.functions)[detail as usize].location = location;
        }
        crate::compat::cpp_try!(self.expect(TokenKind::LBrace, b"{"));
        self.parse_body(symbol)
    }
    pub(super) fn parse_alias(&mut self) -> ParseResult<()> {
        crate::compat::cpp_try!(self.expect_keyword(Keyword::Object));
        let position = self.here();
        if !self.at(TokenKind::Word) {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"invalid object alias spelling",))
                    .as_bytes(),
            );
        }
        let object = self.token().name;
        crate::compat::cpp_try!(self.advance());
        if object as usize >= self.parser.alias_defined_.len() {
            crate::compat::cpp_try!(
                self.parser
                    .alias_defined_
                    .resize(self.program.names.size() as usize, false)
            );
        }
        if self.parser.alias_defined_.get(object as usize) {
            return self.parser.fail_at(
                position,
                crate::compat::cpp_try!(ByteString::from_bytes(b"duplicate object alias",))
                    .as_bytes(),
            );
        }
        self.parser.alias_defined_.set(object as usize, true);
        crate::compat::cpp_try!(self.expect(TokenKind::Equals, b"="));
        let name = crate::compat::cpp_try!(self.expect_name(TokenKind::Global, b"alias target"));
        let target = crate::compat::cpp_try!(self.reference_symbol(name));
        crate::compat::cpp_try!(vector::push(
            &mut self.program.aliases,
            ObjectAlias { object, target },
        ));
        Ok(())
    }
    pub(super) fn parse_equivalent_entry(&mut self) -> ParseResult<()> {
        let name =
            crate::compat::cpp_try!(self.expect_name(TokenKind::Global, b"equivalent entry"));
        let symbol = crate::compat::cpp_try!(self.reference_symbol(name));
        crate::compat::cpp_try!(self.expect(TokenKind::Equals, b"="));
        let name = crate::compat::cpp_try!(
            self.expect_name(TokenKind::Global, b"equivalent entry target")
        );
        let target = crate::compat::cpp_try!(self.reference_symbol(name));
        crate::compat::cpp_try!(vector::push(
            &mut self.program.equivalent_entries,
            EquivalentEntry { symbol, target },
        ));
        Ok(())
    }
    pub(super) fn parse_type(&mut self) -> ParseResult<Type> {
        let info = self.word(self.token());
        if info.word_class == WordClass::Type {
            crate::compat::cpp_try!(self.advance());
            let kind = TypeKind(info.value);
            return Ok(if kind == TypeKind::Ptr {
                self.program.pointer_type()
            } else {
                Type::scalar(kind)
            });
        }
        if self.at(TokenKind::Word)
            && self.token().length > 4
            && self.lexer.text(self.token())[..4] == *b"obj<"
        {
            let r#type = crate::compat::cpp_try!(self.parse_object_type(self.token()));
            crate::compat::cpp_try!(self.advance());
            return Ok(r#type);
        }
        self.fail(prefix_message!(b"unknown LowIR type: ", self.spelling(self.token())?).as_bytes())
    }
    pub(super) fn parse_object_type(&self, token: &Token) -> ParseResult<Type> {
        let text = &self.lexer.text(token)[4..];
        let length = text.len();
        let close = text.iter().position(|&c| c == b'>');
        let cross = text.iter().position(|&c| c == b'x');
        if close.is_none()
            || close.unwrap() + 1 != length
            || cross.is_none()
            || cross.unwrap() > close.unwrap()
        {
            return self
                .fail(prefix_message!(b"unknown LowIR type: ", self.spelling(token)?).as_bytes());
        }
        let close = close.unwrap();
        let cross = cross.unwrap();
        let bytes = crate::compat::cpp_try!(self.parse_positive(&text[..cross]));
        let align = crate::compat::cpp_try!(self.parse_positive(&text[cross + 1..close]));
        if !is_power_of_two(align) {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"object alignment is not a power of two",
                ))
                .as_bytes(),
            );
        }
        if align > bytes {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"object alignment exceeds size",))
                    .as_bytes(),
            );
        }
        if bytes >= 1u64 << 48 {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"object size is too large",))
                    .as_bytes(),
            );
        }
        Ok(Type::object(bytes, log2_of(align)))
    }
    // C++ (text, length) is the slice text.
    pub(super) fn parse_positive(&self, text: &[u8]) -> ParseResult<u64> {
        let length = text.len() as u32;
        let bytes = text;
        let mut value = 0u64;
        let mut valid = length > 0 && bytes[0] != b'0';
        let mut i = 0;
        while valid && i < length {
            let c = bytes[i as usize];
            if !c.is_ascii_digit() {
                valid = false;
            } else {
                let digit = (c - b'0') as u64;
                if value > (u64::MAX - digit) / 10 {
                    valid = false;
                } else {
                    value = value * 10 + digit;
                }
            }
            i += 1;
        }
        if !valid {
            return self.fail(
                prefix_message!(
                    b"invalid positive integer: ",
                    ByteString::from_bytes(bytes)?
                )
                .as_bytes(),
            );
        }
        Ok(value)
    }
    pub(super) fn parse_natural(&self, text: &[u8]) -> ParseResult<u64> {
        if text.len() == 1 && text[0] == b'0' {
            Ok(0)
        } else {
            self.parse_positive(text)
        }
    }
    pub(super) fn parse_span(&mut self, bytes: &mut u64, align_log2: &mut u32) -> ParseResult<()> {
        if !self.at(TokenKind::Number) {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"invalid bulk-memory span",))
                    .as_bytes(),
            );
        }
        let text = self.lexer.text(self.token());
        let length = self.token().length;
        let cross = text.iter().position(|&c| c == b'x');
        let bytes_length = cross.map_or(length, |n| n as u32);
        *bytes = crate::compat::cpp_try!(self.parse_positive(&text[..bytes_length as usize]));
        let mut align = 1;
        if let Some(cross) = cross {
            // length - bytes_length - 1 bytes follow the x.
            align = crate::compat::cpp_try!(self.parse_positive(&text[cross + 1..]));
        }
        if !is_power_of_two(align) {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"object alignment is not a power of two",
                ))
                .as_bytes(),
            );
        }
        *align_log2 = log2_of(align);
        crate::compat::cpp_try!(self.advance());
        Ok(())
    }
    pub(super) fn parse_constant(&mut self, context: TypeKind) -> ParseResult<Constant> {
        let mut constant = Constant {
            kind: ValueKind(0),
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let negative = crate::compat::cpp_try!(self.accept(TokenKind::Minus));
        let integer_context = integer_bits(context) != 0 || context == TypeKind::Ptr;
        let info = self.word(self.token());
        if info.word_class == WordClass::NamedLiteral {
            crate::compat::cpp_try!(self.advance());
            let named = NamedLiteral(info.value & ((1 << kNamedSuffixShift) - 1));
            let suffix = info.value >> kNamedSuffixShift;
            if named == NamedLiteral::Nullptr {
                if negative {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(b"expected literal",))
                            .as_bytes(),
                    );
                }
                constant.kind = ValueKind::Integer;
                constant.bits = integer_literal(0);
                return Ok(constant);
            }
            if integer_context {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(b"invalid floating literal",))
                        .as_bytes(),
                );
            }
            constant.kind = ValueKind::Float;
            constant.float_kind = if float_rank(context) != 0 {
                context
            } else if suffix == 1 {
                TypeKind::F32
            } else if suffix == 2 {
                TypeKind::F80
            } else {
                TypeKind::F64
            };
            let which = if named == NamedLiteral::Infinity {
                SpecialFloat::Infinity
            } else if named == NamedLiteral::QuietNaN {
                SpecialFloat::QuietNaN
            } else {
                SpecialFloat::SignalingNaN
            };
            constant.bits = special_float(constant.float_kind, which, negative);
            if which != SpecialFloat::Infinity
                && crate::compat::cpp_try!(self.accept(TokenKind::LParen))
            {
                let mut payload = Literal { low: 0, high: 0 };
                if !self.at(TokenKind::Number)
                    || is_floating_spelling(self.lexer.text(self.token()), self.token().length)
                    || !scan_integer_literal(
                        self.lexer.text(self.token()),
                        self.token().length,
                        false,
                        true,
                        &mut payload,
                    )
                    || payload.high != 0
                    || !nan_with_payload(
                        constant.float_kind,
                        which,
                        negative,
                        payload.low,
                        &mut constant.bits,
                    )
                {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(b"invalid NaN payload",))
                            .as_bytes(),
                    );
                }
                crate::compat::cpp_try!(self.advance());
                crate::compat::cpp_try!(self.expect(TokenKind::RParen, b")"));
            }
            return Ok(constant);
        }
        if !self.at(TokenKind::Number) {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"expected literal")).as_bytes(),
            );
        }
        let text = self.lexer.text(self.token());
        let length = self.token().length;
        if is_floating_spelling(text, length) {
            constant.kind = ValueKind::Float;
            if integer_context
                || !crate::compat::cpp_try!(scan_float_literal(
                    text,
                    length,
                    negative,
                    context,
                    &mut constant.float_kind,
                    &mut constant.bits,
                    &mut self.parser.scratch_,
                ))
            {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(b"invalid floating literal",))
                        .as_bytes(),
                );
            }
        } else if float_rank(context) != 0 {
            let mut value = Literal { low: 0, high: 0 };
            if !scan_integer_literal(text, length, negative, true, &mut value) {
                return self.fail(
                    prefix_message!(b"invalid integer literal: ", self.spelling(self.token())?)
                        .as_bytes(),
                );
            }
            constant.kind = ValueKind::Float;
            constant.float_kind = context;
            constant.bits = crate::compat::cpp_try!(integer_as_float(context, &value, negative));
            if crate::compat::cpp_try!(float_value(context, &constant.bits)).is_infinite() {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(b"invalid floating literal",))
                        .as_bytes(),
                );
            }
        } else {
            constant.kind = ValueKind::Integer;
            if !scan_integer_literal(
                text,
                length,
                negative,
                context == TypeKind::I128 || context == TypeKind::Void,
                &mut constant.bits,
            ) {
                return self.fail(
                    prefix_message!(b"invalid integer literal: ", self.spelling(self.token())?)
                        .as_bytes(),
                );
            }
        }
        crate::compat::cpp_try!(self.advance());
        Ok(constant)
    }
    pub(super) fn parse_small_integer(&mut self, what: &[u8]) -> ParseResult<i64> {
        let negative = crate::compat::cpp_try!(self.accept(TokenKind::Minus));
        let mut bits = Literal { low: 0, high: 0 };
        if !self.at(TokenKind::Number)
            || is_floating_spelling(self.lexer.text(self.token()), self.token().length)
            || !scan_integer_literal(
                self.lexer.text(self.token()),
                self.token().length,
                negative,
                false,
                &mut bits,
            )
        {
            return self.fail(message!(b"invalid ", what).as_bytes());
        }
        crate::compat::cpp_try!(self.advance());
        Ok(bits.low as i64)
    }
    pub(super) fn parse_debug_location(&mut self) -> ParseResult<DebugLocation> {
        if !self.at(TokenKind::Debug) {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"malformed !dbg(file, line, column) location",
                ))
                .as_bytes(),
            );
        }
        let debug = *self.token();
        if debug.debug_line == 0 || debug.debug_line > 0xffffffff {
            return self.fail(
                prefix_message!(
                    b"invalid positive integer: line of ",
                    self.spelling(&debug)?
                )
                .as_bytes(),
            );
        }
        if debug.debug_column == 0 || debug.debug_column > 0xffffffff {
            return self.fail(
                prefix_message!(
                    b"invalid positive integer: column of ",
                    self.spelling(&debug)?
                )
                .as_bytes(),
            );
        }
        if debug
            .debug_scope
            .wrapping_add(self.parser.scope_base_ as u64)
            > 0xffffffff
            || debug.debug_scope > 0xffffffff
        {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"debug scope is out of range",))
                    .as_bytes(),
            );
        }
        if debug.debug_scope != 0 && self.program.debug.is_null() {
            self.program
                .debug
                .reset(Some(crate::compat::cpp_try!(Owned::try_new_with(
                    DebugInfo::new,
                ))));
        }
        let location = DebugLocation {
            file: debug.debug_file,
            line: debug.debug_line as u32,
            column: debug.debug_column as u32,
            scope: if debug.debug_scope != 0 {
                (debug.debug_scope as u32).wrapping_add(self.parser.scope_base_)
            } else {
                0
            },
        };
        crate::compat::cpp_try!(self.advance());
        Ok(location)
    }
    pub(super) fn at_word(&self, spelling: &CStr) -> bool {
        let length = spelling.to_bytes().len();
        self.at(TokenKind::Word)
            && self.token().length as usize == length
            && self.lexer.text(self.token()) == spelling.to_bytes()
    }
    pub(super) fn parse_object_classes(&mut self, r#type: Option<Type>) -> ParseResult<u8> {
        if let Some(r#type) = r#type
            && !r#type.is_object()
            && r#type.kind() != TypeKind::I128
            && r#type.kind() != TypeKind::V128
        {
            return self.fail(
                ByteString::from_bytes(
                    b"classes metadata requires a direct object of matching size",
                )?
                .as_bytes(),
            );
        }
        let mut classes = 0;
        if self.at(TokenKind::Word) {
            classes = object_classes_from_spelling(
                self.lexer.text(self.token()),
                self.token().length as usize,
                r#type.map_or(0, object_classes_bytes),
                true,
            );
        }
        if classes == 0
            || r#type
                .is_some_and(|r#type| !valid_object_classes(r#type, classes, self.program.target))
        {
            return self.fail(ByteString::from_bytes(b"invalid classes metadata")?.as_bytes());
        }
        crate::compat::cpp_try!(self.advance());
        Ok(classes)
    }
    pub(super) fn parse_metadata(
        &mut self,
        context: MetadataContext,
        mut symbol: Option<&mut SymbolMetadata>,
        mut boundary: Option<&mut BoundaryMetadata>,
    ) -> ParseResult<()> {
        let mut seen = 0;
        while crate::compat::cpp_try!(self.accept(TokenKind::LBracket)) {
            loop {
                crate::compat::cpp_try!(self.parse_metadata_item(
                    context,
                    symbol.as_deref_mut(),
                    boundary.as_deref_mut(),
                    &mut seen
                ));
                if !crate::compat::cpp_try!(self.accept(TokenKind::Comma)) {
                    break;
                }
            }
            crate::compat::cpp_try!(self.expect(TokenKind::RBracket, b"]"));
        }
        if let Some(symbol) = &symbol
            && (symbol.facts.flags & SF_REPLACEABLE.0) != 0
            && symbol.facts.binding != SBM_WEAK
        {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"replaceable metadata requires binding=weak",
                ))
                .as_bytes(),
            );
        }
        Ok(())
    }
    pub(super) fn parse_metadata_item(
        &mut self,
        context: MetadataContext,
        symbol: Option<&mut SymbolMetadata>,
        boundary: Option<&mut BoundaryMetadata>,
        seen: &mut u64,
    ) -> ParseResult<()> {
        if !self.at(TokenKind::Word) {
            return self.fail(
                prefix_message!(
                    b"expected metadata key, got '",
                    self.spelling(self.token())?,
                    b"'"
                )
                .as_bytes(),
            );
        }
        let mut key = MetadataKey::Arity;
        if !self.find_key(self.token(), &mut key) || !(is_boundary_key(key) || is_symbol_key(key)) {
            return self.fail(
                prefix_message!(b"unknown symbol metadata: ", self.spelling(self.token())?)
                    .as_bytes(),
            );
        }
        crate::compat::cpp_try!(self.advance());
        crate::compat::cpp_try!(self.expect(TokenKind::Equals, b"="));
        let bit = key_bit(key);
        if (*seen & bit) != 0 {
            return self.fail(
                message!(
                    b"duplicate metadata key: ",
                    spelling_MetadataKey(key).to_bytes()
                )
                .as_bytes(),
            );
        }
        *seen |= bit;
        let on_global = context == MetadataContext::GlobalDeclaration
            || context == MetadataContext::GlobalDefinition;
        if is_boundary_key(key) {
            if on_global {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"function metadata on non-function",
                    ))
                    .as_bytes(),
                );
            }
            let Some(boundary) = boundary else {
                return self.fail(
                    ByteString::from_bytes(b"function metadata requires a signature")?.as_bytes(),
                );
            };
            if key == MetadataKey::ResultClasses {
                if !self.parser.result_classes_ || self.parser.result_type_.is_none() {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"result_classes metadata requires a boundary",
                        ))
                        .as_bytes(),
                    );
                }
                let classes =
                    crate::compat::cpp_try!(self.parse_object_classes(self.parser.result_type_));
                // *result_classes_: the boundary's result_classes.
                boundary.result_classes = classes;
                return Ok(());
            }
            if key == MetadataKey::ResultShape {
                if self
                    .parser
                    .result_type_
                    .is_none_or(|r#type| !r#type.is_object())
                {
                    return self.fail(
                        ByteString::from_bytes(b"aggregate result shape requires an object type")?
                            .as_bytes(),
                    );
                }
                if !self.at(TokenKind::Word)
                    || !aggregate_shape_from_spelling(
                        self.lexer.text(self.token()),
                        self.token().length as usize,
                        &mut boundary.result_shape,
                    )
                {
                    return self.fail(
                        ByteString::from_bytes(b"invalid aggregate result shape")?.as_bytes(),
                    );
                }
                crate::compat::cpp_try!(self.advance());
                return Ok(());
            }
            crate::compat::cpp_try!(self.parse_boundary_value(key, boundary));
            return Ok(());
        }
        if context == MetadataContext::CallSignature {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"symbol metadata on call signature",
                ))
                .as_bytes(),
            );
        }
        // The C++ dereferences symbol here: only CallSignature, refused
        // above, passes none.
        self.parse_symbol_value(key, context, symbol.unwrap())
    }
    pub(super) fn parse_boundary_value(
        &mut self,
        key: MetadataKey,
        boundary: &mut BoundaryMetadata,
    ) -> ParseResult<()> {
        let text = self.lexer.text(self.token());
        let length = self.token().length as usize;
        let word = self.at(TokenKind::Word);
        match key {
            MetadataKey::Arity => {
                if !word || !from_spelling_CallArityMode(text, length, &mut boundary.arity) {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(b"invalid arity metadata",))
                            .as_bytes(),
                    );
                }
            }
            MetadataKey::Effects => {
                if !word || !from_spelling_CallEffectsMode(text, length, &mut boundary.effects) {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"invalid effects metadata",
                        ))
                        .as_bytes(),
                    );
                }
            }
            MetadataKey::Unwind => {
                if !word || !from_spelling_CallUnwindMode(text, length, &mut boundary.unwind) {
                    return self.fail(
                        crate::compat::cpp_try!(
                            ByteString::from_bytes(b"invalid unwind metadata",)
                        )
                        .as_bytes(),
                    );
                }
            }
            MetadataKey::Repeatable | MetadataKey::NoAliasResult | MetadataKey::ThisReturn => {
                if !word || length != 3 || text != metadata_yes_spelling().to_bytes() {
                    return self.fail(
                        message!(
                            spelling_MetadataKey(key).to_bytes(),
                            b" metadata requires yes"
                        )
                        .as_bytes(),
                    );
                }
                if key == MetadataKey::Repeatable {
                    boundary.repeatable = true;
                } else if key == MetadataKey::ThisReturn {
                    boundary.this_return = true;
                } else {
                    boundary.noalias_result = true;
                }
            }
            _ => {
                if !word || !from_spelling_CallReturnMode(text, length, &mut boundary.returns) {
                    return self.fail(
                        crate::compat::cpp_try!(
                            ByteString::from_bytes(b"invalid return metadata",)
                        )
                        .as_bytes(),
                    );
                }
            }
        }
        crate::compat::cpp_try!(self.advance());
        Ok(())
    }
    pub(super) fn parse_symbol_value(
        &mut self,
        key: MetadataKey,
        context: MetadataContext,
        symbol: &mut SymbolMetadata,
    ) -> ParseResult<()> {
        let on_global = context == MetadataContext::GlobalDeclaration
            || context == MetadataContext::GlobalDefinition;
        match key {
            MetadataKey::Storage => {
                if !on_global {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"storage metadata on non-global",
                        ))
                        .as_bytes(),
                    );
                }
            }
            MetadataKey::TlsFor
            | MetadataKey::ForceInline
            | MetadataKey::InlineHint
            | MetadataKey::NoInline
            | MetadataKey::Cold
            | MetadataKey::NoBuiltin
                if on_global =>
            {
                let mut text = crate::compat::cpp_try!(ByteString::from_bytes(
                    spelling_MetadataKey(key).to_bytes(),
                ));
                crate::compat::cpp_try!(text.append(b" metadata requires a function"));
                return self.fail(text.as_bytes());
            }
            _ => (),
        }
        if key == MetadataKey::TlsFor {
            let name =
                crate::compat::cpp_try!(self.expect_name(TokenKind::Global, b"tls_for global"));
            symbol.tls_for = crate::compat::cpp_try!(self.reference_symbol(name));
            return Ok(());
        }
        if key == MetadataKey::Object && self.at(TokenKind::Global) {
            // The global's spelling with its sigil.
            let text = self.token().text.wrapping_sub(1);
            let length = self.token().length.wrapping_add(1);
            let text = self.lexer.bytes(text, length as usize);
            symbol.object = crate::compat::cpp_try!(self.program.names.intern_bytes(text));
            crate::compat::cpp_try!(self.advance());
            return Ok(());
        }
        if key == MetadataKey::Object && self.at(TokenKind::String) {
            if self.token().name == 0 {
                return self
                    .fail(ByteString::from_bytes(b"object name must not be empty")?.as_bytes());
            }
            symbol.object = self.token().name;
            crate::compat::cpp_try!(self.advance());
            return Ok(());
        }
        if !self.at(TokenKind::Word) {
            return self.fail(
                message!(
                    b"missing value after ",
                    spelling_MetadataKey(key).to_bytes()
                )
                .as_bytes(),
            );
        }
        let value = self.token();
        let text = self.lexer.text(value);
        let length = value.length as usize;
        match key {
            MetadataKey::Storage => {
                if !from_spelling_GlobalStorageMode(text, length, &mut symbol.facts.storage) {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"invalid global storage metadata",
                        ))
                        .as_bytes(),
                    );
                }
            }
            MetadataKey::Section => {
                for i in 0..value.length {
                    if !is_section_char(text[i as usize]) {
                        return self.fail(
                            crate::compat::cpp_try!(ByteString::from_bytes(
                                b"invalid section name",
                            ))
                            .as_bytes(),
                        );
                    }
                }
                symbol.section = value.name;
            }
            MetadataKey::Role => {
                if !from_spelling_SymbolRole(text, length, &mut symbol.facts.role) {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(b"invalid symbol role",))
                            .as_bytes(),
                    );
                }
                if is_global_role(symbol.facts.role) != on_global {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(if on_global {
                            b"function role on global"
                        } else {
                            b"invalid symbol role"
                        },))
                        .as_bytes(),
                    );
                }
            }
            MetadataKey::Linkage => {
                if !from_spelling_LanguageLinkageMode(text, length, &mut symbol.facts.linkage) {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"invalid linkage metadata",
                        ))
                        .as_bytes(),
                    );
                }
            }
            MetadataKey::Binding => {
                if !from_spelling_SymbolBindingMode(text, length, &mut symbol.facts.binding) {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"invalid binding metadata",
                        ))
                        .as_bytes(),
                    );
                }
            }
            MetadataKey::Visibility => {
                if !source_visibility(text, length, &mut symbol.facts.visibility) {
                    return self
                        .fail(ByteString::from_bytes(b"invalid symbol visibility")?.as_bytes());
                }
            }
            MetadataKey::Object => {
                symbol.object = value.name;
            }
            _ => {
                if value.length != 3 || text[..3] != *metadata_yes_spelling().to_bytes() {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"metadata flag must be yes",
                        ))
                        .as_bytes(),
                    );
                }
                if key == MetadataKey::NoBuiltin {
                    symbol.facts.no_builtin = true;
                } else {
                    symbol.facts.flags |= symbol_flag_of(key);
                }
            }
        }
        crate::compat::cpp_try!(self.advance());
        Ok(())
    }
    pub(super) fn parse_signature(
        &mut self,
        context: MetadataContext,
        symbol: Option<&mut SymbolMetadata>,
    ) -> ParseResult<SignatureId> {
        let position = self.here();
        self.parser.parameter_epoch_ = self.parser.parameter_epoch_.wrapping_add(1);
        let mut signature = Signature {
            first_parameter: self.program.parameters.len() as u32,
            parameter_count: 0,
            result: Type::scalar(TypeKind::Void),
            boundary: BoundaryMetadata::default(),
        };
        crate::compat::cpp_try!(self.expect(TokenKind::LParen, b"("));
        if !self.at(TokenKind::RParen) {
            loop {
                crate::compat::cpp_try!(self.parse_parameter(&mut signature));
                if !crate::compat::cpp_try!(self.accept(TokenKind::Comma)) {
                    break;
                }
            }
        }
        crate::compat::cpp_try!(self.expect(TokenKind::RParen, b")"));
        crate::compat::cpp_try!(self.expect(TokenKind::Arrow, b"->"));
        signature.result = crate::compat::cpp_try!(self.parse_type());
        let saved_result_classes = self.parser.result_classes_;
        let saved_result_type = self.parser.result_type_;
        // &signature.boundary.result_classes and &signature.result.
        self.parser.result_classes_ = true;
        self.parser.result_type_ = Some(signature.result);
        crate::compat::cpp_try!(self.parse_metadata(
            context,
            symbol,
            Some(&mut signature.boundary),
        ));
        self.parser.result_classes_ = saved_result_classes;
        self.parser.result_type_ = saved_result_type;
        crate::compat::cpp_try!(self.check_signature(&signature, position));
        Ok(crate::compat::cpp_try!(
            self.program.add_signature(&signature)
        ))
    }
    pub(super) fn parse_parameter(&mut self, signature: &mut Signature) -> ParseResult<()> {
        let mut parameter = Parameter {
            metadata: ParameterMetadata::default(),
            name: crate::compat::cpp_try!(self.expect_name(TokenKind::Temp, b"parameter name")),
            r#type: Type::scalar(TypeKind::Void),
        };
        if parameter.name as usize >= self.parser.parameter_marks_.len() {
            crate::compat::cpp_try!(vector::resize(
                &mut self.parser.parameter_marks_,
                self.program.names.size() as usize,
                0,
            ));
        }
        if self.parser.parameter_marks_[parameter.name as usize] == self.parser.parameter_epoch_ {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"duplicate parameter",)).as_bytes(),
            );
        }
        self.parser.parameter_marks_[parameter.name as usize] = self.parser.parameter_epoch_;
        crate::compat::cpp_try!(self.expect(TokenKind::Colon, b":"));
        parameter.r#type = crate::compat::cpp_try!(self.parse_type());
        if self.at(TokenKind::LBracket) {
            crate::compat::cpp_try!(self.parse_parameter_metadata(&mut parameter));
        }
        crate::compat::cpp_try!(vector::push(&mut self.program.parameters, parameter,));
        signature.parameter_count = signature.parameter_count.wrapping_add(1);
        Ok(())
    }
    pub(super) fn parse_parameter_metadata(
        &mut self,
        parameter: &mut Parameter,
    ) -> ParseResult<()> {
        crate::compat::cpp_try!(self.advance());
        let mut seen = 0;
        loop {
            if !self.at(TokenKind::Word) {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(b"invalid parameter metadata",))
                        .as_bytes(),
                );
            }
            let key = *self.token();
            crate::compat::cpp_try!(self.advance());
            crate::compat::cpp_try!(self.expect(TokenKind::Equals, b"="));
            let mut index = MetadataKey::Arity;
            if !self.find_key(&key, &mut index) || !is_parameter_key(index) {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(b"invalid parameter metadata",))
                        .as_bytes(),
                );
            }
            if index == MetadataKey::Pass {
                if !self.at(TokenKind::Word)
                    || !from_spelling_ParamPassingMode(
                        self.lexer.text(self.token()),
                        self.token().length as usize,
                        &mut parameter.metadata.pass,
                    )
                {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"invalid parameter pass metadata",
                        ))
                        .as_bytes(),
                    );
                }
                if !parameter.r#type.is_pointer() {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"non-direct passing requires ptr",
                        ))
                        .as_bytes(),
                    );
                }
            } else if index == MetadataKey::Alias {
                if !self.at(TokenKind::Word)
                    || !from_spelling_ParamAliasMode(
                        self.lexer.text(self.token()),
                        self.token().length as usize,
                        &mut parameter.metadata.alias,
                    )
                {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"invalid parameter metadata",
                        ))
                        .as_bytes(),
                    );
                }
                if !parameter.r#type.is_pointer() {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"alias metadata requires ptr",
                        ))
                        .as_bytes(),
                    );
                }
            } else if index == MetadataKey::ObjectBytes {
                if !self.at(TokenKind::Number) {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"expected positive integer",
                        ))
                        .as_bytes(),
                    );
                }
                parameter.metadata.object_bytes =
                    crate::compat::cpp_try!(self.parse_positive(self.lexer.text(self.token())));
                if !parameter.r#type.is_pointer() {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"object_bytes metadata requires ptr",
                        ))
                        .as_bytes(),
                    );
                }
            } else if index == MetadataKey::Shape {
                if !self.at(TokenKind::Word)
                    || !aggregate_shape_from_spelling(
                        self.lexer.text(self.token()),
                        self.token().length as usize,
                        &mut parameter.metadata.shape,
                    )
                {
                    return self.fail(
                        ByteString::from_bytes(b"invalid aggregate parameter shape")?.as_bytes(),
                    );
                }
                if !valid_parameter_shape(
                    parameter.r#type,
                    parameter.metadata.shape,
                    self.program.target,
                ) {
                    return self.fail(
                        ByteString::from_bytes(
                            b"aggregate parameter shape requires an object type",
                        )?
                        .as_bytes(),
                    );
                }
            }
            let bit = key_bit(index);
            if index == MetadataKey::Classes {
                if (seen & bit) != 0 {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"duplicate metadata key: classes",
                        ))
                        .as_bytes(),
                    );
                }
                seen |= bit;
                parameter.metadata.classes =
                    crate::compat::cpp_try!(self.parse_object_classes(Some(parameter.r#type)));
            } else {
                if (seen & bit) != 0 {
                    return self.fail(
                        prefix_message!(
                            b"duplicate metadata key: ",
                            ByteString::from_bytes(self.lexer.text(&key))?
                        )
                        .as_bytes(),
                    );
                }
                seen |= bit;
                crate::compat::cpp_try!(self.advance());
            }
            if !crate::compat::cpp_try!(self.accept(TokenKind::Comma)) {
                break;
            }
        }
        crate::compat::cpp_try!(self.expect(TokenKind::RBracket, b"]"));
        Ok(())
    }
    pub(super) fn check_signature(
        &self,
        signature: &Signature,
        position: Position,
    ) -> ParseResult<()> {
        if !valid_this_return(self.program, signature) {
            return self.parser.fail_at(position, ByteString::from_bytes(b"this_return requires a void boundary with a first pointer parameter on a supporting target")?.as_bytes());
        }
        let parameters = self.program.parameter_list(signature);
        for i in 0..signature.parameter_count {
            if parameters[i as usize].metadata.pass == PPM_INDIRECT_RESULT
                && (i != 0 || !signature.result.is_void())
            {
                return self.parser.fail_at(
                    position,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"invalid indirect result parameter",
                    ))
                    .as_bytes(),
                );
            }
            if parameters[i as usize].metadata.alias == PALM_EXCLUSIVE_RESULT
                && (parameters[i as usize].metadata.pass != PPM_INDIRECT_RESULT
                    || parameters[i as usize].metadata.object_bytes == 0)
            {
                return self.parser.fail_at(
                    position,
                    ByteString::from_bytes(
                        b"exclusive result alias requires bounded indirect result storage",
                    )?
                    .as_bytes(),
                );
            }
        }
        Ok(())
    }
}

impl Parser {
    // The body parse_body filled for function: C++ keeps its address. It is
    // the definition's own, or the one retain_assembly_function moved into
    // the assembly module, where the function's own is then null.
    fn literal_call_body<'p>(
        symbols: &[Symbol],
        functions: &'p mut [Function],
        assembly: &'p mut NullableOwned<AssemblyModule>,
        function: SymbolId,
    ) -> &'p mut FunctionBody {
        match functions[symbols[function as usize].detail as usize]
            .body
            .get_mut()
        {
            Some(body) => body,
            None => assembly
                .get_mut()
                .and_then(|module| {
                    module
                        .functions
                        .iter_mut()
                        .find(|retained| retained.symbol == function)
                })
                .and_then(|retained| retained.body.get_mut())
                .expect("the body of a parsed call"),
        }
    }
    fn resolve_call_literals(&mut self, program: &mut Program) -> ParseResult<()> {
        // A named parameter supplies the type of its numeric argument. Resolve
        // it after all declarations so inlining can substitute the passed bits.
        for pending in &self.calls_with_literals_ {
            // C++ holds the body and Program references together. The body
            // is reached through the Program here, so the call is copied out
            // for its boundary, and the body is borrowed again beside the
            // parameters; nothing between the two writes the Program.
            let call = Self::literal_call_body(
                &program.symbols,
                &mut program.functions,
                &mut program.assembly,
                pending.0,
            )
            .instructions[pending.1 as usize];
            let Some(signature) = program.call_signature(&call) else {
                continue;
            };
            let parameter_count = signature.parameter_count;
            let parameters = &program.parameters[signature.first_parameter as usize..];
            let body = Self::literal_call_body(
                &program.symbols,
                &mut program.functions,
                &mut program.assembly,
                pending.0,
            );
            let mut i = 0u32;
            while i < call.extra_count && i < parameter_count {
                let argument = &mut body.operands[call.extra_first.wrapping_add(i) as usize];
                let r#type = parameters[i as usize].r#type;
                if !argument.is_literal()
                    || argument.float_kind == r#type.kind()
                    || !r#type.is_float()
                {
                    i = i.wrapping_add(1);
                    continue;
                }
                // Each parsed literal operand has its own pool entry.
                let bits = &mut body.literals[argument.index as usize];
                *bits = if argument.is(ValueKind::Float) {
                    let value = crate::compat::cpp_try!(float_value(argument.float_kind, bits));
                    crate::compat::cpp_try!(float_literal(r#type.kind(), value))
                } else {
                    crate::compat::cpp_try!(integer_as_float(r#type.kind(), bits, false))
                };
                argument.kind = ValueKind::Float;
                argument.float_kind = r#type.kind();
                i = i.wrapping_add(1);
            }
        }
        Ok(())
    }
    pub fn finish(&mut self, program: &mut Program) -> ParseResult<()> {
        crate::compat::cpp_try!(self.finish_debug(program));
        let mut symbol = 0u32;
        while (symbol as usize) < program.symbols.len() {
            if (&program.symbols)[symbol as usize].kind == SymbolKind::Unresolved {
                return self.fail_at(
                    self.symbol_uses_[symbol as usize],
                    message!(
                        b"undefined top-level symbol: ",
                        program
                            .spelling_cstr((&program.symbols)[symbol as usize].name)
                            .to_bytes()
                    )
                    .as_bytes(),
                );
            }
            symbol = symbol.wrapping_add(1);
        }
        apply_legacy_roles(program);
        crate::compat::cpp_try!(self.resolve_call_literals(program));
        let mut diagnostic = Diagnostic::default();
        if crate::compat::cpp_try!(validate_program(program, &mut diagnostic)) {
            return Ok(());
        }
        let message = crate::compat::cpp_try!(describe(program, &diagnostic));
        if diagnostic.inst != kNoId {
            for body in &self.body_lines_ {
                if body.function == diagnostic.function {
                    return self.fail_at(
                        Position {
                            source: body.source,
                            line: self.inst_lines_
                                [body.first.wrapping_add(diagnostic.inst) as usize],
                        },
                        message.as_bytes(),
                    );
                }
            }
        }
        Err(Error::Failure(Failure {
            message: crate::compat::cpp_try!(ByteString::from_bytes(message.as_bytes(),)),
        }))
    }
}
