//! Builtin registration, query/intrinsic typing and callable rewrites.
use super::analyzer_h::{Analyzer, AnalyzerFailure, AtomicForm, Message};
use super::ast_expressions_h::{
    BinaryExpr, CallExpr, CastExpr, Expr, ExprKind, KeywordLiteralExpr, LiteralExpr, ParenExpr,
    UnaryExpr,
};
use super::constant_values_h::{
    ConstEntityRef, ConstPlace, ConstValueDraft, IntegerValue, PointerTo, RootKind, ValueKind,
};
use super::conversions_h::{
    ClassOfRef, IsArithmetic, IsFloating, IsIntegralOrUnscopedEnum, IsVoid,
};
use super::entity_records_h::{EntityKind, NamespaceEntity, VariableEntity};
use super::expression_facts_h::{
    ExprFacts, ValueCategory, kBitField, kDependentUse, kFolded, kIntrinsic, kOverflowPredicate,
    kOverflowResultWidthShift, kUserLiteral, kValueDependentUse,
};
use super::function_records_h::{
    BuiltinFunction, FunctionEntity, Intrinsic, kAtomicBufferedCall, kAtomicRuntimeCall,
};
use super::fundamental_type_h::FundamentalType;
use super::gnu_builtins_h::{
    FindGnuBuiltin, GnuBuiltin, GnuBuiltinEntry, IsCOnlyBuiltin, IsCoroutineBuiltin,
    IsGnuBuiltinCandidate, StdcBitOp, VectorLanewiseOp, kGnuVectorLaneOperations,
};
use super::identifier_table_h::Identifier;
use super::integral_arithmetic_h::{
    ConvertIntegral, IntegralKind, IntegralKindOf, IsIntegralType, IsSignedConstant,
};
use super::lookup_h::{LookupFilter, LookupResult};
use super::semantic_graph_h::{BindingKind, Scope};
use super::semantic_types_h::{Constant, RefQualifier, Type, TypeKind, kAtomic, kConst};
use super::small_list_h::SmallList;
use super::string_literals_cpp::BuiltinNanText;
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_slice::ArenaSlice;
use crate::compat::byte_string::{BorrowedCStr, ByteString};
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node, OptChild};
use std::ffi::CStr;
use std::ptr;

/// The child node in the argument list at this read.
fn BuiltinArgument<'a>(expr: Node<'a, CallExpr>, index: u32) -> Node<'a, Expr> {
    expr.get().arguments.get(index).must().get().must()
}

/// Read the unqualified type of an argument after typing has succeeded.
fn BuiltinArgumentType<'a>(argument: Node<'a, Expr>) -> &'a Type {
    argument
        .get()
        .facts
        .get()
        .must()
        .r#type
        .get()
        .must()
        .unqualified_type()
}

