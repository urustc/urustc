//! Inline assembly: `builtin # asm(..)`, the expansion of a source core's
//! `asm!` (stdarch's `core_arch/src/x86`: `__readeflags`,
//! `__cpuid_count`, the bit tests, the non-temporal stores and loads).
//!
//! Target features adds `global_asm!` (a module constant's initializer,
//! `()`) and `naked_asm!` (a naked function's whole body, `!`): blocks
//! of `const` and `sym` operands and the `att_syntax` and `raw` options
//! only, which need no unsafe context ([`check_naked`] checks a naked
//! function's parameters and body as it is typed).
//!
//! An assembly block is `()` (`!` with `noreturn`). Each input is an
//! operand value, each output a place it assigns (a [`PFact::Assign`]
//! at the place, as a destructuring assignment's leaf), so body IR calls
//! the block as `unsafe fn(inputs) -> (outputs)` ([`Fact::Asm`]) and
//! stores the result's fields. [`AsmRecord`] keeps what lowering emits:
//! the options, the operands' registers and types, the template pieces.
//!
//! The reference's checks, in its order:
//! - as the block expands: an unknown or repeated ABI in one
//!   `clobber_abi` list (at the string);
//! - before any body is typed ([`check_static`], over the blocks name
//!   resolution walked): a repeated or `may_unwind` option, a
//!   positional operand after a named or explicit one, a
//!   repeated or explicit register's operand name (at the word or
//!   operand); an ABI an earlier `clobber_abi` named (at the later word),
//!   an output without an explicit register under `clobber_abi` (at the
//!   operand); `nomem` with `readonly`, and `pure` without a real output,
//!   without `nomem` or `readonly`, or with `noreturn` (at no position:
//!   file 0 offset 0); the template's placeholders (an unclosed one, an
//!   unmatched `}`, more than one modifier, an unknown, named-elsewhere
//!   or explicit operand, a modifier the class lacks or any on a `const`
//!   or `sym` operand: at the template); an operand no template uses
//!   (file 0 offset 0);
//! - as the block is typed: a constant context, a safe context (at the
//!   block); an output that is not a place (at the block);
//! - as the body's types settle ([`Body::finish_asms`]), each operand in
//!   turn (the reference): a `const` operand of no integer type (at its
//!   expression), a `sym` path naming neither a function nor a static (at
//!   the path); an unknown class, a clobber-only class or register
//!   (`x87_reg`, `mmx_reg`, `tmm_reg`, `st(i)`, `mmi`, `tmmi`) other than
//!   a discarded output, a reserved or unknown register (`ah`, `ch`, `dh`
//!   too), `k0` other than a clobber, a class or explicit register whose
//!   target feature the function lacks (`ymm_reg`, `ymm0..15`: `avx`;
//!   `zmm_reg`, `kreg`, `xmm16..31`, `ymm16..31`, `zmm*`, `k*`:
//!   `avx512f`; none for a clobber), a register overlapping an earlier
//!   operand's (any name of its unit: `xmm16`/`zmm16`, `eax`/`al`) (at
//!   the operand); then the operand type its class (an explicit
//!   register's own) cannot hold (at the operand's expression; a tied
//!   pair of different types at the operand);
//! - then, in LowIR and the other unprinted views of a standalone crate
//!   only, the assembly profile lowering expresses (at the body's root
//!   block in a source core, at the block in a client; the core
//!   reference's, widened by target features's, which accepts `noreturn`
//!   and `raw`): a discarded output outside a source core, an explicit
//!   vector or mask register other than a discarded `xmm0..15`, `k*`,
//!   `st(i)`, `mmi` or `tmmi` clobber, an operand without the source
//!   core's `Copy`, a `reg` or `reg_abcd` operand other than a 16-, 32-
//!   or 64-bit integer or a raw pointer, an `xmm_reg` one other than a
//!   128-bit vector or a 32- or 64-bit integer, float or raw pointer, an
//!   explicit register narrower or wider than its integer.
//!
//! rustc and the target features reference accept the profile's
//! refusals; the student's LowIR has no form for them yet. The block of
//! a `label` operand is an arm of a `match` on the number of the exit by
//! which control left the assembly, which is then the block's value and
//! the last field of its result ([`Body::asm_label`]). A `const` operand's value is an inline constant (lowered to an
//! immediate), a `sym` path a function item or a static (lowered to a
//! symbol). Lowering emits the rest as the backend's assembly templates
//! ([`crate::lower`]'s `asm`).

mod arm;

use super::body::{Body, Expect, PFact};
use super::features::Feature;
use super::infer::T;
use super::ty::{self, TyId, TyKind};
use super::{TResult, TypeError};
use crate::configuration::Platform;
use crate::literal::Literal;
use crate::names::Crate;
use crate::syntax::{AsmDir, Ast, Kind, ListId, NodeId, asm_option};

const EXPERIMENTAL: &str = "inline assembly is not stable yet on this architecture";
const UNSAFE: &str = "inline assembly requires an unsafe context";
const CONST_CONTEXT: &str = "inline assembly is not permitted in constant contexts";
const DUPLICATE_OPTION: &str = "duplicate assembly option";
const UNSUPPORTED_OPTION: &str = "unsupported assembly option";
const LABEL_OUTPUTS: &str =
    "assembly with both label and output operands requires the asm_goto_with_outputs feature";
const ATT: &str = "the att_syntax assembly option is only supported on x86";
const DUPLICATE_ABI: &str = "duplicate assembly clobber ABI";
const ABI_OUTPUTS: &str = "clobber_abi requires explicit register outputs";
const CONST_TYPE: &str = "assembly const operand must have an integer type";
const SYM_TARGET: &str = "assembly sym operand must name a function or static";
const MODULE_OPERANDS: &str = "global and naked assembly operands must be const or sym";
const MODULE_OPTIONS: &str = "global and naked assembly only permit att_syntax and raw options";
const NAKED_CONTEXT: &str = "naked_asm requires a naked function";
const NAKED_BODY: &str = "a naked function must contain one naked_asm invocation";
const NAKED_PARAMS: &str = "a naked function requires plain parameter bindings";
const SYM_UNRESOLVED: &str = "trait obligation requires an unambiguous matching assumption or implementation; diagnostic contract: call inputs remain unresolved";
const DUPLICATE_NAME: &str = "duplicate assembly operand name";
const NAMED_EXPLICIT: &str = "explicit assembly registers cannot be named";
const EXCLUSIVE: &str = "assembly nomem and readonly are mutually exclusive";
const PURE: &str = "pure assembly requires real outputs and nomem or readonly, without noreturn";
const NORETURN_OUTPUTS: &str = "noreturn assembly cannot have outputs";
const TEMPLATE: &str = "assembly template must be a string literal";
const UNCLOSED: &str = "unclosed assembly placeholder";
const UNMATCHED: &str = "unmatched assembly template brace";
const MODIFIERS: &str = "assembly placeholder requires at most one modifier";
const UNKNOWN_OPERAND: &str = "assembly placeholder names an explicit or unknown operand";
const BAD_MODIFIER: &str = "assembly register modifier is not supported by its class";
const UNUSED: &str = "assembly operand is never used in a template";
const UNKNOWN_CLASS: &str = "assembly register class is not implemented for this target";
const BAD_REGISTER: &str = "assembly explicit register is reserved or not implemented";
const NEEDS_AVX: &str = "assembly register class requires the avx target feature";
const NEEDS_AVX512F: &str = "assembly register class requires the avx512f target feature";
const NEEDS_AVX512BW: &str =
    "assembly kreg operand of 32 or 64 bits requires the avx512bw target feature";
