//! The LLVM intrinsics that stdarch's Arm modules declare, as assembly.
//!
//! A row of [`ROWS`] is an intrinsic's name without `llvm.` and, unless it
//! needs a row of its own, without the types that LLVM adds
//! (`aarch64.neon.shadd` for `llvm.aarch64.neon.shadd.v8i8`), and its
//! instructions, whose operands are:
//!
//! - `$N` parameter `N`, `$o` the result, `$oN` the result in the register
//!   that parameter `N` starts in, `$o:F` field `F` of the result;
//! - `$[0-1]` the vectors of parameters 0 and 1 in consecutive registers,
//!   `$[o*2]` those of a result, `$[o0-1]` those of a result that starts as
//!   parameters 0 and 1;
//! - `$#N` constant parameter `N`.
//!
//! A register is named by its value's type, as `v0.4s` or `s0`. A letter
//! before the value names it otherwise: `b` to `q` a scalar, `v` the whole
//! register, `e` its elements (`v0.s`), `w` and `x` a general register, and
//! `g` one of the value's width where there is one.

/// A value an instruction names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
    Parameter(u8),
    /// The result or a field of it, in the register of parameter `from`.
    Result {
        from: Option<u8>,
        field: Option<u8>,
    },
}

/// A part of a row's instructions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Text(&'static str),
    Constant(u8),
    /// A value by view letter (0 for its type's own name).
    Register(Value, u8),
    /// `count` vectors from `value` on.
    List {
        value: Value,
        count: u8,
        elements: bool,
    },
}

/// A constant parameter that is not a constant at the call.
pub const CONSTANT: &str = "LLVM intrinsic immediate operand requires a constant";
/// A declaration whose parameters or result the instructions cannot take.
pub const SIGNATURE: &str = "LLVM intrinsic declaration differs from its actual signature";

