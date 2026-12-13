//! Translation of dev/src/abi/facts/abi_fact_case.h.
use super::abi_fact_reader_cpp::kFactVocabulary;
use super::abi_graph_h::{ABI_NONE, AbiGraph, AbiNode, GraphError};
use super::abi_mangle_h::{self, *};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::{BadAlloc, RuntimeError};

pub const kNotFactWord: u8 = 0xff;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct FactWordClass {
    pub definition: u8,
    pub target: u8,
    pub function_form: u8,
    pub record: u8,
    pub qualifier: u8,
    pub special_terminal: u8,
    pub type_form: u8,
    pub prefix: u8,
    pub argument_form: u8,
    pub expression_form: u8,
    pub context_form: u8,
    pub entity_form: u8,
    pub word: u8,
    pub builtin: AbiBuiltinTypeKind,
    pub terminal: AbiTerminalKind,
}

pub struct FactVocabulary {
    pub(super) slots_: [Entry; Self::kSlots as usize],
    pub(super) lengths_by_first_: [u64; 256],
    pub(super) prefixes_: [Prefix; ABI_FACT_PREFIX_COUNT as usize],
    pub(super) prefix_lengths_: [u32; ABI_FACT_PREFIX_COUNT as usize],
    pub(super) first_prefix_: [u8; 256],
    pub(super) none_: FactWordClass,
}

#[derive(Clone, Copy)]
pub(super) struct Entry {
    pub text: Option<&'static std::ffi::CStr>,
    pub length: u32,
    pub word_class: FactWordClass,
}
#[derive(Clone, Copy)]
pub(super) struct Prefix {
    pub text: &'static std::ffi::CStr,
    pub length: u32,
    pub value: u8,
    pub next: u8,
}

impl FactVocabulary {
    pub(super) const kEntries: u32 = ABI_FACT_DEFINITION_COUNT
        + ABI_FACT_TARGET_COUNT
        + ABI_FACT_FUNCTION_COUNT
        + ABI_FACT_RECORD_COUNT
        + ABI_FACT_QUALIFIER_COUNT
        + ABI_FACT_TERMINAL_COUNT
        + ABI_FACT_TYPE_COUNT
        + ABI_FACT_PREFIX_COUNT
        + ABI_FACT_ARGUMENT_COUNT
        + ABI_FACT_EXPRESSION_COUNT
        + ABI_FACT_CONTEXT_COUNT
        + ABI_FACT_ENTITY_COUNT
        + ABI_FACT_WORD_COUNT
        + ABI_BUILTIN_TYPE_COUNT.0 as u32
        + ABI_TERMINAL_COUNT.0 as u32;
    pub(super) const kSlots: u32 = 512;
    pub(super) const kSlotShift: u32 = 23;
    pub(super) const kLongestWord: u32 = 63;

    /// The C++ find(text, length), over the word's bytes.
    pub fn find(&self, text: &[u8]) -> &FactWordClass {
        let length = text.len() as u32;
        if length.wrapping_sub(1) >= Self::kLongestWord
            || ((self.lengths_by_first_[text[0] as usize] >> length) & 1) == 0
        {
            return &self.none_;
        }
        let mut slot = Self::hash(text, length);
        loop {
            let entry = &self.slots_[slot as usize];
            if entry.length == length
                && Self::same_bytes(entry.text.unwrap().to_bytes(), text, length)
            {
                return &entry.word_class;
            }
            if entry.length == 0 {
                return &self.none_;
            }
            slot = (slot + 1) & (Self::kSlots - 1);
        }
    }

    /// The C++ prefix_at(text, length), over the bytes of a nonempty word.
    pub fn prefix_at(&self, text: &[u8]) -> u8 {
        let length = text.len() as u32;
        let mut at = self.first_prefix_[text[0] as usize];
        while at != 0 {
            let prefix = &self.prefixes_[(at - 1) as usize];
            if prefix.length <= length
                && Self::same_bytes(
                    prefix.text.to_bytes(),
                    &text[..prefix.length as usize],
                    prefix.length,
                )
            {
                return prefix.value;
            }
            at = prefix.next;
        }
        kNotFactWord
    }

