//! General instructions, by name: their operands, and the word with all
//! variable fields zero. A name can have several rows.

use super::Extension;

/// One operand, with the lowest bit of its field.
#[derive(Clone, Copy)]
pub(super) enum Arg {
    /// A `w` register.
    W(u32),
    /// An `x` register.
    X(u32),
    /// An `x` register or `sp`.
    P(u32),
    /// One of `x0`, `x2` and so on to `x22`, the first of eight registers.
    Eight(u32),
    /// Registers that are all `w` or all `x`, where `x` sets bit 31.
    R(u32),
    /// The same, where `x` sets bits 31 and 22.
    N(u32),
    /// The same, where `x` sets bit 30: a value in memory.
    M(u32),
    /// `, lsl #1` or another shift of the operand before it, if there is one.
    Shift,
    /// An unsigned or a signed constant of so many bits.
    U(u32, u32),
    I(u32, u32),
    /// A bit number of the registers.
    Bit(u32),
    /// Six bits that count sixteen bytes.
    Granules(u32),
    /// `[x0]`.
    Base,
    /// `[x0, #-1]`, with nine bits for the offset.
    Near,
    /// `[x0, #8]` and `[x0, #8]!`, with ten bits that count eight bytes.
    Signed,
    /// `[x0, #16]`, with nine bits that count sixteen bytes.
    Tagged,
    /// The same, or `[x0, #16]!` or `[x0], #16`.
    TaggedStore,
    /// `[x0, #-4]!` and `[x0], #4`, for the size of what is stored when it
    /// is in `w` registers. It is twice that for `x` registers.
    Before(i64),
    After(i64),
    /// `[x0]!` and `x0!`.
    Through(u32),
    Up(u32),
    /// A name that says which of several operations a hint is for.
    Word(&'static str),
}

pub(super) struct Row {
    pub name: &'static str,
    pub bits: u32,
    pub args: &'static [Arg],
    pub needs: Extension,
}

const fn row(name: &'static str, bits: u32, args: &'static [Arg]) -> Row {
    needs(Extension::NONE, name, bits, args)
}

const fn needs(needs: Extension, name: &'static str, bits: u32, args: &'static [Arg]) -> Row {
    Row {
        name,
        bits,
        args,
        needs,
    }
}

use Arg::*;

const CSSC: Extension = Extension::CSSC;
const FLAGM: Extension = Extension::FLAGM;
const GCS: Extension = Extension::GCS;
const LOR: Extension = Extension::LOR;
const LS64: Extension = Extension::LS64;
const LSE128: Extension = Extension::LSE128;
const MTE: Extension = Extension::MEMTAG;
const PAC: Extension = Extension::PAUTH;
const RCPC: Extension = Extension::RCPC;
const RCPC2: Extension = Extension::RCPC2;
const RCPC3: Extension = Extension::RCPC3;
const WFXT: Extension = Extension::WFXT;

/// Sorted by name.
pub(super) const ROWS: &[Row] = &[
    needs(CSSC, "abs", 0x5ac02000, &[R(0), R(5)]),
    needs(
        MTE,
        "addg",
        0x91800000,
        &[P(0), P(5), Granules(16), U(4, 10)],
    ),
    needs(PAC, "autda", 0xdac11800, &[X(0), P(5)]),
    needs(PAC, "autdb", 0xdac11c00, &[X(0), P(5)]),
    needs(PAC, "autdza", 0xdac13be0, &[X(0)]),
    needs(PAC, "autdzb", 0xdac13fe0, &[X(0)]),
    needs(PAC, "autia", 0xdac11000, &[X(0), P(5)]),
    row("autia1716", 0xd503219f, &[]),
    row("autiasp", 0xd50323bf, &[]),
    row("autiaz", 0xd503239f, &[]),
    needs(PAC, "autib", 0xdac11400, &[X(0), P(5)]),
    row("autib1716", 0xd50321df, &[]),
    row("autibsp", 0xd50323ff, &[]),
    row("autibz", 0xd50323df, &[]),
    needs(PAC, "autiza", 0xdac133e0, &[X(0)]),
    needs(PAC, "autizb", 0xdac137e0, &[X(0)]),
    needs(FLAGM, "axflag", 0xd500405f, &[]),
    needs(PAC, "blraa", 0xd73f0800, &[X(5), P(0)]),
    needs(PAC, "blraaz", 0xd63f081f, &[X(5)]),
    needs(PAC, "blrab", 0xd73f0c00, &[X(5), P(0)]),
    needs(PAC, "blrabz", 0xd63f0c1f, &[X(5)]),
    needs(PAC, "braa", 0xd71f0800, &[X(5), P(0)]),
    needs(PAC, "braaz", 0xd61f081f, &[X(5)]),
    needs(PAC, "brab", 0xd71f0c00, &[X(5), P(0)]),
    needs(PAC, "brabz", 0xd61f0c1f, &[X(5)]),
    needs(FLAGM, "cfinv", 0xd500401f, &[]),
    row("chkfeat", 0xd503251f, &[Word("x16")]),
    row("clrbhb", 0xd50322df, &[]),
    needs(MTE, "cmpp", 0xbac0001f, &[P(5), P(16)]),
    needs(CSSC, "cnt", 0x5ac01c00, &[R(0), R(5)]),
    row("csdb", 0xd503229f, &[]),
    needs(CSSC, "ctz", 0x5ac01800, &[R(0), R(5)]),
    row("dcps1", 0xd4a00001, &[]),
    row("dcps1", 0xd4a00001, &[U(16, 5)]),
    row("dcps2", 0xd4a00002, &[]),
    row("dcps2", 0xd4a00002, &[U(16, 5)]),
    row("dcps3", 0xd4a00003, &[]),
    row("dcps3", 0xd4a00003, &[U(16, 5)]),
    row("dgh", 0xd50320df, &[]),
    row("drps", 0xd6bf03e0, &[]),
    needs(PAC, "eretaa", 0xd69f0bff, &[]),
    needs(PAC, "eretab", 0xd69f0fff, &[]),
    row("esb", 0xd503221f, &[]),
    row("extr", 0x13800000, &[N(0), N(5), N(16), Bit(10)]),
    row("gcsb", 0xd503227f, &[Word("dsync")]),
    needs(GCS, "gcspopm", 0xd52b773f, &[]),
    needs(GCS, "gcspopm", 0xd52b7720, &[X(0)]),
    needs(GCS, "gcspushm", 0xd50b7700, &[X(0)]),
    needs(GCS, "gcsss1", 0xd50b7740, &[X(0)]),
    needs(GCS, "gcsss2", 0xd52b7760, &[X(0)]),
    needs(GCS, "gcsstr", 0xd91f0c00, &[X(0), Base]),
    needs(MTE, "gmi", 0x9ac01400, &[X(0), P(5), X(16)]),
    row("hlt", 0xd4400000, &[U(16, 5)]),
    needs(MTE, "irg", 0x9adf1000, &[P(0), P(5)]),
    needs(MTE, "irg", 0x9ac01000, &[P(0), P(5), X(16)]),
    needs(LS64, "ld64b", 0xf83fd000, &[Eight(0), Base]),
    needs(RCPC, "ldapr", 0xb8bfc000, &[M(0), Base]),
    needs(RCPC3, "ldapr", 0x99c00800, &[M(0), After(4)]),
    needs(RCPC, "ldaprb", 0x38bfc000, &[W(0), Base]),
    needs(RCPC, "ldaprh", 0x78bfc000, &[W(0), Base]),
    needs(RCPC2, "ldapur", 0x99400000, &[M(0), Near]),
    needs(RCPC2, "ldapurb", 0x19400000, &[W(0), Near]),
    needs(RCPC2, "ldapurh", 0x59400000, &[W(0), Near]),
    needs(RCPC2, "ldapursb", 0x19c00000, &[W(0), Near]),
    needs(RCPC2, "ldapursb", 0x19800000, &[X(0), Near]),
    needs(RCPC2, "ldapursh", 0x59c00000, &[W(0), Near]),
    needs(RCPC2, "ldapursh", 0x59800000, &[X(0), Near]),
    needs(RCPC2, "ldapursw", 0x99800000, &[X(0), Near]),
    row("ldar", 0x88dffc00, &[M(0), Base]),
    row("ldarb", 0x08dffc00, &[W(0), Base]),
    row("ldarh", 0x48dffc00, &[W(0), Base]),
    needs(LSE128, "ldclrp", 0x19201000, &[X(0), X(16), Base]),
    needs(LSE128, "ldclrpa", 0x19a01000, &[X(0), X(16), Base]),
    needs(LSE128, "ldclrpal", 0x19e01000, &[X(0), X(16), Base]),
    needs(LSE128, "ldclrpl", 0x19601000, &[X(0), X(16), Base]),
    needs(MTE, "ldg", 0xd9600000, &[X(0), Tagged]),
    needs(MTE, "ldgm", 0xd9e00000, &[X(0), Base]),
    needs(RCPC3, "ldiapp", 0x99401800, &[M(0), M(16), Base]),
    needs(RCPC3, "ldiapp", 0x99400800, &[M(0), M(16), After(8)]),
    needs(LOR, "ldlar", 0x88df7c00, &[M(0), Base]),
    needs(LOR, "ldlarb", 0x08df7c00, &[W(0), Base]),
    needs(LOR, "ldlarh", 0x48df7c00, &[W(0), Base]),
    needs(PAC, "ldraa", 0xf8200400, &[X(0), Signed]),
    needs(PAC, "ldrab", 0xf8a00400, &[X(0), Signed]),
    needs(LSE128, "ldsetp", 0x19203000, &[X(0), X(16), Base]),
    needs(LSE128, "ldsetpa", 0x19a03000, &[X(0), X(16), Base]),
    needs(LSE128, "ldsetpal", 0x19e03000, &[X(0), X(16), Base]),
    needs(LSE128, "ldsetpl", 0x19603000, &[X(0), X(16), Base]),
    row("ldtrsb", 0x38c00800, &[W(0), Near]),
    row("ldtrsb", 0x38800800, &[X(0), Near]),
    row("ldtrsh", 0x78c00800, &[W(0), Near]),
    row("ldtrsh", 0x78800800, &[X(0), Near]),
    row("ldtrsw", 0xb8800800, &[X(0), Near]),
    row("mvn", 0x2a2003e0, &[R(0), R(16), Shift]),
    needs(PAC, "pacda", 0xdac10800, &[X(0), P(5)]),
    needs(PAC, "pacdb", 0xdac10c00, &[X(0), P(5)]),
    needs(PAC, "pacdza", 0xdac12be0, &[X(0)]),
    needs(PAC, "pacdzb", 0xdac12fe0, &[X(0)]),
    needs(PAC, "pacga", 0x9ac03000, &[X(0), X(5), P(16)]),
    needs(PAC, "pacia", 0xdac10000, &[X(0), P(5)]),
    row("pacia1716", 0xd503211f, &[]),
    row("paciasp", 0xd503233f, &[]),
    row("paciaz", 0xd503231f, &[]),
    needs(PAC, "pacib", 0xdac10400, &[X(0), P(5)]),
    row("pacib1716", 0xd503215f, &[]),
    row("pacibsp", 0xd503237f, &[]),
    row("pacibz", 0xd503235f, &[]),
    needs(PAC, "paciza", 0xdac123e0, &[X(0)]),
    needs(PAC, "pacizb", 0xdac127e0, &[X(0)]),
    row("psb", 0xd503223f, &[Word("csync")]),
    row("pssbb", 0xd503349f, &[]),
    needs(PAC, "retaa", 0xd65f0bff, &[]),
    needs(PAC, "retab", 0xd65f0fff, &[]),
    row("rev64", 0xdac00c00, &[X(0), X(5)]),
    needs(FLAGM, "rmif", 0xba000400, &[X(5), U(6, 15), U(4, 0)]),
    needs(Extension::SB, "sb", 0xd50330ff, &[]),
    row("sdiv", 0x1ac00c00, &[R(0), R(5), R(16)]),
    needs(FLAGM, "setf16", 0x3a00480d, &[W(5)]),
    needs(FLAGM, "setf8", 0x3a00080d, &[W(5)]),
    row("smaddl", 0x9b200000, &[X(0), W(5), W(16), X(10)]),
    needs(CSSC, "smax", 0x1ac06000, &[R(0), R(5), R(16)]),
    needs(CSSC, "smax", 0x11c00000, &[R(0), R(5), I(8, 10)]),
    needs(CSSC, "smin", 0x1ac06800, &[R(0), R(5), R(16)]),
    needs(CSSC, "smin", 0x11c80000, &[R(0), R(5), I(8, 10)]),
    row("smnegl", 0x9b20fc00, &[X(0), W(5), W(16)]),
    row("smsubl", 0x9b208000, &[X(0), W(5), W(16), X(10)]),
    row("smulh", 0x9b407c00, &[X(0), X(5), X(16)]),
    row("smull", 0x9b207c00, &[X(0), W(5), W(16)]),
    row("ssbb", 0xd503309f, &[]),
    needs(MTE, "st2g", 0xd9a00000, &[P(0), TaggedStore]),
    needs(LS64, "st64b", 0xf83f9000, &[Eight(0), Base]),
    needs(LS64, "st64bv", 0xf820b000, &[X(16), Eight(0), Base]),
    needs(LS64, "st64bv0", 0xf820a000, &[X(16), Eight(0), Base]),
    needs(MTE, "stg", 0xd9200000, &[P(0), TaggedStore]),
    needs(MTE, "stgm", 0xd9a00000, &[X(0), Base]),
    needs(RCPC3, "stilp", 0x99001800, &[M(0), M(16), Base]),
    needs(RCPC3, "stilp", 0x99000800, &[M(0), M(16), Before(8)]),
    needs(LOR, "stllr", 0x889f7c00, &[M(0), Base]),
    needs(LOR, "stllrb", 0x089f7c00, &[W(0), Base]),
    needs(LOR, "stllrh", 0x489f7c00, &[W(0), Base]),
    row("stlr", 0x889ffc00, &[M(0), Base]),
    needs(RCPC3, "stlr", 0x99800800, &[M(0), Before(4)]),
    row("stlrb", 0x089ffc00, &[W(0), Base]),
    row("stlrh", 0x489ffc00, &[W(0), Base]),
    needs(RCPC2, "stlur", 0x99000000, &[M(0), Near]),
    needs(RCPC2, "stlurb", 0x19000000, &[W(0), Near]),
    needs(RCPC2, "stlurh", 0x59000000, &[W(0), Near]),
    needs(MTE, "stz2g", 0xd9e00000, &[P(0), TaggedStore]),
    needs(MTE, "stzg", 0xd9600000, &[P(0), TaggedStore]),
    needs(MTE, "stzgm", 0xd9200000, &[X(0), Base]),
    needs(
        MTE,
        "subg",
        0xd1800000,
        &[P(0), P(5), Granules(16), U(4, 10)],
    ),
    needs(MTE, "subp", 0x9ac00000, &[X(0), P(5), P(16)]),
    needs(MTE, "subps", 0xbac00000, &[X(0), P(5), P(16)]),
    needs(LSE128, "swpp", 0x19208000, &[X(0), X(16), Base]),
    needs(LSE128, "swppa", 0x19a08000, &[X(0), X(16), Base]),
    needs(LSE128, "swppal", 0x19e08000, &[X(0), X(16), Base]),
    needs(LSE128, "swppl", 0x19608000, &[X(0), X(16), Base]),
    row("sxtb", 0x13001c00, &[N(0), W(5)]),
    row("sxtb", 0x93401c00, &[X(0), X(5)]),
    row("sxth", 0x13003c00, &[N(0), W(5)]),
    row("sxth", 0x93403c00, &[X(0), X(5)]),
    row("sxtw", 0x93407c00, &[X(0), W(5)]),
    row("sxtw", 0x93407c00, &[X(0), X(5)]),
    row("tsb", 0xd503225f, &[Word("csync")]),
    row("udf", 0x00000000, &[U(16, 0)]),
    row("udiv", 0x1ac00800, &[R(0), R(5), R(16)]),
    row("umaddl", 0x9ba00000, &[X(0), W(5), W(16), X(10)]),
    needs(CSSC, "umax", 0x1ac06400, &[R(0), R(5), R(16)]),
    needs(CSSC, "umax", 0x11c40000, &[R(0), R(5), U(8, 10)]),
    needs(CSSC, "umin", 0x1ac06c00, &[R(0), R(5), R(16)]),
    needs(CSSC, "umin", 0x11cc0000, &[R(0), R(5), U(8, 10)]),
    row("umnegl", 0x9ba0fc00, &[X(0), W(5), W(16)]),
    row("umsubl", 0x9ba08000, &[X(0), W(5), W(16), X(10)]),
    row("umulh", 0x9bc07c00, &[X(0), X(5), X(16)]),
    row("umull", 0x9ba07c00, &[X(0), W(5), W(16)]),
    row("uxtb", 0x53001c00, &[W(0), W(5)]),
    row("uxtb", 0x53001c00, &[X(0), W(5)]),
    row("uxth", 0x53003c00, &[W(0), W(5)]),
    row("uxth", 0x53003c00, &[X(0), W(5)]),
    row("uxtw", 0xd3407c00, &[X(0), W(5)]),
    row("uxtw", 0xd3407c00, &[X(0), X(5)]),
    needs(WFXT, "wfet", 0xd5031000, &[X(0)]),
    needs(WFXT, "wfit", 0xd5031020, &[X(0)]),
    needs(FLAGM, "xaflag", 0xd500403f, &[]),
    needs(PAC, "xpacd", 0xdac147e0, &[X(0)]),
    needs(PAC, "xpaci", 0xdac143e0, &[X(0)]),
    row("xpaclri", 0xd50320ff, &[]),
];
