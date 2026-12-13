#![forbid(unsafe_code)]
//! Translation of dev/src/preprocess/preprocessor.cpp.

use super::arena_h::{ArenaNode, CoPool, MonotonicArena, MonotonicArenaStorage};
use super::c_float_pragmas_h::CFloatPragma;
use super::controlling_expression_h::{
    ControllingExpressionEvaluator, ControllingExpressionResult, MacroDefinitionQuery,
};
use super::embedded_resource_h::EmbeddedResource;
use super::feature_probes_h::{FeatureModes, IsProvidedFeature, LanguageFeatureMacros};
use super::flat_map_h::FlatMap;
use super::gnu_builtins_h::ProvidedBuiltinVersion;
use super::identifier_table_h::{Identifier, IdentifierTable, InternErrorKind};
use super::macro_definition_cpp::{MakeBuiltinMacro, WriteMacroDefinition};
use super::macro_definition_h::{BuiltinMacro, DefinitionFailure, MacroDefinitionParser};
use super::macro_expander_cpp::StableEmbedTokens;
use super::macro_expander_h::{
    ExpansionEnvironment, ExpansionFailure, ExpansionFailureKind, MacroExpander,
    MacroExpansionState,
};
use super::number_literal_h::{HasNumberSyntax, number_syntax};
use super::pp_lexer_h::{MacroSpellingScratch, PPLexer, PPLexerOptions};
use super::pp_token_cursor_h::{PPTokenCursor, PPTokenCursorBase};
use super::pp_token_h::*;
use super::preprocess_error_h::PreprocessError;
use super::preprocessor_h::*;
use super::preprocessor_names_h::PreprocessorNames;
use super::resource_embedding_cpp::{CopyTokens, EmbedOperand, LimitTokens};
use super::source_buffer_h::{SourceBuffer, SourceError, SourceFailure, SourceFailureKind};
use super::source_files_h::{
    FileIdentity, SourceFile, SourceFileHandle, SourceFiles, SourceFilesFailure, SourceInclusion,
    SourceLineState, kNoInclusion, kNoLocation,
};
use super::source_language_h::{CEdition, SourceLanguage};
use super::source_stack_h::{GuardState, SourceFrame, SourceFrameObserver, SourceStack};
use super::target_model_h::{self, WasmFunctionAttribute};
use super::text_literal_h::{SplitTextLiteral, TextLiteralParts};
use super::token_kind_h::TokenKind;
use super::visibility_pragma_h::VisibilityPragma;
use crate::compat::arena_slice::CompactBytes;
use crate::compat::bit_vector::BitVector;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::hash_map::{PathKey, UnorderedMap};
use crate::compat::ordered_map::OrderedMap;
use crate::compat::output_stream::OutputStream;
use crate::compat::owned::{MonotonicOwnedVec, Owned};
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::stream::InputStreamBuffer;
use crate::compat::{BadAlloc, vector};
use std::cell::{Cell, RefCell};
use std::ffi::CStr;
use std::ops::Range;

fn IsPunctuatorToken(token: &StablePPToken<'_>, kind: TokenKind) -> bool {
    token.kind() == PPTokenKind::PreprocessingOpOrPunc && IsPunctuator(token.punctuator(), kind)
}

fn AppendQuoted(text: &mut ByteString, contents: &ByteString) -> Result<(), StringError> {
    crate::compat::cpp_try!(text.push_back(b'"'));
    for &c in contents.as_bytes() {
        if c == b'"' || c == b'\\' {
            crate::compat::cpp_try!(text.push_back(b'\\'));
        }
        crate::compat::cpp_try!(text.push_back(c));
    }
    text.push_back(b'"')
}

fn CxxVersionMacro(edition: u8) -> &'static [u8] {
    match edition {
        20 => b"202002L",
        17 => b"201703L",
        14 => b"201402L",
        _ => b"201103L",
    }
}

fn TranslationOptions(options: &PreprocessorOptions) -> super::source_buffer_h::SourceTranslation {
    let c_line_endings = options.language == SourceLanguage::C;
    super::source_buffer_h::SourceTranslation {
        c_line_endings,
        spaced_splices: c_line_endings,
        trigraphs: match options.source_lex.trigraphs {
            SourceOption::Enabled => true,
            SourceOption::Disabled => false,
            SourceOption::Default => {
                !c_line_endings || (options.strict && options.c_edition < CEdition::C23)
            }
        },
    }
}

fn CVersionMacro(edition: CEdition) -> Option<&'static [u8]> {
    match edition {
        CEdition::C90 => None,
        CEdition::C95 => Some(b"199409L"),
        CEdition::C99 => Some(b"199901L"),
        CEdition::C11 => Some(b"201112L"),
        CEdition::C17 => Some(b"201710L"),
        CEdition::C23 => Some(b"202311L"),
    }
}

fn PredefinedText(
    options: &PreprocessorOptions,
    modes: &FeatureModes,
) -> Result<ByteString, StringError> {
    let mut text = ByteString::from_bytes(b"#define __CPPGM__ 201303L\n")?;
    if options.assembler {
        text.append(b"#define __ASSEMBLER__ 1\n")?;
    }
    if options.language == SourceLanguage::C {
        text.append(b"#define __STDC__ 1\n#define __BOOL_WIDTH__ 1\n")?;
        let width = crate::compat::decimal::unsigned(u64::from(target_model_h::bit_int_max_width))?;
        let mut line = width;
        line.insert_prefix(b"#define __BITINT_MAXWIDTH__ ")?;
        line.push_back(b'\n')?;
        text.append(line.as_bytes())?;
        if let Some(version) = CVersionMacro(options.c_edition) {
            text.append(b"#define __STDC_VERSION__ ")?;
            text.append(version)?;
            text.push_back(b'\n')?;
        }
        if options.c_edition >= CEdition::C23 {
            text.append(b"#define __CHAR8_TYPE__ unsigned char\n#define __STDC_EMBED_NOT_FOUND__ 0\n#define __STDC_EMBED_FOUND__ 1\n#define __STDC_EMBED_EMPTY__ 2\n")?;
        }
        if options.hosted {
            text.append(if options.c_edition < CEdition::C99 {
                b"#define __GNUC_GNU_INLINE__ 1\n"
            } else {
                b"#define __GNUC_STDC_INLINE__ 1\n"
            })?;
        }
    } else {
        let mut line = ByteString::from_bytes(b"#define __cplusplus ")?;
        line.append(CxxVersionMacro(options.cxx_edition))?;
        line.append(b"\n")?;
        text.append(line.as_bytes())?;
    }
    if target_model_h::is_darwin(options.target) {
        text.append(b"#define __STDC_NO_THREADS__ 1\n")?;
    }
    if options.strict {
        text.append(b"#define __STRICT_ANSI__ 1\n")?;
    }
    let freestanding = if options.language == SourceLanguage::C {
        options.c_freestanding
    } else {
        target_model_h::is_bare_wasm(options.target)
    };
    text.append(if freestanding {
        b"#define __STDC_HOSTED__ 0\n"
    } else {
        b"#define __STDC_HOSTED__ 1\n"
    })?;
    text.append(b"#define __x86_64__ 1\n#define __linux__ 1\n")?;
    crate::compat::cpp_try!(text.append(b"#define __CPPGM_AUTHOR__ "));
    crate::compat::cpp_try!(AppendQuoted(&mut text, &options.author));
    crate::compat::cpp_try!(text.append(b"\n#define __DATE__ "));
    crate::compat::cpp_try!(AppendQuoted(&mut text, &options.date));
    crate::compat::cpp_try!(text.append(b"\n#define __TIME__ "));
    crate::compat::cpp_try!(AppendQuoted(&mut text, &options.time));
    crate::compat::cpp_try!(text.append(b"\n"));
    if options.language != SourceLanguage::C {
        text.append(LanguageFeatureMacros(modes)?.as_bytes())?;
        if options.hosted && modes.exceptions {
            text.append(b"#define __EXCEPTIONS 1\n")?;
        }
        if options.hosted && modes.rtti {
            text.append(b"#define __GXX_RTTI 1\n")?;
        }
    }
    if options.hosted {
        text.append(b"#define __FLT_EVAL_METHOD__ 0\n")?;
    }
    if options.plain_char_unsigned {
        text.append(b"#define __CHAR_UNSIGNED__ 1\n")?;
    }
    if options.popcnt {
        text.append(b"#define __POPCNT__ 1\n")?;
    }
    if options.sse && (options.hosted || options.sse_level != 0) {
        text.append(b"#define __SSE__ 1\n")?;
    }
    if options.sse2 && (options.hosted || options.sse_level != 0) {
        text.append(b"#define __SSE2__ 1\n")?;
    }
    let features: [&[u8]; 4] = [b"__SSE3__", b"__SSSE3__", b"__SSE4_1__", b"__SSE4_2__"];
    for i in 0..options.sse_level {
        let mut line = ByteString::from_bytes(b"#define ")?;
        line.append(features[i as usize])?;
        line.append(b" 1\n")?;
        text.append(line.as_bytes())?;
    }
    if options.cxx_edition >= 17 {
        let mut line = ByteString::concat(
            b"#define __STDCPP_DEFAULT_NEW_ALIGNMENT__ ",
            crate::compat::decimal::unsigned(
                target_model_h::default_new_alignment(options.target) as u64,
            )?
            .as_bytes(),
        )?;
        line.append(
            b"UL\n#define __cpp_aligned_new 201606L\n#define __cpp_deduction_guides 201703L\n",
        )?;
        text.append(line.as_bytes())?;
    }
    Ok(text)
}