const OVERLAP: &str = "assembly operands overlap the same explicit register";
const K0: &str = "assembly register k0 can only be clobbered";
const CLOBBER_ONLY: &str =
    "assembly register class is clobber-only and requires an explicit discarded output";
const POSITIONAL: &str = "positional assembly operand follows named or explicit operand";
const PLACE: &str = "assignment requires a place";
const TIED: &str = "assembly tied input and output must have the same type";
const UNSUPPORTED_TYPE: &str = "type is not supported as an assembly register operand";
const INCOMPATIBLE: &str = "assembly operand type is incompatible with register class";
const XMM_VECTOR: &str = "assembly xmm vector requires exactly 128 bits of supported numeric lanes";
const SIMD_REPR: &str = "assembly SIMD operand requires its completed genuine representation";
const UNRESOLVED: &str =
    "assembly SIMD and unresolved operands require their genuine type representation";
const COPY: &str = "assembly register operands must implement Copy";
const P_COMMENT: &str =
    "inline assembly comments other than # are outside the initial assembly profile";
const P_OUTPUT: &str = "inline assembly output operand is outside the initial assembly profile";
const P_FIXED: &str = "source assembly fixed register is reserved or outside the profile";
const P_REG: &str =
    "inline assembly reg input other than a raw pointer is outside the initial assembly profile";
const P_XMM: &str = "inline assembly xmm_reg input other than a 128-bit vector is outside the initial assembly profile";

/// A register class (rustc's `InlineAsmRegClass`): x86's, and AArch64's,
/// whose `reg` is [`RegClass::Reg`] too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegClass {
    Reg,
    RegAbcd,
    RegByte,
    Xmm,
    Ymm,
    Zmm,
    Kreg,
    /// The clobber-only classes: `st(0)`..`st(7)`, `mm0`..`mm7`,
    /// `tmm0`..`tmm7`, each only an explicit discarded output.
    X87,
    Mmx,
    Tmm,
    /// AArch64's vector registers, `v0`..`v31` or the first sixteen.
    Vreg,
    VregLow16,
    /// AArch64's predicate registers and `ffr`, only clobbers.
    Preg,
}

const CLASSES: [(&str, RegClass); 10] = [
    ("reg", RegClass::Reg),
    ("reg_abcd", RegClass::RegAbcd),
    ("reg_byte", RegClass::RegByte),
    ("xmm_reg", RegClass::Xmm),
    ("ymm_reg", RegClass::Ymm),
    ("zmm_reg", RegClass::Zmm),
    ("kreg", RegClass::Kreg),
    ("x87_reg", RegClass::X87),
    ("mmx_reg", RegClass::Mmx),
    ("tmm_reg", RegClass::Tmm),
];

/// The general registers an explicit operand may name, in family order
/// (`rax` 0 .. `r15` 12): the 64-, 32-, 16- and 8-bit names.
const FAMILIES: [[&str; 4]; 13] = [
    ["rax", "eax", "ax", "al"],
    ["rcx", "ecx", "cx", "cl"],
    ["rdx", "edx", "dx", "dl"],
    ["rsi", "esi", "si", "sil"],
    ["rdi", "edi", "di", "dil"],
    ["r8", "r8d", "r8w", "r8b"],
    ["r9", "r9d", "r9w", "r9b"],
    ["r10", "r10d", "r10w", "r10b"],
    ["r11", "r11d", "r11w", "r11b"],
    ["r12", "r12d", "r12w", "r12b"],
    ["r13", "r13d", "r13w", "r13b"],
    ["r14", "r14d", "r14w", "r14b"],
    ["r15", "r15d", "r15w", "r15b"],
];

/// An operand's register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AsmReg {
    Class(RegClass),
    /// General register family `family` ([`FAMILIES`]; on AArch64 the
    /// register's number) at `bits` (64, 32, 16 or the low 8).
    Explicit {
        family: u8,
        bits: u8,
    },
    /// An explicit vector, mask or clobber-only register (`xmm0`, `k1`,
    /// `st(0)`): its class and number.
    Fixed {
        class: RegClass,
        number: u8,
    },
    /// No register: a `const` or `sym` operand, an immediate or a symbol
    /// in the template.
    Value,
}

/// A template piece: text, or operand `operand`'s placeholder with its
/// modifier (0 for none).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AsmPiece {
    Text(String),
    Use { operand: u32, modifier: u8 },
}

/// An operand: its direction and register. Its input and output types
/// are the block's call's ([`Fact::Asm`]'s signature: the inputs, then
/// the outputs' tuple), which lowering reads in each instance.
///
/// [`Fact::Asm`]: super::Fact::Asm
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AsmOperand {
    pub dir: AsmDir,
    pub reg: AsmReg,
    /// A `sym` operand's static ([`NONE`] otherwise: a `sym` function's
    /// item and a `const` operand's value are inputs).
    pub symbol: u32,
    /// An output operand without a place (`out(reg) _`, `inout(reg) x
    /// => _`): a clobber.
    pub discarded: bool,
}

impl AsmOperand {
    pub fn is_output(&self) -> bool {
        self.dir.is_output()
    }
}

/// A typed inline assembly block: what lowering emits
/// ([`crate::lower`]'s `asm`) and a body template carries
/// ([`crate::metadata::template`], version 29).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AsmRecord {
    pub options: u16,
    pub pieces: Vec<AsmPiece>,
    pub operands: Vec<AsmOperand>,
}

/// A block's operand as its syntax gives it.
#[derive(Clone, Copy, Debug)]
struct Operand {
    node: NodeId,
    dir: AsmDir,
    split: bool,
    reg: Option<NodeId>,
    value: Option<NodeId>,
    out: Option<NodeId>,
    /// The `NAME =` span's start and end, if named.
    name: Option<(u32, u32)>,
}

impl Operand {
    fn is_input(&self) -> bool {
        matches!(self.dir, AsmDir::In | AsmDir::InOut | AsmDir::InLateOut)
    }

    fn is_output(&self) -> bool {
        self.dir.is_output()
    }

    /// The output place, if any (`None` for `_`).
    fn output(&self) -> Option<NodeId> {
        match self.dir {
            AsmDir::Out | AsmDir::LateOut => self.value,
            AsmDir::InOut | AsmDir::InLateOut if self.split => self.out,
            AsmDir::InOut | AsmDir::InLateOut => self.value,
            _ => None,
        }
    }
}

/// A block's syntax and its parsed templates.
struct Shape {
    operands: Vec<Operand>,
    pieces: Vec<AsmPiece>,
}

