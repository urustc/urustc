//! Selected patterns: the sparse typed form of every pattern that needs
//! more than the direct binding path.
//!
//! Type checking selects each such pattern once, against its canonical
//! input type, into flat crate-wide arenas: pattern records, field and
//! alternative edges and scalar ranges. A root names the pattern of one
//! syntax pattern (an arm, a `let`, a parameter or a condition). Simple
//! value bindings and wildcards outside a match have no root. Body
//! construction, coverage and the `--emit-patterns` view read the same
//! records; none of them selects again.
//!
//! Children are contiguous: a record's fields (or alternatives) are
//! allocated together before any child is selected, so a product's field
//! patterns are consecutive identities and their edges a half-open range.

use super::ty::TyId;
use crate::configuration::Platform;
use crate::names::FxMap;

/// A capture's operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capture {
    Value,
    Ref,
    RefMut,
}

impl Capture {
    pub fn name(self) -> &'static str {
        match self {
            Capture::Value => "value",
            Capture::Ref => "ref",
            Capture::RefMut => "ref-mut",
        }
    }
}

/// One selected pattern: 28 bytes (unit test `records_are_compact`).
#[derive(Clone, Copy, Debug)]
pub struct Pat {
    /// The source node in its root's file.
    pub node: u32,
    pub input: TyId,
    pub kind: PatKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatKind {
    /// Matches anything without reading it.
    Wildcard,
    /// A scalar interval of [`Patterns::ranges`].
    Range(u32),
    Bind {
        def: u32,
        local: TyId,
        mutable: bool,
        capture: Capture,
        /// The fresh region of a borrowed capture, or [`NONE`].
        region: u32,
        /// The `@` subpattern, or [`NONE`].
        sub: u32,
    },
    Deref {
        mutable: bool,
        implicit: bool,
        pat: u32,
    },
    /// A tuple, array, struct or variant: fields `first..end`;
    /// `variant` is [`NONE`] for tuples and arrays.
    Product { variant: u32, first: u32, end: u32 },
    /// A dynamic slice of at least (or exactly) `minimum` elements.
    Slice {
        minimum: u32,
        exact: bool,
        first: u32,
        end: u32,
    },
    /// Alternatives `first..end` of [`Patterns::alts`].
    Or { first: u32, end: u32 },
    /// An exact string referent: entry of [`Patterns::texts`].
    Text(u32),
}

/// The place a field edge selects in its parent's input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldSel {
    Tuple(u32),
    /// An aggregate field ([`super::adt::Adts::fields`]).
    Nominal(u32),
    Index(u32),
    /// One-based from the end of a slice, and the slice pattern's
    /// minimum length (its written elements).
    FromEnd(u32, u32),
    /// Half-open element range of an array.
    Subarray(u32, u32),
    /// The elements of a slice after `prefix` and before `suffix`.
    Subslice(u32, u32),
}

/// A field edge: 16 bytes.
#[derive(Clone, Copy, Debug)]
pub struct PField {
    pub sel: FieldSel,
    pub pat: u32,
}

/// An inclusive interval of ordered target ranks ([`rank`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub lo: u128,
    pub hi: u128,
    /// The range omits its lower (`..=b`) or upper (`a..`) bound, so it
    /// also covers a pointer-sized integer's values past that bound.
    pub open: (bool, bool),
}

/// A root: the selected pattern of a syntax pattern.
#[derive(Clone, Copy, Debug)]
pub struct Root {
    pub file: u32,
    pub node: u32,
    pub pat: u32,
}

/// A checked match.
#[derive(Clone, Copy, Debug)]
pub struct MatchRec {
    pub file: u32,
    pub node: u32,
    pub scrutinee: u32,
    /// Arms `first..end` of [`Patterns::arms`].
    pub first: u32,
    pub end: u32,
    /// The module whose privacy hides empty fields.
    pub module: u32,
    /// The definition owning the body and the body's root node, where
    /// the match's lint levels start.
    pub def: u32,
    pub root: u32,
    pub uninhabited: bool,
    pub work: u64,
}

/// One arm of a match.
#[derive(Clone, Copy, Debug)]
pub struct ArmRec {
    pub node: u32,
    pub pat: u32,
    /// The guard expression, or [`NONE`].
    pub guard: u32,
    pub value: u32,
    pub useful: bool,
    /// Whether the pattern alone covers the input (an unguarded arm
    /// after it is unreachable).
    pub irrefutable: bool,
}

