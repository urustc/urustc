//! Validation-only observer of the production LowIR headers.
#![allow(non_snake_case, non_upper_case_globals)]
use std::io::{self, Read, Write};
use std::mem::{align_of, offset_of, size_of};
use urc_driver::lowir_instruction_h::*;
use urc_driver::lowir_local_kinds_h::*;
use urc_driver::lowir_types_h::*;
fn value(out: &mut impl Write, v: Value) {
    write!(out, "{} {} {}", v.kind.0, v.float_kind.0, v.index).unwrap();
}
fn instruction(out: &mut impl Write, i: &Instruction) {
    write!(
        out,
        " {} {} {} {} {} {} {} {}",
        i.op.0, i.sub, i.flags, i.order.0, i.result, i.next, i.location, i.r#type.0
    )
    .unwrap();
    for v in i.ops {
        write!(out, " ").unwrap();
        value(out, v);
    }
    write!(out, " {} {} {}", i.extra_first, i.extra_count, i.immediate).unwrap();
}

#[path = "support/enum_layout.rs"]
mod enum_layout;
use enum_layout::enum_layout;
fn block_kinds(out: &mut impl Write) {
    enum_layout!(out, BlockKind, variants [
        Plain,
        IfThen,
        IfElse,
        IfEnd,
        WhileCond,
        WhileBody,
        WhileEnd,
        DoBody,
        DoCond,
        DoEnd,
        ForCond,
        ForBody,
        ForIter,
        ForEnd,
        SwitchDispatch,
        SwitchCase,
        SwitchDefault,
        SwitchEnd,
        Goto,
        Block,
        Unreachable,
        CondTrueCleanup,
        CondFalseCleanup,
        LandRhs,
        LandShort,
        LandEnd,
        LorRhs,
        LorShort,
        LorEnd,
        CondThen,
        CondElse,
        CondEnd,
        CondaddrThen,
        CondaddrElse,
        CondaddrEnd,
        CondobjThen,
        CondobjElse,
        CondobjEnd,
        DiscardCondThen,
        DiscardCondElse,
        DiscardCondEnd,
        BasecastNull,
        BasecastAdjust,
        BasecastEnd,
        MemberPointerVirtual,
        MemberPointerDirect,
        MemberPointerEnd,
        NullMemberCond,
        NullMemberBody,
        NullMemberEnd,
        DynCastScan,
        DynCastFound,
        DynCastFail,
        DynCastEnd,
        TypeidScan,
        TypeidFail,
        AtomicRetry,
        AtomicDone,
        NewInit,
        NewEnd,
        ArrayNewLengthValid,
        ArrayNewLengthInvalid,
        ArrayNewCtorCond,
        ArrayNewCtorBody,
        ArrayNewCtorEnd,
        ArrayNewCtorCleanup,
        ArrayNewCtorCont,
        ArrayNewCtorResume,
        ArrayNewCtorCleanupCond,
        ArrayNewCtorCleanupBody,
        ZeroinitCond,
        ZeroinitBody,
        ZeroinitEnd,
        ArrayDtorCond,
        ArrayDtorBody,
        ArrayDtorEnd,
        DeleteNonnull,
        DeleteEnd,
        ArrayDeleteNonnull,
        ArrayDeleteEnd,
        ArrayDeleteDtorCond,
        ArrayDeleteDtorBody,
        ArrayDeleteDtorEnd,
        ConditionalTemporaryDestroy,
        ConditionalTemporaryDone,
        RefDestroy,
        RefDestroyDone,
        ConstructorArrayCond,
        ConstructorArrayBody,
        ConstructorArrayEnd,
        ConstructorArrayCleanup,
        ConstructorArrayCleanupBody,
        ConstructorArrayResume,
        DestructorArrayCond,
        DestructorArrayBody,
        DestructorArrayEnd,
        DestructorArrayCleanup,
        DestructorArrayCleanupBody,
        DestructorArrayResume,
        CopyArrayCond,
        CopyArrayBody,
        CopyArrayEnd,
        CopyArrayCleanup,
        AssignArrayCond,
        AssignArrayBody,
        AssignArrayEnd,
        ConstructionArrayCleanup,
        ConstructionArrayCleanupBody,
        ConstructionArrayCleanupEnd,
        InitlistConstructorCleanup,
        InitlistConstructorEnd,
        InitlistConstructorCleanupCondition,
        InitlistConstructorCleanupBody,
        InitlistConstructorResume,
        LocalStaticReady,
        LocalStaticInit,
        LocalStaticCtorRun,
        LocalStaticCtorDone,
        LocalStaticDestroy,
        LocalStaticFiniNext,
        CallUnwindDispatch,
        CallUnwindEnd,
        ThrowAllocUnwindEnd,
        CleanupAction,
        CleanupResume,
        ConstructionCleanup,
        ReturnCleanupAction,
        ReturnCleanupTerminal,
        ReturnCleanupExit,
        ConditionalCleanupDispatch,
        ConditionalCleanupRoute,
        ConditionalCleanupResume,
        ConditionalCleanupLanding,
        LexicalCleanupDispatch,
        LexicalCleanupTerminate,
        LexicalUnwind,
        TryEnd,
        CatchDispatch,
        CatchEntry,
        CatchBody,
        CatchNext,
        CatchCleanup,
        FunctionExceptionLanding,
        FunctionExceptionAction,
        FunctionExceptionResume,
        ConstructorCleanup,
        ConstructorCleanupEntry,
        DestructorCleanup,
        DestructorCleanupEntry,
        DestructorEnd,
        DestructorSuffixCleanup,
        DestructorSuffixNext,
        DestructorReturnEpilogue,
        ReturnNull,
        AdjustReturn,
        ComplexNan,
        ComplexRecompute,
        ComplexByD,
        ComplexByC,
        ComplexEnd,
        VectorTake,
        VectorJoin,
        VectorUnordered,
        InlineEntry,
        InlineCont,
        InlineCopy,
        Split,
        Thread,
        LoopPreheader,
        LoopCopy,
        LoopExit,
        FillFast,
        FillSized,
        FillSame,
        WideLoop,
        WideTail,
        Unrolled,
        Dead,
        Count,
    ]);
}