fn FileLiteral(name: &ByteString) -> Result<ByteString, StringError> {
    let mut text = crate::compat::cpp_try!(ByteString::from_bytes(b"\""));
    for &byte in name.as_bytes() {
        if byte == b'"' || byte == b'\\' {
            crate::compat::cpp_try!(text.push_back(b'\\'));
            crate::compat::cpp_try!(text.push_back(byte));
        } else if byte < 0x20 || byte == 0x7f {
            crate::compat::cpp_try!(text.append(&[
                b'\\',
                b'0' + (byte >> 6),
                b'0' + ((byte >> 3) & 7),
                b'0' + (byte & 7),
            ]));
        } else {
            crate::compat::cpp_try!(text.push_back(byte));
        }
    }
    crate::compat::cpp_try!(text.push_back(b'"'));
    Ok(text)
}

impl MacroDefinitionQuery for MacroQuery<'_, '_> {
    fn is_defined(&self, spelling: &[u8], length: u32) -> Result<bool, SourceFailure> {
        self.identifiers_
            .intern_borrowed(&spelling[..length as usize])
            .map(|p| !p.r#macro.is_null())
            .map_err(|e| match e.into_kind() {
                InternErrorKind::Allocation(e) => SourceFailure::Allocation(e),
                InternErrorKind::Limit(e) => SourceFailure::Limit(e),
            })
    }
}

impl<'env, 'tu> PreprocessorShared<'env, 'tu> {
    fn new(
        arena: MonotonicArena<'tu>,
        identifiers: &'env IdentifierTable<'tu>,
        names: &'env PreprocessorNames<'tu>,
        files: &'env SourceFiles<'tu>,
        macro_spelling: &'tu RefCell<MacroSpellingScratch>,
        visibility_pragma_stack: &'env RefCell<Vec<VisibilityPragma>>,
        options: &PreprocessorOptions,
    ) -> Self {
        let mut modes = options.modes;
        modes.language = options.cxx_edition;
        modes.c_edition = options.c_edition;
        modes.pedantic_errors = options.extension_warnings == ExtensionWarnings::Errors;
        let extension_warnings = if options.language == SourceLanguage::Cxx
            && options.strict
            && options.extension_warnings == ExtensionWarnings::Disabled
        {
            ExtensionWarnings::Pedantic
        } else {
            options.extension_warnings
        };
        let splice_errors = match options.source_lex.splice_errors {
            SourceOption::Default => options.source_lex.warnings_as_errors,
            SourceOption::Enabled => true,
            SourceOption::Disabled => false,
        };
        #[cfg(not(feature = "telemetry-off"))]
        let zero = 0;
        #[cfg(feature = "telemetry-off")]
        let zero = super::telemetry_h::Counter::from_value(0);
        Self {
            extension_group_changes_: RefCell::new(OrderedMap::new()),
            saved_extension_groups_: RefCell::new(Vec::new()),
            ignored_extension_groups_: Cell::new(0),
            suppress_warnings_: options.source_lex.suppress_warnings,
            warnings_as_errors_: options.source_lex.warnings_as_errors,
            warn_system_headers_: options.warn_system_headers,
            splice_errors_: splice_errors,
            extension_warnings_: extension_warnings,
            free_saved_macros_: Cell::new(None),
            saved_macros_: RefCell::new(FlatMap::new()),
            pack_stack_: RefCell::new(Vec::new()),
            pack_: Cell::new(0),
            finished_: Cell::new(false),
            guarded_skips_: Cell::new(zero),
            includes_: Cell::new(zero),
            skipped_directives_: Cell::new(zero),
            directives_: Cell::new(zero),
            line_tokens_: RefCell::new(Vec::new()),
            once_files_: RefCell::new(UnorderedMap::new()),
            skipped_sections_: RefCell::new(BitVector::new()),
            conditionals_: RefCell::new(Vec::new()),
            wasm_attributes_: target_model_h::is_wasm(options.target),
            modes_: modes,
            assembler_: options.assembler,
            hosted_: options.hosted,
            missing_headers_note_: RefCell::new(ByteString::new()),
            system_paths_: Cell::new(0),
            angle_paths_: Cell::new(0),
            embed_dependencies_: RefCell::new(Vec::new()),
            embed_paths_: RefCell::new(Vec::new()),
            include_paths_: RefCell::new(Vec::new()),
            builtin_end_: Cell::new(0),
            builtin_begin_: Cell::new(0),
            host_predefines_end_: Cell::new(0),
            host_predefines_begin_: Cell::new(0),
            command_line_end_: Cell::new(0),
            command_line_begin_: Cell::new(0),
            base_file_literal_: Cell::new(None),
            predefined_: Cell::new(None),
            current_file_: Cell::new(None),
            current_inclusion_: Cell::new(0),
            current_search_index_: Cell::new(-1),
            current_base_: Cell::new(0),
            macro_spelling_: macro_spelling,
            macro_state_: MacroExpansionState::default(),
            files_: files,
            names_: names,
            identifiers_: identifiers,
            arena_: arena,
            visibility_pragma_observer_: Cell::new(None),
            visibility_pragma_stack_: visibility_pragma_stack,
            visibility_pragma_: Cell::new(VisibilityPragma::default()),
            float_pragma_observer_: Cell::new(None),
        }
    }
}

impl<'env, 'tu> PreprocessorCore<'env, 'tu> {
    pub(super) fn evaluate_stable_embed_limit(
        &self,
        tokens: &StableEmbedTokens<'_, 'tu>,
        range: Range<usize>,
    ) -> Result<ControllingExpressionResult, ExpansionFailure> {
        let mut cursor = LimitTokens::new(tokens, range);
        self.evaluator_.evaluate_embed_limit_cursor(&mut cursor)
    }

    pub(super) fn run_embed<'s, 'e>(
        &self,
        source: &mut SourceStack<'s, 'tu>,
        expander: &mut MacroExpander<'e, 'tu>,
        directive: &StablePPToken<'tu>,
    ) -> Result<(), ExpansionFailure> {
        EmbedDirective {
            owner: self,
            source,
        }
        .run(expander, directive)
    }

    pub(super) fn assign_embed_source_directory(
        &self,
        path: &mut ByteString,
    ) -> Result<(), StringError> {
        let inclusion = self
            .shared_
            .files_
            .inclusion(self.shared_.current_inclusion_.get());
        let current = inclusion.entry_name().as_bytes();
        let slash = current.iter().rposition(|&byte| byte == b'/');
        path.assign(&current[..slash.map_or(0, |i| i + 1)])
    }

    pub(super) fn record_embed_dependency(
        &self,
        path: ByteString,
        location: u32,
    ) -> Result<(), BadAlloc> {
        let system = PreprocessorShared::in_system_header(self.shared_.position_fields(), location);
        vector::push(
            &mut self.shared_.embed_dependencies_.borrow_mut(),
            (path, system),
        )
    }
}

pub(super) struct EmbedDirective<'p, 's, 'e, 'env, 'tu> {
    owner: &'p PreprocessorCore<'env, 'tu>,
    source: &'s mut SourceStack<'e, 'tu>,
}

impl<'p, 's, 'e, 'env, 'tu> EmbedDirective<'p, 's, 'e, 'env, 'tu> {
    pub(super) fn owner(&self) -> &'p PreprocessorCore<'env, 'tu> {
        self.owner
    }

    pub(super) fn allow_embed_extension(&self, location: u32) -> Result<bool, ExpansionFailure> {
        PreprocessorShared::allow_c_extension(
            self.owner.shared_.position_fields(),
            location,
            CEdition::C23,
            c"#embed is a C23 extension",
        )
    }

    pub(super) fn read_embed_operand<'x>(
        &mut self,
        expander: &mut MacroExpander<'x, 'tu>,
    ) -> Result<(), ExpansionFailure> {
        self.source.request_header_name();
        let first = *self.source.next_in_line()?;
        self.owner.shared_.line_tokens_.borrow_mut().clear();
        if first.kind() == PPTokenKind::NewLine {
            return Ok(());
        }
        self.source.begin_line_input(Some(&first));
        expander.set_controlling_expression(true);
        expander.set_embed_operand(true);
        self.owner.read_replaced_line(self.source, expander)?;
        expander.set_embed_operand(false);
        expander.set_controlling_expression(false);
        self.source.end_line_input()?;
        Ok(())
    }

    pub(super) fn parse_embed_line(
        &mut self,
        location: u32,
    ) -> Result<EmbedOperand, ExpansionFailure> {
        let records = self.owner.shared_.line_tokens_.borrow();
        let tokens = StableEmbedTokens::from_records(&records);
        self.owner.parse_embed(&tokens, location)
    }

    pub(super) fn copy_embed_line_tokens(
        &mut self,
        range: Range<usize>,
    ) -> Result<Vec<StablePPToken<'tu>>, BadAlloc> {
        let records = self.owner.shared_.line_tokens_.borrow();
        CopyTokens(&records, range)
    }

    pub(super) fn install_embed_resource(&mut self, resource: Owned<EmbeddedResource<'tu>>) {
        self.source.embed(resource);
    }
}

/// The assembler borrows a preprocessor and consumes one token at a time.
pub struct AssemblyPreprocessor<'p, 'env, 'tu> {
    owner: &'p mut Preprocessor<'env, 'tu>,
}

pub struct AssemblyToken<'s> {
    token: StablePPToken<'s>,
}

impl AssemblyToken<'_> {
    pub fn kind(&self) -> PPTokenKind {
        self.token.kind()
    }
    pub fn flags(&self) -> u8 {
        self.token.flags()
    }
    pub fn punctuator(&self) -> u8 {
        self.token.punctuator()
    }
    pub fn is_empty(&self) -> bool {
        self.token.is_empty()
    }
    pub fn spelling(&self) -> &[u8] {
        self.token.spelling()
    }
}

