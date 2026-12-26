//! Body templates: a source core's function bodies in the compiler's
//! own typed body IR ([`crate::bodies`]), so a client instantiates the
//! provider functions it calls without the provider's source.
//!
//! A template is one body's arenas, each index relative to the body:
//!
//! ```text
//! template    SIGNATURE:u32 RESULT:u32 (type records)
//!             N LOCAL*N  N VALUE*N  N STMT*N  N BLOCK*N  N PROJECTION*N
//!             N NODE*N                       the promoted borrows' statement nodes
//!             N (VIEW PLACE)*N               its guards' binding views (version 27)
//!             N (ROW (NODE FILE COLUMN)*N)?  call sites by node (version 19): the
//!                                            first one's line is in row ROW (version 50)
//! ```
//!
//! A node is the body's own number for a place in its source, from 1 in the
//! order the template first names them (version 50).
//!
//! A guard's statements (version 27) index the body's binding views: a
//! view's binding (`BindView`), a guard's start, and its success with
//! its views' range.
//!
//! A string literal's value (version 24) carries its bytes, a C
//! string's with its terminator, as does a text pattern's comparison;
//! the client's values name its own text values.
//!
//! A call site is a call statement's node whose callee may take a
//! caller location: its path's index in the files section, its line's row
//! ([`super::lines`]) and its column, as the client cannot locate provider
//! nodes.
//!
//! An inline assembly block's callee (version 29) carries its typed
//! record inline, which the client adds to its own blocks:
//!
//! ```text
//! asm         OPTIONS:u16 N (DIR:u8 REG:u8 FAMILY:u8 BITS:u8)*N N PIECE*N
//! piece       0 TEXT:bytes | 1 OPERAND:u32 MODIFIER:u8
//! ```
//!
//! `REG` is a class's index in [`ASM_CLASSES`], or 7 for an explicit
//! general register (its family and width).
//!
//! A generated body's template (version 35) has the suspension terms 8
//! (its value or [`NONE`], the block the next activation enters and the
//! block a cancelled body destroys itself from, or [`NONE`]) and 9 (a
//! cancelled body's end), and value 22, a resumption's input.
//!
//! Types are the artifact's type records and definitions `(crate,
//! ordinal)` identities ([`NO_DEF`] for none); a variant is its nominal
//! declaration's identity and its ordinal there. A value's scalar and
//! argument lists are inline. Reading checks the framing and every
//! operand, place, block and statement index against the body; it trusts
//! what the provider proved.

use super::wire::{Malformed, Reader, WResult, Writer};
use crate::bodies::{
    Block, Local, Place, ProjKind, Projection, Role, Rvalue, Site, Stmt, StmtKind, Template, Term,
    Value, ViewBind,
};
use crate::literal::FloatTy;
use crate::names::NONE;
use crate::syntax::AsmDir;
use crate::syntax::BinOp;
use crate::types::asm::{AsmOperand, AsmPiece, AsmRecord, AsmReg, RegClass};
use crate::types::ty::TyId;
use crate::types::{Bits, CastKind, Scalar};

/// A definition reference's crate word for "no definition".
pub const NO_DEF: u32 = u32::MAX;

/// A body outside the template profile: the capability it needs.
pub type Refused = &'static str;

const BAD: Malformed = Malformed("invalid metadata body template");

const BIN_OPS: [BinOp; 29] = {
    use BinOp::*;
    [
        Add,
        Sub,
        Mul,
        Div,
        Rem,
        And,
        Or,
        BitXor,
        BitAnd,
        BitOr,
        Shl,
        Shr,
        Eq,
        Lt,
        Le,
        Ne,
        Ge,
        Gt,
        Assign,
        AddAssign,
        SubAssign,
        MulAssign,
        DivAssign,
        RemAssign,
        BitXorAssign,
        BitAndAssign,
        BitOrAssign,
        ShlAssign,
        ShrAssign,
    ]
};

/// Cast kinds by their metadata index; a new kind is appended, so earlier
/// indices keep their meaning.
const CASTS: [CastKind; 16] = {
    use CastKind::*;
    [
        IntegerToInteger,
        IntegerToFloat,
        FloatToInteger,
        FloatToFloat,
        BoolToInteger,
        CharToInteger,
        U8ToChar,
        FunctionPointer,
        EnumToInteger,
        PointerToPointer,
        Coercion,
        PointerToThin,
        PointerToInteger,
        IntegerToPointer,
        Unsize,
        Identity,
    ]
};

const FLOATS: [FloatTy; 4] = [FloatTy::F16, FloatTy::F32, FloatTy::F64, FloatTy::F128];

/// An assembly operand's directions (version 29; `const` and `sym`
/// since target features, a `sym` operand followed by its static or
/// [`NO_DEF`]).
const ASM_DIRS: [AsmDir; 8] = [
    AsmDir::In,
    AsmDir::Out,
    AsmDir::LateOut,
    AsmDir::InOut,
    AsmDir::InLateOut,
    AsmDir::Const,
    AsmDir::Sym,
    AsmDir::Label,
];

/// A `const` or `sym` operand's register byte ([`AsmReg::Value`]).
const ASM_VALUE: u8 = u8::MAX - 1;

/// An assembly operand's register classes (version 29).
const ASM_CLASSES: [(u8, RegClass); 9] = [
    (0, RegClass::Reg),
    (1, RegClass::RegAbcd),
    (2, RegClass::RegByte),
    (3, RegClass::Xmm),
    (4, RegClass::Ymm),
    (5, RegClass::Zmm),
    (6, RegClass::Kreg),
    (9, RegClass::Vreg),
    (10, RegClass::VregLow16),
];
/// The register byte of an explicit general register.
const ASM_EXPLICIT: u8 = 7;

#[inline]
fn bin_op_code(op: BinOp) -> u8 {
    use BinOp::*;
    match op {
        Add => 0,
        Sub => 1,
        Mul => 2,
        Div => 3,
        Rem => 4,
        And => 5,
        Or => 6,
        BitXor => 7,
        BitAnd => 8,
        BitOr => 9,
        Shl => 10,
        Shr => 11,
        Eq => 12,
        Lt => 13,
        Le => 14,
        Ne => 15,
        Ge => 16,
        Gt => 17,
        Assign => 18,
        AddAssign => 19,
        SubAssign => 20,
        MulAssign => 21,
        DivAssign => 22,
        RemAssign => 23,
        BitXorAssign => 24,
        BitAndAssign => 25,
        BitOrAssign => 26,
        ShlAssign => 27,
        ShrAssign => 28,
    }
}