/// The names' rows, sorted.
pub const ROWS: &[(&str, &str)] = &[
    ("aarch64.addg", "addg $xo, $x0, #0, #$#1"),
    ("aarch64.crc32b", "crc32b $wo, $w0, $w1"),
    ("aarch64.crc32cb", "crc32cb $wo, $w0, $w1"),
    ("aarch64.crc32ch", "crc32ch $wo, $w0, $w1"),
    ("aarch64.crc32cw", "crc32cw $wo, $w0, $w1"),
    ("aarch64.crc32cx", "crc32cx $wo, $w0, $x1"),
    ("aarch64.crc32h", "crc32h $wo, $w0, $w1"),
    ("aarch64.crc32w", "crc32w $wo, $w0, $w1"),
    ("aarch64.crc32x", "crc32x $wo, $w0, $x1"),
    ("aarch64.crypto.aesd", "aesd $o0, $1"),
    ("aarch64.crypto.aese", "aese $o0, $1"),
    ("aarch64.crypto.aesimc", "aesimc $o, $0"),
    ("aarch64.crypto.aesmc", "aesmc $o, $0"),
    (
        "aarch64.crypto.bcaxs",
        "bcax $vo.16b, $v0.16b, $v1.16b, $v2.16b",
    ),
    (
        "aarch64.crypto.bcaxu",
        "bcax $vo.16b, $v0.16b, $v1.16b, $v2.16b",
    ),
    (
        "aarch64.crypto.eor3s",
        "eor3 $vo.16b, $v0.16b, $v1.16b, $v2.16b",
    ),
    (
        "aarch64.crypto.eor3u",
        "eor3 $vo.16b, $v0.16b, $v1.16b, $v2.16b",
    ),
    ("aarch64.crypto.rax1", "rax1 $o, $0, $1"),
    ("aarch64.crypto.sha1c", "sha1c $qo0, $s1, $2"),
    ("aarch64.crypto.sha1h", "sha1h $o, $0"),
    ("aarch64.crypto.sha1m", "sha1m $qo0, $s1, $2"),
    ("aarch64.crypto.sha1p", "sha1p $qo0, $s1, $2"),
    ("aarch64.crypto.sha1su0", "sha1su0 $o0, $1, $2"),
    ("aarch64.crypto.sha1su1", "sha1su1 $o0, $1"),
    ("aarch64.crypto.sha256h", "sha256h $qo0, $q1, $2"),
    ("aarch64.crypto.sha256h2", "sha256h2 $qo0, $q1, $2"),
    ("aarch64.crypto.sha256su0", "sha256su0 $o0, $1"),
    ("aarch64.crypto.sha256su1", "sha256su1 $o0, $1, $2"),
    ("aarch64.crypto.sha512h", "sha512h $qo0, $q1, $2"),
    ("aarch64.crypto.sha512h2", "sha512h2 $qo0, $q1, $2"),
    ("aarch64.crypto.sha512su0", "sha512su0 $o0, $1"),
    ("aarch64.crypto.sha512su1", "sha512su1 $o0, $1, $2"),
    ("aarch64.crypto.sm3partw1", "sm3partw1 $o0, $1, $2"),
    ("aarch64.crypto.sm3partw2", "sm3partw2 $o0, $1, $2"),
    ("aarch64.crypto.sm3ss1", "sm3ss1 $o, $0, $1, $2"),
    ("aarch64.crypto.sm3tt1a", "sm3tt1a $o0, $1, $e2[$#3]"),
    ("aarch64.crypto.sm3tt1b", "sm3tt1b $o0, $1, $e2[$#3]"),
    ("aarch64.crypto.sm3tt2a", "sm3tt2a $o0, $1, $e2[$#3]"),
    ("aarch64.crypto.sm3tt2b", "sm3tt2b $o0, $1, $e2[$#3]"),
    ("aarch64.crypto.sm4e", "sm4e $o0, $1"),
    ("aarch64.crypto.sm4ekey", "sm4ekey $o, $0, $1"),
    ("aarch64.crypto.xar", "xar $o, $0, $1, #$#2"),
    ("aarch64.dmb", "dmb #$#0"),
    ("aarch64.dsb", "dsb #$#0"),
    ("aarch64.fjcvtzs", "fjcvtzs $wo, $0"),
    ("aarch64.frint32x", "frint32x $o, $0"),
    ("aarch64.frint32z", "frint32z $o, $0"),
    ("aarch64.frint64x", "frint64x $o, $0"),
    ("aarch64.frint64z", "frint64z $o, $0"),
    ("aarch64.gmi", "gmi $xo, $x0, $x1"),
    ("aarch64.hint", "hint #$#0"),
    ("aarch64.irg", "irg $xo, $x0, $x1"),
    ("aarch64.isb", "isb #$#0"),
    ("aarch64.ldg", "ldg $xo0, [$x1]"),
    ("aarch64.neon.abs", "abs $o, $0"),
    ("aarch64.neon.addp", "addp $o, $0, $1"),
    ("aarch64.neon.cls", "cls $o, $0"),
    ("aarch64.neon.fabd", "fabd $o, $0, $1"),
    ("aarch64.neon.facge", "facge $o, $0, $1"),
    ("aarch64.neon.facge.i32.f16", "facge $ho, $0, $1"),
    ("aarch64.neon.facgt", "facgt $o, $0, $1"),
    ("aarch64.neon.facgt.i32.f16", "facgt $ho, $0, $1"),
    ("aarch64.neon.faddp", "faddp $o, $0, $1"),
    ("aarch64.neon.faddv", "faddp $o, $0"),
    (
        "aarch64.neon.faddv.f32.v4f32",
        "faddp $vo.4s, $0, $0\nfaddp $o, $vo.2s",
    ),
    ("aarch64.neon.famax", "famax $o, $0, $1"),
    ("aarch64.neon.famin", "famin $o, $0, $1"),
    ("aarch64.neon.fcvtas", "fcvtas $go, $0"),
    ("aarch64.neon.fcvtau", "fcvtau $go, $0"),
    ("aarch64.neon.fcvtms", "fcvtms $go, $0"),
    ("aarch64.neon.fcvtmu", "fcvtmu $go, $0"),
    ("aarch64.neon.fcvtns", "fcvtns $go, $0"),
    ("aarch64.neon.fcvtnu", "fcvtnu $go, $0"),
    ("aarch64.neon.fcvtps", "fcvtps $go, $0"),
    ("aarch64.neon.fcvtpu", "fcvtpu $go, $0"),
    ("aarch64.neon.fcvtxn", "fcvtxn $o, $0"),
    ("aarch64.neon.fmax", "fmax $o, $0, $1"),
    ("aarch64.neon.fmaxnm", "fmaxnm $o, $0, $1"),
    ("aarch64.neon.fmaxnmp", "fmaxnmp $o, $0, $1"),
    ("aarch64.neon.fmaxnmv", "fmaxnmv $o, $0"),
    ("aarch64.neon.fmaxnmv.f32.v2f32", "fmaxnmp $o, $0"),
    ("aarch64.neon.fmaxnmv.f64.v2f64", "fmaxnmp $o, $0"),
    ("aarch64.neon.fmaxp", "fmaxp $o, $0, $1"),
    ("aarch64.neon.fmaxv", "fmaxv $o, $0"),
    ("aarch64.neon.fmaxv.f32.v2f32", "fmaxp $o, $0"),
    ("aarch64.neon.fmaxv.f64.v2f64", "fmaxp $o, $0"),
    ("aarch64.neon.fmin", "fmin $o, $0, $1"),
    ("aarch64.neon.fminnm", "fminnm $o, $0, $1"),
    ("aarch64.neon.fminnmp", "fminnmp $o, $0, $1"),
    ("aarch64.neon.fminnmv", "fminnmv $o, $0"),
    ("aarch64.neon.fminnmv.f32.v2f32", "fminnmp $o, $0"),
    ("aarch64.neon.fminnmv.f64.v2f64", "fminnmp $o, $0"),
    ("aarch64.neon.fminp", "fminp $o, $0, $1"),
    ("aarch64.neon.fminv", "fminv $o, $0"),
    ("aarch64.neon.fminv.f32.v2f32", "fminp $o, $0"),
    ("aarch64.neon.fminv.f64.v2f64", "fminp $o, $0"),
    (
        "aarch64.neon.fmlal.v2f32.v4f16",
        "fmlal $o0, $v1.2h, $v2.2h",
    ),
    (
        "aarch64.neon.fmlal.v4f32.v8f16",
        "fmlal $o0, $v1.4h, $v2.4h",
    ),
    (
        "aarch64.neon.fmlal2.v2f32.v4f16",
        "fmlal2 $o0, $v1.2h, $v2.2h",
    ),
    (
        "aarch64.neon.fmlal2.v4f32.v8f16",
        "fmlal2 $o0, $v1.4h, $v2.4h",
    ),
    (
        "aarch64.neon.fmlsl.v2f32.v4f16",
        "fmlsl $o0, $v1.2h, $v2.2h",
    ),
    (
        "aarch64.neon.fmlsl.v4f32.v8f16",
        "fmlsl $o0, $v1.4h, $v2.4h",
    ),
    (
        "aarch64.neon.fmlsl2.v2f32.v4f16",
        "fmlsl2 $o0, $v1.2h, $v2.2h",
    ),
    (
        "aarch64.neon.fmlsl2.v4f32.v8f16",
        "fmlsl2 $o0, $v1.4h, $v2.4h",
    ),
    ("aarch64.neon.fmulx", "fmulx $o, $0, $1"),
    ("aarch64.neon.fp8.fscale", "fscale $o, $0, $1"),
    ("aarch64.neon.frecpe", "frecpe $o, $0"),
    ("aarch64.neon.frecps", "frecps $o, $0, $1"),
    ("aarch64.neon.frecpx", "frecpx $o, $0"),
    ("aarch64.neon.frint32x", "frint32x $o, $0"),
    ("aarch64.neon.frint32z", "frint32z $o, $0"),
    ("aarch64.neon.frint64x", "frint64x $o, $0"),
    ("aarch64.neon.frint64z", "frint64z $o, $0"),
    ("aarch64.neon.frsqrte", "frsqrte $o, $0"),
    ("aarch64.neon.frsqrts", "frsqrts $o, $0, $1"),
    ("aarch64.neon.ld2", "ld2 $[o*2], [$x0]"),
    ("aarch64.neon.ld2.v1i64.p0", "ld1 $[o*2], [$x0]"),
    ("aarch64.neon.ld2lane", "ld2 $e[o0-1][$#2], [$x3]"),
    ("aarch64.neon.ld2r", "ld2r $[o*2], [$x0]"),
    ("aarch64.neon.ld3lane", "ld3 $e[o0-2][$#3], [$x4]"),
    ("aarch64.neon.ld3r", "ld3r $[o*3], [$x0]"),
    ("aarch64.neon.ld4lane", "ld4 $e[o0-3][$#4], [$x5]"),
    ("aarch64.neon.ld4r", "ld4r $[o*4], [$x0]"),
    ("aarch64.neon.pmul", "pmul $o, $0, $1"),
    ("aarch64.neon.pmull", "pmull $o, $0, $1"),
    ("aarch64.neon.pmull64", "pmull $vo.1q, $v0.1d, $v1.1d"),
    ("aarch64.neon.raddhn", "raddhn $o, $0, $1"),
    ("aarch64.neon.rshrn", "rshrn $o, $0, #$#1"),
    ("aarch64.neon.rsubhn", "rsubhn $o, $0, $1"),
    ("aarch64.neon.sabd", "sabd $o, $0, $1"),
    ("aarch64.neon.saddlp", "saddlp $o, $0"),
    ("aarch64.neon.saddlp.v1i64.v2i32", "saddlp $vo.1d, $0"),
    ("aarch64.neon.saddlv", "saddlv $o, $0"),
    (
        "aarch64.neon.saddlv.i32.v16i8",
        "saddlv $ho, $0\nsshll $vo.4s, $vo.4h, #0",
    ),
    (
        "aarch64.neon.saddlv.i32.v8i8",
        "saddlv $ho, $0\nsshll $vo.4s, $vo.4h, #0",
    ),
    ("aarch64.neon.saddlv.i64.v2i32", "saddlp $vo.1d, $0"),
    ("aarch64.neon.scalar.sqxtn", "sqxtn $o, $0"),
    ("aarch64.neon.scalar.sqxtun", "sqxtun $o, $0"),
    ("aarch64.neon.scalar.uqxtn", "uqxtn $o, $0"),
    ("aarch64.neon.sdot", "sdot $o0, $1, $2"),
    ("aarch64.neon.shadd", "shadd $o, $0, $1"),
    ("aarch64.neon.shsub", "shsub $o, $0, $1"),
    ("aarch64.neon.smaxp", "smaxp $o, $0, $1"),
    ("aarch64.neon.sminp", "sminp $o, $0, $1"),
    ("aarch64.neon.smmla", "smmla $o0, $1, $2"),
    ("aarch64.neon.sqabs", "sqabs $o, $0"),
    ("aarch64.neon.sqadd", "sqadd $o, $0, $1"),
    ("aarch64.neon.sqdmulh", "sqdmulh $o, $0, $1"),
    ("aarch64.neon.sqdmull", "sqdmull $o, $0, $1"),
    ("aarch64.neon.sqdmulls.scalar", "sqdmull $o, $0, $1"),
    ("aarch64.neon.sqneg", "sqneg $o, $0"),
    ("aarch64.neon.sqrdmlah", "sqrdmlah $o0, $1, $2"),
    ("aarch64.neon.sqrdmlsh", "sqrdmlsh $o0, $1, $2"),
    ("aarch64.neon.sqrdmulh", "sqrdmulh $o, $0, $1"),
    ("aarch64.neon.sqrshl", "sqrshl $o, $0, $1"),
    ("aarch64.neon.sqrshrn", "sqrshrn $o, $0, #$#1"),
    ("aarch64.neon.sqrshrun", "sqrshrun $o, $0, #$#1"),
    ("aarch64.neon.sqshl", "sqshl $o, $0, $1"),
    // The shift of a value that is not negative, and of zero for others:
    // the instruction takes a constant, and the intrinsic a vector.
    (
        "aarch64.neon.sqshlu",
        "cmgt $o, $0, #0\nand $vo.16b, $vo.16b, $v0.16b\nuqshl $o, $o, $1",
    ),
    ("aarch64.neon.sqshrn", "sqshrn $o, $0, #$#1"),
    ("aarch64.neon.sqshrun", "sqshrun $o, $0, #$#1"),
    ("aarch64.neon.sqsub", "sqsub $o, $0, $1"),
    ("aarch64.neon.sqxtn", "sqxtn $o, $0"),
    ("aarch64.neon.sqxtun", "sqxtun $o, $0"),
    ("aarch64.neon.srhadd", "srhadd $o, $0, $1"),
    ("aarch64.neon.srshl", "srshl $o, $0, $1"),
    ("aarch64.neon.sshl", "sshl $o, $0, $1"),
    ("aarch64.neon.st1x2", "st1 $[0-1], [$x2]"),
    ("aarch64.neon.st1x3", "st1 $[0-2], [$x3]"),
    ("aarch64.neon.st1x4", "st1 $[0-3], [$x4]"),
    ("aarch64.neon.st2", "st2 $[0-1], [$x2]"),
    ("aarch64.neon.st2lane", "st2 $e[0-1][$#2], [$x3]"),
    ("aarch64.neon.st3", "st3 $[0-2], [$x3]"),
    ("aarch64.neon.st3lane", "st3 $e[0-2][$#3], [$x4]"),
    ("aarch64.neon.st4", "st4 $[0-3], [$x4]"),
    ("aarch64.neon.st4lane", "st4 $e[0-3][$#4], [$x5]"),
    ("aarch64.neon.suqadd", "suqadd $o0, $1"),
    ("aarch64.neon.tbl1", "tbl $o, {$0}, $1"),
    ("aarch64.neon.tbl2", "tbl $o, $[0-1], $2"),
    ("aarch64.neon.tbl3", "tbl $o, $[0-2], $3"),
    ("aarch64.neon.tbl4", "tbl $o, $[0-3], $4"),
    ("aarch64.neon.tbx1", "tbx $o0, {$1}, $2"),
    ("aarch64.neon.tbx2", "tbx $o0, $[1-2], $3"),
    ("aarch64.neon.tbx3", "tbx $o0, $[1-3], $4"),
    ("aarch64.neon.tbx4", "tbx $o0, $[1-4], $5"),
    ("aarch64.neon.uabd", "uabd $o, $0, $1"),
    ("aarch64.neon.uaddlp", "uaddlp $o, $0"),
    ("aarch64.neon.uaddlp.v1i64.v2i32", "uaddlp $vo.1d, $0"),
    ("aarch64.neon.uaddlv", "uaddlv $o, $0"),
    ("aarch64.neon.uaddlv.i32.v16i8", "uaddlv $ho, $0"),
    ("aarch64.neon.uaddlv.i32.v8i8", "uaddlv $ho, $0"),
    ("aarch64.neon.uaddlv.i64.v2i32", "uaddlp $vo.1d, $0"),
    ("aarch64.neon.udot", "udot $o0, $1, $2"),
    ("aarch64.neon.uhadd", "uhadd $o, $0, $1"),
    ("aarch64.neon.uhsub", "uhsub $o, $0, $1"),
    ("aarch64.neon.umaxp", "umaxp $o, $0, $1"),
    ("aarch64.neon.uminp", "uminp $o, $0, $1"),
    ("aarch64.neon.ummla", "ummla $o0, $1, $2"),
    ("aarch64.neon.uqadd", "uqadd $o, $0, $1"),
    ("aarch64.neon.uqrshl", "uqrshl $o, $0, $1"),
    ("aarch64.neon.uqrshrn", "uqrshrn $o, $0, #$#1"),
    ("aarch64.neon.uqshl", "uqshl $o, $0, $1"),
    ("aarch64.neon.uqshrn", "uqshrn $o, $0, #$#1"),
    ("aarch64.neon.uqsub", "uqsub $o, $0, $1"),
    ("aarch64.neon.uqxtn", "uqxtn $o, $0"),
    ("aarch64.neon.urecpe", "urecpe $o, $0"),
    ("aarch64.neon.urhadd", "urhadd $o, $0, $1"),
    ("aarch64.neon.urshl", "urshl $o, $0, $1"),
    ("aarch64.neon.ursqrte", "ursqrte $o, $0"),
    ("aarch64.neon.usdot", "usdot $o0, $1, $2"),
    ("aarch64.neon.ushl", "ushl $o, $0, $1"),
    ("aarch64.neon.usmmla", "usmmla $o0, $1, $2"),
    ("aarch64.neon.usqadd", "usqadd $o0, $1"),
    ("aarch64.neon.vcadd.rot270", "fcadd $o, $0, $1, #270"),
    ("aarch64.neon.vcadd.rot90", "fcadd $o, $0, $1, #90"),
    ("aarch64.neon.vcmla.rot0", "fcmla $o0, $1, $2, #0"),
    ("aarch64.neon.vcmla.rot180", "fcmla $o0, $1, $2, #180"),
    ("aarch64.neon.vcmla.rot270", "fcmla $o0, $1, $2, #270"),
    ("aarch64.neon.vcmla.rot90", "fcmla $o0, $1, $2, #90"),
    // An `f16` converts to and from 16 bits of the wider integer.
    ("aarch64.neon.vcvtfp2fxs", "fcvtzs $o, $0, #$#1"),
    ("aarch64.neon.vcvtfp2fxs.i32.f16", "fcvtzs $ho, $0, #$#1"),
    ("aarch64.neon.vcvtfp2fxs.i64.f16", "fcvtzs $ho, $0, #$#1"),
    ("aarch64.neon.vcvtfp2fxu", "fcvtzu $o, $0, #$#1"),
    ("aarch64.neon.vcvtfp2fxu.i32.f16", "fcvtzu $ho, $0, #$#1"),
    ("aarch64.neon.vcvtfp2fxu.i64.f16", "fcvtzu $ho, $0, #$#1"),
    ("aarch64.neon.vcvtfxs2fp", "scvtf $o, $0, #$#1"),
    ("aarch64.neon.vcvtfxs2fp.f16.i32", "scvtf $o, $h0, #$#1"),
    ("aarch64.neon.vcvtfxs2fp.f16.i64", "scvtf $o, $h0, #$#1"),
    ("aarch64.neon.vcvtfxu2fp", "ucvtf $o, $0, #$#1"),
    ("aarch64.neon.vcvtfxu2fp.f16.i32", "ucvtf $o, $h0, #$#1"),
    ("aarch64.neon.vcvtfxu2fp.f16.i64", "ucvtf $o, $h0, #$#1"),
    ("aarch64.neon.vluti2.lane", "luti2 $o, {$v0.16b}, $v1[$#2]"),
    (
        "aarch64.neon.vluti2.lane.v8i16.v4i16",
        "luti2 $o, {$v0.8h}, $v1[$#2]",
    ),
    (
        "aarch64.neon.vluti2.lane.v8i16.v8i16",
        "luti2 $o, {$v0.8h}, $v1[$#2]",
    ),
    ("aarch64.neon.vluti2.laneq", "luti2 $o, {$v0.16b}, $v1[$#2]"),
    (
        "aarch64.neon.vluti2.laneq.v8i16.v4i16",
        "luti2 $o, {$v0.8h}, $v1[$#2]",
    ),
    (
        "aarch64.neon.vluti2.laneq.v8i16.v8i16",
        "luti2 $o, {$v0.8h}, $v1[$#2]",
    ),
    ("aarch64.neon.vluti4q.lane", "luti4 $o, {$0}, $v1[$#2]"),
    ("aarch64.neon.vluti4q.lane.x2", "luti4 $o, $[0-1], $v2[$#3]"),
    ("aarch64.neon.vluti4q.laneq", "luti4 $o, {$0}, $v1[$#2]"),
    (
        "aarch64.neon.vluti4q.laneq.x2",
        "luti4 $o, $[0-1], $v2[$#3]",
    ),
    ("aarch64.neon.vsli", "sli $o0, $1, #$#2"),
    ("aarch64.neon.vsri", "sri $o0, $1, #$#2"),
    ("aarch64.rndr", "mrs $xo:0, rndr\ncset $wo:1, eq"),
    ("aarch64.rndrrs", "mrs $xo:0, rndrrs\ncset $wo:1, eq"),
    ("aarch64.stg", "stg $x0, [$x1]"),
    ("aarch64.subp", "subp $xo, $x0, $x1"),
    ("fptosi.sat", "fcvtzs $o, $0"),
    ("fptoui.sat", "fcvtzu $o, $0"),
    ("nearbyint", "frinti $o, $0"),
    ("roundeven", "frintn $o, $0"),
];