/// A coverage query, in checking order.
#[derive(Clone, Copy, Debug)]
pub enum Check {
    /// A match record.
    Match(u32),
    /// A `let` or parameter pattern: it must be irrefutable unless it is
    /// a `let`-`else` (`refutable`), whose irrefutability is recorded.
    Binding {
        file: u32,
        node: u32,
        pat: u32,
        module: u32,
        refutable: bool,
        /// The initializer node, or `NONE`: one below a dereference
        /// keeps every variant possible.
        init: u32,
    },
}

/// The crate's selected patterns.
#[derive(Default)]
pub struct Patterns {
    pub checks: Vec<Check>,
    pub roots: Vec<Root>,
    /// `node_key(file, node)` of a root's syntax pattern to its pattern.
    pub root_of: FxMap<u64, u32>,
    pub pats: Vec<Pat>,
    pub fields: Vec<PField>,
    pub alts: Vec<u32>,
    pub ranges: Vec<Range>,
    /// Text pattern values: `(start, len)` of [`Patterns::text_bytes`].
    pub texts: Vec<(u32, u32)>,
    pub text_bytes: Vec<u8>,
    /// `node_key(file, node)` of the literals and constant uses that test
    /// text, which no constant evaluation may ([`super::constpat`]), and
    /// whether each is a literal.
    pub text_uses: FxMap<u64, bool>,
    pub matches: Vec<MatchRec>,
    /// `node_key(file, node)` of a match expression to its record.
    pub match_of: FxMap<u64, u32>,
    pub arms: Vec<ArmRec>,
    /// The `let`-`else` roots whose pattern alone covers the input, in
    /// increasing order.
    pub irrefutable_else: Vec<u32>,
    /// The conditional selections: `if`/`while` let operands and
    /// `let`-`else` statements, in typing order.
    pub conditions: Vec<CondRec>,
    /// The conditional chain identities: let operands and the `&&` of let
    /// chains.
    pub chains: u64,
}

/// A conditional selection: its syntax node (a let operand or a
/// `let`-`else` statement), its input expression, its root pattern and
/// its failure block ([`NONE`] unless a `let`-`else`).
#[derive(Clone, Copy, Debug)]
pub struct CondRec {
    pub file: u32,
    pub node: u32,
    pub input: u32,
    pub pat: u32,
    pub otherwise: u32,
}

impl Patterns {
    /// The root pattern of a syntax pattern, if it has one.
    pub fn root(&self, file: u32, node: u32) -> Option<u32> {
        self.root_of
            .get(&crate::names::node_key(file, node))
            .copied()
    }

    pub fn fields_of(&self, first: u32, end: u32) -> &[PField] {
        &self.fields[first as usize..end as usize]
    }

    /// Whether a `let`-`else` root's pattern alone covers its input.
    pub fn else_irrefutable(&self, pat: u32) -> bool {
        self.irrefutable_else.binary_search(&pat).is_ok()
    }

    pub fn alts_of(&self, first: u32, end: u32) -> &[u32] {
        &self.alts[first as usize..end as usize]
    }

    /// Whether `pat` binds by reference outside any by-value binding's
    /// subpattern and any reference pattern (rustc's `is_binding_pat`).
    pub fn is_binding_pat(&self, pat: u32) -> bool {
        let mut stack = vec![pat];
        while let Some(at) = stack.pop() {
            match self.pats[at as usize].kind {
                PatKind::Bind { capture, .. } if capture != Capture::Value => return true,
                PatKind::Bind { .. }
                | PatKind::Deref { .. }
                | PatKind::Wildcard
                | PatKind::Range(_)
                | PatKind::Text(_) => {}
                PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                    stack.extend(self.fields_of(first, end).iter().map(|f| f.pat));
                }
                PatKind::Or { first, end } => stack.extend_from_slice(self.alts_of(first, end)),
            }
        }
        false
    }

    /// The bytes of text value `text`.
    pub fn text(&self, text: u32) -> &[u8] {
        let (start, len) = self.texts[text as usize];
        &self.text_bytes[start as usize..(start + len) as usize]
    }

    /// Appends a text value.
    pub fn push_text(&mut self, bytes: &[u8]) -> u32 {
        let start = self.text_bytes.len() as u32;
        self.text_bytes.extend_from_slice(bytes);
        self.texts.push((start, bytes.len() as u32));
        self.texts.len() as u32 - 1
    }
}

/// The scalar class of a range's input type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalarClass {
    Bool,
    Char,
    /// An integer of this many bits.
    Unsigned(u32),
    Signed(u32),
    /// A float of this many exponent and mantissa bits.
    Float(u32, u32),
}

impl ScalarClass {
    /// Whether values of type `ty` have a class.
    pub fn has(ty: TyId) -> bool {
        use super::ty;
        matches!(ty, ty::BOOL | ty::CHAR) || ty::as_int(ty).is_some() || ty::as_float(ty).is_some()
    }