#[inline]
fn cast_code(kind: CastKind) -> u8 {
    use CastKind::*;
    match kind {
        IntegerToInteger => 0,
        IntegerToFloat => 1,
        FloatToInteger => 2,
        FloatToFloat => 3,
        BoolToInteger => 4,
        CharToInteger => 5,
        U8ToChar => 6,
        FunctionPointer => 7,
        EnumToInteger => 8,
        PointerToPointer => 9,
        Coercion => 10,
        PointerToThin => 11,
        PointerToInteger => 12,
        IntegerToPointer => 13,
        Unsize => 14,
        Identity => 15,
    }
}

#[inline]
fn float_code(float: FloatTy) -> u8 {
    match float {
        FloatTy::F16 => 0,
        FloatTy::F32 => 1,
        FloatTy::F64 => 2,
        FloatTy::F128 => 3,
    }
}

#[inline]
fn asm_dir_code(dir: AsmDir) -> u8 {
    match dir {
        AsmDir::In => 0,
        AsmDir::Out => 1,
        AsmDir::LateOut => 2,
        AsmDir::InOut => 3,
        AsmDir::InLateOut => 4,
        AsmDir::Const => 5,
        AsmDir::Sym => 6,
        AsmDir::Label => 7,
    }
}

#[inline]
fn asm_class_code(class: RegClass) -> u8 {
    ASM_CLASSES
        .iter()
        .find(|&&(_, known)| known == class)
        .map_or(0, |&(code, _)| code)
}

/// An explicit vector, mask or clobber-only register's class byte, its
/// class in [`ASM_FIXED_CLASSES`] and number following.
const ASM_FIXED: u8 = 8;
const ASM_FIXED_CLASSES: [RegClass; 9] = [
    RegClass::Xmm,
    RegClass::Ymm,
    RegClass::Zmm,
    RegClass::Kreg,
    RegClass::X87,
    RegClass::Mmx,
    RegClass::Tmm,
    RegClass::Vreg,
    RegClass::Preg,
];

/// An operand direction byte's discarded-output bit.
const ASM_DISCARDED: u8 = 0x10;

/// The provider's identities for a template's types, definitions and
/// variants.
pub trait Encode {
    /// Where the body being written keeps its numbers for nodes.
    fn nodes(&mut self) -> &mut Nodes;
    fn ty(&mut self, t: TyId) -> Result<u32, Refused>;
    /// A definition's identity, or `None` for one without (a primitive).
    fn def(&mut self, def: u32) -> Result<Option<(u32, u32)>, Refused>;
    /// Variant `variant`'s nominal declaration identity and ordinal.
    fn variant(&mut self, variant: u32) -> Result<(u32, u32, u32), Refused>;
    /// Const parameter `def`'s identity (version 15); another constant
    /// is refused.
    fn const_param(&mut self, def: u32) -> Result<(u32, u32), Refused>;
    /// The location `(file, line, column)` of a call of `callee` at `at`,
    /// a source file and its node, that may pass a caller location, or
    /// `None` (version 19).
    fn site(&mut self, at: (u32, u32), callee: u32) -> Option<(u32, u32, u32)>;
    /// The location of the check at `at`, whose failure panics there.
    fn check_site(&mut self, at: (u32, u32)) -> Option<(u32, u32, u32)>;
    /// The bytes of string literal `lit` of source file `file`, a C
    /// string's with its terminator (version 24).
    fn text(&mut self, literal: (u32, u32)) -> Result<Vec<u8>, Refused>;
    /// The bytes of text pattern value `text` (version 24).
    fn pattern_text(&mut self, text: u32) -> Vec<u8>;
    /// The type records of type list `args` (version 24).
    fn list(&mut self, args: crate::types::ty::List) -> Result<Vec<u32>, Refused>;
    /// Constant `def`'s identity (version 24): a published, transported
    /// constant's.
    fn constant(&mut self, def: u32) -> Result<(u32, u32), Refused>;
    /// The selected constant and arguments of the provider's own
    /// constant instance `def` (past its definitions: a concrete body's
    /// generic associated constant the provider instantiated), or `None`.
    fn instance(&self, def: u32) -> Option<(u32, crate::types::ty::List)>;
    /// Static `def`'s identity (version 25): one the provider's unit
    /// defines under its declared symbol.
    fn static_item(&mut self, def: u32) -> Result<(u32, u32), Refused>;
    /// Inline assembly block `record` (version 29).
    fn asm(&self, record: u32) -> Option<&AsmRecord>;
    /// The value of published primitive constant `def` (`u32::MAX`), if
    /// it is one.
    fn primitive(&self, def: u32) -> Option<Scalar>;
}

/// The client's types, definitions and variants of a template's
/// references.
pub trait Decode {
    fn ty(&mut self, index: u32) -> WResult<TyId>;
    fn def(&mut self, krate: u32, ordinal: u32) -> WResult<u32>;
    fn variant(&mut self, krate: u32, ordinal: u32, at: u32) -> WResult<u32>;
    /// The client's const parameter of identity `(krate, ordinal)`.
    fn const_param(&mut self, krate: u32, ordinal: u32) -> WResult<u32>;
    /// The provider's file that the template names as `file`.
    fn site_file(&self, file: u32) -> Option<u32>;
    /// The client's text value of a template's literal or text pattern
    /// bytes (version 24): an imported body's [`Rvalue::Text`] and
    /// [`Rvalue::TextEq`] name the client's pattern texts.
    fn text(&mut self, bytes: &[u8]) -> u32;
    /// The client's constant of identity `(krate, ordinal)` (version 24),
    /// its initializer's template demanded.
    fn constant(&mut self, krate: u32, ordinal: u32) -> WResult<u32>;
    /// Imported static `(krate, ordinal)`, declared (version 25).
    fn static_item(&mut self, krate: u32, ordinal: u32) -> WResult<u32>;
    /// The client's interned list of `items`.
    fn list(&mut self, items: &[TyId]) -> crate::types::ty::List;
    /// The client's block of a template's assembly `record` (version 29).
    fn asm(&mut self, record: AsmRecord) -> u32;
}

