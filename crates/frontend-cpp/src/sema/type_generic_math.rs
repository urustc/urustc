//! Translation of dev/src/sema/type_generic_math.cpp.
#![forbid(unsafe_code)]

use super::analyzer_builtins_cpp::TgmathCall;
use super::analyzer_h::AnalyzerFailure;
use super::conversions_h::{IsComplex, IsFloating, IsIntegralOrUnscopedEnum};
use super::expression_facts_h::ExprFacts;
use super::fundamental_type_h::{
    FloatingRank, FloatingRepresentationForTarget, FundamentalType, kFundamentalTypeCount,
};
use super::interchange_float_h::{
    InterchangeFormat, kBFloat16, kBinary16, kBinary128, kExtended80,
};
use super::semantic_types_h::{Type, TypeKind};
use super::small_list_h::SmallList;
use crate::compat::node::Must as _;
use crate::compat::{CppDefault, cpp_try};
use std::{mem::MaybeUninit, ptr};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Variation {
    Fixed,
    Real,
    Complex,
}

impl CppDefault for Variation {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

type MathColumns = SmallList<Variation, 4>;
type MathSignatures<'call> = SmallList<Signature<'call>, 16>;

/// Only initialized list rows hold a function type. Keep the pointer-sized
/// slot and the original indeterminate inline capacity.
#[derive(Clone, Copy)]
#[repr(transparent)]
struct Signature<'call>(&'call Type);

impl CppDefault for Signature<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(std::mem::size_of::<Signature<'_>>() == std::mem::size_of::<*const Type>());

fn Component(ty: &Type) -> &Type {
    if IsComplex(ty) {
        ty.unqualified_type()
            .element_type()
            .must()
            .unqualified_type()
    } else {
        ty.unqualified_type()
    }
}

fn FloatKind(component: &Type) -> FundamentalType {
    if component.fundamental == FundamentalType::GnuFloat128 {
        FundamentalType::Float128
    } else {
        component.fundamental
    }
}

fn VariantKey(component: &Type, complex: bool) -> usize {
    (u32::from(FloatKind(component).0) + if complex { kFundamentalTypeCount } else { 0 }) as usize
}

fn SameMathType(first: &Type, second: &Type) -> bool {
    if ptr::eq(first, second) {
        return true;
    }
    let a = Component(first);
    let b = Component(second);
    IsComplex(first) == IsComplex(second)
        && IsFloating(a)
        && IsFloating(b)
        && FloatKind(a) == FloatKind(b)
}

fn MathSignature(facts: &ExprFacts) -> Option<&Type> {
    let mut ty = facts.r#type.get().must().unqualified_type();
    if ty.kind == TypeKind::Pointer {
        ty = ty.element_type().must();
    }
    if ty.kind == TypeKind::Function
        && !ty.c_unprototyped()
        && !ty.variadic
        && ty.param_count() != 0
    {
        Some(ty.canonical_type())
    } else {
        None
    }
}

fn SignatureType(signature: &Type, column: usize) -> &Type {
    let ty = if column == 0 {
        signature.element_type().must()
    } else {
        signature.param_list()[column - 1]
    };
    ty.unqualified_type()
}

fn ClassifyColumns(first: &Type, signature: &Type, columns: &mut [Variation]) -> bool {
    for (i, column) in columns.iter_mut().enumerate() {
        let a = SignatureType(first, i);
        let b = SignatureType(signature, i);
        if SameMathType(a, b) {
            continue;
        }
        if !IsFloating(Component(a)) || !IsFloating(Component(b)) {
            return false;
        }
        if IsComplex(a) || IsComplex(b) {
            *column = Variation::Complex;
        } else if *column == Variation::Fixed {
            *column = Variation::Real;
        }
    }
    true
}

fn GenericParameter(columns: &[Variation]) -> usize {
    let (&result, parameters) = columns.split_first().must();
    let mut domain = result;
    let mut parameter = 0;
    for (i, &column) in parameters.iter().enumerate() {
        if column > domain || (parameter == 0 && column == domain && domain != Variation::Fixed) {
            parameter = i + 1;
            domain = column;
        }
    }
    parameter
}

fn MatchesVariant(signature: &Type, variant: &Type, columns: &[Variation]) -> bool {
    for (i, &column) in columns.iter().enumerate() {
        if column == Variation::Fixed {
            continue;
        }
        let expected = if column == Variation::Real {
            Component(variant)
        } else {
            variant
        };
        if !SameMathType(expected, SignatureType(signature, i)) {
            return false;
        }
    }
    true
}

fn MathSubrank(kind: FundamentalType) -> u32 {
    match kind {
        FundamentalType::Float16
        | FundamentalType::Float32
        | FundamentalType::Float64
        | FundamentalType::Float128 => 4,
        FundamentalType::LongDouble => 3,
        FundamentalType::Double => 2,
        FundamentalType::Float | FundamentalType::Float64x => 1,
        _ => 0,
    }
}

fn MathRank(component: &Type) -> u32 {
    {
        let kind = FloatKind(component);
        FloatingRank(FloatingRepresentationForTarget(
            kind,
            component.layout_flags.target(),
        )) * 5
            + MathSubrank(kind)
    }
}

fn Format(component: &Type) -> InterchangeFormat {
    match FloatingRepresentationForTarget(component.fundamental, component.layout_flags.target()) {
        FundamentalType::BFloat16 => kBFloat16,
        FundamentalType::Float16 => kBinary16,
        FundamentalType::Float => InterchangeFormat {
            precision: 24,
            max_exponent: 127,
        },
        FundamentalType::Double => InterchangeFormat {
            precision: 53,
            max_exponent: 1023,
        },
        FundamentalType::LongDouble => kExtended80,
        _ => kBinary128,
    }
}

fn HoldsFormat(ty: &Type, complex: bool, source: InterchangeFormat) -> bool {
    if IsComplex(ty) != complex {
        return false;
    }
    let destination = Format(Component(ty));
    destination.precision >= source.precision && destination.max_exponent >= source.max_exponent
}

struct GenericArguments<'call> {
    component: Option<&'call Type>,
    rank: u32,
    complex: bool,
    integral: bool,
    extended: bool,
}