    pub fn prefix_length(&self, value: u8) -> u32 {
        self.prefix_lengths_[value as usize]
    }

    pub(super) fn hash(text: &[u8], length: u32) -> u32 {
        let key = text[0] as u32
            | (text[(length >> 1) as usize] as u32) << 8
            | (text[(length - 1) as usize] as u32) << 16
            | length << 24;
        key.wrapping_mul(0x9e3779b1) >> Self::kSlotShift
    }

    pub(super) fn same_bytes(left: &[u8], right: &[u8], length: u32) -> bool {
        if length >= 8 {
            let mut at = 0u32;
            while at + 8 < length {
                if Self::load::<8>(&left[at as usize..]) != Self::load::<8>(&right[at as usize..]) {
                    return false;
                }
                at += 8;
            }
            return Self::load::<8>(&left[(length - 8) as usize..])
                == Self::load::<8>(&right[(length - 8) as usize..]);
        }
        if length >= 4 {
            return Self::load::<4>(left) == Self::load::<4>(right)
                && Self::load::<4>(&left[(length - 4) as usize..])
                    == Self::load::<4>(&right[(length - 4) as usize..]);
        }
        left[0] == right[0]
            && left[(length >> 1) as usize] == right[(length >> 1) as usize]
            && left[(length - 1) as usize] == right[(length - 1) as usize]
    }

    fn load<const N: usize>(bytes: &[u8]) -> [u8; N] {
        // C++ memcpy into a u64/u32 used only for equality. A byte array keeps
        // exactly the same bounded load and equality, without alignment or
        // integer validity requirements. Instantiations are only N=8 and N=4.
        let mut value = [0; N];
        value.copy_from_slice(&bytes[..N]);
        value
    }
}
const _: () = assert!(
    FactVocabulary::kSlots >= 2 * FactVocabulary::kEntries
        && FactVocabulary::kSlots == 1 << (32 - FactVocabulary::kSlotShift)
);

pub fn classify_fact_word(text: &[u8]) -> &'static FactWordClass {
    kFactVocabulary.find(text)
}

/// The length bytes at `at`, an address in text (the C++ reads them through
/// the pointer). The address only selects the position; the bytes are read
/// through text, with its bounds checked.
pub fn bytes_at(text: &[u8], at: *const u8, length: u32) -> &[u8] {
    if length == 0 {
        return &[];
    }
    &text[at.addr().wrapping_sub(text.as_ptr().addr())..][..length as usize]
}

// text is a position in the text the word was split from (a case word's in
// its case text), never dereferenced: the word's bytes are read through
// that text (bytes, bytes_at).
#[derive(Clone, Copy)]
#[repr(C)]
pub struct FactWord {
    pub text: *const u8,
    pub length: u32,
}
impl FactWord {
    /// The word's bytes, read through `text`, the text it was split from.
    pub fn bytes<'t>(&self, text: &'t [u8]) -> &'t [u8] {
        bytes_at(text, self.text, self.length)
    }
    /// The C++ is(value), over the word's bytes.
    pub fn is<E: abi_mangle_h::FactVocabulary>(text: &[u8], value: E) -> bool {
        let spelled = value.spelling();
        spelled.to_bytes().len() == text.len() && (text.is_empty() || text == spelled.to_bytes())
    }
    /// The C++ classify(), over the word's bytes.
    pub fn classify(text: &[u8]) -> &'static FactWordClass {
        classify_fact_word(text)
    }
    /// The C++ str(), over the word's bytes.
    pub fn str(text: &[u8]) -> Result<ByteString, StringError> {
        ByteString::from_bytes(text)
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct FactLine {
    pub number: u32,
    pub first_word: u32,
    pub definition: u8,
    pub target: u8,
    pub record: u8,
}

#[derive(Debug, Clone)]
pub struct FactError(pub RuntimeError);
impl FactError {
    pub fn new(message: &[u8]) -> Result<Self, BadAlloc> {
        Ok(Self(RuntimeError::new(message)?))
    }
}

pub struct FunctionFacts {
    pub structured: bool,
    pub scope: AbiNode,
    pub has_final_component: bool,
    pub final_component: AbiNode,
    pub final_is_placeholder: bool,
    pub generated_lambda: bool,
    pub terminal: AbiTerminalKind,
    pub terminal_unqualified: AbiNode,
    pub component_tags: Vec<AbiNode>,
    pub tags: Vec<AbiNode>,
    pub template_args: Vec<AbiNode>,
    pub qualifiers: u32,
    pub result: AbiNode,
    pub params: Vec<AbiNode>,
    pub variadic: bool,
    pub context_records: u32,
    pub terminal_records: u32,
}
impl Default for FunctionFacts {
    fn default() -> Self {
        Self {
            structured: false,
            scope: ABI_NONE,
            has_final_component: false,
            final_component: ABI_NONE,
            final_is_placeholder: false,
            generated_lambda: false,
            terminal: ABI_TERMINAL_NONE,
            terminal_unqualified: ABI_NONE,
            component_tags: Vec::new(),
            tags: Vec::new(),
            template_args: Vec::new(),
            qualifiers: 0,
            result: ABI_NONE,
            params: Vec::new(),
            variadic: false,
            context_records: 0,
            terminal_records: 0,
        }
    }
}
impl Drop for FunctionFacts {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.params));
        drop(std::mem::take(&mut self.template_args));
        drop(std::mem::take(&mut self.tags));
        drop(std::mem::take(&mut self.component_tags));
    }
}