    pub fn of(ty: TyId, on: Platform) -> Option<ScalarClass> {
        use crate::literal::FloatTy;
        if ty == super::ty::BOOL {
            return Some(ScalarClass::Bool);
        }
        if ty == super::ty::CHAR {
            return Some(ScalarClass::Char);
        }
        if let Some(int) = super::ty::as_int(ty) {
            return Some(if int.is_signed() {
                ScalarClass::Signed(int.bits(on))
            } else {
                ScalarClass::Unsigned(int.bits(on))
            });
        }
        super::ty::as_float(ty).map(|float| match float {
            FloatTy::F16 => ScalarClass::Float(5, 10),
            FloatTy::F32 => ScalarClass::Float(8, 23),
            FloatTy::F64 => ScalarClass::Float(11, 52),
            FloatTy::F128 => ScalarClass::Float(15, 112),
        })
    }

    /// The largest rank of a value (a float's NaN class is one more).
    pub fn max_rank(self) -> u128 {
        match self {
            ScalarClass::Bool => 1,
            ScalarClass::Char => 0x10FFFF - 0x800,
            ScalarClass::Unsigned(bits) | ScalarClass::Signed(bits) => u128::MAX >> (128 - bits),
            ScalarClass::Float(exp, mant) => {
                // +inf's ordered key less -inf's.
                let inf = ((1u128 << exp) - 1) << mant;
                2 * inf
            }
        }
    }

    /// The NaN coverage class of a float, after every ordered rank.
    pub fn nan_rank(self) -> Option<u128> {
        matches!(self, ScalarClass::Float(..)).then(|| self.max_rank() + 1)
    }

    /// The rank of a value's bits (a float NaN has no ordered rank).
    pub fn rank(self, bits: u128) -> Option<u128> {
        Some(match self {
            ScalarClass::Bool | ScalarClass::Unsigned(_) => bits,
            ScalarClass::Char if bits >= 0xE000 => bits - 0x800,
            ScalarClass::Char => bits,
            ScalarClass::Signed(n) => {
                let mask = u128::MAX >> (128 - n);
                (bits ^ (1u128 << (n - 1))) & mask
            }
            ScalarClass::Float(exp, mant) => {
                let sign = 1u128 << (exp + mant);
                let magnitude = bits & (sign - 1);
                let inf = ((1u128 << exp) - 1) << mant;
                if magnitude > inf {
                    return None;
                }
                if bits & sign != 0 {
                    inf - magnitude
                } else {
                    inf + magnitude
                }
            }
        })
    }

    /// The bits of the value of an ordered rank (a float zero is `+0.0`).
    pub fn bits(self, rank: u128) -> u128 {
        match self {
            ScalarClass::Bool | ScalarClass::Unsigned(_) => rank,
            ScalarClass::Char if rank >= 0xD800 => rank + 0x800,
            ScalarClass::Char => rank,
            ScalarClass::Signed(n) => {
                let mask = u128::MAX >> (128 - n);
                (rank ^ (1u128 << (n - 1))) & mask
            }
            ScalarClass::Float(exp, mant) => {
                let sign = 1u128 << (exp + mant);
                let inf = ((1u128 << exp) - 1) << mant;
                if rank >= inf {
                    rank - inf
                } else {
                    sign | (inf - rank)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PField, Pat, ScalarClass};

    #[test]
    fn records_are_compact() {
        assert_eq!(std::mem::size_of::<Pat>(), 28);
        assert_eq!(std::mem::size_of::<PField>(), 16);
    }

    #[test]
    fn ranks_follow_the_course_orders() {
        let f32c = ScalarClass::Float(8, 23);
        assert_eq!(f32c.rank(0.0f32.to_bits() as u128), Some(2139095040));
        assert_eq!(f32c.rank((-0.0f32).to_bits() as u128), Some(2139095040));
        assert_eq!(f32c.rank((-1.0f32).to_bits() as u128), Some(1073741824));
        assert_eq!(f32c.rank(f32::NEG_INFINITY.to_bits() as u128), Some(0));
        assert_eq!(f32c.rank(f32::NAN.to_bits() as u128), None);
        assert_eq!(f32c.bits(1073741824), (-1.0f32).to_bits() as u128);
        let i16c = ScalarClass::Signed(16);
        assert_eq!(i16c.rank((-2i16) as u16 as u128), Some(32766));
        assert_eq!(i16c.bits(32775), 7);
        let c = ScalarClass::Char;
        assert_eq!(c.rank(0xE000), Some(0xD800));
        assert_eq!(c.bits(0xD800), 0xE000);
        assert_eq!(c.max_rank(), c.rank(0x10FFFF).unwrap());
    }
}