impl<'p, 'env, 'tu> AssemblyPreprocessor<'p, 'env, 'tu> {
    pub fn new(owner: &'p mut Preprocessor<'env, 'tu>) -> Self {
        Self { owner }
    }

    pub fn next_token(&mut self) -> Result<AssemblyToken<'_>, ExpansionFailure> {
        let token = *self.owner.next_stable()?;
        Ok(AssemblyToken { token })
    }

    pub fn dependency_headers(
        &self,
        include_system: bool,
    ) -> Result<Vec<ByteString>, ExpansionFailure> {
        self.owner.dependency_headers(include_system)
    }

    pub fn describe_preprocess(
        &self,
        error: &PreprocessError,
    ) -> Result<ByteString, ExpansionFailure> {
        self.owner.describe_preprocess(error)
    }
}

pub fn with_assembly_input<T, E>(
    options: &PreprocessorOptions,
    path: &ByteString,
    input: Option<&mut StandardInput>,
    init_error: impl FnOnce(ExpansionFailure) -> E,
    run: impl FnOnce(&mut AssemblyPreprocessor<'_, '_, '_>) -> Result<T, E>,
) -> Result<T, E> {
    Preprocessor::with_preprocessor(options, path, input, init_error, |owner| {
        run(&mut AssemblyPreprocessor::new(owner))
    })
}

impl Preprocessor<'_, '_> {
    pub fn with_preprocessor<R, E>(
        options: &PreprocessorOptions,
        path: &ByteString,
        input: Option<&mut StandardInput>,
        init_error: impl FnOnce(ExpansionFailure) -> E,
        run: impl for<'env, 'tu> FnOnce(&mut Preprocessor<'env, 'tu>) -> Result<R, E>,
    ) -> Result<R, E> {
        Self::with_preprocessor_owned(
            options,
            path,
            input,
            init_error,
            &(),
            |mut preprocessor, ()| run(&mut preprocessor),
        )
    }

    /// The observer context lives outside this scope. Lending it for the
    /// same environment as the core lets the cursor and its consumer share
    /// observers without a pointer from either owner into the other.
    pub fn with_preprocessor_owned<R, E, T>(
        options: &PreprocessorOptions,
        path: &ByteString,
        input: Option<&mut StandardInput>,
        init_error: impl FnOnce(ExpansionFailure) -> E,
        context: &T,
        run: impl for<'env, 'tu> FnOnce(Preprocessor<'env, 'tu>, &'env T) -> Result<R, E>,
    ) -> Result<R, E> {
        // Declared before the arena so `visibility_pragma_stack` drops after
        // `arena_storage` (matching C++) and `&macro_spelling` outlives `'tu`
        // for `PPLexer<'tu>::capture_macro_spelling`; `macro_spelling`'s heap
        // buffer is released early by `PreprocessorShared::release_directive_buffers`.
        let visibility_pragma_stack = RefCell::new(Vec::new());
        let macro_spelling = RefCell::new(MacroSpellingScratch::default());
        let mut arena_storage = MonotonicArenaStorage::new();
        let mut file_pool = MonotonicOwnedVec::<SourceFile>::new();
        let arena = arena_storage.monotonic();
        let pool = CoPool::from_owned(&mut file_pool);

        // 1. IdentifierTable (allocates initial 1024 slots).
        let identifiers = match IdentifierTable::new_for_mode(
            arena,
            options.language,
            options.cxx_edition >= 20,
            options.c_edition,
            options.gnu_c(),
        ) {
            Ok(table) => table,
            Err(err) => return Err(init_error(ExpansionFailure::Allocation(err))),
        };
        // 2. PreprocessorNames (interns reserved directive/macro spellings).
        let names =
            match PreprocessorNames::new(&identifiers, options.language == SourceLanguage::C) {
                Ok(names) => names,
                Err(err) => return Err(init_error(ExpansionFailure::Intern(err))),
            };
        let files = SourceFiles::with_translation(pool, TranslationOptions(options));
        let shared = PreprocessorShared::new(
            arena,
            &identifiers,
            &names,
            &files,
            &macro_spelling,
            &visibility_pragma_stack,
            options,
        );
        let macro_query = MacroQuery::new(&identifiers);
        let positions = PreprocessorPositions::new(&shared);
        let mut evaluator = ControllingExpressionEvaluator::new(
            &macro_query,
            options.literals,
            options.plain_char_unsigned,
        );
        evaluator.set_conditional_escapes(options.gnu_c());
        evaluator.set_short_wchar(options.short_wchar);
        evaluator.set_cxx_edition(
            if options.language == SourceLanguage::C && options.c_edition >= CEdition::C23 {
                20
            } else {
                options.cxx_edition
            },
        );
        evaluator.set_true_keyword(
            options.language != SourceLanguage::C || options.c_edition >= CEdition::C23,
        );
        if options.diagnose_pre_c23_binary_literals() {
            evaluator.set_binary_literal_diagnostics(&positions);
        }
        let definition_parser =
            MacroDefinitionParser::new(arena, names.va_args, options.hosted, options.assembler);
        let core = PreprocessorCore {
            shared_: &shared,
            macro_query_: &macro_query,
            positions_: &positions,
            evaluator_: &evaluator,
            definition_parser_: &definition_parser,
        };
        let source = SourceStack::new(&files, &identifiers, arena, &names, &core);
        // 3. MacroExpander (allocates HideSets::new()).
        let expander =
            match MacroExpander::new(arena, &identifiers, &names, &core, &shared.macro_state_) {
                Ok(expander) => expander,
                Err(err) => return Err(init_error(err)),
            };

        let mut preprocessor = Preprocessor {
            cursor_base_: PreprocessorCursor {
                expander_: expander,
                source_: source,
                core_: &core,
                pragma_operator_: names.pragma_operator.as_ref(),
                base_: PPTokenCursorBase,
            },
            core_: &core,
        };
        // 4..6. embed_paths_, missing_headers_note_, source/expander options,
        // primary file, builtin macros, command-line/builtin/predefined buffers,
        // and include_paths_, in exact C++ allocation order.
        if let Err(err) = preprocessor.finish_init(options, path, input) {
            return Err(init_error(err));
        }
        run(preprocessor, context)
    }

    fn finish_init(
        &mut self,
        options: &PreprocessorOptions,
        path: &ByteString,
        input: Option<&mut StandardInput>,
    ) -> Result<(), ExpansionFailure> {
        let shared = self.core_.shared_;
        *shared.embed_paths_.borrow_mut() = vector::copy_strings(&options.embed_paths)?;
        *shared.missing_headers_note_.borrow_mut() =
            ByteString::from_bytes(options.missing_headers_note.as_bytes())?;
        {
            let config = &mut self.cursor_base_.source_;
            let expander = &mut self.cursor_base_.expander_;
            config.set_hosted(shared.hosted_);
            config.set_keep_comments(options.keep_comments);
            config.set_assembler(shared.assembler_);
            config.set_report_splices(
                options.source_lex.warn_spaced_splices && !options.source_lex.suppress_warnings,
            );
            config.set_conditional_escapes(options.gnu_c());
            config.set_cxx_edition(options.cxx_edition);
            expander.set_conditional_escapes(options.gnu_c());
            expander.set_cxx_edition(options.cxx_edition);
            let iso_c = options.language == SourceLanguage::C && options.strict;
            let unicode_literal_prefixes = !iso_c || options.c_edition >= CEdition::C11;
            config.set_unicode_literal_prefixes(unicode_literal_prefixes);
            expander.set_unicode_literal_prefixes(unicode_literal_prefixes);
            let c_edition = if options.language == SourceLanguage::C {
                options.c_edition
            } else {
                CEdition::C17
            };
            config.set_c_edition(c_edition);
            expander.set_c_edition(c_edition);
            config.set_line_comments(!options.iso_c_before_c99());
            let digraphs = !iso_c || options.c_edition >= CEdition::C95;
            config.set_digraphs(digraphs);
            expander.set_digraphs(digraphs);
            let separators = HasNumberSyntax(options.literals, number_syntax::Separators);
            let exponents = HasNumberSyntax(options.literals, number_syntax::HexFloat)
                && !options.iso_c_before_c99();
            config.set_number_syntax(separators, exponents);
            expander.set_binary_exponents(exponents);
            expander.set_digit_separators(separators);
            expander.set_hosted_recursion(shared.hosted_);
            expander.set_assembler(shared.assembler_);
        }
        let files = shared.files_;
        let primary = if let Some(input) = input {
            let mut text = ByteString::new();
            let mut byte = [0];
            // istreambuf_iterator consumes the buffer directly without
            // constructing an istream sentry or changing stream state.
            while input.getn(&mut byte) == Ok(1) {
                text.push_back(byte[0])?;
            }
            Some(files.add_text(ByteString::from_bytes(path.as_bytes())?, text)?)
        } else {
            crate::compat::cpp_try!(files.open_primary(path))
        };
        let Some(primary) = primary else {
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                0,
                c"cannot open the source file",
            ))
            .into());
        };
        crate::compat::cpp_try!(self.cursor_base_.source_.enter(
            primary,
            crate::compat::cpp_try!(ByteString::from_bytes(path.as_bytes())),
            0,
            -1,
            kNoLocation,
        ));
        crate::compat::cpp_try!(self.core_.define_builtin_macros());
        if !options.command_line.as_bytes().is_empty() {
            let file = crate::compat::cpp_try!(files.add_text(
                crate::compat::cpp_try!(ByteString::from_bytes(b"<command-line>")),
                crate::compat::cpp_try!(ByteString::from_bytes(options.command_line.as_bytes(),)),
            ));
            crate::compat::cpp_try!(self.cursor_base_.source_.enter(
                file,
                crate::compat::cpp_try!(ByteString::from_bytes(b"<command-line>")),
                0,
                -1,
                kNoLocation,
            ));
            let inclusion = self.cursor_base_.source_.current_inclusion_view();
            let begin = inclusion.base;
            let end = begin
                .wrapping_add(inclusion.file().buffer().size())
                .wrapping_add(1);
            shared.command_line_begin_.set(begin);
            shared.command_line_end_.set(end);
        }
        if !options.builtin_declarations.as_bytes().is_empty() {
            let file = crate::compat::cpp_try!(files.add_text(
                crate::compat::cpp_try!(ByteString::from_bytes(b"<built-in>")),
                crate::compat::cpp_try!(ByteString::from_bytes(
                    options.builtin_declarations.as_bytes(),
                )),
            ));
            crate::compat::cpp_try!(self.cursor_base_.source_.enter(
                file,
                crate::compat::cpp_try!(ByteString::from_bytes(b"<built-in>")),
                0,
                -1,
                kNoLocation,
            ));
            let inclusion = self.cursor_base_.source_.current_inclusion_view();
            let begin = inclusion.base;
            let end = begin
                .wrapping_add(inclusion.file().buffer().size())
                .wrapping_add(1);
            shared.builtin_begin_.set(begin);
            shared.builtin_end_.set(end);
        }
        let own = crate::compat::cpp_try!(PredefinedText(options, &shared.modes_));
        let contents = crate::compat::cpp_try!(ByteString::concat(
            own.as_bytes(),
            options.host_predefines.as_bytes(),
        ));
        let predefined = crate::compat::cpp_try!(files.add_text(
            crate::compat::cpp_try!(ByteString::from_bytes(b"<predefined>")),
            contents,
        ));
        shared.predefined_.set(Some(predefined));
        crate::compat::cpp_try!(self.cursor_base_.source_.enter(
            predefined,
            crate::compat::cpp_try!(ByteString::from_bytes(b"<predefined>")),
            0,
            -1,
            kNoLocation,
        ));
        if !options.host_predefines.as_bytes().is_empty() {
            let base = self.cursor_base_.source_.current_inclusion_view().base;
            shared
                .host_predefines_begin_
                .set(base.wrapping_add(own.len() as u32));
            shared.host_predefines_end_.set(
                base.wrapping_add(predefined.buffer().size())
                    .wrapping_add(1),
            );
        }
        let angle_paths = options.quote_include_paths.len();
        let system_paths = angle_paths + options.include_paths.len();
        shared.angle_paths_.set(angle_paths);
        shared.system_paths_.set(system_paths);
        let mut paths = shared.include_paths_.borrow_mut();
        paths
            .try_reserve_exact(system_paths + options.system_include_paths.len())
            .map_err(|_| BadAlloc)?;
        crate::compat::cpp_try!(vector::insert_strings(
            &mut paths,
            &options.quote_include_paths,
        ));
        crate::compat::cpp_try!(vector::insert_strings(&mut paths, &options.include_paths));
        crate::compat::cpp_try!(vector::insert_strings(
            &mut paths,
            &options.system_include_paths,
        ));
        Ok(())
    }

    pub fn dump_macros(&self, out: &mut dyn OutputStream) -> Result<(), BadAlloc> {
        self.core_.dump_macros(out)
    }

    pub fn trace_includes(
        &self,
        out: &mut StandardError<'_>,
        cout: &mut dyn OutputStream,
    ) -> Result<(), ExpansionFailure> {
        self.core_.trace_includes(out, cout)
    }

    pub fn dependency_headers(
        &self,
        include_system: bool,
    ) -> Result<Vec<ByteString>, ExpansionFailure> {
        self.core_.dependency_headers(include_system)
    }

    pub fn describe_preprocess(
        &self,
        error: &PreprocessError,
    ) -> Result<ByteString, ExpansionFailure> {
        self.core_.describe_preprocess(error)
    }

    pub fn describe_source(&self, error: &SourceError) -> Result<ByteString, ExpansionFailure> {
        self.core_.describe_source(error)
    }

    pub fn describe_location(
        &self,
        location: u32,
        message: &CStr,
    ) -> Result<ByteString, ExpansionFailure> {
        self.core_.describe_location(location, message)
    }

    pub fn counters(&self) -> PreprocessorCounters {
        self.core_
            .counters_with(self.cursor_base_.source_.tokens_read())
    }
}