/// The instructions of the intrinsic `name`, if it has a row.
pub fn row(name: &str) -> Option<&'static str> {
    let find = |name: &str| {
        let at = ROWS.binary_search_by_key(&name, |row| row.0).ok()?;
        Some(ROWS[at].1)
    };
    let name = name.strip_prefix("llvm.")?;
    find(name).or_else(|| find(without_types(name)))
}

/// `name` without the types that end it (`v4i32`, `f16`, `p0`).
fn without_types(mut name: &str) -> &str {
    while let Some((rest, last)) = name.rsplit_once('.') {
        if !is_type(last) {
            break;
        }
        name = rest;
    }
    name
}

fn is_type(part: &str) -> bool {
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    match part.strip_prefix('v') {
        Some(vector) => vector
            .find(['i', 'f'])
            .is_some_and(|at| number(&vector[..at]) && number(&vector[at + 1..])),
        None => part.strip_prefix(['i', 'f', 'p']).is_some_and(number),
    }
}

/// The lanes and their bits of the first vector type in `name`.
pub fn named_vector(name: &str) -> Option<(u32, u32)> {
    let part = name.split('.').find(|p| p.starts_with('v') && is_type(p))?;
    let (count, bits) = part[1..].split_once(['i', 'f'])?;
    Some((count.parse().ok()?, bits.parse().ok()?))
}