impl<'call> GenericArguments<'call> {
    fn new(all_complex: bool) -> Self {
        Self {
            component: None,
            rank: 0,
            complex: all_complex,
            integral: false,
            extended: false,
        }
    }

    fn add_float(&mut self, real: &'call Type) {
        let kind = real.fundamental;
        self.extended |= kind == FundamentalType::Float32x || kind == FundamentalType::Float64x;
        let candidate = MathRank(real);
        if candidate > self.rank {
            self.component = Some(real);
            self.rank = candidate;
        }
    }
}

/// The indices are available only after validation of every source variant
/// and operand. No caller can create this selection from arbitrary indices.
pub(super) struct TgmathSelection {
    selected: u32,
    candidates: u32,
}

impl TgmathSelection {
    pub(super) fn indices(self) -> (u32, u32) {
        (self.selected, self.candidates)
    }
}

/// Select the original variant, then emit while the local signature and
/// column storage still live, retaining the source's destruction order.
#[inline(never)]
pub(super) fn type_generic_math<R: Default>(
    call: &TgmathCall<'_, '_>,
    invoke: impl FnOnce(TgmathSelection) -> Result<R, AnalyzerFailure>,
) -> Result<R, AnalyzerFailure> {
    if call.argument_count() < 3 {
        return Err(call.error(
            call.location(),
            c"__builtin_tgmath requires at least two functions and an argument",
        ));
    }
    let mut signatures = MathSignatures::new();
    let mut columns = MathColumns::new();
    let mut candidates = 1;
    let mut i = 0;
    while i < candidates {
        let (candidate, Some(facts)) = cpp_try!(call.type_candidate(i)) else {
            return Ok(R::default());
        };
        let Some(signature) = MathSignature(facts) else {
            return Err(call.error(
                candidate.location,
                c"type-generic candidate requires a nonvariadic function prototype with parameters",
            ));
        };
        if i == 0 {
            if signature.param_count() > call.argument_count() - 2 {
                return Err(call.error(call.location(), c"__builtin_tgmath requires at least two functions followed by all call arguments"));
            }
            candidates = call.argument_count() - signature.param_count();
            cpp_try!(columns.try_resize(signature.param_count() as usize + 1, Variation::Fixed,));
        } else if signature.param_count() != signatures[0].0.param_count() {
            return Err(call.error(
                candidate.location,
                c"type-generic candidates have different parameter counts",
            ));
        } else if !ClassifyColumns(signatures[0].0, signature, columns.as_mut_slice()) {
            return Err(call.error(
                candidate.location,
                c"a varying type in a type-generic signature must be floating-point",
            ));
        }
        cpp_try!(signatures.push(Signature(signature)));
        i += 1;
    }
    let parameter = GenericParameter(columns.as_slice());
    if parameter == 0 {
        return Err(call.error(
            call.location(),
            c"type-generic candidates lack a varying parameter of the required domain",
        ));
    }

    let mut by_type = [0; 2 * kFundamentalTypeCount as usize];
    let mut all_complex = true;
    for i in 0..candidates {
        let signature = signatures[i as usize].0;
        let variant = SignatureType(signature, parameter);
        if !MatchesVariant(signature, variant, columns.as_slice()) {
            return Err(call.error(
                call.argument(i).location,
                c"type-generic candidate has inconsistent varying types",
            ));
        }
        let complex = IsComplex(variant);
        let index = &mut by_type[VariantKey(Component(variant), complex)];
        if *index != 0 {
            return Err(call.error(
                call.argument(i).location,
                c"duplicate type-generic candidate type",
            ));
        }
        *index = i + 1;
        all_complex &= complex;
    }
    let mut actual = GenericArguments::new(all_complex);
    for i in 1..columns.len() {
        let (argument, Some(facts)) = cpp_try!(call.type_argument(candidates + i as u32 - 1))
        else {
            return Ok(R::default());
        };
        if columns[i] == Variation::Fixed {
            continue;
        }
        let component = Component(facts.r#type.get().must());
        actual.complex |= IsComplex(facts.r#type.get().must());
        if IsFloating(component) {
            actual.add_float(component);
        } else if IsIntegralOrUnscopedEnum(component) {
            actual.integral = true;
        } else {
            return Err(call.error(
                argument.location,
                c"type-generic argument requires an arithmetic type",
            ));
        }
    }
    if actual.integral {
        actual.add_float(call.fundamental(if actual.extended {
            FundamentalType::Float32x
        } else {
            FundamentalType::Double
        }));
    }
    let component = actual.component.must();
    let mut selected = by_type[VariantKey(component, actual.complex)];
    if selected == 0
        && columns[0] == Variation::Fixed
        && IsFloating(SignatureType(signatures[0].0, 0))
    {
        let source = Format(component);
        let mut i = 0;
        while i < candidates && selected == 0 {
            let signature = signatures[i as usize].0;
            if HoldsFormat(SignatureType(signature, parameter), actual.complex, source) {
                selected = i + 1;
            }
            i += 1;
        }
    }
    if selected == 0 {
        return Err(call.error(
            call.location(),
            c"no matching function for type-generic call",
        ));
    }

    invoke(TgmathSelection {
        selected,
        candidates,
    })
}