impl Drop for Preprocessor<'_, '_> {
    fn drop(&mut self) {
        self.core_.shared_.release_directive_buffers();
        drop(std::mem::take(
            &mut *self.core_.definition_parser_.written_.borrow_mut(),
        ));
        drop(std::mem::take(
            &mut *self.core_.definition_parser_.parameters_.borrow_mut(),
        ));
        drop(std::mem::take(
            &mut *self.core_.definition_parser_.body_.borrow_mut(),
        ));
        {
            let mut state = self.core_.evaluator_.state_.borrow_mut();
            drop(std::mem::take(&mut state.pending_));
            drop(std::mem::take(&mut state.values_));
        }
    }
}

impl<'env, 'tu> PreprocessorCore<'env, 'tu> {
    pub(crate) fn dump_macros(&self, out: &mut dyn OutputStream) -> Result<(), BadAlloc> {
        let mut macros = Vec::new();
        self.shared_.identifiers_.current_macros(&mut macros)?;
        macros.sort_unstable_by(|a, b| a.name().spelling_cstr().cmp(b.name().spelling_cstr()));
        for definition in macros {
            WriteMacroDefinition(out, definition);
        }
        Ok(())
    }

    pub(crate) fn trace_includes(
        &self,
        out: &mut StandardError<'_>,
        cout: &mut dyn OutputStream,
    ) -> Result<(), ExpansionFailure> {
        let mut depths = Vec::new();
        let files = self.shared_.files_;
        // A parent is either absent or an earlier index in this same table.
        vector::resize(&mut depths, files.inclusion_count() as usize, 0)?;
        for i in 0..depths.len() {
            let inclusion = files.inclusion(i as u32);
            if inclusion.parent == kNoInclusion {
                continue;
            }
            let depth = depths[inclusion.parent as usize] + 1;
            depths[i] = depth;
            let dots = ByteString::from_count(depth, b'.')?;
            out.insert_bytes(cout, dots.as_bytes());
            out.insert_char(cout, b' ');
            out.insert_bytes(cout, inclusion.file().path().as_bytes());
            out.insert_char(cout, b'\n');
        }
        Ok(())
    }

    pub(crate) fn dependency_headers(
        &self,
        include_system: bool,
    ) -> Result<Vec<ByteString>, ExpansionFailure> {
        let mut headers = Vec::new();
        let mut seen = UnorderedMap::<PathKey, ()>::new();
        let files = self.shared_.files_;
        // Set nodes own copied keys and header strings have their own storage.
        for i in 0..files.inclusion_count() {
            let inclusion = files.inclusion(i);
            if inclusion.parent == kNoInclusion
                || (!include_system && inclusion.is_system(inclusion.base))
            {
                continue;
            }
            let path = inclusion.file().data().path();
            let count = seen.size();
            seen.emplace(path.as_bytes(), ())?;
            if seen.size() != count {
                vector::push_string_copy(&mut headers, path)?;
            }
        }
        for (path, system) in self.shared_.embed_dependencies_.borrow().iter() {
            if include_system || !system {
                let count = seen.size();
                seen.emplace(path.as_bytes(), ())?;
                if seen.size() != count {
                    vector::push_string_copy(&mut headers, path)?;
                }
            }
        }
        Ok(headers)
    }

    pub(super) fn define_builtin_macros(&self) -> Result<(), ExpansionFailure> {
        let arena = self.shared_.arena_;
        let define = |name: ArenaNode<'tu, Identifier>, kind| -> Result<(), BadAlloc> {
            let definition = MakeBuiltinMacro(arena, name, kind)?;
            name.set_link(|id| &id.r#macro, Some(definition));
            Ok(())
        };
        crate::compat::cpp_try!(define(self.shared_.names_.file, BuiltinMacro::File));
        crate::compat::cpp_try!(define(self.shared_.names_.line, BuiltinMacro::Line));
        crate::compat::cpp_try!(define(self.shared_.names_.counter, BuiltinMacro::Counter));
        crate::compat::cpp_try!(define(
            self.shared_.names_.has_cpp_attribute,
            BuiltinMacro::HasCppAttribute
        ));
        crate::compat::cpp_try!(define(
            self.shared_.names_.has_attribute,
            BuiltinMacro::HasAttribute
        ));
        if self.shared_.modes_.language == 0 {
            let define_c_probe = |spelling: &[u8], probe| -> Result<(), ExpansionFailure> {
                let name = self
                    .shared_
                    .identifiers_
                    .intern_node(spelling)
                    .map_err(ExpansionFailure::Intern)?;
                name.role
                    .set(super::preprocessor_names_h::IdentifierRole::ReservedMacroName.0);
                define(name, probe)?;
                Ok(())
            };
            define_c_probe(b"__has_c_attribute", BuiltinMacro::HasCAttribute)?;
            if self.shared_.modes_.c_edition >= CEdition::C23 {
                define_c_probe(b"__has_embed", BuiltinMacro::HasEmbed)?;
            }
        }
        if !self.shared_.hosted_ {
            return Ok(());
        }
        let name = self
            .shared_
            .identifiers_
            .intern_node(b"__BASE_FILE__")
            .map_err(ExpansionFailure::Intern)?;
        define(name, BuiltinMacro::BaseFile)?;
        const kHostedProbes: [(&[u8], BuiltinMacro); 11] = [
            (b"__has_include", BuiltinMacro::HasInclude),
            (b"__has_include_next", BuiltinMacro::HasIncludeNext),
            (b"__has_builtin", BuiltinMacro::HasBuiltin),
            (b"__has_feature", BuiltinMacro::HasFeature),
            (b"__has_extension", BuiltinMacro::HasExtension),
            (b"__has_warning", BuiltinMacro::HasWarning),
            (
                b"__has_declspec_attribute",
                BuiltinMacro::HasDeclspecAttribute,
            ),
            (
                b"__has_constexpr_builtin",
                BuiltinMacro::HasConstexprBuiltin,
            ),
            (b"__has_rmw_builtin", BuiltinMacro::HasRmwBuiltin),
            (b"__building_module", BuiltinMacro::BuildingModule),
            (b"__is_identifier", BuiltinMacro::IsIdentifier),
        ];
        for (spelling, probe) in kHostedProbes {
            let name = crate::compat::cpp_try!(
                self.shared_
                    .identifiers_
                    .intern_node(spelling)
                    .map_err(ExpansionFailure::Intern)
            );
            crate::compat::cpp_try!(define(name, probe));
        }
        Ok(())
    }

