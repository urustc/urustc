//! Translation of dev/src/abi/facts/abi_fact_reader.cpp.
use super::abi_fact_case_h::{
    CaseReader, Entry, FactLine, FactVocabulary, FactWord, FactWordClass, Prefix, kNotFactWord,
};
use super::abi_graph_h::AbiGraph;
use super::abi_mangle_h::{self, *};
use super::internal_error_h::InternalError;
use super::stack_budget_h::stack_budget_bytes;
use crate::compat::BadAlloc;
use crate::compat::byte_string::{ByteString, StringError};
use std::ffi::CStr;
use std::sync::LazyLock;

#[derive(Debug)]
pub enum VocabularyError {
    Allocation(BadAlloc),
    String(StringError),
    Internal(InternalError),
}
impl From<BadAlloc> for VocabularyError {
    fn from(value: BadAlloc) -> Self {
        Self::Allocation(value)
    }
}
impl From<StringError> for VocabularyError {
    fn from(value: StringError) -> Self {
        Self::String(value)
    }
}

impl FactVocabulary {
    pub fn new() -> Result<Self, VocabularyError> {
        let none_ = FactWordClass {
            definition: kNotFactWord,
            target: kNotFactWord,
            function_form: kNotFactWord,
            record: kNotFactWord,
            qualifier: kNotFactWord,
            special_terminal: kNotFactWord,
            type_form: kNotFactWord,
            prefix: kNotFactWord,
            argument_form: kNotFactWord,
            expression_form: kNotFactWord,
            context_form: kNotFactWord,
            entity_form: kNotFactWord,
            word: kNotFactWord,
            builtin: ABI_BUILTIN_TYPE_NONE,
            terminal: ABI_TERMINAL_NONE,
        };
        let mut this = Self {
            none_,
            slots_: [Entry {
                text: None,
                length: 0,
                word_class: none_,
            }; Self::kSlots as usize],
            lengths_by_first_: [0; 256],
            // Every prefix slot is assigned before publication below. Rust
            // requires valid values even while constructing the enclosing owner.
            prefixes_: [Prefix {
                text: c"",
                length: 0,
                value: 0,
                next: 0,
            }; ABI_FACT_PREFIX_COUNT as usize],
            prefix_lengths_: [0; ABI_FACT_PREFIX_COUNT as usize],
            first_prefix_: [0; 256],
        };
        crate::compat::cpp_try!(
            this.add_family::<AbiFactDefinition>(ABI_FACT_DEFINITION_COUNT, |word| {
                &mut word.definition
            })
        );
        crate::compat::cpp_try!(
            this.add_family::<AbiFactTarget>(ABI_FACT_TARGET_COUNT, |word| &mut word.target)
        );
        crate::compat::cpp_try!(
            this.add_family::<AbiFactFunctionForm>(ABI_FACT_FUNCTION_COUNT, |word| {
                &mut word.function_form
            })
        );
        crate::compat::cpp_try!(
            this.add_family::<AbiFactRecord>(ABI_FACT_RECORD_COUNT, |word| &mut word.record)
        );
        crate::compat::cpp_try!(
            this.add_family::<AbiFactQualifier>(ABI_FACT_QUALIFIER_COUNT, |word| {
                &mut word.qualifier
            })
        );
        crate::compat::cpp_try!(
            this.add_family::<AbiFactSpecialTerminal>(ABI_FACT_TERMINAL_COUNT, |word| {
                &mut word.special_terminal
            })
        );
        crate::compat::cpp_try!(
            this.add_family::<AbiFactTypeForm>(ABI_FACT_TYPE_COUNT, |word| &mut word.type_form)
        );
        crate::compat::cpp_try!(
            this.add_family::<AbiFactTypePrefix>(ABI_FACT_PREFIX_COUNT, |word| &mut word.prefix)
        );
        crate::compat::cpp_try!(
            this.add_family::<AbiFactArgumentForm>(ABI_FACT_ARGUMENT_COUNT, |word| {
                &mut word.argument_form
            })
        );
        crate::compat::cpp_try!(
            this.add_family::<AbiFactExpressionForm>(ABI_FACT_EXPRESSION_COUNT, |word| {
                &mut word.expression_form
            })
        );
        crate::compat::cpp_try!(
            this.add_family::<AbiFactContextForm>(ABI_FACT_CONTEXT_COUNT, |word| {
                &mut word.context_form
            })
        );
        crate::compat::cpp_try!(
            this.add_family::<AbiFactEntityForm>(ABI_FACT_ENTITY_COUNT, |word| {
                &mut word.entity_form
            })
        );
        crate::compat::cpp_try!(
            this.add_family::<AbiFactWord>(ABI_FACT_WORD_COUNT, |word| &mut word.word)
        );
        let mut kind = ABI_BUILTIN_TYPE_VOID.0 as u32;
        while kind < ABI_BUILTIN_TYPE_COUNT.0 as u32 {
            crate::compat::cpp_try!(
                this.add(abi_builtin_type_word(AbiBuiltinTypeKind(kind as u8)))
            )
            .builtin = AbiBuiltinTypeKind(kind as u8);
            kind += 1;
        }
        kind = ABI_TERMINAL_CONSTRUCTOR_COMPLETE.0 as u32;
        while kind < ABI_TERMINAL_COUNT.0 as u32 {
            crate::compat::cpp_try!(this.add(abi_terminal_word(AbiTerminalKind(kind as u8))))
                .terminal = AbiTerminalKind(kind as u8);
            kind += 1;
        }
        this.first_prefix_.fill(0);
        let mut prefix = ABI_FACT_PREFIX_COUNT;
        while prefix > 0 {
            prefix -= 1;
            let text = AbiFactTypePrefix(prefix as u8).spelling();
            let first = text.to_bytes()[0];
            this.prefix_lengths_[prefix as usize] = text.to_bytes().len() as u32;
            this.prefixes_[prefix as usize] = Prefix {
                text,
                length: this.prefix_lengths_[prefix as usize],
                value: prefix as u8,
                next: this.first_prefix_[first as usize],
            };
            this.first_prefix_[first as usize] = (prefix + 1) as u8;
        }
        Ok(this)
    }

    fn add_family<E: abi_mangle_h::FactVocabulary>(
        &mut self,
        count: u32,
        field: for<'a> fn(&'a mut FactWordClass) -> &'a mut u8,
    ) -> Result<(), VocabularyError> {
        let mut value = 0;
        while value < count {
            *field(crate::compat::cpp_try!(
                self.add(E::from_index(value).spelling())
            )) = value as u8;
            value += 1;
        }
        Ok(())
    }

    fn add(&mut self, text: &'static CStr) -> Result<&mut FactWordClass, VocabularyError> {
        let length = text.to_bytes().len() as u32;
        if length.wrapping_sub(1) >= Self::kLongestWord {
            let mut message =
                crate::compat::cpp_try!(ByteString::concat(b"ABI fact word '", text.to_bytes(),));
            crate::compat::cpp_try!(message.append(b"' does not fit the fact vocabulary's table"));
            return Err(VocabularyError::Internal(crate::compat::cpp_try!(
                InternalError::from_string(message.as_bytes(), InternalError::kNoLocation)
            )));
        }
        let mut slot = Self::hash(text.to_bytes(), length);
        while self.slots_[slot as usize].length != 0 {
            if self.slots_[slot as usize].length == length
                && Self::same_bytes(
                    self.slots_[slot as usize].text.unwrap().to_bytes(),
                    text.to_bytes(),
                    length,
                )
            {
                return Ok(&mut self.slots_[slot as usize].word_class);
            }
            slot = (slot + 1) & (Self::kSlots - 1);
        }
        self.slots_[slot as usize] = Entry {
            text: Some(text),
            length,
            word_class: self.none_,
        };
        self.lengths_by_first_[text.to_bytes()[0] as usize] |= 1u64 << length;
        Ok(&mut self.slots_[slot as usize].word_class)
    }
}

