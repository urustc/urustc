//! Translation of dev/src/native/link/runtime_support.cpp.
//! Nested calls use explicit temporaries in the frozen host's argument order;
//! initializer-list elements retain left-to-right sequencing. All routine owners
//! stay at their original scopes, including early failure cleanup.
use super::lowir_instruction_h::{SlotId, SymbolId, Value, kNoId};
use super::lowir_program_h::SymbolKind;
use super::lowir_types_h::{BinaryOp, ComparePredicate, ConvertOp, ValueKind};
use super::routine_builder_h::{DataWord, Kind, RoutineBuilder, RuntimeProgram};
use super::runtime_h::*;
use super::runtime_support_h::*;
use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    long_double::LongDouble,
};

struct SupportName {
    name: &'static [u8],
    member: SupportMember,
}
const kSupportNames: &[SupportName] = &[
    SupportName {
        name: b"__cppgm_allocate",
        member: kAllocation,
    },
    SupportName {
        name: b"__cppgm_release",
        member: kAllocation,
    },
    SupportName {
        name: b"cppgm_builtin_operator_new",
        member: kAllocation,
    },
    SupportName {
        name: b"cppgm_builtin_operator_new_array",
        member: kAllocation,
    },
    SupportName {
        name: b"cppgm_builtin_operator_delete",
        member: kAllocation,
    },
    SupportName {
        name: b"cppgm_builtin_operator_delete_array",
        member: kAllocation,
    },
    SupportName {
        name: b"_Znwm",
        member: kAllocation,
    },
    SupportName {
        name: b"_Znam",
        member: kAllocation,
    },
    SupportName {
        name: b"_ZdlPv",
        member: kAllocation,
    },
    SupportName {
        name: b"_ZdaPv",
        member: kAllocation,
    },
    SupportName {
        name: b"_ZdlPvm",
        member: kAllocation,
    },
    SupportName {
        name: b"_ZdaPvm",
        member: kAllocation,
    },
    SupportName {
        name: b"__cppgm_operator_new",
        member: kAllocation,
    },
    SupportName {
        name: b"malloc",
        member: kAllocation,
    },
    SupportName {
        name: b"free",
        member: kAllocation,
    },
    SupportName {
        name: b"calloc",
        member: kAllocation,
    },
    SupportName {
        name: b"realloc",
        member: kAllocation,
    },
    SupportName {
        name: b"atexit",
        member: kExitHandlers,
    },
    SupportName {
        name: b"__cxa_atexit",
        member: kExitHandlers,
    },
    SupportName {
        name: b"__cxa_thread_atexit",
        member: kExitHandlers,
    },
    SupportName {
        name: b"__cxa_guard_acquire",
        member: kExitHandlers,
    },
    SupportName {
        name: b"__cxa_guard_release",
        member: kExitHandlers,
    },
    SupportName {
        name: b"__cxa_guard_abort",
        member: kExitHandlers,
    },
    SupportName {
        name: b"__cxa_allocate_exception",
        member: kExceptions,
    },
    SupportName {
        name: b"__cxa_free_exception",
        member: kExceptions,
    },
    SupportName {
        name: b"__cxa_throw",
        member: kExceptions,
    },
    SupportName {
        name: b"__cxa_begin_catch",
        member: kExceptions,
    },
    SupportName {
        name: b"__cxa_end_catch",
        member: kExceptions,
    },
    SupportName {
        name: b"__cxa_rethrow",
        member: kExceptions,
    },
    SupportName {
        name: b"__cxa_get_exception_ptr",
        member: kExceptions,
    },
    SupportName {
        name: kEhCatchSymbol.to_bytes(),
        member: kExceptions,
    },
    SupportName {
        name: b"__dynamic_cast",
        member: kDynamicCast,
    },
    SupportName {
        name: b"__cxa_bad_cast",
        member: kBadCast,
    },
    SupportName {
        name: b"__cxa_bad_typeid",
        member: kBadCast,
    },
    SupportName {
        name: b"__cxa_throw_bad_array_new_length",
        member: kBadCast,
    },
    SupportName {
        name: b"__divti3",
        member: kWideDivision,
    },
    SupportName {
        name: b"__udivti3",
        member: kWideDivision,
    },
    SupportName {
        name: b"__modti3",
        member: kWideDivision,
    },
    SupportName {
        name: b"__umodti3",
        member: kWideDivision,
    },
    SupportName {
        name: b"__floattisf",
        member: kFloatConversion,
    },
    SupportName {
        name: b"__floattidf",
        member: kFloatConversion,
    },
    SupportName {
        name: b"__floattixf",
        member: kFloatConversion,
    },
    SupportName {
        name: b"__floatuntisf",
        member: kFloatConversion,
    },
    SupportName {
        name: b"__floatuntidf",
        member: kFloatConversion,
    },
    SupportName {
        name: b"__floatuntixf",
        member: kFloatConversion,
    },
    SupportName {
        name: b"__fixsfti",
        member: kFloatConversion,
    },
    SupportName {
        name: b"__fixdfti",
        member: kFloatConversion,
    },
    SupportName {
        name: b"__fixxfti",
        member: kFloatConversion,
    },
    SupportName {
        name: b"__fixunssfti",
        member: kFloatConversion,
    },
    SupportName {
        name: b"__fixunsdfti",
        member: kFloatConversion,
    },
    SupportName {
        name: b"__fixunsxfti",
        member: kFloatConversion,
    },
];
const kAllocateNames: &[&[u8]] = &[b"cppgm_builtin_operator_new", b"_Znwm"];
const kReleaseNames: &[&[u8]] = &[
    b"cppgm_builtin_operator_delete",
    b"_ZdlPv",
    b"_ZdlPvm",
    b"_ZdaPvm",
];
struct ArrayForm {
    array: &'static [u8],
    scalar: &'static [u8],
    allocates: bool,
}
const kArrayForms: &[ArrayForm] = &[
    ArrayForm {
        array: b"cppgm_builtin_operator_new_array",
        scalar: b"cppgm_builtin_operator_new",
        allocates: true,
    },
    ArrayForm {
        array: b"_Znam",
        scalar: b"_Znwm",
        allocates: true,
    },
    ArrayForm {
        array: b"cppgm_builtin_operator_delete_array",
        scalar: b"cppgm_builtin_operator_delete",
        allocates: false,
    },
    ArrayForm {
        array: b"_ZdaPv",
        scalar: b"_ZdlPv",
        allocates: false,
    },
];
const kSmallLimit: i64 = 1024;
const kMediumLimit: i64 = 131072;
const kChunkBytes: i64 = 1048576;
const kHeaderBytes: i64 = 16;
const kSizeLimit: i64 = 1i64 << 47;
const kExceptionHeader: i64 = 64;
const kNextCaught: i64 = 0;
const kNextInFlight: i64 = 8;
const kThrownType: i64 = 16;
const kDestructor: i64 = 24;
const kAdjusted: i64 = 32;
const kHandlers: i64 = 40;
const kSelector: i64 = 48;
const kTypeName: i64 = 8;
const kSiBase: i64 = 16;
const kVmiCount: i64 = 20;
const kVmiBases: i64 = 24;
const kPointerFlags: i64 = 16;
const kPointee: i64 = 24;
const kMemberClass: i64 = 32;
const kClassType: i64 = 1;
const kSiClassType: i64 = 2;
const kVmiClassType: i64 = 3;
const kFundamentalType: i64 = 4;
const kPointerType: i64 = 5;
const kMemberPointerType: i64 = 6;
const kFunctionType: i64 = 7;
const kArrayType: i64 = 8;
const kEnumType: i64 = 9;
const kVtableNames: &[&[u8]] = &[
    b"_ZTVN10__cxxabiv117__class_type_infoE",
    b"_ZTVN10__cxxabiv120__si_class_type_infoE",
    b"_ZTVN10__cxxabiv121__vmi_class_type_infoE",
    b"_ZTVN10__cxxabiv123__fundamental_type_infoE",
    b"_ZTVN10__cxxabiv119__pointer_type_infoE",
    b"_ZTVN10__cxxabiv129__pointer_to_member_type_infoE",
    b"_ZTVN10__cxxabiv120__function_type_infoE",
    b"_ZTVN10__cxxabiv117__array_type_infoE",
    b"_ZTVN10__cxxabiv116__enum_type_infoE",
];
struct Support<'a, 'p> {
    runtime_: &'a mut RuntimeProgram<'p>,
}
impl<'a, 'p> Support<'a, 'p> {
    fn new(runtime: &'a mut RuntimeProgram<'p>) -> Self {
        Self { runtime_: runtime }
    }
    fn function(
        &mut self,
        name: &[u8],
        result: Kind,
        parameters: &[Kind],
        define: bool,
    ) -> Result<SymbolId, BadAlloc> {
        let signature = crate::compat::cpp_try!(self.runtime_.signature(result, parameters));
        self.runtime_.function(name, signature, define)
    }
    fn allocate(&mut self) -> Result<SymbolId, BadAlloc> {
        self.function(b"__cppgm_allocate", Kind::Ptr, &[Kind::I64], false)
    }
    fn release(&mut self) -> Result<SymbolId, BadAlloc> {
        self.function(b"__cppgm_release", Kind::Void, &[Kind::Ptr], false)
    }
    fn terminate(&mut self) -> Result<SymbolId, BadAlloc> {
        self.function(b"_ZSt9terminatev", Kind::Void, &[], false)
    }
    // Support::size_class(RoutineBuilder& r, Value total, SlotId rounded, SlotId offset)
    fn size_class(
        &mut self,
        r: &mut RoutineBuilder,
        total: Value,
        rounded: SlotId,
        offset: SlotId,
    ) -> Result<(), StringError> {
        let arg_1 = crate::compat::cpp_try!(r.integer(2048));
        crate::compat::cpp_try!(r.write(Kind::I64, rounded, arg_1));
        let arg_3 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.write(Kind::I64, offset, arg_3));
        let test = crate::compat::cpp_try!(r.block());
        let step = crate::compat::cpp_try!(r.block());
        let done = crate::compat::cpp_try!(r.block());
        crate::compat::cpp_try!(r.jump(test));
        crate::compat::cpp_try!(r.enter(test));
        let arg_10 = crate::compat::cpp_try!(r.read(Kind::I64, rounded));
        let arg_11 =
            crate::compat::cpp_try!(r.compare(ComparePredicate::Ult, Kind::I64, arg_10, total,));
        crate::compat::cpp_try!(r.branch(arg_11, step, done));
        crate::compat::cpp_try!(r.enter(step));
        let arg_14 = crate::compat::cpp_try!(r.integer(1));
        let arg_15 = crate::compat::cpp_try!(r.read(Kind::I64, rounded));
        let arg_16 = crate::compat::cpp_try!(r.binary(BinaryOp::Shl, Kind::I64, arg_15, arg_14));
        crate::compat::cpp_try!(r.write(Kind::I64, rounded, arg_16));
        let arg_18 = crate::compat::cpp_try!(r.integer(8));
        let arg_19 = crate::compat::cpp_try!(r.read(Kind::I64, offset));
        let arg_20 = crate::compat::cpp_try!(r.add(Kind::I64, arg_19, arg_18));
        crate::compat::cpp_try!(r.write(Kind::I64, offset, arg_20));
        crate::compat::cpp_try!(r.jump(test));
        crate::compat::cpp_try!(r.enter(done));
        Ok(())
    }

    // Support::allocation()
    fn allocation(&mut self) -> Result<(), StringError> {
        let next = crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_heap_next", 8_u64));
        let end = crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_heap_end", 8_u64));
        let small = crate::compat::cpp_try!(
            self.runtime_
                .global(b"__cppgm_free_small", (8 * ((kSmallLimit / 16) + 1)) as u64)
        );
        let medium =
            crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_free_medium", (8 * 8) as u64));
        let mmap =
            crate::compat::cpp_try!(
                self.function(b"__cppgm_mmap", Kind::Ptr, &[Kind::I64], false,)
            );
        let munmap = crate::compat::cpp_try!(self.function(
            b"__cppgm_munmap",
            Kind::Void,
            &[Kind::Ptr, Kind::I64],
            false,
        ));
        let allocate_symbol = crate::compat::cpp_try!(self.function(
            b"__cppgm_allocate",
            Kind::Ptr,
            &[Kind::I64],
            true,
        ));
        {
            let mut body_loan = self.runtime_.routine(allocate_symbol);
            let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
            let mut scope = Support::new(&mut runtime);
            let total = crate::compat::cpp_try!(r.local(Kind::I64));
            let rounded = crate::compat::cpp_try!(r.local(Kind::I64));
            let offset = crate::compat::cpp_try!(r.local(Kind::I64));
            let list = crate::compat::cpp_try!(r.local(Kind::Ptr));
            let empty = crate::compat::cpp_try!(r.block());
            let small_block = crate::compat::cpp_try!(r.block());
            let larger = crate::compat::cpp_try!(r.block());
            let medium_block = crate::compat::cpp_try!(r.block());
            let pop = crate::compat::cpp_try!(r.block());
            let bump = crate::compat::cpp_try!(r.block());
            let carve = crate::compat::cpp_try!(r.block());
            let refill = crate::compat::cpp_try!(r.block());
            let large = crate::compat::cpp_try!(r.block());
            let exhausted = crate::compat::cpp_try!(r.block());
            let mapped = crate::compat::cpp_try!(r.block());
            let refilled = crate::compat::cpp_try!(r.block());
            let possible = crate::compat::cpp_try!(r.block());
            let arg_26 = crate::compat::cpp_try!(r.integer(kSizeLimit));
            let arg_27 = r.param(0_u32);
            let arg_28 = crate::compat::cpp_try!(r.compare(
                ComparePredicate::Uge,
                Kind::I64,
                arg_27,
                arg_26,
            ));
            crate::compat::cpp_try!(r.branch(arg_28, exhausted, possible));
            crate::compat::cpp_try!(r.enter(possible));
            let arg_31 = crate::compat::cpp_try!(r.integer(-16));
            let arg_32 = crate::compat::cpp_try!(r.integer(15));
            let arg_33 = r.param(0_u32);
            let arg_34 = crate::compat::cpp_try!(r.add(Kind::I64, arg_33, arg_32));
            let mut size =
                crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, arg_34, arg_31,));
            crate::compat::cpp_try!(r.write(Kind::I64, total, size));
            let arg_37 = crate::compat::cpp_try!(r.integer(0));
            let arg_38 = crate::compat::cpp_try!(r.equal(Kind::I64, size, arg_37));
            crate::compat::cpp_try!(r.branch(arg_38, empty, small_block));
            crate::compat::cpp_try!(r.enter(empty));
            let arg_41 = crate::compat::cpp_try!(r.integer(16));
            crate::compat::cpp_try!(r.write(Kind::I64, total, arg_41));
            crate::compat::cpp_try!(r.jump(small_block));
            crate::compat::cpp_try!(r.enter(small_block));
            let arg_45 = crate::compat::cpp_try!(r.read(Kind::I64, total));
            size = arg_45;
            let small_list = crate::compat::cpp_try!(r.block());
            let arg_47 = crate::compat::cpp_try!(r.integer(kSmallLimit));
            let arg_48 =
                crate::compat::cpp_try!(r.compare(ComparePredicate::Ule, Kind::I64, size, arg_47,));
            crate::compat::cpp_try!(r.branch(arg_48, small_list, larger));
            crate::compat::cpp_try!(r.enter(small_list));
            let small_lists = crate::compat::cpp_try!(r.address(small));
            let arg_52 = crate::compat::cpp_try!(r.integer(1));
            let arg_53 = crate::compat::cpp_try!(r.binary(BinaryOp::UShr, Kind::I64, size, arg_52));
            let arg_54 = crate::compat::cpp_try!(r.at_value(small_lists, arg_53));
            crate::compat::cpp_try!(r.write(Kind::Ptr, list, arg_54));
            crate::compat::cpp_try!(r.jump(pop));
            crate::compat::cpp_try!(r.enter(larger));
            let arg_58 = crate::compat::cpp_try!(r.integer(kMediumLimit));
            let arg_59 =
                crate::compat::cpp_try!(r.compare(ComparePredicate::Ugt, Kind::I64, size, arg_58,));
            crate::compat::cpp_try!(r.branch(arg_59, large, medium_block));
            crate::compat::cpp_try!(r.enter(medium_block));
            crate::compat::cpp_try!(scope.size_class(&mut r, size, rounded, offset));
            let arg_63 = crate::compat::cpp_try!(r.read(Kind::I64, rounded));
            crate::compat::cpp_try!(r.write(Kind::I64, total, arg_63));
            let medium_lists = crate::compat::cpp_try!(r.address(medium));
            let arg_66 = crate::compat::cpp_try!(r.read(Kind::I64, offset));
            let arg_67 = crate::compat::cpp_try!(r.at_value(medium_lists, arg_66));
            crate::compat::cpp_try!(r.write(Kind::Ptr, list, arg_67));
            crate::compat::cpp_try!(r.jump(pop));
            crate::compat::cpp_try!(r.enter(pop));
            let arg_71 = crate::compat::cpp_try!(r.read(Kind::Ptr, list));
            let head = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_71, 0));
            let reuse = crate::compat::cpp_try!(r.block());
            let arg_74 = crate::compat::cpp_try!(r.integer(0));
            let arg_75 = crate::compat::cpp_try!(r.equal(Kind::Ptr, head, arg_74));
            crate::compat::cpp_try!(r.branch(arg_75, bump, reuse));
            crate::compat::cpp_try!(r.enter(reuse));
            let rest = crate::compat::cpp_try!(r.load(Kind::Ptr, head, 0));
            let arg_79 = crate::compat::cpp_try!(r.read(Kind::Ptr, list));
            crate::compat::cpp_try!(r.store(Kind::Ptr, rest, arg_79, 0));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, head));
            crate::compat::cpp_try!(r.enter(bump));
            let arg_83 = crate::compat::cpp_try!(r.address(next));
            let start = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_83, 0));
            let arg_85 = crate::compat::cpp_try!(r.integer(kHeaderBytes));
            let arg_86 = crate::compat::cpp_try!(r.read(Kind::I64, total));
            let limit = crate::compat::cpp_try!(r.add(Kind::I64, arg_86, arg_85));
            let after = crate::compat::cpp_try!(r.at_value(start, limit));
            let fits = crate::compat::cpp_try!(r.block());
            let arg_90 = crate::compat::cpp_try!(r.integer(0));
            let arg_91 = crate::compat::cpp_try!(r.equal(Kind::Ptr, start, arg_90));
            crate::compat::cpp_try!(r.branch(arg_91, refill, fits));
            crate::compat::cpp_try!(r.enter(fits));
            let arg_94 = crate::compat::cpp_try!(r.address(end));
            let arg_95 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_94, 0));
            let arg_96 =
                crate::compat::cpp_try!(
                    r.compare(ComparePredicate::Ugt, Kind::Ptr, after, arg_95,)
                );
            crate::compat::cpp_try!(r.branch(arg_96, refill, carve));
            crate::compat::cpp_try!(r.enter(carve));
            let arg_99 = crate::compat::cpp_try!(r.address(next));
            crate::compat::cpp_try!(r.store(Kind::Ptr, after, arg_99, 0));
            let arg_101 = crate::compat::cpp_try!(r.read(Kind::I64, total));
            crate::compat::cpp_try!(r.store(Kind::I64, arg_101, start, 0));
            let arg_103 = crate::compat::cpp_try!(r.at(start, kHeaderBytes));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_103));
            crate::compat::cpp_try!(r.enter(refill));
            let arg_106 = crate::compat::cpp_try!(r.integer(kChunkBytes));
            let chunk = crate::compat::cpp_try!(r.call(Kind::Ptr, mmap, &[arg_106]));
            let arg_108 = crate::compat::cpp_try!(r.integer(0));
            let arg_109 = crate::compat::cpp_try!(r.equal(Kind::Ptr, chunk, arg_108));
            crate::compat::cpp_try!(r.branch(arg_109, exhausted, refilled));
            crate::compat::cpp_try!(r.enter(refilled));
            let arg_112 = crate::compat::cpp_try!(r.address(next));
            crate::compat::cpp_try!(r.store(Kind::Ptr, chunk, arg_112, 0));
            let chunk_end = crate::compat::cpp_try!(r.at(chunk, kChunkBytes));
            let arg_115 = crate::compat::cpp_try!(r.address(end));
            crate::compat::cpp_try!(r.store(Kind::Ptr, chunk_end, arg_115, 0));
            crate::compat::cpp_try!(r.jump(bump));
            crate::compat::cpp_try!(r.enter(large));
            let arg_119 = crate::compat::cpp_try!(r.integer(kHeaderBytes));
            let arg_120 = crate::compat::cpp_try!(r.add(Kind::I64, size, arg_119));
            let block = crate::compat::cpp_try!(r.call(Kind::Ptr, mmap, &[arg_120]));
            let arg_122 = crate::compat::cpp_try!(r.integer(0));
            let arg_123 = crate::compat::cpp_try!(r.equal(Kind::Ptr, block, arg_122));
            crate::compat::cpp_try!(r.branch(arg_123, exhausted, mapped));
            crate::compat::cpp_try!(r.enter(mapped));
            crate::compat::cpp_try!(r.store(Kind::I64, size, block, 0));
            let arg_127 = crate::compat::cpp_try!(r.at(block, kHeaderBytes));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_127));
            crate::compat::cpp_try!(r.enter(exhausted));
            let arg_130 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_130));
        }
        let release_symbol = crate::compat::cpp_try!(self.function(
            b"__cppgm_release",
            Kind::Void,
            &[Kind::Ptr],
            true,
        ));
        {
            crate::compat::cpp_try!(self.build_release(release_symbol, small, medium, munmap));
        }
        let operator_new = crate::compat::cpp_try!(self.function(
            b"__cppgm_operator_new",
            Kind::Ptr,
            &[Kind::I64],
            true,
        ));
        {
            let mut body_loan = self.runtime_.routine(operator_new);
            let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
            let mut scope = Support::new(&mut runtime);
            let failed = crate::compat::cpp_try!(r.block());
            let done = crate::compat::cpp_try!(r.block());
            let arg_193 = r.param(0_u32);
            let block = crate::compat::cpp_try!(r.call(Kind::Ptr, allocate_symbol, &[arg_193]));
            let arg_195 = crate::compat::cpp_try!(r.integer(0));
            let arg_196 = crate::compat::cpp_try!(r.equal(Kind::Ptr, block, arg_195));
            crate::compat::cpp_try!(r.branch(arg_196, failed, done));
            crate::compat::cpp_try!(r.enter(failed));
            let arg_199 = crate::compat::cpp_try!(scope.terminate());
            crate::compat::cpp_try!(r.call(Kind::Void, arg_199, &[]));
            crate::compat::cpp_try!(r.unreachable());
            crate::compat::cpp_try!(r.enter(done));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, block));
        }
        for &name in kAllocateNames {
            crate::compat::cpp_try!(self.runtime_.alias(name, operator_new));
        }
        for &name in kReleaseNames {
            crate::compat::cpp_try!(self.runtime_.alias(name, release_symbol));
        }
        for form in kArrayForms {
            let allocates = form.allocates;
            let result = if allocates { Kind::Ptr } else { Kind::Void };
            let scalar = crate::compat::cpp_try!(self.function(
                form.scalar,
                result,
                &[if allocates { Kind::I64 } else { Kind::Ptr }],
                false,
            ));
            let array = crate::compat::cpp_try!(self.function(
                form.array,
                result,
                &[if allocates { Kind::I64 } else { Kind::Ptr }],
                true,
            ));
            let mut body_loan = self.runtime_.routine(array);
            let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
            let arg_209 = r.param(0_u32);
            let value = crate::compat::cpp_try!(r.call(result, scalar, &[arg_209]));
            if allocates {
                crate::compat::cpp_try!(r.ret(Kind::Ptr, value));
            } else {
                crate::compat::cpp_try!(r.ret_void());
            }
        }
        crate::compat::cpp_try!(self.runtime_.alias(b"malloc", allocate_symbol));
        crate::compat::cpp_try!(self.runtime_.alias(b"free", release_symbol));
        crate::compat::cpp_try!(self.c_allocation(allocate_symbol, release_symbol));
        Ok(())
    }

    fn build_release(
        &mut self,
        release_symbol: u32,
        small: u32,
        medium: u32,
        munmap: u32,
    ) -> Result<(), StringError> {
        let mut body_loan = self.runtime_.routine(release_symbol);
        let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
        let mut scope = Support::new(&mut runtime);
        let rounded = crate::compat::cpp_try!(r.local(Kind::I64));
        let offset = crate::compat::cpp_try!(r.local(Kind::I64));
        let list = crate::compat::cpp_try!(r.local(Kind::Ptr));
        let some = crate::compat::cpp_try!(r.block());
        let small_block = crate::compat::cpp_try!(r.block());
        let larger = crate::compat::cpp_try!(r.block());
        let medium_block = crate::compat::cpp_try!(r.block());
        let push = crate::compat::cpp_try!(r.block());
        let large = crate::compat::cpp_try!(r.block());
        let none = crate::compat::cpp_try!(r.block());
        let arg_144 = crate::compat::cpp_try!(r.integer(0));
        let arg_145 = r.param(0_u32);
        let arg_146 = crate::compat::cpp_try!(r.equal(Kind::Ptr, arg_145, arg_144));
        crate::compat::cpp_try!(r.branch(arg_146, none, some));
        crate::compat::cpp_try!(r.enter(none));
        crate::compat::cpp_try!(r.ret_void());
        crate::compat::cpp_try!(r.enter(some));
        let arg_151 = r.param(0_u32);
        let header = crate::compat::cpp_try!(r.at(arg_151, -kHeaderBytes));
        let size = crate::compat::cpp_try!(r.load(Kind::I64, header, 0));
        let arg_154 = crate::compat::cpp_try!(r.integer(kSmallLimit));
        let arg_155 =
            crate::compat::cpp_try!(r.compare(ComparePredicate::Ule, Kind::I64, size, arg_154,));
        crate::compat::cpp_try!(r.branch(arg_155, small_block, larger));
        crate::compat::cpp_try!(r.enter(small_block));
        let small_lists = crate::compat::cpp_try!(r.address(small));
        let arg_159 = crate::compat::cpp_try!(r.integer(1));
        let arg_160 = crate::compat::cpp_try!(r.binary(BinaryOp::UShr, Kind::I64, size, arg_159,));
        let arg_161 = crate::compat::cpp_try!(r.at_value(small_lists, arg_160));
        crate::compat::cpp_try!(r.write(Kind::Ptr, list, arg_161));
        crate::compat::cpp_try!(r.jump(push));
        crate::compat::cpp_try!(r.enter(larger));
        let arg_165 = crate::compat::cpp_try!(r.integer(kMediumLimit));
        let arg_166 =
            crate::compat::cpp_try!(r.compare(ComparePredicate::Ugt, Kind::I64, size, arg_165,));
        crate::compat::cpp_try!(r.branch(arg_166, large, medium_block));
        crate::compat::cpp_try!(r.enter(medium_block));
        crate::compat::cpp_try!(scope.size_class(&mut r, size, rounded, offset));
        let medium_lists = crate::compat::cpp_try!(r.address(medium));
        let arg_171 = crate::compat::cpp_try!(r.read(Kind::I64, offset));
        let arg_172 = crate::compat::cpp_try!(r.at_value(medium_lists, arg_171));
        crate::compat::cpp_try!(r.write(Kind::Ptr, list, arg_172));
        crate::compat::cpp_try!(r.jump(push));
        crate::compat::cpp_try!(r.enter(push));
        let arg_176 = r.param(0_u32);
        let arg_177 = crate::compat::cpp_try!(r.read(Kind::Ptr, list));
        let arg_178 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_177, 0));
        crate::compat::cpp_try!(r.store(Kind::Ptr, arg_178, arg_176, 0));
        let arg_180 = crate::compat::cpp_try!(r.read(Kind::Ptr, list));
        let arg_181 = r.param(0_u32);
        crate::compat::cpp_try!(r.store(Kind::Ptr, arg_181, arg_180, 0));
        crate::compat::cpp_try!(r.ret_void());
        crate::compat::cpp_try!(r.enter(large));
        let arg_185 = crate::compat::cpp_try!(r.integer(kHeaderBytes));
        let arg_186 = crate::compat::cpp_try!(r.add(Kind::I64, size, arg_185));
        crate::compat::cpp_try!(r.call(Kind::Void, munmap, &[header, arg_186]));
        crate::compat::cpp_try!(r.ret_void());

        Ok(())
    }

    // Support::copy_words(RoutineBuilder& r, Value to, Value from, Value bytes)
    fn copy_words(
        &mut self,
        r: &mut RoutineBuilder,
        to: Value,
        from: Value,
        bytes: Value,
    ) -> Result<(), StringError> {
        let at = crate::compat::cpp_try!(r.local(Kind::I64));
        let arg_2 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.write(Kind::I64, at, arg_2));
        let test = crate::compat::cpp_try!(r.block());
        let body = crate::compat::cpp_try!(r.block());
        let done = crate::compat::cpp_try!(r.block());
        crate::compat::cpp_try!(r.jump(test));
        crate::compat::cpp_try!(r.enter(test));
        let arg_9 = crate::compat::cpp_try!(r.read(Kind::I64, at));
        let arg_10 =
            crate::compat::cpp_try!(r.compare(ComparePredicate::Ult, Kind::I64, arg_9, bytes,));
        crate::compat::cpp_try!(r.branch(arg_10, body, done));
        crate::compat::cpp_try!(r.enter(body));
        let offset = crate::compat::cpp_try!(r.read(Kind::I64, at));
        let word = if from.kind == ValueKind::None {
            let arg_14 = crate::compat::cpp_try!(r.integer(0));
            arg_14
        } else {
            let arg_15 = crate::compat::cpp_try!(r.at_value(from, offset));
            let arg_16 = crate::compat::cpp_try!(r.load(Kind::I64, arg_15, 0));
            arg_16
        };
        let arg_17 = crate::compat::cpp_try!(r.at_value(to, offset));
        crate::compat::cpp_try!(r.store(Kind::I64, word, arg_17, 0));
        let arg_19 = crate::compat::cpp_try!(r.integer(8));
        let arg_20 = crate::compat::cpp_try!(r.add(Kind::I64, offset, arg_19));
        crate::compat::cpp_try!(r.write(Kind::I64, at, arg_20));
        crate::compat::cpp_try!(r.jump(test));
        crate::compat::cpp_try!(r.enter(done));
        Ok(())
    }

    // Support::c_allocation(SymbolId allocate_symbol, SymbolId release_symbol)
    fn c_allocation(
        &mut self,
        allocate_symbol: SymbolId,
        release_symbol: SymbolId,
    ) -> Result<(), StringError> {
        {
            let arg_1 = crate::compat::cpp_try!(self.function(
                b"calloc",
                Kind::Ptr,
                &[Kind::I64, Kind::I64],
                true,
            ));
            let mut body_loan = self.runtime_.routine(arg_1);
            let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
            let mut scope = Support::new(&mut runtime);
            let check = crate::compat::cpp_try!(r.block());
            let overflow = crate::compat::cpp_try!(r.block());
            let sized = crate::compat::cpp_try!(r.block());
            let failed = crate::compat::cpp_try!(r.block());
            let clear = crate::compat::cpp_try!(r.block());
            let arg_8 = r.param(1_u32);
            let arg_9 = r.param(0_u32);
            let bytes = crate::compat::cpp_try!(r.binary(BinaryOp::Mul, Kind::I64, arg_9, arg_8));
            let arg_11 = crate::compat::cpp_try!(r.integer(0));
            let arg_12 = r.param(1_u32);
            let arg_13 = crate::compat::cpp_try!(r.equal(Kind::I64, arg_12, arg_11));
            crate::compat::cpp_try!(r.branch(arg_13, sized, check));
            crate::compat::cpp_try!(r.enter(check));
            let arg_16 = r.param(0_u32);
            let arg_17 = r.param(1_u32);
            let arg_18 =
                crate::compat::cpp_try!(r.binary(BinaryOp::UDiv, Kind::I64, bytes, arg_17,));
            let arg_19 = crate::compat::cpp_try!(r.equal(Kind::I64, arg_18, arg_16));
            crate::compat::cpp_try!(r.branch(arg_19, sized, overflow));
            crate::compat::cpp_try!(r.enter(overflow));
            let arg_22 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_22));
            crate::compat::cpp_try!(r.enter(sized));
            let block = crate::compat::cpp_try!(r.call(Kind::Ptr, allocate_symbol, &[bytes]));
            let arg_26 = crate::compat::cpp_try!(r.integer(0));
            let arg_27 = crate::compat::cpp_try!(r.equal(Kind::Ptr, block, arg_26));
            crate::compat::cpp_try!(r.branch(arg_27, failed, clear));
            crate::compat::cpp_try!(r.enter(failed));
            let arg_30 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_30));
            crate::compat::cpp_try!(r.enter(clear));
            let block_bytes = crate::compat::cpp_try!(r.load(Kind::I64, block, -kHeaderBytes));
            let reused = crate::compat::cpp_try!(r.block());
            let zeroed = crate::compat::cpp_try!(r.block());
            let arg_36 = crate::compat::cpp_try!(r.integer(kMediumLimit));
            let arg_37 = crate::compat::cpp_try!(r.compare(
                ComparePredicate::Ugt,
                Kind::I64,
                block_bytes,
                arg_36,
            ));
            crate::compat::cpp_try!(r.branch(arg_37, zeroed, reused));
            crate::compat::cpp_try!(r.enter(reused));
            crate::compat::cpp_try!(scope.copy_words(&mut r, block, Value::none(), block_bytes,));
            crate::compat::cpp_try!(r.jump(zeroed));
            crate::compat::cpp_try!(r.enter(zeroed));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, block));
        }
        {
            let arg_44 = crate::compat::cpp_try!(self.function(
                b"realloc",
                Kind::Ptr,
                &[Kind::Ptr, Kind::I64],
                true,
            ));
            let mut body_loan = self.runtime_.routine(arg_44);
            let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
            let mut scope = Support::new(&mut runtime);
            let fresh = crate::compat::cpp_try!(r.block());
            let existing = crate::compat::cpp_try!(r.block());
            let grow = crate::compat::cpp_try!(r.block());
            let keep = crate::compat::cpp_try!(r.block());
            let failed = crate::compat::cpp_try!(r.block());
            let copy = crate::compat::cpp_try!(r.block());
            let arg_52 = crate::compat::cpp_try!(r.integer(0));
            let arg_53 = r.param(0_u32);
            let arg_54 = crate::compat::cpp_try!(r.equal(Kind::Ptr, arg_53, arg_52));
            crate::compat::cpp_try!(r.branch(arg_54, fresh, existing));
            crate::compat::cpp_try!(r.enter(fresh));
            let arg_57 = r.param(1_u32);
            let arg_58 = crate::compat::cpp_try!(r.call(Kind::Ptr, allocate_symbol, &[arg_57]));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_58));
            crate::compat::cpp_try!(r.enter(existing));
            let arg_61 = r.param(0_u32);
            let old_bytes = crate::compat::cpp_try!(r.load(Kind::I64, arg_61, -kHeaderBytes));
            let arg_63 = r.param(1_u32);
            let arg_64 = crate::compat::cpp_try!(r.compare(
                ComparePredicate::Ule,
                Kind::I64,
                arg_63,
                old_bytes,
            ));
            crate::compat::cpp_try!(r.branch(arg_64, keep, grow));
            crate::compat::cpp_try!(r.enter(keep));
            let arg_67 = r.param(0_u32);
            crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_67));
            crate::compat::cpp_try!(r.enter(grow));
            let mremap = crate::compat::cpp_try!(scope.function(
                b"__cppgm_mremap",
                Kind::Ptr,
                &[Kind::Ptr, Kind::I64, Kind::I64],
                false,
            ));
            let sized = crate::compat::cpp_try!(r.block());
            let remap = crate::compat::cpp_try!(r.block());
            let r#move = crate::compat::cpp_try!(r.block());
            let remapped = crate::compat::cpp_try!(r.block());
            let arg_75 = crate::compat::cpp_try!(r.integer(kMediumLimit));
            let arg_76 = crate::compat::cpp_try!(r.compare(
                ComparePredicate::Ugt,
                Kind::I64,
                old_bytes,
                arg_75,
            ));
            crate::compat::cpp_try!(r.branch(arg_76, sized, r#move));
            crate::compat::cpp_try!(r.enter(sized));
            let arg_79 = crate::compat::cpp_try!(r.integer(kSizeLimit));
            let arg_80 = r.param(1_u32);
            let arg_81 = crate::compat::cpp_try!(r.compare(
                ComparePredicate::Ult,
                Kind::I64,
                arg_80,
                arg_79,
            ));
            crate::compat::cpp_try!(r.branch(arg_81, remap, r#move));
            crate::compat::cpp_try!(r.enter(remap));
            let arg_84 = crate::compat::cpp_try!(r.integer(-16));
            let arg_85 = crate::compat::cpp_try!(r.integer(15));
            let arg_86 = r.param(1_u32);
            let arg_87 = crate::compat::cpp_try!(r.add(Kind::I64, arg_86, arg_85));
            let new_bytes =
                crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, arg_87, arg_84,));
            let arg_89 = r.param(0_u32);
            let header = crate::compat::cpp_try!(r.at(arg_89, -kHeaderBytes));
            let arg_91 = crate::compat::cpp_try!(r.integer(kHeaderBytes));
            let arg_92 = crate::compat::cpp_try!(r.add(Kind::I64, old_bytes, arg_91));
            let arg_93 = crate::compat::cpp_try!(r.integer(kHeaderBytes));
            let arg_94 = crate::compat::cpp_try!(r.add(Kind::I64, new_bytes, arg_93));
            let mapping =
                crate::compat::cpp_try!(r.call(Kind::Ptr, mremap, &[header, arg_92, arg_94],));
            let arg_96 = crate::compat::cpp_try!(r.integer(0));
            let arg_97 = crate::compat::cpp_try!(r.equal(Kind::Ptr, mapping, arg_96));
            crate::compat::cpp_try!(r.branch(arg_97, failed, remapped));
            crate::compat::cpp_try!(r.enter(remapped));
            crate::compat::cpp_try!(r.store(Kind::I64, new_bytes, mapping, 0));
            let arg_101 = crate::compat::cpp_try!(r.at(mapping, kHeaderBytes));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_101));
            crate::compat::cpp_try!(r.enter(r#move));
            let arg_104 = r.param(1_u32);
            let block = crate::compat::cpp_try!(r.call(Kind::Ptr, allocate_symbol, &[arg_104]));
            let arg_106 = crate::compat::cpp_try!(r.integer(0));
            let arg_107 = crate::compat::cpp_try!(r.equal(Kind::Ptr, block, arg_106));
            crate::compat::cpp_try!(r.branch(arg_107, failed, copy));
            crate::compat::cpp_try!(r.enter(failed));
            let arg_110 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_110));
            crate::compat::cpp_try!(r.enter(copy));
            let arg_113 = r.param(0_u32);
            crate::compat::cpp_try!(scope.copy_words(&mut r, block, arg_113, old_bytes));
            let arg_115 = r.param(0_u32);
            crate::compat::cpp_try!(r.call(Kind::Void, release_symbol, &[arg_115]));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, block));
        }
        Ok(())
    }

    // Support::exit_handlers()
    fn exit_handlers(&mut self) -> Result<(), StringError> {
        {
            let arg_1 = crate::compat::cpp_try!(self.function(
                b"__cxa_guard_acquire",
                Kind::I32,
                &[Kind::Ptr],
                true,
            ));
            let mut body_loan = self.runtime_.routine(arg_1);
            let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
            let done = crate::compat::cpp_try!(r.block());
            let pending = crate::compat::cpp_try!(r.block());
            let arg_5 = r.param(0_u32);
            let arg_6 = crate::compat::cpp_try!(r.load(Kind::I8, arg_5, 0));
            crate::compat::cpp_try!(r.branch(arg_6, done, pending));
            crate::compat::cpp_try!(r.enter(done));
            let arg_9 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.ret(Kind::I32, arg_9));
            crate::compat::cpp_try!(r.enter(pending));
            let arg_12 = crate::compat::cpp_try!(r.integer(1));
            crate::compat::cpp_try!(r.ret(Kind::I32, arg_12));
        }
        {
            let arg_14 = crate::compat::cpp_try!(self.function(
                b"__cxa_guard_release",
                Kind::Void,
                &[Kind::Ptr],
                true,
            ));
            let mut body_loan = self.runtime_.routine(arg_14);
            let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
            let arg_16 = r.param(0_u32);
            let arg_17 = crate::compat::cpp_try!(r.integer(1));
            crate::compat::cpp_try!(r.store(Kind::I8, arg_17, arg_16, 0));
            crate::compat::cpp_try!(r.ret_void());
        }
        {
            let arg_20 = crate::compat::cpp_try!(self.function(
                b"__cxa_guard_abort",
                Kind::Void,
                &[Kind::Ptr],
                true,
            ));
            let mut body_loan = self.runtime_.routine(arg_20);
            let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
            crate::compat::cpp_try!(r.ret_void());
        }
        let head = crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_atexit_head", 0_u64));
        let thread_head =
            crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_thread_atexit_head", 0_u64));
        let arg_25 =
            crate::compat::cpp_try!(self.function(b"atexit", Kind::I32, &[Kind::Ptr], true,));
        let arg_26 = crate::compat::cpp_try!(self.function(
            b"__cxa_atexit",
            Kind::I32,
            &[Kind::Ptr, Kind::Ptr, Kind::Ptr],
            true,
        ));
        let arg_27 = crate::compat::cpp_try!(self.function(
            b"__cxa_thread_atexit",
            Kind::I32,
            &[Kind::Ptr, Kind::Ptr, Kind::Ptr],
            true,
        ));
        let symbols = [arg_25, arg_26, arg_27];
        for (k, symbol_entry) in symbols.iter().enumerate() {
            let list = if k == 2 { thread_head } else { head };
            let mut body_loan = self.runtime_.routine(*symbol_entry);
            let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
            let mut scope = Support::new(&mut runtime);
            let arg_29 = crate::compat::cpp_try!(r.integer(24));
            let arg_30 = crate::compat::cpp_try!(scope.allocate());
            let node = crate::compat::cpp_try!(r.call(Kind::Ptr, arg_30, &[arg_29]));
            let arg_32 = r.param(0_u32);
            crate::compat::cpp_try!(r.store(Kind::Ptr, arg_32, node, 0));
            let arg_34 = crate::compat::cpp_try!(r.address(list));
            let next = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_34, 0));
            crate::compat::cpp_try!(r.store(Kind::Ptr, next, node, 8));
            let argument = if k == 0 {
                crate::compat::cpp_try!(r.integer(0))
            } else {
                r.param(1)
            };
            crate::compat::cpp_try!(r.store(Kind::Ptr, argument, node, 16));
            let arg_40 = crate::compat::cpp_try!(r.address(list));
            crate::compat::cpp_try!(r.store(Kind::Ptr, node, arg_40, 0));
            let arg_42 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.ret(Kind::I32, arg_42));
        }
        Ok(())
    }

    // Support::type_kind()
    fn type_kind(&mut self) -> Result<(), StringError> {
        let arg_1 = crate::compat::cpp_try!(self.runtime_.defined(b"__cppgm_type_kind"));
        if arg_1 {
            return Ok(());
        }
        let symbol = crate::compat::cpp_try!(self.function(
            b"__cppgm_type_kind",
            Kind::I64,
            &[Kind::Ptr],
            true,
        ));
        let mut body_loan = self.runtime_.routine(symbol);
        let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
        let scope = Support::new(&mut runtime);
        let arg_4 = r.param(0_u32);
        let vptr = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_4, 0));
        for (k, vtable_name) in kVtableNames[..9].iter().enumerate() {
            let found = crate::compat::cpp_try!(r.block());
            let next = crate::compat::cpp_try!(r.block());
            let arg_8 = crate::compat::cpp_try!(scope.runtime_.global(vtable_name, 0_u64));
            let arg_9 = crate::compat::cpp_try!(r.address(arg_8));
            let expected = crate::compat::cpp_try!(r.at(arg_9, 16));
            let arg_11 = crate::compat::cpp_try!(r.equal(Kind::Ptr, vptr, expected));
            crate::compat::cpp_try!(r.branch(arg_11, found, next));
            crate::compat::cpp_try!(r.enter(found));
            let arg_14 = crate::compat::cpp_try!(r.integer((k as i64) + 1));
            crate::compat::cpp_try!(r.ret(Kind::I64, arg_14));
            crate::compat::cpp_try!(r.enter(next));
        }
        let arg_17 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.ret(Kind::I64, arg_17));
        Ok(())
    }

    // Support::type_equal()
    fn type_equal(&mut self) -> Result<(), StringError> {
        let arg_1 = crate::compat::cpp_try!(self.runtime_.defined(b"__cppgm_type_equal"));
        if arg_1 {
            return Ok(());
        }
        let symbol = crate::compat::cpp_try!(self.function(
            b"__cppgm_type_equal",
            Kind::I64,
            &[Kind::Ptr, Kind::Ptr],
            true,
        ));
        let mut body_loan = self.runtime_.routine(symbol);
        let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
        let a = crate::compat::cpp_try!(r.local(Kind::Ptr));
        let b = crate::compat::cpp_try!(r.local(Kind::Ptr));
        let same = crate::compat::cpp_try!(r.block());
        let differ = crate::compat::cpp_try!(r.block());
        let names = crate::compat::cpp_try!(r.block());
        let unique = crate::compat::cpp_try!(r.block());
        let r#loop = crate::compat::cpp_try!(r.block());
        let step = crate::compat::cpp_try!(r.block());
        let check_b = crate::compat::cpp_try!(r.block());
        let compare_names = crate::compat::cpp_try!(r.block());
        let ended = crate::compat::cpp_try!(r.block());
        let arg_15 = r.param(1_u32);
        let arg_16 = r.param(0_u32);
        let arg_17 = crate::compat::cpp_try!(r.equal(Kind::Ptr, arg_16, arg_15));
        crate::compat::cpp_try!(r.branch(arg_17, same, names));
        crate::compat::cpp_try!(r.enter(names));
        let arg_20 = r.param(0_u32);
        let name_a = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_20, kTypeName));
        let arg_22 = r.param(1_u32);
        let name_b = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_22, kTypeName));
        crate::compat::cpp_try!(r.write(Kind::Ptr, a, name_a));
        crate::compat::cpp_try!(r.write(Kind::Ptr, b, name_b));
        let arg_26 = crate::compat::cpp_try!(r.equal(Kind::Ptr, name_a, name_b));
        crate::compat::cpp_try!(r.branch(arg_26, same, unique));
        crate::compat::cpp_try!(r.enter(unique));
        let arg_29 = crate::compat::cpp_try!(r.integer(42));
        let arg_30 = crate::compat::cpp_try!(r.load(Kind::I8, name_a, 0));
        let arg_31 = crate::compat::cpp_try!(r.equal(Kind::I8, arg_30, arg_29));
        crate::compat::cpp_try!(r.branch(arg_31, differ, check_b));
        crate::compat::cpp_try!(r.enter(check_b));
        let arg_34 = crate::compat::cpp_try!(r.integer(42));
        let arg_35 = crate::compat::cpp_try!(r.load(Kind::I8, name_b, 0));
        let arg_36 = crate::compat::cpp_try!(r.equal(Kind::I8, arg_35, arg_34));
        crate::compat::cpp_try!(r.branch(arg_36, differ, r#loop));
        crate::compat::cpp_try!(r.enter(r#loop));
        let arg_39 = crate::compat::cpp_try!(r.read(Kind::Ptr, a));
        let x = crate::compat::cpp_try!(r.load(Kind::I8, arg_39, 0));
        let arg_41 = crate::compat::cpp_try!(r.read(Kind::Ptr, b));
        let y = crate::compat::cpp_try!(r.load(Kind::I8, arg_41, 0));
        let arg_43 = crate::compat::cpp_try!(r.equal(Kind::I8, x, y));
        crate::compat::cpp_try!(r.branch(arg_43, compare_names, differ));
        crate::compat::cpp_try!(r.enter(compare_names));
        let arg_46 = crate::compat::cpp_try!(r.integer(0));
        let arg_47 = crate::compat::cpp_try!(r.equal(Kind::I8, x, arg_46));
        crate::compat::cpp_try!(r.branch(arg_47, ended, step));
        crate::compat::cpp_try!(r.enter(step));
        let arg_50 = crate::compat::cpp_try!(r.read(Kind::Ptr, a));
        let arg_51 = crate::compat::cpp_try!(r.at(arg_50, 1));
        crate::compat::cpp_try!(r.write(Kind::Ptr, a, arg_51));
        let arg_53 = crate::compat::cpp_try!(r.read(Kind::Ptr, b));
        let arg_54 = crate::compat::cpp_try!(r.at(arg_53, 1));
        crate::compat::cpp_try!(r.write(Kind::Ptr, b, arg_54));
        crate::compat::cpp_try!(r.jump(r#loop));
        crate::compat::cpp_try!(r.enter(ended));
        crate::compat::cpp_try!(r.jump(same));
        crate::compat::cpp_try!(r.enter(same));
        let arg_60 = crate::compat::cpp_try!(r.integer(1));
        crate::compat::cpp_try!(r.ret(Kind::I64, arg_60));
        crate::compat::cpp_try!(r.enter(differ));
        let arg_63 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.ret(Kind::I64, arg_63));
        Ok(())
    }

    // Support::find_base()
    fn find_base(&mut self) -> Result<(), StringError> {
        let target = crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_search_target", 8_u64));
        let count = crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_search_count", 8_u64));
        let found = crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_search_address", 8_u64));
        let reached =
            crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_search_public", 8_u64));
        let ambiguous =
            crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_search_ambiguous", 8_u64));
        let kind = crate::compat::cpp_try!(self.function(
            b"__cppgm_type_kind",
            Kind::I64,
            &[Kind::Ptr],
            false,
        ));
        let equal = crate::compat::cpp_try!(self.function(
            b"__cppgm_type_equal",
            Kind::I64,
            &[Kind::Ptr, Kind::Ptr],
            false,
        ));
        let symbol = crate::compat::cpp_try!(self.function(
            b"__cppgm_find_base",
            Kind::Void,
            &[Kind::Ptr, Kind::Ptr, Kind::I64, Kind::I64],
            true,
        ));
        let mut body_loan = self.runtime_.routine(symbol);
        let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
        let r#type = r.param(0_u32);
        let object = r.param(1_u32);
        let open = r.param(2_u32);
        let real = r.param(3_u32);
        let r#match = crate::compat::cpp_try!(r.block());
        let bases = crate::compat::cpp_try!(r.block());
        let first = crate::compat::cpp_try!(r.block());
        let again = crate::compat::cpp_try!(r.block());
        let other = crate::compat::cpp_try!(r.block());
        let same = crate::compat::cpp_try!(r.block());
        let done = crate::compat::cpp_try!(r.block());
        let arg_21 = crate::compat::cpp_try!(r.address(target));
        let arg_22 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_21, 0));
        let arg_23 = crate::compat::cpp_try!(r.call(Kind::I64, equal, &[r#type, arg_22]));
        crate::compat::cpp_try!(r.branch(arg_23, r#match, bases));
        crate::compat::cpp_try!(r.enter(r#match));
        let arg_26 = crate::compat::cpp_try!(r.integer(0));
        let arg_27 = crate::compat::cpp_try!(r.address(count));
        let arg_28 = crate::compat::cpp_try!(r.load(Kind::I64, arg_27, 0));
        let arg_29 = crate::compat::cpp_try!(r.equal(Kind::I64, arg_28, arg_26));
        crate::compat::cpp_try!(r.branch(arg_29, first, again));
        crate::compat::cpp_try!(r.enter(first));
        let arg_32 = crate::compat::cpp_try!(r.address(count));
        let arg_33 = crate::compat::cpp_try!(r.integer(1));
        crate::compat::cpp_try!(r.store(Kind::I64, arg_33, arg_32, 0));
        let arg_35 = crate::compat::cpp_try!(r.address(found));
        crate::compat::cpp_try!(r.store(Kind::Ptr, object, arg_35, 0));
        let arg_37 = crate::compat::cpp_try!(r.address(reached));
        crate::compat::cpp_try!(r.store(Kind::I64, open, arg_37, 0));
        crate::compat::cpp_try!(r.ret_void());
        crate::compat::cpp_try!(r.enter(again));
        let arg_41 = crate::compat::cpp_try!(r.address(found));
        let arg_42 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_41, 0));
        let arg_43 = crate::compat::cpp_try!(r.equal(Kind::Ptr, arg_42, object));
        crate::compat::cpp_try!(r.branch(arg_43, same, other));
        crate::compat::cpp_try!(r.enter(other));
        let arg_46 = crate::compat::cpp_try!(r.address(ambiguous));
        let arg_47 = crate::compat::cpp_try!(r.integer(1));
        crate::compat::cpp_try!(r.store(Kind::I64, arg_47, arg_46, 0));
        crate::compat::cpp_try!(r.ret_void());
        crate::compat::cpp_try!(r.enter(same));
        let arg_51 = crate::compat::cpp_try!(r.address(reached));
        let arg_52 = crate::compat::cpp_try!(r.load(Kind::I64, arg_51, 0));
        let now_open = crate::compat::cpp_try!(r.binary(BinaryOp::Or, Kind::I64, arg_52, open));
        let arg_54 = crate::compat::cpp_try!(r.address(reached));
        crate::compat::cpp_try!(r.store(Kind::I64, now_open, arg_54, 0));
        crate::compat::cpp_try!(r.ret_void());
        crate::compat::cpp_try!(r.enter(bases));
        let code = crate::compat::cpp_try!(r.call(Kind::I64, kind, &[r#type]));
        let single = crate::compat::cpp_try!(r.block());
        let multiple = crate::compat::cpp_try!(r.block());
        let not_single = crate::compat::cpp_try!(r.block());
        let arg_62 = crate::compat::cpp_try!(r.integer(kSiClassType));
        let arg_63 = crate::compat::cpp_try!(r.equal(Kind::I64, code, arg_62));
        crate::compat::cpp_try!(r.branch(arg_63, single, not_single));
        crate::compat::cpp_try!(r.enter(single));
        let arg_66 = crate::compat::cpp_try!(r.load(Kind::Ptr, r#type, kSiBase));
        crate::compat::cpp_try!(r.call(Kind::Void, symbol, &[arg_66, object, open, real]));
        crate::compat::cpp_try!(r.ret_void());
        crate::compat::cpp_try!(r.enter(not_single));
        let arg_70 = crate::compat::cpp_try!(r.integer(kVmiClassType));
        let arg_71 = crate::compat::cpp_try!(r.equal(Kind::I64, code, arg_70));
        crate::compat::cpp_try!(r.branch(arg_71, multiple, done));
        crate::compat::cpp_try!(r.enter(multiple));
        let index = crate::compat::cpp_try!(r.local(Kind::I64));
        let child = crate::compat::cpp_try!(r.local(Kind::Ptr));
        let arg_76 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.write(Kind::I64, index, arg_76));
        let arg_78 = crate::compat::cpp_try!(r.load(Kind::U32, r#type, kVmiCount));
        let total =
            crate::compat::cpp_try!(r.convert(ConvertOp::ZExt, Kind::I64, Kind::U32, arg_78,));
        let test = crate::compat::cpp_try!(r.block());
        let body = crate::compat::cpp_try!(r.block());
        let located = crate::compat::cpp_try!(r.block());
        let present = crate::compat::cpp_try!(r.block());
        let virtual_base = crate::compat::cpp_try!(r.block());
        let direct = crate::compat::cpp_try!(r.block());
        let stand_in = crate::compat::cpp_try!(r.block());
        let stand_in_virtual = crate::compat::cpp_try!(r.block());
        crate::compat::cpp_try!(r.jump(test));
        crate::compat::cpp_try!(r.enter(test));
        let arg_90 = crate::compat::cpp_try!(r.read(Kind::I64, index));
        let arg_91 =
            crate::compat::cpp_try!(r.compare(ComparePredicate::Ult, Kind::I64, arg_90, total,));
        crate::compat::cpp_try!(r.branch(arg_91, body, done));
        crate::compat::cpp_try!(r.enter(body));
        let bases_start = crate::compat::cpp_try!(r.at(r#type, kVmiBases));
        let arg_95 = crate::compat::cpp_try!(r.integer(16));
        let arg_96 = crate::compat::cpp_try!(r.read(Kind::I64, index));
        let arg_97 = crate::compat::cpp_try!(r.binary(BinaryOp::Mul, Kind::I64, arg_96, arg_95));
        let entry = crate::compat::cpp_try!(r.at_value(bases_start, arg_97));
        let flags = crate::compat::cpp_try!(r.load(Kind::I64, entry, 8));
        let arg_100 = crate::compat::cpp_try!(r.integer(8));
        let offset = crate::compat::cpp_try!(r.binary(BinaryOp::Shr, Kind::I64, flags, arg_100));
        let arg_102 = crate::compat::cpp_try!(r.integer(1));
        let is_virtual =
            crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, flags, arg_102));
        crate::compat::cpp_try!(r.branch(real, present, stand_in));
        crate::compat::cpp_try!(r.enter(stand_in));
        crate::compat::cpp_try!(r.branch(is_virtual, stand_in_virtual, direct));
        crate::compat::cpp_try!(r.enter(stand_in_virtual));
        let arg_108 = crate::compat::cpp_try!(r.integer(16));
        let arg_109 = crate::compat::cpp_try!(r.load(Kind::Ptr, entry, 0));
        let arg_110 = crate::compat::cpp_try!(r.binary(BinaryOp::Shl, Kind::I64, arg_109, arg_108));
        crate::compat::cpp_try!(r.write(Kind::Ptr, child, arg_110));
        crate::compat::cpp_try!(r.jump(located));
        crate::compat::cpp_try!(r.enter(present));
        crate::compat::cpp_try!(r.branch(is_virtual, virtual_base, direct));
        crate::compat::cpp_try!(r.enter(virtual_base));
        let arg_116 = crate::compat::cpp_try!(r.load(Kind::Ptr, object, 0));
        let arg_117 = crate::compat::cpp_try!(r.at_value(arg_116, offset));
        let arg_118 = crate::compat::cpp_try!(r.load(Kind::I64, arg_117, 0));
        let arg_119 = crate::compat::cpp_try!(r.at_value(object, arg_118));
        crate::compat::cpp_try!(r.write(Kind::Ptr, child, arg_119));
        crate::compat::cpp_try!(r.jump(located));
        crate::compat::cpp_try!(r.enter(direct));
        let arg_123 = crate::compat::cpp_try!(r.at_value(object, offset));
        crate::compat::cpp_try!(r.write(Kind::Ptr, child, arg_123));
        crate::compat::cpp_try!(r.jump(located));
        crate::compat::cpp_try!(r.enter(located));
        let arg_127 = crate::compat::cpp_try!(r.integer(1));
        let arg_128 = crate::compat::cpp_try!(r.integer(2));
        let arg_129 = crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, flags, arg_128));
        let arg_130 =
            crate::compat::cpp_try!(r.binary(BinaryOp::UShr, Kind::I64, arg_129, arg_127));
        let inherited = crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, open, arg_130));
        let arg_132 = crate::compat::cpp_try!(r.load(Kind::Ptr, entry, 0));
        let arg_133 = crate::compat::cpp_try!(r.read(Kind::Ptr, child));
        crate::compat::cpp_try!(r.call(Kind::Void, symbol, &[arg_132, arg_133, inherited, real],));
        let arg_135 = crate::compat::cpp_try!(r.integer(1));
        let arg_136 = crate::compat::cpp_try!(r.read(Kind::I64, index));
        let arg_137 = crate::compat::cpp_try!(r.add(Kind::I64, arg_136, arg_135));
        crate::compat::cpp_try!(r.write(Kind::I64, index, arg_137));
        crate::compat::cpp_try!(r.jump(test));
        crate::compat::cpp_try!(r.enter(done));
        crate::compat::cpp_try!(r.ret_void());
        Ok(())
    }

    // Support::upcast()
    fn upcast(&mut self) -> Result<(), StringError> {
        let find = crate::compat::cpp_try!(self.function(
            b"__cppgm_find_base",
            Kind::Void,
            &[Kind::Ptr, Kind::Ptr, Kind::I64, Kind::I64],
            false,
        ));
        let symbol = crate::compat::cpp_try!(self.function(
            b"__cppgm_upcast",
            Kind::I64,
            &[Kind::Ptr, Kind::Ptr, Kind::Ptr],
            true,
        ));
        let mut body_loan = self.runtime_.routine(symbol);
        let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
        let scope = Support::new(&mut runtime);
        let target =
            crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_search_target", 8_u64));
        let count = crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_search_count", 8_u64));
        let found =
            crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_search_address", 8_u64));
        let reached =
            crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_search_public", 8_u64));
        let ambiguous =
            crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_search_ambiguous", 8_u64));
        let arg_9 = crate::compat::cpp_try!(r.address(target));
        let arg_10 = r.param(1_u32);
        crate::compat::cpp_try!(r.store(Kind::Ptr, arg_10, arg_9, 0));
        let arg_12 = crate::compat::cpp_try!(r.address(count));
        let arg_13 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.store(Kind::I64, arg_13, arg_12, 0));
        let arg_15 = crate::compat::cpp_try!(r.address(reached));
        let arg_16 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.store(Kind::I64, arg_16, arg_15, 0));
        let arg_18 = crate::compat::cpp_try!(r.address(ambiguous));
        let arg_19 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.store(Kind::I64, arg_19, arg_18, 0));
        let arg_21 = r.param(2_u32);
        let object = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_21, 0));
        let arg_23 = crate::compat::cpp_try!(r.integer(0));
        let real =
            crate::compat::cpp_try!(r.compare(ComparePredicate::Ne, Kind::Ptr, object, arg_23,));
        let arg_25 = r.param(0_u32);
        let arg_26 = crate::compat::cpp_try!(r.integer(1));
        let arg_27 = crate::compat::cpp_try!(r.convert(ConvertOp::ZExt, Kind::I64, Kind::I1, real));
        crate::compat::cpp_try!(r.call(Kind::Void, find, &[arg_25, object, arg_26, arg_27],));
        let some = crate::compat::cpp_try!(r.block());
        let unique = crate::compat::cpp_try!(r.block());
        let open = crate::compat::cpp_try!(r.block());
        let fail = crate::compat::cpp_try!(r.block());
        let arg_33 = crate::compat::cpp_try!(r.address(count));
        let arg_34 = crate::compat::cpp_try!(r.load(Kind::I64, arg_33, 0));
        crate::compat::cpp_try!(r.branch(arg_34, some, fail));
        crate::compat::cpp_try!(r.enter(some));
        let arg_37 = crate::compat::cpp_try!(r.address(ambiguous));
        let arg_38 = crate::compat::cpp_try!(r.load(Kind::I64, arg_37, 0));
        crate::compat::cpp_try!(r.branch(arg_38, fail, unique));
        crate::compat::cpp_try!(r.enter(unique));
        let arg_41 = crate::compat::cpp_try!(r.address(reached));
        let arg_42 = crate::compat::cpp_try!(r.load(Kind::I64, arg_41, 0));
        crate::compat::cpp_try!(r.branch(arg_42, open, fail));
        crate::compat::cpp_try!(r.enter(open));
        let converted = crate::compat::cpp_try!(r.block());
        let null = crate::compat::cpp_try!(r.block());
        crate::compat::cpp_try!(r.branch(real, converted, null));
        crate::compat::cpp_try!(r.enter(converted));
        let arg_49 = r.param(2_u32);
        let arg_50 = crate::compat::cpp_try!(r.address(found));
        let arg_51 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_50, 0));
        crate::compat::cpp_try!(r.store(Kind::Ptr, arg_51, arg_49, 0));
        crate::compat::cpp_try!(r.jump(null));
        crate::compat::cpp_try!(r.enter(null));
        let arg_55 = crate::compat::cpp_try!(r.integer(1));
        crate::compat::cpp_try!(r.ret(Kind::I64, arg_55));
        crate::compat::cpp_try!(r.enter(fail));
        let arg_58 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.ret(Kind::I64, arg_58));
        Ok(())
    }

    // Support::do_catch()
    fn do_catch(&mut self) -> Result<(), StringError> {
        let (kind, equal, up) = crate::compat::cpp_try!(self.catch_type_queries());
        let symbol = crate::compat::cpp_try!(self.function(
            b"__cppgm_do_catch",
            Kind::I64,
            &[Kind::Ptr, Kind::Ptr, Kind::Ptr, Kind::I64],
            true,
        ));
        let nullptr_type = crate::compat::cpp_try!(self.runtime_.global(b"_ZTIDn", 0_u64));
        let void_type = crate::compat::cpp_try!(self.runtime_.global(b"_ZTIv", 0_u64));
        let null_data_member = crate::compat::cpp_try!(self.runtime_.words(
            b"__cppgm_null_data_member",
            &[DataWord {
                symbol: kNoId,
                value: (-1),
            }],
        ));
        let null_function_member = crate::compat::cpp_try!(self.runtime_.words(
            b"__cppgm_null_function_member",
            &[
                DataWord {
                    symbol: kNoId,
                    value: 0,
                },
                DataWord {
                    symbol: kNoId,
                    value: 0,
                },
            ],
        ));
        let mut body_loan = self.runtime_.routine(symbol);
        let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
        let handler = r.param(0_u32);
        let thrown = r.param(1_u32);
        let object = r.param(2_u32);
        let outer = crate::compat::cpp_try!(r.local(Kind::I64));
        let arg_14 = r.param(3_u32);
        crate::compat::cpp_try!(r.write(Kind::I64, outer, arg_14));
        let yes = crate::compat::cpp_try!(r.block());
        let no = crate::compat::cpp_try!(r.block());
        let differ = crate::compat::cpp_try!(r.block());
        let class_handler = crate::compat::cpp_try!(r.block());
        let not_class = crate::compat::cpp_try!(r.block());
        let shallow = crate::compat::cpp_try!(r.block());
        let class_thrown = crate::compat::cpp_try!(r.block());
        let pointerish = crate::compat::cpp_try!(r.block());
        let arg_24 = crate::compat::cpp_try!(r.call(Kind::I64, equal, &[handler, thrown]));
        crate::compat::cpp_try!(r.branch(arg_24, yes, differ));
        crate::compat::cpp_try!(r.enter(differ));
        let handler_kind = crate::compat::cpp_try!(r.call(Kind::I64, kind, &[handler]));
        let arg_28 = crate::compat::cpp_try!(r.integer(kVmiClassType));
        let arg_29 = crate::compat::cpp_try!(r.compare(
            ComparePredicate::Ule,
            Kind::I64,
            handler_kind,
            arg_28,
        ));
        crate::compat::cpp_try!(r.branch(arg_29, class_handler, not_class));
        crate::compat::cpp_try!(r.enter(class_handler));
        let known = crate::compat::cpp_try!(r.block());
        let arg_33 = crate::compat::cpp_try!(r.integer(0));
        let arg_34 = crate::compat::cpp_try!(r.equal(Kind::I64, handler_kind, arg_33));
        crate::compat::cpp_try!(r.branch(arg_34, no, known));
        crate::compat::cpp_try!(r.enter(known));
        let arg_37 = crate::compat::cpp_try!(r.integer(4));
        let arg_38 = crate::compat::cpp_try!(r.read(Kind::I64, outer));
        let arg_39 =
            crate::compat::cpp_try!(r.compare(ComparePredicate::Uge, Kind::I64, arg_38, arg_37,));
        crate::compat::cpp_try!(r.branch(arg_39, no, shallow));
        crate::compat::cpp_try!(r.enter(shallow));
        let thrown_kind = crate::compat::cpp_try!(r.call(Kind::I64, kind, &[thrown]));
        let thrown_known = crate::compat::cpp_try!(r.block());
        let arg_44 = crate::compat::cpp_try!(r.integer(kVmiClassType));
        let arg_45 = crate::compat::cpp_try!(r.compare(
            ComparePredicate::Ule,
            Kind::I64,
            thrown_kind,
            arg_44,
        ));
        crate::compat::cpp_try!(r.branch(arg_45, thrown_known, no));
        crate::compat::cpp_try!(r.enter(thrown_known));
        let arg_48 = crate::compat::cpp_try!(r.integer(0));
        let arg_49 = crate::compat::cpp_try!(r.equal(Kind::I64, thrown_kind, arg_48));
        crate::compat::cpp_try!(r.branch(arg_49, no, class_thrown));
        crate::compat::cpp_try!(r.enter(class_thrown));
        let arg_52 = crate::compat::cpp_try!(r.call(Kind::I64, up, &[thrown, handler, object]));
        crate::compat::cpp_try!(r.ret(Kind::I64, arg_52));
        crate::compat::cpp_try!(r.enter(not_class));
        let pointer_like = crate::compat::cpp_try!(r.block());
        let arg_56 = crate::compat::cpp_try!(r.integer(kPointerType));
        let is_pointer = crate::compat::cpp_try!(r.equal(Kind::I64, handler_kind, arg_56));
        let arg_58 = crate::compat::cpp_try!(r.integer(kMemberPointerType));
        let is_member = crate::compat::cpp_try!(r.equal(Kind::I64, handler_kind, arg_58));
        let arg_60 =
            crate::compat::cpp_try!(r.binary(BinaryOp::Or, Kind::I64, is_pointer, is_member,));
        crate::compat::cpp_try!(r.branch(arg_60, pointer_like, no));
        crate::compat::cpp_try!(r.enter(pointer_like));
        let from_null = crate::compat::cpp_try!(r.block());
        let not_null = crate::compat::cpp_try!(r.block());
        let arg_65 = crate::compat::cpp_try!(r.address(nullptr_type));
        let arg_66 = crate::compat::cpp_try!(r.call(Kind::I64, equal, &[thrown, arg_65]));
        crate::compat::cpp_try!(r.branch(arg_66, from_null, not_null));
        crate::compat::cpp_try!(r.enter(from_null));
        {
            let to_pointer = crate::compat::cpp_try!(r.block());
            let to_member = crate::compat::cpp_try!(r.block());
            let to_function = crate::compat::cpp_try!(r.block());
            let to_data = crate::compat::cpp_try!(r.block());
            crate::compat::cpp_try!(r.branch(is_pointer, to_pointer, to_member));
            crate::compat::cpp_try!(r.enter(to_pointer));
            let arg_75 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.store(Kind::Ptr, arg_75, object, 0));
            let arg_77 = crate::compat::cpp_try!(r.integer(1));
            crate::compat::cpp_try!(r.ret(Kind::I64, arg_77));
            crate::compat::cpp_try!(r.enter(to_member));
            let arg_80 = crate::compat::cpp_try!(r.load(Kind::Ptr, handler, kPointee));
            let pointee_kind = crate::compat::cpp_try!(r.call(Kind::I64, kind, &[arg_80]));
            let arg_82 = crate::compat::cpp_try!(r.integer(kFunctionType));
            let arg_83 = crate::compat::cpp_try!(r.equal(Kind::I64, pointee_kind, arg_82));
            crate::compat::cpp_try!(r.branch(arg_83, to_function, to_data));
            crate::compat::cpp_try!(r.enter(to_function));
            let arg_86 = crate::compat::cpp_try!(r.address(null_function_member));
            crate::compat::cpp_try!(r.store(Kind::Ptr, arg_86, object, 0));
            let arg_88 = crate::compat::cpp_try!(r.integer(1));
            crate::compat::cpp_try!(r.ret(Kind::I64, arg_88));
            crate::compat::cpp_try!(r.enter(to_data));
            let arg_91 = crate::compat::cpp_try!(r.address(null_data_member));
            crate::compat::cpp_try!(r.store(Kind::Ptr, arg_91, object, 0));
            let arg_93 = crate::compat::cpp_try!(r.integer(1));
            crate::compat::cpp_try!(r.ret(Kind::I64, arg_93));
        }
        crate::compat::cpp_try!(r.enter(not_null));
        let same_kind = crate::compat::cpp_try!(r.block());
        let all_const = crate::compat::cpp_try!(r.block());
        let qualified = crate::compat::cpp_try!(r.block());
        let arg_99 = crate::compat::cpp_try!(r.call(Kind::I64, kind, &[thrown]));
        let arg_100 = crate::compat::cpp_try!(r.equal(Kind::I64, arg_99, handler_kind));
        crate::compat::cpp_try!(r.branch(arg_100, same_kind, no));
        crate::compat::cpp_try!(r.enter(same_kind));
        let arg_103 = crate::compat::cpp_try!(r.integer(1));
        let arg_104 = crate::compat::cpp_try!(r.read(Kind::I64, outer));
        let arg_105 = crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, arg_104, arg_103));
        crate::compat::cpp_try!(r.branch(arg_105, all_const, no));
        crate::compat::cpp_try!(r.enter(all_const));
        let arg_108 = crate::compat::cpp_try!(r.load(Kind::U32, thrown, kPointerFlags));
        let thrown_flags =
            crate::compat::cpp_try!(r.convert(ConvertOp::ZExt, Kind::I64, Kind::U32, arg_108,));
        let arg_110 = crate::compat::cpp_try!(r.load(Kind::U32, handler, kPointerFlags));
        let handler_flags =
            crate::compat::cpp_try!(r.convert(ConvertOp::ZExt, Kind::I64, Kind::U32, arg_110,));
        let arg_112 = crate::compat::cpp_try!(r.integer(-1));
        let arg_113 =
            crate::compat::cpp_try!(r.binary(BinaryOp::Xor, Kind::I64, handler_flags, arg_112,));
        let extra =
            crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, thrown_flags, arg_113,));
        crate::compat::cpp_try!(r.branch(extra, no, qualified));
        crate::compat::cpp_try!(r.enter(qualified));
        {
            let keep = crate::compat::cpp_try!(r.block());
            let drop = crate::compat::cpp_try!(r.block());
            let arg_119 = crate::compat::cpp_try!(r.integer(1));
            let arg_120 =
                crate::compat::cpp_try!(
                    r.binary(BinaryOp::And, Kind::I64, handler_flags, arg_119,)
                );
            crate::compat::cpp_try!(r.branch(arg_120, keep, drop));
            crate::compat::cpp_try!(r.enter(drop));
            let arg_123 = crate::compat::cpp_try!(r.integer(-2));
            let arg_124 = crate::compat::cpp_try!(r.read(Kind::I64, outer));
            let arg_125 =
                crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, arg_124, arg_123,));
            crate::compat::cpp_try!(r.write(Kind::I64, outer, arg_125));
            crate::compat::cpp_try!(r.jump(keep));
            crate::compat::cpp_try!(r.enter(keep));
            let member_class = crate::compat::cpp_try!(r.block());
            let to_pointee = crate::compat::cpp_try!(r.block());
            let first_level = crate::compat::cpp_try!(r.block());
            crate::compat::cpp_try!(r.branch(is_member, member_class, pointerish));
            crate::compat::cpp_try!(r.enter(member_class));
            let arg_134 = crate::compat::cpp_try!(r.load(Kind::Ptr, handler, kMemberClass));
            let arg_135 = crate::compat::cpp_try!(r.load(Kind::Ptr, thrown, kMemberClass));
            let arg_136 = crate::compat::cpp_try!(r.call(Kind::I64, equal, &[arg_134, arg_135]));
            crate::compat::cpp_try!(r.branch(arg_136, to_pointee, no));
            crate::compat::cpp_try!(r.enter(pointerish));
            let arg_139 = crate::compat::cpp_try!(r.integer(2));
            let arg_140 = crate::compat::cpp_try!(r.read(Kind::I64, outer));
            let arg_141 = crate::compat::cpp_try!(r.compare(
                ComparePredicate::Ult,
                Kind::I64,
                arg_140,
                arg_139,
            ));
            crate::compat::cpp_try!(r.branch(arg_141, first_level, to_pointee));
            crate::compat::cpp_try!(r.enter(first_level));
            let to_void = crate::compat::cpp_try!(r.block());
            let arg_145 = crate::compat::cpp_try!(r.load(Kind::Ptr, handler, kPointee));
            let arg_146 = crate::compat::cpp_try!(r.address(void_type));
            let arg_147 = crate::compat::cpp_try!(r.call(Kind::I64, equal, &[arg_145, arg_146]));
            crate::compat::cpp_try!(r.branch(arg_147, to_void, to_pointee));
            crate::compat::cpp_try!(r.enter(to_void));
            let arg_150 = crate::compat::cpp_try!(r.load(Kind::Ptr, thrown, kPointee));
            let pointee = crate::compat::cpp_try!(r.call(Kind::I64, kind, &[arg_150]));
            let arg_152 = crate::compat::cpp_try!(r.integer(kFunctionType));
            let arg_153 = crate::compat::cpp_try!(r.equal(Kind::I64, pointee, arg_152));
            crate::compat::cpp_try!(r.branch(arg_153, no, yes));
            crate::compat::cpp_try!(r.enter(to_pointee));
            let arg_156 = crate::compat::cpp_try!(r.load(Kind::Ptr, handler, kPointee));
            let arg_157 = crate::compat::cpp_try!(r.load(Kind::Ptr, thrown, kPointee));
            let arg_158 = crate::compat::cpp_try!(r.integer(2));
            let arg_159 = crate::compat::cpp_try!(r.read(Kind::I64, outer));
            let arg_160 = crate::compat::cpp_try!(r.add(Kind::I64, arg_159, arg_158));
            let arg_161 = crate::compat::cpp_try!(r.call(
                Kind::I64,
                symbol,
                &[arg_156, arg_157, object, arg_160],
            ));
            crate::compat::cpp_try!(r.ret(Kind::I64, arg_161));
        }
        crate::compat::cpp_try!(r.enter(yes));
        let arg_164 = crate::compat::cpp_try!(r.integer(1));
        crate::compat::cpp_try!(r.ret(Kind::I64, arg_164));
        crate::compat::cpp_try!(r.enter(no));
        let arg_167 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.ret(Kind::I64, arg_167));
        Ok(())
    }

    fn catch_type_queries(&mut self) -> Result<(u32, u32, u32), StringError> {
        let kind = crate::compat::cpp_try!(self.function(
            b"__cppgm_type_kind",
            Kind::I64,
            &[Kind::Ptr],
            false,
        ));
        let equal = crate::compat::cpp_try!(self.function(
            b"__cppgm_type_equal",
            Kind::I64,
            &[Kind::Ptr, Kind::Ptr],
            false,
        ));
        let up = crate::compat::cpp_try!(self.function(
            b"__cppgm_upcast",
            Kind::I64,
            &[Kind::Ptr, Kind::Ptr, Kind::Ptr],
            false,
        ));

        Ok((kind, equal, up))
    }

    // Support::exceptions()
    fn exceptions(&mut self) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.type_kind());
        crate::compat::cpp_try!(self.type_equal());
        crate::compat::cpp_try!(self.find_base());
        crate::compat::cpp_try!(self.upcast());
        crate::compat::cpp_try!(self.do_catch());
        let payload =
            crate::compat::cpp_try!(self.runtime_.global(kEhPayloadSymbol.to_bytes(), 0_u64));
        let selector =
            crate::compat::cpp_try!(self.runtime_.global(kEhSelectorSymbol.to_bytes(), 0_u64));
        let caught = crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_eh_caught", 8_u64));
        let in_flight =
            crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_eh_in_flight", 8_u64));
        let dispatch = crate::compat::cpp_try!(self.function(
            kEhDispatchSymbol.to_bytes(),
            Kind::Void,
            &[],
            false,
        ));
        let kind = crate::compat::cpp_try!(self.function(
            b"__cppgm_type_kind",
            Kind::I64,
            &[Kind::Ptr],
            false,
        ));
        let matches = crate::compat::cpp_try!(self.function(
            b"__cppgm_do_catch",
            Kind::I64,
            &[Kind::Ptr, Kind::Ptr, Kind::Ptr, Kind::I64],
            false,
        ));
        {
            let arg_13 = crate::compat::cpp_try!(self.function(
                b"__cxa_allocate_exception",
                Kind::Ptr,
                &[Kind::I64],
                true,
            ));
            let mut body_loan = self.runtime_.routine(arg_13);
            let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
            let mut scope = Support::new(&mut runtime);
            let arg_15 = crate::compat::cpp_try!(r.integer(kExceptionHeader));
            let arg_16 = r.param(0_u32);
            let arg_17 = crate::compat::cpp_try!(r.add(Kind::I64, arg_16, arg_15));
            let arg_18 = crate::compat::cpp_try!(scope.allocate());
            let block = crate::compat::cpp_try!(r.call(Kind::Ptr, arg_18, &[arg_17]));
            for field in (0i64..kExceptionHeader).step_by(8) {
                let arg_20 = crate::compat::cpp_try!(r.integer(0));
                crate::compat::cpp_try!(r.store(Kind::I64, arg_20, block, field));
            }
            let arg_22 = crate::compat::cpp_try!(r.at(block, kExceptionHeader));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_22));
        }
        {
            let arg_24 = crate::compat::cpp_try!(self.function(
                b"__cxa_free_exception",
                Kind::Void,
                &[Kind::Ptr],
                true,
            ));
            let mut body_loan = self.runtime_.routine(arg_24);
            let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
            let mut scope = Support::new(&mut runtime);
            let arg_26 = r.param(0_u32);
            let arg_27 = crate::compat::cpp_try!(r.at(arg_26, -kExceptionHeader));
            let arg_28 = crate::compat::cpp_try!(scope.release());
            crate::compat::cpp_try!(r.call(Kind::Void, arg_28, &[arg_27]));
            crate::compat::cpp_try!(r.ret_void());
        }
        {
            let arg_31 = crate::compat::cpp_try!(self.function(
                b"__cxa_throw",
                Kind::Void,
                &[Kind::Ptr, Kind::Ptr, Kind::Ptr],
                true,
            ));
            let mut body_loan = self.runtime_.routine(arg_31);
            let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
            let arg_33 = r.param(0_u32);
            let header = crate::compat::cpp_try!(r.at(arg_33, -kExceptionHeader));
            let arg_35 = r.param(1_u32);
            crate::compat::cpp_try!(r.store(Kind::Ptr, arg_35, header, kThrownType));
            let arg_37 = r.param(2_u32);
            crate::compat::cpp_try!(r.store(Kind::Ptr, arg_37, header, kDestructor));
            let arg_39 = r.param(0_u32);
            crate::compat::cpp_try!(r.store(Kind::Ptr, arg_39, header, kAdjusted));
            let arg_41 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.store(Kind::I64, arg_41, header, kHandlers));
            let arg_43 = crate::compat::cpp_try!(r.address(in_flight));
            let arg_44 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_43, 0));
            crate::compat::cpp_try!(r.store(Kind::Ptr, arg_44, header, kNextInFlight));
            let arg_46 = crate::compat::cpp_try!(r.address(in_flight));
            crate::compat::cpp_try!(r.store(Kind::Ptr, header, arg_46, 0));
            let arg_48 = crate::compat::cpp_try!(r.address(payload));
            let arg_49 = r.param(0_u32);
            crate::compat::cpp_try!(r.store(Kind::Ptr, arg_49, arg_48, 0));
            crate::compat::cpp_try!(r.call(Kind::Void, dispatch, &[]));
            crate::compat::cpp_try!(r.unreachable());
        }
        {
            let arg_53 = crate::compat::cpp_try!(self.function(
                kEhCatchSymbol.to_bytes(),
                Kind::Void,
                &[Kind::Ptr, Kind::I64],
                true,
            ));
            let mut body_loan = self.runtime_.routine(arg_53);
            let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
            let adjusted = crate::compat::cpp_try!(r.local(Kind::Ptr));
            let open = crate::compat::cpp_try!(r.block());
            let done = crate::compat::cpp_try!(r.block());
            let typed = crate::compat::cpp_try!(r.block());
            let matched = crate::compat::cpp_try!(r.block());
            let test = crate::compat::cpp_try!(r.block());
            let pointer = crate::compat::cpp_try!(r.block());
            let arg_62 = crate::compat::cpp_try!(r.address(selector));
            let arg_63 = crate::compat::cpp_try!(r.load(Kind::I64, arg_62, 0));
            crate::compat::cpp_try!(r.branch(arg_63, done, open));
            crate::compat::cpp_try!(r.enter(open));
            let arg_66 = crate::compat::cpp_try!(r.address(payload));
            let object = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_66, 0));
            let header = crate::compat::cpp_try!(r.at(object, -kExceptionHeader));
            crate::compat::cpp_try!(r.write(Kind::Ptr, adjusted, object));
            let arg_70 = crate::compat::cpp_try!(r.integer(0));
            let arg_71 = r.param(0_u32);
            let arg_72 = crate::compat::cpp_try!(r.equal(Kind::Ptr, arg_71, arg_70));
            crate::compat::cpp_try!(r.branch(arg_72, matched, typed));
            crate::compat::cpp_try!(r.enter(typed));
            let thrown = crate::compat::cpp_try!(r.load(Kind::Ptr, header, kThrownType));
            let arg_76 = crate::compat::cpp_try!(r.integer(kPointerType));
            let arg_77 = crate::compat::cpp_try!(r.call(Kind::I64, kind, &[thrown]));
            let arg_78 = crate::compat::cpp_try!(r.equal(Kind::I64, arg_77, arg_76));
            crate::compat::cpp_try!(r.branch(arg_78, pointer, test));
            crate::compat::cpp_try!(r.enter(pointer));
            let arg_81 = crate::compat::cpp_try!(r.load(Kind::Ptr, object, 0));
            crate::compat::cpp_try!(r.write(Kind::Ptr, adjusted, arg_81));
            crate::compat::cpp_try!(r.jump(test));
            crate::compat::cpp_try!(r.enter(test));
            let arg_85 = r.param(0_u32);
            let arg_86 = crate::compat::cpp_try!(r.slot_address(adjusted));
            let arg_87 = crate::compat::cpp_try!(r.integer(1));
            let arg_88 = crate::compat::cpp_try!(r.call(
                Kind::I64,
                matches,
                &[arg_85, thrown, arg_86, arg_87],
            ));
            crate::compat::cpp_try!(r.branch(arg_88, matched, done));
            crate::compat::cpp_try!(r.enter(matched));
            let arg_91 = crate::compat::cpp_try!(r.read(Kind::Ptr, adjusted));
            crate::compat::cpp_try!(r.store(Kind::Ptr, arg_91, header, kAdjusted));
            let arg_93 = r.param(1_u32);
            crate::compat::cpp_try!(r.store(Kind::I64, arg_93, header, kSelector));
            let arg_95 = crate::compat::cpp_try!(r.address(selector));
            let arg_96 = r.param(1_u32);
            crate::compat::cpp_try!(r.store(Kind::I64, arg_96, arg_95, 0));
            crate::compat::cpp_try!(r.ret_void());
            crate::compat::cpp_try!(r.enter(done));
            crate::compat::cpp_try!(r.ret_void());
        }
        {
            crate::compat::cpp_try!(self.build_begin_catch(payload, selector, caught, in_flight));
        }
        {
            crate::compat::cpp_try!(self.build_end_catch(caught));
        }
        {
            let arg_259 =
                crate::compat::cpp_try!(self.function(b"__cxa_rethrow", Kind::Void, &[], true,));
            let mut body_loan = self.runtime_.routine(arg_259);
            let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
            let mut scope = Support::new(&mut runtime);
            let none = crate::compat::cpp_try!(r.block());
            let some = crate::compat::cpp_try!(r.block());
            let arg_263 = crate::compat::cpp_try!(r.address(caught));
            let header = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_263, 0));
            let arg_265 = crate::compat::cpp_try!(r.integer(0));
            let arg_266 = crate::compat::cpp_try!(r.equal(Kind::Ptr, header, arg_265));
            crate::compat::cpp_try!(r.branch(arg_266, none, some));
            crate::compat::cpp_try!(r.enter(none));
            let arg_269 = crate::compat::cpp_try!(scope.terminate());
            crate::compat::cpp_try!(r.call(Kind::Void, arg_269, &[]));
            crate::compat::cpp_try!(r.unreachable());
            crate::compat::cpp_try!(r.enter(some));
            let arg_273 = crate::compat::cpp_try!(r.load(Kind::I64, header, kHandlers));
            let arg_274 = crate::compat::cpp_try!(r.integer(0));
            let arg_275 =
                crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I64, arg_274, arg_273,));
            crate::compat::cpp_try!(r.store(Kind::I64, arg_275, header, kHandlers));
            let arg_277 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.store(Kind::I64, arg_277, header, kSelector));
            let arg_279 = crate::compat::cpp_try!(r.address(in_flight));
            let arg_280 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_279, 0));
            crate::compat::cpp_try!(r.store(Kind::Ptr, arg_280, header, kNextInFlight));
            let arg_282 = crate::compat::cpp_try!(r.address(in_flight));
            crate::compat::cpp_try!(r.store(Kind::Ptr, header, arg_282, 0));
            let object = crate::compat::cpp_try!(r.at(header, kExceptionHeader));
            let arg_285 = crate::compat::cpp_try!(r.address(payload));
            crate::compat::cpp_try!(r.store(Kind::Ptr, object, arg_285, 0));
            crate::compat::cpp_try!(r.call(Kind::Void, dispatch, &[]));
            crate::compat::cpp_try!(r.unreachable());
        }
        {
            let arg_289 = crate::compat::cpp_try!(self.function(
                b"__cxa_get_exception_ptr",
                Kind::Ptr,
                &[Kind::Ptr],
                true,
            ));
            let mut body_loan = self.runtime_.routine(arg_289);
            let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
            let arg_291 = r.param(0_u32);
            let arg_292 =
                crate::compat::cpp_try!(r.load(Kind::Ptr, arg_291, kAdjusted - kExceptionHeader,));
            crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_292));
        }
        Ok(())
    }

    fn build_end_catch(&mut self, caught: u32) -> Result<(), StringError> {
        let arg_195 =
            crate::compat::cpp_try!(self.function(b"__cxa_end_catch", Kind::Void, &[], true,));
        let mut body_loan = self.runtime_.routine(arg_195);
        let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
        let mut scope = Support::new(&mut runtime);
        let destructor_signature =
            crate::compat::cpp_try!(scope.runtime_.signature(Kind::Void, &[Kind::Ptr]));
        let some = crate::compat::cpp_try!(r.block());
        let none = crate::compat::cpp_try!(r.block());
        let rethrown = crate::compat::cpp_try!(r.block());
        let handled = crate::compat::cpp_try!(r.block());
        let still_rethrown = crate::compat::cpp_try!(r.block());
        let uncaught = crate::compat::cpp_try!(r.block());
        let keep = crate::compat::cpp_try!(r.block());
        let destroy = crate::compat::cpp_try!(r.block());
        let call = crate::compat::cpp_try!(r.block());
        let free_block = crate::compat::cpp_try!(r.block());
        let arg_208 = crate::compat::cpp_try!(r.address(caught));
        let header = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_208, 0));
        let arg_210 = crate::compat::cpp_try!(r.integer(0));
        let arg_211 = crate::compat::cpp_try!(r.equal(Kind::Ptr, header, arg_210));
        crate::compat::cpp_try!(r.branch(arg_211, none, some));
        crate::compat::cpp_try!(r.enter(none));
        crate::compat::cpp_try!(r.ret_void());
        crate::compat::cpp_try!(r.enter(some));
        let count = crate::compat::cpp_try!(r.load(Kind::I64, header, kHandlers));
        let arg_217 = crate::compat::cpp_try!(r.integer(0));
        let arg_218 =
            crate::compat::cpp_try!(r.compare(ComparePredicate::Lt, Kind::I64, count, arg_217,));
        crate::compat::cpp_try!(r.branch(arg_218, rethrown, handled));
        crate::compat::cpp_try!(r.enter(rethrown));
        let arg_221 = crate::compat::cpp_try!(r.integer(1));
        let up_count = crate::compat::cpp_try!(r.add(Kind::I64, count, arg_221));
        crate::compat::cpp_try!(r.store(Kind::I64, up_count, header, kHandlers));
        let arg_224 = crate::compat::cpp_try!(r.integer(0));
        let arg_225 = crate::compat::cpp_try!(r.equal(Kind::I64, up_count, arg_224));
        crate::compat::cpp_try!(r.branch(arg_225, uncaught, still_rethrown));
        crate::compat::cpp_try!(r.enter(uncaught));
        let next_caught = crate::compat::cpp_try!(r.load(Kind::Ptr, header, kNextCaught));
        let arg_229 = crate::compat::cpp_try!(r.address(caught));
        crate::compat::cpp_try!(r.store(Kind::Ptr, next_caught, arg_229, 0));
        crate::compat::cpp_try!(r.jump(still_rethrown));
        crate::compat::cpp_try!(r.enter(still_rethrown));
        crate::compat::cpp_try!(r.ret_void());
        crate::compat::cpp_try!(r.enter(handled));
        let arg_235 = crate::compat::cpp_try!(r.integer(1));
        let down_count =
            crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I64, count, arg_235,));
        crate::compat::cpp_try!(r.store(Kind::I64, down_count, header, kHandlers));
        let arg_238 = crate::compat::cpp_try!(r.integer(0));
        let arg_239 = crate::compat::cpp_try!(r.equal(Kind::I64, down_count, arg_238));
        crate::compat::cpp_try!(r.branch(arg_239, destroy, keep));
        crate::compat::cpp_try!(r.enter(keep));
        crate::compat::cpp_try!(r.ret_void());
        crate::compat::cpp_try!(r.enter(destroy));
        let below = crate::compat::cpp_try!(r.load(Kind::Ptr, header, kNextCaught));
        let arg_245 = crate::compat::cpp_try!(r.address(caught));
        crate::compat::cpp_try!(r.store(Kind::Ptr, below, arg_245, 0));
        let destructor = crate::compat::cpp_try!(r.load(Kind::Ptr, header, kDestructor));
        let arg_248 = crate::compat::cpp_try!(r.integer(0));
        let arg_249 = crate::compat::cpp_try!(r.equal(Kind::Ptr, destructor, arg_248));
        crate::compat::cpp_try!(r.branch(arg_249, free_block, call));
        crate::compat::cpp_try!(r.enter(call));
        let arg_252 = crate::compat::cpp_try!(r.at(header, kExceptionHeader));
        crate::compat::cpp_try!(r.call_indirect(
            Kind::Void,
            destructor,
            destructor_signature,
            &[arg_252],
        ));
        crate::compat::cpp_try!(r.jump(free_block));
        crate::compat::cpp_try!(r.enter(free_block));
        let arg_256 = crate::compat::cpp_try!(scope.release());
        crate::compat::cpp_try!(r.call(Kind::Void, arg_256, &[header]));
        crate::compat::cpp_try!(r.ret_void());

        Ok(())
    }

    fn build_begin_catch(
        &mut self,
        payload: u32,
        selector: u32,
        caught: u32,
        in_flight: u32,
    ) -> Result<(), StringError> {
        let arg_101 = crate::compat::cpp_try!(self.function(
            b"__cxa_begin_catch",
            Kind::Ptr,
            &[Kind::Ptr],
            true,
        ));
        let mut body_loan = self.runtime_.routine(arg_101);
        let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
        let link = crate::compat::cpp_try!(r.local(Kind::Ptr));
        let arg_104 = r.param(0_u32);
        let header = crate::compat::cpp_try!(r.at(arg_104, -kExceptionHeader));
        let top = crate::compat::cpp_try!(r.block());
        let search = crate::compat::cpp_try!(r.block());
        let test = crate::compat::cpp_try!(r.block());
        let step = crate::compat::cpp_try!(r.block());
        let unlink = crate::compat::cpp_try!(r.block());
        let removed = crate::compat::cpp_try!(r.block());
        let restore = crate::compat::cpp_try!(r.block());
        let counted = crate::compat::cpp_try!(r.block());
        let rethrown = crate::compat::cpp_try!(r.block());
        let fresh = crate::compat::cpp_try!(r.block());
        let stacked = crate::compat::cpp_try!(r.block());
        let push = crate::compat::cpp_try!(r.block());
        let arg_118 = crate::compat::cpp_try!(r.address(in_flight));
        let first = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_118, 0));
        let arg_120 = crate::compat::cpp_try!(r.equal(Kind::Ptr, first, header));
        crate::compat::cpp_try!(r.branch(arg_120, top, search));
        crate::compat::cpp_try!(r.enter(top));
        let next_in_flight = crate::compat::cpp_try!(r.load(Kind::Ptr, header, kNextInFlight));
        let arg_124 = crate::compat::cpp_try!(r.address(in_flight));
        crate::compat::cpp_try!(r.store(Kind::Ptr, next_in_flight, arg_124, 0));
        crate::compat::cpp_try!(r.jump(removed));
        crate::compat::cpp_try!(r.enter(search));
        crate::compat::cpp_try!(r.write(Kind::Ptr, link, first));
        crate::compat::cpp_try!(r.jump(test));
        crate::compat::cpp_try!(r.enter(test));
        let node = crate::compat::cpp_try!(r.read(Kind::Ptr, link));
        let walk = crate::compat::cpp_try!(r.block());
        let arg_133 = crate::compat::cpp_try!(r.integer(0));
        let arg_134 = crate::compat::cpp_try!(r.equal(Kind::Ptr, node, arg_133));
        crate::compat::cpp_try!(r.branch(arg_134, removed, walk));
        crate::compat::cpp_try!(r.enter(walk));
        let successor = crate::compat::cpp_try!(r.load(Kind::Ptr, node, kNextInFlight));
        let arg_138 = crate::compat::cpp_try!(r.equal(Kind::Ptr, successor, header));
        crate::compat::cpp_try!(r.branch(arg_138, unlink, step));
        crate::compat::cpp_try!(r.enter(unlink));
        let arg_141 = crate::compat::cpp_try!(r.load(Kind::Ptr, header, kNextInFlight));
        crate::compat::cpp_try!(r.store(Kind::Ptr, arg_141, node, kNextInFlight));
        crate::compat::cpp_try!(r.jump(removed));
        crate::compat::cpp_try!(r.enter(step));
        crate::compat::cpp_try!(r.write(Kind::Ptr, link, successor));
        crate::compat::cpp_try!(r.jump(test));
        crate::compat::cpp_try!(r.enter(removed));
        let arg_148 = crate::compat::cpp_try!(r.address(in_flight));
        let enclosing = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_148, 0));
        let arg_150 = crate::compat::cpp_try!(r.integer(0));
        let arg_151 = crate::compat::cpp_try!(r.equal(Kind::Ptr, enclosing, arg_150));
        crate::compat::cpp_try!(r.branch(arg_151, counted, restore));
        crate::compat::cpp_try!(r.enter(restore));
        let enclosing_object = crate::compat::cpp_try!(r.at(enclosing, kExceptionHeader));
        let arg_155 = crate::compat::cpp_try!(r.address(payload));
        crate::compat::cpp_try!(r.store(Kind::Ptr, enclosing_object, arg_155, 0));
        let enclosing_selector = crate::compat::cpp_try!(r.load(Kind::I64, enclosing, kSelector));
        let arg_158 = crate::compat::cpp_try!(r.address(selector));
        crate::compat::cpp_try!(r.store(Kind::I64, enclosing_selector, arg_158, 0));
        crate::compat::cpp_try!(r.jump(counted));
        crate::compat::cpp_try!(r.enter(counted));
        let handlers = crate::compat::cpp_try!(r.local(Kind::I64));
        let count = crate::compat::cpp_try!(r.load(Kind::I64, header, kHandlers));
        let arg_164 = crate::compat::cpp_try!(r.integer(0));
        let arg_165 =
            crate::compat::cpp_try!(r.compare(ComparePredicate::Lt, Kind::I64, count, arg_164,));
        crate::compat::cpp_try!(r.branch(arg_165, rethrown, fresh));
        crate::compat::cpp_try!(r.enter(rethrown));
        let arg_168 = crate::compat::cpp_try!(r.integer(1));
        let arg_169 = crate::compat::cpp_try!(r.binary(BinaryOp::Sub, Kind::I64, arg_168, count,));
        crate::compat::cpp_try!(r.write(Kind::I64, handlers, arg_169));
        crate::compat::cpp_try!(r.jump(stacked));
        crate::compat::cpp_try!(r.enter(fresh));
        let arg_173 = crate::compat::cpp_try!(r.integer(1));
        let arg_174 = crate::compat::cpp_try!(r.add(Kind::I64, count, arg_173));
        crate::compat::cpp_try!(r.write(Kind::I64, handlers, arg_174));
        crate::compat::cpp_try!(r.jump(stacked));
        crate::compat::cpp_try!(r.enter(stacked));
        let arg_178 = crate::compat::cpp_try!(r.read(Kind::I64, handlers));
        crate::compat::cpp_try!(r.store(Kind::I64, arg_178, header, kHandlers));
        let done = crate::compat::cpp_try!(r.block());
        let arg_181 = crate::compat::cpp_try!(r.address(caught));
        let arg_182 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_181, 0));
        let arg_183 = crate::compat::cpp_try!(r.equal(Kind::Ptr, arg_182, header));
        crate::compat::cpp_try!(r.branch(arg_183, done, push));
        crate::compat::cpp_try!(r.enter(push));
        let arg_186 = crate::compat::cpp_try!(r.address(caught));
        let arg_187 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_186, 0));
        crate::compat::cpp_try!(r.store(Kind::Ptr, arg_187, header, kNextCaught));
        let arg_189 = crate::compat::cpp_try!(r.address(caught));
        crate::compat::cpp_try!(r.store(Kind::Ptr, header, arg_189, 0));
        crate::compat::cpp_try!(r.jump(done));
        crate::compat::cpp_try!(r.enter(done));
        let arg_193 = crate::compat::cpp_try!(r.load(Kind::Ptr, header, kAdjusted));
        crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_193));

        Ok(())
    }

    // Support::walk()
    fn walk(&mut self) -> Result<(), StringError> {
        let (equal, kind) = crate::compat::cpp_try!(self.cast_type_queries());
        let target = crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_cast_target", 8_u64));
        let source = crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_cast_source", 8_u64));
        let source_type =
            crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_cast_source_type", 8_u64));
        let source_public =
            crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_cast_source_public", 8_u64));
        let down_count =
            crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_cast_down_count", 8_u64));
        let down_address =
            crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_cast_down_address", 8_u64));
        let cross_count =
            crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_cast_cross_count", 8_u64));
        let cross_address =
            crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_cast_cross_address", 8_u64));
        let cross_public =
            crate::compat::cpp_try!(self.runtime_.global(b"__cppgm_cast_cross_public", 8_u64));
        let symbol = crate::compat::cpp_try!(self.function(
            b"__cppgm_cast_walk",
            Kind::Void,
            &[Kind::Ptr, Kind::Ptr, Kind::I64, Kind::Ptr, Kind::I64],
            true,
        ));
        let mut body_loan = self.runtime_.routine(symbol);
        let (_, mut r) = crate::compat::cpp_try!(body_loan.open());
        let r#type = r.param(0_u32);
        let object = r.param(1_u32);
        let open = r.param(2_u32);
        let derived = crate::compat::cpp_try!(r.local(Kind::Ptr));
        let derived_open = crate::compat::cpp_try!(r.local(Kind::I64));
        let arg_19 = r.param(3_u32);
        crate::compat::cpp_try!(r.write(Kind::Ptr, derived, arg_19));
        let arg_21 = r.param(4_u32);
        crate::compat::cpp_try!(r.write(Kind::I64, derived_open, arg_21));
        let is_target = crate::compat::cpp_try!(r.block());
        let source_check = crate::compat::cpp_try!(r.block());
        let first = crate::compat::cpp_try!(r.block());
        let again = crate::compat::cpp_try!(r.block());
        let other = crate::compat::cpp_try!(r.block());
        let same = crate::compat::cpp_try!(r.block());
        let arg_29 = crate::compat::cpp_try!(r.address(target));
        let arg_30 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_29, 0));
        let arg_31 = crate::compat::cpp_try!(r.call(Kind::I64, equal, &[r#type, arg_30]));
        crate::compat::cpp_try!(r.branch(arg_31, is_target, source_check));
        crate::compat::cpp_try!(r.enter(is_target));
        crate::compat::cpp_try!(r.write(Kind::Ptr, derived, object));
        let arg_35 = crate::compat::cpp_try!(r.integer(1));
        crate::compat::cpp_try!(r.write(Kind::I64, derived_open, arg_35));
        let arg_37 = crate::compat::cpp_try!(r.integer(0));
        let arg_38 = crate::compat::cpp_try!(r.address(cross_count));
        let arg_39 = crate::compat::cpp_try!(r.load(Kind::I64, arg_38, 0));
        let arg_40 = crate::compat::cpp_try!(r.equal(Kind::I64, arg_39, arg_37));
        crate::compat::cpp_try!(r.branch(arg_40, first, again));
        crate::compat::cpp_try!(r.enter(first));
        let arg_43 = crate::compat::cpp_try!(r.address(cross_count));
        let arg_44 = crate::compat::cpp_try!(r.integer(1));
        crate::compat::cpp_try!(r.store(Kind::I64, arg_44, arg_43, 0));
        let arg_46 = crate::compat::cpp_try!(r.address(cross_address));
        crate::compat::cpp_try!(r.store(Kind::Ptr, object, arg_46, 0));
        let arg_48 = crate::compat::cpp_try!(r.address(cross_public));
        crate::compat::cpp_try!(r.store(Kind::I64, open, arg_48, 0));
        crate::compat::cpp_try!(r.jump(source_check));
        crate::compat::cpp_try!(r.enter(again));
        let arg_52 = crate::compat::cpp_try!(r.address(cross_address));
        let arg_53 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_52, 0));
        let arg_54 = crate::compat::cpp_try!(r.equal(Kind::Ptr, arg_53, object));
        crate::compat::cpp_try!(r.branch(arg_54, same, other));
        crate::compat::cpp_try!(r.enter(other));
        let arg_57 = crate::compat::cpp_try!(r.address(cross_count));
        let arg_58 = crate::compat::cpp_try!(r.integer(2));
        crate::compat::cpp_try!(r.store(Kind::I64, arg_58, arg_57, 0));
        crate::compat::cpp_try!(r.jump(source_check));
        crate::compat::cpp_try!(r.enter(same));
        let arg_62 = crate::compat::cpp_try!(r.address(cross_public));
        let arg_63 = crate::compat::cpp_try!(r.load(Kind::I64, arg_62, 0));
        let cross_public_now =
            crate::compat::cpp_try!(r.binary(BinaryOp::Or, Kind::I64, arg_63, open));
        let arg_65 = crate::compat::cpp_try!(r.address(cross_public));
        crate::compat::cpp_try!(r.store(Kind::I64, cross_public_now, arg_65, 0));
        crate::compat::cpp_try!(r.jump(source_check));
        crate::compat::cpp_try!(r.enter(source_check));
        let at_source = crate::compat::cpp_try!(r.block());
        let source_type_check = crate::compat::cpp_try!(r.block());
        let bases = crate::compat::cpp_try!(r.block());
        let arg_72 = crate::compat::cpp_try!(r.address(source));
        let arg_73 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_72, 0));
        let arg_74 = crate::compat::cpp_try!(r.equal(Kind::Ptr, object, arg_73));
        crate::compat::cpp_try!(r.branch(arg_74, source_type_check, bases));
        crate::compat::cpp_try!(r.enter(source_type_check));
        let arg_77 = crate::compat::cpp_try!(r.address(source_type));
        let arg_78 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_77, 0));
        let arg_79 = crate::compat::cpp_try!(r.call(Kind::I64, equal, &[r#type, arg_78]));
        crate::compat::cpp_try!(r.branch(arg_79, at_source, bases));
        crate::compat::cpp_try!(r.enter(at_source));
        let arg_82 = crate::compat::cpp_try!(r.address(source_public));
        let arg_83 = crate::compat::cpp_try!(r.load(Kind::I64, arg_82, 0));
        let source_public_now =
            crate::compat::cpp_try!(r.binary(BinaryOp::Or, Kind::I64, arg_83, open));
        let arg_85 = crate::compat::cpp_try!(r.address(source_public));
        crate::compat::cpp_try!(r.store(Kind::I64, source_public_now, arg_85, 0));
        {
            let inside = crate::compat::cpp_try!(r.block());
            let record = crate::compat::cpp_try!(r.block());
            let first_down = crate::compat::cpp_try!(r.block());
            let next_down = crate::compat::cpp_try!(r.block());
            let other_down = crate::compat::cpp_try!(r.block());
            let arg_92 = crate::compat::cpp_try!(r.integer(0));
            let arg_93 = crate::compat::cpp_try!(r.read(Kind::Ptr, derived));
            let arg_94 = crate::compat::cpp_try!(r.equal(Kind::Ptr, arg_93, arg_92));
            crate::compat::cpp_try!(r.branch(arg_94, bases, inside));
            crate::compat::cpp_try!(r.enter(inside));
            let arg_97 = crate::compat::cpp_try!(r.read(Kind::I64, derived_open));
            crate::compat::cpp_try!(r.branch(arg_97, record, bases));
            crate::compat::cpp_try!(r.enter(record));
            let arg_100 = crate::compat::cpp_try!(r.integer(0));
            let arg_101 = crate::compat::cpp_try!(r.address(down_count));
            let arg_102 = crate::compat::cpp_try!(r.load(Kind::I64, arg_101, 0));
            let arg_103 = crate::compat::cpp_try!(r.equal(Kind::I64, arg_102, arg_100));
            crate::compat::cpp_try!(r.branch(arg_103, first_down, next_down));
            crate::compat::cpp_try!(r.enter(first_down));
            let arg_106 = crate::compat::cpp_try!(r.address(down_count));
            let arg_107 = crate::compat::cpp_try!(r.integer(1));
            crate::compat::cpp_try!(r.store(Kind::I64, arg_107, arg_106, 0));
            let derived_address = crate::compat::cpp_try!(r.read(Kind::Ptr, derived));
            let arg_110 = crate::compat::cpp_try!(r.address(down_address));
            crate::compat::cpp_try!(r.store(Kind::Ptr, derived_address, arg_110, 0));
            crate::compat::cpp_try!(r.jump(bases));
            crate::compat::cpp_try!(r.enter(next_down));
            let arg_114 = crate::compat::cpp_try!(r.address(down_address));
            let recorded = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_114, 0));
            let arg_116 = crate::compat::cpp_try!(r.read(Kind::Ptr, derived));
            let arg_117 = crate::compat::cpp_try!(r.equal(Kind::Ptr, recorded, arg_116));
            crate::compat::cpp_try!(r.branch(arg_117, bases, other_down));
            crate::compat::cpp_try!(r.enter(other_down));
            let arg_120 = crate::compat::cpp_try!(r.address(down_count));
            let arg_121 = crate::compat::cpp_try!(r.integer(2));
            crate::compat::cpp_try!(r.store(Kind::I64, arg_121, arg_120, 0));
            crate::compat::cpp_try!(r.jump(bases));
        }
        crate::compat::cpp_try!(r.enter(bases));
        let code = crate::compat::cpp_try!(r.call(Kind::I64, kind, &[r#type]));
        let single = crate::compat::cpp_try!(r.block());
        let not_single = crate::compat::cpp_try!(r.block());
        let multiple = crate::compat::cpp_try!(r.block());
        let done = crate::compat::cpp_try!(r.block());
        let arg_130 = crate::compat::cpp_try!(r.integer(kSiClassType));
        let arg_131 = crate::compat::cpp_try!(r.equal(Kind::I64, code, arg_130));
        crate::compat::cpp_try!(r.branch(arg_131, single, not_single));
        crate::compat::cpp_try!(r.enter(single));
        let arg_134 = crate::compat::cpp_try!(r.load(Kind::Ptr, r#type, kSiBase));
        let arg_135 = crate::compat::cpp_try!(r.read(Kind::Ptr, derived));
        let arg_136 = crate::compat::cpp_try!(r.read(Kind::I64, derived_open));
        crate::compat::cpp_try!(r.call(
            Kind::Void,
            symbol,
            &[arg_134, object, open, arg_135, arg_136],
        ));
        crate::compat::cpp_try!(r.ret_void());
        crate::compat::cpp_try!(r.enter(not_single));
        let arg_140 = crate::compat::cpp_try!(r.integer(kVmiClassType));
        let arg_141 = crate::compat::cpp_try!(r.equal(Kind::I64, code, arg_140));
        crate::compat::cpp_try!(r.branch(arg_141, multiple, done));
        crate::compat::cpp_try!(r.enter(multiple));
        let index = crate::compat::cpp_try!(r.local(Kind::I64));
        let child = crate::compat::cpp_try!(r.local(Kind::Ptr));
        let arg_146 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.write(Kind::I64, index, arg_146));
        let arg_148 = crate::compat::cpp_try!(r.load(Kind::U32, r#type, kVmiCount));
        let total =
            crate::compat::cpp_try!(r.convert(ConvertOp::ZExt, Kind::I64, Kind::U32, arg_148,));
        let test = crate::compat::cpp_try!(r.block());
        let body = crate::compat::cpp_try!(r.block());
        let virtual_base = crate::compat::cpp_try!(r.block());
        let direct = crate::compat::cpp_try!(r.block());
        let located = crate::compat::cpp_try!(r.block());
        crate::compat::cpp_try!(r.jump(test));
        crate::compat::cpp_try!(r.enter(test));
        let arg_157 = crate::compat::cpp_try!(r.read(Kind::I64, index));
        let arg_158 =
            crate::compat::cpp_try!(r.compare(ComparePredicate::Ult, Kind::I64, arg_157, total,));
        crate::compat::cpp_try!(r.branch(arg_158, body, done));
        crate::compat::cpp_try!(r.enter(body));
        let bases_start = crate::compat::cpp_try!(r.at(r#type, kVmiBases));
        let arg_162 = crate::compat::cpp_try!(r.integer(16));
        let arg_163 = crate::compat::cpp_try!(r.read(Kind::I64, index));
        let arg_164 = crate::compat::cpp_try!(r.binary(BinaryOp::Mul, Kind::I64, arg_163, arg_162));
        let entry = crate::compat::cpp_try!(r.at_value(bases_start, arg_164));
        let flags = crate::compat::cpp_try!(r.load(Kind::I64, entry, 8));
        let arg_167 = crate::compat::cpp_try!(r.integer(8));
        let offset = crate::compat::cpp_try!(r.binary(BinaryOp::Shr, Kind::I64, flags, arg_167));
        let arg_169 = crate::compat::cpp_try!(r.integer(1));
        let arg_170 = crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, flags, arg_169));
        crate::compat::cpp_try!(r.branch(arg_170, virtual_base, direct));
        crate::compat::cpp_try!(r.enter(virtual_base));
        let arg_173 = crate::compat::cpp_try!(r.load(Kind::Ptr, object, 0));
        let arg_174 = crate::compat::cpp_try!(r.at_value(arg_173, offset));
        let arg_175 = crate::compat::cpp_try!(r.load(Kind::I64, arg_174, 0));
        let arg_176 = crate::compat::cpp_try!(r.at_value(object, arg_175));
        crate::compat::cpp_try!(r.write(Kind::Ptr, child, arg_176));
        crate::compat::cpp_try!(r.jump(located));
        crate::compat::cpp_try!(r.enter(direct));
        let arg_180 = crate::compat::cpp_try!(r.at_value(object, offset));
        crate::compat::cpp_try!(r.write(Kind::Ptr, child, arg_180));
        crate::compat::cpp_try!(r.jump(located));
        crate::compat::cpp_try!(r.enter(located));
        let arg_184 = crate::compat::cpp_try!(r.integer(1));
        let arg_185 = crate::compat::cpp_try!(r.integer(2));
        let arg_186 = crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, flags, arg_185));
        let base_public =
            crate::compat::cpp_try!(r.binary(BinaryOp::UShr, Kind::I64, arg_186, arg_184));
        let arg_188 = crate::compat::cpp_try!(r.load(Kind::Ptr, entry, 0));
        let arg_189 = crate::compat::cpp_try!(r.read(Kind::Ptr, child));
        let arg_190 =
            crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, open, base_public));
        let arg_191 = crate::compat::cpp_try!(r.read(Kind::Ptr, derived));
        let arg_192 = crate::compat::cpp_try!(r.read(Kind::I64, derived_open));
        let arg_193 =
            crate::compat::cpp_try!(r.binary(BinaryOp::And, Kind::I64, arg_192, base_public,));
        crate::compat::cpp_try!(r.call(
            Kind::Void,
            symbol,
            &[arg_188, arg_189, arg_190, arg_191, arg_193],
        ));
        let arg_195 = crate::compat::cpp_try!(r.integer(1));
        let arg_196 = crate::compat::cpp_try!(r.read(Kind::I64, index));
        let arg_197 = crate::compat::cpp_try!(r.add(Kind::I64, arg_196, arg_195));
        crate::compat::cpp_try!(r.write(Kind::I64, index, arg_197));
        crate::compat::cpp_try!(r.jump(test));
        crate::compat::cpp_try!(r.enter(done));
        crate::compat::cpp_try!(r.ret_void());
        Ok(())
    }

    fn cast_type_queries(&mut self) -> Result<(u32, u32), StringError> {
        let equal = crate::compat::cpp_try!(self.function(
            b"__cppgm_type_equal",
            Kind::I64,
            &[Kind::Ptr, Kind::Ptr],
            false,
        ));
        let kind = crate::compat::cpp_try!(self.function(
            b"__cppgm_type_kind",
            Kind::I64,
            &[Kind::Ptr],
            false,
        ));

        Ok((equal, kind))
    }

    // Support::dynamic_cast_member()
    fn dynamic_cast_member(&mut self) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.type_kind());
        crate::compat::cpp_try!(self.type_equal());
        crate::compat::cpp_try!(self.walk());
        let walk_symbol = crate::compat::cpp_try!(self.function(
            b"__cppgm_cast_walk",
            Kind::Void,
            &[Kind::Ptr, Kind::Ptr, Kind::I64, Kind::Ptr, Kind::I64],
            false,
        ));
        let symbol = crate::compat::cpp_try!(self.function(
            b"__dynamic_cast",
            Kind::Ptr,
            &[Kind::Ptr, Kind::Ptr, Kind::Ptr, Kind::I64],
            true,
        ));
        let mut body_loan = self.runtime_.routine(symbol);
        let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
        let scope = Support::new(&mut runtime);
        let state: [&[u8]; 4] = [
            b"__cppgm_cast_source_public",
            b"__cppgm_cast_down_count",
            b"__cppgm_cast_cross_count",
            b"__cppgm_cast_cross_public",
        ];
        let null = crate::compat::cpp_try!(r.block());
        let cast = crate::compat::cpp_try!(r.block());
        let arg_9 = crate::compat::cpp_try!(r.integer(0));
        let arg_10 = r.param(0_u32);
        let arg_11 = crate::compat::cpp_try!(r.equal(Kind::Ptr, arg_10, arg_9));
        crate::compat::cpp_try!(r.branch(arg_11, null, cast));
        crate::compat::cpp_try!(r.enter(null));
        let arg_14 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_14));
        crate::compat::cpp_try!(r.enter(cast));
        for name in state {
            let arg_17 = crate::compat::cpp_try!(scope.runtime_.global(name, 8_u64));
            let arg_18 = crate::compat::cpp_try!(r.address(arg_17));
            let arg_19 = crate::compat::cpp_try!(r.integer(0));
            crate::compat::cpp_try!(r.store(Kind::I64, arg_19, arg_18, 0));
        }
        let arg_21 = crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_cast_source", 8_u64));
        let arg_22 = crate::compat::cpp_try!(r.address(arg_21));
        let arg_23 = r.param(0_u32);
        crate::compat::cpp_try!(r.store(Kind::Ptr, arg_23, arg_22, 0));
        let arg_25 =
            crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_cast_source_type", 8_u64));
        let arg_26 = crate::compat::cpp_try!(r.address(arg_25));
        let arg_27 = r.param(1_u32);
        crate::compat::cpp_try!(r.store(Kind::Ptr, arg_27, arg_26, 0));
        let arg_29 = crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_cast_target", 8_u64));
        let arg_30 = crate::compat::cpp_try!(r.address(arg_29));
        let arg_31 = r.param(2_u32);
        crate::compat::cpp_try!(r.store(Kind::Ptr, arg_31, arg_30, 0));
        let arg_33 = r.param(0_u32);
        let vtable = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_33, 0));
        let arg_35 = crate::compat::cpp_try!(r.load(Kind::I64, vtable, -16));
        let arg_36 = r.param(0_u32);
        let whole = crate::compat::cpp_try!(r.at_value(arg_36, arg_35));
        let arg_38 = crate::compat::cpp_try!(r.load(Kind::Ptr, vtable, -8));
        let arg_39 = crate::compat::cpp_try!(r.integer(1));
        let arg_40 = crate::compat::cpp_try!(r.integer(0));
        let arg_41 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.call(
            Kind::Void,
            walk_symbol,
            &[arg_38, whole, arg_39, arg_40, arg_41],
        ));
        let down = crate::compat::cpp_try!(r.block());
        let not_down = crate::compat::cpp_try!(r.block());
        let source_open = crate::compat::cpp_try!(r.block());
        let unique = crate::compat::cpp_try!(r.block());
        let open = crate::compat::cpp_try!(r.block());
        let fail = crate::compat::cpp_try!(r.block());
        let arg_49 = crate::compat::cpp_try!(r.integer(1));
        let arg_50 =
            crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_cast_down_count", 8_u64));
        let arg_51 = crate::compat::cpp_try!(r.address(arg_50));
        let arg_52 = crate::compat::cpp_try!(r.load(Kind::I64, arg_51, 0));
        let arg_53 = crate::compat::cpp_try!(r.equal(Kind::I64, arg_52, arg_49));
        crate::compat::cpp_try!(r.branch(arg_53, down, not_down));
        crate::compat::cpp_try!(r.enter(down));
        let arg_56 =
            crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_cast_down_address", 8_u64));
        let arg_57 = crate::compat::cpp_try!(r.address(arg_56));
        let arg_58 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_57, 0));
        crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_58));
        crate::compat::cpp_try!(r.enter(not_down));
        let arg_61 =
            crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_cast_source_public", 8_u64));
        let arg_62 = crate::compat::cpp_try!(r.address(arg_61));
        let arg_63 = crate::compat::cpp_try!(r.load(Kind::I64, arg_62, 0));
        crate::compat::cpp_try!(r.branch(arg_63, source_open, fail));
        crate::compat::cpp_try!(r.enter(source_open));
        let arg_66 = crate::compat::cpp_try!(r.integer(1));
        let arg_67 =
            crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_cast_cross_count", 8_u64));
        let arg_68 = crate::compat::cpp_try!(r.address(arg_67));
        let arg_69 = crate::compat::cpp_try!(r.load(Kind::I64, arg_68, 0));
        let arg_70 = crate::compat::cpp_try!(r.equal(Kind::I64, arg_69, arg_66));
        crate::compat::cpp_try!(r.branch(arg_70, unique, fail));
        crate::compat::cpp_try!(r.enter(unique));
        let arg_73 =
            crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_cast_cross_public", 8_u64));
        let arg_74 = crate::compat::cpp_try!(r.address(arg_73));
        let arg_75 = crate::compat::cpp_try!(r.load(Kind::I64, arg_74, 0));
        crate::compat::cpp_try!(r.branch(arg_75, open, fail));
        crate::compat::cpp_try!(r.enter(open));
        let arg_78 =
            crate::compat::cpp_try!(scope.runtime_.global(b"__cppgm_cast_cross_address", 8_u64));
        let arg_79 = crate::compat::cpp_try!(r.address(arg_78));
        let arg_80 = crate::compat::cpp_try!(r.load(Kind::Ptr, arg_79, 0));
        crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_80));
        crate::compat::cpp_try!(r.enter(fail));
        let arg_83 = crate::compat::cpp_try!(r.integer(0));
        crate::compat::cpp_try!(r.ret(Kind::Ptr, arg_83));
        Ok(())
    }

    // Support::throw_runtime_error
    fn throw_runtime_error(
        &mut self,
        routine: &[u8],
        r#type: &[u8],
        name: &[u8],
        vtable: &[u8],
        base_type: Option<&[u8]>,
        base_name: Option<&[u8]>,
    ) -> Result<(), StringError> {
        let exception_name =
            crate::compat::cpp_try!(self.runtime_.string(b"_ZTSSt9exception", b"St9exception"));
        let id = crate::compat::cpp_try!(self.runtime_.name(b"_ZTISt9exception"));
        let mut base = crate::compat::cpp_try!(self.runtime_.symbol_for(id));
        if self.runtime_.symbol_kind(base) == SymbolKind::Unresolved {
            let symbol = crate::compat::cpp_try!(self.runtime_.global(kVtableNames[0], 0));
            crate::compat::cpp_try!(self.runtime_.words(
                b"_ZTISt9exception",
                &[
                    DataWord { symbol, value: 16 },
                    DataWord {
                        symbol: exception_name,
                        value: 0,
                    },
                ],
            ));
        }
        if let Some(base_type) = base_type {
            let exception = base;
            let id = crate::compat::cpp_try!(self.runtime_.name(base_type));
            base = crate::compat::cpp_try!(self.runtime_.symbol_for(id));
            if self.runtime_.symbol_kind(base) == SymbolKind::Unresolved {
                let symbol = crate::compat::cpp_try!(self.runtime_.global(kVtableNames[1], 0));
                let base_name = base_name.unwrap(); // both supplied by bad_cast
                let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"_ZTS"));
                crate::compat::cpp_try!(spelling.append(base_name));
                let base_name_symbol =
                    crate::compat::cpp_try!(self.runtime_.string(spelling.as_bytes(), base_name));
                crate::compat::cpp_try!(self.runtime_.words(
                    base_type,
                    &[
                        DataWord { symbol, value: 16 },
                        DataWord {
                            symbol: base_name_symbol,
                            value: 0,
                        },
                        DataWord {
                            symbol: exception,
                            value: 0,
                        },
                    ],
                ));
            }
        }
        let type_name = {
            let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"_ZTS"));
            crate::compat::cpp_try!(spelling.append(name));
            crate::compat::cpp_try!(self.runtime_.string(spelling.as_bytes(), name))
        };
        let symbol = crate::compat::cpp_try!(self.runtime_.global(kVtableNames[1], 0));
        let information = crate::compat::cpp_try!(self.runtime_.words(
            r#type,
            &[
                DataWord { symbol, value: 16 },
                DataWord {
                    symbol: type_name,
                    value: 0,
                },
                DataWord {
                    symbol: base,
                    value: 0,
                },
            ],
        ));
        let table = crate::compat::cpp_try!(self.runtime_.words(
            vtable,
            &[
                DataWord {
                    symbol: kNoId,
                    value: 0,
                },
                DataWord {
                    symbol: information,
                    value: 0,
                },
                DataWord {
                    symbol: kNoId,
                    value: 0,
                },
                DataWord {
                    symbol: kNoId,
                    value: 0,
                },
            ],
        ));
        let symbol = crate::compat::cpp_try!(self.function(routine, Kind::Void, &[], true));
        let mut body_loan = self.runtime_.routine(symbol);
        let (mut runtime, mut r) = crate::compat::cpp_try!(body_loan.open());
        let mut scope = Support::new(&mut runtime);
        let size = crate::compat::cpp_try!(r.integer(8));
        let allocate = crate::compat::cpp_try!(scope.function(
            b"__cxa_allocate_exception",
            Kind::Ptr,
            &[Kind::I64],
            false,
        ));
        let object = crate::compat::cpp_try!(r.call(Kind::Ptr, allocate, &[size]));
        let address = crate::compat::cpp_try!(r.address(table));
        let address = crate::compat::cpp_try!(r.at(address, 16));
        crate::compat::cpp_try!(r.store(Kind::Ptr, address, object, 0));
        let address = crate::compat::cpp_try!(r.address(information));
        let zero = crate::compat::cpp_try!(r.integer(0));
        let throw = crate::compat::cpp_try!(scope.function(
            b"__cxa_throw",
            Kind::Void,
            &[Kind::Ptr, Kind::Ptr, Kind::Ptr],
            false,
        ));
        crate::compat::cpp_try!(r.call(Kind::Void, throw, &[object, address, zero]));
        crate::compat::cpp_try!(r.unreachable());
        Ok(())
    }

    // Support::bad_cast()
    fn bad_cast(&mut self) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.throw_runtime_error(
            b"__cxa_bad_cast",
            b"_ZTISt8bad_cast",
            b"St8bad_cast",
            b"_ZTVSt8bad_cast",
            None,
            None,
        ));
        crate::compat::cpp_try!(self.throw_runtime_error(
            b"__cxa_bad_typeid",
            b"_ZTISt10bad_typeid",
            b"St10bad_typeid",
            b"_ZTVSt10bad_typeid",
            None,
            None,
        ));
        crate::compat::cpp_try!(self.throw_runtime_error(
            b"__cxa_throw_bad_array_new_length",
            b"_ZTISt20bad_array_new_length",
            b"St20bad_array_new_length",
            b"_ZTVSt20bad_array_new_length",
            Some(b"_ZTISt9bad_alloc"),
            Some(b"St9bad_alloc"),
        ));
        Ok(())
    }
}

#[path = "construction/numeric_helpers.rs"]
mod numeric_helpers;
pub use numeric_helpers::{build_support_member, support_member_of};