    pub(super) fn run_pragma_operator<'s, 'e>(
        &self,
        source: &mut SourceStack<'s, 'tu>,
        expander: &mut MacroExpander<'e, 'tu>,
        pragma: &StablePPToken<'tu>,
    ) -> Result<(), ExpansionFailure> {
        let location = pragma.begin();
        if !IsPunctuatorToken(
            crate::compat::cpp_try!(expander.next_from(source)),
            TokenKind::OP_LPAREN,
        ) {
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                location,
                c"_Pragma requires a parenthesized string literal",
            ))
            .into());
        }
        let literal = *crate::compat::cpp_try!(expander.next_from(source));
        let mut parts = TextLiteralParts {
            prefix: super::text_literal_h::EncodingPrefix::None,
            raw: false,
            quote: 0,
            body_begin: 0,
            body_end: 0,
            suffix_begin: 0,
        };
        let spelling = literal.spelling();
        if literal.kind() != PPTokenKind::StringLiteral
            || !SplitTextLiteral(spelling, literal.len(), &mut parts)
        {
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                location,
                c"_Pragma requires a parenthesized string literal",
            ))
            .into());
        }
        if !IsPunctuatorToken(
            crate::compat::cpp_try!(expander.next_from(source)),
            TokenKind::OP_RPAREN,
        ) {
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                location,
                c"_Pragma requires a parenthesized string literal",
            ))
            .into());
        }
        let mut text = ByteString::new();
        let mut i = parts.body_begin;
        while i < parts.body_end {
            let c = spelling[i as usize];
            if !parts.raw
                && c == b'\\'
                && i + 1 < parts.body_end
                && (spelling[i as usize + 1] == b'"' || spelling[i as usize + 1] == b'\\')
            {
                i += 1;
                crate::compat::cpp_try!(text.push_back(spelling[i as usize]));
                i += 1;
                continue;
            }
            crate::compat::cpp_try!(text.push_back(c));
            i += 1;
        }
        self.run_pragma(source, text.as_bytes(), text.len() as u32, location)
    }

    pub(super) fn run_pragma(
        &self,
        source: &mut SourceStack<'_, 'tu>,
        text: &[u8],
        length: u32,
        location: u32,
    ) -> Result<(), ExpansionFailure> {
        let buffer = crate::compat::cpp_try!(SourceBuffer::ForTokenText(crate::compat::cpp_try!(
            ByteString::from_bytes(&text[..length as usize])
        )));
        let options = PPLexerOptions {
            header_names_on_request: true,
            token_text: true,
            ..PPLexerOptions::default()
        };
        let mut lexer = crate::compat::cpp_try!(PPLexer::new(&buffer, &options));
        let data = buffer.data();
        let buffer_size = buffer.size() as usize;

        fn stabilize_pragma_token<'buf>(
            lexed: LexedPPToken<'_>,
            data: &'buf [u8],
            buffer_size: usize,
            dirty_bytes: &mut Vec<u8>,
        ) -> Result<(StablePPToken<'buf>, Option<Range<usize>>), ExpansionFailure> {
            let head = PPTokenHead {
                kind: lexed.kind,
                flags: lexed.flags,
                punctuator: lexed.punctuator,
                spelling_flags: lexed.spelling_flags,
                begin: lexed.begin,
                end: lexed.end,
            };
            let origin = lexed.origin;
            if lexed.length == 0 {
                return Ok((StablePPToken::new(head, b"", None, 0, origin), None));
            }
            let image = data.as_ptr();
            let addr = lexed.spelling.addr();
            if addr >= image.addr()
                && addr - image.addr() <= buffer_size
                && (lexed.length as usize) <= buffer_size - (addr - image.addr())
            {
                let offset = addr - image.addr();
                let slice = &data[offset..offset + lexed.length as usize];
                Ok((StablePPToken::new(head, slice, None, 0, origin), None))
            } else {
                let start = dirty_bytes.len();
                for &b in lexed.bytes() {
                    vector::push(dirty_bytes, b)?;
                }
                let end = dirty_bytes.len();
                Ok((
                    StablePPToken::new(head, b"", None, 0, origin),
                    Some(start..end),
                ))
            }
        }

        fn next_operand<'buf>(
            lexer: &mut PPLexer<'buf, '_>,
            data: &'buf [u8],
            buffer_size: usize,
            dirty_bytes: &mut Vec<u8>,
        ) -> Result<(StablePPToken<'buf>, Option<Range<usize>>), ExpansionFailure> {
            loop {
                let lexed =
                    crate::compat::cpp_try!(lexer.next_lexed().map_err(ExpansionFailure::Source));
                if lexed.kind != PPTokenKind::WhitespaceSequence {
                    return stabilize_pragma_token(lexed, data, buffer_size, dirty_bytes);
                }
            }
        }

        fn resolve<'s>(
            mut token: StablePPToken<'s>,
            dirty: Option<Range<usize>>,
            dirty_bytes: &'s [u8],
        ) -> StablePPToken<'s> {
            if let Some(range) = dirty {
                token.set_spelling(&dirty_bytes[range]);
            }
            token
        }

        let result = (|| -> Result<(), ExpansionFailure> {
            let mut dirty_bytes = Vec::new();
            let (first_tok, first_dirty) =
                next_operand(&mut lexer, data, buffer_size, &mut dirty_bytes)?;
            let first = resolve(first_tok, first_dirty, &dirty_bytes);
            if first.kind() == PPTokenKind::Identifier && first.spelling() == b"once" {
                crate::compat::cpp_try!(Self::mark_once_file(
                    self.shared_.current_file_.get().unwrap(),
                    &mut self.shared_.once_files_.borrow_mut()
                ));
            } else if first.kind() == PPTokenKind::Identifier && first.spelling() == b"pack" {
                let mut operands: Vec<StablePPToken<'_>> = Vec::new();
                let mut pack_dirty_bytes = Vec::new();
                let mut pack_dirty_spans: Vec<(usize, Range<usize>)> = Vec::new();
                loop {
                    let lexed = crate::compat::cpp_try!(
                        lexer.next_lexed().map_err(ExpansionFailure::Source)
                    );
                    if lexed.kind == PPTokenKind::EndOfFile {
                        break;
                    }
                    if lexed.kind != PPTokenKind::WhitespaceSequence
                        && lexed.kind != PPTokenKind::NewLine
                    {
                        let (tok, dirty) = stabilize_pragma_token(
                            lexed,
                            data,
                            buffer_size,
                            &mut pack_dirty_bytes,
                        )?;
                        if let Some(range) = dirty {
                            vector::push(&mut pack_dirty_spans, (operands.len(), range))?;
                        }
                        crate::compat::cpp_try!(vector::push(&mut operands, tok));
                    }
                }
                if pack_dirty_spans.is_empty() {
                    crate::compat::cpp_try!(self.apply_pack_pragma(&operands));
                } else {
                    let mut resolved = Vec::new();
                    resolved
                        .try_reserve_exact(operands.len())
                        .map_err(|_| BadAlloc)?;
                    resolved.extend_from_slice(&operands);
                    for (index, range) in pack_dirty_spans {
                        resolved[index].set_spelling(&pack_dirty_bytes[range]);
                    }
                    crate::compat::cpp_try!(self.apply_pack_pragma(&resolved));
                }
            } else if self.c_stdc_pragma(&first) {
                let mut stdc_dirty = Vec::new();
                let (name_tok, name_dirty) =
                    next_operand(&mut lexer, data, buffer_size, &mut stdc_dirty)?;
                let pragma = Self::c_float_pragma(&resolve(name_tok, name_dirty, &stdc_dirty));
                if pragma != CFloatPragma::None {
                    stdc_dirty.clear();
                    let (mode_tok, mode_dirty) =
                        next_operand(&mut lexer, data, buffer_size, &mut stdc_dirty)?;
                    let (end_tok, _) =
                        next_operand(&mut lexer, data, buffer_size, &mut stdc_dirty)?;
                    let mode = resolve(mode_tok, mode_dirty, &stdc_dirty);
                    self.apply_c_float_pragma(
                        pragma,
                        &mode,
                        matches!(
                            end_tok.kind(),
                            PPTokenKind::EndOfFile | PPTokenKind::NewLine
                        ),
                        location,
                    )?;
                }
            } else if Self::language_pragma_family(&first) {
                let mut lang_dirty = Vec::new();
                let (name_tok, name_dirty) =
                    next_operand(&mut lexer, data, buffer_size, &mut lang_dirty)?;
                let is_visibility = {
                    let name = resolve(name_tok, name_dirty.clone(), &lang_dirty);
                    Self::visibility_pragma_name(&name)
                };
                if is_visibility {
                    let mut vis_dirty = Vec::new();
                    let mut operands = [StablePPToken::end_of_file(0); 5];
                    let mut dirty_slots: [Option<Range<usize>>; 5] = [None, None, None, None, None];
                    let mut count = 0;
                    while count < operands.len() {
                        let (tok, dirty) =
                            next_operand(&mut lexer, data, buffer_size, &mut vis_dirty)?;
                        if matches!(tok.kind(), PPTokenKind::EndOfFile | PPTokenKind::NewLine) {
                            break;
                        }
                        operands[count] = tok;
                        dirty_slots[count] = dirty;
                        count += 1;
                    }
                    let resolved = [
                        resolve(operands[0], dirty_slots[0].clone(), &vis_dirty),
                        resolve(operands[1], dirty_slots[1].clone(), &vis_dirty),
                        resolve(operands[2], dirty_slots[2].clone(), &vis_dirty),
                        resolve(operands[3], dirty_slots[3].clone(), &vis_dirty),
                        resolve(operands[4], dirty_slots[4].clone(), &vis_dirty),
                    ];
                    self.apply_visibility_pragma(&resolved[..count])?;
                    return Ok(());
                }
                let (action_tok, action_dirty) =
                    next_operand(&mut lexer, data, buffer_size, &mut lang_dirty)?;
                let (warning_tok, warning_dirty) =
                    next_operand(&mut lexer, data, buffer_size, &mut lang_dirty)?;
                let name = resolve(name_tok, name_dirty, &lang_dirty);
                let action = resolve(action_tok, action_dirty, &lang_dirty);
                let warning = resolve(warning_tok, warning_dirty, &lang_dirty);
                self.apply_language_pragma(source, location, &name, &action, &warning)?;
            } else {
                let pragma = Self::macro_pragma(&first);
                if pragma != MacroPragma::None {
                    let mut macro_dirty = Vec::new();
                    let (open_tok, open_dirty) =
                        next_operand(&mut lexer, data, buffer_size, &mut macro_dirty)?;
                    let (name_tok, name_dirty) =
                        next_operand(&mut lexer, data, buffer_size, &mut macro_dirty)?;
                    let (close_tok, close_dirty) =
                        next_operand(&mut lexer, data, buffer_size, &mut macro_dirty)?;
                    let open = resolve(open_tok, open_dirty, &macro_dirty);
                    let name = resolve(name_tok, name_dirty, &macro_dirty);
                    let close = resolve(close_tok, close_dirty, &macro_dirty);
                    self.apply_macro_pragma(pragma, &open, &name, &close)?;
                }
            }
            Ok(())
        })();
        match result {
            Err(error) => match error.into_kind() {
                ExpansionFailureKind::Source(source) => match source.into_kind() {
                    SourceFailureKind::Lexical(_) => Ok(()),
                    other => Err(ExpansionFailure::Source(SourceFailure::throw(other))),
                },
                other => Err(ExpansionFailure::throw(other)),
            },
            other => other,
        }
    }

    #[inline(never)]
    pub(super) fn mark_once_file(
        file: SourceFileHandle<'tu>,
        once_files: &mut UnorderedMap<FileIdentity, ()>,
    ) -> Result<(), ExpansionFailure> {
        if file.has_identity() {
            crate::compat::cpp_try!(once_files.emplace(file.identity(), ()));
        }
        Ok(())
    }

    pub(super) fn base_file_literal(&self) -> Result<&'tu [u8], ExpansionFailure> {
        if let Some(cached) = self.shared_.base_file_literal_.get() {
            return Ok(cached.bytes());
        }
        let literal = {
            let inclusion = self.shared_.files_.inclusion(0);
            FileLiteral(inclusion.file().path())?
        };
        let bytes = self.shared_.arena_.copy_bytes_slice(literal.as_bytes())?;
        self.shared_
            .base_file_literal_
            .set(Some(CompactBytes::new(bytes)));
        Ok(bytes)
    }

    pub(super) fn builtin_version(
        &self,
        spelling: &[u8],
        length: u32,
        location: u32,
    ) -> Result<u32, ExpansionFailure> {
        const NOOP: &[u8] = b"__builtin_coro_noop";
        if !self.shared_.wasm_attributes_
            && length as usize == NOOP.len()
            && &spelling[..length as usize] == NOOP
            && PreprocessorShared::in_system_header(self.shared_.position_fields(), location)
            && self.macro_query_.is_defined(b"__GNUC__", 8)?
            && !self.macro_query_.is_defined(b"__clang__", 9)?
        {
            return Ok(0);
        }
        let c_source = self.shared_.modes_.language == 0;
        Ok(ProvidedBuiltinVersion(
            spelling,
            length,
            self.shared_.wasm_attributes_,
            self.shared_.modes_.language >= 20,
            c_source,
            c_source && self.shared_.modes_.c_edition >= CEdition::C23,
        ))
    }

    pub(crate) fn describe_preprocess(
        &self,
        error: &PreprocessError,
    ) -> Result<ByteString, ExpansionFailure> {
        PreprocessorShared::describe(
            self.shared_.position_fields(),
            error.location(),
            error.runtime_error.what(),
        )
    }

    pub(crate) fn describe_location(
        &self,
        location: u32,
        message: &CStr,
    ) -> Result<ByteString, ExpansionFailure> {
        PreprocessorShared::describe(self.shared_.position_fields(), location, message)
    }

    pub(crate) fn describe_source(
        &self,
        error: &SourceError,
    ) -> Result<ByteString, ExpansionFailure> {
        let base = self.shared_.current_base_.get();
        let size = self.shared_.current_file_.get().unwrap().buffer().size();
        PreprocessorShared::describe(
            self.shared_.position_fields(),
            base.wrapping_add(if error.offset() < size {
                error.offset()
            } else {
                size
            }),
            error.runtime_error.what(),
        )
    }

    pub(crate) fn counters_with(
        &self,
        source_tokens: super::telemetry_h::Counter,
    ) -> PreprocessorCounters {
        let directives = self.shared_.directives_.get();
        let skipped_directives = self.shared_.skipped_directives_.get();
        let includes = self.shared_.includes_.get();
        let guarded_skips = self.shared_.guarded_skips_.get();
        let files = self.shared_.files_;
        #[cfg(not(feature = "telemetry-off"))]
        let file_count = files.file_count() as u64;
        #[cfg(feature = "telemetry-off")]
        let file_count = super::telemetry_h::Counter::from_value(files.file_count() as u64);
        let source_bytes = files.bytes_read();
        let id_count = self.shared_.identifiers_.size() as u64;
        #[cfg(not(feature = "telemetry-off"))]
        let identifier_count = id_count;
        #[cfg(feature = "telemetry-off")]
        let identifier_count = super::telemetry_h::Counter::from_value(id_count);
        let reserved = self.shared_.arena_.bytes_reserved() as u64;
        #[cfg(not(feature = "telemetry-off"))]
        let arena_bytes = reserved;
        #[cfg(feature = "telemetry-off")]
        let arena_bytes = super::telemetry_h::Counter::from_value(reserved);
        let expansion = self.shared_.macro_state_.counters.get();
        PreprocessorCounters {
            source_tokens,
            directives,
            skipped_directives,
            includes,
            guarded_skips,
            files: file_count,
            source_bytes,
            identifiers: identifier_count,
            arena_bytes,
            expansion,
        }
    }
}