// The C++ object is constructed once before main, not once per case, and only
// in the abimangle tool: frontend_source_sets.mk links abi_fact_reader.cpp and
// abi_fact_definitions.cpp into no other executable, so cppgm has no such
// object and pays nothing for it at start-up. LazyLock supplies Rust's
// synchronized immutable publication; the abimangle entry file records
// initialize_fact_vocabulary in its own ELF startup array, which eagerly
// forces it at the same lifetime boundary there. Every other executable
// shares this library crate but, as in C++, never constructs the table. All
// shipped table additions are allocation-free and valid. No case demand
// constructs or resets the table.
pub static kFactVocabulary: LazyLock<FactVocabulary> = LazyLock::new(|| {
    match FactVocabulary::new() {
        Ok(vocabulary) => vocabulary,
        // As for an exception escaping the C++ static constructor, no main
        // computation may continue after an invalid compiled-in vocabulary.
        Err(_) => std::process::abort(),
    }
});
/// Invoked by the pinned ELF startup loader before main, from the .init_array
/// record of the executable whose C++ counterpart links this translation unit
/// (abimangle); it only forces its own LazyLock, so any call is safe.
pub extern "C" fn initialize_fact_vocabulary() {
    LazyLock::force(&kFactVocabulary);
}

impl<'a> CaseReader<'a> {
    /// text is the case text the words were split from.
    pub fn new(
        graph: &'a mut AbiGraph,
        text: &'a [u8],
        words: &'a [FactWord],
        lines: &'a [FactLine],
    ) -> Self {
        Self {
            graph_: graph,
            text_: text,
            words_: words,
            lines_: lines,
            definitions_: Vec::new(),
            definition_index_: Vec::new(),
            scratch_: Vec::new(),
            stack_base_: 0,
            stack_budget_: stack_budget_bytes(),
        }
    }
}

use super::abi_encoder_h::AbiTarget;
use super::abi_fact_case_h::{Definition, FactError, FunctionFacts};
use super::abi_fact_definitions_cpp::{drop_void_parameter, is_generated_lambda_name};
use super::abi_graph_h::*;
use super::stack_budget_h::stack_bytes_used;
use crate::compat::{sequence, stream::DiagnosticStream, vector};
use std::ptr;

#[derive(Debug)]
pub enum FactReadError {
    Fact(FactError),
    Allocation(BadAlloc),
    String(StringError),
    // The thrown object itself, taken from its slot by the conversion.
    Graph(GraphErrorKind),
}
impl From<BadAlloc> for FactReadError {
    fn from(value: BadAlloc) -> Self {
        Self::Allocation(value)
    }
}
impl From<StringError> for FactReadError {
    fn from(value: StringError) -> Self {
        Self::String(value)
    }
}
impl From<GraphError> for FactReadError {
    fn from(value: GraphError) -> Self {
        Self::Graph(value.into_kind())
    }
}

// The helpers below take a word's bytes, read through the text it was split
// from (CaseReader::text_of); the C++ reads them through the word's pointer.
pub(super) fn word_at(words: &[FactWord], index: u32) -> FactWord {
    words[index as usize]
}
pub(super) fn classify(word: &[u8]) -> &'static FactWordClass {
    FactWord::classify(word)
}
pub(super) fn is_word<E: abi_mangle_h::FactVocabulary>(word: &[u8], value: E) -> bool {
    FactWord::is(word, value)
}
pub(super) fn quoted(
    prefix: &[u8],
    word: &[u8],
    suffix: &[u8],
) -> Result<ByteString, FactReadError> {
    let mut text = crate::compat::cpp_try!(FactWord::str(word));
    // const char* + string&& inserts into the temporary, then + suffix appends.
    crate::compat::cpp_try!(text.insert_prefix(prefix));
    crate::compat::cpp_try!(text.append(suffix));
    Ok(text)
}

fn word_hash(word: &[u8]) -> u32 {
    let mut hash = 2166136261u32;
    let mut i = 0;
    while i < word.len() {
        hash ^= word[i] as u32;
        hash = hash.wrapping_mul(16777619);
        i += 1;
    }
    hash
}
fn same_word(left: &[u8], right: &[u8]) -> bool {
    left.len() == right.len() && left == right
}
fn terminal_kind(word: &[u8], word_class: &FactWordClass, kind: &mut AbiTerminalKind) -> bool {
    *kind = word_class.terminal;
    *kind != ABI_TERMINAL_NONE || abi_find_terminal_kind(word, word.len(), kind)
}
fn is_placeholder(word: &[u8]) -> bool {
    word.is_empty()
        || is_word(word, ABI_FACT_WORD_PLACEHOLDER)
        || is_word(word, ABI_FACT_WORD_OPERATOR)
}
fn is_member_scope(graph: &AbiGraph, scope: AbiNode) -> bool {
    scope != ABI_NONE && graph.kind(scope) != ABI_NODE_STD
}