/// The arenas of one body, by its arena ranges.
pub struct BodyView<'a> {
    /// The ordinal of its declaration, or of the one that holds a closure's
    /// or an inline constant's (a client's fault names it).
    pub body: u32,
    /// The file of its own root, and the file and node of each statement
    /// node and the file and literal of each text value: another
    /// function's, where the body was expanded ([`super::inlining`]).
    pub file: u32,
    pub origin: &'a dyn Fn(u32) -> (u32, u32),
    /// Whether its nodes are its own numbers from 1, not a file's.
    pub numbered: bool,
    pub literal: &'a dyn Fn(u32) -> (u32, u32),
    pub signature: TyId,
    pub result: TyId,
    pub locals: &'a [Local],
    pub values: &'a [Value],
    pub stmts: &'a [Stmt],
    pub blocks: &'a [Block],
    pub projections: &'a [Projection],
    /// The crate's scalars and argument lists the values index.
    pub scalars: &'a [Scalar],
    pub args: &'a [u32],
    /// The first statement's global index.
    pub first_stmt: u32,
    /// Whether the borrow at a statement's node is promoted.
    pub promoted: &'a dyn Fn(u32) -> bool,
    /// The crate's guard binding views the statements index.
    pub view_binds: &'a [ViewBind],
    /// Whether a client's instance may check integer operations for
    /// overflow: the crate does, or the body does as its client.
    pub overflows: bool,
    /// The node a generated body panics at when it is resumed after its
    /// end, or [`NONE`].
    pub ended: u32,
}

impl BodyView<'_> {
    fn checks(&self, value: Value) -> bool {
        checks(value, self.overflows)
    }
}

/// Whether evaluating `value` may fail a check: an integer division, and an
/// operation that may overflow if the body checks that.
pub fn checks(value: Value, overflows: bool) -> bool {
    use crate::syntax::BinOp;
    use crate::types::ty::as_int;
    // (Its operands have its type; one may be written as a projection.)
    let int = as_int(value.ty);
    match value.rvalue {
        Rvalue::Binary { op, .. } => {
            let fails = match op {
                BinOp::Div | BinOp::Rem => true,
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Shl | BinOp::Shr => overflows,
                _ => false,
            };
            fails && int.is_some()
        }
        Rvalue::Unary {
            negate: true,
            literal: false,
            ..
        } => overflows && int.is_some_and(|int| int.is_signed()),
        _ => false,
    }
}

/// A template's own numbers for the nodes its records name: from 1, in the
/// order it first names them, as [`crate::bodies::IMPORTED_NODE`] is the
/// body itself. A provider's syntax numbers would change with every edit
/// before the body.
#[derive(Default)]
pub struct Nodes {
    /// Whether the body has such numbers already ([`BodyView::numbered`]).
    given: bool,
    /// The nodes in the order of their numbers.
    nodes: Vec<u32>,
    /// Each node's place in `nodes`, if it is there: the places of earlier
    /// bodies stay.
    places: Vec<u32>,
    /// The node numbered last and its number: runs of records share one.
    last: (u32, u32),
}

impl Nodes {
    /// More nodes than a file has: a larger one is a mark such as [`NONE`].
    const MOST: usize = 1 << 28;

    fn start(&mut self, given: bool) {
        self.given = given;
        self.nodes.clear();
        self.last = (NONE, NONE);
    }

    fn number(&mut self, node: u32) -> u32 {
        if self.given {
            return node;
        }
        if node != self.last.0 {
            self.last = (node, self.place(node) + 1);
        }
        self.last.1
    }

    fn place(&mut self, node: u32) -> u32 {
        let (at, held) = (node as usize, self.places.len());
        if at >= held && at < Self::MOST {
            self.places.resize((at + 1).max(held * 2), 0);
        }
        let place = match self.places.get(at) {
            Some(&place) => place as usize,
            None => (self.nodes.iter().position(|&known| known == node)).unwrap_or(usize::MAX),
        };
        if self.nodes.get(place) == Some(&node) {
            return place as u32;
        }
        let place = self.nodes.len() as u32;
        self.nodes.push(node);
        if let Some(known) = self.places.get_mut(at) {
            *known = place;
        }
        place
    }
}

/// Writes body `b` as a template.
pub fn write(w: &mut Writer, b: &BodyView<'_>, e: &mut dyn Encode) -> Result<(), Refused> {
    // A constant's initializer has no signature (version 24).
    let signature = match b.signature {
        NONE => NO_DEF,
        signature => e.ty(signature)?,
    };
    let result = e.ty(b.result)?;
    let mut nodes = std::mem::take(e.nodes());
    nodes.start(b.numbered);
    w.vu32(b.body);
    w.vu32_opt(signature);
    w.vu32(result);
    w.vu32(b.locals.len() as u32);
    for l in b.locals {
        w.vu32(e.ty(l.ty)?);
        match l.role {
            Role::Parameter(at) => {
                w.u8(0);
                w.vu32(at);
            }
            Role::Binding => w.u8(1),
            Role::Merge => w.u8(2),
            Role::View => w.u8(3),
        }
        // A binding's definition does not travel (version 40): a client
        // reads none (its facts are its own bodies'), so a providing
        // core's parameters and locals are no declarations.
        w.vu32_opt(l.parent);
        w.vu32_opt(nodes.number(l.source));
        w.u8(u8::from(l.mutable));
    }
    w.vu32(b.values.len() as u32);
    for v in b.values {
        w.vu32(e.ty(v.ty)?);
        write_rvalue(w, b, e, v.rvalue)?;
    }
    w.vu32(b.stmts.len() as u32);
    let mut promoted = Vec::new();
    // Its binding views, contiguous in the crate's table (version 27).
    let views = view_range(b);
    for s in b.stmts {
        write_stmt(w, e, s.kind, views.start)?;
        let node = nodes.number(s.source);
        w.vu32_opt(node);
        if let StmtKind::Value(v) = s.kind
            && matches!(
                b.values.get(v as usize).map(|v| v.rvalue),
                Some(Rvalue::Borrow(_))
            )
            && (b.promoted)(s.source)
        {
            promoted.push(node);
        }
    }
    w.vu32(b.blocks.len() as u32);
    for block in b.blocks {
        let first = block.first - b.first_stmt;
        let len = block.end - block.first;
        w.vu32(first);
        w.vu32(len);
        match block.term {
            Term::Open => return Err("open blocks in body templates"),
            Term::Jump(to) => {
                w.u8(0);
                w.vu32(to);
            }
            Term::Branch { cond, then, els } => {
                w.u8(1);
                w.vu32(cond);
                w.vu32(then);
                w.vu32(els);
            }
            Term::Return(v) => {
                w.u8(2);
                w.vu32(v);
            }
            Term::Unreachable => w.u8(3),
            Term::FalseEdge { real, imaginary } => {
                w.u8(4);
                w.vu32(real);
                w.vu32(imaginary);
            }
            Term::Unwind {
                next,
                cleanup,
                resume,
            }
            | Term::Cleanup {
                next,
                cleanup,
                resume,
            } => {
                w.u8(if matches!(block.term, Term::Unwind { .. }) {
                    5
                } else {
                    6
                });
                w.vu32(next);
                w.vu32(cleanup);
                w.vu32(resume);
            }
            Term::Resume => w.u8(7),
            Term::Suspend {
                value,
                next,
                cancel,
            } => {
                w.u8(8);
                w.vu32_opt(value);
                w.vu32(next);
                w.vu32_opt(cancel);
            }
            Term::Cancelled => w.u8(9),
        }
        w.vu32_opt(nodes.number(block.source));
    }
    w.vu32(b.projections.len() as u32);
    for p in b.projections {
        w.vu32(e.ty(p.ty)?);
        write_place(w, e, p.base)?;
        match p.kind {
            ProjKind::Deref { region, mutable } => {
                w.u8(0);
                w.vregion(region);
                w.u8(u8::from(mutable));
            }
            ProjKind::Field(at) => {
                w.u8(1);
                w.vu32(at);
            }
            ProjKind::Index(v) => {
                w.u8(2);
                w.vu32(v);
            }
            ProjKind::Element(at) => {
                w.u8(3);
                w.vu32(at);
            }
            ProjKind::FromEnd { offset, minimum } => {
                w.u8(4);
                w.vu32(offset);
                w.vu32(minimum);
            }
            ProjKind::Subslice { prefix, suffix } => {
                w.u8(5);
                w.vu32(prefix);
                w.vu32(suffix);
            }
            ProjKind::Range { start, end } => {
                w.u8(6);
                w.u32(start);
                w.u32(end);
            }
        }
    }
    w.vu32(promoted.len() as u32);
    promoted.into_iter().for_each(|node| w.vu32(node));
    w.vu32(views.len() as u32);
    for v in &b.view_binds[views] {
        w.vu32(v.view);
        write_place(w, e, v.place)?;
    }
    write_sites(w, b, e, &mut nodes);
    *e.nodes() = nodes;
    Ok(())
}