fn slot_and_temp_kinds(out: &mut impl Write) {
    enum_layout!(out, SlotKind, variants [
        Plain,
        Cond,
        Land,
        Lor,
        Condaddr,
        Argobj,
        Retobj,
        Retref,
        Arg,
        Argarr,
        Call,
        Callobj,
        Refcall,
        Lifetime,
        Refarg,
        Tmpobj,
        Tmpref,
        Arraytmp,
        Baseobj,
        Classvalue,
        Stmtobj,
        Catch,
        FunctionException,
        ThrowAlloc,
        Initlist,
        Discard,
        Discardarr,
        CleanupReturn,
        Basecast,
        MemberPointerCallee,
        DynCast,
        ArrayNewIndex,
        ArrayNewSize,
        ZeroinitOffset,
        ArrayDtorIndex,
        ArrayDeleteIndex,
        ConstructorArrayIndex,
        DestructorArrayIndex,
        DestructorProgress,
        CopyArrayIndex,
        AssignArrayIndex,
        InitlistConstructorIndex,
        AtomicArg,
        AtomicExpected,
        AtomicResult,
        CatchPointer,
        CatchValue,
        FloatingSignbit,
        NullMemberElement,
        NullMemberIndex,
        AnonymousUnionStorage,
        Complex,
        Vector,
        SoftFloat,
        Bits,
        Asm,
        Retmerge,
        Retmergeobj,
        Aggregate,
        Field,
        Phi,
        Demote,
        Wide,
        Inlined,
        LastGenerated,
        Shadow,
        Parameter,
        RangeFor,
        Count,
    ]);
    enum_layout!(out, TempKind, variants [
        Plain,
        Inlined,
    ]);
}