impl CaseReader<'_> {
    pub(super) fn fail<T>(&self, line: u32, message: &[u8]) -> Result<T, FactReadError> {
        let mut text = DiagnosticStream::new();
        text.insert(b"ABI fact line ");
        text.insert_size(self.lines_[line as usize].number as usize);
        text.insert(b": ");
        text.insert(message);
        Err(FactReadError::Fact(crate::compat::cpp_try!(
            FactError::new(crate::compat::cpp_try!(text.str()).as_bytes())
        )))
    }

    fn index_definitions(&mut self) -> Result<(), FactReadError> {
        let mut line = 0;
        while line < self.line_count() {
            let kind = self.lines_[line as usize].definition;
            if kind == kNotFactWord {
                line += 1;
                continue;
            }
            if self.line_size(line) < 3 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(b"incomplete definition",))
                        .as_bytes(),
                );
            }
            let id = word_at(self.words_from(self.line_words(line)), 1);
            crate::compat::cpp_try!(vector::push(
                &mut self.definitions_,
                Definition {
                    id,
                    line,
                    kind: AbiFactDefinition(kind),
                    state: 0,
                    node: ABI_NONE,
                },
            ));
            line += 1;
        }
        let mut size = 16u32;
        while (size as usize) < self.definitions_.len() * 2 {
            size = size.wrapping_mul(2);
        }
        crate::compat::cpp_try!(vector::assign(
            &mut self.definition_index_,
            size as usize,
            0,
        ));
        let mut i = 0;
        while i < self.definitions_.len() {
            let id = self.definitions_[i].id;
            let mut position = word_hash(self.text_of(&id)) & (size - 1);
            while self.definition_index_[position as usize] != 0 {
                if same_word(
                    self.text_of(
                        &self.definitions_[self.definition_index_[position as usize] as usize - 1]
                            .id,
                    ),
                    self.text_of(&id),
                ) {
                    return self.fail(
                        self.definitions_[i].line,
                        crate::compat::cpp_try!(quoted(
                            b"duplicate ABI definition id '",
                            self.text_of(&id),
                            b"'",
                        ))
                        .as_bytes(),
                    );
                }
                position = (position + 1) & (size - 1);
            }
            self.definition_index_[position as usize] = i as u32 + 1;
            i += 1;
        }
        Ok(())
    }

    fn find_definition(&self, id: &FactWord) -> i32 {
        let mask = self.definition_index_.len().wrapping_sub(1) as u32;
        let mut position = word_hash(self.text_of(id)) & mask;
        while self.definition_index_[position as usize] != 0 {
            let index = self.definition_index_[position as usize] - 1;
            if same_word(
                self.text_of(&self.definitions_[index as usize].id),
                self.text_of(id),
            ) {
                return index as i32;
            }
            position = (position + 1) & mask;
        }
        -1
    }

    pub(super) fn is_defined_as(&self, id: &FactWord, kind: AbiFactDefinition) -> bool {
        let index = self.find_definition(id);
        index >= 0 && self.definitions_[index as usize].kind == kind
    }

    fn resolve(&mut self, index: u32) -> Result<AbiNode, FactReadError> {
        // Copy only this trivial record, ending its Rust borrow before nested
        // demands. index_definitions has finished; no demand grows definitions.
        let definition = self.definitions_[index as usize];
        if definition.state == 2 {
            return Ok(definition.node);
        }
        if definition.state == 1 {
            return self.fail(
                definition.line,
                crate::compat::cpp_try!(quoted(
                    b"recursive ABI definition '",
                    self.text_of(&definition.id),
                    b"'",
                ))
                .as_bytes(),
            );
        }
        let marker = 0u8;
        if stack_bytes_used(self.stack_base_, ptr::addr_of!(marker) as usize) > self.stack_budget_ {
            return self.fail(
                definition.line,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"ABI definitions nested too deeply",
                ))
                .as_bytes(),
            );
        }
        self.definitions_[index as usize].state = 1;
        let node = crate::compat::cpp_try!(self.read_definition(&definition));
        self.definitions_[index as usize].node = node;
        self.definitions_[index as usize].state = 2;
        Ok(node)
    }

    pub(super) fn reference(
        &mut self,
        id: &FactWord,
        kind: AbiFactDefinition,
        what: &[u8],
    ) -> Result<AbiNode, FactReadError> {
        let index = self.find_definition(id);
        if index < 0 || self.definitions_[index as usize].kind != kind {
            let text = crate::compat::cpp_try!(FactWord::str(self.text_of(id)));
            let mut message = crate::compat::cpp_try!(ByteString::from_bytes(b"unknown ABI "));
            crate::compat::cpp_try!(message.append(what));
            crate::compat::cpp_try!(message.append(b" '"));
            crate::compat::cpp_try!(message.append(text.as_bytes()));
            crate::compat::cpp_try!(message.append(b"'"));
            return Err(FactReadError::Fact(crate::compat::cpp_try!(
                FactError::new(message.as_bytes())
            )));
        }
        self.resolve(index as u32)
    }

    pub(super) fn index_value(&self, line: u32, word: &FactWord) -> Result<u32, FactReadError> {
        if word.length == 0 || word.length > 9 {
            return self.fail(
                line,
                crate::compat::cpp_try!(quoted(b"invalid ABI index '", self.text_of(word), b"'"))
                    .as_bytes(),
            );
        }
        let mut value = 0u32;
        let mut i = 0;
        while i < word.length {
            let byte = self.text_of(word)[i as usize];
            if !byte.is_ascii_digit() {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(quoted(
                        b"invalid ABI index '",
                        self.text_of(word),
                        b"'"
                    ))
                    .as_bytes(),
                );
            }
            value = value.wrapping_mul(10).wrapping_add((byte - b'0') as u32);
            i += 1;
        }
        Ok(value)
    }

    pub(super) fn integer_value(&self, line: u32, word: &FactWord) -> Result<i64, FactReadError> {
        let negative = word.length != 0 && self.text_of(word)[0] == b'-';
        let start = if negative { 1 } else { 0 };
        if word.length == start {
            return self.fail(
                line,
                crate::compat::cpp_try!(quoted(b"invalid ABI integer '", self.text_of(word), b"'"))
                    .as_bytes(),
            );
        }
        let mut magnitude = 0u64;
        let mut i = start;
        while i < word.length {
            let c = self.text_of(word)[i as usize];
            if !c.is_ascii_digit() {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(quoted(
                        b"invalid ABI integer '",
                        self.text_of(word),
                        b"'"
                    ))
                    .as_bytes(),
                );
            }
            let digit = (c - b'0') as u64;
            if magnitude > (u64::MAX - digit) / 10 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(quoted(
                        b"ABI integer out of range '",
                        self.text_of(word),
                        b"'",
                    ))
                    .as_bytes(),
                );
            }
            magnitude = magnitude * 10 + digit;
            i += 1;
        }
        if negative && magnitude > 1u64 << 63 {
            return self.fail(
                line,
                crate::compat::cpp_try!(quoted(
                    b"ABI integer out of range '",
                    self.text_of(word),
                    b"'"
                ))
                .as_bytes(),
            );
        }
        Ok(if negative {
            0u64.wrapping_sub(magnitude)
        } else {
            magnitude
        } as i64)
    }

    pub(super) fn flag_value(&self, line: u32, word: &FactWord) -> Result<bool, FactReadError> {
        let mut value = false;
        if !abi_fact_flag_from_spelling(self.text_of(word), word.length as usize, &mut value) {
            return self.fail(
                line,
                crate::compat::cpp_try!(quoted(
                    b"expected boolean ABI word, got '",
                    self.text_of(word),
                    b"'",
                ))
                .as_bytes(),
            );
        }
        Ok(value)
    }

    pub(super) fn qualified_name(
        &mut self,
        line: u32,
        mut text: *const u8,
        mut length: u32,
    ) -> Result<AbiNode, FactReadError> {
        if length >= 2 && self.text_of(&FactWord { text, length })[..2] == *b"::" {
            text = text.wrapping_add(2);
            length -= 2;
        }
        if length == 0 {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(b"empty ABI qualified name",))
                    .as_bytes(),
            );
        }
        let text_word = FactWord { text, length };
        let bytes = self.text_of(&text_word);
        let mut scope = ABI_NONE;
        let mut start = 0;
        let mut first = true;
        while start <= length {
            let mut end = start;
            while end < length
                && !(bytes[end as usize] == b':'
                    && end + 1 < length
                    && bytes[end as usize + 1] == b':')
            {
                end += 1;
            }
            if end == start {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(quoted(
                        b"empty component in ABI name '",
                        self.text_of(&FactWord { text, length }),
                        b"'",
                    ))
                    .as_bytes(),
                );
            }
            if bytes[start as usize..end as usize].contains(&b':') {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(quoted(
                        b"stray ':' in ABI name '",
                        self.text_of(&FactWord { text, length }),
                        b"'",
                    ))
                    .as_bytes(),
                );
            }
            let last = end >= length;
            let word = FactWord {
                text: text.wrapping_add(start as usize),
                length: end - start,
            };
            scope = if first && !last && is_word(self.text_of(&word), ABI_FACT_WORD_STD) {
                crate::compat::cpp_try!(self.graph_.std_scope())
            } else {
                let name = crate::compat::cpp_try!(self.string(&word));
                crate::compat::cpp_try!(self.graph_.name(
                    scope,
                    name,
                    AbiItems::Caller(&[]),
                    0,
                    false
                ))
            };
            first = false;
            start = end + 2;
        }
        Ok(scope)
    }

    fn set_path(
        &mut self,
        line: u32,
        path: &FactWord,
        function: &mut FunctionFacts,
    ) -> Result<(), FactReadError> {
        let mut text = path.text;
        let mut length = path.length;
        if length >= 2 && self.text_of(&FactWord { text, length })[..2] == *b"::" {
            text = text.wrapping_add(2);
            length -= 2;
        }
        let mut split = length;
        let mut i = length;
        let text_word = FactWord { text, length };
        let bytes = self.text_of(&text_word);
        while i >= 2 {
            if bytes[i as usize - 1] == b':' && bytes[i as usize - 2] == b':' {
                split = i - 2;
                break;
            }
            i -= 1;
        }
        let last = if split == length {
            FactWord { text, length }
        } else {
            FactWord {
                text: text.wrapping_add(split as usize + 2),
                length: length - split - 2,
            }
        };
        if last.length == 0 {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(b"function path needs a name",))
                    .as_bytes(),
            );
        }
        if self.text_of(&last).contains(&b':') {
            return self.fail(
                line,
                crate::compat::cpp_try!(quoted(
                    b"stray ':' in ABI name '",
                    self.text_of(path),
                    b"'"
                ))
                .as_bytes(),
            );
        }
        function.scope = if split == length {
            ABI_NONE
        } else {
            crate::compat::cpp_try!(self.qualified_name(line, text, split))
        };
        if split != length
            && is_word(
                self.text_of(&FactWord {
                    text,
                    length: split,
                }),
                ABI_FACT_WORD_STD,
            )
        {
            function.scope = crate::compat::cpp_try!(self.graph_.std_scope());
        }
        function.has_final_component = true;
        function.final_is_placeholder = is_placeholder(self.text_of(&last));
        function.final_component = if function.final_is_placeholder {
            ABI_NONE
        } else {
            crate::compat::cpp_try!(self.string(&last))
        };
        Ok(())
    }

    fn read_function_target(
        &mut self,
        line: u32,
        first: u32,
        function: &mut FunctionFacts,
    ) -> Result<(), FactReadError> {
        let words = self.line_words(line).wrapping_add(first as usize);
        let count = self.line_size(line).wrapping_sub(first);
        if count == 0 {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(b"missing function target",))
                    .as_bytes(),
            );
        }
        let form = word_at(self.words_from(words), 0);
        let function_form = classify(self.text_of(&form)).function_form;
        let words_from = self.words_from(words);
        let word = |i| word_at(words_from, i);
        if function_form == ABI_FACT_FUNCTION_ENCODING.0 {
            if count != 1 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"function encoding takes no operands",
                    ))
                    .as_bytes(),
                );
            }
            function.structured = true;
            return Ok(());
        }
        if function_form == ABI_FACT_FUNCTION_LOCAL.0
            || function_form == ABI_FACT_FUNCTION_LAMBDA.0
            || function_form == ABI_FACT_FUNCTION_NAMESPACE_LAMBDA.0
        {
            let mut terminal = ABI_TERMINAL_NONE;
            let terminal_word = if function_form == ABI_FACT_FUNCTION_NAMESPACE_LAMBDA.0 {
                2
            } else {
                3
            };
            if count <= terminal_word
                || !terminal_kind(
                    self.text_of(&word(terminal_word)),
                    classify(self.text_of(&word(terminal_word))),
                    &mut terminal,
                )
            {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(quoted(
                        b"",
                        self.text_of(&form),
                        b" function target has invalid operands",
                    ))
                    .as_bytes(),
                );
            }
            if function_form == ABI_FACT_FUNCTION_LOCAL.0 {
                if count != 5 {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"local function target has invalid operands",
                        ))
                        .as_bytes(),
                    );
                }
                let name = crate::compat::cpp_try!(self.string(&word(2)));
                function.scope =
                    crate::compat::cpp_try!(self.local_entity(line, &word(1), name, &word(4),));
            } else if function_form == ABI_FACT_FUNCTION_LAMBDA.0 {
                function.scope = crate::compat::cpp_try!(self.closure_entity(
                    line,
                    &word(1),
                    &word(2),
                    words.wrapping_add(4),
                    count - 4,
                ));
            } else {
                let name = crate::compat::cpp_try!(self.string(&word(1)));
                let scope = crate::compat::cpp_try!(self.namespace_path(
                    line,
                    words.wrapping_add(3),
                    count - 3,
                ));
                function.scope = crate::compat::cpp_try!(self.graph_.name(
                    scope,
                    name,
                    AbiItems::Caller(&[]),
                    0,
                    false
                ));
            }
            function.terminal = terminal;
            function.terminal_records = function.terminal_records.wrapping_add(1);
            function.context_records = function.context_records.wrapping_add(1);
            return Ok(());
        }
        let path = function_form == ABI_FACT_FUNCTION_PATH.0;
        if path && count < 2 {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(b"function path needs a name",))
                    .as_bytes(),
            );
        }
        crate::compat::cpp_try!(self.set_path(line, &word(if path { 1 } else { 0 }), function,));
        let mut i = if path { 2 } else { 1 };
        while i < count {
            if path && self.is_defined_as(&word(i), ABI_FACT_DEFINITION_ARGUMENT) {
                let arg = crate::compat::cpp_try!(self.reference(
                    &word(i),
                    ABI_FACT_DEFINITION_ARGUMENT,
                    b"template argument",
                ));
                crate::compat::cpp_try!(vector::push(&mut function.template_args, arg));
            } else {
                let ty = crate::compat::cpp_try!(self.compact_type(
                    line,
                    word(i).text,
                    word(i).length,
                    None,
                ));
                crate::compat::cpp_try!(vector::push(&mut function.params, ty));
            }
            i += 1;
        }
        Ok(())
    }

    pub(super) fn function_entity(
        &mut self,
        line: u32,
        first: u32,
    ) -> Result<AbiNode, FactReadError> {
        let mut function = FunctionFacts::default();
        if is_word(
            self.text_of(&word_at(self.words_from(self.line_words(line)), first)),
            ABI_FACT_FUNCTION_ENCODING,
        ) {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(b"a function entity needs a path",))
                    .as_bytes(),
            );
        }
        crate::compat::cpp_try!(self.read_function_target(line, first, &mut function));
        self.finish_function(line, &mut function)
    }

    fn read_terminal_record(
        &mut self,
        line: u32,
        function: &mut FunctionFacts,
    ) -> Result<(), FactReadError> {
        let words = self.line_words(line);
        let count = self.line_size(line);
        function.terminal_records = function.terminal_records.wrapping_add(1);
        if function.terminal_records > 1 {
            return self.fail(
                line,
                crate::compat::cpp_try!(
                    ByteString::from_bytes(b"multiple ABI function terminals",)
                )
                .as_bytes(),
            );
        }
        let form = word_at(self.words_from(words), 0);
        let words_from = self.words_from(words);
        let word = |i| word_at(words_from, i);
        let record = self.lines_[line as usize].record;
        if record == ABI_FACT_RECORD_CONVERSION_TERMINAL.0 {
            if count < 2 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"conversion-terminal needs a type",
                    ))
                    .as_bytes(),
                );
            }
            let ty =
                crate::compat::cpp_try!(self.type_spec(line, words.wrapping_add(1), count - 1,));
            function.terminal_unqualified =
                crate::compat::cpp_try!(self.graph_.conversion_name(ty));
            return Ok(());
        }
        if count < 2 {
            return self.fail(
                line,
                crate::compat::cpp_try!(quoted(b"", self.text_of(&form), b" has invalid operands"))
                    .as_bytes(),
            );
        }
        if record == ABI_FACT_RECORD_TERMINAL_SOURCE.0 {
            if count != 2 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"terminal-source takes one name",
                    ))
                    .as_bytes(),
                );
            }
            function.terminal_unqualified = crate::compat::cpp_try!(self.string(&word(1)));
            return Ok(());
        }
        let operand = classify(self.text_of(&word(1)));
        if record == ABI_FACT_RECORD_OPERATOR_TERMINAL.0
            && operand.special_terminal == ABI_FACT_TERMINAL_LITERAL.0
        {
            if count != 3 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"operator-terminal has invalid operands",
                    ))
                    .as_bytes(),
                );
            }
            let name = crate::compat::cpp_try!(self.string(&word(2)));
            function.terminal_unqualified =
                crate::compat::cpp_try!(self.graph_.literal_operator_name(name));
            return Ok(());
        }
        let inherited_complete = operand.special_terminal == ABI_FACT_TERMINAL_INHERITED_COMPLETE.0;
        if record == ABI_FACT_RECORD_TERMINAL.0
            && (inherited_complete
                || operand.special_terminal == ABI_FACT_TERMINAL_INHERITED_BASE.0)
        {
            if count != 3 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"an inherited constructor terminal needs its base class type",
                    ))
                    .as_bytes(),
                );
            }
            let ty = crate::compat::cpp_try!(self.compact_type(
                line,
                word(2).text,
                word(2).length,
                None,
            ));
            function.terminal_unqualified = crate::compat::cpp_try!(self.graph_.ctor_dtor_name(
                if inherited_complete {
                    ABI_TERMINAL_CONSTRUCTOR_COMPLETE
                } else {
                    ABI_TERMINAL_CONSTRUCTOR_BASE
                },
                ty,
            ));
            return Ok(());
        }
        let mut kind = ABI_TERMINAL_NONE;
        if count != 2 || !terminal_kind(self.text_of(&word(1)), operand, &mut kind) {
            return self.fail(
                line,
                crate::compat::cpp_try!(quoted(
                    b"unknown ABI terminal '",
                    self.text_of(&word(1)),
                    b"'"
                ))
                .as_bytes(),
            );
        }
        if record == ABI_FACT_RECORD_OPERATOR_TERMINAL.0
            && abi_terminal_is_constructor_or_destructor(kind)
        {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"operator-terminal names an operator",
                ))
                .as_bytes(),
            );
        }
        function.terminal = kind;
        Ok(())
    }

    fn read_name_record(
        &mut self,
        line: u32,
        function: &mut FunctionFacts,
    ) -> Result<(), FactReadError> {
        let words = self.line_words(line);
        let count = self.line_size(line);
        let words_from = self.words_from(words);
        let word = |i| word_at(words_from, i);
        if !function.structured {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"structured ABI name records require a function encoding target",
                ))
                .as_bytes(),
            );
        }
        if function.context_records != 0 {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"name components cannot follow a local context",
                ))
                .as_bytes(),
            );
        }
        let record = self.lines_[line as usize].record;
        if record == ABI_FACT_RECORD_NAME_STD.0 {
            if count != 1 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(b"name-std takes no operands",))
                        .as_bytes(),
                );
            }
            if function.has_final_component || function.scope != ABI_NONE {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"name-std must precede the name components",
                    ))
                    .as_bytes(),
                );
            }
            function.scope = crate::compat::cpp_try!(self.graph_.std_scope());
            return Ok(());
        }
        if record == ABI_FACT_RECORD_COMPONENT_ABI_TAG.0 {
            if count != 2 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"component-abi-tag takes one tag",
                    ))
                    .as_bytes(),
                );
            }
            if !function.has_final_component || function.final_is_placeholder {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"component ABI tag has no preceding name component",
                    ))
                    .as_bytes(),
                );
            }
            let tag = crate::compat::cpp_try!(self.string(&word(1)));
            crate::compat::cpp_try!(vector::push(&mut function.component_tags, tag));
            return Ok(());
        }
        if function.has_final_component {
            if function.final_is_placeholder {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"a placeholder name component must be last",
                    ))
                    .as_bytes(),
                );
            }
            let mut component = function.final_component;
            if self.graph_.kind(component) == ABI_NODE_STRING {
                component = crate::compat::cpp_try!(self.graph_.name(
                    function.scope,
                    component,
                    AbiItems::Caller(&function.component_tags),
                    0,
                    false,
                ));
            } else if !function.component_tags.is_empty() {
                component = crate::compat::cpp_try!(
                    self.graph_
                        .with_tags(component, AbiItems::Caller(&function.component_tags))
                );
            }
            function.scope = component;
            function.component_tags.clear();
            function.has_final_component = false;
        }
        if record == ABI_FACT_RECORD_NAME_SOURCE.0 {
            if count != 2 && count != 3 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"name-source has invalid operands",
                    ))
                    .as_bytes(),
                );
            }
            function.has_final_component = true;
            function.final_is_placeholder = is_placeholder(self.text_of(&word(1)));
            function.final_component = if function.final_is_placeholder {
                ABI_NONE
            } else {
                crate::compat::cpp_try!(self.string(&word(1)))
            };
            return Ok(());
        }
        if count < 7 {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"name-template has invalid operands",
                ))
                .as_bytes(),
            );
        }
        crate::compat::cpp_try!(self.argument_list(words.wrapping_add(6), count - 6, None));
        let component;
        if is_word(self.text_of(&word(4)), ABI_FACT_WORD_PLACEHOLDER) {
            let name = crate::compat::cpp_try!(self.string(&word(1)));
            let templ = crate::compat::cpp_try!(self.graph_.name(
                function.scope,
                name,
                AbiItems::Caller(&[]),
                0,
                false
            ));
            component = crate::compat::cpp_try!(
                self.graph_
                    .template_id(templ, AbiItems::Caller(&self.scratch_))
            );
        } else {
            let kind =
                abi_standard_substitution_kind(self.text_of(&word(4)), word(4).length as usize);
            if kind == ABI_STANDARD_SUBSTITUTION_NONE {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(quoted(
                        b"unknown standard substitution '",
                        self.text_of(&word(4)),
                        b"'",
                    ))
                    .as_bytes(),
                );
            }
            if function.scope != ABI_NONE && self.graph_.kind(function.scope) != ABI_NODE_STD {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"a standard substitution must be the first name component",
                    ))
                    .as_bytes(),
                );
            }
            let abbreviation = crate::compat::cpp_try!(self.graph_.std_abbreviation(kind));
            component = if crate::compat::cpp_try!(self.flag_value(line, &word(5))) {
                abbreviation
            } else {
                crate::compat::cpp_try!(
                    self.graph_
                        .template_id(abbreviation, AbiItems::Caller(&self.scratch_))
                )
            };
            function.scope = ABI_NONE;
        }
        function.has_final_component = true;
        function.final_is_placeholder = false;
        function.final_component = component;
        Ok(())
    }

    fn read_context_record(
        &mut self,
        line: u32,
        function: &mut FunctionFacts,
    ) -> Result<(), FactReadError> {
        let words = self.line_words(line);
        let count = self.line_size(line);
        let words_from = self.words_from(words);
        let word = |i| word_at(words_from, i);
        if !function.structured {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"structured ABI name records require a function encoding target",
                ))
                .as_bytes(),
            );
        }
        function.context_records = function.context_records.wrapping_add(1);
        if function.context_records > 1 {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"multiple ABI function context kinds",
                ))
                .as_bytes(),
            );
        }
        if function.has_final_component || function.scope != ABI_NONE {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"a local context cannot follow name components",
                ))
                .as_bytes(),
            );
        }
        let record = self.lines_[line as usize].record;
        if record == ABI_FACT_RECORD_LOCAL_CONTEXT.0 {
            if count != 4 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"local-context has invalid operands",
                    ))
                    .as_bytes(),
                );
            }
            let name = crate::compat::cpp_try!(self.string(&word(2)));
            function.scope =
                crate::compat::cpp_try!(self.local_entity(line, &word(1), name, &word(3)));
            function.generated_lambda = is_generated_lambda_name(self.text_of(&word(2)));
        } else if record == ABI_FACT_RECORD_LAMBDA_CONTEXT.0 {
            if count < 3 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"lambda-context has invalid operands",
                    ))
                    .as_bytes(),
                );
            }
            function.scope = crate::compat::cpp_try!(self.closure_entity(
                line,
                &word(1),
                &word(2),
                words.wrapping_add(3),
                count - 3,
            ));
        } else {
            if count < 2 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"namespace-lambda-context needs a source name",
                    ))
                    .as_bytes(),
                );
            }
            let name = crate::compat::cpp_try!(self.string(&word(1)));
            let scope = crate::compat::cpp_try!(self.namespace_path(
                line,
                words.wrapping_add(2),
                count - 2,
            ));
            function.scope = crate::compat::cpp_try!(self.graph_.name(
                scope,
                name,
                AbiItems::Caller(&[]),
                0,
                false
            ));
        }
        Ok(())
    }

    fn read_function_record(
        &mut self,
        line: u32,
        function: &mut FunctionFacts,
    ) -> Result<(), FactReadError> {
        let words = self.line_words(line);
        let count = self.line_size(line);
        let words_from = self.words_from(words);
        let word = |i| word_at(words_from, i);
        match AbiFactRecord(self.lines_[line as usize].record) {
            ABI_FACT_RECORD_PARAM => {
                let ty =
                    crate::compat::cpp_try!(
                        self.type_spec(line, words.wrapping_add(1), count - 1,)
                    );
                crate::compat::cpp_try!(vector::push(&mut function.params, ty));
                return Ok(());
            }
            ABI_FACT_RECORD_RESULT => {
                if function.result != ABI_NONE {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"multiple ABI function result types",
                        ))
                        .as_bytes(),
                    );
                }
                function.result =
                    crate::compat::cpp_try!(
                        self.type_spec(line, words.wrapping_add(1), count - 1,)
                    );
                return Ok(());
            }
            ABI_FACT_RECORD_VARIADIC => {
                if count != 1 {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"variadic takes no operands",
                        ))
                        .as_bytes(),
                    );
                }
                if function.variadic {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"multiple ABI variadic markers",
                        ))
                        .as_bytes(),
                    );
                }
                function.variadic = true;
                return Ok(());
            }
            ABI_FACT_RECORD_ABI_TAG => {
                if count != 2 {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(b"abi-tag takes one tag",))
                            .as_bytes(),
                    );
                }
                let tag = crate::compat::cpp_try!(self.string(&word(1)));
                crate::compat::cpp_try!(vector::push(&mut function.tags, tag));
                return Ok(());
            }
            ABI_FACT_RECORD_QUALIFIER | ABI_FACT_RECORD_FUNCTION_QUALIFIER => {
                if count < 2 {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"function qualifier needs at least one qualifier",
                        ))
                        .as_bytes(),
                    );
                }
                let mut i = 1;
                while i < count {
                    let qualifier = classify(self.text_of(&word(i))).qualifier;
                    if qualifier == kNotFactWord {
                        return self.fail(
                            line,
                            crate::compat::cpp_try!(quoted(
                                b"unknown function qualifier '",
                                self.text_of(&word(i)),
                                b"'",
                            ))
                            .as_bytes(),
                        );
                    }
                    function.qualifiers |= abi_qualifier(AbiFactQualifier(qualifier)).0 as u32;
                    i += 1;
                }
                if function.qualifiers & ABI_QUALIFIER_LVALUE_REF.0 as u32 != 0
                    && function.qualifiers & ABI_QUALIFIER_RVALUE_REF.0 as u32 != 0
                {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"conflicting ABI function reference qualifiers",
                        ))
                        .as_bytes(),
                    );
                }
                return Ok(());
            }
            ABI_FACT_RECORD_FUNCTION_TEMPLATE_ARG => {
                if count != 2 {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"function-template-arg takes one id",
                        ))
                        .as_bytes(),
                    );
                }
                let arg = crate::compat::cpp_try!(self.reference(
                    &word(1),
                    ABI_FACT_DEFINITION_ARGUMENT,
                    b"template argument",
                ));
                crate::compat::cpp_try!(vector::push(&mut function.template_args, arg));
                return Ok(());
            }
            ABI_FACT_RECORD_FUNCTION_TEMPLATE_PREFIX => {
                if count != 2 {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"function-template-prefix takes one key",
                        ))
                        .as_bytes(),
                    );
                }
                return Ok(());
            }
            ABI_FACT_RECORD_OPERATOR_TERMINAL
            | ABI_FACT_RECORD_CONVERSION_TERMINAL
            | ABI_FACT_RECORD_TERMINAL
            | ABI_FACT_RECORD_TERMINAL_SOURCE => return self.read_terminal_record(line, function),
            ABI_FACT_RECORD_NAME_SOURCE
            | ABI_FACT_RECORD_NAME_STD
            | ABI_FACT_RECORD_NAME_TEMPLATE
            | ABI_FACT_RECORD_COMPONENT_ABI_TAG => return self.read_name_record(line, function),
            ABI_FACT_RECORD_LOCAL_CONTEXT
            | ABI_FACT_RECORD_LAMBDA_CONTEXT
            | ABI_FACT_RECORD_NAMESPACE_LAMBDA_CONTEXT => {
                return self.read_context_record(line, function);
            }
            _ => {}
        }
        self.fail(
            line,
            crate::compat::cpp_try!(quoted(
                b"unknown ABI function record '",
                self.text_of(&word(0)),
                b"'",
            ))
            .as_bytes(),
        )
    }

    fn finish_function(
        &mut self,
        line: u32,
        function: &mut FunctionFacts,
    ) -> Result<AbiNode, FactReadError> {
        drop_void_parameter(self.graph_, &mut function.params);
        if function.terminal == ABI_TERMINAL_NONE
            && function.terminal_unqualified == ABI_NONE
            && function.generated_lambda
            && !function.has_final_component
        {
            function.terminal = ABI_TERMINAL_CALL;
        }
        let mut scope = function.scope;
        let mut final_component = function.final_component;
        let mut component_tags = crate::compat::cpp_try!(sequence::copy(&function.component_tags));
        if function.terminal != ABI_TERMINAL_NONE || function.terminal_unqualified != ABI_NONE {
            if function.has_final_component && !function.final_is_placeholder {
                if self.graph_.kind(final_component) == ABI_NODE_STRING {
                    final_component = crate::compat::cpp_try!(self.graph_.name(
                        scope,
                        final_component,
                        AbiItems::Caller(&component_tags),
                        0,
                        false,
                    ));
                }
                scope = final_component;
                component_tags.clear();
            }
            if function.terminal != ABI_TERMINAL_NONE {
                let operands = function.params.len()
                    + if is_member_scope(self.graph_, scope) {
                        1
                    } else {
                        0
                    };
                let kind = abi_terminal_for_operands(function.terminal, operands);
                final_component = if abi_terminal_is_constructor_or_destructor(kind) {
                    crate::compat::cpp_try!(self.graph_.ctor_dtor_name(kind, ABI_NONE))
                } else {
                    crate::compat::cpp_try!(self.graph_.operator_name(kind))
                };
            } else {
                final_component = function.terminal_unqualified;
            }
        } else if !function.has_final_component || function.final_is_placeholder {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(b"missing ABI function terminal",))
                    .as_bytes(),
            );
        }
        let mut args = Vec::new();
        if self.graph_.kind(final_component) == ABI_NODE_TEMPLATE_ID {
            let data = *self.graph_.node(final_component);
            if self.graph_.kind(data.a) != ABI_NODE_NAME {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"invalid final structured ABI name component",
                    ))
                    .as_bytes(),
                );
            }
            let items = self.graph_.list(final_component);
            crate::compat::cpp_try!(sequence::assign(&mut args, items));
            let templ = *self.graph_.node(data.a);
            let items = self.graph_.list(data.a);
            crate::compat::cpp_try!(sequence::assign(&mut component_tags, items));
            scope = templ.a;
            final_component = templ.b;
        } else if self.graph_.kind(final_component) == ABI_NODE_STD_ABBREVIATION {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"invalid final structured ABI name component",
                ))
                .as_bytes(),
            );
        }
        crate::compat::cpp_try!(sequence::insert(&mut component_tags, &function.tags));
        let mut name = crate::compat::cpp_try!(self.graph_.name(
            scope,
            final_component,
            AbiItems::Caller(&component_tags),
            0,
            false,
        ));
        crate::compat::cpp_try!(sequence::insert(&mut args, &function.template_args));
        if !args.is_empty() {
            name = crate::compat::cpp_try!(self.graph_.template_id(name, AbiItems::Caller(&args)));
        }
        Ok(crate::compat::cpp_try!(self.graph_.function_encoding(
            name,
            function.result,
            &function.params,
            function.variadic,
            function.qualifiers,
        )))
    }

    fn read_target_line(
        &mut self,
        line: u32,
        function: &mut FunctionFacts,
        is_function: &mut bool,
    ) -> Result<AbiTarget, FactReadError> {
        let words = self.line_words(line);
        let count = self.line_size(line);
        let words_from = self.words_from(words);
        let word = |i| word_at(words_from, i);
        let form = AbiFactTarget(self.lines_[line as usize].target);
        let defaults = AbiTarget::default();
        let mut target = AbiTarget {
            kind: abi_target_kind(form),
            ..defaults
        };
        *is_function = false;
        match form {
            ABI_FACT_TARGET_TYPE
            | ABI_FACT_TARGET_TYPEINFO
            | ABI_FACT_TARGET_TYPEINFO_NAME
            | ABI_FACT_TARGET_VTABLE
            | ABI_FACT_TARGET_VTT => {
                target.node =
                    crate::compat::cpp_try!(
                        self.type_spec(line, words.wrapping_add(1), count - 1,)
                    );
            }
            ABI_FACT_TARGET_VARIABLE | ABI_FACT_TARGET_TLS_WRAPPER => {
                let wrapper = form == ABI_FACT_TARGET_TLS_WRAPPER;
                if count != if wrapper { 3 } else { 2 }
                    || (wrapper && !is_word(self.text_of(&word(1)), ABI_FACT_TARGET_VARIABLE))
                {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(if wrapper {
                            b"TLS wrapper must name a variable"
                        } else {
                            b"variable target takes one name"
                        }))
                        .as_bytes(),
                    );
                }
                target.node = crate::compat::cpp_try!(self.named_type(
                    line,
                    word(count - 1).text,
                    word(count - 1).length,
                ));
                let data = *self.graph_.node(target.node);
                if !wrapper
                    && data.kind == ABI_NODE_NAME
                    && data.a == ABI_NONE
                    && data.list_size == 0
                    && data.flags & ABI_FLAG_INTERNAL == 0
                    && self.graph_.kind(data.b) == ABI_NODE_STRING
                {
                    target.kind = ABI_TARGET_C_NAME;
                    target.node = data.b;
                }
            }
            ABI_FACT_TARGET_C_FUNCTION => {
                if count < 2 {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"empty C-linkage ABI function name",
                        ))
                        .as_bytes(),
                    );
                }
                let path = word(1);
                let mut start = path.length;
                while start > 0 && self.text_of(&path)[start as usize - 1] != b':' {
                    start -= 1;
                }
                crate::compat::cpp_try!(self.qualified_name(line, path.text, path.length));
                let mut i = 2;
                while i < count {
                    crate::compat::cpp_try!(self.compact_type(
                        line,
                        word(i).text,
                        word(i).length,
                        None,
                    ));
                    i += 1;
                }
                target.node = crate::compat::cpp_try!(self.string(&FactWord {
                    text: path.text.wrapping_add(start as usize),
                    length: path.length - start,
                }));
            }
            ABI_FACT_TARGET_CONSTRUCTION_VTABLE => {
                if count != 4 {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"construction vtable needs derived, offset, and base",
                        ))
                        .as_bytes(),
                    );
                }
                target.node = crate::compat::cpp_try!(self.compact_type(
                    line,
                    word(1).text,
                    word(1).length,
                    None,
                ));
                target.offset = crate::compat::cpp_try!(self.integer_value(line, &word(2)));
                target.base = crate::compat::cpp_try!(self.compact_type(
                    line,
                    word(3).text,
                    word(3).length,
                    None,
                ));
            }
            ABI_FACT_TARGET_THUNK | ABI_FACT_TARGET_VIRTUAL_BASE_THUNK => {
                let mut next = 2;
                if count < 3 {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"thunk is missing function target",
                        ))
                        .as_bytes(),
                    );
                }
                if form == ABI_FACT_TARGET_VIRTUAL_BASE_THUNK {
                    target.this_adjustment.is_virtual = true;
                    target.this_adjustment.vcall_offset =
                        crate::compat::cpp_try!(self.integer_value(line, &word(1)));
                } else {
                    target.this_adjustment.offset =
                        crate::compat::cpp_try!(self.integer_value(line, &word(1)));
                    if is_word(self.text_of(&word(2)), ABI_FACT_WORD_VIRTUAL_RESULT) {
                        if count < 6 {
                            return self.fail(
                                line,
                                crate::compat::cpp_try!(ByteString::from_bytes(
                                    b"virtual result thunk has invalid offsets",
                                ))
                                .as_bytes(),
                            );
                        }
                        target.has_result_adjustment = true;
                        target.result_adjustment.is_virtual = true;
                        target.result_adjustment.offset =
                            crate::compat::cpp_try!(self.integer_value(line, &word(3)));
                        target.result_adjustment.vcall_offset =
                            crate::compat::cpp_try!(self.integer_value(line, &word(4)));
                        next = 5;
                    } else if !is_word(self.text_of(&word(2)), ABI_FACT_TARGET_FUNCTION) {
                        target.has_result_adjustment = true;
                        target.result_adjustment.offset =
                            crate::compat::cpp_try!(self.integer_value(line, &word(2)));
                        next = 3;
                    }
                }
                if next >= count || !is_word(self.text_of(&word(next)), ABI_FACT_TARGET_FUNCTION) {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"thunk target has invalid operands",
                        ))
                        .as_bytes(),
                    );
                }
                crate::compat::cpp_try!(self.read_function_target(line, next + 1, function,));
                *is_function = true;
            }
            ABI_FACT_TARGET_FUNCTION => {
                crate::compat::cpp_try!(self.read_function_target(line, 1, function));
                *is_function = true;
            }
            _ => {}
        }
        Ok(target)
    }

    pub fn read_target(&mut self) -> Result<AbiTarget, FactReadError> {
        let marker = 0u8;
        self.stack_base_ = ptr::addr_of!(marker) as usize;
        crate::compat::cpp_try!(self.index_definitions());
        let mut i = 0;
        while i < self.definitions_.len() {
            crate::compat::cpp_try!(self.resolve(i as u32));
            i += 1;
        }
        let mut target_line = -1i32;
        let mut line = 0;
        while line < self.line_count() {
            if self.lines_[line as usize].target == kNotFactWord {
                line += 1;
                continue;
            }
            if target_line >= 0 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"ABI case has more than one target",
                    ))
                    .as_bytes(),
                );
            }
            target_line = line as i32;
            line += 1;
        }
        if target_line < 0 {
            return Err(FactReadError::Fact(crate::compat::cpp_try!(
                FactError::new(
                    crate::compat::cpp_try!(ByteString::from_bytes(b"ABI case has no target",))
                        .as_bytes(),
                )
            )));
        }
        let mut function = FunctionFacts::default();
        let mut is_function = false;
        let mut target = crate::compat::cpp_try!(self.read_target_line(
            target_line as u32,
            &mut function,
            &mut is_function,
        ));
        let c_function = self.lines_[target_line as usize].target == ABI_FACT_TARGET_C_FUNCTION.0;
        let mut line = 0;
        while line < self.line_count() {
            if line as i32 == target_line || self.lines_[line as usize].definition != kNotFactWord {
                line += 1;
                continue;
            }
            if !is_function {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(if c_function {
                        b"C-linkage function cannot have ABI function records"
                    } else {
                        b"function records attached to a non-function ABI target"
                    }))
                    .as_bytes(),
                );
            }
            crate::compat::cpp_try!(self.read_function_record(line, &mut function));
            line += 1;
        }
        if is_function {
            target.node =
                crate::compat::cpp_try!(self.finish_function(target_line as u32, &mut function));
        }
        Ok(target)
    }
}