/// The range of the crate's binding views body `b`'s statements index.
fn view_range(b: &BodyView<'_>) -> std::ops::Range<usize> {
    let (mut lo, mut hi) = (u32::MAX, 0);
    for s in b.stmts {
        let (first, end) = match s.kind {
            StmtKind::BindView(at) => (at, at + 1),
            StmtKind::GuardSuccess { first, end } if first < end => (first, end),
            _ => continue,
        };
        (lo, hi) = (lo.min(first), hi.max(end));
    }
    match lo < hi {
        true => lo as usize..hi as usize,
        false => 0..0,
    }
}

/// The sites of body `b` that pass a location, by node: its calls that may
/// pass a caller location and its checks that may fail.
fn write_sites(w: &mut Writer, b: &BodyView<'_>, e: &mut dyn Encode, nodes: &mut Nodes) {
    let mut sites = Vec::new();
    let value = |v: u32| b.values.get(v as usize).copied();
    let rvalue = |v: u32| value(v).map(|v| v.rvalue);
    for s in b.stmts {
        let at = || (b.origin)(s.source);
        let site = match s.kind {
            StmtKind::Value(v) => match rvalue(v) {
                Some(Rvalue::Call { callee, .. }) => match rvalue(callee) {
                    Some(Rvalue::Function(def)) => e.site(at(), def),
                    _ => None,
                },
                Some(_) if value(v).is_some_and(|v| b.checks(v)) => e.check_site(at()),
                _ => None,
            },
            // An index checks its bound.
            StmtKind::Project(p) => (b.projections.get(p as usize))
                .filter(|p| p.kind.operands().next().is_some())
                .and_then(|_| e.check_site(at())),
            _ => None,
        };
        if let Some((file, line, column)) = site {
            sites.push([nodes.number(s.source), file, line, column]);
        }
    }
    if b.ended != NONE
        && let Some((file, line, column)) = e.check_site((b.file, b.ended))
    {
        sites.push([crate::bodies::IMPORTED_NODE, file, line, column]);
    }
    sites.sort_unstable_by_key(|site| site[0]);
    sites.dedup_by_key(|site| site[0]);
    w.vu32(sites.len() as u32);
    for word in sites.into_iter().flatten() {
        w.vu32(word);
    }
}

fn write_def(w: &mut Writer, e: &mut dyn Encode, def: u32) -> Result<(), Refused> {
    let id = if def == NONE { None } else { e.def(def)? };
    match id {
        Some((krate, ordinal)) => {
            w.vu32_opt(krate);
            w.vu32(ordinal);
        }
        None => {
            w.vu32_opt(NO_DEF);
        }
    }
    Ok(())
}

fn write_place(w: &mut Writer, e: &mut dyn Encode, place: Place) -> Result<(), Refused> {
    match place {
        Place::Local(l) => {
            w.u8(0);
            w.vu32(l);
        }
        // A static the provider's unit defines (version 25).
        Place::Static(def) => {
            let (krate, ordinal) = e.static_item(def)?;
            w.u8(1);
            w.vu32(krate);
            w.vu32(ordinal);
        }
        Place::Projection(p) => {
            w.u8(2);
            w.vu32(p);
        }
        Place::Temporary(t) => {
            w.u8(3);
            w.vu32(t);
        }
    }
    Ok(())
}

fn write_list(w: &mut Writer, args: &[u32], at: u32) -> Result<(), Refused> {
    let n = *args
        .get(at as usize)
        .ok_or("argument lists in body templates")?;
    let list = args
        .get(at as usize + 1..(at + 1 + n) as usize)
        .ok_or("argument lists in body templates")?;
    w.vu32(n);
    list.iter().for_each(|&v| w.vu32(v));
    Ok(())
}

/// A generic associated constant `def` over `args` (tag 20, version 24).
fn write_assoc(
    w: &mut Writer,
    e: &mut dyn Encode,
    def: u32,
    args: crate::types::ty::List,
) -> Result<(), Refused> {
    let (krate, ordinal) = e.constant(def)?;
    let args = e.list(args)?;
    w.u8(20);
    w.vu32(krate);
    w.vu32(ordinal);
    w.vu32(args.len() as u32);
    args.iter().for_each(|&t| w.vu32(t));
    Ok(())
}