/// The parts of instructions `text`; `None` for a malformed row.
pub fn pieces(text: &'static str) -> Option<Vec<Piece>> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('$') {
        if !before.is_empty() {
            out.push(Piece::Text(before));
        }
        let view = after.bytes().next()?;
        if view == b'#' {
            out.push(Piece::Constant(digit(after, 1)?));
            rest = &after[2..];
            continue;
        }
        let view = if b"bhsdqvewxg".contains(&view) {
            view
        } else {
            0
        };
        let after = &after[usize::from(view != 0)..];
        if let Some(list) = after.strip_prefix('[') {
            let (list, tail) = list.split_once(']')?;
            out.push(vectors(list, view == b'e')?);
            rest = tail;
            continue;
        }
        let (value, length) = value(after)?;
        out.push(Piece::Register(value, view));
        rest = &after[length..];
    }
    if !rest.is_empty() {
        out.push(Piece::Text(rest));
    }
    Some(out)
}

fn digit(text: &str, at: usize) -> Option<u8> {
    let byte = *text.as_bytes().get(at)?;
    byte.is_ascii_digit().then(|| byte - b'0')
}

/// The value at the start of `text` and its length there.
fn value(text: &str) -> Option<(Value, usize)> {
    if !text.starts_with('o') {
        return Some((Value::Parameter(digit(text, 0)?), 1));
    }
    let from = digit(text, 1);
    let end = 1 + usize::from(from.is_some());
    let field = match text.as_bytes().get(end) {
        Some(b':') => Some(digit(text, end + 1)?),
        _ => None,
    };
    let length = end + 2 * usize::from(field.is_some());
    Some((Value::Result { from, field }, length))
}