/// A static error: at an offset of the block's file, or at no position.
enum Fault {
    At(u32, &'static str),
    Nowhere(&'static str),
}

/// The operands of block `node` in `ast`, with the source spans of
/// their names.
fn operands(ast: &Ast, text: &str, list: ListId) -> Vec<Operand> {
    ast.list(list)
        .iter()
        .map(|&raw| {
            let node = NodeId::from_index(raw);
            let Kind::AsmOperand {
                dir,
                split,
                reg,
                value,
                out,
            } = ast.node(node).kind
            else {
                unreachable!("an assembly operand");
            };
            // A named operand starts at its name (an identifier, a
            // direction word included, `kwnames`) and `=`.
            let lo = ast.node(node).span.lo as usize;
            let end = lo
                + text[lo..]
                    .find(|c: char| !crate::lexer::is_id_continue(c))
                    .unwrap_or(text.len() - lo);
            let rest = text[end..].trim_start();
            let named = rest.starts_with('=') && !rest.starts_with("==") && !rest.starts_with("=>");
            let name = named.then_some((lo as u32, end as u32));
            Operand {
                node,
                dir,
                split,
                reg,
                value,
                out,
                name,
            }
        })
        .collect()
}

/// The string a template expression is: a literal, or a macro's
/// expansion to one.
fn template_text(ast: &Ast, text: &str, mut node: NodeId) -> Option<String> {
    loop {
        match ast.node(node).kind {
            Kind::Group(inner) => node = inner,
            Kind::Expansion {
                tail: Some(tail), ..
            } => node = tail,
            Kind::Literal(lit) => {
                return match ast.literal_value(text, lit) {
                    Literal::Str(s) => Some(s.to_owned()),
                    _ => None,
                };
            }
            _ => return None,
        }
    }
}

/// What an explicit register occupies and needs as an operand: its unit
/// (a general family, `0x100 + n` for vector register `n` at any width,
/// `0x200 + n` for mask register `n`), the unit's parts it covers (an
/// 8-bit general name the low byte only), its target features and the
/// class whose operand types it holds.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Units {
    unit: u16,
    parts: u8,
    needs: u8,
    class: RegClass,
}

/// The units of the explicit register `reg` names ([`register`] checked
/// its spelling).
fn explicit_units(platform: Platform, ast: &Ast, text: &str, reg: NodeId) -> Option<Units> {
    if platform == Platform::AArch64Linux {
        return arm::units(register(platform, ast, text, reg).ok()?);
    }
    let Kind::Literal(lit) = ast.node(reg).kind else {
        return None;
    };
    let Literal::Str(name) = ast.literal_value(text, lit) else {
        return None;
    };
    for (family, names) in FAMILIES.iter().enumerate() {
        if let Some(at) = names.iter().position(|&n| n == name) {
            let (parts, class) = match at {
                3 => (1, RegClass::RegByte),
                _ => (3, RegClass::Reg),
            };
            return Some(Units {
                unit: family as u16,
                parts,
                needs: 0,
                class,
            });
        }
    }
    let number = |prefix: &str| name.strip_prefix(prefix)?.parse::<u16>().ok();
    if let Ok(AsmReg::Fixed {
        class: class @ (RegClass::X87 | RegClass::Mmx | RegClass::Tmm),
        number,
    }) = register(platform, ast, text, reg)
    {
        let base = match class {
            RegClass::X87 => 0x300,
            RegClass::Mmx => 0x400,
            _ => 0x500,
        };
        return Some(Units {
            unit: base + u16::from(number),
            parts: 1,
            needs: 0,
            class,
        });
    }
    let (unit, needs, class) = if let Some(n) = number("xmm") {
        let needs = if n >= 16 { AVX512F } else { 0 };
        (0x100 + n, needs, RegClass::Xmm)
    } else if let Some(n) = number("ymm") {
        let needs = if n >= 16 { AVX512F } else { AVX };
        (0x100 + n, needs, RegClass::Ymm)
    } else if let Some(n) = number("zmm") {
        (0x100 + n, AVX512F, RegClass::Zmm)
    } else {
        (0x200 + number("k")?, AVX512F, RegClass::Kreg)
    };
    Some(Units {
        unit,
        parts: 1,
        needs,
        class,
    })
}

/// The class or register operand `o`'s register syntax names.
fn register(
    platform: Platform,
    ast: &Ast,
    text: &str,
    reg: NodeId,
) -> Result<AsmReg, &'static str> {
    let arm = platform == Platform::AArch64Linux;
    match ast.node(reg).kind {
        Kind::Name => {
            let word = &text[ast.node(reg).span.range()];
            let classes: &[_] = if arm { &arm::CLASSES } else { &CLASSES };
            classes
                .iter()
                .find(|(name, _)| *name == word)
                .map(|&(_, c)| AsmReg::Class(c))
                .ok_or(UNKNOWN_CLASS)
        }
        Kind::Literal(lit) => {
            let Literal::Str(name) = ast.literal_value(text, lit) else {
                return Err(BAD_REGISTER);
            };
            if arm {
                return arm::register(name).ok_or(BAD_REGISTER);
            }
            for (family, names) in FAMILIES.iter().enumerate() {
                if let Some(at) = names.iter().position(|&n| n == name) {
                    return Ok(AsmReg::Explicit {
                        family: family as u8,
                        bits: [64, 32, 16, 8][at],
                    });
                }
            }
            // A high byte register is no x86-64 operand; `st` is
            // `st(0)`.
            let classes = [
                ("xmm", 32, RegClass::Xmm),
                ("ymm", 32, RegClass::Ymm),
                ("zmm", 32, RegClass::Zmm),
                ("k", 8, RegClass::Kreg),
                ("st(", 8, RegClass::X87),
                ("mm", 8, RegClass::Mmx),
                ("tmm", 8, RegClass::Tmm),
            ];
            if name == "st" {
                return Ok(AsmReg::Fixed {
                    class: RegClass::X87,
                    number: 0,
                });
            }
            classes
                .iter()
                .find_map(|&(prefix, count, class)| {
                    numbered(name, prefix, count).map(|number| AsmReg::Fixed { class, number })
                })
                .ok_or(BAD_REGISTER)
        }
        _ => Err(BAD_REGISTER),
    }
}

/// The number below `count` that follows `prefix` in register name `name`.
fn numbered(name: &str, prefix: &str, count: u8) -> Option<u8> {
    let n = name.strip_prefix(prefix)?;
    let n = match prefix {
        "st(" => n.strip_suffix(')')?,
        _ => n,
    };
    ((n == "0" || !n.starts_with('0')) && n.bytes().all(|b| b.is_ascii_digit()))
        .then(|| n.parse::<u8>().ok())
        .flatten()
        .filter(|&v| v < count)
}

/// The modifiers class `class` takes (lowering writes each,
/// [`crate::lower`]'s `modifier_view`).
fn modifiers(platform: Platform, class: RegClass) -> &'static [u8] {
    if platform == Platform::AArch64Linux {
        return arm::modifiers(class);
    }
    match class {
        RegClass::Reg => b"lxer",
        RegClass::RegAbcd => b"lhxer",
        RegClass::RegByte | RegClass::Kreg | RegClass::X87 | RegClass::Mmx | RegClass::Tmm => b"",
        RegClass::Xmm | RegClass::Ymm | RegClass::Zmm => b"xyz",
        RegClass::Vreg | RegClass::VregLow16 | RegClass::Preg => b"",
    }
}