// Out-of-line methods remain in their two mapped cpp files as they are
// translated. Rust has no separate inherent method declarations; no stub
// bodies stand in for the still-pending definitions/target reader.
// The C++ destroys members in reverse declaration order: scratch_, then
// definition_index_, then definitions_. Rust drops fields in declaration
// order, so they are declared first in that order; with no Drop impl the
// borrows of the graph, words and lines end at the reader's last use, as the
// C++ references are unused after it.
// text_ is the case text the words were split from (the C++ reads a word's
// bytes through its pointer, which the FileReader keeps valid).
pub struct CaseReader<'a> {
    pub(super) scratch_: Vec<AbiNode>,
    pub(super) definition_index_: Vec<u32>,
    pub(super) definitions_: Vec<Definition>,
    pub(super) graph_: &'a mut AbiGraph,
    pub(super) text_: &'a [u8],
    pub(super) words_: &'a [FactWord],
    pub(super) lines_: &'a [FactLine],
    pub(super) stack_base_: usize,
    pub(super) stack_budget_: usize,
}
#[derive(Clone, Copy)]
#[repr(C)]
pub(super) struct Definition {
    pub id: FactWord,
    pub line: u32,
    pub kind: AbiFactDefinition,
    pub state: u8,
    pub node: AbiNode,
}
impl<'a> CaseReader<'a> {
    pub fn definitions(&self) -> usize {
        self.definitions_.len()
    }
    pub(super) fn line_count(&self) -> u32 {
        self.lines_.len().wrapping_sub(1) as u32
    }
    pub(super) fn line_words(&self, line: u32) -> *const FactWord {
        self.words_
            .as_ptr()
            .wrapping_add(self.lines_[line as usize].first_word as usize)
    }
    pub(super) fn line_size(&self, line: u32) -> u32 {
        self.lines_[line as usize + 1]
            .first_word
            .wrapping_sub(self.lines_[line as usize].first_word)
    }
    pub(super) fn string(&mut self, word: &FactWord) -> Result<AbiNode, GraphError> {
        self.graph_.string(word.bytes(self.text_))
    }
    /// A word's bytes in this case's text.
    pub(super) fn text_of(&self, word: &FactWord) -> &'a [u8] {
        word.bytes(self.text_)
    }
    /// The length bytes at `at` in this case's text (a C++ text pointer).
    pub(super) fn text_at(&self, at: *const u8, length: u32) -> &'a [u8] {
        bytes_at(self.text_, at, length)
    }
    /// The case words from `at` on, an address in words_ (a C++ word pointer);
    /// the address only selects the position, with its bounds checked.
    pub(super) fn words_from(&self, at: *const FactWord) -> &'a [FactWord] {
        &self.words_[at.addr().wrapping_sub(self.words_.as_ptr().addr())
            / std::mem::size_of::<FactWord>()..]
    }
}
