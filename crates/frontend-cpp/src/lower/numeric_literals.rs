//! Translation of dev/src/lower/numeric_literals.cpp.
#![forbid(unsafe_code)]

use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, RValue};
use super::lowir_instruction_h::Literal;
use super::lowir_types_h::Type as IrType;
use super::number_literal_h::ScanFloatingValueForTarget;
use super::program_lowering_h::{LoweringError, SoftFloat, SoftFloatOf};
use super::semantic_types_h::Type;
use super::symbol_lowering_cpp::SymbolFailure;
use crate::compat::{byte_string::ByteString, node::Must as _};

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(super) fn floating_encoding(
        &self,
        ty: &'u Type,
        bits: Literal,
        resolve_storage: impl FnOnce(&'u Type) -> Result<IrType, SymbolFailure>,
    ) -> Result<RValue, EmissionFailure> {
        let soft = SoftFloatOf(ty);
        if soft != SoftFloat::None {
            return self.soft_constant(soft, bits.low, bits.high);
        }
        let storage = crate::compat::cpp_try!(resolve_storage(ty));
        Ok(crate::compat::cpp_try!(self.floating(storage, &bits)))
    }

    pub(super) fn source_floating_literal(
        &self,
        ty: &'u Type,
        text: &[u8],
        location: u32,
        allow_overflow: bool,
        resolve_storage: impl FnOnce(&'u Type) -> Result<IrType, SymbolFailure>,
    ) -> Result<RValue, EmissionFailure> {
        let mut bytes = [0u8; 16];
        let mut scratch = ByteString::new();
        if !crate::compat::cpp_try!(
            ScanFloatingValueForTarget(
                text,
                text.len() as u32,
                ty.unqualified_type().fundamental,
                &mut scratch,
                &mut bytes,
                ty.layout_flags.target(),
            )
            .map_err(SymbolFailure::from)
        ) && !allow_overflow
        {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a floating literal outside its type's range",
            ))
            .into());
        }
        let bits = Literal {
            low: u64::from_ne_bytes(bytes[..8].try_into().must()),
            high: u64::from_ne_bytes(bytes[8..].try_into().must()),
        };
        self.floating_encoding(ty, bits, resolve_storage)
    }
}