fn write_rvalue(
    w: &mut Writer,
    b: &BodyView<'_>,
    e: &mut dyn Encode,
    rvalue: Rvalue,
) -> Result<(), Refused> {
    match rvalue {
        Rvalue::Unit => w.u8(0),
        Rvalue::Resumed => w.u8(22),
        Rvalue::Scalar(at) => write_scalar(w, b.scalars[at as usize]),
        Rvalue::Read(place) => {
            w.u8(2);
            write_place(w, e, place)?;
        }
        Rvalue::Borrow(place) => {
            w.u8(3);
            write_place(w, e, place)?;
        }
        Rvalue::Function(def) => {
            w.u8(4);
            write_def(w, e, def)?;
        }
        Rvalue::Reify(v) => {
            w.u8(5);
            w.vu32(v);
        }
        // A block travels with its record (version 29).
        Rvalue::Asm(record) => {
            w.u8(21);
            let a = e
                .asm(record)
                .ok_or("inline assembly in body templates")?
                .clone();
            write_asm(w, e, &a)?;
        }
        Rvalue::Constrain(v) => {
            w.u8(6);
            w.vu32(v);
        }
        Rvalue::Unary {
            negate,
            literal,
            operand,
        } => {
            w.u8(7);
            w.u8(u8::from(negate));
            w.u8(u8::from(literal));
            w.vu32(operand);
        }
        Rvalue::Binary { op, left, right } => {
            w.u8(8);
            w.u8(bin_op_code(op));
            w.vu32(left);
            w.vu32(right);
        }
        Rvalue::Cast { kind, value } => {
            w.u8(9);
            w.u8(cast_code(kind));
            w.vu32(value);
        }
        Rvalue::Aggregate { variant, args } => {
            w.u8(10);
            write_variant(w, e, variant)?;
            write_list(w, b.args, args)?;
        }
        Rvalue::Repeat(v) => {
            w.u8(11);
            w.vu32(v);
        }
        Rvalue::IsVariant { variant, place } => {
            w.u8(12);
            write_variant(w, e, variant)?;
            write_place(w, e, place)?;
        }
        Rvalue::Len(place) => {
            w.u8(13);
            write_place(w, e, place)?;
        }
        Rvalue::Validate(place) => {
            w.u8(14);
            write_place(w, e, place)?;
        }
        Rvalue::Call {
            signature,
            callee,
            args,
        } => {
            w.u8(15);
            w.vu32(e.ty(signature)?);
            w.vu32(callee);
            write_list(w, b.args, args)?;
        }
        // The provider's own instance of a generic constant reads as the
        // constant over its selected arguments (version 24).
        Rvalue::Constant(def) if let Some((selected, args)) = e.instance(def) => {
            write_assoc(w, e, selected, args)?
        }
        // A published primitive constant (`u32::MAX`) is its value: the
        // client's library has its own.
        Rvalue::Constant(def) if let Some(scalar) = e.primitive(def) => write_scalar(w, scalar),
        // A const parameter's read (version 15), or (version 24) a
        // constant's.
        Rvalue::Constant(def) => match e.const_param(def) {
            Ok((krate, ordinal)) => {
                w.u8(16);
                w.vu32(krate);
                w.vu32(ordinal);
            }
            Err(_) => {
                let (krate, ordinal) = e.constant(def)?;
                w.u8(19);
                w.vu32(krate);
                w.vu32(ordinal);
            }
        },
        // A generic associated constant over its arguments (version 24).
        Rvalue::Assoc { def, args } => write_assoc(w, e, def, args)?,
        // A literal's and a text pattern's bytes travel inline (version 24).
        Rvalue::Text(lit) => {
            w.u8(17);
            w.vbytes(&e.text((b.literal)(lit))?);
        }
        Rvalue::TextEq { place, text } => {
            w.u8(18);
            write_place(w, e, place)?;
            w.vbytes(&e.pattern_text(text));
        }
    }
    Ok(())
}

/// A literal value: its kind, then its bits.
fn write_scalar(w: &mut Writer, scalar: Scalar) {
    w.u8(1);
    match scalar {
        Scalar::Integer(bits) => {
            w.u8(0);
            write_bits(w, bits);
        }
        Scalar::Float(float, bits) => {
            w.u8(1);
            w.u8(float_code(float));
            write_bits(w, bits);
        }
        Scalar::Bool(value) => {
            w.u8(2);
            w.u8(u8::from(value));
        }
        Scalar::Char(c) => {
            w.u8(3);
            w.vu32(u32::from(c));
        }
    }
}

/// Assembly block `a`'s options, operands and template pieces.
fn write_asm(w: &mut Writer, e: &mut dyn Encode, a: &AsmRecord) -> Result<(), Refused> {
    w.u16(a.options);
    w.vu32(a.operands.len() as u32);
    for o in &a.operands {
        let dir = asm_dir_code(o.dir);
        w.u8(if o.discarded {
            dir | ASM_DISCARDED
        } else {
            dir
        });
        let (reg, family, bits) = match o.reg {
            AsmReg::Class(class) => (asm_class_code(class), 0, 0),
            AsmReg::Explicit { family, bits } => (ASM_EXPLICIT, family, bits),
            AsmReg::Fixed { class, number } => (
                ASM_FIXED,
                ASM_FIXED_CLASSES
                    .iter()
                    .position(|&c| c == class)
                    .unwrap_or(0) as u8,
                number,
            ),
            AsmReg::Value => (ASM_VALUE, 0, 0),
        };
        for byte in [reg, family, bits] {
            w.u8(byte);
        }
        if o.dir == AsmDir::Sym {
            match o.symbol {
                NONE => {
                    w.vu32_opt(NO_DEF);
                }
                def => {
                    let (krate, ordinal) = e.static_item(def)?;
                    w.vu32_opt(krate);
                    w.vu32(ordinal);
                }
            }
        }
    }
    w.vu32(a.pieces.len() as u32);
    for piece in &a.pieces {
        match piece {
            AsmPiece::Text(text) => {
                w.u8(0);
                w.vbytes(text.as_bytes());
            }
            &AsmPiece::Use { operand, modifier } => {
                w.u8(1);
                w.vu32(operand);
                w.u8(modifier);
            }
        }
    }
    Ok(())
}