/// Parses block `node`'s syntax and templates, with its static errors
/// ([`check_static`]'s list) in the reference's order.
fn shape(platform: Platform, ast: &Ast, text: &str, node: NodeId) -> Result<Shape, Fault> {
    let Kind::InlineAsm {
        templates,
        operands: list,
        options,
        flag,
    } = ast.node(node).kind
    else {
        unreachable!("an inline assembly block");
    };
    if options & asm_option::FLAGS != 0 {
        let message = match options & asm_option::FLAGS {
            asm_option::FLAG_DUPLICATE => DUPLICATE_OPTION,
            _ => UNSUPPORTED_OPTION,
        };
        return Err(Fault::At(flag, message));
    }
    if options & asm_option::ATT_SYNTAX != 0 && platform != Platform::X86_64Linux {
        return Err(Fault::At(ast.node(node).span.lo, ATT));
    }
    let ops = operands(ast, text, list);
    let module = options & (asm_option::GLOBAL | asm_option::NAKED) != 0;
    for (i, o) in ops.iter().enumerate() {
        let at = ast.node(o.node).span.lo;
        if module && !matches!(o.dir, AsmDir::Const | AsmDir::Sym) {
            return Err(Fault::At(at, MODULE_OPERANDS));
        }
        let explicit = |o: &Operand| {
            o.reg
                .is_some_and(|r| matches!(ast.node(r).kind, Kind::Literal(_)))
        };
        // rustc's parser: positional operands come first.
        if o.name.is_none()
            && !explicit(o)
            && ops[..i].iter().any(|p| p.name.is_some() || explicit(p))
        {
            return Err(Fault::At(at, POSITIONAL));
        }
        let Some((lo, hi)) = o.name else { continue };
        if explicit(o) {
            return Err(Fault::At(at, NAMED_EXPLICIT));
        }
        let word = &text[lo as usize..hi as usize];
        if ops[..i].iter().any(|p| {
            p.name
                .is_some_and(|(l, h)| &text[l as usize..h as usize] == word)
        }) {
            return Err(Fault::At(at, DUPLICATE_NAME));
        }
    }
    // A module or naked block's options, `clobber_abi` among them.
    let permitted = asm_option::MODULE_OPTIONS | asm_option::GLOBAL | asm_option::NAKED;
    if module && options & !(permitted | asm_option::FLAG_CLOBBER) != 0 {
        return Err(Fault::Nowhere(MODULE_OPTIONS));
    }
    // `clobber_abi`: an ABI an earlier word named (at that word), then an
    // output in a register class (at the operand).
    if options & asm_option::FLAG_CLOBBER != 0 {
        return Err(Fault::At(flag, DUPLICATE_ABI));
    }
    if options & asm_option::CLOBBERS != 0
        && let Some(o) = ops.iter().find(|o| {
            o.is_output()
                && !o
                    .reg
                    .is_some_and(|r| matches!(ast.node(r).kind, Kind::Literal(_)))
        })
    {
        return Err(Fault::At(ast.node(o.node).span.lo, ABI_OUTPUTS));
    }
    let has = |bit| options & bit != 0;
    if has(asm_option::NOMEM) && has(asm_option::READONLY) {
        return Err(Fault::Nowhere(EXCLUSIVE));
    }
    if has(asm_option::PURE) {
        let real = ops.iter().any(|o| o.output().is_some());
        if !real
            || !(has(asm_option::NOMEM) || has(asm_option::READONLY))
            || has(asm_option::NORETURN)
        {
            return Err(Fault::Nowhere(PURE));
        }
    }
    // rustc's rule, before the templates (a discarded output counts).
    if has(asm_option::NORETURN) && ops.iter().any(Operand::is_output) {
        return Err(Fault::Nowhere(NORETURN_OUTPUTS));
    }
    let mut parser = Template {
        platform,
        ast,
        text,
        ops: &ops,
        pieces: Vec::new(),
        used: vec![false; ops.len()],
        implicit: 0,
    };
    for (i, &raw) in ast.list(templates).iter().enumerate() {
        let template = NodeId::from_index(raw);
        let at = ast.node(template).span.lo;
        let Some(source) = template_text(ast, text, template) else {
            return Err(Fault::At(at, TEMPLATE));
        };
        if i > 0 {
            parser.text("\n");
        }
        if has(asm_option::RAW) {
            parser.text(&source);
        } else {
            parser
                .parse(&source)
                .map_err(|message| Fault::At(at, message))?;
        }
    }
    let explicit = |o: &Operand| {
        o.reg
            .is_some_and(|r| matches!(ast.node(r).kind, Kind::Literal(_)))
    };
    if ops
        .iter()
        .zip(&parser.used)
        .any(|(o, &used)| !used && !explicit(o))
    {
        return Err(Fault::Nowhere(UNUSED));
    }
    Ok(Shape {
        pieces: parser.pieces,
        operands: ops,
    })
}

/// A template parser (rustc's `expand_preparsed_asm` over the format
/// string grammar): `{{` and `}}` escape, `{}` takes the next implicit
/// position, `{N}` an operand's position, `{NAME}` a named operand, and
/// `:M` one modifier.
struct Template<'a> {
    platform: Platform,
    ast: &'a Ast,
    text: &'a str,
    ops: &'a [Operand],
    pieces: Vec<AsmPiece>,
    used: Vec<bool>,
    implicit: usize,
}

impl Template<'_> {
    fn text(&mut self, s: &str) {
        match self.pieces.last_mut() {
            Some(AsmPiece::Text(t)) => t.push_str(s),
            _ => self.pieces.push(AsmPiece::Text(s.to_owned())),
        }
    }

    fn parse(&mut self, source: &str) -> Result<(), &'static str> {
        let bytes = source.as_bytes();
        let mut at = 0;
        let mut start = 0;
        while at < bytes.len() {
            match bytes[at] {
                b'{' if bytes.get(at + 1) == Some(&b'{') => {
                    self.text(&source[start..=at]);
                    at += 2;
                    start = at;
                }
                b'}' if bytes.get(at + 1) == Some(&b'}') => {
                    self.text(&source[start..=at]);
                    at += 2;
                    start = at;
                }
                b'}' => return Err(UNMATCHED),
                b'{' => {
                    self.text(&source[start..at]);
                    let Some(close) = source[at..].find('}') else {
                        return Err(UNCLOSED);
                    };
                    self.placeholder(&source[at + 1..at + close])?;
                    at += close + 1;
                    start = at;
                }
                _ => at += 1,
            }
        }
        self.text(&source[start..]);
        Ok(())
    }

    fn placeholder(&mut self, inner: &str) -> Result<(), &'static str> {
        let (arg, modifier) = match inner.split_once(':') {
            Some((arg, m)) if m.len() == 1 => (arg, m.as_bytes()[0]),
            Some(_) => return Err(MODIFIERS),
            None => (inner, 0),
        };
        let found = if arg.is_empty() {
            self.implicit += 1;
            self.positional(self.implicit - 1)
        } else if let Ok(index) = arg.parse::<usize>() {
            self.positional(index)
        } else {
            self.ops.iter().position(|o| {
                o.name
                    .is_some_and(|(l, h)| &self.text[l as usize..h as usize] == arg)
            })
        };
        let Some(operand) = found else {
            return Err(UNKNOWN_OPERAND);
        };
        let o = self.ops[operand];
        let reg = o
            .reg
            .map(|r| register(self.platform, self.ast, self.text, r));
        match reg {
            Some(Ok(AsmReg::Class(class)))
                if modifier != 0 && !modifiers(self.platform, class).contains(&modifier) =>
            {
                return Err(BAD_MODIFIER);
            }
            Some(Ok(AsmReg::Explicit { .. } | AsmReg::Fixed { .. })) => {
                return Err(UNKNOWN_OPERAND);
            }
            // A `const` or `sym` operand takes no modifier.
            None if modifier != 0 => return Err(BAD_MODIFIER),
            _ => {}
        }
        self.used[operand] = true;
        self.pieces.push(AsmPiece::Use {
            operand: operand as u32,
            modifier,
        });
        Ok(())
    }

    /// Positional operand `index`: not named, not an explicit register.
    fn positional(&self, index: usize) -> Option<usize> {
        let o = self.ops.get(index)?;
        let explicit = o
            .reg
            .is_some_and(|r| matches!(self.ast.node(r).kind, Kind::Literal(_)));
        (o.name.is_none() && !explicit).then_some(index)
    }
}