impl<'a> Analyzer<'a> {
    pub(super) fn integer_register(
        &self,
        r#type: &'a Type,
        bytes: u64,
    ) -> Result<bool, AnalyzerFailure> {
        let r#type = r#type.unqualified_type();
        let mut size = 0;
        let mut alignment = 0;
        let integral_vector = r#type.kind == TypeKind::Vector
            && IsIntegralType(r#type.element_type().must().unqualified_type());
        Ok(integral_vector
            && crate::compat::cpp_try!(self.type_size(r#type, &mut size, &mut alignment, 0))
            && size == bytes)
    }

    #[inline(never)]
    pub(super) fn builtin_lookup(
        &self,
        name: &'a Identifier,
        none: LookupResult<'a>,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        let Some(builtin) = crate::compat::cpp_try!(self.builtin_function(name)) else {
            return Ok(none);
        };
        let defaults = LookupResult::<'a>::default();
        let mut result = LookupResult::<'a> {
            functions: self
                .names_
                .find(self.graph_.global_ref().must(), name)
                .must()
                .functions,
            ..defaults
        };
        let mut node = result.functions;
        while let Some(current) = node {
            if current
                .as_ref()
                .binding
                .get()
                .must()
                .entity
                .get_as::<FunctionEntity>()
                .is_some_and(|f| ptr::eq(f, builtin.as_ref()))
            {
                result.binding = current.get_same_link(|n| &n.binding);
            }
            node = current.get_same_link(|n| &n.next);
        }
        Ok(result)
    }
}

fn FunctionKindOf(builtin: GnuBuiltin) -> BuiltinFunction {
    match builtin {
        GnuBuiltin::Abort => BuiltinFunction::Abort,
        GnuBuiltin::Memcpy => BuiltinFunction::Memcpy,
        GnuBuiltin::Memmove => BuiltinFunction::Memmove,
        GnuBuiltin::Strlen => BuiltinFunction::Strlen,
        GnuBuiltin::Unreachable => BuiltinFunction::Unreachable,
        GnuBuiltin::Expect => BuiltinFunction::Expect,
        GnuBuiltin::Trap => BuiltinFunction::Trap,
        GnuBuiltin::Library | GnuBuiltin::FloatAbs => BuiltinFunction::Library,
        _ => BuiltinFunction::Intrinsic,
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn control_intrinsic(
        &self,
        expr: Node<'a, CallExpr>,
        builtin: GnuBuiltin,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        use crate::compat::cpp_try;

        let arguments = expr.get().arguments.as_slice();
        let location = expr.base_.location;
        let facts;
        if builtin == GnuBuiltin::WasmMinMax {
            if !super::target_model_h::is_wasm(self.types_.target()) {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"Wasm floating builtin requires a Wasm target"),
                ));
            }
            if arguments.len() != 2 {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"Wasm floating minimum or maximum requires two arguments"),
                ));
            }
            let ty = self
                .types_
                .fundamental_ref(if variant < 2 {
                    FundamentalType::Float
                } else {
                    FundamentalType::Double
                })
                .must();
            for slot in arguments {
                let argument = slot.get().must();
                if cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                    return Ok(None);
                }
                cpp_try!(self.convert_node(argument, ty, false, false));
            }
            facts = cpp_try!(self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue));
            facts
                .set_value(u64::from(Intrinsic::WasmFloatMinMax.0) | (u64::from(variant & 1) << 8));
        } else if builtin == GnuBuiltin::WasmMemory {
            if !super::target_model_h::is_wasm(self.types_.target()) {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"Wasm memory builtin requires a Wasm target"),
                ));
            }
            if arguments.len() != 1 + usize::from(variant) {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"wrong number of arguments to a Wasm memory builtin"),
                ));
            }
            let argument = arguments[0].get().must();
            let Some(index) = cpp_try!(self.typed_value(Some(argument), scope)) else {
                return Ok(None);
            };
            let mut memory = Constant::zero();
            let mut high = 0;
            let constant = cpp_try!(self.integral_constant_wide(
                Some(argument),
                Some(scope),
                &mut memory,
                &mut high,
            ));
            if (!constant
                && (self.template_depth_.get() == 0
                    || index.flags() & (kDependentUse | kValueDependentUse) == 0))
                || (constant && (memory.bits != 0 || high != 0))
            {
                return Err(Self::error(
                    self,
                    argument.location,
                    Message::new(c"Wasm memory index must be the integer constant zero"),
                ));
            }
            let size = self
                .types_
                .fundamental_ref(FundamentalType::UnsignedLongInt)
                .must();
            if variant != 0 {
                let pages = arguments[1].get().must();
                if cpp_try!(self.typed_value(Some(pages), scope)).is_none() {
                    return Ok(None);
                }
                cpp_try!(self.convert_node(pages, size, false, false));
            }
            facts =
                cpp_try!(self.new_facts_node(expr.upcast(), Some(size), ValueCategory::PRValue));
            facts.set_value(u64::from(
                if variant == 0 {
                    Intrinsic::WasmMemorySize
                } else {
                    Intrinsic::WasmMemoryGrow
                }
                .0,
            ));
        } else if builtin == GnuBuiltin::FrameAddress {
            let return_address = variant != 0;
            if arguments.len() != 1 {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(if return_address {
                        c"__builtin_return_address takes one argument"
                    } else {
                        c"__builtin_frame_address takes one argument"
                    }),
                ));
            }
            if return_address && super::target_model_h::is_wasm(self.types_.target()) {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"__builtin_return_address requires a native target"),
                ));
            }
            let argument = arguments[0].get().must();
            let Some(operand) = cpp_try!(self.typed_value(Some(argument), scope)) else {
                return Ok(None);
            };
            let mut level = Constant::zero();
            let constant = cpp_try!(self.integral_constant(argument, Some(scope), &mut level));
            if (!constant
                && (self.template_depth_.get() == 0
                    || operand.flags() & (kDependentUse | kValueDependentUse) == 0))
                || (constant && level.bits > u64::from(u32::MAX))
            {
                return Err(Self::error(
                    self,
                    argument.location,
                    Message::new(c"a frame level must be a nonnegative constant unsigned integer"),
                ));
            }
            let unsigned = self
                .types_
                .fundamental_ref(FundamentalType::UnsignedInt)
                .must();
            cpp_try!(self.convert_node(argument, unsigned, false, false));
            let void = self.types_.fundamental_ref(FundamentalType::Void).must();
            let pointer = cpp_try!(self.types_.pointer(void));
            facts =
                cpp_try!(self.new_facts_node(expr.upcast(), Some(pointer), ValueCategory::PRValue));
            let kind = if return_address {
                Intrinsic::ReturnAddress
            } else {
                Intrinsic::FrameAddress
            };
            facts.set_value(u64::from(kind.0) | (level.bits << 8));
        } else if builtin == GnuBuiltin::FltRounds {
            if !arguments.is_empty() {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"__builtin_flt_rounds takes no arguments"),
                ));
            }
            let ty = self.types_.fundamental_ref(FundamentalType::Int).must();
            facts = cpp_try!(self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue));
            facts.set_value(u64::from(Intrinsic::FltRounds.0));
        } else {
            if arguments.len() != usize::from(variant) {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"wrong number of arguments to an MXCSR builtin"),
                ));
            }
            let word = self
                .types_
                .fundamental_ref(FundamentalType::UnsignedInt)
                .must();
            if variant != 0 {
                let argument = arguments[0].get().must();
                if cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                    return Ok(None);
                }
                cpp_try!(self.convert_node(argument, word, false, false));
            }
            let ty = if variant != 0 {
                self.types_.fundamental_ref(FundamentalType::Void).must()
            } else {
                word
            };
            facts = cpp_try!(self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue));
            facts.set_value(u64::from(
                if variant != 0 {
                    Intrinsic::WriteMxcsr
                } else {
                    Intrinsic::ReadMxcsr
                }
                .0,
            ));
        }
        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    #[inline(never)]
    pub(super) fn builtin_function(
        &self,
        name: &'a Identifier,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let spelling = name.spelling_bytes();
        if !IsGnuBuiltinCandidate(spelling, name.length()) {
            return Ok(None);
        }
        if self.builtin_names_.len() <= name.id() as usize {
            crate::compat::cpp_try!(
                self.builtin_names_
                    .resize(name.id().wrapping_add(1) as usize, 0)
            );
        }
        if self.builtin_names_.at(name.id() as usize) == 1 {
            return Ok(None);
        }
        let global = self.graph_.global_node().must();
        let entry = self.names_.find(global.as_ref(), name);
        if let Some(entry) = entry {
            let mut node = entry.functions;
            while let Some(current) = node {
                let func = current
                    .get_same_link(|n| &n.binding)
                    .must()
                    .get_same_link(|b| &b.entity)
                    .must()
                    .downcast::<FunctionEntity>()
                    .must();
                if func.as_ref().gnu_builtin.get() != GnuBuiltin::None {
                    return Ok(Some(func));
                }
                node = current.get_same_link(|n| &n.next);
            }
            return Ok(None);
        }
        let mut entry = GnuBuiltinEntry {
            builtin: GnuBuiltin::None,
            variant: 0,
            signature: None,
            floating: 0,
        };
        let found = FindGnuBuiltin(spelling, name.length(), &mut entry)
            && (self.cxx20_.get() || !IsCoroutineBuiltin(entry.builtin))
            && (self.c_source_.get() || !IsCOnlyBuiltin(entry.builtin))
            && (self.c23_.get() || entry.builtin != GnuBuiltin::C23VaStart);
        self.builtin_names_
            .set_at(name.id() as usize, if found { 2 } else { 1 });
        if !found {
            return Ok(None);
        }
        let vector_shapes = entry.builtin == GnuBuiltin::VectorLanewise
            || entry.builtin == GnuBuiltin::VectorImmediate;
        let ty = if let Some(signature) = entry.signature.filter(|_| !vector_shapes) {
            crate::compat::cpp_try!(
                self.builtin_signature(signature.as_c_str().to_bytes(), entry.floating)
            )
        } else {
            Some(crate::compat::cpp_try!(self.types_.function(
                self.types_.fundamental_ref(FundamentalType::Int).must(),
                &[],
                true,
                0,
                RefQualifier::None,
            )))
        };
        let Some(ty) = ty else {
            return Ok(None);
        };
        let function = crate::compat::cpp_try!(self.new_entity_node::<FunctionEntity>(
            EntityKind::Function,
            Some(name),
            Some(global),
            Some(ty),
        ));
        function.set_cstr_link(|f| &f.label, Some(BorrowedCStr::new(name.spelling_cstr())));
        let sig = crate::compat::cpp_try!(self.signature_of(ty));
        function.set_link_ref(|f| &f.signature, Some(sig));
        function.builtin.set(FunctionKindOf(entry.builtin));
        function.gnu_builtin.set(entry.builtin);
        function.builtin_variant.set(entry.variant);
        function.set_cstr_link(
            |f| &f.builtin_shapes,
            if vector_shapes { entry.signature } else { None },
        );
        function.builtin_scalar.set(entry.floating == b's' as i8);
        function.builtin_masked.set(entry.floating == b'm' as i8);
        function.nothrow.set(true);
        function.c_linkage.set(true);
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Function,
            Some(name),
            Some(function.upcast()),
            Some(ty),
        ));
        binding.set_hidden(true);
        crate::compat::cpp_try!(Self::declare_in(self, global, binding));
        Ok(Some(function))
    }

    pub(super) fn builtin_signature(
        &self,
        signature: &[u8],
        floating: i8,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let mut types = SmallList::<&'a Type, 6>::new();
        let mut pos = 0usize;
        while pos < signature.len() && signature[pos] != b'.' {
            let cv = if signature[pos] == b'C' { kConst } else { 0 };
            if cv != 0 {
                pos += 1;
            }
            let complex = signature[pos] == b'Z';
            let letter = if signature[pos] == b'T' || complex {
                floating as u8
            } else {
                signature[pos]
            };
            pos += 1;
            let mut ty = match letter {
                b'v' => self.types_.fundamental_ref(FundamentalType::Void).must(),
                b'c' => self.types_.fundamental_ref(FundamentalType::Char).must(),
                b'i' => self.types_.fundamental_ref(FundamentalType::Int).must(),
                b'u' => self
                    .types_
                    .fundamental_ref(FundamentalType::UnsignedInt)
                    .must(),
                b'l' => self.types_.fundamental_ref(FundamentalType::LongInt).must(),
                b'x' => self
                    .types_
                    .fundamental_ref(FundamentalType::LongLongInt)
                    .must(),
                b'z' => self.types_.size_type_ref(),
                b'f' => self.types_.fundamental_ref(FundamentalType::Float).must(),
                b'd' => self.types_.fundamental_ref(FundamentalType::Double).must(),
                b'e' => self
                    .types_
                    .fundamental_ref(FundamentalType::LongDouble)
                    .must(),
                b'V' => {
                    let key = crate::compat::cpp_try!(self.special_key_ref(c"__builtin_va_list"));
                    let entry = self.names_.find(self.graph_.global_ref().must(), key);
                    let Some(binding) = entry
                        .and_then(|entry| entry.r#type)
                        .filter(|binding| binding.kind == BindingKind::TypeAlias)
                    else {
                        return Ok(None);
                    };
                    binding.as_ref().r#type.get().must()
                }
                _ => return Ok(None),
            };
            if complex {
                ty = crate::compat::cpp_try!(self.types_.complex(ty));
            }
            if cv != 0 {
                ty = crate::compat::cpp_try!(self.types_.qualified(ty, cv));
            }
            while pos < signature.len() && signature[pos] == b'*' {
                ty = crate::compat::cpp_try!(self.types_.pointer(ty));
                pos += 1;
            }
            crate::compat::cpp_try!(types.push(ty));
        }
        let slice = types.as_slice();
        let params = if slice.len() <= 1 { &[] } else { &slice[1..] };
        self.types_
            .function(
                slice[0],
                params,
                pos < signature.len() && signature[pos] == b'.',
                0,
                RefQualifier::None,
            )
            .map(Some)
            .map_err(Into::into)
    }
}

fn FloatingOf(index: u32) -> FundamentalType {
    if index == 0 {
        FundamentalType::Double
    } else if index == 1 {
        FundamentalType::Float
    } else {
        FundamentalType::LongDouble
    }
}

struct BitOperation {
    kind: Intrinsic,
    argument: FundamentalType,
}