/// [`write_asm`]'s record, each operand use checked.
fn read_asm(r: &mut Reader<'_>, d: &mut dyn Decode) -> WResult<AsmRecord> {
    let options = r.u16()?;
    let n = r.vcount(4)?;
    let mut operands = Vec::with_capacity(n as usize);
    for _ in 0..n {
        let byte = r.u8()?;
        let discarded = byte & ASM_DISCARDED != 0;
        let dir = *ASM_DIRS
            .get(usize::from(byte & !ASM_DISCARDED))
            .ok_or(BAD)?;
        let (reg, family, bits) = (r.u8()?, r.u8()?, r.u8()?);
        let reg = match reg {
            ASM_EXPLICIT if family < 31 && matches!(bits, 8 | 16 | 32 | 64) => {
                AsmReg::Explicit { family, bits }
            }
            ASM_VALUE if matches!(dir, AsmDir::Const | AsmDir::Sym | AsmDir::Label) => {
                AsmReg::Value
            }
            ASM_FIXED => AsmReg::Fixed {
                class: *ASM_FIXED_CLASSES.get(usize::from(family)).ok_or(BAD)?,
                number: bits,
            },
            code => {
                let class = ASM_CLASSES.iter().find(|&&(known, _)| known == code);
                AsmReg::Class(class.ok_or(BAD)?.1)
            }
        };
        let symbol = match dir {
            AsmDir::Sym => match r.vu32_opt()? {
                NO_DEF => NONE,
                krate => d.static_item(krate, r.vu32()?)?,
            },
            _ => NONE,
        };
        operands.push(AsmOperand {
            dir,
            reg,
            symbol,
            discarded,
        });
    }
    let n = r.vcount(1)?;
    let mut pieces = Vec::with_capacity(n as usize);
    for _ in 0..n {
        pieces.push(match r.u8()? {
            0 => AsmPiece::Text(
                std::str::from_utf8(r.vbytes()?)
                    .map_err(|_| BAD)?
                    .to_owned(),
            ),
            1 => {
                let operand = r.vu32()?;
                if operand as usize >= operands.len() {
                    return Err(BAD);
                }
                AsmPiece::Use {
                    operand,
                    modifier: r.u8()?,
                }
            }
            _ => return Err(BAD),
        });
    }
    Ok(AsmRecord {
        options,
        pieces,
        operands,
    })
}

fn write_variant(w: &mut Writer, e: &mut dyn Encode, variant: u32) -> Result<(), Refused> {
    if variant == NONE {
        w.vu32_opt(NO_DEF);
        return Ok(());
    }
    let (krate, ordinal, at) = e.variant(variant)?;
    w.vu32_opt(krate);
    w.vu32(ordinal);
    w.vu32(at);
    Ok(())
}

#[inline]
fn write_bits(w: &mut Writer, bits: Bits) {
    w.vbits(bits.get());
}

fn write_stmt(
    w: &mut Writer,
    e: &mut dyn Encode,
    kind: StmtKind,
    first_view: usize,
) -> Result<(), Refused> {
    let view = |at: u32| at - first_view as u32;
    match kind {
        StmtKind::Mention(place) => {
            w.u8(0);
            write_place(w, e, place)?;
        }
        StmtKind::FakeRead(place) => {
            w.u8(1);
            write_place(w, e, place)?;
        }
        StmtKind::Live(l) => {
            w.u8(2);
            w.vu32(l);
        }
        StmtKind::Dead(l) => {
            w.u8(3);
            w.vu32(l);
        }
        StmtKind::EndStorage { first, last } => {
            w.u8(4);
            w.vu32(first);
            w.vu32(last);
        }
        StmtKind::Store { place, value } => {
            w.u8(5);
            write_place(w, e, place)?;
            w.vu32(value);
        }
        StmtKind::Value(v) => {
            w.u8(6);
            w.vu32(v);
        }
        StmtKind::Project(p) => {
            w.u8(7);
            w.vu32(p);
        }
        StmtKind::Select { proj, steps } => {
            w.u8(12);
            w.vu32(proj);
            w.vu32(steps);
        }
        StmtKind::Drop { place, replace } => {
            w.u8(8);
            write_place(w, e, place)?;
            w.u8(u8::from(replace));
        }
        // A guard's statements (version 27).
        StmtKind::BindView(at) => {
            w.u8(9);
            w.vu32(view(at));
        }
        StmtKind::GuardStart => w.u8(10),
        StmtKind::GuardSuccess { first, end } => {
            w.u8(11);
            let (first, end) = if first < end {
                (view(first), view(end))
            } else {
                (0, 0)
            };
            w.vu32(first);
            w.vu32(end);
        }
    }
    Ok(())
}

/// The arena sizes a body's indices are checked against.
#[derive(Clone, Copy)]
struct Sizes {
    locals: u32,
    values: u32,
    stmts: u32,
    blocks: u32,
    projections: u32,
}

