// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Literal translation of dev/pptoken-scaffold.cpp. The working pptoken tool
//! never dispatches this distinct frozen source's original scaffold behavior.
use super::DebugPPTokenStream_h::DebugPPTokenStream;
use super::IPPTokenStream_h::IPPTokenStream;
use super::not_implemented_h::{CPPGM_EXIT_NOT_IMPLEMENTED, NotImplementedException};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::stream::DiagnosticStream;
use crate::compat::tool_boundary::Arguments;
use crate::compat::unordered_set::{StaticSetInsert, UnorderedSet};
use crate::compat::{BadAlloc, RuntimeError, vector};
use std::ffi::CStr;

pub const EndOfFile: i32 = -1;

pub fn HexCharToValue(c: i32) -> Result<i32, ToolFailure> {
    Ok(match c {
        48 => 0,
        49 => 1,
        50 => 2,
        51 => 3,
        52 => 4,
        53 => 5,
        54 => 6,
        55 => 7,
        56 => 8,
        57 => 9,
        65 | 97 => 10,
        66 | 98 => 11,
        67 | 99 => 12,
        68 | 100 => 13,
        69 | 101 => 14,
        70 | 102 => 15,
        _ => {
            return Err(ToolFailure::Logic(RuntimeError::new(
                b"HexCharToValue of nonhex char",
            )?));
        }
    })
}

/// The translation unit's four original global owners. The standalone scaffold
/// boundary constructs these before main, retains them through the invocation,
/// then destroys them in reverse order before standard stream teardown. The
/// Rust library has several independent C++ mains, so linking this mapped module
/// must not initialize another executable's globals in a working compiler tool.
pub struct Globals {
    pub SimpleEscapeSequence_CodePoints: UnorderedSet<i32>,
    pub Digraph_IdentifierLike_Operators: UnorderedSet<ByteString>,
    pub AnnexE2_DisallowedInitially_RangesSorted: Vec<(i32, i32)>,
    pub AnnexE1_Allowed_RangesSorted: Vec<(i32, i32)>,
}
impl Globals {
    fn allowed_ranges() -> Result<Vec<(i32, i32)>, StringError> {
        let mut AnnexE1_Allowed_RangesSorted = Vec::new();
        vector::assign_copy(
            &mut AnnexE1_Allowed_RangesSorted,
            &[
                (0xA8, 0xA8),
                (0xAA, 0xAA),
                (0xAD, 0xAD),
                (0xAF, 0xAF),
                (0xB2, 0xB5),
                (0xB7, 0xBA),
                (0xBC, 0xBE),
                (0xC0, 0xD6),
                (0xD8, 0xF6),
                (0xF8, 0xFF),
                (0x100, 0x167F),
                (0x1681, 0x180D),
                (0x180F, 0x1FFF),
                (0x200B, 0x200D),
                (0x202A, 0x202E),
                (0x203F, 0x2040),
                (0x2054, 0x2054),
                (0x2060, 0x206F),
                (0x2070, 0x218F),
                (0x2460, 0x24FF),
                (0x2776, 0x2793),
                (0x2C00, 0x2DFF),
                (0x2E80, 0x2FFF),
                (0x3004, 0x3007),
                (0x3021, 0x302F),
                (0x3031, 0x303F),
                (0x3040, 0xD7FF),
                (0xF900, 0xFD3D),
                (0xFD40, 0xFDCF),
                (0xFDF0, 0xFE44),
                (0xFE47, 0xFFFD),
                (0x10000, 0x1FFFD),
                (0x20000, 0x2FFFD),
                (0x30000, 0x3FFFD),
                (0x40000, 0x4FFFD),
                (0x50000, 0x5FFFD),
                (0x60000, 0x6FFFD),
                (0x70000, 0x7FFFD),
                (0x80000, 0x8FFFD),
                (0x90000, 0x9FFFD),
                (0xA0000, 0xAFFFD),
                (0xB0000, 0xBFFFD),
                (0xC0000, 0xCFFFD),
                (0xD0000, 0xDFFFD),
                (0xE0000, 0xEFFFD),
            ],
        )?;
        Ok(AnnexE1_Allowed_RangesSorted)
    }
    fn disallowed_initial_ranges() -> Result<Vec<(i32, i32)>, StringError> {
        let mut AnnexE2_DisallowedInitially_RangesSorted = Vec::new();
        vector::assign_copy(
            &mut AnnexE2_DisallowedInitially_RangesSorted,
            &[
                (0x300, 0x36F),
                (0x1DC0, 0x1DFF),
                (0x20D0, 0x20FF),
                (0xFE20, 0xFE2F),
            ],
        )?;
        Ok(AnnexE2_DisallowedInitially_RangesSorted)
    }
    fn digraph_operators(uncaught: bool) -> Result<UnorderedSet<ByteString>, StringError> {
        let mut Digraph_IdentifierLike_Operators = UnorderedSet::new();
        for word in [
            b"new".as_slice(),
            b"delete",
            b"and",
            b"and_eq",
            b"bitand",
            b"bitor",
            b"compl",
            b"not",
            b"not_eq",
            b"or",
            b"or_eq",
            b"xor",
            b"xor_eq",
        ] {
            if uncaught {
                Digraph_IdentifierLike_Operators.insert_static(word);
            } else {
                Digraph_IdentifierLike_Operators.insert(word)?;
            }
        }
        Ok(Digraph_IdentifierLike_Operators)
    }
    fn simple_escapes(uncaught: bool) -> Result<UnorderedSet<i32>, StringError> {
        let mut SimpleEscapeSequence_CodePoints = UnorderedSet::new();
        for code in [39, 34, 63, 92, 97, 98, 102, 110, 114, 116, 118] {
            if uncaught {
                SimpleEscapeSequence_CodePoints.insert_static(&code);
            } else {
                SimpleEscapeSequence_CodePoints.insert(&code)?;
            }
        }
        Ok(SimpleEscapeSequence_CodePoints)
    }
    /// Scoped reconstruction of the four declarations, used for initializer
    /// inspection. The process boundary uses initialize, whose earlier static
    /// owners survive a later global-initialization failure.
    pub fn new() -> Result<Self, StringError> {
        let AnnexE1_Allowed_RangesSorted = Self::allowed_ranges()?;
        let AnnexE2_DisallowedInitially_RangesSorted = Self::disallowed_initial_ranges()?;
        let Digraph_IdentifierLike_Operators = Self::digraph_operators(false)?;
        let SimpleEscapeSequence_CodePoints = Self::simple_escapes(false)?;
        Ok(Self {
            SimpleEscapeSequence_CodePoints,
            Digraph_IdentifierLike_Operators,
            AnnexE2_DisallowedInitially_RangesSorted,
            AnnexE1_Allowed_RangesSorted,
        })
    }
    /// The original translation-unit startup boundary: default terminate on
    /// failure, without destroying already initialized static owners. The pinned runtime
    /// performs no stack unwinding, even within the failing initializer.
    pub fn initialize() -> Self {
        use std::mem::ManuallyDrop;
        let AnnexE1_Allowed_RangesSorted = ManuallyDrop::new(match Self::allowed_ranges() {
            Ok(owner) => owner,
            Err(error) => crate::compat::process::terminate(error),
        });
        let AnnexE2_DisallowedInitially_RangesSorted =
            ManuallyDrop::new(match Self::disallowed_initial_ranges() {
                Ok(owner) => owner,
                Err(error) => crate::compat::process::terminate(error),
            });
        let Digraph_IdentifierLike_Operators =
            ManuallyDrop::new(match Self::digraph_operators(true) {
                Ok(owner) => owner,
                Err(error) => crate::compat::process::terminate(error),
            });
        let SimpleEscapeSequence_CodePoints = ManuallyDrop::new(match Self::simple_escapes(true) {
            Ok(owner) => owner,
            Err(error) => crate::compat::process::terminate(error),
        });
        Self {
            SimpleEscapeSequence_CodePoints: ManuallyDrop::into_inner(
                SimpleEscapeSequence_CodePoints,
            ),
            Digraph_IdentifierLike_Operators: ManuallyDrop::into_inner(
                Digraph_IdentifierLike_Operators,
            ),
            AnnexE2_DisallowedInitially_RangesSorted: ManuallyDrop::into_inner(
                AnnexE2_DisallowedInitially_RangesSorted,
            ),
            AnnexE1_Allowed_RangesSorted: ManuallyDrop::into_inner(AnnexE1_Allowed_RangesSorted),
        }
    }
}

