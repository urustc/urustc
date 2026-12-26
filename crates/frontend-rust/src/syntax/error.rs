//! Syntax errors of the expression parser.

use crate::attr::{AttrError, AttrErrorKind};
use crate::diagnostics::SourceError;
use crate::lexer::{LexError, LexErrorKind};
use crate::literal::{LiteralError, LiteralErrorKind};
use crate::tree::{TreeError, TreeErrorKind};

/// The first syntax error, at a normalized source offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub offset: u32,
    pub kind: ErrorKind,
}

impl ParseError {
    pub fn new(offset: u32, kind: ErrorKind) -> ParseError {
        ParseError { offset, kind }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    Lex(LexErrorKind),
    /// A demanded literal that literal decoding rejects; reported at
    /// the literal.
    Literal(LiteralErrorKind),
    /// A malformed macro capture (delimiter and doc-comment rules).
    Tree(TreeErrorKind),
    /// A token that cannot start an expression.
    ExpectedExpression,
    /// A missing required punctuation token or delimiter.
    ExpectedPunctuation,
    /// A keyword or other token where a name or path is required.
    ExpectedPathSegment,
    /// A token after the complete expression fragment.
    TrailingToken,
    /// An expression statement followed by something other than `;`/`}`.
    StatementEnd,
    /// The second operator of `a < b < c` or `a..b..c`.
    ChainedOperator,
    /// `a..=` or `..=`; reported at the operator.
    InclusiveRangeEnd,
    /// `x as T.f`, `x as T(..)`, `x as T[..]`, `x as T?`.
    CastPostfix,
    /// `x as T < y`, `x as T << y`.
    CastLess,
    /// `'a:` not followed by a loop or block.
    LabelTarget,
    /// `break 'a: loop {}`: a labeled value reads as a labeled break.
    BreakLabeledValue,
    /// A label naming a keyword: `'fn: loop {}`, `break 'static`.
    KeywordLabel,
    /// A reference type lifetime naming a keyword other than `'static`
    /// and `'_`: `&'fn u8`.
    KeywordLifetime,
    /// A raw lifetime whose keyword cannot be raw: `'r#self`.
    RawLifetime,
    /// `continue` followed by an identifier rather than a label.
    ContinueIdent,
    /// `x.await()`.
    AwaitCall,
    /// `try {} catch`.
    CatchAfterTry,
    /// `let A | B = x;` or `let | A = x;`: reported at the pattern.
    LetAlternatives,
    /// A `let` condition outside the top-level `&&` chain.
    LetOutsideConjunction,
    LetElseLazy,
    LetElseBrace,
    LetElseInit,
    MacroDelimiter,
    /// A `macro` item without a braced body (`decl_macro`).
    ScopedMacroBody,
    /// End of input inside a macro capture; reported at the innermost
    /// open delimiter.
    CaptureUnclosed,
    MatchArmComma,
    SelectArmComma,
    NegativePattern,
    /// A `.` not followed by a name, `await` or a canonical tuple index.
    FieldName,
    StructField,
    NumericShorthand,
    PointerMutability,
    ForIn,
    /// `S { ..base, }`.
    StructBaseComma,
    /// The 256-call recursion budget is exhausted.
    Nesting,
    // ----- crates -----
    /// The 128-call recursion budget of a crate is exhausted.
    CrateNesting,
    /// Invalid attribute syntax (rules), checked where it is captured.
    Attr(AttrErrorKind),
    /// End of input inside an attribute; reported at the end.
    AttributeEof,
    /// A missing item, function or parameter name.
    ExpectedIdentifier,
    /// A `clobber_abi` string other than the target's ABIs (at the
    /// string; the reference's expansion error).
    ClobberAbi,
    /// A `clobber_abi` string naming an ABI the list named before.
    DuplicateClobberAbi,
    /// Attributes or the end of an item list where an item is required.
    ExpectedItem,
    /// Outer attributes without a statement after them.
    ExpectedStatement,
    /// A free or impl item without its body, value or type; reported after
    /// the item.
    ItemRequiresDefinition,
    /// An external item with a body, value or type; reported after the
    /// item.
    ExternalDefinition,
    /// An external `type` with generics, bounds or a where clause;
    /// reported after the item.
    ExternTypeGenerics,
    ExternTypeBounds,
    ExternTypeWhere,
    /// An item kind its owner does not accept; reported after the item.
    ItemNotPermitted,
    /// A function parameter pattern without `: TYPE`.
    ParamRequiresType,
    /// A type or const parameter in a `for<...>` binder.
    ForBinderLifetimes,
    /// `for<'a> ?Trait` or `?for<'a> Trait`.
    HigherRankedRelaxed,
    /// `for<'a> 'b`.
    HigherRankedLifetime,
    /// `?'a`.
    RelaxedLifetime,
    /// `dyn` or `impl` without a bound; reported at the keyword.
    TraitTypeBound,
    /// `unsafe`/`extern` in a type not followed by `fn`.
    FnPointerFn,
    /// `x.0::<T>()`; reported at the index.
    GenericMethodIdent,
    /// A range pattern bound that is not a literal, negated literal or
    /// path; reported at the bound.
    RangeBound,
    /// `a..=` without an end; reported at the range start.
    RangePatternEnd,
    /// `...b`; reported at the operator (`a...b` is configuration's).
    EllipsisRangeTo,
    /// `mut`/`ref` not followed by a plain binding name; reported at the
    /// modifier.
    BindingModifier,
    /// `S { 0 }` in a pattern.
    NumericFieldPattern,
    /// `pub(` followed by something other than a restriction.
    VisibilityRestriction,
    /// `pub(a::b)`: a restriction path needs `in`; reported after it.
    VisibilityIn,
    /// A token that cannot start a use tree or its next segment.
    UsePath,
    /// A `::` after a macro fragment's import path that no group or glob
    /// follows; reported at the token after it.
    UseSuffix,
    /// Generic arguments in a macro fragment where a module-style path
    /// stands.
    PathArguments,
    /// Item qualifiers that no `fn` follows; reported at the next token.
    ItemQualifier,
    /// `use a::* as b;` or `use a::{b} as c;`; reported at the alias.
    UseRename,
    /// `use a {b};` or `use a *;`.
    UseSeparator,
    /// `impl TYPE for TYPE` whose first type is not a trait path (rustc's
    /// `ExpectedTraitInTraitImplFoundType`).
    ImplTrait,
    /// `unsafe` or `auto` before a trait alias; reported at the item.
    TraitAliasQualifier,
    /// A macro invocation or `macro_rules!` with a visibility; reported at
    /// the visibility.
    MacroVisibility,
    /// `default` or `final` before an item other than a function, impl,
    /// constant or type; reported at the keyword.
    ModifierNotPermitted,
    /// A `default` inherent impl; reported at its type.
    InherentImplModifier,
    /// A self parameter after the first; reported at it.
    SelfParamNotFirst,
    /// `&self: TYPE` and the other reference receivers; reported at the
    /// type.
    ReceiverType,
    /// A const parameter default that is an unbraced expression other
    /// than a literal or one path segment; reported at its start.
    ConstArgBraces,
    /// A second `where` after a predicate; reported at the next token.
    MultipleWhereClauses,
    /// `&0..=5`: a range as a reference pattern's subpattern; reported at
    /// the range.
    AmbiguousRangePattern,
    /// `Vec::<u8>>::new()`: `>` after an expression path's angle
    /// arguments and before `::`; reported at the `>`.
    UnmatchedAngle,
    /// Inner attributes in an `if`/`else` branch or a `let ... else`
    /// block; reported at the last one.
    InnerAttributeNotPermitted,
    /// Outer attributes before a range starting with `..` or `..=`;
    /// reported at the operator.
    RangeAttribute,
    /// A `block` macro fragment with inner attributes; reported at the
    /// end of the block.
    BlockFragmentAttribute,
    /// A token after the expression, type or pattern a macro expansion
    /// must produce.
    ExpansionTrailing,
    /// Tokens after the expression of an included source.
    IncludeTrailing,
    /// An opaque fragment where the grammar cannot take its kind.
    OpaqueFragment,
    /// An `expr` fragment as a pattern that is no literal.
    PatternExpression,
    /// A `literal` macro fragment that is not a literal.
    ExpectedLiteral,
    /// `pattern_type!(T)`: no `is` after a pattern type's base.
    PatternTypeEnd,
    /// `pattern_type!(T as ..)`: another token where `is` belongs.
    PatternTypeIs,
    /// `pattern_type!(T is !x)`: `!` not followed by `null`.
    PatternTypeNull,
    /// `pattern_type!(T is)`: no pattern.
    PatternTypePattern,
    /// `pattern_type!(T is !null x)`: a token after the pattern.
    PatternTypeTrailing,
    /// `pattern_type!(T is x)`: a pattern other than `!null`, a range or
    /// two range alternatives.
    PatternTypeRanges,
    /// `pattern_type!(T is 1..=2 | 4..=5 | 7..)`: alternatives other than
    /// two (a leading `|` makes one an alternative).
    PatternTypeAlternatives,
}

impl ErrorKind {
    pub fn message(self) -> &'static str {
        use ErrorKind::*;
        match self {
            Lex(kind) => kind.message(),
            Literal(kind) => kind.message(),
            Tree(kind) => kind.message(),
            ExpectedExpression => "expected expression",
            ExpectedPunctuation => "expected punctuation",
            ExpectedPathSegment => "expected path segment",
            TrailingToken => "unexpected token after expression",
            StatementEnd => "expected semicolon or end of block",
            ChainedOperator => "comparison and range operators require parentheses",
            InclusiveRangeEnd => "inclusive range requires an end",
            CastPostfix => "cast followed by a postfix operator requires parentheses",
            CastLess => "cast followed by less-than or left shift requires parentheses",
            LabelTarget => "label requires a loop or block",
            BreakLabeledValue => "labeled break value requires parentheses",
            KeywordLabel => "labels cannot use keyword names",
            KeywordLifetime => "lifetimes cannot use keyword names",
            RawLifetime => "lifetime name cannot be raw",
            ContinueIdent => "expected a label, found an identifier",
            AwaitCall => "incorrect use of await",
            CatchAfterTry => "catch cannot follow a try block",
            LetAlternatives => "let binding alternatives require parentheses",
            LetOutsideConjunction => "let is only permitted in a condition conjunction",
            LetElseLazy => "let else lazy boolean initializer requires parentheses",
            LetElseBrace => "let else initializer ending in a brace requires parentheses",
            LetElseInit => "let else requires an initializer",
            MacroDelimiter => "expected macro delimiter",
            ScopedMacroBody => "scoped macro requires a braced body",
            CaptureUnclosed => "unclosed captured delimiter",
            MatchArmComma => "expected comma after match arm",
            SelectArmComma => "cfg_select branch requires a comma",
            NegativePattern => "negative pattern requires a numeric literal",
            FieldName => "expected field name or canonical tuple index",
            StructField => "expected struct field",
            NumericShorthand => "numeric struct field requires a value",
            PointerMutability => "pointer type requires const or mut",
            ForIn => "for requires in",
            StructBaseComma => "struct update base must be the last field",
            Nesting => "syntax nesting exceeds 256 levels",
            CrateNesting => "syntax nesting exceeds 1024 levels",
            Attr(kind) => kind.message(),
            AttributeEof => "unexpected end of expression",
            ExpectedIdentifier => "expected identifier",
            ClobberAbi => "unsupported assembly clobber ABI",
            DuplicateClobberAbi => "duplicate assembly clobber ABI",
            ExpectedItem => "expected item",
            ExpectedStatement => "expected statement after outer attribute",
            ItemRequiresDefinition => "item requires a definition",
            ExternalDefinition => "external item cannot have a definition",
            ExternTypeGenerics => "`type`s inside `extern` blocks cannot have generic parameters",
            ExternTypeBounds => "bounds on `type`s in `extern` blocks have no effect",
            ExternTypeWhere => "`type`s inside `extern` blocks cannot have `where` clauses",
            ItemNotPermitted => "item is not permitted in this owner",
            ParamRequiresType => "function parameter requires a type",
            ForBinderLifetimes => "for binder requires lifetime parameters",
            HigherRankedRelaxed => "higher-ranked bounds cannot relax trait requirements",
            HigherRankedLifetime => "higher-ranked bound requires a trait",
            RelaxedLifetime => "relaxed bound requires a trait",
            TraitTypeBound => "trait type requires a bound",
            FnPointerFn => "expected fn in function pointer type",
            GenericMethodIdent => "generic method requires an identifier",
            RangeBound => "invalid range pattern bound",
            RangePatternEnd => "inclusive pattern range requires an end",
            EllipsisRangeTo => "range-to patterns with `...` are unavailable, use `..=`",
            BindingModifier => "binding modifier requires an identifier",
            NumericFieldPattern => "numeric pattern field requires a pattern",
            VisibilityRestriction => "expected visibility restriction",
            VisibilityIn => "nested visibility path requires in",
            UseSuffix => "expected use group or glob",
            PathArguments => "unexpected generic arguments in path",
            ItemQualifier => "unexpected item qualifier",
            UsePath => "expected use path",
            UseRename => "use group or glob cannot be renamed",
            UseSeparator => "use group or glob requires a path separator",
            ImplTrait => "expected a trait, found type",
            TraitAliasQualifier => "invalid trait alias qualifier",
            MacroVisibility => "macro items cannot have visibility",
            ModifierNotPermitted => "item cannot have a default or final modifier",
            InherentImplModifier => "inherent impl cannot be default",
            SelfParamNotFirst => "self receiver must be the first parameter",
            ReceiverType => "shorthand self parameter cannot have a type",
            ConstArgBraces => "const argument expression requires braces",
            MultipleWhereClauses => "item cannot have duplicate where clauses",
            AmbiguousRangePattern => "range pattern after a reference requires parentheses",
            UnmatchedAngle => "unmatched angle bracket",
            InnerAttributeNotPermitted => "inner attribute is not permitted in this block",
            RangeAttribute => "range starting with .. cannot have attributes",
            BlockFragmentAttribute => "block fragment cannot contain inner attributes",
            ExpansionTrailing => "unexpected token after macro expansion",
            IncludeTrailing => "include expected a single expression",
            PatternExpression => "arbitrary expressions aren't allowed in patterns",
            OpaqueFragment => "opaque fragment is not allowed in this position",
            ExpectedLiteral => "expected literal",
            PatternTypeEnd => "unexpected end of expression",
            PatternTypeIs => "expected is in pattern type",
            PatternTypeNull => "expected null",
            PatternTypePattern => "expected pattern",
            PatternTypeTrailing => "unexpected token after pattern type",
            PatternTypeRanges => "pattern type requires real scalar ranges",
            PatternTypeAlternatives => {
                "only two scalar range alternatives have a complete consumer"
            }
        }
    }
}