/// Reads the template at `r` as body `def`'s.
pub fn read(r: &mut Reader<'_>, def: u32, d: &mut dyn Decode) -> WResult<Template> {
    let body = r.vu32()?;
    // A constant's initializer has no signature (version 24).
    let signature = match r.vu32_opt()? {
        NO_DEF => NONE,
        index => d.ty(index)?,
    };
    let mut t = Template {
        def,
        origin: (0, body),
        signature,
        result: d.ty(r.vu32()?)?,
        closure: NONE,
        ..Template::default()
    };
    let n = r.vcount(5)?;
    t.locals.reserve(n as usize);
    for _ in 0..n {
        let ty = d.ty(r.vu32()?)?;
        let role = match r.u8()? {
            0 => Role::Parameter(r.vu32()?),
            1 => Role::Binding,
            2 => Role::Merge,
            3 => Role::View,
            _ => return Err(BAD),
        };
        let (parent, source, mutable) = (r.vu32_opt()?, r.vu32_opt()?, r.bool()?);
        t.locals.push(Local {
            ty,
            role,
            def: NONE,
            parent,
            source,
            mutable,
        });
    }
    let n = r.vcount(2)?;
    t.values.reserve(n as usize);
    for at in 0..n {
        let ty = d.ty(r.vu32()?)?;
        let rvalue = read_rvalue(r, d, &mut t, at)?;
        t.values.push(Value { ty, rvalue });
    }
    let n = r.vcount(2)?;
    t.stmts.reserve(n as usize);
    for _ in 0..n {
        let kind = read_stmt(r, d)?;
        t.stmts.push(Stmt {
            kind,
            source: r.vu32_opt()?,
        });
    }
    let n = r.vcount(4)?;
    t.blocks.reserve(n as usize);
    for _ in 0..n {
        let first = r.vu32()?;
        let len = r.vu32()?;
        let end = first.checked_add(len).ok_or(BAD)?;
        let term = match r.u8()? {
            0 => Term::Jump(r.vu32()?),
            1 => Term::Branch {
                cond: r.vu32()?,
                then: r.vu32()?,
                els: r.vu32()?,
            },
            2 => Term::Return(r.vu32()?),
            3 => Term::Unreachable,
            4 => Term::FalseEdge {
                real: r.vu32()?,
                imaginary: r.vu32()?,
            },
            5 => Term::Unwind {
                next: r.vu32()?,
                cleanup: r.vu32()?,
                resume: r.vu32()?,
            },
            6 => Term::Cleanup {
                next: r.vu32()?,
                cleanup: r.vu32()?,
                resume: r.vu32()?,
            },
            7 => Term::Resume,
            8 => Term::Suspend {
                value: r.vu32_opt()?,
                next: r.vu32()?,
                cancel: r.vu32_opt()?,
            },
            9 => Term::Cancelled,
            _ => return Err(BAD),
        };
        t.blocks.push(Block {
            first,
            end,
            term,
            source: r.vu32_opt()?,
        });
    }
    let n = r.vcount(4)?;
    t.projections.reserve(n as usize);
    for _ in 0..n {
        let ty = d.ty(r.vu32()?)?;
        let base = read_place(r, d)?;
        let kind = match r.u8()? {
            0 => ProjKind::Deref {
                region: r.vregion()?,
                mutable: r.bool()?,
            },
            1 => ProjKind::Field(r.vu32()?),
            2 => ProjKind::Index(r.vu32()?),
            3 => ProjKind::Element(r.vu32()?),
            4 => ProjKind::FromEnd {
                offset: r.vu32()?,
                minimum: r.vu32()?,
            },
            5 => ProjKind::Subslice {
                prefix: r.vu32()?,
                suffix: r.vu32()?,
            },
            6 => ProjKind::Range {
                start: r.u32()?,
                end: r.u32()?,
            },
            _ => return Err(BAD),
        };
        t.projections.push(Projection { ty, base, kind });
    }
    let n = r.vcount(1)?;
    t.promoted = r.list(n, |r| r.vu32())?;
    let n = r.vcount(2)?;
    t.view_binds.reserve(n as usize);
    for _ in 0..n {
        t.view_binds.push(ViewBind {
            view: r.vu32()?,
            place: read_place(r, d)?,
            binding: NONE,
        });
    }
    let n = r.vcount(3)?;
    t.sites.reserve(n as usize);
    for _ in 0..n {
        let site = Site {
            node: r.vu32()?,
            file: d.site_file(r.vu32()?).ok_or(BAD)?,
            line: r.vu32()?,
            column: r.vu32()?,
        };
        if t.sites.last().is_some_and(|last| last.node >= site.node) {
            return Err(BAD);
        }
        t.sites.push(site);
    }
    check(&t)?;
    Ok(t)
}

fn read_def(r: &mut Reader<'_>, d: &mut dyn Decode) -> WResult<u32> {
    let krate = r.vu32_opt()?;
    if krate == NO_DEF {
        return Ok(NONE);
    }
    let ordinal = r.vu32()?;
    d.def(krate, ordinal)
}

fn read_place(r: &mut Reader<'_>, d: &mut dyn Decode) -> WResult<Place> {
    Ok(match r.u8()? {
        0 => Place::Local(r.vu32()?),
        1 => {
            let (krate, ordinal) = (r.vu32()?, r.vu32()?);
            Place::Static(d.static_item(krate, ordinal)?)
        }
        2 => Place::Projection(r.vu32()?),
        3 => Place::Temporary(r.vu32()?),
        _ => return Err(BAD),
    })
}

/// An argument list into `t.args`: its index.
fn read_list(r: &mut Reader<'_>, t: &mut Template) -> WResult<u32> {
    let n = r.vcount(1)?;
    let at = t.args.len() as u32;
    t.args.push(n);
    for _ in 0..n {
        t.args.push(r.vu32()?);
    }
    Ok(at)
}

fn read_variant(r: &mut Reader<'_>, d: &mut dyn Decode) -> WResult<u32> {
    let krate = r.vu32_opt()?;
    if krate == NO_DEF {
        return Ok(NONE);
    }
    let (ordinal, at) = (r.vu32()?, r.vu32()?);
    d.variant(krate, ordinal, at)
}

#[inline]
fn read_bits(r: &mut Reader<'_>) -> WResult<Bits> {
    Ok(Bits::new(r.vbits()?))
}

fn read_rvalue(
    r: &mut Reader<'_>,
    d: &mut dyn Decode,
    t: &mut Template,
    at: u32,
) -> WResult<Rvalue> {
    // An operand names an earlier value of the body.
    let operand = |r: &mut Reader<'_>| -> WResult<u32> {
        let v = r.vu32()?;
        if v < at { Ok(v) } else { Err(BAD) }
    };
    Ok(match r.u8()? {
        0 => Rvalue::Unit,
        1 => {
            let scalar = match r.u8()? {
                0 => Scalar::Integer(read_bits(r)?),
                1 => {
                    let float = *FLOATS.get(usize::from(r.u8()?)).ok_or(BAD)?;
                    Scalar::Float(float, read_bits(r)?)
                }
                2 => Scalar::Bool(r.bool()?),
                3 => Scalar::Char(char::from_u32(r.vu32()?).ok_or(BAD)?),
                _ => return Err(BAD),
            };
            t.scalars.push(scalar);
            Rvalue::Scalar(t.scalars.len() as u32 - 1)
        }
        2 => Rvalue::Read(read_place(r, d)?),
        3 => Rvalue::Borrow(read_place(r, d)?),
        4 => Rvalue::Function(read_def(r, d)?),
        5 => Rvalue::Reify(operand(r)?),
        6 => Rvalue::Constrain(operand(r)?),
        7 => Rvalue::Unary {
            negate: r.bool()?,
            literal: r.bool()?,
            operand: operand(r)?,
        },
        8 => {
            let op = *BIN_OPS.get(usize::from(r.u8()?)).ok_or(BAD)?;
            Rvalue::Binary {
                op,
                left: operand(r)?,
                right: operand(r)?,
            }
        }
        9 => {
            let kind = *CASTS.get(usize::from(r.u8()?)).ok_or(BAD)?;
            Rvalue::Cast {
                kind,
                value: operand(r)?,
            }
        }
        10 => {
            let variant = read_variant(r, d)?;
            Rvalue::Aggregate {
                variant,
                args: read_list(r, t)?,
            }
        }
        11 => Rvalue::Repeat(operand(r)?),
        12 => {
            let variant = read_variant(r, d)?;
            Rvalue::IsVariant {
                variant,
                place: read_place(r, d)?,
            }
        }
        13 => Rvalue::Len(read_place(r, d)?),
        14 => Rvalue::Validate(read_place(r, d)?),
        15 => {
            let signature = d.ty(r.vu32()?)?;
            let callee = operand(r)?;
            Rvalue::Call {
                signature,
                callee,
                args: read_list(r, t)?,
            }
        }
        16 => {
            let (krate, ordinal) = (r.vu32()?, r.vu32()?);
            Rvalue::Constant(d.const_param(krate, ordinal)?)
        }
        17 => Rvalue::Text(d.text(r.vbytes()?)),
        19 => {
            let (krate, ordinal) = (r.vu32()?, r.vu32()?);
            Rvalue::Constant(d.constant(krate, ordinal)?)
        }
        20 => {
            let (krate, ordinal) = (r.vu32()?, r.vu32()?);
            let def = d.constant(krate, ordinal)?;
            let n = r.vcount(1)?;
            let items = r.list(n, |r| d.ty(r.vu32()?))?;
            Rvalue::Assoc {
                def,
                args: d.list(&items),
            }
        }
        18 => {
            let place = read_place(r, d)?;
            Rvalue::TextEq {
                place,
                text: d.text(r.vbytes()?),
            }
        }
        21 => {
            let record = read_asm(r, d)?;
            Rvalue::Asm(d.asm(record))
        }
        22 => Rvalue::Resumed,
        _ => return Err(BAD),
    })
}