impl<'env, 'tu> PreprocessorCursor<'env, 'tu> {
    pub(crate) fn source_tokens_read(&self) -> super::telemetry_h::Counter {
        self.source_.tokens_read()
    }

    #[inline(always)]
    pub fn next_stable(&mut self) -> Result<&StablePPToken<'tu>, ExpansionFailure> {
        loop {
            let (kind, identifier) = {
                let token = crate::compat::cpp_try!(self.expander_.next_from(&mut self.source_));
                (token.kind(), token.identifier())
            };
            if kind == PPTokenKind::EndOfFile {
                if self.source_.at_directive() {
                    crate::compat::cpp_try!(
                        self.core_
                            .run_directive(&mut self.source_, &mut self.expander_)
                    );
                    continue;
                }
                if !self.core_.shared_.finished_.get() {
                    self.core_.shared_.finished_.set(true);
                    PreprocessorShared::report_spaced_splices(
                        self.core_.shared_.position_fields(),
                        self.source_.current(),
                    )?;
                    if let Some(location) = self
                        .core_
                        .shared_
                        .conditionals_
                        .borrow()
                        .last()
                        .map(|conditional| conditional.location)
                    {
                        return Err(crate::compat::cpp_try!(PreprocessError::new(
                            location,
                            c"unterminated conditional directive",
                        ))
                        .into());
                    }
                }
                return Ok(&self.expander_.current_);
            }
            if kind == PPTokenKind::Identifier
                && identifier.is_some_and(|id| std::ptr::eq(id, self.pragma_operator_))
            {
                let pragma = self.expander_.current_;
                crate::compat::cpp_try!(self.core_.run_pragma_operator(
                    &mut self.source_,
                    &mut self.expander_,
                    &pragma
                ));
                continue;
            }
            return Ok(&self.expander_.current_);
        }
    }
}

fn EarlierState<'s, 'tu>(
    inclusion: &'s SourceInclusion<'tu>,
    location: u32,
) -> Option<&'s SourceLineState> {
    // std::upper_bound: preserve comparison order, midpoint and live range.
    let mut first = 0;
    let mut count = inclusion.earlier.len();
    while count != 0 {
        let step = count / 2;
        let it = first + step;
        if !(location < inclusion.earlier[it].until) {
            first = it + 1;
            count -= step + 1;
        } else {
            count = step;
        }
    }
    inclusion.earlier.get(first)
}