impl From<LexError> for ParseError {
    fn from(error: LexError) -> ParseError {
        ParseError::new(error.offset, ErrorKind::Lex(error.kind))
    }
}

impl From<LiteralError> for ParseError {
    fn from(error: LiteralError) -> ParseError {
        ParseError::new(error.offset, ErrorKind::Literal(error.kind))
    }
}

impl From<AttrError> for ParseError {
    fn from(error: AttrError) -> ParseError {
        ParseError::new(error.offset, ErrorKind::Attr(error.kind))
    }
}

impl ErrorKind {
    /// Whether the error comes from the token stream (lexing, delimiter
    /// grouping) rather than the grammar, so no grammar recovery may
    /// replace it.
    pub fn is_lexical(self) -> bool {
        matches!(
            self,
            ErrorKind::Lex(_) | ErrorKind::Tree(_) | ErrorKind::CaptureUnclosed
        )
    }
}

impl From<TreeError> for ParseError {
    fn from(error: TreeError) -> ParseError {
        let kind = match error.kind {
            TreeErrorKind::Lex(kind) => ErrorKind::Lex(kind),
            TreeErrorKind::Unclosed => ErrorKind::CaptureUnclosed,
            kind => ErrorKind::Tree(kind),
        };
        ParseError::new(error.offset, kind)
    }
}

impl From<ParseError> for SourceError {
    fn from(error: ParseError) -> SourceError {
        SourceError::new(error.offset, error.kind.message())
    }
}