fn BitOperationOf(builtin: GnuBuiltin, variant: u8) -> BitOperation {
    const REVERSED: [FundamentalType; 4] = [
        FundamentalType::UnsignedChar,
        FundamentalType::UnsignedShortInt,
        FundamentalType::UnsignedInt,
        FundamentalType::UnsignedLongInt,
    ];
    if builtin == GnuBuiltin::BitReverse {
        return BitOperation {
            kind: Intrinsic::BitReverse,
            argument: REVERSED[variant as usize],
        };
    }
    const KINDS: [Intrinsic; 5] = [
        Intrinsic::ByteSwap,
        Intrinsic::CountLeadingZeros,
        Intrinsic::CountTrailingZeros,
        Intrinsic::PopCount,
        Intrinsic::FindFirstSet,
    ];
    const SWAPPED: [FundamentalType; 3] = [
        FundamentalType::UnsignedShortInt,
        FundamentalType::UnsignedInt,
        FundamentalType::UnsignedLongInt,
    ];
    const COUNTED: [FundamentalType; 3] = [
        FundamentalType::UnsignedInt,
        FundamentalType::UnsignedLongInt,
        FundamentalType::UnsignedLongLongInt,
    ];
    const FIRST_SET: [FundamentalType; 3] = [
        FundamentalType::Int,
        FundamentalType::LongInt,
        FundamentalType::LongLongInt,
    ];
    let kind = KINDS[(variant / 3) as usize];
    let argument = if kind == Intrinsic::ByteSwap {
        SWAPPED[(variant % 3) as usize]
    } else if kind == Intrinsic::FindFirstSet {
        FIRST_SET[(variant % 3) as usize]
    } else {
        COUNTED[(variant % 3) as usize]
    };
    BitOperation { kind, argument }
}