/// Operand `node`'s input value and output place nodes in the body of
/// file `file`: an unsplit `inout`'s place is both; `None` for none or a
/// discarded output. A `const` operand's input is its inline constant, a
/// `sym` operand's its function item; one naming a static has none
/// (lowering reads the static from the block's record).
pub fn operand_parts(
    (k, typed, file): (&Crate, &super::Typed, u32),
    ast: &Ast,
    node: NodeId,
) -> (Option<NodeId>, Option<NodeId>) {
    let Kind::AsmOperand {
        dir,
        split,
        value,
        out,
        ..
    } = ast.node(node).kind
    else {
        unreachable!("an assembly operand");
    };
    match dir {
        AsmDir::In => (value, None),
        AsmDir::Out | AsmDir::LateOut => (None, value),
        AsmDir::InOut | AsmDir::InLateOut if split => (value, out),
        AsmDir::InOut | AsmDir::InLateOut => (value, value),
        AsmDir::Sym if value.is_some_and(|v| static_path(k, typed.value_ref(file, v))) => {
            (None, None)
        }
        AsmDir::Const | AsmDir::Sym => (value, None),
        AsmDir::Label => (None, None),
    }
}

/// Whether a path's definition `def` is a static.
fn static_path(k: &Crate, def: Option<u32>) -> bool {
    def.is_some_and(|d| k.defs[d as usize].kind == crate::names::DefKind::Static)
}

/// The static checks of every inline assembly block resolution walked,
/// in walk order, before any body is typed (the module's first list).
pub fn check_static(k: &Crate, platform: Platform) -> Result<(), TypeError> {
    let mut seen = crate::names::FxMap::default();
    for &(file, node) in &k.asms {
        if seen
            .insert(crate::names::node_key(file, node), ())
            .is_some()
        {
            continue;
        }
        let source = &k.files[file as usize];
        match shape(
            platform,
            &source.ast,
            &source.text,
            NodeId::from_index(node),
        ) {
            Ok(_) => {}
            Err(Fault::At(offset, message)) => return Err(TypeError::new(file, offset, message)),
            Err(Fault::Nowhere(message)) => return Err(TypeError::new(0, 0, message)),
        }
    }
    Ok(())
}

/// A naked function's parameters and body (the reference's order: as
/// the function is typed): each parameter a plain binding (neither
/// `mut` nor `ref`) or `_` (at the pattern), the body exactly one
/// `naked_asm!` block among items, nested plain or `unsafe` blocks
/// ([`naked_asms`], at the body).
pub(super) fn check_naked(
    ast: &Ast,
    file: u32,
    params: ListId,
    root: NodeId,
) -> Result<(), TypeError> {
    for &raw in ast.list(params) {
        let Kind::Parameter { pat, .. } = ast.node(NodeId::from_index(raw)).kind else {
            continue;
        };
        if !matches!(
            ast.node(pat).kind,
            Kind::Binding {
                mutable: false,
                by_ref: false,
                sub: None,
                ..
            } | Kind::Wildcard
        ) {
            return Err(TypeError::new(file, ast.node(pat).span.lo, NAKED_PARAMS));
        }
    }
    if naked_asms(ast, root) != Some(1) {
        return Err(TypeError::new(file, ast.node(root).span.lo, NAKED_BODY));
    }
    Ok(())
}

/// The `naked_asm!` blocks of naked body part `node` (rustc's
/// `CheckInlineAssembly`): plain and `unsafe` blocks and statement macros
/// are walked, item and empty statements skipped; `None` once anything
/// else (a `let`, another expression, an `asm!`) is found. A
/// parenthesized block is another expression, as the reference counts
/// it (rustc's HIR has no parentheses).
fn naked_asms(ast: &Ast, node: NodeId) -> Option<u32> {
    use crate::syntax::BlockFlavor;
    let all = |ast: &Ast, list: ListId, tail: Option<NodeId>| {
        let mut count = 0;
        for &raw in ast.list(list) {
            count += naked_asms(ast, NodeId::from_index(raw))?;
        }
        Some(count + tail.map_or(Some(0), |tail| naked_asms(ast, tail))?)
    };
    match ast.node(node).kind {
        Kind::Block {
            flavor: BlockFlavor::Plain | BlockFlavor::Unsafe,
            stmts,
            tail,
        } => all(ast, stmts, tail),
        Kind::Expansion { items, tail } => all(ast, items, tail),
        Kind::Statement { expr, .. } => naked_asms(ast, expr),
        Kind::Item(_) | Kind::EmptyStatement => Some(0),
        Kind::Attributed { owned, .. } if matches!(ast.node(owned).kind, Kind::Item(_)) => Some(0),
        Kind::InlineAsm { options, .. } if options & asm_option::NAKED != 0 => Some(1),
        _ => None,
    }
}

/// An operand type's assembly class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    Int(u32),
    Float(u32),
    Pointer,
    Function,
    Vector(u64),
}

impl Held {
    /// rustc's `InlineAsmType` of a scalar: a pointer (thin or a function)
    /// is the target's 64-bit integer. Vectors compare by type.
    fn word(self) -> Held {
        match self {
            Held::Pointer | Held::Function => Held::Int(64),
            held => held,
        }
    }
}

/// A block whose types settle as the body ends.
pub struct Pending {
    node: NodeId,
    record: u32,
    options: u16,
    /// Per operand: its syntax, register (decided as the body's types
    /// settle, [`Body::finish_asms`]), and input and output types.
    operands: Vec<(Operand, AsmReg, Option<T>, Option<T>)>,
    /// Per operand, a `sym` operand's static ([`AsmOperand::symbol`]).
    symbols: Vec<u32>,
    pieces: Vec<AsmPiece>,
}