pub struct PPTokenizer<'a> {
    pub output: &'a mut dyn IPPTokenStream,
}
impl<'a> PPTokenizer<'a> {
    pub fn new(output: &'a mut dyn IPPTokenStream) -> Self {
        Self { output }
    }
    pub fn process(&mut self, c: i32) -> Result<(), ToolFailure> {
        if c == EndOfFile {
            return Err(ToolFailure::NotImplemented(NotImplementedException::new()?));
        }
        Ok(())
    }
}

pub fn HasBatchStdinArg(argv: &Arguments<'_>) -> Result<bool, StringError> {
    for i in 1..argv.len() {
        if ByteString::from_bytes(argv.get(i).to_bytes())?.as_bytes() == b"--batch-stdin" {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn RunNotImplementedBatchMode(cin: &mut StandardInput, cout: &mut dyn OutputStream) -> i32 {
    let mut line = ByteString::new();
    while cin.getline(&mut line, cout) {
        cout.insert_bytes(b"EXIT_NOT_IMPLEMENTED");
        cout.insert_char(b'\n');
        cout.flush();
    }
    0
}

pub fn main(
    _globals: &Globals,
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    let result: Result<i32, ToolFailure> = (|| {
        if HasBatchStdinArg(argv)? {
            return Ok(RunNotImplementedBatchMode(cin, cout));
        }
        let mut oss = DiagnosticStream::new();
        oss.insert_standard_buffer(cin);
        let input = oss.str()?;
        let mut output = DebugPPTokenStream::new(cout);
        let mut tokenizer = PPTokenizer::new(&mut output);
        for &c in input.as_bytes() {
            let code_unit = c;
            tokenizer.process(code_unit as i32)?;
        }
        tokenizer.process(EndOfFile)?;
        Ok(0)
    })();
    match result {
        Ok(status) => status,
        Err(error) => {
            let status = if matches!(error, ToolFailure::NotImplemented(_)) {
                CPPGM_EXIT_NOT_IMPLEMENTED
            } else {
                1
            };
            cerr.insert_bytes(cout, b"ERROR: ");
            cerr.insert_bytes(cout, error.what().to_bytes());
            cerr.endl(cout);
            status
        }
    }
}

#[derive(Debug)]
pub enum ToolFailure {
    NotImplemented(NotImplementedException),
    Allocation(BadAlloc),
    Length(RuntimeError),
    Logic(RuntimeError),
}
impl From<BadAlloc> for ToolFailure {
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}
impl From<StringError> for ToolFailure {
    fn from(error: StringError) -> Self {
        match error {
            StringError::Allocation(error) => Self::Allocation(error),
            StringError::Length(error) => Self::Length(error),
        }
    }
}
impl ToolFailure {
    pub fn what(&self) -> &CStr {
        match self {
            Self::NotImplemented(error) => error.logic_error.what(),
            Self::Allocation(_) => c"std::bad_alloc",
            Self::Length(error) | Self::Logic(error) => error.what(),
        }
    }
}