impl<'env, 'tu> PreprocessorShared<'env, 'tu> {
    pub(super) fn file_of(
        this: PositionFields<'_, '_, '_>,
        location: u32,
    ) -> Result<ByteString, StringError> {
        let inclusion = this.inclusion_at(location);
        let state = EarlierState(&inclusion, location);
        ByteString::from_bytes(if let Some(state) = state {
            state.presumed_name.as_bytes()
        } else {
            inclusion.presumed_name.as_bytes()
        })
    }

    pub(super) fn in_system_header(this: PositionFields<'_, '_, '_>, location: u32) -> bool {
        this.inclusion_at(location).is_system(location)
    }

    pub(super) fn allow_cxx_extension(
        this: PositionFields<'_, '_, '_>,
        location: u32,
        edition: u8,
        message: &CStr,
        suppressible_in_headers: bool,
    ) -> Result<bool, ExpansionFailure> {
        // Disabled warnings return before querying positions.
        if this.extension_warnings() == ExtensionWarnings::Disabled {
            return Ok(true);
        }
        Ok(suppressible_in_headers
            && Self::allow_extension(this, location, Self::extension_group(edition), message)?)
    }

    pub(super) fn allow_c_extension(
        this: PositionFields<'_, '_, '_>,
        location: u32,
        edition: CEdition,
        message: &CStr,
    ) -> Result<bool, ExpansionFailure> {
        // The edition read precedes the optional diagnostic query.
        if this.modes().c_edition >= edition {
            return Ok(true);
        }
        Self::allow_gnu_c_extension(this, location, message)
    }

    pub(super) fn allow_gnu_c_extension(
        this: PositionFields<'_, '_, '_>,
        location: u32,
        message: &CStr,
    ) -> Result<bool, ExpansionFailure> {
        if this.extension_warnings() == ExtensionWarnings::Disabled {
            return Ok(true);
        }
        Self::allow_extension(this, location, 0, message)
    }

    pub(super) fn check_variadic_omission(
        this: PositionFields<'_, '_, '_>,
        invocation: &StablePPToken<'_>,
        definition: u32,
    ) -> Result<(), ExpansionFailure> {
        if this.modes().language != 0
            || this.modes().c_edition >= CEdition::C23
            || this.extension_warnings() == ExtensionWarnings::Disabled
        {
            return Ok(());
        }
        if !this.warn_system_headers()
            && ((invocation.flags() & kQuietSystemMacro) != 0
                || Self::in_system_header(this, definition))
        {
            return Ok(());
        }
        let message = c"omitting a variadic macro argument requires C23";
        if !Self::allow_c_extension(this, invocation.begin(), CEdition::C23, message)? {
            return Err(PreprocessError::new(invocation.begin(), message)?.into());
        }
        Ok(())
    }

    pub(super) fn diagnose_c23_literal_ucn(
        this: PositionFields<'_, '_, '_>,
        location: u32,
    ) -> Result<(), ExpansionFailure> {
        let message = c"a universal character name for a basic or control character in a literal requires C23";
        if !Self::allow_c_extension(this, location, CEdition::C23, message)? {
            return Err(PreprocessError::new(location, message)?.into());
        }
        Ok(())
    }

    pub(super) fn diagnose_c90_hex_float(
        this: PositionFields<'_, '_, '_>,
        location: u32,
    ) -> Result<(), ExpansionFailure> {
        let message = c"hexadecimal floating constants require C99";
        if !Self::allow_c_extension(this, location, CEdition::C99, message)? {
            return Err(PreprocessError::new(location, message)?.into());
        }
        Ok(())
    }

    pub(super) fn diagnose_c23_binary_literal(
        this: PositionFields<'_, '_, '_>,
        token: &PPToken,
    ) -> Result<(), ExpansionFailure> {
        let message = c"binary integer constants require C23";
        // Only token scalars are read. No producer demand occurs.
        if (token.flags & kQuietSystemMacro) == 0
            && !Self::allow_c_extension(this, token.begin, CEdition::C23, message)?
        {
            return Err(PreprocessError::new(token.begin, message)?.into());
        }
        Ok(())
    }

    fn allow_extension(
        this: PositionFields<'_, '_, '_>,
        location: u32,
        group: u8,
        message: &CStr,
    ) -> Result<bool, ExpansionFailure> {
        use std::io::Write;
        let (in_system, inclusion_base) = {
            let inclusion = this.inclusion_at(location);
            (inclusion.is_system(location), inclusion.base)
        };
        if !this.warn_system_headers() && in_system {
            return Ok(true);
        }
        if group != 0 {
            let changes = this.extension_group_changes();
            if let Some((first, groups)) = changes.floor_entry(&location)
                && first >= inclusion_base
                && (*groups & group) != 0
            {
                return Ok(true);
            }
        }
        if this.extension_warnings() == ExtensionWarnings::Errors {
            return Ok(false);
        }
        let text = crate::compat::cpp_try!(Self::describe(this, location, message));
        let mut err = std::io::stderr().lock();
        crate::compat::standard_streams::flush_c_standard_output();
        let _ = err.write_all(text.as_bytes());
        crate::compat::standard_streams::flush_c_standard_output();
        let _ = err.write_all(b"\n");
        Ok(true)
    }

    pub(super) fn line_of(
        this: PositionFields<'_, '_, '_>,
        location: u32,
    ) -> Result<u64, BadAlloc> {
        // physical_line mutates only the file's interior line cache.
        let inclusion = this.inclusion_at(location);
        let state = EarlierState(&inclusion, location);
        let line = crate::compat::cpp_try!(
            inclusion
                .file()
                .physical_line(location.wrapping_sub(inclusion.base))
        ) as i64
            + if let Some(state) = state {
                state.line_delta
            } else {
                inclusion.line_delta
            };
        Ok(if line < 1 { 1 } else { line as u64 })
    }

    pub(super) fn column_of(
        this: PositionFields<'_, '_, '_>,
        location: u32,
    ) -> Result<u64, BadAlloc> {
        // Clamp before physical_column exactly as the original source does.
        let inclusion = this.inclusion_at(location);
        let mut offset = location.wrapping_sub(inclusion.base);
        if offset > inclusion.file().buffer().size() {
            offset = inclusion.file().buffer().size();
        }
        Ok(crate::compat::cpp_try!(inclusion.file().physical_column(offset)) as u64)
    }

    pub(super) fn presumed_line(
        this: PositionFields<'_, '_, '_>,
        location: u32,
    ) -> Result<u64, ExpansionFailure> {
        let inclusion = this.inclusion_at(location);
        let line = crate::compat::cpp_try!(
            inclusion
                .file()
                .physical_line(location.wrapping_sub(inclusion.base))
        ) as i64
            + inclusion.line_delta;
        Ok(if line < 1 { 1 } else { line as u64 })
    }

    pub(super) fn presumed_file_literal<'a>(
        this: PositionFields<'_, '_, 'a>,
        arena: MonotonicArena<'a>,
        location: u32,
    ) -> Result<&'a [u8], ExpansionFailure> {
        let inclusion = this.inclusion_at(location);
        if let Some(cached) = inclusion.file_literal.get() {
            return Ok(cached.bytes());
        }
        let literal = crate::compat::cpp_try!(FileLiteral(&inclusion.presumed_name));
        let bytes = crate::compat::cpp_try!(arena.copy_bytes_slice(literal.as_bytes()));
        inclusion.file_literal.set(Some(CompactBytes::new(bytes)));
        Ok(bytes)
    }

    pub(super) fn has_feature(
        modes: &FeatureModes,
        spelling: &[u8],
        length: u32,
        extension: bool,
    ) -> Result<bool, ExpansionFailure> {
        Ok(crate::compat::cpp_try!(IsProvidedFeature(
            spelling, length, modes, extension,
        )))
    }

    pub(super) fn has_target_attribute(
        wasm_attributes: bool,
        spelling: &[u8],
        length: u32,
    ) -> Result<bool, ExpansionFailure> {
        Ok(wasm_attributes
            && target_model_h::wasm_function_attribute(spelling, length as usize)
                != WasmFunctionAttribute::None)
    }

    pub(super) fn report_spaced_splices(
        this: PositionFields<'_, '_, '_>,
        frame: &SourceFrame<'_>,
    ) -> Result<(), ExpansionFailure> {
        use std::io::Write;
        let system_from = this.files().inclusion(frame.inclusion).system_from;
        for index in 0..frame.spaced_splices.len() {
            let offset = frame.spaced_splices.at(index);
            let location = frame.base.wrapping_add(offset);
            if !this.warn_system_headers() && location >= system_from {
                continue;
            }
            if this.splice_errors() {
                return Err(PreprocessError::new(
                    location,
                    c"backslash and newline separated by space [-Wbackslash-newline-escape]",
                )?
                .into());
            }
            let text = Self::describe(
                this,
                location,
                c"warning: backslash and newline separated by space [-Wbackslash-newline-escape]",
            )?;
            let mut err = std::io::stderr().lock();
            let _ = std::io::stdout().flush();
            let _ = err.write_all(text.as_bytes());
            let _ = std::io::stdout().flush();
            let _ = err.write_all(b"\n");
        }
        Ok(())
    }

    pub(super) fn describe(
        this: PositionFields<'_, '_, '_>,
        mut location: u32,
        message: &CStr,
    ) -> Result<ByteString, ExpansionFailure> {
        if this.files().inclusion_count() == 0 {
            return Ok(crate::compat::cpp_try!(ByteString::from_bytes(
                message.to_bytes(),
            )));
        }
        let (offset, file, mut parent, mut included_at) = {
            let inclusion = this.inclusion_at(location);
            let mut offset = location.wrapping_sub(inclusion.base);
            if offset > inclusion.file().buffer().size() {
                offset = inclusion.file().buffer().size();
            }
            location = inclusion.base.wrapping_add(offset);
            (
                offset,
                inclusion.file(),
                inclusion.parent,
                inclusion.included_at,
            )
        };
        let mut text = crate::compat::stream::DiagnosticStream::new();
        text.insert(crate::compat::cpp_try!(Self::file_of(this, location)).as_bytes());
        text.insert(b":");
        text.insert_size(crate::compat::cpp_try!(Self::line_of(this, location)) as usize);
        text.insert(b":");
        text.insert_size(crate::compat::cpp_try!(file.physical_column(offset)) as usize);
        text.insert(b": ");
        text.insert(message.to_bytes());
        while parent != kNoInclusion {
            let directive = included_at;
            text.insert(b"\nnote: included from ");
            text.insert(crate::compat::cpp_try!(Self::file_of(this, directive)).as_bytes());
            text.insert(b":");
            text.insert_size(crate::compat::cpp_try!(Self::line_of(this, directive)) as usize);
            let next = this.files().inclusion(parent);
            parent = next.parent;
            included_at = next.included_at;
        }
        Ok(crate::compat::cpp_try!(text.str()))
    }
}