impl Body<'_, '_> {
    /// `builtin # asm(..)` at `node`.
    pub(super) fn inline_asm(&mut self, node: NodeId, options: u16) -> TResult<T> {
        if self.cx.platform() == Platform::Wasm32Wasi
            && !self.cx.feature(self.file, Feature::AsmExperimentalArch)
        {
            return Err(self.error(node, EXPERIMENTAL));
        }
        // A `global_asm!` block is its module constant's initializer (its
        // expansion's only form); a `naked_asm!` block needs a naked
        // function, its body's shape checked before it is typed
        // ([`check_naked`]). Neither is an unsafe operation.
        if options & asm_option::NAKED != 0 {
            if !self.cx.out.naked.contains_key(&self.def) || self.const_depth > 0 {
                return Err(self.error(node, NAKED_CONTEXT));
            }
        } else if options & asm_option::GLOBAL == 0 {
            let constant = self.const_depth > 0
                || self.cx.k.defs[self.def as usize].kind != crate::names::DefKind::Function
                || super::callsource::fn_is_const(self.cx.k, &self.cx.out, self.def);
            if constant {
                return Err(self.error(node, CONST_CONTEXT));
            }
            if self.unsafe_depth == 0 && !self.places.unsafe_fn {
                return Err(self.error(node, UNSAFE));
            }
            self.unsafe_op(node, UNSAFE);
        }
        let text = &self.cx.k.files[self.file as usize].text;
        let shape = match shape(self.cx.platform(), self.ast, text, node) {
            Ok(shape) => shape,
            Err(Fault::At(offset, message)) => {
                return Err(TypeError::new(self.file, offset, message));
            }
            Err(Fault::Nowhere(message)) => return Err(TypeError::new(0, 0, message)),
        };
        let mut typed = Vec::with_capacity(shape.operands.len());
        let mut symbols = Vec::with_capacity(shape.operands.len());
        let (mut inputs, mut outputs) = (Vec::new(), Vec::new());
        for o in shape.operands {
            // A `sym` operand names a static by its path, a function by
            // its item's value (rustc's `SymStatic`, `SymFn`).
            let symbol = match (o.dir, o.value) {
                (AsmDir::Sym, Some(path)) => self
                    .cx
                    .reference(self.file, path, crate::names::Ns::Value)
                    .filter(|&d| static_path(self.cx.k, Some(d))),
                _ => None,
            };
            symbols.push(symbol.unwrap_or(crate::names::NONE));
            let input = match o.dir {
                AsmDir::In => Some(self.asm_input(o.value.expect("an input value"))?),
                AsmDir::Const => Some(self.expr(o.value.expect("an input value"), Expect::None)?),
                AsmDir::Sym if symbol.is_none() => {
                    Some(self.expr(o.value.expect("a symbol path"), Expect::None)?)
                }
                AsmDir::InOut | AsmDir::InLateOut if o.split => {
                    Some(self.asm_input(o.value.expect("an input value"))?)
                }
                _ => None,
            };
            let output = match o.output() {
                Some(place) => Some(self.asm_output(node, place)?),
                None => None,
            };
            // An unsplit `inout` reads and writes its place.
            let input = match (o.dir, o.split) {
                (AsmDir::InOut | AsmDir::InLateOut, false) => output,
                _ => input,
            };
            inputs.extend(input);
            outputs.extend(output);
            typed.push((o, AsmReg::Value, input, output));
        }
        let labels = typed.iter().any(|(o, ..)| o.dir == AsmDir::Label);
        if labels && !outputs.is_empty() && !self.cx.feature(self.file, Feature::AsmGotoWithOutputs)
        {
            return Err(self.error(node, LABEL_OUTPUTS));
        }
        let exits = labels.then(|| T::canon(ty::I32));
        outputs.extend(exits);
        let result = self.inf.tuple(&outputs);
        let signature = self.inf.function(0, &inputs, result, true);
        let key = crate::names::node_key(self.file, node.index());
        let record = *self.cx.out.asm_of.entry(key).or_insert_with(|| {
            self.cx.out.asms.push(AsmRecord::default());
            self.cx.out.asms.len() as u32 - 1
        });
        self.fact(node, PFact::Asm { signature, record });
        self.asms.push(Pending {
            node,
            record,
            options,
            operands: typed,
            symbols,
            pieces: shape.pieces,
        });
        let never = options & (asm_option::NORETURN | asm_option::NAKED) != 0;
        Ok(match exits {
            Some(tag) => tag,
            None => T::canon(if never { ty::NEVER } else { ty::UNIT }),
        })
    }

    /// The block of a label operand, `node`: neither its `unsafe` blocks
    /// nor its unsafe function permit unsafe operations in it, and its value
    /// is `()`. It is `!` if a statement diverges, not if its tail does
    /// (rustc's `check_expr_asm`, which expects `()` of it).
    pub(super) fn asm_label(
        &mut self,
        node: NodeId,
        stmts: ListId,
        tail: Option<NodeId>,
    ) -> TResult<T> {
        let depth = std::mem::take(&mut self.unsafe_depth);
        let unsafe_fn = std::mem::take(&mut self.places.unsafe_fn);
        let scope = self.block_scope(node);
        self.scopes.extend(scope);
        let unit = T::canon(ty::UNIT);
        let before = self.div;
        let t = self.block(stmts, tail, Expect::Has(unit));
        if scope.is_some() {
            self.scopes.pop();
        }
        self.unsafe_depth = depth;
        self.places.unsafe_fn = unsafe_fn;
        let t = t?;
        let Some(tail) = tail else { return Ok(t) };
        self.coerce(tail, t, unit)?;
        self.div = before;
        Ok(unit)
    }

    /// Input value `value` of an `in` operand or of a split `inout`'s
    /// input: a reference is the raw pointer to its referent, of its
    /// mutability, and a function item its function pointer (rustc's
    /// `check_expr_asm_operand` coerces an input so; an unsplit `inout`'s
    /// place and an output keep their types, and a wide reference is its
    /// wide pointer, which no register holds).
    fn asm_input(&mut self, value: NodeId) -> TResult<T> {
        let t = self.expr(value, Expect::None)?;
        let from = self.inf.shallow(t);
        let to = match self.view(from) {
            super::infer::View::Reference(mutable, _, referent) => self
                .inf
                .shape(super::infer::Shape::Pointer(mutable, referent)),
            super::infer::View::FnItem(_, sig, _) => sig,
            _ => return Ok(t),
        };
        self.coerce(value, from, to)?;
        Ok(to)
    }

    /// Output place `place` of block `node`: its type, the assignment
    /// recorded at it.
    fn asm_output(&mut self, node: NodeId, place: NodeId) -> TResult<T> {
        if let Err(error) = self.local_place(place) {
            return Err(match error.message == PLACE {
                true => self.error(node, PLACE),
                false => error,
            });
        }
        let t = self.expr(place, Expect::None)?;
        let def = self.local_place(place)?;
        if !self.place_calls_empty() {
            self.index_mutably(place)?;
        }
        self.fact(
            place,
            PFact::Assign {
                def,
                op: None,
                left: t,
                right: t,
            },
        );
        Ok(t)
    }

    /// Operand `i`'s register: an unknown class, a reserved register,
    /// `k0` other than as a clobber, a class's or an explicit register's
    /// target feature (not a clobber's: `out("k1") _` needs none), a
    /// register overlapping an earlier operand's (`units`), each at the
    /// operand. An explicit register overlaps any name of its unit:
    /// `xmm16` and `zmm16`, `eax` and `al`.
    fn asm_register(
        &self,
        ops: &[(Operand, AsmReg, Option<T>, Option<T>)],
        i: usize,
        units: &[Option<Units>],
        features: u8,
    ) -> TResult<(AsmReg, Option<Units>)> {
        let text = &self.cx.k.files[self.file as usize].text;
        let o = &ops[i].0;
        let syntax = o.reg.expect("a register operand");
        let platform = self.cx.platform();
        let reg = register(platform, self.ast, text, syntax).map_err(|m| self.error(o.node, m))?;
        let held = explicit_units(platform, self.ast, text, syntax);
        let clobber = matches!(o.dir, AsmDir::Out | AsmDir::LateOut) && o.output().is_none();
        // `st(0)`, `mm0` and `tmm0` are only explicit discarded
        // outputs.
        let only = |class| {
            matches!(
                class,
                RegClass::X87 | RegClass::Mmx | RegClass::Tmm | RegClass::Preg
            )
        };
        let clobber_only = match reg {
            AsmReg::Class(class) => only(class),
            AsmReg::Fixed { class, .. } => only(class) && !clobber,
            _ => false,
        };
        if clobber_only {
            return Err(self.error(o.node, CLOBBER_ONLY));
        }
        if held.is_some_and(|u| (u.class, u.unit) == (RegClass::Kreg, 0x200)) && !clobber {
            return Err(self.error(o.node, K0));
        }
        let needs = match reg {
            AsmReg::Class(RegClass::Ymm) if features & AVX == 0 => Some(NEEDS_AVX),
            AsmReg::Class(RegClass::Zmm | RegClass::Kreg) if features & AVX512F == 0 => {
                Some(NEEDS_AVX512F)
            }
            _ => match held.map_or(0, |u| u.needs & !features) {
                0 => None,
                _ if clobber => None,
                missing if missing & AVX512F != 0 => Some(NEEDS_AVX512F),
                _ => Some(NEEDS_AVX),
            },
        };
        if let Some(message) = needs {
            return Err(self.error(o.node, message));
        }
        if let Some(u) = held {
            let late = |o: &Operand| matches!(o.dir, AsmDir::LateOut | AsmDir::InLateOut);
            let clash = ops[..i].iter().zip(units).any(|((p, ..), q)| {
                q.is_some_and(|q| q.unit == u.unit && q.parts & u.parts != 0)
                    && (p.is_input() && o.is_input()
                        || p.is_output() && o.is_output()
                        || p.is_input() && o.is_output() && !late(o)
                        || o.is_input() && p.is_output() && !late(p))
            });
            if clash {
                return Err(self.error(o.node, OVERLAP));
            }
        }
        Ok((reg, held))
    }