impl<'a> Analyzer<'a> {
    pub(super) fn vector_shape(
        &self,
        shape: &mut &[u8],
        const_pointee: bool,
    ) -> Result<&'a Type, AnalyzerFailure> {
        let mut times = 1;
        if shape.first().is_some_and(|&b| b == b'2' || b == b'4') {
            times = (shape[0] - b'0') as u64;
            *shape = &shape[1..];
        }
        let letter = shape[0];
        *shape = &shape[1..];
        let byte = self.types_.fundamental_ref(FundamentalType::Char).must();
        let single = self.types_.fundamental_ref(FundamentalType::Float).must();
        let wide = self.types_.fundamental_ref(FundamentalType::Double).must();
        let word = self.types_.fundamental_ref(FundamentalType::Int).must();
        let quad = self
            .types_
            .fundamental_ref(FundamentalType::LongLongInt)
            .must();
        let mut ty = match letter {
            b'F' => crate::compat::cpp_try!(self.types_.vector(single, 4, None, false)),
            b'D' => crate::compat::cpp_try!(self.types_.vector(wide, 2, None, false)),
            b'G' => crate::compat::cpp_try!(self.types_.vector(single, 2, None, false)),
            b'B' => crate::compat::cpp_try!(self.types_.vector(byte, 16, None, false)),
            b'H' => {
                let short = self
                    .types_
                    .fundamental_ref(FundamentalType::ShortInt)
                    .must();
                crate::compat::cpp_try!(self.types_.vector(short, 8, None, false))
            }
            b'W' => crate::compat::cpp_try!(self.types_.vector(word, 4, None, false)),
            b'Q' | b'R' => crate::compat::cpp_try!(self.types_.vector(quad, 2, None, false)),
            b'f' => single,
            b'd' => wide,
            b'c' => byte,
            b'i' => word,
            b'x' => quad,
            _ => self.types_.fundamental_ref(FundamentalType::Void).must(),
        };
        if times != 1 && ty.kind == TypeKind::Vector {
            ty = crate::compat::cpp_try!(self.types_.vector(
                ty.element_type().must(),
                ty.bound * times,
                None,
                false,
            ));
        }
        if shape.first() == Some(&b'*') {
            *shape = &shape[1..];
            let pointee = if const_pointee {
                crate::compat::cpp_try!(self.types_.qualified(ty, kConst))
            } else {
                ty
            };
            ty = crate::compat::cpp_try!(self.types_.pointer(pointee));
        }
        Ok(ty)
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn header_builtin(
        &self,
        function: &'a FunctionEntity,
    ) -> Result<Option<&'a FunctionEntity>, AnalyzerFailure> {
        const EXPANDED: [(&CStr, &CStr); 5] = [
            (c"_mm_clflush", c"__builtin_ia32_clflush"),
            (c"_mm_lfence", c"__builtin_ia32_lfence"),
            (c"_mm_mfence", c"__builtin_ia32_mfence"),
            (c"_mm_pause", c"__builtin_ia32_pause"),
            (c"_mm_sfence", c"__builtin_ia32_sfence"),
        ];
        let name_id = function.base.name.borrow().must();
        if !function.c_linkage.get()
            || function.defined.get()
            || !name_id.spelling_bytes().starts_with(b"_mm_")
        {
            return Ok(Some(function));
        }
        let spelling = name_id.spelling_cstr();
        for (name, expanded) in EXPANDED {
            if spelling == name {
                let key = crate::compat::cpp_try!(self.special_key_ref(expanded));
                return Ok(
                    crate::compat::cpp_try!(self.builtin_function(key)).map(ArenaNode::as_ref)
                );
            }
        }
        Ok(Some(function))
    }

    #[inline(never)]
    pub(super) fn overflow_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let predicate = variant >= 3;
        let mut result_width = 0;
        if expr.arguments.len() != 3 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to an overflow builtin"),
            ));
        }
        for i in 0..3 {
            let argument = BuiltinArgument(expr, i);
            let Some(operand) = crate::compat::cpp_try!(self.typed_value(Some(argument), scope))
            else {
                return Ok(None);
            };
            let ty = operand.r#type.get().must().unqualified_type();
            if i == 2 {
                if predicate {
                    if !IsIntegralType(ty) || ty.fundamental == FundamentalType::Bool {
                        return Err(Self::error(
                            self,
                            argument.location,
                            Message::new(c"an overflow predicate's result type is no integer"),
                        ));
                    }
                    if operand.flags() & kBitField != 0
                        && let Some(variable) = operand.entity.get_as::<VariableEntity>()
                        && let Some(member) = variable.data_member.get()
                        && member.bit_field.get()
                    {
                        result_width = member.width.get() as u32;
                    }
                    continue;
                }
                let pointer = if ty.kind == TypeKind::Array {
                    crate::compat::cpp_try!(self.types_.pointer(ty.array_element().must()))
                } else {
                    ty
                };
                let result = if pointer.kind == TypeKind::Pointer {
                    pointer.element_type()
                } else {
                    None
                };
                let invalid = result.is_none_or(|result| {
                    result.cv & kConst != 0
                        || !IsIntegralType(result.unqualified_type())
                        || result.unqualified_type().fundamental == FundamentalType::Bool
                });
                if invalid {
                    return Err(Self::error(
                        self,
                        argument.location,
                        Message::new(
                            c"an overflow builtin's result is no pointer to a modifiable integer",
                        ),
                    ));
                }
                crate::compat::cpp_try!(self.convert_operand(argument, pointer));
                continue;
            }
            if !IsIntegralOrUnscopedEnum(ty) {
                return Err(Self::error(
                    self,
                    argument.location,
                    Message::new(c"an overflow builtin's operand is no integer"),
                ));
            }
            let promoted = self.promoted(ty);
            crate::compat::cpp_try!(self.convert_operand(argument, promoted));
        }
        let ty = self.types_.fundamental_ref(FundamentalType::Bool).must();
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(ty),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kIntrinsic);
        facts.set_value(
            u64::from(Intrinsic::AddOverflow.0)
                + u64::from(if predicate { variant - 3 } else { variant }),
        );
        if predicate {
            let operand =
                kOverflowPredicate | (u64::from(result_width) << kOverflowResultWidthShift);
            facts.set_value(facts.value() | operand);
        }
        Ok(Some(facts.as_ref()))
    }

    pub(super) fn typed_overflow_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if expr.arguments.len() != 3 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"an overflow builtin takes three arguments"),
            ));
        }
        const WORDS: [FundamentalType; 6] = [
            FundamentalType::Int,
            FundamentalType::LongInt,
            FundamentalType::LongLongInt,
            FundamentalType::UnsignedInt,
            FundamentalType::UnsignedLongInt,
            FundamentalType::UnsignedLongLongInt,
        ];
        let word = self
            .types_
            .fundamental_ref(WORDS[usize::from(variant % 6)])
            .must();
        let parameters = [
            word,
            word,
            crate::compat::cpp_try!(self.types_.pointer(word)),
        ];
        for (i, parameter) in parameters.into_iter().enumerate() {
            let argument = BuiltinArgument(expr, i as u32);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            crate::compat::cpp_try!(self.convert_node(argument, parameter, false, false));
        }
        let ty = self.types_.fundamental_ref(FundamentalType::Bool).must();
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(ty),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kIntrinsic);
        facts.set_value(u64::from(Intrinsic::AddOverflow.0) + u64::from(variant / 6));
        Ok(Some(facts.as_ref()))
    }

    pub(super) fn allocation_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        allocate: bool,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        for i in 0..expr.arguments.len() {
            if crate::compat::cpp_try!(self.typed(Some(BuiltinArgument(expr, i)), scope)).is_none()
                || self.failed()
            {
                return Ok(None);
            }
        }
        let key = crate::compat::cpp_try!(self.operator_key(if allocate {
            TokenKind::KW_NEW
        } else {
            TokenKind::KW_DELETE
        }))
        .must();
        let global = self.graph_.global_ref().must();
        let entry = self.names_.find(global, key);
        self.expression_scope_.set(Some(scope));
        self.adl_functions_.clear();
        let facts = crate::compat::cpp_try!(
            self.resolved_call(
                expr,
                entry
                    .and_then(|entry| entry.functions)
                    .map(ArenaNode::as_in_arena),
                None,
                false,
                None,
                false,
                None,
            )
        );
        let Some(facts_ref) = facts else {
            return Ok(None);
        };
        let Some(selected) = facts_ref.entity.get_as::<FunctionEntity>() else {
            return Ok(facts);
        };
        let signature = selected.base.r#type.get().must().canonical_type();
        let mut parameter = 1;
        let ulong = self
            .types_
            .fundamental_ref(FundamentalType::UnsignedLongInt)
            .must();
        let sized = !allocate
            && self.cxx14_.get()
            && signature.param_count() > parameter
            && ptr::eq(signature.param_list()[parameter as usize], ulong);
        if sized {
            parameter += 1;
        }
        if self.cxx17_.get()
            && signature.param_count() > parameter
            && crate::compat::cpp_try!(self.alignment_type()).is_some_and(|alignment| {
                ptr::eq(
                    signature.param_list()[parameter as usize].unqualified_type(),
                    alignment,
                )
            })
        {
            parameter += 1;
        }
        if !sized && signature.param_count() > parameter {
            let argument = signature.param_list()[parameter as usize];
            let tag = if argument.is_reference() {
                ClassOfRef(argument.element_type().must())
            } else {
                None
            };
            if let Some(tag) = tag
                && argument.element_type().must().cv == kConst
            {
                let nothrow_key = crate::compat::cpp_try!(self.special_key_ref(c"nothrow_t"));
                if tag
                    .base
                    .name
                    .borrow()
                    .is_some_and(|name| ptr::eq(name, nothrow_key))
                    && self.in_std(&tag.base)
                {
                    parameter += 1;
                }
            }
        }
        if signature.variadic
            || signature.param_count() != parameter
            || !selected
                .base
                .owner
                .get()
                .is_some_and(|owner| ptr::eq(owner, global))
            || !selected.primary.is_null()
            || selected.templated.get()
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.base_.location,
                Message::new(
                    c"allocation builtin requires a replaceable global allocation function",
                ),
                false,
            ));
        }
        Ok(facts)
    }

    pub(super) fn library_nan_call(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        const NAMES: [&CStr; 3] = [c"__builtin_nan", c"__builtin_nanf", c"__builtin_nanl"];
        const SIGNATURES: [&[u8]; 3] = [b"dCc*", b"fCc*", b"eCc*"];
        let mut slot = self.library_nans_.get()[variant as usize];
        if slot.is_none() {
            let name = crate::compat::cpp_try!(self.special_key_ref(NAMES[variant as usize]));
            let ty =
                crate::compat::cpp_try!(self.builtin_signature(SIGNATURES[variant as usize], 0))
                    .must();
            let function = crate::compat::cpp_try!(self.new_entity_node::<FunctionEntity>(
                EntityKind::Function,
                Some(name),
                self.graph_.global_node(),
                Some(ty),
            ));
            self.library_nans_.set_at(variant as usize, Some(function));
            function.set_cstr_link(|f| &f.label, Some(BorrowedCStr::new(name.spelling_cstr())));
            let sig = crate::compat::cpp_try!(self.signature_of(ty));
            function.set_link_ref(|f| &f.signature, Some(sig));
            function.builtin.set(BuiltinFunction::Library);
            function.gnu_builtin.set(GnuBuiltin::Library);
            function.nothrow.set(true);
            function.c_linkage.set(true);
            slot = Some(function);
        }
        self.expression_scope_.set(Some(scope));
        self.adl_functions_.clear();
        crate::compat::cpp_try!(self.adl_functions_.push(slot.must()));
        self.resolved_call(expr, None, None, false, None, false, None)
    }

    pub(super) fn source_location_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if !expr.arguments.is_empty() {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"a source location builtin takes no arguments"),
            ));
        }
        let kind = Intrinsic(Intrinsic::SourceFile.0.wrapping_add(variant));
        let ty = if kind == Intrinsic::SourceLocationRecord {
            crate::compat::cpp_try!(self.source_location_record(expr.base_.location))
        } else if kind == Intrinsic::SourceFile || kind == Intrinsic::SourceFunction {
            let character = self.types_.fundamental_ref(FundamentalType::Char).must();
            let qualified = crate::compat::cpp_try!(self.types_.qualified(character, kConst));
            Some(crate::compat::cpp_try!(self.types_.pointer(qualified)))
        } else {
            Some(self.types_.fundamental_ref(FundamentalType::Int).must())
        };
        let Some(ty) = ty else {
            return Ok(None);
        };
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(ty),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kIntrinsic);
        facts.set_value(kind.0 as u64);
        Ok(Some(facts.as_ref()))
    }

    pub(super) fn source_location_record(
        &self,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if let Some(ty) = self.source_location_type_.get() {
            return Ok(Some(ty));
        }
        let space = crate::compat::cpp_try!(self.names_.qualified(
            self.graph_.global_ref().must(),
            self.std_key_.get().must(),
            LookupFilter::Namespace,
        ));
        let owner = if !space.ambiguous
            && let Some(binding) = space.binding
            && let Some(ns) = binding.as_ref().entity.get_as::<NamespaceEntity>()
            && let Some(scope) = ns.scope.get()
        {
            let key = crate::compat::cpp_try!(self.special_key_ref(c"source_location"));
            crate::compat::cpp_try!(self.names_.qualified(scope, key, LookupFilter::Elaborated))
        } else {
            LookupResult::default()
        };
        let record_owner = if !owner.ambiguous
            && let Some(binding) = owner.binding
        {
            ClassOfRef(binding.as_ref().r#type.get().must())
        } else {
            None
        };
        let nested = if let Some(record_owner) = record_owner
            && let Some(scope) = record_owner.scope.get()
        {
            let key = crate::compat::cpp_try!(self.special_key_ref(c"__impl"));
            crate::compat::cpp_try!(self.names_.qualified(scope, key, LookupFilter::Elaborated))
        } else {
            LookupResult::default()
        };
        let record = if !nested.ambiguous
            && let Some(binding) = nested.binding
        {
            ClassOfRef(binding.as_ref().r#type.get().must())
        } else {
            None
        };
        let Some(record) = record else {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"invalid std::source_location::__impl for __builtin_source_location"),
                false,
            ));
            return Ok(None);
        };
        if !crate::compat::cpp_try!(self.require_complete(Some(record)))
            || record.member_count.get() != 4
            || record.base_count.get() != 0
            || record.key.get() == TokenKind::KW_UNION
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"invalid std::source_location::__impl for __builtin_source_location"),
                false,
            ));
            return Ok(None);
        }
        let character = self.types_.fundamental_ref(FundamentalType::Char).must();
        let qualified = crate::compat::cpp_try!(self.types_.qualified(character, kConst));
        let text = crate::compat::cpp_try!(self.types_.pointer(qualified));
        let fields = [
            c"_M_file_name",
            c"_M_function_name",
            c"_M_line",
            c"_M_column",
        ];
        let mut seen = 0u8;
        let mut member = record.members.get();
        while let Some(current) = member {
            let variable = current.variable.get().must();
            let name = variable.name.borrow();
            let mut field = 0;
            if let Some(name) = name {
                let spelling = name.spelling_cstr();
                while field < 4 && spelling != fields[field] {
                    field += 1;
                }
            }
            let var_type = variable.r#type.get().must();
            if current.bit_field.get()
                || name.is_none()
                || field == 4
                || seen & (1 << field) != 0
                || if field < 2 {
                    !ptr::eq(var_type, text)
                } else {
                    !IsIntegralType(var_type.unqualified_type())
                }
            {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    Message::new(c"invalid fields in std::source_location::__impl"),
                    false,
                ));
                return Ok(None);
            }
            self.source_location_fields_.set_at(field, Some(current));
            seen |= 1 << field;
            member = current.next.get();
        }
        let qualified = crate::compat::cpp_try!(
            self.types_
                .qualified(record.base.r#type.get().must(), kConst)
        );
        let pointer = crate::compat::cpp_try!(self.types_.pointer(qualified));
        self.source_location_type_.set(Some(pointer));
        Ok(Some(pointer))
    }

    #[inline(never)]
    pub fn source_location_value(
        &self,
        pointer: &'a Type,
        location: u32,
        function: Option<&'a FunctionEntity>,
    ) -> Result<ConstValueDraft<'a>, AnalyzerFailure> {
        let character = self.types_.fundamental_ref(FundamentalType::Char).must();
        let qualified = crate::compat::cpp_try!(self.types_.qualified(character, kConst));
        let text = crate::compat::cpp_try!(self.types_.pointer(qualified));
        let string_address =
            |spelling: &ByteString| -> Result<ConstValueDraft<'a>, AnalyzerFailure> {
                let mut place = ConstPlace::zero();
                place.root = RootKind::Literal;
                if let Some(literal) = crate::compat::cpp_try!(self.text_literal(spelling)) {
                    place.set_entity(ConstEntityRef::Expr(literal.upcast()));
                }
                Ok(PointerTo(&place, Some(text)))
            };
        let mut field_drafts = [ConstValueDraft::zero(); 4];
        let file = crate::compat::cpp_try!(string_address(&crate::compat::cpp_try!(
            Self::source_file(self, location)
        )));
        field_drafts[self.source_location_fields_.get()[0].must().ordinal.get() as usize] = file;
        let name = crate::compat::cpp_try!(string_address(&if let Some(function) = function {
            crate::compat::cpp_try!(super::pretty_function_h::PrettyFunctionName(
                function,
                self.graph_,
                true,
            ))
        } else {
            ByteString::new()
        }));
        field_drafts[self.source_location_fields_.get()[1].must().ordinal.get() as usize] = name;
        let coordinates = [
            crate::compat::cpp_try!(Self::source_line(self, location)),
            if let Some(positions) = self.positions_.get() {
                crate::compat::cpp_try!(positions.column_of(location))
            } else {
                0
            },
        ];
        for (i, coordinate) in coordinates.into_iter().enumerate() {
            let member = self.source_location_fields_.get()[i + 2].must();
            let ty = member.variable.get().must().r#type.get().must();
            let mut kind = IntegralKind::new(0, false, false, false);
            IntegralKindOf(ty, &mut kind);
            field_drafts[member.ordinal.get() as usize] =
                IntegerValue(Some(ty), ConvertIntegral(coordinate, kind));
        }
        let fields = crate::compat::cpp_try!(self.arena_.copy_erased_slice(&field_drafts));
        let mut value = ConstValueDraft::zero();
        value.kind = ValueKind::Class;
        value.set_type(pointer.element_type());
        value.set_published_elements(fields);
        let record = crate::compat::cpp_try!(self.arena_.alloc_erased(value));
        let mut place = ConstPlace::zero();
        place.root = RootKind::Temporary;
        place.set_entity(ConstEntityRef::Temp(record.as_ref()));
        Ok(PointerTo(&place, Some(pointer)))
    }

    pub(super) fn source_line(&self, location: u32) -> Result<u64, AnalyzerFailure> {
        Ok(if let Some(positions) = self.positions_.get() {
            crate::compat::cpp_try!(positions.line_of(location))
        } else {
            0
        })
    }

    pub(super) fn source_file(&self, location: u32) -> Result<ByteString, AnalyzerFailure> {
        Ok(if let Some(positions) = self.positions_.get() {
            crate::compat::cpp_try!(positions.file_of(location))
        } else {
            ByteString::new()
        })
    }

    #[inline(never)]
    pub(super) fn text_literal(
        &self,
        text: &ByteString,
    ) -> Result<Option<Node<'a, LiteralExpr>>, AnalyzerFailure> {
        let key = crate::compat::cpp_try!(self.identifiers_.intern_bytes(text.as_bytes()));
        let found = self.text_literal_index_.find(ptr::from_ref(key).cast());
        if found != super::pointer_map_h::PointerMap::kMissing {
            return Ok(Some(self.text_literals_.at(found as usize)));
        }
        let mut spelling = crate::compat::cpp_try!(ByteString::from_count(1, b'"'));
        for &c in text.as_bytes() {
            let byte = c;
            if c == b'"' || c == b'\\' {
                crate::compat::cpp_try!(spelling.push_back(b'\\'));
                crate::compat::cpp_try!(spelling.push_back(c));
            } else if byte < 0x20 || byte == 0x7f {
                let octal = [
                    b'\\',
                    b'0' + (byte >> 6),
                    b'0' + ((byte >> 3) & 7),
                    b'0' + (byte & 7),
                ];
                crate::compat::cpp_try!(spelling.append(&octal));
            } else {
                crate::compat::cpp_try!(spelling.push_back(c));
            }
        }
        crate::compat::cpp_try!(spelling.push_back(b'"'));
        let mut literal =
            crate::compat::cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<LiteralExpr>());
        literal
            .sub_mut(|l| &l.base_)
            .set(|e| &e.kind, ExprKind::Literal);
        let copied = crate::compat::cpp_try!(self.copy_label_bytes(spelling.as_bytes()));
        literal.set_spelling(|l| &l.spelling, copied.as_c_str().to_bytes());
        let literal = literal.publish_derived();
        if crate::compat::cpp_try!(
            self.typed(Some(literal.upcast()), self.graph_.global_node().must(),)
        )
        .is_none()
        {
            return Ok(None);
        }
        crate::compat::cpp_try!(
            self.text_literal_index_
                .set(ptr::from_ref(key).cast(), self.text_literals_.len() as u32)
        );
        crate::compat::cpp_try!(self.text_literals_.push(literal));
        Ok(Some(literal))
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn atomic_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        form: &AtomicForm,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        use super::integral_arithmetic_h::IsWideIntegral;
        use super::target_model_h::is_inline_atomic_size;

        let kind = form.kind;
        let roles = form.roles;
        let result_kind = form.result;
        let needed = roles.len() as u32;
        if if !form.trailing {
            expr.arguments.len() != needed
        } else {
            expr.arguments.len() < needed
        } {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to an atomic builtin"),
                false,
            ));
            return Ok(None);
        }
        let byte = kind == Intrinsic::AtomicTestAndSet || kind == Intrinsic::AtomicClear;
        let arithmetic_kind =
            kind >= Intrinsic::AtomicAddFetch && kind <= Intrinsic::AtomicFetchNand;
        let indirect_generic = kind == Intrinsic::AtomicLoad
            || kind == Intrinsic::AtomicStore
            || kind == Intrinsic::AtomicExchange
            || kind == Intrinsic::AtomicCompareExchange;
        let generic = indirect_generic || (form.any_object && !arithmetic_kind);

        let mut lowering_flags = 0;
        let loads = kind == Intrinsic::AtomicLoadN || kind == Intrinsic::AtomicLoad;
        let mut object: Option<&'a Type> = None;
        let mut size = 0;
        let mut alignment = 0;
        for i in 0..expr.arguments.len() {
            let argument = BuiltinArgument(expr, i);
            let Some(operand) = crate::compat::cpp_try!(self.typed_value(Some(argument), scope))
            else {
                return Ok(None);
            };
            if i >= needed {
                continue;
            }
            let role = roles[i as usize];
            if role == b'p' || role == b'r' {
                let mut pointer = operand.r#type.get().must().unqualified_type();
                if let Some(element) = pointer.array_element() {
                    pointer = crate::compat::cpp_try!(self.types_.pointer(element));
                }
                if pointer.kind != TypeKind::Pointer {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        argument.location,
                        Message::new(c"an atomic builtin's operand is no pointer"),
                        false,
                    ));
                    return Ok(None);
                }
                let destination = if role == b'p' {
                    !loads
                } else {
                    (kind == Intrinsic::AtomicLoad && i == 1)
                        || (kind == Intrinsic::AtomicExchange && i == 2)
                        || ((kind == Intrinsic::AtomicCompareExchange
                            || kind == Intrinsic::AtomicCompareExchangeN)
                            && i == 1)
                };
                if destination && pointer.pointee().must().cv & kConst != 0 {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        argument.location,
                        Message::new(c"an atomic builtin writing through a pointer to const"),
                        false,
                    ));
                    return Ok(None);
                }
                if role == b'p' && !byte {
                    if !crate::compat::cpp_try!(self.check_c11_atomic_operand(
                        form,
                        kind,
                        arithmetic_kind,
                        argument,
                        pointer
                    )) {
                        return Ok(None);
                    }
                    let obj = pointer.pointee().must().unqualified_type();
                    object = Some(obj);
                    let sized = crate::compat::cpp_try!(self.type_size(
                        obj,
                        &mut size,
                        &mut alignment,
                        expr.base_.location,
                    ));
                    let scalar_size = is_inline_atomic_size(size);
                    let wide_integer = size == 16 && IsWideIntegral(obj);
                    if !sized
                        || size == 0
                        || (!scalar_size && !generic && !wide_integer)
                        || (!generic
                            && !(IsIntegralOrUnscopedEnum(obj) || obj.kind == TypeKind::Pointer))
                    {
                        crate::compat::cpp_try!(Self::substitution_error(
                            self,
                            expr.base_.location,
                            Message::new(if generic {
                                c"a generic atomic builtin on an incomplete or unsupported object type"
                            } else {
                                c"an atomic builtin on an unsupported scalar type or width"
                            }),
                            false,
                        ));
                        return Ok(None);
                    }
                    let mut storage_size = size;
                    if generic
                        && !scalar_size
                        && size < 16
                        && pointer.pointee().must().cv & kAtomic != 0
                    {
                        self.type_size(
                            pointer.element_type().must(),
                            &mut storage_size,
                            &mut alignment,
                            expr.base_.location,
                        )?;
                    }
                    if !is_inline_atomic_size(storage_size) {
                        lowering_flags |= kAtomicRuntimeCall;
                    }
                    if storage_size != size
                        || (!indirect_generic
                            && !arithmetic_kind
                            && lowering_flags & kAtomicRuntimeCall != 0)
                    {
                        lowering_flags |= kAtomicBufferedCall;
                    }
                    if !self.atomics_enabled_.get()
                        && lowering_flags & kAtomicRuntimeCall != 0
                        && (form.implied == 0 || form.trailing)
                    {
                        Self::substitution_error(
                            self,
                            argument.location,
                            Message::new(
                                c"a generic atomic runtime call with atomics disabled by -mno-atomics",
                            ),
                            false,
                        )?;
                        return Ok(None);
                    }
                }
                let mut other = 0;
                let mut other_alignment = 0;
                if role == b'r'
                    && (form.any_object
                        || (kind == Intrinsic::AtomicCompareExchangeN
                            && lowering_flags & kAtomicRuntimeCall != 0))
                {
                    pointer = self.types_.pointer(object.must())?;
                } else if role == b'r'
                    && generic
                    && object.is_some()
                    && (!crate::compat::cpp_try!(self.type_size(
                        pointer.pointee().must().unqualified_type(),
                        &mut other,
                        &mut other_alignment,
                        argument.location,
                    )) || other != size)
                {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        argument.location,
                        Message::new(
                            c"a generic atomic builtin's operand of another size than the object",
                        ),
                        false,
                    ));
                    return Ok(None);
                }
                crate::compat::cpp_try!(self.convert_operand(argument, pointer));
                continue;
            }
            let mut ty = if role == b'b' {
                FundamentalType::Bool
            } else if role == b'o' {
                FundamentalType::Int
            } else {
                FundamentalType::Void
            };
            let arithmetic =
                kind >= Intrinsic::AtomicAddFetch && kind <= Intrinsic::AtomicFetchNand;
            if ty == FundamentalType::Void
                && let Some(obj) = object
                && arithmetic
                && obj.kind == TypeKind::Pointer
            {
                ty = FundamentalType::LongInt;
            }
            if ty != FundamentalType::Void {
                let ty = self.types_.fundamental_ref(ty).must();
                crate::compat::cpp_try!(self.convert_node(argument, ty, false, false));
            } else if let Some(obj) = object {
                crate::compat::cpp_try!(self.convert_node(argument, obj, false, false));
            }
        }
        if form.trailing && expr.arguments.len() > needed {
            // A __sync builtin names the variables it protects in further
            // arguments. They have no effect and are not evaluated.
            let mut operands = self
                .arena_
                .alloc_zeroed_draft_slice::<OptChild<Expr>>(needed as usize)?;
            for i in 0..needed {
                operands.set_child(i as usize, Some(BuiltinArgument(expr, i)));
            }
            self.arena_
                .set_ast_opt_child_list_cell(expr, |c| &c.arguments, operands.publish());
        }
        self.finish_atomic_builtin(
            expr,
            form,
            scope,
            object,
            lowering_flags,
            (kind, result_kind),
        )
    }

    fn finish_atomic_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        form: &AtomicForm,
        scope: ArenaNode<'a, Scope>,
        object: Option<&'a Type>,
        lowering_flags: u64,
        (kind, result_kind): (Intrinsic, u8),
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let result = if result_kind == b'T' {
            object
        } else if result_kind == b'B' {
            self.types_.fundamental_ref(FundamentalType::Bool)
        } else {
            self.types_.fundamental_ref(FundamentalType::Void)
        };
        if form.weak != 0xff {
            let mut operands =
                crate::compat::cpp_try!(self.arena_.alloc_zeroed_draft_slice::<OptChild<Expr>>(6));
            let mut weak = DraftVal::<'a, KeywordLiteralExpr>::zeroed();
            weak.sub_mut(|w| &w.base_)
                .set(|e| &e.kind, ExprKind::KeywordLiteral);
            weak.sub_mut(|w| &w.base_)
                .set(|e| &e.location, expr.base_.location);
            weak.set(
                |w| &w.keyword,
                if form.weak != 0 {
                    TokenKind::KW_TRUE
                } else {
                    TokenKind::KW_FALSE
                },
            );
            let weak = crate::compat::cpp_try!(self.arena_.as_discard_arena().alloc_draft(weak))
                .publish_derived();
            if crate::compat::cpp_try!(self.typed(Some(weak.upcast()), scope)).is_none() {
                return Ok(None);
            }
            operands.set_child(0, Some(BuiltinArgument(expr, 0)));
            operands.set_child(1, Some(BuiltinArgument(expr, 1)));
            operands.set_child(2, Some(BuiltinArgument(expr, 2)));
            operands.set_child(3, Some(weak.upcast()));
            operands.set_child(4, Some(BuiltinArgument(expr, 3)));
            operands.set_child(5, Some(BuiltinArgument(expr, 4)));
            self.arena_
                .set_ast_opt_child_list_cell(expr, |c| &c.arguments, operands.publish());
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            result,
            ValueCategory::PRValue,
        ));
        facts.or_flags(kIntrinsic);
        facts.set_value(kind.0 as u64 | (form.implied as u64) << 8 | lowering_flags);
        Ok(Some(facts.as_ref()))
    }

    fn check_c11_atomic_operand(
        &self,
        form: &AtomicForm,
        kind: Intrinsic,
        arithmetic_kind: bool,
        argument: Node<'a, Expr>,
        pointer: &'a Type,
    ) -> Result<bool, AnalyzerFailure> {
        if form.any_object && pointer.pointee().must().cv & kAtomic == 0 {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                argument.location,
                Message::new(c"a __c11_atomic builtin on an object of no atomic type",),
                false,
            ));
            return Ok(false);
        }
        let pointee = pointer
            .pointee()
            .must()
            .unqualified_type()
            .pointee()
            .map(Type::unqualified_type);
        if form.any_object
            && arithmetic_kind
            && let Some(ty) = pointee
            && (IsVoid(ty)
                || ty.kind == TypeKind::Function
                || (kind != Intrinsic::AtomicFetchAdd && kind != Intrinsic::AtomicFetchSub))
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                argument.location,
                Message::new(
                    c"__c11_atomic arithmetic on a pointer other than an object pointer's addition or subtraction",
                ),
                false,
            ));
            return Ok(false);
        }

        Ok(true)
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn builtin_invoke(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let call = expr.get();
        if call.arguments.is_empty() {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                call.base_.location,
                Message::new(c"__builtin_invoke without a callable operand"),
                false,
            ));
            return Ok(None);
        }
        let callable = BuiltinArgument(expr, 0);
        let Some(function) = crate::compat::cpp_try!(self.typed(Some(callable), scope)) else {
            return Ok(None);
        };
        if self.failed() {
            return Ok(None);
        }
        let ty = function.r#type.get().map(Type::unqualified_type);
        let Some(ty) = ty.filter(|ty| ty.kind == TypeKind::MemberPointer) else {
            let mut callee = crate::compat::cpp_try!(
                self.arena_
                    .as_discard_arena()
                    .alloc_derived_with_child::<ParenExpr, _>(|p| &p.inner, callable)
            );
            callee
                .sub_mut(|p| &p.base_)
                .set(|e| &e.kind, ExprKind::Paren);
            callee
                .sub_mut(|p| &p.base_)
                .set(|e| &e.location, callable.location);
            let callee = callee.publish_derived();
            self.arena_
                .set_ast_link_node(expr, |c| &c.callee, Some(callee.upcast()));
            let rest = &call.arguments.as_slice()[1..];
            self.arena_.set_ast_opt_child_list_cell(
                expr,
                |c| &c.arguments,
                ArenaSlice::from_slice(rest),
            );
            return self.invoke_call(expr, Some(callable), None, scope);
        };
        let data = ty.element_type().must().kind != TypeKind::Function;
        if call.arguments.len() < 2 || (data && call.arguments.len() != 2) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                call.base_.location,
                Message::new(if data {
                    c"__builtin_invoke of a pointer to data member needs one object"
                } else {
                    c"__builtin_invoke of a pointer to member function without an object"
                }),
                false,
            ));
            return Ok(None);
        }
        let object = BuiltinArgument(expr, 1);
        let Some(target) = crate::compat::cpp_try!(self.typed(Some(object), scope)) else {
            return Ok(None);
        };
        if self.failed() {
            return Ok(None);
        }
        let owner = ClassOfRef(ty.owner_type().must());
        let cls = ClassOfRef(target.r#type.get().must());
        let mut access_op = TokenKind::OP_DOTSTAR;
        let mut access_left = object;
        let needs_indirect = match (owner, cls) {
            (Some(owner), Some(cls)) => {
                !ptr::eq(cls, owner)
                    && !crate::compat::cpp_try!(
                        self.conversions().is_base_of(Some(owner), Some(cls))
                    )
            }
            _ => true,
        };
        if needs_indirect {
            if cls.is_none() {
                access_op = TokenKind::OP_ARROWSTAR;
            } else {
                let mut indirection = DraftVal::<'a, UnaryExpr>::zeroed();
                indirection
                    .sub_mut(|u| &u.base_)
                    .set(|e| &e.kind, ExprKind::Unary);
                indirection
                    .sub_mut(|u| &u.base_)
                    .set(|e| &e.location, object.location);
                indirection.set(|u| &u.op, TokenKind::OP_STAR);
                indirection.set_child(|u| &u.operand, Some(object));
                let indirection = crate::compat::cpp_try!(
                    self.arena_.as_discard_arena().alloc_draft(indirection)
                )
                .publish_derived();
                access_left = indirection.upcast();
            }
        }
        let mut access = DraftVal::<'a, BinaryExpr>::zeroed();
        access
            .sub_mut(|b| &b.base_)
            .set(|e| &e.kind, ExprKind::Binary);
        access
            .sub_mut(|b| &b.base_)
            .set(|e| &e.location, call.base_.location);
        access.set(|b| &b.op, access_op);
        access.set_child(|b| &b.left, Some(access_left));
        access.set_child(|b| &b.right, Some(callable));
        let access = crate::compat::cpp_try!(self.arena_.as_discard_arena().alloc_draft(access))
            .publish_derived();
        if data {
            let saved = [self.pretyped_.get()[0], self.pretyped_.get()[1]];
            self.pretyped_.set_at(0, Some(callable));
            self.pretyped_.set_at(1, Some(object));
            let access_facts = crate::compat::cpp_try!(self.typed(Some(access.upcast()), scope));
            self.pretyped_.set_at(0, saved[0]);
            self.pretyped_.set_at(1, saved[1]);
            let Some(facts) = access_facts else {
                return Ok(None);
            };
            if self.failed() {
                return Ok(None);
            }
            let mut callee = crate::compat::cpp_try!(
                self.arena_
                    .as_discard_arena()
                    .alloc_derived_with_child::<ParenExpr, _>(|p| &p.inner, callable)
            );
            callee
                .sub_mut(|p| &p.base_)
                .set(|e| &e.kind, ExprKind::Paren);
            callee
                .sub_mut(|p| &p.base_)
                .set(|e| &e.location, callable.location);
            let callee = callee.publish_derived();
            let mut operand =
                crate::compat::cpp_try!(self.arena_.alloc_zeroed_draft_slice::<OptChild<Expr>>(1));
            operand.set_child(0, Some(access.upcast()));
            self.arena_
                .set_ast_link_node(expr, |c| &c.callee, Some(callee.upcast()));
            self.arena_
                .set_ast_opt_child_list_cell(expr, |c| &c.arguments, operand.publish());
            return self
                .new_facts_node(expr.upcast(), facts.r#type.get(), facts.category())
                .map(|n| Some(n.as_ref()));
        }
        let mut callee = crate::compat::cpp_try!(
            self.arena_
                .as_discard_arena()
                .alloc_derived_with_child::<ParenExpr, _>(|p| &p.inner, access.upcast())
        );
        callee
            .sub_mut(|p| &p.base_)
            .set(|e| &e.kind, ExprKind::Paren);
        callee
            .sub_mut(|p| &p.base_)
            .set(|e| &e.location, callable.location);
        let callee = callee.publish_derived();
        self.arena_
            .set_ast_link_node(expr, |c| &c.callee, Some(callee.upcast()));
        let rest = &call.arguments.as_slice()[2..];
        self.arena_.set_ast_opt_child_list_cell(
            expr,
            |c| &c.arguments,
            ArenaSlice::from_slice(rest),
        );
        self.invoke_call(expr, Some(callable), Some(object), scope)
    }

    pub(super) fn invoke_call(
        &self,
        rewritten: Node<'a, CallExpr>,
        callable: Option<Node<'a, Expr>>,
        object: Option<Node<'a, Expr>>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let saved = [self.pretyped_.get()[0], self.pretyped_.get()[1]];
        self.pretyped_.set_at(0, callable);
        self.pretyped_.set_at(1, object);
        let facts = crate::compat::cpp_try!(self.call(rewritten, scope, None));
        self.pretyped_.set_at(0, saved[0]);
        self.pretyped_.set_at(1, saved[1]);
        Ok(facts)
    }

    #[inline(never)]
    pub(super) fn builtin_operation(
        &self,
        expr: Node<'a, CallExpr>,
        builtin: &'a FunctionEntity,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        use super::gnu_builtins_h::{
            kGnuAtomicOperations, kGnuC11Operations, kGnuSyncCompareSwap, kGnuSyncOperations,
        };

        let variant = builtin.builtin_variant.get();
        match builtin.gnu_builtin.get() {
            GnuBuiltin::ConstantP => {
                let facts = crate::compat::cpp_try!(self.constant_p_call(expr, scope));
                if let Some(facts) = facts {
                    self.arena_.own_ref(facts).set_link_graph(
                        |f| &f.entity,
                        Some(self.arena_.graph_of(builtin).upcast()),
                    );
                }
                Ok(facts)
            }
            GnuBuiltin::ObjectSize => self.object_size_call(expr, scope),
            GnuBuiltin::Invoke => self.builtin_invoke(expr, scope),
            GnuBuiltin::TypeGenericMath => self.dispatch_tgmath(expr, scope),
            GnuBuiltin::ClassifyType => self.classify_type_call(expr, scope),
            GnuBuiltin::FloatClassify | GnuBuiltin::FloatCompare | GnuBuiltin::FloatConstant => {
                self.floating_builtin(expr, builtin, scope)
            }
            GnuBuiltin::Overflow => self.overflow_builtin(expr, variant, scope),
            GnuBuiltin::TypedOverflow => self.typed_overflow_builtin(expr, variant, scope),
            GnuBuiltin::VectorLanes => self.vector_lane_builtin(expr, variant, scope),
            GnuBuiltin::VectorShiftBytes => self.vector_shift_builtin(expr, variant, scope),
            GnuBuiltin::VectorShuffle => self.vector_shuffle_builtin(expr, variant, scope),
            GnuBuiltin::VectorTernary => self.vector_ternary_builtin(expr, scope),
            GnuBuiltin::VectorBinaryImmediate => {
                self.vector_binary_immediate_builtin(expr, variant, scope)
            }
            GnuBuiltin::VectorLanewise | GnuBuiltin::VectorImmediate => {
                self.vector_lanewise_builtin(expr, builtin, scope)
            }
            GnuBuiltin::VectorElementwise => self.vector_elementwise_builtin(expr, variant, scope),
            GnuBuiltin::OperatorNew | GnuBuiltin::OperatorDelete => self.allocation_builtin(
                expr,
                builtin.gnu_builtin.get() == GnuBuiltin::OperatorNew,
                scope,
            ),
            GnuBuiltin::SourceLocation => self.source_location_builtin(expr, variant),
            GnuBuiltin::CoroDestroy
            | GnuBuiltin::CoroDone
            | GnuBuiltin::CoroNoop
            | GnuBuiltin::CoroPromise
            | GnuBuiltin::CoroResume => self.coroutine_handle_builtin(expr, builtin, scope),
            GnuBuiltin::Atomic => {
                let operation = &kGnuAtomicOperations[variant as usize];
                if matches!(operation.result as u8, b'C' | b'L') {
                    return self.atomic_lock_free(
                        expr,
                        operation.result as u8 == b'C',
                        true,
                        scope,
                    );
                }
                let kind = Intrinsic(Intrinsic::AtomicLoadN.0.wrapping_add(variant));
                self.atomic_builtin(
                    expr,
                    &AtomicForm {
                        kind,
                        roles: operation.roles.as_c_str().to_bytes(),
                        result: operation.result as u8,
                        implied: 0,
                        weak: 0xff,
                        trailing: false,
                        any_object: false,
                    },
                    scope,
                )
            }
            GnuBuiltin::Sync => {
                let operation = &kGnuSyncOperations[variant as usize];
                let kind = if operation.atomic == kGnuSyncCompareSwap {
                    if operation.result as u8 == b'B' {
                        Intrinsic::SyncBoolCompareSwap
                    } else {
                        Intrinsic::SyncValCompareSwap
                    }
                } else {
                    Intrinsic(Intrinsic::AtomicLoadN.0.wrapping_add(operation.atomic))
                };
                self.atomic_builtin(
                    expr,
                    &AtomicForm {
                        kind,
                        roles: operation.roles.as_c_str().to_bytes(),
                        result: operation.result as u8,
                        implied: operation.order.wrapping_add(1),
                        weak: 0xff,
                        trailing: true,
                        any_object: false,
                    },
                    scope,
                )
            }
            GnuBuiltin::C11Atomic => {
                let operation = &kGnuC11Operations[variant as usize];
                if operation.result as u8 == b'L' {
                    return self.atomic_lock_free(expr, false, false, scope);
                }
                let kind = Intrinsic(Intrinsic::AtomicLoadN.0.wrapping_add(operation.atomic));
                self.atomic_builtin(
                    expr,
                    &AtomicForm {
                        kind,
                        roles: operation.roles.as_c_str().to_bytes(),
                        result: operation.result as u8,
                        implied: operation.implied,
                        weak: operation.weak,
                        trailing: false,
                        any_object: true,
                    },
                    scope,
                )
            }
            _ => self.gnu_intrinsic(expr, builtin.gnu_builtin.get(), variant, scope),
        }
    }

    fn coroutine_handle_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        builtin: &'a FunctionEntity,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        use crate::compat::cpp_try;

        let op = builtin.gnu_builtin.get();
        let noop = op == GnuBuiltin::CoroNoop;
        let promise = op == GnuBuiltin::CoroPromise;
        let arguments = expr.get().arguments.as_slice();
        if arguments.len()
            != if noop {
                0
            } else if promise {
                3
            } else {
                1
            }
        {
            cpp_try!(Self::substitution_error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a coroutine builtin"),
                false,
            ));
            return Ok(None);
        }
        let void_type = self.types_.fundamental_ref(FundamentalType::Void).must();
        let pointer = cpp_try!(self.types_.pointer(void_type));
        if !noop {
            let frame = arguments[0].get().must();
            if cpp_try!(self.typed_value(Some(frame), scope)).is_none() {
                return Ok(None);
            }
            cpp_try!(self.convert_node(frame, pointer, false, false));
            if self.failed() {
                return Ok(None);
            }
        }
        let mut extra = 0;
        if promise {
            let mut alignment = Constant::zero();
            let mut from_promise = Constant::zero();
            let mut high = 0;
            let alignment_arg = arguments[1].get().must();
            if !cpp_try!(self.integral_constant_wide(
                Some(alignment_arg),
                Some(scope),
                &mut alignment,
                &mut high,
            )) || high != 0
                || alignment.bits == 0
                || alignment.bits > i32::MAX as u64
                || alignment.bits & (alignment.bits - 1) != 0
            {
                cpp_try!(Self::substitution_error(
                    self,
                    alignment_arg.location,
                    Message::new(c"coroutine promise alignment must be a constant power of two"),
                    false,
                ));
                return Ok(None);
            }
            let direction_arg = arguments[2].get().must();
            if !cpp_try!(self.integral_constant_wide(
                Some(direction_arg),
                Some(scope),
                &mut from_promise,
                &mut high,
            )) {
                cpp_try!(Self::substitution_error(
                    self,
                    direction_arg.location,
                    Message::new(c"coroutine promise direction must be constant"),
                    false,
                ));
                return Ok(None);
            }
            let entries = 2 * u64::from(
                super::target_model_h::data_layout(self.types_.target()).pointer_bytes,
            );
            let offset = entries.max(alignment.bits);
            extra = (offset << 1) | u64::from(from_promise.bits != 0 || high != 0);
        }
        let done = op == GnuBuiltin::CoroDone;
        let result = if noop || promise {
            pointer
        } else if done {
            self.types_.fundamental_ref(FundamentalType::Bool).must()
        } else {
            void_type
        };
        let facts =
            cpp_try!(self.new_facts_node(expr.upcast(), Some(result), ValueCategory::PRValue,));
        facts.or_flags(kIntrinsic);
        facts.set_link_graph(|f| &f.entity, Some(self.arena_.graph_of(builtin).upcast()));
        let kind = if noop {
            Intrinsic::CoroNoop
        } else if promise {
            Intrinsic::CoroPromise
        } else if done {
            Intrinsic::CoroDone
        } else if op == GnuBuiltin::CoroDestroy {
            Intrinsic::CoroDestroy
        } else {
            Intrinsic::CoroResume
        };
        facts.set_value(u64::from(kind.0) | (extra << 8));
        if !noop && !promise && !done {
            self.potentially_throwing_
                .set(self.potentially_throwing_.get().wrapping_add(1));
        }
        Ok(Some(facts.as_ref()))
    }
}