fn record_layouts(out: &mut impl Write) {
    writeln!(
        out,
        "layout Literal {} {} {} {}",
        size_of::<Literal>(),
        align_of::<Literal>(),
        offset_of!(Literal, low),
        offset_of!(Literal, high)
    )
    .unwrap();
    writeln!(
        out,
        "layout Value {} {} {} {} {}",
        size_of::<Value>(),
        align_of::<Value>(),
        offset_of!(Value, kind),
        offset_of!(Value, float_kind),
        offset_of!(Value, index)
    )
    .unwrap();
    writeln!(
        out,
        "layout Constant {} {} {} {} {}",
        size_of::<Constant>(),
        align_of::<Constant>(),
        offset_of!(Constant, kind),
        offset_of!(Constant, float_kind),
        offset_of!(Constant, bits)
    )
    .unwrap();
    writeln!(
        out,
        "layout DebugLocation {} {} {} {} {}",
        size_of::<DebugLocation>(),
        align_of::<DebugLocation>(),
        offset_of!(DebugLocation, file),
        offset_of!(DebugLocation, line),
        offset_of!(DebugLocation, column)
    )
    .unwrap();
    writeln!(
        out,
        "layout Instruction {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
        size_of::<Instruction>(),
        align_of::<Instruction>(),
        offset_of!(Instruction, op),
        offset_of!(Instruction, sub),
        offset_of!(Instruction, flags),
        offset_of!(Instruction, order),
        offset_of!(Instruction, result),
        offset_of!(Instruction, next),
        offset_of!(Instruction, location),
        offset_of!(Instruction, r#type),
        offset_of!(Instruction, ops),
        offset_of!(Instruction, extra_first),
        offset_of!(Instruction, extra_count),
        offset_of!(Instruction, immediate)
    )
    .unwrap();
    writeln!(
        out,
        "id SymbolId {} {}",
        size_of::<SymbolId>(),
        align_of::<SymbolId>()
    )
    .unwrap();
    writeln!(
        out,
        "id SignatureId {} {}",
        size_of::<SignatureId>(),
        align_of::<SignatureId>()
    )
    .unwrap();
    writeln!(
        out,
        "id TempId {} {}",
        size_of::<TempId>(),
        align_of::<TempId>()
    )
    .unwrap();
    writeln!(
        out,
        "id SlotId {} {}",
        size_of::<SlotId>(),
        align_of::<SlotId>()
    )
    .unwrap();
    writeln!(
        out,
        "id BlockId {} {}",
        size_of::<BlockId>(),
        align_of::<BlockId>()
    )
    .unwrap();
    writeln!(
        out,
        "id InstId {} {}",
        size_of::<InstId>(),
        align_of::<InstId>()
    )
    .unwrap();
    writeln!(out, "noid {}", kNoId).unwrap();
}
fn main() {
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    block_kinds(&mut out);
    slot_and_temp_kinds(&mut out);
    record_layouts(&mut out);
    let ids: [u32; 7] = [0, 1, 2, 0x7fffffff, 0x80000000, 0xfffffffe, 0xffffffff];
    for id in ids {
        write!(out, "construct {} ", id).unwrap();
        value(&mut out, Value::none());
        write!(out, " ").unwrap();
        value(&mut out, Value::temp(id));
        write!(out, " ").unwrap();
        value(&mut out, Value::slot(id));
        write!(out, " ").unwrap();
        value(&mut out, Value::symbol(id));
        write!(out, " ").unwrap();
        value(&mut out, Value::block(id));
        writeln!(out).unwrap();
        for k in 0..256u16 {
            let a = Value::make(ValueKind(k as u8), id);
            let same = a;
            let mut different_index = a;
            different_index.index ^= 0x80000000;
            write!(out, "make {} {} ", id, k).unwrap();
            value(&mut out, a);
            writeln!(
                out,
                " {} {} {}",
                a.is_literal() as u8,
                (a == same) as u8,
                (a == different_index) as u8
            )
            .unwrap();
        }
        for line in ids {
            let d = DebugLocation {
                file: id,
                line,
                column: !line,
                scope: 0,
            };
            writeln!(
                out,
                "debug {} {} {} {}",
                d.file,
                d.line,
                d.column,
                d.present() as u8
            )
            .unwrap();
        }
    }
    for k in 0..256u16 {
        for other in 0..256u16 {
            let a = Value {
                reserved: 0,
                kind: ValueKind(k as u8),
                float_kind: TypeKind(other as u8),
                index: 0xffffffff,
            };
            let same = a;
            let mut b = a;
            b.kind = ValueKind(other as u8);
            let mut c = a;
            c.float_kind = TypeKind(k as u8);
            writeln!(
                out,
                "predicate {} {} {} {} {} {} {}",
                k,
                other,
                a.is(ValueKind(other as u8)) as u8,
                a.is_literal() as u8,
                (a == same) as u8,
                (a == b) as u8,
                (a == c) as u8
            )
            .unwrap();
        }
    }
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    for (ordinal, text) in input.split_whitespace().enumerate() {
        let ordinal = ordinal as u32;
        let word = u64::from_str_radix(text, 16).unwrap();
        let other = word ^ 0x8123456789abcdef;
        let mut inst = Instruction {
            op: Opcode(ordinal as u8),
            sub: (ordinal >> 3) as u8,
            flags: !ordinal as u8,
            order: MemoryOrder((ordinal >> 1) as u8),
            result: 0x80000000 + ordinal,
            next: !ordinal,
            location: ordinal * 3,
            r#type: Type(other),
            ops: std::array::from_fn(|n| Value {
                reserved: 0,
                kind: ValueKind((ordinal + n as u32) as u8),
                float_kind: TypeKind((ordinal + 2 * n as u32) as u8),
                index: ordinal.wrapping_add((n as u32).wrapping_mul(0x80000000)),
            }),
            extra_first: ordinal * 7,
            extra_count: ordinal * 11,
            immediate: i64::from_ne_bytes(word.to_ne_bytes()),
        };
        let recovered = convert_source_type(&inst);
        write!(out, "get {} {} {}", ordinal, word, recovered.0).unwrap();
        instruction(&mut out, &inst);
        writeln!(out).unwrap();
        set_convert_source_type(&mut inst, Type(other));
        write!(out, "set {} {}", ordinal, other).unwrap();
        instruction(&mut out, &inst);
        writeln!(out).unwrap();
        // End the read before the mutable borrow, as C++'s by-value argument does.
        let replacement = inst.r#type;
        set_convert_source_type(&mut inst, replacement);
        let roundtrip = convert_source_type(&inst);
        write!(out, "alias {} {}", ordinal, roundtrip.0).unwrap();
        instruction(&mut out, &inst);
        writeln!(out).unwrap();
        let bits = Literal {
            low: word,
            high: other,
        };
        let c = Constant {
            kind: ValueKind(ordinal as u8),
            float_kind: TypeKind((ordinal >> 2) as u8),
            bits,
        };
        writeln!(
            out,
            "constant {} {} {} {}",
            c.kind.0, c.float_kind.0, c.bits.low, c.bits.high
        )
        .unwrap();
    }
}