impl<'tu> SourceFrameObserver<'tu> for PreprocessorShared<'_, 'tu> {
    fn leaving_file(&self, frame: &SourceFrame<'tu>) -> Result<(), ExpansionFailure> {
        Self::report_spaced_splices(self.position_fields(), frame)?;
        {
            let conditionals = self.conditionals_.borrow();
            if conditionals.len() != frame.conditional_depth {
                return Err(crate::compat::cpp_try!(PreprocessError::new(
                    conditionals.last().unwrap().location,
                    c"unterminated conditional directive",
                ))
                .into());
            }
        }
        if frame.guard_state.get() == GuardState::Closed {
            frame.file.set_guard(frame.guard.get());
        }
        if frame.extension_warnings_on_entry.get() != self.ignored_extension_groups_.get() {
            let included_at = self.files_.inclusion(frame.inclusion).included_at;
            if included_at != kNoLocation {
                self.extension_group_changes_.borrow_mut().insert(
                    included_at.wrapping_add(1),
                    self.ignored_extension_groups_.get(),
                    true,
                )?;
            }
        }
        Ok(())
    }
}

impl<'tu> SourceFrameObserver<'tu> for PreprocessorCore<'_, 'tu> {
    fn leaving_file(&self, frame: &SourceFrame<'tu>) -> Result<(), ExpansionFailure> {
        self.shared_.leaving_file(frame)
    }

    fn current_frame_changed(&self, frame: Option<&SourceFrame<'tu>>) {
        if let Some(frame) = frame {
            self.shared_.current_file_.set(Some(frame.file));
            self.shared_.current_inclusion_.set(frame.inclusion);
            self.shared_.current_search_index_.set(frame.search_index);
            self.shared_.current_base_.set(frame.base);
        } else {
            self.shared_.current_file_.set(None);
        }
    }

    fn continue_macro_arguments(
        &self,
        source: &mut SourceStack<'_, 'tu>,
    ) -> Result<bool, ExpansionFailure> {
        PreprocessorCore::continue_macro_arguments_with(self, source)
    }
}

impl LineTokens<'_, '_, '_, '_, '_> {
    pub(super) fn check_va_opt_at(&self, location: u32) -> Result<(), ExpansionFailure> {
        let this = self.core().shared_.position_fields();
        if this.modes().language == 0 {
            if !PreprocessorShared::allow_c_extension(
                this,
                location,
                CEdition::C23,
                c"__VA_OPT__ is a C23 extension",
            )? {
                return Err(PreprocessError::new(location, c"__VA_OPT__ requires C23")?.into());
            }
        } else if this.modes().language < 20
            && !PreprocessorShared::allow_cxx_extension(
                this,
                location,
                20,
                c"__VA_OPT__ is a C++20 extension",
                true,
            )?
        {
            return Err(PreprocessError::new(location, c"__VA_OPT__ requires C++20")?.into());
        }
        Ok(())
    }
}

impl<'tu> ExpansionEnvironment<'tu> for PreprocessorCore<'_, 'tu> {
    fn check_variadic_omission(
        &self,
        invocation: &StablePPToken<'tu>,
        definition: u32,
    ) -> Result<(), ExpansionFailure> {
        PreprocessorShared::check_variadic_omission(
            self.shared_.position_fields(),
            invocation,
            definition,
        )
    }

    fn presumed_line(&self, location: u32) -> Result<u64, ExpansionFailure> {
        PreprocessorShared::presumed_line(self.shared_.position_fields(), location)
    }

    fn presumed_file_literal(&self, location: u32) -> Result<&'tu [u8], ExpansionFailure> {
        PreprocessorShared::presumed_file_literal(
            self.shared_.position_fields(),
            self.shared_.arena_,
            location,
        )
    }

    fn base_file_literal(&self) -> Result<&'tu [u8], ExpansionFailure> {
        PreprocessorCore::base_file_literal(self)
    }

    fn can_include(
        &self,
        name: &ByteString,
        angle: bool,
        next: bool,
    ) -> Result<bool, ExpansionFailure> {
        PreprocessorCore::can_include(self, name, angle, next)
    }

    fn has_embed(
        &self,
        operand: StableEmbedTokens<'_, 'tu>,
        location: u32,
    ) -> Result<u32, ExpansionFailure> {
        self.check_embed(&operand, location)
    }

    fn has_feature(
        &self,
        spelling: &[u8],
        length: u32,
        extension: bool,
    ) -> Result<bool, ExpansionFailure> {
        PreprocessorShared::has_feature(&self.shared_.modes_, spelling, length, extension)
    }

    fn builtin_version(
        &self,
        spelling: &[u8],
        length: u32,
        location: u32,
    ) -> Result<u32, ExpansionFailure> {
        PreprocessorCore::builtin_version(self, spelling, length, location)
    }

    fn has_target_attribute(&self, spelling: &[u8], length: u32) -> Result<bool, ExpansionFailure> {
        PreprocessorShared::has_target_attribute(self.shared_.wasm_attributes_, spelling, length)
    }

    fn continue_macro_arguments(&self) -> Result<bool, ExpansionFailure> {
        Ok(false)
    }
}

impl PPTokenCursor<ExpansionFailure> for PreprocessorCursor<'_, '_> {
    #[inline(always)]
    fn next(&mut self) -> Result<&PPToken, ExpansionFailure> {
        Ok(crate::compat::cpp_try!(self.next_stable()).as_raw())
    }
}

impl SourcePositions for PreprocessorPositions<'_, '_> {
    fn file_of(&self, location: u32) -> Result<ByteString, StringError> {
        PreprocessorShared::file_of(self.fields(), location)
    }
    fn line_of(&self, location: u32) -> Result<u64, BadAlloc> {
        PreprocessorShared::line_of(self.fields(), location)
    }
    fn column_of(&self, location: u32) -> Result<u64, BadAlloc> {
        PreprocessorShared::column_of(self.fields(), location)
    }
    fn in_system_header(&self, location: u32) -> bool {
        PreprocessorShared::in_system_header(self.fields(), location)
    }
    fn allow_cxx_extension(
        &self,
        location: u32,
        edition: u8,
        message: &CStr,
        suppressible_in_headers: bool,
    ) -> Result<bool, ExpansionFailure> {
        PreprocessorShared::allow_cxx_extension(
            self.fields(),
            location,
            edition,
            message,
            suppressible_in_headers,
        )
    }
    fn allow_c_extension(
        &self,
        location: u32,
        edition: CEdition,
        message: &CStr,
    ) -> Result<bool, ExpansionFailure> {
        PreprocessorShared::allow_c_extension(self.fields(), location, edition, message)
    }
    fn allow_gnu_c_extension(
        &self,
        location: u32,
        message: &CStr,
    ) -> Result<bool, ExpansionFailure> {
        PreprocessorShared::allow_gnu_c_extension(self.fields(), location, message)
    }
    fn diagnose_c23_literal_ucn(&self, location: u32) -> Result<(), ExpansionFailure> {
        PreprocessorShared::diagnose_c23_literal_ucn(self.fields(), location)
    }
    fn diagnose_c23_binary_literal(&self, token: &PPToken) -> Result<(), ExpansionFailure> {
        PreprocessorShared::diagnose_c23_binary_literal(self.fields(), token)
    }
    fn diagnose_c90_hex_float(&self, location: u32) -> Result<(), ExpansionFailure> {
        PreprocessorShared::diagnose_c90_hex_float(self.fields(), location)
    }
}

impl From<StringError> for ExpansionFailure {
    fn from(e: StringError) -> Self {
        Self::String(e)
    }
}
impl From<SourceFailure> for ExpansionFailure {
    fn from(e: SourceFailure) -> Self {
        Self::Source(e)
    }
}
impl From<SourceFilesFailure> for ExpansionFailure {
    fn from(e: SourceFilesFailure) -> Self {
        Self::Files(e)
    }
}
impl From<PreprocessError> for ExpansionFailure {
    fn from(e: PreprocessError) -> Self {
        Self::Preprocess(e)
    }
}
impl From<DefinitionFailure> for ExpansionFailure {
    fn from(e: DefinitionFailure) -> Self {
        match e {
            DefinitionFailure::Allocation(e) => Self::Allocation(e),
            DefinitionFailure::Preprocess(e) => Self::Preprocess(e),
            DefinitionFailure::Source(e) => Self::Source(e),
            DefinitionFailure::Expansion(e) => e,
        }
    }
}