    /// Checks the blocks of the body as its types settle, then records
    /// them (the module's last lists). The target features reference
    /// checks each operand in turn there, its register
    /// ([`Body::asm_register`]) and then its types: a later statement's
    /// type error precedes an operand's reserved register.
    pub(super) fn finish_asms(&mut self) -> TResult<()> {
        let mut pending = std::mem::take(&mut self.asms);
        let features = self.cx.asm_features(self.def);
        for p in &mut pending {
            let mut units = Vec::with_capacity(p.operands.len());
            for i in 0..p.operands.len() {
                if self.asm_value_operand(p.operands[i].0, p.operands[i].2)? {
                    units.push(None);
                    p.operands[i].1 = AsmReg::Value;
                    continue;
                }
                let (reg, explicit) = self.asm_register(&p.operands, i, &units, features)?;
                units.push(explicit);
                p.operands[i].1 = reg;
                let (o, _, input, output) = p.operands[i];
                // An explicit register holds its class's types (`in("al")
                // 1u32` is incompatible).
                let class = explicit.map_or(reg, |u| AsmReg::Class(u.class));
                let mut held = [None, None];
                for (k, (t, node)) in [(input, o.value), (output, o.output())]
                    .into_iter()
                    .enumerate()
                {
                    let (Some(t), Some(node)) = (t, node) else {
                        continue;
                    };
                    let Some(ty) = self.resolve(t) else { continue };
                    held[k] = Some((ty, self.asm_held(node, class, ty, features)?));
                }
                // A split pair agrees in its assembly type, not its type
                // (rustc's `InlineAsmType`: `u32 => i32`, `*const T =>
                // usize`; `asm-native/tied-control.rs`).
                if o.split
                    && let [Some((i, a)), Some((out, b))] = held
                    && i != out
                    && (a.word() != b.word() || matches!(a, Held::Vector(_)))
                {
                    return Err(self.error(o.node, TIED));
                }
            }
        }
        // The reference's initial profile is the standalone source core's
        // and its clients': a whole graph's crates compile without it,
        // lowering then deciding what LowIR expresses (zmij's
        // `asm!("/*{0}*/", inout(reg) p)` barriers over raw pointers).
        // The target features reference's printed views refuse none of
        // it: LowIR still does.
        let printed = self.cx.types_view || self.cx.semantics;
        if !self.cx.k.hosted && !printed {
            for p in &pending {
                self.asm_profile(p)?;
            }
        }
        for p in pending {
            let operands = p
                .operands
                .iter()
                .zip(&p.symbols)
                .map(|(&(o, reg, _, _), &symbol)| AsmOperand {
                    dir: o.dir,
                    reg,
                    symbol,
                    discarded: o.is_output() && o.output().is_none(),
                })
                .collect();
            self.cx.out.asms[p.record as usize] = AsmRecord {
                options: p.options,
                pieces: p.pieces,
                operands,
            };
        }
        Ok(())
    }

    /// Whether operand `o` (of input type `input`) is a `const`, `sym` or
    /// `label` operand, one of the first two checked as the body settles in operand order: a `const`
    /// operand's type is an integer (at the operand), a `sym` operand's
    /// path names a function (at the path; a static's has no input).
    fn asm_value_operand(&mut self, o: Operand, input: Option<T>) -> TResult<bool> {
        match o.dir {
            AsmDir::Const => {
                let ty = input.and_then(|t| self.resolve(t));
                if !ty.is_some_and(|ty| ty::as_int(ty).is_some()) {
                    return Err(self.error(o.node, CONST_TYPE));
                }
                Ok(true)
            }
            // A static's path has no value; a generic function item whose
            // arguments inference leaves open is the reference's unresolved
            // call inputs (`sym id`, probe `asm/o16`).
            AsmDir::Sym => {
                let Some(t) = input else {
                    return Ok(true);
                };
                let item = matches!(
                    self.inf.view(t, &self.cx.out.types),
                    super::infer::View::FnItem(..)
                );
                let path = o.value.expect("a symbol path");
                match self.resolve(t).map(|ty| self.cx.out.types.kind(ty)) {
                    Some(TyKind::FnItem { .. }) => Ok(true),
                    None if item => Err(self.error(path, SYM_UNRESOLVED)),
                    _ => Err(self.error(path, SYM_TARGET)),
                }
            }
            AsmDir::Label => Ok(true),
            _ => Ok(false),
        }
    }