/// The vectors of a list's text.
fn vectors(text: &str, elements: bool) -> Option<Piece> {
    let (first, count) = match text.split_once('*') {
        Some((first, count)) => (first, digit(count, 0)?),
        None => {
            let (first, last) = text.split_once('-')?;
            let (from, to) = (digit(first, first.len() - 1)?, digit(last, 0)?);
            (first, to.checked_sub(from)? + 1)
        }
    };
    Some(Piece::List {
        value: value(first)?.0,
        count,
        elements,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_sorted_and_well_formed() {
        assert!(ROWS.is_sorted_by(|a, b| a.0 < b.0));
        for (name, text) in ROWS {
            assert!(pieces(text).is_some(), "{name}");
        }
    }

    #[test]
    fn names_are_found_by_their_types_or_without() {
        assert_eq!(
            row("llvm.aarch64.neon.faddv.f32.v4f32"),
            Some("faddp $vo.4s, $0, $0\nfaddp $o, $vo.2s")
        );
        assert_eq!(
            row("llvm.aarch64.neon.faddv.f64.v2f64"),
            Some("faddp $o, $0")
        );
        assert_eq!(
            row("llvm.aarch64.neon.vluti4q.lane.x2.v8i16"),
            Some("luti4 $o, $[0-1], $v2[$#3]")
        );
        assert_eq!(row("llvm.aarch64.neon.unknown.v8i8"), None);
        assert_eq!(
            named_vector("llvm.aarch64.neon.ld2.v8i16.p0"),
            Some((8, 16))
        );
    }

    #[test]
    fn a_list_names_its_first_value_and_length() {
        let from = |from, field| Value::Result { from, field };
        assert_eq!(
            pieces("ld2 $e[o0-1][$#2], [$x3]"),
            Some(vec![
                Piece::Text("ld2 "),
                Piece::List {
                    value: from(Some(0), None),
                    count: 2,
                    elements: true
                },
                Piece::Text("["),
                Piece::Constant(2),
                Piece::Text("], ["),
                Piece::Register(Value::Parameter(3), b'x'),
                Piece::Text("]"),
            ])
        );
        assert_eq!(
            pieces("mrs $xo:0, rndr"),
            Some(vec![
                Piece::Text("mrs "),
                Piece::Register(from(None, Some(0)), b'x'),
                Piece::Text(", rndr"),
            ])
        );
    }
}