impl<'arena> Analyzer<'arena> {
    fn dispatch_tgmath(
        &self,
        expr: Node<'arena, CallExpr>,
        scope: ArenaNode<'arena, Scope>,
    ) -> Result<Option<&'arena ExprFacts>, AnalyzerFailure> {
        let call = TgmathCall {
            analyzer: self,
            expr,
            scope: Some(scope),
        };
        super::type_generic_math_cpp::type_generic_math(&call, |pick| call.invoke(pick))
    }
}

/// The stationary call and scope lent by the original builtin operation.
/// Callers can only observe this call's children and ask the original
/// analyzer to type them. A published fact or type lives with that graph;
/// no borrowed or raw array is kept across a subsequent phase demand.
pub(super) struct TgmathCall<'call, 'arena> {
    analyzer: &'call Analyzer<'arena>,
    expr: Node<'arena, CallExpr>,
    scope: Option<ArenaNode<'arena, Scope>>,
}

type MathTyped<'arena> = (Node<'arena, Expr>, Option<&'arena ExprFacts>);

impl<'call, 'arena> TgmathCall<'call, 'arena> {
    pub(super) fn argument_count(&self) -> u32 {
        self.expr.arguments.len()
    }

    pub(super) fn argument(&self, index: u32) -> Node<'arena, Expr> {
        self.expr.get().arguments.get(index).must().get().must()
    }

    pub(super) fn location(&self) -> u32 {
        self.expr.base_.location
    }

    pub(super) fn error(&self, at: u32, message: &'static CStr) -> AnalyzerFailure {
        Analyzer::error(self.analyzer, at, Message::new(message))
    }

    pub(super) fn type_candidate(&self, index: u32) -> Result<MathTyped<'arena>, AnalyzerFailure> {
        let expression = self.argument(index);
        let analyzer = self.analyzer;
        analyzer
            .unevaluated_
            .set(analyzer.unevaluated_.get().wrapping_add(1));
        let facts = analyzer.typed_value(Some(expression), self.scope.must())?;
        analyzer
            .unevaluated_
            .set(analyzer.unevaluated_.get().wrapping_sub(1));
        Ok((expression, facts))
    }

    pub(super) fn type_argument(&self, index: u32) -> Result<MathTyped<'arena>, AnalyzerFailure> {
        let expression = self.argument(index);
        Ok((
            expression,
            self.analyzer.typed(Some(expression), self.scope.must())?,
        ))
    }

    pub(super) fn fundamental(&self, kind: FundamentalType) -> &'arena Type {
        self.analyzer.types_.fundamental_ref(kind).must()
    }

    fn invoke(
        &self,
        selection: super::type_generic_math_cpp::TgmathSelection,
    ) -> Result<Option<&'arena ExprFacts>, AnalyzerFailure> {
        let (selected, candidates) = selection.indices();
        let chosen = self.argument(selected - 1);
        self.analyzer
            .arena_
            .set_ast_link_node(self.expr, |c| &c.callee, Some(chosen));
        let tail = &self.expr.get().arguments.as_slice()[candidates as usize..];
        self.analyzer.arena_.set_ast_opt_child_list_cell(
            self.expr,
            |c| &c.arguments,
            ArenaSlice::from_slice(tail),
        );
        self.analyzer.expression_scope_.set(self.scope);
        let callee = Analyzer::facts_of_ref(self.expr.get().callee.get().must()).must();
        let result = self.analyzer.indirect_call(self.expr, callee)?;
        let mut named = self.expr.get().callee.node().must();
        while let Some(paren) = named.downcast::<ParenExpr>() {
            named = paren.get().inner.get();
        }
        if let Some(facts) = result
            && named.kind == ExprKind::Id
            && callee.r#type.get().must().kind == TypeKind::Function
            && let Some(function) = callee.entity.get_as::<FunctionEntity>()
        {
            // The callee's own entity link: the same FunctionEntity address
            // `function` was read from, with the link's whole-record provenance.
            self.analyzer.arena_.own_ref(facts).copy_link_from(
                |f| &f.entity,
                callee,
                |c| &c.entity,
            );
            facts.or_flags(super::expression_facts_h::kDirectCall);
            self.analyzer.odr_use_ref(function, true, None)?;
        }
        Ok(result)
    }
}

#[path = "analyzer_builtins/intrinsics.rs"]
mod intrinsics;
#[path = "analyzer_builtins/vectors.rs"]
mod vectors;
