use super::lowir_argument_facts_h::object_classes_bytes;
use super::lowir_assembly_writer_h::{append_assembly_definitions, append_assembly_reference};
use super::lowir_instruction_h::*;
use super::lowir_literals_h::*;
use super::lowir_local_names_h::LocalNames;
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::*;
use super::lowir_text_writer_h::DefinitionStream;
use super::lowir_types_h::*;
use super::target_model_h as target_model;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::{stdio, vector};
use std::ffi::CStr;

#[derive(Clone, Copy)]
struct Spelled {
    text: &'static CStr,
    length: u32,
}
// C++'s template type E becomes a const-evaluated vocabulary selector: stable
// Rust cannot call a spelling function pointer/trait method in const evaluation.
enum SpellingVocabulary {
    Opcode,
    UnaryOp,
    BinaryOp,
    ComparePredicate,
    ConvertOp,
}
struct SpelledTable<const N: usize> {
    entries: [Spelled; N],
}
impl<const N: usize> SpelledTable<N> {
    const fn new(vocabulary: SpellingVocabulary) -> Self {
        let mut entries = [Spelled {
            text: c"",
            length: 0,
        }; N];
        let mut i = 0;
        while i < N {
            entries[i].text = match vocabulary {
                SpellingVocabulary::Opcode => spelling_Opcode(Opcode(i as u8)),
                SpellingVocabulary::UnaryOp => spelling_UnaryOp(UnaryOp(i as u8)),
                SpellingVocabulary::BinaryOp => spelling_BinaryOp(BinaryOp(i as u8)),
                SpellingVocabulary::ComparePredicate => {
                    spelling_ComparePredicate(ComparePredicate(i as u8))
                }
                SpellingVocabulary::ConvertOp => spelling_ConvertOp(ConvertOp(i as u8)),
            };
            entries[i].length = entries[i].text.to_bytes().len() as u32;
            i += 1;
        }
        Self { entries }
    }
    fn at(&self, index: usize) -> &Spelled {
        &self.entries[index]
    }
}
static kHeads: SpelledTable<{ kOpcodeCount as usize }> =
    SpelledTable::new(SpellingVocabulary::Opcode);
static kUnaryWords: SpelledTable<{ kUnaryOpCount as usize }> =
    SpelledTable::new(SpellingVocabulary::UnaryOp);
static kBinaryWords: SpelledTable<{ kBinaryOpCount as usize }> =
    SpelledTable::new(SpellingVocabulary::BinaryOp);
static kCompareWords: SpelledTable<{ kComparePredicateCount as usize }> =
    SpelledTable::new(SpellingVocabulary::ComparePredicate);
static kConvertWords: SpelledTable<{ kConvertOpCount as usize }> =
    SpelledTable::new(SpellingVocabulary::ConvertOp);