fn read_stmt(r: &mut Reader<'_>, d: &mut dyn Decode) -> WResult<StmtKind> {
    Ok(match r.u8()? {
        0 => StmtKind::Mention(read_place(r, d)?),
        1 => StmtKind::FakeRead(read_place(r, d)?),
        2 => StmtKind::Live(r.vu32()?),
        3 => StmtKind::Dead(r.vu32()?),
        4 => StmtKind::EndStorage {
            first: r.vu32()?,
            last: r.vu32()?,
        },
        5 => StmtKind::Store {
            place: read_place(r, d)?,
            value: r.vu32()?,
        },
        6 => StmtKind::Value(r.vu32()?),
        7 => StmtKind::Project(r.vu32()?),
        8 => StmtKind::Drop {
            place: read_place(r, d)?,
            replace: r.bool()?,
        },
        9 => StmtKind::BindView(r.vu32()?),
        10 => StmtKind::GuardStart,
        11 => StmtKind::GuardSuccess {
            first: r.vu32()?,
            end: r.vu32()?,
        },
        12 => StmtKind::Select {
            proj: r.vu32()?,
            steps: r.vu32()?,
        },
        _ => return Err(BAD),
    })
}

/// Checks every index of template `t` against its arenas.
fn check(t: &Template) -> WResult<()> {
    let s = Sizes {
        locals: t.locals.len() as u32,
        values: t.values.len() as u32,
        stmts: t.stmts.len() as u32,
        blocks: t.blocks.len() as u32,
        projections: t.projections.len() as u32,
    };
    let ok = |cond: bool| if cond { Ok(()) } else { Err(BAD) };
    let place = |p: Place| match p {
        Place::Local(l) => ok(l < s.locals),
        Place::Projection(p) => ok(p < s.projections),
        Place::Temporary(v) => ok(v < s.values),
        // A static its decoder declared (version 25).
        Place::Static(_) => Ok(()),
    };
    if s.blocks == 0 {
        return Err(BAD);
    }
    for l in &t.locals {
        ok(l.parent == NONE || l.parent < s.locals)?;
    }
    for v in &t.values {
        match v.rvalue {
            Rvalue::Read(p)
            | Rvalue::Borrow(p)
            | Rvalue::Len(p)
            | Rvalue::Validate(p)
            | Rvalue::IsVariant { place: p, .. }
            | Rvalue::TextEq { place: p, .. } => place(p)?,
            Rvalue::Aggregate { args, .. } | Rvalue::Call { args, .. } => {
                let n = t.args[args as usize];
                for &a in &t.args[args as usize + 1..(args + 1 + n) as usize] {
                    ok(a < s.values)?;
                }
            }
            _ => {}
        }
    }
    for stmt in &t.stmts {
        match stmt.kind {
            StmtKind::Mention(p) | StmtKind::FakeRead(p) | StmtKind::Drop { place: p, .. } => {
                place(p)?
            }
            StmtKind::Store { place: p, value } => {
                place(p)?;
                ok(value < s.values)?;
            }
            StmtKind::Live(l) | StmtKind::Dead(l) => ok(l < s.locals)?,
            StmtKind::EndStorage { first, last } => ok(first < s.locals && last < s.locals)?,
            StmtKind::Value(v) => ok(v < s.values)?,
            StmtKind::Project(p) | StmtKind::Select { proj: p, .. } => ok(p < s.projections)?,
            StmtKind::BindView(at) => ok((at as usize) < t.view_binds.len())?,
            StmtKind::GuardStart => {}
            StmtKind::GuardSuccess { first, end } => {
                ok(first <= end && end as usize <= t.view_binds.len())?
            }
        }
    }
    for v in &t.view_binds {
        ok(v.view < s.locals)?;
        place(v.place)?;
    }
    for b in &t.blocks {
        ok(b.first <= b.end && b.end <= s.stmts)?;
        match b.term {
            Term::Jump(to) => ok(to < s.blocks)?,
            Term::Branch { cond, then, els } => {
                ok(cond < s.values && then < s.blocks && els < s.blocks)?
            }
            Term::Return(v) => ok(v < s.values)?,
            Term::FalseEdge { real, imaginary } => ok(real < s.blocks && imaginary < s.blocks)?,
            Term::Unwind {
                next,
                cleanup,
                resume,
            }
            | Term::Cleanup {
                next,
                cleanup,
                resume,
            } => ok(next < s.blocks && cleanup < s.blocks && resume < s.blocks)?,
            Term::Suspend {
                value,
                next,
                cancel,
            } => {
                ok(value == NONE || value < s.values)?;
                ok(next < s.blocks && (cancel == NONE || cancel < s.blocks))?
            }
            Term::Unreachable | Term::Open | Term::Resume | Term::Cancelled => {}
        }
    }
    for p in &t.projections {
        place(p.base)?;
        for v in p.kind.operands() {
            ok(v < s.values)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every cast kind has one metadata index, and the indices written
    /// before `Identity` keep their kinds.
    #[test]
    fn cast_indices_are_unique_and_appended() {
        for (i, kind) in CASTS.iter().enumerate() {
            assert_eq!(CASTS.iter().position(|k| k == kind), Some(i));
        }
        assert_eq!(CASTS[0], CastKind::IntegerToInteger);
        assert_eq!(CASTS[14], CastKind::Unsize);
        assert_eq!(CASTS[15], CastKind::Identity);
    }
}