use super::abi_encoder_h::{AbiEncoder, EncoderError, EncoderErrorKind};
use super::abi_stats_h::AbiMangleStats;
use super::file_handle_h::FileHandle;
use super::telemetry_h::note_peak;
use crate::compat::{file_input::path_prefix, stdio};

#[derive(Debug)]
pub enum FactFileError {
    Read(FactReadError),
    // The thrown object itself, taken from its slot by the conversion.
    Encoder(EncoderErrorKind),
}
impl From<FactReadError> for FactFileError {
    fn from(error: FactReadError) -> Self {
        Self::Read(error)
    }
}
impl From<BadAlloc> for FactFileError {
    fn from(error: BadAlloc) -> Self {
        Self::Read(error.into())
    }
}
impl From<StringError> for FactFileError {
    fn from(error: StringError) -> Self {
        Self::Read(error.into())
    }
}
impl From<GraphError> for FactFileError {
    fn from(error: GraphError) -> Self {
        Self::Read(error.into())
    }
}
impl From<EncoderError> for FactFileError {
    fn from(error: EncoderError) -> Self {
        Self::Encoder(error.into_kind())
    }
}

fn is_space(c: u8) -> bool {
    c == b' ' || c == b'\t' || c == b'\r' || c == b'\x0b' || c == b'\x0c'
}
const kReadChunk: usize = 64 * 1024;
const kOutputFlush: usize = 64 * 1024;