fn bare_object_name(name: &CStr) -> bool {
    let name = name.to_bytes();
    let mut at = 0;
    if name.first() == Some(&b'@') {
        at += 1;
    } else if name.first() == Some(&b'$')
        || name.first().is_some_and(|c| *c >= b'0' && *c <= b'9')
        || (name.first() == Some(&b'.') && name.get(1).is_some_and(|c| *c >= b'0' && *c <= b'9'))
    {
        return false;
    }
    if at == name.len() {
        return false;
    }
    while at < name.len() {
        let c = name[at];
        if !(c.is_ascii_lowercase()
            || c.is_ascii_uppercase()
            || c.is_ascii_digit()
            || c == b'_'
            || c == b'.'
            || c == b'$')
        {
            return false;
        }
        at += 1;
    }
    true
}
/// The body whose locals and literals the writer is printing: a function
/// body the program owns, or the writer's constants pool for one assembly
/// global (the C++ points body_ at a local FunctionBody for that).
#[derive(Clone, Copy)]
enum CurrentBody<'a> {
    None,
    Program(&'a FunctionBody),
    Constants,
}
struct Writer<'a> {
    program_: &'a Program,
    out_: &'a mut ByteString,
    body_: CurrentBody<'a>,
    constants_: FunctionBody,
    sink_: Option<&'a mut Option<stdio::Stream>>,
    failed_: bool,
    definitions_: Option<&'a mut DefinitionStream>,
    scratch_: ByteString,
    // Option permits reverse member destruction without moving the observed
    // program or extending any mutable reference to it.
    names_: Option<LocalNames<'a>>,
}
impl<'a> Writer<'a> {
    fn new(
        program: &'a Program,
        out: &'a mut ByteString,
        sink: Option<&'a mut Option<stdio::Stream>>,
    ) -> Self {
        Self {
            program_: program,
            out_: out,
            body_: CurrentBody::None,
            constants_: FunctionBody::default(),
            sink_: sink,
            failed_: false,
            definitions_: None,
            scratch_: ByteString::new(),
            names_: Some(LocalNames::new(program)),
        }
    }
    /// The program-owned body of the function being printed.
    fn program_body(&self) -> &'a FunctionBody {
        match self.body_ {
            CurrentBody::Program(body) => body,
            _ => panic!("text writer reads a function body outside a definition"),
        }
    }
    /// A literal of the current body: the function's or the assembly
    /// global's constants pool.
    fn literal(&self, index: u32) -> super::lowir_records_h::Literal {
        match self.body_ {
            CurrentBody::Program(body) => body.literals[index as usize],
            CurrentBody::Constants => self.constants_.literals[index as usize],
            CurrentBody::None => panic!("text writer reads a literal outside a definition"),
        }
    }
    fn use_definitions(&mut self, definitions: &'a mut DefinitionStream) {
        self.definitions_ = Some(definitions);
    }
    fn text(out: &mut ByteString, s: &CStr) -> Result<(), StringError> {
        out.append(s.to_bytes())
    }
    fn word(&mut self, s: &CStr) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.out_.append(s.to_bytes()));
        self.out_.push_back(b' ')
    }
    fn spelled(&mut self, w: &Spelled) -> Result<(), StringError> {
        self.out_.append(&w.text.to_bytes()[..w.length as usize])
    }
    fn head(&mut self, op: Opcode) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.spelled(kHeads.at(op.0 as usize)));
        self.out_.push_back(b' ')
    }
    fn symbol(&mut self, id: SymbolId) -> Result<(), StringError> {
        self.name(b'@', self.program_.symbols[id as usize].name, id)
    }
    fn flush(&mut self) -> bool {
        if let Some(slot) = self.sink_.as_deref_mut()
            && !self.out_.is_empty()
        {
            self.failed_ = self.failed_
                || slot
                    .as_mut()
                    .expect("live writer sink")
                    .write(self.out_.as_bytes())
                    != self.out_.len();
            self.out_.erase_suffix(0);
        }
        !self.failed_
    }

    // Close at the source's explicit close, without shortening the lifetime
    // of the writer, its buffer or its scratch. On an earlier error the
    // original caller-local file owner still closes after those locals drop.
    fn close_sink(&mut self) -> i32 {
        self.sink_
            .take()
            .expect("file writer")
            .take()
            .expect("live writer sink")
            .close()
    }
    fn number(&mut self, mut value: u64) -> Result<(), StringError> {
        let mut digits = [0u8; 24];
        let mut count = 0;
        loop {
            digits[count] = b'0' + (value % 10) as u8;
            count += 1;
            value /= 10;
            if value == 0 {
                break;
            }
        }
        while count > 0 {
            count -= 1;
            crate::compat::cpp_try!(self.out_.push_back(digits[count]));
        }
        Ok(())
    }
    fn signed_number(&mut self, value: i64) -> Result<(), StringError> {
        if value < 0 {
            crate::compat::cpp_try!(self.out_.push_back(b'-'));
            self.number(0u64.wrapping_sub(value as u64))
        } else {
            self.number(value as u64)
        }
    }
    fn name(&mut self, prefix: u8, id: NameId, fallback: u32) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.out_.push_back(prefix));
        if id != 0 {
            let p = self.program_;
            let bytes = { p.names.spelling_bytes(id) };
            self.out_.append(bytes)
        } else {
            self.number(fallback as u64)
        }
    }
    fn r#type(&mut self, t: Type) -> Result<(), StringError> {
        if !t.is_object() {
            crate::compat::cpp_try!(Self::text(self.out_, spelling_TypeKind(t.kind())));
            return Ok(());
        }
        crate::compat::cpp_try!(Self::text(self.out_, spelling_TypeKind(TypeKind::Obj)));
        crate::compat::cpp_try!(self.out_.push_back(b'<'));
        crate::compat::cpp_try!(self.number(t.bytes()));
        crate::compat::cpp_try!(self.out_.push_back(b'x'));
        crate::compat::cpp_try!(self.number(1u64 << t.align_log2()));
        self.out_.push_back(b'>')
    }
    fn value(&mut self, v: Value) -> Result<(), StringError> {
        match v.kind {
            ValueKind::Temp => {
                crate::compat::cpp_try!(self.out_.push_back(b'%'));
                crate::compat::cpp_try!(self.names_.as_mut().unwrap().temp(self.out_, v.index));
            }
            ValueKind::Slot => {
                crate::compat::cpp_try!(self.out_.push_back(b'$'));
                crate::compat::cpp_try!(self.names_.as_mut().unwrap().slot(self.out_, v.index));
            }
            ValueKind::Symbol => crate::compat::cpp_try!(self.symbol(v.index)),
            ValueKind::Block => {
                crate::compat::cpp_try!(self.out_.push_back(b'^'));
                crate::compat::cpp_try!(self.names_.as_mut().unwrap().block(self.out_, v.index));
            }
            ValueKind::Integer => {
                let literal = self.literal(v.index);
                crate::compat::cpp_try!(append_integer_literal(
                    self.out_,
                    &literal,
                    TypeKind::Void
                ));
            }
            ValueKind::Float => {
                let literal = self.literal(v.index);
                crate::compat::cpp_try!(append_float_literal(
                    self.out_,
                    v.float_kind,
                    &literal,
                    true,
                    true
                ));
            }
            _ => {}
        }
        Ok(())
    }
    fn operand(&mut self, v: Value, context: TypeKind) -> Result<(), StringError> {
        if v.kind == ValueKind::Integer && float_rank(context) != 0 {
            append_float_literal(
                self.out_,
                context,
                &integer_as_float(
                    context,
                    &self.program_body().literals[v.index as usize],
                    false,
                )?,
                true,
                false,
            )
        } else if v.kind == ValueKind::Integer {
            append_integer_literal(
                self.out_,
                &self.program_body().literals[v.index as usize],
                context,
            )
        } else if v.kind == ValueKind::Float {
            append_float_literal(
                self.out_,
                v.float_kind,
                &self.program_body().literals[v.index as usize],
                true,
                float_rank(context) == 0,
            )
        } else {
            self.value(v)
        }
    }
    fn key(out: &mut ByteString, open: &mut bool, key: MetadataKey) -> Result<(), StringError> {
        crate::compat::cpp_try!(Self::text(out, if *open { c", " } else { c" [" }));
        *open = true;
        crate::compat::cpp_try!(Self::text(out, spelling_MetadataKey(key)));
        out.push_back(b'=')
    }
    fn item(
        out: &mut ByteString,
        open: &mut bool,
        key: MetadataKey,
        value: &CStr,
    ) -> Result<(), StringError> {
        crate::compat::cpp_try!(Self::key(out, open, key));
        Self::text(out, value)
    }
    fn classes_item(
        &mut self,
        open: &mut bool,
        key: MetadataKey,
        classes: u8,
        t: Type,
    ) -> Result<(), StringError> {
        self.scratch_.erase_suffix(0);
        crate::compat::cpp_try!(append_object_classes(
            &mut self.scratch_,
            classes,
            object_classes_bytes(t),
        ));
        let text = CStr::from_bytes_until_nul(self.scratch_.as_bytes_with_nul()).unwrap();
        Self::item(self.out_, open, key, text)
    }

    fn metadata(
        &mut self,
        symbol: Option<&SymbolMetadata>,
        boundary: Option<&BoundaryMetadata>,
        signature: Option<&Signature>,
    ) -> Result<(), StringError> {
        let mut open = false;
        if let Some(b) = boundary {
            if b.arity.0 != 0 {
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Arity,
                    spelling_CallArityMode(b.arity),
                ));
            }
            if b.effects.0 != 0 {
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Effects,
                    spelling_CallEffectsMode(b.effects),
                ));
            }
            if b.unwind.0 != 0 {
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Unwind,
                    spelling_CallUnwindMode(b.unwind),
                ));
            }
            if b.returns.0 != 0 {
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Return,
                    spelling_CallReturnMode(b.returns),
                ));
            }
            if b.this_return {
                Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::ThisReturn,
                    metadata_yes_spelling(),
                )?;
            }
            if b.repeatable {
                Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Repeatable,
                    metadata_yes_spelling(),
                )?;
            }
            if b.noalias_result {
                Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::NoAliasResult,
                    metadata_yes_spelling(),
                )?;
            }
            if let Some(sig) = signature
                && sig.boundary.result_classes != 0
            {
                crate::compat::cpp_try!(self.classes_item(
                    &mut open,
                    MetadataKey::ResultClasses,
                    sig.boundary.result_classes,
                    sig.result,
                ));
            }
            if b.result_shape.element != AggregateElement::None {
                Self::key(self.out_, &mut open, MetadataKey::ResultShape)?;
                append_aggregate_shape(self.out_, b.result_shape)?;
            }
        }
        if let Some(s) = symbol {
            if s.facts.storage.0 != 0 {
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Storage,
                    spelling_GlobalStorageMode(s.facts.storage),
                ));
            }
            if s.section != 0 {
                let text = self.program_.spelling_cstr(s.section);
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Section,
                    text,
                ));
            }
            if s.facts.role.0 != 0 {
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Role,
                    spelling_SymbolRole(s.facts.role),
                ));
            }
            if s.facts.linkage.0 != 0 {
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Linkage,
                    spelling_LanguageLinkageMode(s.facts.linkage),
                ));
            }
            if s.facts.binding.0 != 0 {
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Binding,
                    spelling_SymbolBindingMode(s.facts.binding),
                ));
            }
            if s.facts.visibility != SV_DEFAULT {
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Visibility,
                    spelling_SymbolVisibility(s.facts.visibility),
                ));
            }
            if s.facts.no_builtin {
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::NoBuiltin,
                    metadata_yes_spelling(),
                ));
            }
            if (s.facts.flags & SF_REPLACEABLE.0) != 0 {
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Replaceable,
                    metadata_yes_spelling(),
                ));
            }
            if s.object != 0 {
                let text = self.program_.spelling_cstr(s.object);
                Self::key(self.out_, &mut open, MetadataKey::Object)?;
                if bare_object_name(text) {
                    Self::text(self.out_, text)?;
                } else {
                    self.debug_name(s.object)?;
                }
            }
            if s.tls_for != kNoId {
                crate::compat::cpp_try!(
                    Self::item(self.out_, &mut open, MetadataKey::TlsFor, c"",)
                );
                crate::compat::cpp_try!(self.symbol(s.tls_for));
            }
            for flag in 0..8u32 {
                if (s.facts.flags as u32 & !(SF_REPLACEABLE.0 as u32) & (1u32 << flag)) != 0 {
                    crate::compat::cpp_try!(Self::item(
                        self.out_,
                        &mut open,
                        symbol_flag_key(SymbolFlag((1u32 << flag) as u8)),
                        metadata_yes_spelling(),
                    ));
                }
            }
        }
        if open {
            crate::compat::cpp_try!(self.out_.push_back(b']'));
        }
        Ok(())
    }
    fn parameters(&mut self, signature: &Signature, definition: bool) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.out_.push_back(b'('));
        let program = self.program_;
        let first = signature.first_parameter as usize;
        for i in 0..signature.parameter_count {
            if i != 0 {
                crate::compat::cpp_try!(Self::text(self.out_, c", "));
            }
            crate::compat::cpp_try!(self.out_.push_back(b'%'));
            if definition {
                crate::compat::cpp_try!(self.names_.as_mut().unwrap().temp(self.out_, i));
            } else {
                crate::compat::cpp_try!(
                    self.names_
                        .as_mut()
                        .unwrap()
                        .boundary_parameter(self.out_, signature, i)
                );
            }
            crate::compat::cpp_try!(Self::text(self.out_, c" : "));
            let p = &program.parameters[first + i as usize];
            crate::compat::cpp_try!(self.r#type(p.r#type));
            let mut open = false;
            if p.metadata.pass.0 != 0 {
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Pass,
                    spelling_ParamPassingMode(p.metadata.pass),
                ));
            }
            if p.metadata.alias.0 != 0 {
                crate::compat::cpp_try!(Self::item(
                    self.out_,
                    &mut open,
                    MetadataKey::Alias,
                    spelling_ParamAliasMode(p.metadata.alias),
                ));
            }
            if p.metadata.object_bytes != 0 {
                crate::compat::cpp_try!(Self::key(self.out_, &mut open, MetadataKey::ObjectBytes,));
                crate::compat::cpp_try!(self.number(p.metadata.object_bytes));
            }
            if p.metadata.classes != 0 {
                crate::compat::cpp_try!(Self::key(self.out_, &mut open, MetadataKey::Classes,));
                crate::compat::cpp_try!(append_object_classes(
                    self.out_,
                    p.metadata.classes,
                    object_classes_bytes(p.r#type),
                ));
            }
            if p.metadata.shape.element != AggregateElement::None {
                Self::key(self.out_, &mut open, MetadataKey::Shape)?;
                append_aggregate_shape(self.out_, p.metadata.shape)?;
            }
            if open {
                crate::compat::cpp_try!(self.out_.push_back(b']'));
            }
        }
        crate::compat::cpp_try!(Self::text(self.out_, c") -> "));
        self.r#type(signature.result)
    }
    fn constant(&mut self, c: &Constant, context: TypeKind) -> Result<(), StringError> {
        if c.kind == ValueKind::Integer && float_rank(context) != 0 {
            append_float_literal(
                self.out_,
                context,
                &crate::compat::cpp_try!(integer_as_float(context, &c.bits, false)),
                true,
                false,
            )
        } else if c.kind == ValueKind::Float {
            append_float_literal(
                self.out_,
                c.float_kind,
                &c.bits,
                true,
                float_rank(context) == 0,
            )
        } else {
            append_integer_literal(self.out_, &c.bits, context)
        }
    }
    fn address(
        &mut self,
        target: SymbolId,
        addend: i64,
        unaligned: bool,
    ) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.head(Opcode::Addr));
        if unaligned {
            crate::compat::cpp_try!(self.word(spelling_Keyword(Keyword::Unaligned)));
        }
        crate::compat::cpp_try!(self.symbol(target));
        if addend > 0 {
            crate::compat::cpp_try!(Self::text(self.out_, c" + "));
            crate::compat::cpp_try!(self.signed_number(addend));
        } else if addend < 0 {
            crate::compat::cpp_try!(Self::text(self.out_, c" - "));
            crate::compat::cpp_try!(self.number(0u64.wrapping_sub(addend as u64)));
        }
        Ok(())
    }
    fn location(&mut self, location: &DebugLocation) -> Result<(), StringError> {
        if !location.present() {
            return Ok(());
        }
        crate::compat::cpp_try!(Self::text(self.out_, c" !dbg("));
        let file = self.program_.spelling_cstr(location.file);
        crate::compat::cpp_try!(Self::text(self.out_, file));
        crate::compat::cpp_try!(Self::text(self.out_, c", "));
        crate::compat::cpp_try!(self.number(location.line as u64));
        crate::compat::cpp_try!(Self::text(self.out_, c", "));
        crate::compat::cpp_try!(self.number(location.column as u64));
        if location.scope != 0 {
            crate::compat::cpp_try!(Self::text(self.out_, c", "));
            crate::compat::cpp_try!(self.number(location.scope as u64));
        }
        self.out_.push_back(b')')
    }
    fn write(&mut self) -> Result<(), StringError> {
        if self.program_.explicit_target {
            self.word(spelling_Keyword(Keyword::Target))?;
            self.word(target_model::lowir_spelling(self.program_.target))?;
            Self::text(self.out_, c"1")?;
            if self.program_.exception_abi != ExceptionAbi::Opaque {
                Self::text(self.out_, c" [")?;
                Self::text(self.out_, spelling_Keyword(Keyword::ExceptionAbi))?;
                self.out_.push_back(b'=')?;
                Self::text(
                    self.out_,
                    spelling_ExceptionAbi(self.program_.exception_abi),
                )?;
                self.out_.push_back(b']')?;
            }
            Self::text(self.out_, c"\n\n")?;
        }
        append_assembly_definitions(self.out_, self.program_)?;
        let mut written = false;
        let program = self.program_;
        for phase in kWrittenSymbolKinds {
            let mut phase_written = false;
            if phase == SymbolKind::FunctionDefinition && self.definitions_.is_some() {
                if !self.definitions_.as_ref().unwrap().empty() {
                    if written {
                        crate::compat::cpp_try!(self.out_.push_back(b'\n'));
                    }
                    self.flush();
                    self.failed_ = self.failed_ || {
                        let file = self
                            .sink_
                            .as_deref_mut()
                            .and_then(Option::as_mut)
                            .expect("file definitions require a live sink");
                        !self.definitions_.as_mut().unwrap().copy_to(file)
                    };
                    written = true;
                }
                continue;
            }
            for &id in &program.order {
                let symbol = &program.symbols[id as usize];
                if symbol.kind != phase {
                    continue;
                }
                if written && !phase_written {
                    crate::compat::cpp_try!(self.out_.push_back(b'\n'));
                }
                phase_written = true;
                match phase {
                    SymbolKind::GlobalDeclaration => {
                        crate::compat::cpp_try!(self.global_declaration(symbol))
                    }
                    SymbolKind::FunctionDeclaration => {
                        crate::compat::cpp_try!(self.function_declaration(symbol))
                    }
                    SymbolKind::GlobalDefinition => {
                        crate::compat::cpp_try!(self.global_definition(symbol))
                    }
                    _ => crate::compat::cpp_try!(self.function_definition(symbol)),
                }
                if self.out_.len() >= kFlushBytes {
                    self.flush();
                }
            }
            written = written || phase_written;
        }
        self.assembly_functions()?;
        self.assembly_globals()?;
        crate::compat::cpp_try!(self.debug_info());
        for alias in &program.aliases {
            crate::compat::cpp_try!(self.word(spelling_Keyword(Keyword::Alias)));
            crate::compat::cpp_try!(self.word(spelling_Keyword(Keyword::Object)));
            let text = program.spelling_cstr(alias.object);
            crate::compat::cpp_try!(Self::text(self.out_, text));
            crate::compat::cpp_try!(Self::text(self.out_, c" = "));
            crate::compat::cpp_try!(self.symbol(alias.target));
            crate::compat::cpp_try!(self.out_.push_back(b'\n'));
        }
        for entry in &program.equivalent_entries {
            crate::compat::cpp_try!(self.word(spelling_Keyword(Keyword::EquivalentEntry)));
            crate::compat::cpp_try!(self.symbol(entry.symbol));
            crate::compat::cpp_try!(Self::text(self.out_, c" = "));
            crate::compat::cpp_try!(self.symbol(entry.target));
            crate::compat::cpp_try!(self.out_.push_back(b'\n'));
        }
        for binding in &self.program_.function_bindings {
            self.word(spelling_Keyword(if binding.imported {
                Keyword::Import
            } else {
                Keyword::Export
            }))?;
            self.symbol(binding.symbol)?;
            self.out_.push_back(b' ')?;
            if binding.imported {
                self.debug_name(binding.module)?;
                self.out_.push_back(b' ')?;
            }
            self.debug_name(binding.name)?;
            self.out_.push_back(b'\n')?;
        }
        Ok(())
    }
    fn global_declaration(&mut self, symbol: &Symbol) -> Result<(), StringError> {
        let global = &self.program_.globals[symbol.detail as usize];
        crate::compat::cpp_try!(Self::text(self.out_, c"declare global "));
        crate::compat::cpp_try!(self.name(b'@', symbol.name, 0));
        if global.typed {
            crate::compat::cpp_try!(Self::text(self.out_, c" : "));
            crate::compat::cpp_try!(self.r#type(global.r#type));
        }
        crate::compat::cpp_try!(self.metadata(Some(&symbol.metadata), None, None));
        self.out_.push_back(b'\n')
    }
    fn debug_name(&mut self, id: NameId) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.out_.push_back(b'"'));
        let name = if id != 0 {
            self.program_.spelling_cstr(id)
        } else {
            c""
        };
        for &c in name.to_bytes() {
            if c == b'\\' || c == b'"' || c == b'\n' || c == b'\r' || c == b'\t' {
                crate::compat::cpp_try!(self.out_.push_back(b'\\'));
            }
            crate::compat::cpp_try!(self.out_.push_back(if c == b'\n' {
                b'n'
            } else if c == b'\r' {
                b'r'
            } else if c == b'\t' {
                b't'
            } else {
                c
            }));
        }
        self.out_.push_back(b'"')
    }
    fn debug_info(&mut self) -> Result<(), StringError> {
        if self.program_.debug.is_null() {
            return Ok(());
        }
        let debug = { self.program_.debug.get().unwrap() };
        let mut id = 1u32;
        while (id as usize) < debug.types.len() {
            let r#type = &debug.types[id as usize];
            crate::compat::cpp_try!(self.word(spelling_Keyword(Keyword::DebugType)));
            for value in [
                id as u64,
                r#type.kind.0 as u64,
                r#type.encoding.0 as u64,
                r#type.parent as u64,
                r#type.r#type as u64,
                r#type.flags as u64,
                r#type.bytes,
                r#type.bit_offset,
                r#type.count,
            ] {
                crate::compat::cpp_try!(self.number(value));
                crate::compat::cpp_try!(self.out_.push_back(b' '));
            }
            crate::compat::cpp_try!(self.signed_number(r#type.constant as i64));
            crate::compat::cpp_try!(self.out_.push_back(b' '));
            crate::compat::cpp_try!(self.debug_name(r#type.name));
            crate::compat::cpp_try!(self.out_.push_back(b'\n'));
            id = id.wrapping_add(1);
        }
        let mut id = 1u32;
        while (id as usize) < debug.scopes.len() {
            crate::compat::cpp_try!(self.word(spelling_Keyword(Keyword::DebugScope)));
            crate::compat::cpp_try!(self.number(id as u64));
            crate::compat::cpp_try!(self.out_.push_back(b' '));
            crate::compat::cpp_try!(self.name(b'@', debug.scopes[id as usize].owner, 0));
            crate::compat::cpp_try!(self.out_.push_back(b' '));
            crate::compat::cpp_try!(self.number(debug.scopes[id as usize].parent as u64));
            crate::compat::cpp_try!(self.out_.push_back(b'\n'));
            id = id.wrapping_add(1);
        }
        let mut function = 0u32;
        while (function as usize) < debug.functions.len() {
            if function as usize >= self.program_.symbols.len()
                || self.program_.symbols[function as usize].kind != SymbolKind::FunctionDefinition
            {
                function = function.wrapping_add(1);
                continue;
            }
            for local in &debug.functions[function as usize].locals {
                crate::compat::cpp_try!(self.word(spelling_Keyword(Keyword::DebugLocal)));
                crate::compat::cpp_try!(self.symbol(function));
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(self.number(local.slot as u64));
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(self.number(local.r#type as u64));
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(self.number(local.scope as u64));
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(self.debug_name(local.name));
                crate::compat::cpp_try!(self.location(&local.declaration));
                crate::compat::cpp_try!(self.out_.push_back(b'\n'));
            }
            function = function.wrapping_add(1);
        }
        Ok(())
    }
    fn function_declaration(&mut self, symbol: &Symbol) -> Result<(), StringError> {
        let id = self.program_.functions[symbol.detail as usize].signature;
        Self::text(self.out_, c"declare function ")?;
        self.name(b'@', symbol.name, 0)?;
        if id == kNoId {
            self.metadata(Some(&symbol.metadata), None, None)?;
        } else {
            let signature = &self.program_.signatures[id as usize];
            self.parameters(signature, false)?;
            self.metadata(
                Some(&symbol.metadata),
                Some(&signature.boundary),
                Some(signature),
            )?;
        }
        self.out_.push_back(b'\n')
    }
    fn global_definition(&mut self, symbol: &Symbol) -> Result<(), StringError> {
        let global = &self.program_.globals[symbol.detail as usize];
        crate::compat::cpp_try!(Self::text(self.out_, c"global "));
        crate::compat::cpp_try!(self.name(b'@', symbol.name, 0));
        if global.init != GlobalInit::Data || global.typed {
            crate::compat::cpp_try!(Self::text(self.out_, c" : "));
            crate::compat::cpp_try!(self.r#type(global.r#type));
        }
        crate::compat::cpp_try!(self.metadata(Some(&symbol.metadata), None, None));
        crate::compat::cpp_try!(Self::text(self.out_, c" = "));
        match global.init {
            GlobalInit::Zero => {
                crate::compat::cpp_try!(Self::text(self.out_, spelling_Keyword(Keyword::Zero),));
                crate::compat::cpp_try!(self.out_.push_back(b'\n'));
                return Ok(());
            }
            GlobalInit::Constant => {
                crate::compat::cpp_try!(self.constant(&global.constant, global.r#type.kind()));
                crate::compat::cpp_try!(self.out_.push_back(b'\n'));
                return Ok(());
            }
            GlobalInit::Address => {
                crate::compat::cpp_try!(self.address(global.address, global.addend, false));
                crate::compat::cpp_try!(self.out_.push_back(b'\n'));
                return Ok(());
            }
            _ => {}
        }
        crate::compat::cpp_try!(Self::text(self.out_, c"{\n"));
        for i in 0..global.item_count {
            let data = &self.program_.data_items[global.first_item.wrapping_add(i) as usize];
            crate::compat::cpp_try!(Self::text(self.out_, c"  "));
            if data.kind == DataItemKind::Zero {
                crate::compat::cpp_try!(self.word(spelling_Keyword(Keyword::Zero)));
                crate::compat::cpp_try!(self.signed_number(data.amount));
            } else {
                crate::compat::cpp_try!(self.r#type(data.r#type));
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                if data.has_address() {
                    crate::compat::cpp_try!(self.address(
                        data.address,
                        data.amount,
                        data.kind == DataItemKind::UnalignedAddress
                    ));
                } else {
                    crate::compat::cpp_try!(self.constant(&data.constant, data.r#type.kind()));
                }
            }
            crate::compat::cpp_try!(self.out_.push_back(b'\n'));
            if self.out_.len() >= kFlushBytes {
                self.flush();
            }
        }
        Self::text(self.out_, c"}\n")
    }
    fn function_definition(&mut self, symbol: &Symbol) -> Result<(), StringError> {
        let program = self.program_;
        let function = &program.functions[symbol.detail as usize];
        let signature = &program.signatures[function.signature as usize];
        let body = function.body.get().expect("function definition body");
        self.body_ = CurrentBody::Program(body);
        crate::compat::cpp_try!(self.names_.as_mut().unwrap().reset(body));
        crate::compat::cpp_try!(Self::text(self.out_, c"function "));
        crate::compat::cpp_try!(self.name(b'@', symbol.name, 0));
        crate::compat::cpp_try!(self.parameters(signature, true));
        crate::compat::cpp_try!(self.metadata(
            Some(&symbol.metadata),
            Some(&signature.boundary),
            Some(signature),
        ));
        crate::compat::cpp_try!(self.location(&function.location));
        crate::compat::cpp_try!(Self::text(self.out_, c" {\n"));
        self.function_body()
    }
    fn assembly_globals(&mut self) -> Result<(), StringError> {
        if self.program_.assembly.is_null() {
            return Ok(());
        }
        let program = self.program_;
        let module = program.assembly.get().unwrap();
        for item in &module.globals {
            // The C++ builds a local FunctionBody per global and destroys it
            // at the end of the iteration or while a failure unwinds.
            let written = self.assembly_global(item);
            self.constants_ = FunctionBody::default();
            written?;
        }
        Ok(())
    }
    fn assembly_global(
        &mut self,
        item: &super::lowir_assembly_h::AssemblyGlobal,
    ) -> Result<(), StringError> {
        vector::assign_copy(&mut self.constants_.literals, &item.literals)?;
        self.body_ = CurrentBody::Constants;
        self.word(spelling_Keyword(Keyword::AssemblyGlobal))?;
        append_assembly_reference(self.out_, self.program_, item.definition)?;
        self.out_.push_back(b'(')?;
        for i in 0..item.arguments.len() {
            if i != 0 {
                Self::text(self.out_, c", ")?;
            }
            self.value(item.arguments[i])?;
        }
        Self::text(self.out_, c")\n")?;
        self.body_ = CurrentBody::None;
        Ok(())
    }
    fn assembly_functions(&mut self) -> Result<(), StringError> {
        if self.program_.assembly.is_null() {
            return Ok(());
        }
        let program = self.program_;
        let module = program.assembly.get().unwrap();
        for function in &module.functions {
            let body = function.body.get().expect("assembly function body");
            self.body_ = CurrentBody::Program(body);
            self.names_.as_mut().unwrap().reset(body)?;
            self.word(spelling_Keyword(Keyword::AssemblyFunction))?;
            self.symbol(function.symbol)?;
            if function.unwind != super::asm_model_h::FunctionUnwind::None {
                Self::text(self.out_, c" ")?;
                Self::text(
                    self.out_,
                    super::asm_model_h::spelling_FunctionUnwind(function.unwind),
                )?;
            }
            Self::text(self.out_, c" {\n")?;
            self.function_body()?;
        }
        Ok(())
    }
    fn function_body(&mut self) -> Result<(), StringError> {
        let body = self.program_body();
        for label in &body.code_labels {
            Self::text(self.out_, c"  ")?;
            self.word(spelling_Keyword(Keyword::CodeLabel))?;
            self.symbol(label.symbol)?;
            Self::text(self.out_, c" = ^")?;
            self.names_
                .as_mut()
                .unwrap()
                .block(self.out_, label.block)?;
            self.out_.push_back(b'\n')?;
        }
        let mut slot = 0u32;
        while (slot as usize) < body.slots.len() {
            crate::compat::cpp_try!(Self::text(self.out_, c"  slot $"));
            crate::compat::cpp_try!(self.names_.as_mut().unwrap().slot(self.out_, slot));
            crate::compat::cpp_try!(Self::text(self.out_, c" : "));
            crate::compat::cpp_try!(self.r#type(body.slots[slot as usize].r#type));
            crate::compat::cpp_try!(self.out_.push_back(b'\n'));
            slot = slot.wrapping_add(1);
        }
        for i in 0..body.layout.len() {
            if i != 0 || !body.slots.is_empty() {
                crate::compat::cpp_try!(self.out_.push_back(b'\n'));
            }
            let block = body.layout[i];
            crate::compat::cpp_try!(Self::text(self.out_, c"  block ^"));
            crate::compat::cpp_try!(self.names_.as_mut().unwrap().block(self.out_, block));
            crate::compat::cpp_try!(Self::text(self.out_, c":\n"));
            let mut id = body.blocks[block as usize].first;
            while id != kNoId {
                crate::compat::cpp_try!(self.instruction(&body.instructions[id as usize]));
                id = body.instructions[id as usize].next;
            }
        }
        crate::compat::cpp_try!(Self::text(self.out_, c"}\n"));
        self.body_ = CurrentBody::None;
        Ok(())
    }
    fn operand_list(&mut self, first: u32, count: u32) -> Result<(), StringError> {
        for i in 0..count {
            if i != 0 {
                crate::compat::cpp_try!(Self::text(self.out_, c", "));
            }
            crate::compat::cpp_try!(
                self.value(self.program_body().operands[first.wrapping_add(i) as usize])
            );
        }
        Ok(())
    }
    fn argument_list(&mut self, call: &Instruction) -> Result<(), StringError> {
        let program = self.program_;
        let boundary = program.call_signature(call);
        for i in 0..call.extra_count {
            if i != 0 {
                crate::compat::cpp_try!(Self::text(self.out_, c", "));
            }
            let argument = self.program_body().operands[call.extra_first.wrapping_add(i) as usize];
            let kind = if let Some(signature) = boundary
                && i < signature.parameter_count
            {
                let index = signature.first_parameter as usize + i as usize;
                program.parameters[index].r#type.kind()
            } else {
                TypeKind::Void
            };
            if argument.kind == ValueKind::Integer && float_rank(kind) != 0 {
                let body = self.program_body();
                crate::compat::cpp_try!(append_float_literal(
                    self.out_,
                    kind,
                    &crate::compat::cpp_try!(integer_as_float(
                        kind,
                        &body.literals[argument.index as usize],
                        false
                    )),
                    true,
                    true,
                ));
            } else {
                crate::compat::cpp_try!(self.value(argument));
            }
        }
        Ok(())
    }
    fn instruction(&mut self, inst: &Instruction) -> Result<(), StringError> {
        crate::compat::cpp_try!(Self::text(self.out_, c"    "));
        if inst.result != kNoId {
            crate::compat::cpp_try!(self.value(Value::temp(inst.result)));
            crate::compat::cpp_try!(Self::text(self.out_, c" = "));
        }
        if !crate::compat::cpp_try!(self.write_value_instruction(inst))
            && !crate::compat::cpp_try!(self.write_memory_instruction(inst))
        {
            crate::compat::cpp_try!(self.write_effect(inst));
        }
        let location = self.program_body().location_of(inst);
        crate::compat::cpp_try!(self.location(&location));
        crate::compat::cpp_try!(self.out_.push_back(b'\n'));
        if self.out_.len() >= kFlushBytes {
            self.flush();
        }
        Ok(())
    }
    fn write_value_instruction(&mut self, inst: &Instruction) -> Result<bool, StringError> {
        match inst.op {
            Opcode::Const => {
                crate::compat::cpp_try!(self.head(inst.op));
            }
            Opcode::Copy => {
                crate::compat::cpp_try!(self.head(inst.op));
                if inst.flags & IF_NONNULL.0 != 0 {
                    Self::text(self.out_, spelling_InstructionFlag(IF_NONNULL).unwrap())?;
                    Self::text(self.out_, c" ")?;
                }
            }
            Opcode::VaArg => {
                crate::compat::cpp_try!(self.head(inst.op));
            }
            Opcode::Exception => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.r#type(inst.r#type));
                return Ok(true);
            }
            Opcode::ExceptionSelector => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.r#type(inst.r#type));
                return Ok(true);
            }
            Opcode::ReadMxcsr | Opcode::MemorySize | Opcode::StackSave | Opcode::FrameAddress => {
                self.spelled(kHeads.at(inst.op.0 as usize))?;
                return Ok(true);
            }
            Opcode::WriteMxcsr | Opcode::MemoryGrow | Opcode::StackRestore | Opcode::StackAlloc => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.value(inst.ops[0]));
                return Ok(true);
            }
            Opcode::Call => {
                crate::compat::cpp_try!(self.write_call(inst));
                return Ok(true);
            }
            Opcode::Phi => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.r#type(inst.r#type));
                crate::compat::cpp_try!(Self::text(self.out_, c" ["));
                let mut i = 0u32;
                while i < inst.extra_count {
                    if i != 0 {
                        crate::compat::cpp_try!(Self::text(self.out_, c", "));
                    }
                    crate::compat::cpp_try!(self.value(
                        self.program_body().operands[inst.extra_first.wrapping_add(i) as usize],
                    ));
                    crate::compat::cpp_try!(Self::text(self.out_, c": "));
                    crate::compat::cpp_try!(self.operand(
                        self.program_body().operands
                            [inst.extra_first.wrapping_add(i).wrapping_add(1) as usize],
                        inst.r#type.kind(),
                    ));
                    i = i.wrapping_add(2);
                }
                crate::compat::cpp_try!(self.out_.push_back(b']'));
                return Ok(true);
            }
            Opcode::FusedMultiplyAdd | Opcode::Select => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.r#type(inst.r#type));
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(self.operand(
                    inst.ops[0],
                    if inst.op == Opcode::Select {
                        TypeKind::I64
                    } else {
                        inst.r#type.kind()
                    },
                ));
                crate::compat::cpp_try!(Self::text(self.out_, c", "));
                crate::compat::cpp_try!(self.operand(inst.ops[1], inst.r#type.kind()));
                crate::compat::cpp_try!(Self::text(self.out_, c", "));
                crate::compat::cpp_try!(self.operand(inst.ops[2], inst.r#type.kind()));
                return Ok(true);
            }
            Opcode::Vector => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(Self::text(
                    self.out_,
                    spelling_VectorOp(VectorOp(inst.sub)),
                ));
                let shape = shape_of(VectorOp(inst.sub));
                let first = if shape == VectorShape::FromScalar {
                    vector_scalar_kind(VectorOp(inst.sub))
                } else {
                    TypeKind::V128
                };
                let mut separator = c" ";
                for i in 0..3 {
                    if inst.ops[i].is(ValueKind::None) {
                        continue;
                    }
                    crate::compat::cpp_try!(Self::text(self.out_, separator));
                    crate::compat::cpp_try!(self.operand(
                        inst.ops[i],
                        if i == 0 {
                            first
                        } else if i == 2
                            && shape != VectorShape::Blend
                            && shape != VectorShape::Fused
                        {
                            TypeKind::I32
                        } else {
                            TypeKind::V128
                        },
                    ));
                    separator = c", ";
                }
                return Ok(true);
            }
            Opcode::Unary
            | Opcode::Binary
            | Opcode::FenvBinary
            | Opcode::Compare
            | Opcode::FenvCompare
            | Opcode::FenvCompareSignal => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.spelled(if inst.op == Opcode::Unary {
                    kUnaryWords.at(inst.sub as usize)
                } else if is_compare(inst.op) {
                    kCompareWords.at(inst.sub as usize)
                } else {
                    kBinaryWords.at(inst.sub as usize)
                }));
                for fact in [IF_NO_WRAP, IF_EXACT] {
                    if inst.op == Opcode::Binary && (inst.flags & fact.0) != 0 {
                        crate::compat::cpp_try!(self.out_.push_back(b' '));
                        crate::compat::cpp_try!(Self::text(
                            self.out_,
                            spelling_InstructionFlag(fact).unwrap(),
                        ));
                    }
                }
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(self.r#type(inst.r#type));
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(self.operand(inst.ops[0], inst.r#type.kind()));
                if inst.op != Opcode::Unary {
                    crate::compat::cpp_try!(Self::text(self.out_, c", "));
                    crate::compat::cpp_try!(self.operand(inst.ops[1], inst.r#type.kind()));
                }
                return Ok(true);
            }
            Opcode::Convert | Opcode::FenvConvert => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.spelled(kConvertWords.at(inst.sub as usize)));
                if (inst.flags & IF_EXACT.0) != 0 {
                    crate::compat::cpp_try!(self.out_.push_back(b' '));
                    crate::compat::cpp_try!(Self::text(
                        self.out_,
                        spelling_InstructionFlag(IF_EXACT).unwrap(),
                    ));
                }
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(self.r#type(inst.r#type));
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(self.r#type(convert_source_type(inst)));
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(
                    self.operand(inst.ops[0], convert_source_type(inst).kind())
                );
                return Ok(true);
            }
            _ => return Ok(false),
        }
        crate::compat::cpp_try!(self.r#type(inst.r#type));
        crate::compat::cpp_try!(self.out_.push_back(b' '));
        crate::compat::cpp_try!(self.operand(
            inst.ops[0],
            if inst.op == Opcode::VaArg {
                TypeKind::Ptr
            } else {
                inst.r#type.kind()
            },
        ));
        if inst.op == Opcode::VaArg {
            let mut open = false;
            crate::compat::cpp_try!(self.argument_facts(inst, &mut open));
            if open {
                crate::compat::cpp_try!(self.out_.push_back(b']'));
            }
        }
        Ok(true)
    }
    fn write_memory_instruction(&mut self, inst: &Instruction) -> Result<bool, StringError> {
        match inst.op {
            Opcode::Addr => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.value(inst.ops[0]));
                return Ok(true);
            }
            Opcode::Load | Opcode::Store => {
                crate::compat::cpp_try!(self.head(inst.op));
                for fact in [IF_VOLATILE, IF_TYPED] {
                    if (inst.flags & fact.0) != 0 {
                        crate::compat::cpp_try!(self.word(spelling_InstructionFlag(fact).unwrap()));
                    }
                }
                crate::compat::cpp_try!(self.r#type(inst.r#type));
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(self.operand(
                    inst.ops[0],
                    if inst.op == Opcode::Store {
                        inst.r#type.kind()
                    } else {
                        TypeKind::Ptr
                    },
                ));
                if inst.op == Opcode::Store {
                    crate::compat::cpp_try!(Self::text(self.out_, c", "));
                    crate::compat::cpp_try!(self.operand(inst.ops[1], TypeKind::Ptr));
                }
                return Ok(true);
            }
            Opcode::Index => {
                crate::compat::cpp_try!(self.head(inst.op));
                if inst.index_bounds() == IndexBounds::InBounds {
                    Self::text(self.out_, spelling_IndexBounds(inst.index_bounds()))?;
                    self.out_.push_back(b' ')?;
                }
                crate::compat::cpp_try!(self.r#type(inst.r#type));
                if inst.sub != 0 {
                    let mut open = false;
                    crate::compat::cpp_try!(Self::item(
                        self.out_,
                        &mut open,
                        MetadataKey::Projection,
                        spelling_IndexProjectionKind(IndexProjectionKind(inst.sub)),
                    ));
                    crate::compat::cpp_try!(self.out_.push_back(b']'));
                }
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(self.value(inst.ops[0]));
                crate::compat::cpp_try!(Self::text(self.out_, c", "));
                crate::compat::cpp_try!(self.value(inst.ops[1]));
                return Ok(true);
            }
            Opcode::AtomicLoad => {
                crate::compat::cpp_try!(self.head(inst.op));
            }
            Opcode::AtomicStore => {
                crate::compat::cpp_try!(self.head(inst.op));
            }
            Opcode::AtomicAddFetch => {
                crate::compat::cpp_try!(self.head(inst.op));
            }
            Opcode::AtomicExchange => {
                crate::compat::cpp_try!(self.head(inst.op));
            }
            Opcode::AtomicCompareExchange => {
                crate::compat::cpp_try!(self.head(inst.op));
            }
            _ => return Ok(false),
        }
        crate::compat::cpp_try!(self.r#type(inst.r#type));
        crate::compat::cpp_try!(self.out_.push_back(b' '));
        crate::compat::cpp_try!(self.operand(
            inst.ops[0],
            if inst.op == Opcode::AtomicStore {
                inst.r#type.kind()
            } else {
                TypeKind::Ptr
            },
        ));
        for i in 1..3 {
            if !inst.ops[i].is(ValueKind::None) {
                crate::compat::cpp_try!(Self::text(self.out_, c", "));
                let address = inst.op == Opcode::AtomicStore
                    || (inst.op == Opcode::AtomicCompareExchange && i == 1);
                crate::compat::cpp_try!(self.operand(
                    inst.ops[i],
                    if address {
                        TypeKind::Ptr
                    } else {
                        inst.r#type.kind()
                    },
                ));
            }
        }
        crate::compat::cpp_try!(Self::text(self.out_, c", "));
        crate::compat::cpp_try!(self.number(inst.order.0 as u64));
        if inst.op == Opcode::AtomicCompareExchange {
            crate::compat::cpp_try!(Self::text(self.out_, c", "));
            crate::compat::cpp_try!(self.number(inst.sub as u64));
        }
        Ok(true)
    }
    fn argument_facts(&mut self, inst: &Instruction, open: &mut bool) -> Result<(), StringError> {
        let body = self.program_body();
        if body.argument_facts.is_empty() {
            return Ok(());
        }
        let id = ((inst as *const Instruction as usize - body.instructions.as_ptr() as usize)
            / std::mem::size_of::<Instruction>()) as InstId;
        // std::lower_bound random-access midpoint and comparison order.
        let mut first = 0usize;
        let mut count = body.argument_facts.len();
        while count > 0 {
            let step = count / 2;
            let it = first + step;
            if body.argument_facts[it].call < id {
                first = it + 1;
                count -= step + 1;
            } else {
                count = step;
            }
        }
        while first != body.argument_facts.len() && body.argument_facts[first].call == id {
            let entry = &body.argument_facts[first];
            if entry.r#type() != TypeKind::Void {
                Self::key(self.out_, open, MetadataKey::ArgumentType)?;
                self.number(entry.argument as u64)?;
                self.out_.push_back(b':')?;
                self.r#type(Type::scalar(entry.r#type()))?;
            }
            if entry.shape().element != AggregateElement::None {
                Self::key(
                    self.out_,
                    open,
                    if inst.op == Opcode::Call {
                        MetadataKey::ArgumentShape
                    } else {
                        MetadataKey::Shape
                    },
                )?;
                if inst.op == Opcode::Call {
                    self.number(entry.argument as u64)?;
                    self.out_.push_back(b':')?;
                }
                append_aggregate_shape(self.out_, entry.shape())?;
            }
            if entry.classes != 0 {
                Self::key(self.out_, open, MetadataKey::Classes)?;
                if inst.op == Opcode::Call {
                    self.number(entry.argument as u64)?;
                    self.out_.push_back(b':')?;
                }
                append_object_classes(self.out_, entry.classes, 0)?;
            }
            first += 1;
        }
        Ok(())
    }
    fn write_call(&mut self, inst: &Instruction) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.head(inst.op));
        if inst.sub == kTailCall {
            crate::compat::cpp_try!(self.word(spelling_Keyword(Keyword::Tail)));
            crate::compat::cpp_try!(self.out_.push_back(b' '));
        }
        crate::compat::cpp_try!(self.r#type(inst.r#type));
        crate::compat::cpp_try!(self.out_.push_back(b' '));
        crate::compat::cpp_try!(self.value(inst.ops[0]));
        crate::compat::cpp_try!(self.out_.push_back(b'('));
        crate::compat::cpp_try!(self.argument_list(inst));
        crate::compat::cpp_try!(self.out_.push_back(b')'));
        let mut open = false;
        if (inst.flags & IF_COPY_ELISION.0) != 0 {
            crate::compat::cpp_try!(Self::item(
                self.out_,
                &mut open,
                MetadataKey::Elision,
                elision_copy_spelling(),
            ));
        }
        crate::compat::cpp_try!(self.argument_facts(inst, &mut open));
        if open {
            crate::compat::cpp_try!(self.out_.push_back(b']'));
        }
        if (inst.flags & IF_SIGNATURE.0) != 0 {
            let signature = &self.program_.signatures[inst.immediate as SignatureId as usize];
            crate::compat::cpp_try!(self.out_.push_back(b' '));
            crate::compat::cpp_try!(self.word(spelling_Keyword(Keyword::As)));
            crate::compat::cpp_try!(self.parameters(signature, false));
            crate::compat::cpp_try!(self.metadata(
                None,
                Some(&signature.boundary),
                Some(signature),
            ));
        }
        Ok(())
    }
    fn write_eh(&mut self, inst: &Instruction) -> Result<(), StringError> {
        match inst.op {
            Opcode::EhTry => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.value(inst.ops[0]));
                return Ok(());
            }
            Opcode::EhCleanup => {
                crate::compat::cpp_try!(Self::text(self.out_, spelling_Opcode(inst.op)));
                if !inst.ops[0].is(ValueKind::None) {
                    crate::compat::cpp_try!(self.out_.push_back(b' '));
                    crate::compat::cpp_try!(self.value(inst.ops[0]));
                }
                return Ok(());
            }
            Opcode::EhCatch => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.value(inst.ops[0]));
            }
            Opcode::EhFilter => {
                crate::compat::cpp_try!(Self::text(self.out_, spelling_Opcode(inst.op)));
                if inst.extra_count != 0 {
                    crate::compat::cpp_try!(self.out_.push_back(b' '));
                    crate::compat::cpp_try!(self.operand_list(inst.extra_first, inst.extra_count));
                }
                if (inst.flags & IF_SELECTOR.0) != 0 {
                    crate::compat::cpp_try!(Self::text(
                        self.out_,
                        if inst.extra_count != 0 { c", " } else { c" " },
                    ));
                    crate::compat::cpp_try!(self.signed_number(inst.immediate));
                }
                return Ok(());
            }
            Opcode::EhCatchAll => {
                crate::compat::cpp_try!(Self::text(self.out_, spelling_Opcode(inst.op)));
            }
            _ => {
                crate::compat::cpp_try!(Self::text(self.out_, spelling_Opcode(inst.op)));
                return Ok(());
            }
        }
        if (inst.flags & IF_SELECTOR.0) != 0 {
            crate::compat::cpp_try!(Self::text(self.out_, c", "));
            crate::compat::cpp_try!(self.signed_number(inst.immediate));
        }
        Ok(())
    }
    fn write_effect(&mut self, inst: &Instruction) -> Result<(), StringError> {
        match inst.op {
            Opcode::Asm => {
                self.head(inst.op)?;
                append_assembly_reference(self.out_, self.program_, inst.immediate as u32)?;
                self.out_.push_back(b'(')?;
                self.operand_list(inst.extra_first, inst.extra_count)?;
                self.out_.push_back(b')')?;
                Ok(())
            }
            Opcode::IndirectJump => {
                self.head(inst.op)?;
                self.value(inst.ops[0])?;
                for k in 0..inst.extra_count {
                    Self::text(self.out_, c", ")?;
                    let value =
                        self.program_body().operands[inst.extra_first.wrapping_add(k) as usize];
                    self.value(value)?;
                }
                Ok(())
            }

            Opcode::AtomicThreadFence | Opcode::AtomicSignalFence => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.number(inst.order.0 as u64));
                Ok(())
            }
            Opcode::VaStart => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.value(inst.ops[0]));
                Ok(())
            }
            Opcode::CopyObject | Opcode::ZeroInit => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.number(inst.immediate as u64));
                crate::compat::cpp_try!(self.out_.push_back(b'x'));
                crate::compat::cpp_try!(self.number(1u64 << inst.sub));
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(self.value(inst.ops[0]));
                if inst.op == Opcode::CopyObject {
                    crate::compat::cpp_try!(Self::text(self.out_, c", "));
                    crate::compat::cpp_try!(self.value(inst.ops[1]));
                }
                Ok(())
            }
            Opcode::Throw => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.r#type(inst.r#type));
                crate::compat::cpp_try!(self.out_.push_back(b' '));
                crate::compat::cpp_try!(self.operand(inst.ops[0], inst.r#type.kind()));
                Ok(())
            }
            Opcode::Resume => {
                crate::compat::cpp_try!(Self::text(self.out_, spelling_Opcode(inst.op)));
                Ok(())
            }
            Opcode::Unreachable => {
                crate::compat::cpp_try!(Self::text(self.out_, spelling_Opcode(inst.op)));
                Ok(())
            }
            Opcode::Jump => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.value(inst.ops[0]));
                Ok(())
            }
            Opcode::Branch => {
                crate::compat::cpp_try!(self.head(inst.op));
                if inst.sub != BranchPrediction::None.0 {
                    Self::text(
                        self.out_,
                        spelling_BranchPrediction(BranchPrediction(inst.sub)),
                    )?;
                    self.out_.push_back(b' ')?;
                }
                crate::compat::cpp_try!(self.operand(inst.ops[0], TypeKind::I64));
                crate::compat::cpp_try!(Self::text(self.out_, c", "));
                crate::compat::cpp_try!(self.value(inst.ops[1]));
                crate::compat::cpp_try!(Self::text(self.out_, c", "));
                crate::compat::cpp_try!(self.value(inst.ops[2]));
                Ok(())
            }
            Opcode::Switch => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.value(inst.ops[0]));
                crate::compat::cpp_try!(Self::text(self.out_, c", "));
                crate::compat::cpp_try!(self.value(inst.ops[1]));
                let mut i = 0u32;
                while i < inst.extra_count {
                    crate::compat::cpp_try!(Self::text(self.out_, c", "));
                    crate::compat::cpp_try!(self.value(
                        self.program_body().operands[inst.extra_first.wrapping_add(i) as usize],
                    ));
                    crate::compat::cpp_try!(self.out_.push_back(b':'));
                    crate::compat::cpp_try!(self.value(
                        self.program_body().operands
                            [inst.extra_first.wrapping_add(i).wrapping_add(1) as usize],
                    ));
                    i = i.wrapping_add(2);
                }
                Ok(())
            }
            Opcode::Return => {
                crate::compat::cpp_try!(self.head(inst.op));
                crate::compat::cpp_try!(self.r#type(inst.r#type));
                if !inst.ops[0].is(ValueKind::None) {
                    crate::compat::cpp_try!(self.out_.push_back(b' '));
                    crate::compat::cpp_try!(self.operand(inst.ops[0], inst.r#type.kind()));
                }
                Ok(())
            }
            _ => {
                crate::compat::cpp_try!(self.write_eh(inst));
                Ok(())
            }
        }
    }
}
impl Drop for Writer<'_> {
    fn drop(&mut self) {
        drop(self.names_.take());
    }
}
const kFlushBytes: usize = 1 << 20;

pub fn write_program_file(program: &Program, path: &ByteString) -> Result<bool, StringError> {
    let Some(file) = stdio::Stream::open_terminated(path.as_bytes_with_nul(), c"wb") else {
        return Ok(false);
    };
    let mut file = Some(file);
    let mut buffer = ByteString::new();
    crate::compat::cpp_try!(buffer.reserve(kFlushBytes + 4096));
    let mut writer = Writer::new(program, &mut buffer, Some(&mut file));
    crate::compat::cpp_try!(writer.write());
    let written = writer.flush();
    Ok(writer.close_sink() == 0 && written)
}
pub fn write_program(program: &Program, out: &mut ByteString) -> Result<(), StringError> {
    let mut writer = Writer::new(program, out, None);
    writer.write()
}
impl Drop for DefinitionStream {
    fn drop(&mut self) {
        if let Some(spill) = self.spill_.take() {
            spill.close();
        }
        // C++ members follow the destructor body in reverse declaration order.
        drop(std::mem::take(&mut self.order_));
        drop(std::mem::take(&mut self.starts_));
    }
}
impl DefinitionStream {
    pub fn append(&mut self, program: &Program, function: SymbolId) -> Result<(), StringError> {
        crate::compat::cpp_try!(vector::push(
            &mut self.starts_,
            self.spilled_.wrapping_add(self.buffer_.len() as u64),
        ));
        let mut writer = Writer::new(program, &mut self.buffer_, None);
        crate::compat::cpp_try!(writer.function_definition(&program.symbols[function as usize]));
        // Retain Writer through append return as in C++; access its borrowed
        // buffer directly so its scratch/names owner is not destroyed early.
        #[cfg(not(target_os = "wasi"))]
        {
            if writer.out_.len() < kFlushBytes {
                return Ok(());
            }
            if self.spill_.is_none() {
                self.spill_ = stdio::Stream::temporary();
            }
            self.failed_ = self.failed_
                || self
                    .spill_
                    .as_mut()
                    .is_none_or(|spill| spill.write(writer.out_.as_bytes()) != writer.out_.len());
            self.spilled_ = self.spilled_.wrapping_add(writer.out_.len() as u64);
            writer.out_.erase_suffix(0);
        }
        Ok(())
    }
    fn copy_range(&mut self, file: &mut stdio::Stream, mut first: u64, last: u64) -> bool {
        if first < self.spilled_ {
            let end = if last < self.spilled_ {
                last
            } else {
                self.spilled_
            };
            // copy_to rejects failed streams first, so positive spilled_ has a
            // spill; the offset cast matches C++ long.
            let spill = self.spill_.as_mut().unwrap();
            if spill.seek(first as std::ffi::c_long, 0) != 0 {
                return false;
            }
            let mut chunk = [0u8; 1 << 16];
            let mut left = end.wrapping_sub(first);
            while left != 0 {
                let count = if left < chunk.len() as u64 {
                    left as usize
                } else {
                    chunk.len()
                };
                if spill.read_into(&mut chunk[..count]) != count
                    || file.write(&chunk[..count]) != count
                {
                    return false;
                }
                left = left.wrapping_sub(count as u64);
            }
            first = end;
        }
        if first >= last {
            return true;
        }
        let at = first.wrapping_sub(self.spilled_) as usize;
        let count = last.wrapping_sub(first) as usize;
        let bytes = &self.buffer_.as_bytes()[at..at + count];
        file.write(bytes) == count
    }

    pub fn copy_to(&mut self, file: &mut stdio::Stream) -> bool {
        if self.failed_ {
            return false;
        }
        if !self.order_.is_empty() {
            let total = self.spilled_.wrapping_add(self.buffer_.len() as u64);
            for i in 0..self.order_.len() {
                let append = self.order_[i];
                let next = append.wrapping_add(1) as usize;
                let last = if next < self.starts_.len() {
                    self.starts_[next]
                } else {
                    total
                };
                if !self.copy_range(file, self.starts_[append as usize], last) {
                    return false;
                }
            }
            return true;
        }
        if let Some(spill) = self.spill_.as_mut() {
            // The source's rewind clears error and EOF exactly here.
            spill.rewind();
            let mut chunk = [0u8; 1 << 16];
            loop {
                let count = spill.read_into(&mut chunk);
                if count == 0 {
                    break;
                }
                if file.write(&chunk[..count]) != count {
                    return false;
                }
            }
            if spill.error() != 0 {
                return false;
            }
        }
        file.write(self.buffer_.as_bytes()) == self.buffer_.len()
    }
}
pub fn write_program_file_definitions(
    program: &Program,
    definitions: &mut DefinitionStream,
    path: &ByteString,
) -> Result<bool, StringError> {
    let Some(file) = stdio::Stream::open_terminated(path.as_bytes_with_nul(), c"wb") else {
        return Ok(false);
    };
    let mut file = Some(file);
    let mut buffer = ByteString::new();
    crate::compat::cpp_try!(buffer.reserve(kFlushBytes + 4096));
    let mut writer = Writer::new(program, &mut buffer, Some(&mut file));
    writer.use_definitions(definitions);
    crate::compat::cpp_try!(writer.write());
    let written = writer.flush();
    Ok(writer.close_sink() == 0 && written)
}
