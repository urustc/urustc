//! Translation of dev/src/lower/c_compound_literals.cpp.
#![forbid(unsafe_code)]
use super::ast_expressions_h::{BracedInitList, Expr, FunctionalCastExpr};
use super::conversions_h::ClassOf;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{AddressPath, AddressPathRoot, FunctionLowering, Place};
use super::ir_symbol_model_h::{GSM_READONLY, GSM_THREAD_LOCAL, GlobalStorageMode};
use super::lowir_instruction_h::{SlotId, SymbolId, Value};
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::{LoweringError, ProgramLowering, StaticData, UnitLowering};
use super::semantic_types_h::{Type, TypeKind, kAtomic, kVolatile};
use super::symbol_lowering_cpp::SymbolFailure;
use crate::compat::node::{Must as _, Node};

pub(super) enum CompoundInitialization<'u> {
    ConstantCopy,
    Array,
    Record(AddressPath),
    Vector,
    Scalar(Option<Node<'u, Expr>>),
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn lower_local_compound(
        &self,
        expr: Node<'u, FunctionalCastExpr>,
        runtime_bounds: impl FnOnce() -> Result<(), EmissionFailure>,
        static_symbol: impl FnOnce() -> Result<SymbolId, SymbolFailure>,
        allocate_and_cache_slot: impl FnOnce(&'u Type) -> Result<SlotId, EmissionFailure>,
        initialize: impl FnOnce(
            CompoundInitialization<'u>,
            &'u Type,
            &Place,
            Option<Node<'u, BracedInitList>>,
            u32,
        ) -> Result<(), EmissionFailure>,
    ) -> Result<Place, EmissionFailure> {
        if expr.base_.facts.get().must().flags() & super::expression_facts_h::kRuntimeTypeEvaluation
            != 0
        {
            runtime_bounds()?;
        }
        let mut object: Place = crate::compat::zeroed::zeroed();
        let ty = expr.get().base_.facts.get().must().r#type.get().must();
        object.is_volatile = ty.cv & kVolatile != 0;
        object.is_atomic = ty.cv & kAtomic != 0;
        if expr.compound_static.get() || expr.compound_has(FunctionalCastExpr::ThreadLocal) {
            object.storage = Value::symbol(crate::compat::cpp_try!(static_symbol()));
            return Ok(object);
        }
        let mut slot = self.compound_slots_.find(expr.as_ptr().cast());
        if slot == PointerMap::kMissing {
            slot = crate::compat::cpp_try!(allocate_and_cache_slot(ty));
        }
        object.storage = Value::slot(slot);
        let braced = expr.get().braced.get();
        let location = expr.base_.location;
        let plan = if expr.compound_has(FunctionalCastExpr::Constexpr) {
            CompoundInitialization::ConstantCopy
        } else if ty.kind == TypeKind::Array {
            CompoundInitialization::Array
        } else if !ClassOf(ty).is_null() {
            CompoundInitialization::Record(AddressPath {
                root: AddressPathRoot::Storage,
                base: object.storage,
                first_step: self.path_steps_.len(),
            })
        } else if super::aggregates_h::LaneList(ty, braced) {
            CompoundInitialization::Vector
        } else {
            let list = braced.must();
            let first = list
                .get()
                .elements
                .as_slice()
                .first()
                .and_then(|slot| slot.get());
            CompoundInitialization::Scalar(first)
        };
        initialize(plan, ty, &object, braced, location)?;
        Ok(object)
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn lower_static_compound(
        &self,
        expr: Node<'u, FunctionalCastExpr>,
        read_element: impl FnOnce(
            &'u Type,
            Option<Node<'u, Expr>>,
            &mut StaticData,
        ) -> Result<Option<&'u Type>, SymbolFailure>,
        alignment: impl FnOnce(&'u Type, u32) -> Result<u64, SymbolFailure>,
        publish_and_cache: impl FnOnce(&'u Type, &StaticData) -> Result<SymbolId, SymbolFailure>,
        readonly: impl FnOnce(&'u Type) -> Result<bool, SymbolFailure>,
        set_storage: impl FnOnce(SymbolId, GlobalStorageMode),
    ) -> Result<SymbolId, SymbolFailure> {
        let found = self.compound_globals_.find(expr.as_ptr().cast());
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let ty = expr.get().base_.facts.get().must().r#type.get().must();
        let mut data = StaticData::default();
        let Some(ty) = crate::compat::cpp_try!(read_element(
            ty,
            expr.get().braced.get().map(Node::upcast),
            &mut data
        )) else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                expr.base_.location,
                c"a C compound literal requires a constant initializer",
            ))
            .into());
        };
        if ty.zero_length_array() {
            ProgramLowering::append_zero(alignment(ty, expr.base_.location)?, &mut data)?;
        }
        let symbol = publish_and_cache(ty, &data)?;
        if expr.compound_has(FunctionalCastExpr::ThreadLocal) {
            set_storage(symbol, GSM_THREAD_LOCAL);
        } else if expr.compound_storage != 0 && readonly(ty)? {
            set_storage(symbol, GSM_READONLY);
        }
        Ok(symbol)
    }
}