// The C++ reference members are borrows for the reader's life. The caller
// retains closing ownership of the output stream.
struct FileReader<'a> {
    graph_: &'a mut AbiGraph,
    encoder_: &'a mut AbiEncoder,
    out_: &'a mut FileHandle,
    stats_: Option<&'a mut AbiMangleStats>,
    case_text_: ByteString,
    line_numbers_: Vec<u32>,
    words_: Vec<FactWord>,
    lines_: Vec<FactLine>,
    output_: ByteString,
    cases_: usize,
    open_case_: bool,
    line_number_: u32,
}
impl<'a> FileReader<'a> {
    fn new(
        graph: &'a mut AbiGraph,
        encoder: &'a mut AbiEncoder,
        out: &'a mut FileHandle,
        stats: Option<&'a mut AbiMangleStats>,
    ) -> Self {
        Self {
            graph_: graph,
            encoder_: encoder,
            out_: out,
            stats_: stats,
            case_text_: ByteString::new(),
            line_numbers_: Vec::new(),
            words_: Vec::new(),
            lines_: Vec::new(),
            output_: ByteString::new(),
            cases_: 0,
            open_case_: false,
            line_number_: 0,
        }
    }

    fn read(&mut self, path: &ByteString) -> Result<(), FactFileError> {
        let mut input = FileHandle::open(path_prefix(path), c"rb");
        if input.get().is_null() {
            let mut message = crate::compat::cpp_try!(ByteString::concat(
                b"unable to open ABI fact file '",
                path.as_bytes(),
            ));
            crate::compat::cpp_try!(message.append(b"'"));
            return Err(FactReadError::Fact(crate::compat::cpp_try!(FactError::new(
                message.as_bytes(),
            )))
            .into());
        }
        let mut partial = ByteString::new();
        let mut chunk = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut chunk, kReadChunk, 0u8));
        self.cases_ = 0;
        self.open_case_ = false;
        self.line_number_ = 0;
        loop {
            let count = input.read_into(&mut chunk);
            if count == 0 {
                break;
            }
            if let Some(stats) = self.stats_.as_deref_mut() {
                #[cfg(not(feature = "telemetry-off"))]
                {
                    stats.source_bytes = stats.source_bytes.wrapping_add(count as u64);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    stats.source_bytes.add_value(count as u64);
                }
            }
            let mut cursor = 0;
            while cursor < count {
                let Some(relative) = stdio::find_byte(&chunk[cursor..count], b'\n') else {
                    crate::compat::cpp_try!(partial.append(&chunk[cursor..count]));
                    break;
                };
                let newline = cursor + relative;
                if partial.is_empty() {
                    crate::compat::cpp_try!(self.line(&chunk[cursor..newline]));
                } else {
                    crate::compat::cpp_try!(partial.append(&chunk[cursor..newline]));
                    crate::compat::cpp_try!(self.line(partial.as_bytes()));
                    crate::compat::cpp_try!(partial.assign(&[]));
                }
                cursor = newline + 1;
            }
        }
        if input.error() != 0 {
            let mut message = crate::compat::cpp_try!(ByteString::concat(
                b"unable to read ABI fact file '",
                path.as_bytes(),
            ));
            crate::compat::cpp_try!(message.append(b"'"));
            return Err(FactReadError::Fact(crate::compat::cpp_try!(FactError::new(
                message.as_bytes(),
            )))
            .into());
        }
        if !partial.is_empty() {
            crate::compat::cpp_try!(self.line(partial.as_bytes()));
        }
        if self.open_case_ {
            crate::compat::cpp_try!(self.finish_case());
        }
        input.close();
        if let Some(stats) = self.stats_.as_deref_mut() {
            #[cfg(not(feature = "telemetry-off"))]
            {
                stats.source_files = stats.source_files.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                stats.source_files.pre_increment();
            }
        }
        if self.cases_ == 0 {
            let message = crate::compat::cpp_try!(ByteString::from_bytes(
                b"ABI fact file contains no cases",
            ));
            return Err(FactReadError::Fact(crate::compat::cpp_try!(FactError::new(
                message.as_bytes(),
            )))
            .into());
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<(), FactFileError> {
        if !self.output_.is_empty()
            && self.out_.write(self.output_.as_bytes()) != self.output_.len()
        {
            let message = crate::compat::cpp_try!(ByteString::from_bytes(
                b"unable to write mangled ABI output",
            ));
            return Err(FactReadError::Fact(crate::compat::cpp_try!(FactError::new(
                message.as_bytes(),
            )))
            .into());
        }
        crate::compat::cpp_try!(self.output_.assign(&[]));
        Ok(())
    }

    fn line(&mut self, bytes: &[u8]) -> Result<(), FactFileError> {
        self.line_number_ = self.line_number_.wrapping_add(1);
        let end = bytes.len();
        let mut first = 0;
        while first < end && is_space(bytes[first]) {
            first += 1;
        }
        if first == end || bytes[first] == b'#' {
            return Ok(());
        }
        let mut first_end = first;
        while first_end < end && !is_space(bytes[first_end]) {
            first_end += 1;
        }
        let keyword = FactWord {
            text: bytes.as_ptr().wrapping_add(first),
            length: (first_end - first) as u32,
        };
        if is_word(keyword.bytes(bytes), ABI_FACT_WORD_CASE) {
            let mut label = first_end;
            while label < end && is_space(bytes[label]) {
                label += 1;
            }
            let mut label_end = label;
            while label_end < end && !is_space(bytes[label_end]) {
                label_end += 1;
            }
            let mut rest = label_end;
            while rest < end && is_space(bytes[rest]) {
                rest += 1;
            }
            if label == label_end || rest != end {
                // std::to_string(uint32_t) fits SSO; + string&& inserts the
                // prefix into that temporary, then appends the suffix.
                let mut digits = [0u8; 10];
                let mut start = digits.len();
                let mut value = self.line_number_;
                loop {
                    start -= 1;
                    digits[start] = b'0' + (value % 10) as u8;
                    value /= 10;
                    if value == 0 {
                        break;
                    }
                }
                let mut message = crate::compat::cpp_try!(ByteString::from_bytes(&digits[start..]));
                crate::compat::cpp_try!(message.insert_prefix(b"ABI fact line "));
                crate::compat::cpp_try!(message.append(b": case takes one label"));
                return Err(FactReadError::Fact(crate::compat::cpp_try!(FactError::new(
                    message.as_bytes(),
                )))
                .into());
            }
            if self.open_case_ {
                crate::compat::cpp_try!(self.finish_case());
            }
            self.open_case_ = true;
            return Ok(());
        }
        crate::compat::cpp_try!(self.case_text_.append(&bytes[first..end]));
        crate::compat::cpp_try!(self.case_text_.push_back(b'\n'));
        crate::compat::cpp_try!(vector::push(&mut self.line_numbers_, self.line_number_));
        self.open_case_ = true;
        Ok(())
    }

    fn split_case(&mut self) -> Result<(), FactFileError> {
        self.words_.clear();
        self.lines_.clear();
        let bytes = self.case_text_.as_bytes();
        let mut cursor = 0;
        for &number in &self.line_numbers_ {
            let first_word = self.words_.len() as u32;
            loop {
                while is_space(bytes[cursor]) {
                    cursor += 1;
                }
                if bytes[cursor] == b'\n' {
                    break;
                }
                let start = cursor;
                while bytes[cursor] != b'\n' && !is_space(bytes[cursor]) {
                    cursor += 1;
                }
                crate::compat::cpp_try!(vector::push(
                    &mut self.words_,
                    FactWord {
                        text: bytes.as_ptr().wrapping_add(start),
                        length: (cursor - start) as u32,
                    },
                ));
            }
            cursor += 1;
            let form = classify(self.words_[first_word as usize].bytes(bytes));
            crate::compat::cpp_try!(vector::push(
                &mut self.lines_,
                FactLine {
                    number,
                    first_word,
                    definition: form.definition,
                    target: form.target,
                    record: form.record,
                },
            ));
        }
        crate::compat::cpp_try!(vector::push(
            &mut self.lines_,
            FactLine {
                number: 0,
                first_word: self.words_.len() as u32,
                definition: kNotFactWord,
                target: kNotFactWord,
                record: kNotFactWord,
            },
        ));
        Ok(())
    }

    fn finish_case(&mut self) -> Result<(), FactFileError> {
        crate::compat::cpp_try!(self.split_case());
        // The reader borrows the graph, words and lines until its last use
        // below (graph reset); it is still destroyed at the end of this scope.
        let mut reader = CaseReader::new(
            self.graph_,
            self.case_text_.as_bytes(),
            &self.words_,
            &self.lines_,
        );
        let target = crate::compat::cpp_try!(reader.read_target());
        crate::compat::cpp_try!(self.encoder_.encode(
            &*reader.graph_,
            self.stats_.as_deref_mut(),
            &target,
            &mut self.output_,
        ));
        crate::compat::cpp_try!(self.output_.push_back(b'\n'));
        self.cases_ = self.cases_.wrapping_add(1);
        if let Some(stats) = self.stats_.as_deref_mut() {
            #[cfg(not(feature = "telemetry-off"))]
            {
                stats.cases = stats.cases.wrapping_add(1);
                stats.targets = stats.targets.wrapping_add(1);
                stats.records = stats.records.wrapping_add((self.lines_.len() - 1) as u64);
                stats.definitions = stats.definitions.wrapping_add(reader.definitions() as u64);
            }
            #[cfg(feature = "telemetry-off")]
            {
                stats.cases.pre_increment();
                stats.targets.pre_increment();
                stats.records.add_value((self.lines_.len() - 1) as u64);
                stats.definitions.add_value(reader.definitions() as u64);
            }
            note_peak(&mut stats.peak_graph_nodes, reader.graph_.size());
            note_peak(&mut stats.peak_graph_bytes, reader.graph_.bytes_reserved());
        }
        crate::compat::cpp_try!(reader.graph_.reset());
        crate::compat::cpp_try!(self.case_text_.assign(&[]));
        self.line_numbers_.clear();
        if self.output_.len() >= kOutputFlush {
            crate::compat::cpp_try!(self.flush());
        }
        Ok(())
    }
}
impl Drop for FileReader<'_> {
    fn drop(&mut self) {
        // C++ member destruction is reverse declaration order. Drop never
        // flushes buffered output and never dereferences the stale word views.
        drop(std::mem::replace(&mut self.output_, ByteString::new()));
        drop(std::mem::take(&mut self.lines_));
        drop(std::mem::take(&mut self.words_));
        drop(std::mem::take(&mut self.line_numbers_));
        drop(std::mem::replace(&mut self.case_text_, ByteString::new()));
    }
}

/// This function neither closes nor flushes the output handle's libc buffer.
pub fn mangle_fact_files(
    paths: &[ByteString],
    out: &mut FileHandle,
    mut stats: Option<&mut AbiMangleStats>,
) -> Result<(), FactFileError> {
    let mut graph = crate::compat::cpp_try!(AbiGraph::new());
    // The encoder keeps the C++ reference and pointer members as identities;
    // each encode call receives the reader's borrows of the same objects.
    let mut encoder = AbiEncoder::new(
        &graph,
        stats.as_deref_mut().map_or(ptr::null_mut(), ptr::from_mut),
    );
    let mut reader = FileReader::new(&mut graph, &mut encoder, out, stats);
    for path in paths {
        crate::compat::cpp_try!(reader.read(path));
    }
    crate::compat::cpp_try!(reader.flush());
    Ok(())
}