    /// What operand type `ty` (of expression `node`) is to register
    /// `reg`, or the type error at `node`.
    fn asm_held(&self, node: NodeId, reg: AsmReg, ty: TyId, features: u8) -> TResult<Held> {
        let types = &self.cx.out.types;
        let arm = self.cx.platform() == Platform::AArch64Linux;
        let held = match types.kind(ty) {
            _ if ty == ty::BOOL || ty == ty::CHAR || ty == ty::STR => {
                return Err(self.error(node, UNSUPPORTED_TYPE));
            }
            TyKind::Prim(_) => match (ty::as_int(ty), ty::as_float(ty)) {
                (Some(int), _) if int.bits(self.cx.platform()) <= 64 => {
                    Held::Int(int.bits(self.cx.platform()))
                }
                (_, Some(f)) if arm || matches!(f.bits(), 32 | 64) => Held::Float(f.bits()),
                _ => return Err(self.error(node, UNSUPPORTED_TYPE)),
            },
            TyKind::Pointer { pointee, .. } if self.cx.thin_pointee(pointee) => Held::Pointer,
            TyKind::Function { .. } => Held::Function,
            TyKind::Adt { def, .. } => {
                let adts = &self.cx.out.records;
                let Some(&at) = adts.of_def.get(&def) else {
                    return Err(self.error(node, SIMD_REPR));
                };
                let a = adts.adts[at as usize];
                if !a.repr.simd {
                    return Err(self.error(node, SIMD_REPR));
                }
                let lanes = adts
                    .variant_fields(a.first)
                    .first()
                    .map(|f| types.kind(f.ty));
                let Some(TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                }) = lanes
                else {
                    return Err(self.error(node, UNRESOLVED));
                };
                let lane = match (ty::as_int(elem), ty::as_float(elem)) {
                    (Some(int), _) => u64::from(int.bits(self.cx.platform())),
                    (_, Some(f)) => u64::from(f.bits()),
                    _ => 64,
                };
                Held::Vector(lane * (u64::from(len_lo) | u64::from(len_hi) << 32))
            }
            _ => return Err(self.error(node, UNRESOLVED)),
        };
        let class = match reg {
            AsmReg::Class(class) => class,
            // [`Body::finish_asms`] passes an explicit register's class.
            AsmReg::Explicit { .. } | AsmReg::Fixed { .. } | AsmReg::Value => return Ok(held),
        };
        let fits = match (class, held) {
            _ if arm => arm::holds(class, held),
            (
                RegClass::Reg | RegClass::RegAbcd,
                Held::Int(16 | 32 | 64) | Held::Pointer | Held::Float(_) | Held::Function,
            ) => true,
            (RegClass::RegByte, Held::Int(8)) => true,
            (RegClass::Xmm, Held::Vector(bits)) if bits != 128 => {
                return Err(self.error(node, XMM_VECTOR));
            }
            // A pointer is the target's 64-bit integer (rustc's
            // `InlineAsmType`; `asm-native/tied-control.rs`).
            (
                RegClass::Xmm | RegClass::Ymm | RegClass::Zmm,
                Held::Int(32 | 64) | Held::Float(_) | Held::Pointer | Held::Function,
            ) => true,
            (RegClass::Xmm, Held::Vector(_)) => true,
            (RegClass::Ymm, Held::Vector(128 | 256))
            | (RegClass::Zmm, Held::Vector(128 | 256 | 512)) => true,
            (RegClass::Kreg, Held::Int(8 | 16)) => true,
            // A pointer is the 64-bit integer here too (`asm/mx/m392`).
            (RegClass::Kreg, Held::Int(32 | 64) | Held::Pointer | Held::Function)
                if features & AVX512BW == 0 =>
            {
                return Err(self.error(node, NEEDS_AVX512BW));
            }
            (RegClass::Kreg, Held::Int(32 | 64) | Held::Pointer | Held::Function) => true,
            _ => false,
        };
        match fits {
            true => Ok(held),
            false => Err(self.error(node, INCOMPATIBLE)),
        }
    }

    /// Whether `ty` is a 16-, 32- or 64-bit integer, a raw pointer or a
    /// function pointer (`fnptr`).
    fn general_scalar(&self, ty: TyId) -> bool {
        matches!(
            self.cx.out.types.kind(ty),
            TyKind::Pointer { .. } | TyKind::Function { .. }
        ) || matches!(
            ty::as_int(ty).map(|i| i.bits(self.cx.platform())),
            Some(16 | 32 | 64)
        )
    }

    /// The reference's initial assembly profile of block `p`: at the
    /// body's root block in a source core, at the block in its clients
    /// (`pos_*`).
    fn asm_profile(&mut self, p: &Pending) -> TResult<()> {
        let root = if self.cx.source_core() {
            self.root
        } else {
            p.node
        };
        let cover = self.cx.source_copy_cover();
        for &(o, reg, input, output) in &p.operands {
            if reg == AsmReg::Value {
                continue;
            }
            // An output: discarded in a client (a source core's is a
            // clobber), or in `reg` or `reg_abcd` other than a 16-, 32-
            // or 64-bit integer or a raw pointer (target features's
            // `tied-control`, `register-control`; a float is refused).
            let clobber = matches!(o.dir, AsmDir::Out | AsmDir::LateOut) && o.output().is_none();
            if o.is_output() {
                let general = output
                    .and_then(|t| self.resolve(t))
                    .map(|ty| self.general_scalar(ty));
                let float = output.and_then(|t| self.resolve(t)).is_some_and(|ty| {
                    ty::as_float(ty).is_some_and(|f| matches!(f.bits(), 32 | 64))
                });
                let refused = match reg {
                    _ if o.output().is_none() => !self.cx.source_core(),
                    AsmReg::Class(RegClass::Reg | RegClass::RegAbcd) => {
                        general == Some(false) && !float
                    }
                    _ => false,
                };
                if refused {
                    return Err(self.error(root, P_OUTPUT));
                }
            }
            // An explicit vector register is `xmm0`..`xmm15` (a value
            // or a clobber); a mask or clobber-only register a clobber
            // (`pw/w20`-`w27`).
            if let AsmReg::Fixed { class, number } = reg {
                let lowered = match class {
                    RegClass::Xmm => number < 16,
                    RegClass::Ymm | RegClass::Zmm => false,
                    RegClass::Vreg => true,
                    _ => clobber,
                };
                if !lowered {
                    return Err(self.error(root, P_FIXED));
                }
            }
            for t in [input, output].into_iter().flatten() {
                let Some(ty) = self.resolve(t) else { continue };
                let types = &self.cx.out.types;
                let copy = match &cover {
                    Some(cover) => self.cx.out.records.source_copy(types, ty, cover),
                    None => self.cx.out.records.is_copy(types, ty),
                };
                if !copy {
                    return Err(self.error(root, COPY));
                }
                let general = self.general_scalar(ty);
                // A vector register holds a 128-bit vector, or a 32- or
                // 64-bit integer, float or raw pointer.
                let float = ty::as_float(ty).is_some_and(|f| matches!(f.bits(), 32 | 64));
                let vector = matches!(types.kind(ty), TyKind::Adt { .. });
                // A general register holds any of its class's types (a
                // float as its bits; `pw/w1`-`w12`, `mx/m5`).
                match reg {
                    AsmReg::Class(RegClass::Reg | RegClass::RegAbcd) if !(general || float) => {
                        return Err(self.error(root, P_REG));
                    }
                    AsmReg::Class(RegClass::Xmm)
                    | AsmReg::Fixed {
                        class: RegClass::Xmm,
                        ..
                    } if !(vector || general || float) => {
                        return Err(self.error(root, P_XMM));
                    }
                    _ => {}
                }
            }
        }
        if self.cx.platform() == Platform::X86_64Linux && other_comment(&p.pieces) {
            return Err(self.error(root, P_COMMENT));
        }
        Ok(())
    }
}

/// Whether template `pieces` hold a `/*` or `//` outside `#` comments
/// and double-quoted strings, scanned by line (the reference's profile):
/// a quote continues past a line end, a backslash escapes in it, and a
/// placeholder separates two slashes.
fn other_comment(pieces: &[AsmPiece]) -> bool {
    let (mut quote, mut escape, mut comment, mut slash) = (false, false, false, false);
    for piece in pieces {
        let AsmPiece::Text(text) = piece else {
            slash = false;
            continue;
        };
        for b in text.bytes() {
            match b {
                b'\n' => (comment, slash) = (false, false),
                _ if comment => {}
                _ if quote && escape => escape = false,
                b'\\' if quote => escape = true,
                b'"' if quote => quote = false,
                _ if quote => {}
                b'/' | b'*' if slash => return true,
                b'/' => slash = true,
                b'"' => (quote, slash) = (true, false),
                b'#' => (comment, slash) = (true, false),
                _ => slash = false,
            }
        }
    }
    false
}

/// The vector register classes a function's enabled target features
/// open ([`crate::isa::features`], implications included): `avx`,
/// `avx512f` and `avx512bw`.
const AVX: u8 = 1;
const AVX512F: u8 = 2;
const AVX512BW: u8 = 4;

impl super::Cx<'_> {
    pub(super) fn platform(&self) -> Platform {
        self.expansion.config.platform
    }

    /// The vector target features function `def` enables.
    fn asm_features(&self, def: u32) -> u8 {
        let Some(f) = self.out.fn_features.get(&def) else {
            return 0;
        };
        let table = crate::isa::features::Table::of(self.platform());
        [("avx", AVX), ("avx512f", AVX512F), ("avx512bw", AVX512BW)]
            .iter()
            .filter(|(name, _)| table.has(f.set, name))
            .fold(0, |bits, (_, bit)| bits | bit)
    }

    /// Whether a raw pointer to `pointee` is thin.
    fn thin_pointee(&self, pointee: TyId) -> bool {
        !matches!(
            self.out.types.kind(pointee),
            TyKind::Slice(_) | TyKind::Dynamic { .. }
        ) && pointee != ty::STR
    }
}
