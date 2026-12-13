//! Source-order translation of dev/src/lower/global_lowering.cpp.
#![forbid(unsafe_code)]

use super::abi_mangle_h::ABI_TARGET_GUARD_VARIABLE;
use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::ast_expressions_h::{
    BracedInitList, Expr, ExprKind, FloatingLiteralExpr, FunctionalCastExpr, LiteralExpr,
};
use super::ast_types_h::{Initializer, InitializerKind};
use super::constant_lowering_cpp::{
    IntegralLiteral, PreserveStaticOffsets, zero_data_item, zero_global,
};
use super::constant_values_h::{ConstValue, RootKind, ValueKind as SemanticValueKind};
use super::conversions_h::{ClassOfRef, IsArithmetic, IsFloating};
use super::entity_records_h::{ClassEntity, ConstantState, Entity, VariableEntity};
use super::expression_facts_h::{
    ValueConversion, kFlexibleElements, kLiteralCallRaw, kUserLiteral,
};
#[cfg(target_os = "wasi")]
use super::extended_float_h::{
    CalculateExtended80, CalculateIeeeFloat, IeeeFloat as FloatingArithmeticScalar,
};
use super::function_lowering_h::{FunctionLowering, FunctionLoweringScope, FunctionLoweringState};
use super::function_records_h::{FunctionEntity, SubobjectInit};
use super::identifier_table_h::Identifier;
use super::integral_arithmetic_h::{ConvertIntegral, IntegralKind, IntegralKindOf};
use super::ir_symbol_model_h::{GSM_READONLY, GSM_THREAD_LOCAL, SBM_INTERNAL, SBM_WEAK};
use super::lowir_builder_cpp::integer_literal;
use super::lowir_instruction_h::{Constant, Literal, SymbolId, kNoId};
use super::lowir_literals_h::float_literal;
use super::lowir_program_h::{DataItem, Global, SymbolKind};
use super::lowir_types_h::{DataItemKind, GlobalInit, Type, TypeKind, ValueKind, data_alignment};
use super::number_literal_h::ScanFloatingValueForTarget;
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::{
    ConstantImage, EntryVariant, Finalizer, LoweringError, ProgramLowering, RefVec, SoftFloat,
    SoftFloatOf, StaticData, StaticOutcome, StaticPlacement, StaticValue, StaticValueKind,
    StringObject, UnitLowering,
};
use super::semantic_graph_h::ScopeKind;
use super::semantic_types_h::{Type as SemanticType, TypeKind as SemanticKind, kConst, kVolatile};
use super::soft_float_lowering_cpp::{
    IntegralStaticFloating, SoftStaticArithmetic, SoftStaticConverted, SoftStaticValue,
};
use super::string_literals_h::{ReadStringCodeUnits, StringCodeUnits};
use super::symbol_lowering_cpp::SymbolFailure;
use super::token_kind_h::TokenKind;
use super::vtable_records_h::VirtualBaseCount;
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::derived::GraphRef;
use crate::compat::long_double::LongDouble;
use crate::compat::node::{Must as _, Node, RefNode};
#[cfg(not(target_os = "wasi"))]
use crate::compat::scalar_float::FrozenScalar as FloatingArithmeticScalar;
use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    decimal, vector,
};
use std::ptr;

pub(super) fn IntegerConstant(bits: u64) -> Constant {
    Constant {
        kind: ValueKind::Integer,
        float_kind: TypeKind::Void,
        bits: integer_literal(bits as i64),
    }
}

struct RestoreUnits<'a>(&'a RefVec<u64>, Vec<u64>);

impl Drop for RestoreUnits<'_> {
    fn drop(&mut self) {
        self.0.swap(&mut self.1);
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn static_item_value(
        &self,
        r#type: &'u SemanticType,
        value: &StaticValue<'u>,
        item: &mut DataItem,
    ) -> Result<bool, SymbolFailure> {
        *item = zero_data_item();
        item.r#type = crate::compat::cpp_try!(self.storage_type(r#type));
        match value.kind {
            StaticValueKind::Soft => {
                item.kind = DataItemKind::Scalar;
                item.r#type = Type::scalar(if SoftFloatOf(r#type) == SoftFloat::Quad {
                    TypeKind::I128
                } else {
                    TypeKind::U16
                });
                item.constant = IntegerConstant(value.bits);
                item.constant.bits.high = value.high;
                Ok(SoftFloatOf(r#type) != SoftFloat::None)
            }
            StaticValueKind::Address => {
                item.kind = DataItemKind::Address;
                item.address = value.symbol;
                item.amount = value.offset;
                Ok(true)
            }
            StaticValueKind::Null => {
                item.kind = DataItemKind::Zero;
                item.amount = i64::from(self.program_.pointer_type().pointer_bytes());
                Ok(true)
            }
            StaticValueKind::Floating => {
                item.kind = DataItemKind::Scalar;
                item.constant.kind = ValueKind::Float;
                item.constant.float_kind = item.r#type.kind();
                item.constant.bits = crate::compat::cpp_try!(float_literal(
                    item.r#type.kind(),
                    value.floating.value
                ));
                Ok(item.r#type.is_float())
            }
            StaticValueKind::Integer => {
                item.kind = DataItemKind::Scalar;
                item.constant = IntegerConstant(value.bits);
                if item.r#type.kind() == TypeKind::I128 {
                    item.constant.bits.high = value.high;
                }
                Ok(item.r#type.is_integer() || item.r#type.is_pointer())
            }
        }
    }
    #[inline(never)]
    pub fn string_literal(
        &self,
        literal: Node<'u, LiteralExpr>,
        mut element: Option<&'u SemanticType>,
    ) -> Result<SymbolId, SymbolFailure> {
        let facts = literal.get().base_.facts.get().must();
        let spelling = &literal.get().spelling;
        if facts.flags() & kUserLiteral != 0 && (facts.value() & 255) == kLiteralCallRaw {
            let length = (facts.value() >> 8) as u32;
            let bytes = &spelling.bytes()[..length as usize];
            return self.predefined_name(bytes);
        }
        let mut scratch = Vec::new();
        self.string_units_.swap(&mut scratch);
        let mut units_guard = RestoreUnits(&self.string_units_, scratch);
        let units =
            crate::compat::cpp_try!(ReadStringCodeUnits(literal, &mut units_guard.1, None,));
        if !units.has_units() {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                literal.base_.location,
                c"an invalid string literal",
            ))
            .into());
        }
        if element.is_none() && facts.flags() & kUserLiteral != 0 {
            let function = facts.entity.handle().must().cast::<FunctionEntity>();
            let signature = function.get().base.r#type.get().must().canonical_type();
            element = signature.param_list()[0].unqualified_type().element_type();
        }
        let unit_type = element.unwrap_or_else(|| facts.r#type.get().must().element_type().must());
        let unit = crate::compat::cpp_try!(self.storage_type(unit_type));
        self.string_object(unit, &units)
    }
    pub fn predefined_name(&self, text: &[u8]) -> Result<SymbolId, SymbolFailure> {
        let mut scratch = Vec::new();
        self.string_units_.swap(&mut scratch);
        let mut units_guard = RestoreUnits(&self.string_units_, scratch);
        units_guard.1.clear();
        for &c in text {
            crate::compat::cpp_try!(vector::push(&mut units_guard.1, c as u64));
        }
        crate::compat::cpp_try!(vector::push(&mut units_guard.1, 0));
        self.string_object(
            Type::scalar(TypeKind::I8),
            &StringCodeUnits::from_scratch(&units_guard.1),
        )
    }
    pub fn predefined_variable(
        &self,
        variable: GraphRef<'u, VariableEntity>,
    ) -> Result<SymbolId, SymbolFailure> {
        let known = self.predefined_symbols_.find(variable.as_ptr().cast());
        if known != PointerMap::kMissing {
            return Ok(known);
        }
        assert!(variable.is_predefined_name(), "predefined name");
        let text = super::entity_records_h::predefined_name_text(variable)
            .must()
            .as_bytes()
            .must();
        let symbol = crate::compat::cpp_try!(self.predefined_name(text));
        crate::compat::cpp_try!(
            self.predefined_symbols_
                .set(variable.as_ptr().cast(), symbol)
        );
        Ok(symbol)
    }
    pub fn source_line(&self, location: u32) -> Result<u64, AnalyzerFailure> {
        if self.has_analyzer() {
            Analyzer::source_line(self.analyzer(), location)
        } else {
            Ok(0)
        }
    }
    pub fn source_file(&self, location: u32) -> Result<ByteString, AnalyzerFailure> {
        if self.has_analyzer() {
            Analyzer::source_file(self.analyzer(), location)
        } else {
            Ok(ByteString::new())
        }
    }
}

impl ProgramLowering<'_> {
    pub fn string_object(
        &self,
        unit: Type,
        units: &StringCodeUnits<'_>,
    ) -> Result<SymbolId, SymbolFailure> {
        let mut mixed = 0xcbf29ce484222325u64 ^ unit.kind().0 as u64;
        for i in 0..units.size() {
            mixed = (mixed ^ units.unit(i)).wrapping_mul(0x100000001b3);
        }
        let hash = (mixed ^ (mixed >> 32)) as u32;
        if self.string_objects_.is_empty() {
            crate::compat::cpp_try!(
                self.string_objects_
                    .assign(64, StringObject { hash: 0, symbol: 0 })
            );
        }
        let mut mask = self.string_objects_.len() - 1;
        let mut probe = hash as usize & mask;
        while self.string_objects_.at(probe).symbol != 0 {
            let entry = self.string_objects_.at(probe);
            if entry.hash == hash
                && self.same_string_object(entry.symbol.wrapping_sub(1), unit, units)
            {
                return Ok(entry.symbol.wrapping_sub(1));
            }
            probe = probe.wrapping_add(1) & mask;
        }
        self.string_literals_
            .set(self.string_literals_.get().wrapping_add(1));
        let mut spelling =
            crate::compat::cpp_try!(decimal::unsigned(self.string_literals_.get() as u64,));
        crate::compat::cpp_try!(spelling.insert_prefix(b"__strlit__"));
        let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        {
            let stored = StringObject {
                hash,
                symbol: symbol.wrapping_add(1),
            };
            self.string_objects_.set_at(probe, stored);
        }
        self.string_object_count_
            .set(self.string_object_count_.get().wrapping_add(1));
        if self.string_object_count_.get().wrapping_mul(2) as usize > self.string_objects_.len() {
            let mut old = Vec::new();
            crate::compat::cpp_try!(vector::assign(
                &mut old,
                self.string_objects_.len().wrapping_mul(2),
                StringObject { hash: 0, symbol: 0 },
            ));
            self.string_objects_.swap(&mut old);
            mask = self.string_objects_.len() - 1;
            for entry in &old {
                if entry.symbol == 0 {
                    continue;
                }
                let mut slot = entry.hash as usize & mask;
                while self.string_objects_.at(slot).symbol != 0 {
                    slot = slot.wrapping_add(1) & mask;
                }
                {
                    let stored = *entry;
                    self.string_objects_.set_at(slot, stored);
                }
            }
        }
        let global = Global {
            typed: false,
            r#type: Type::scalar(TypeKind::Void),
            init: GlobalInit::Data,
            constant: Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: 0,
            addend: 0,
            first_item: self.program_.data_items_len() as u32,
            item_count: units.size() as u32,
        };
        for i in 0..units.size() {
            let item = DataItem {
                kind: DataItemKind::Scalar,
                r#type: unit,
                constant: IntegerConstant(units.unit(i)),
                address: 0,
                amount: 0,
            };
            crate::compat::cpp_try!(self.program_.push_data_item(item,));
        }
        crate::compat::cpp_try!(self.program_.declare_global(
            symbol,
            SymbolKind::GlobalDefinition,
            &global,
        ));
        self.program_
            .set_symbol_storage(symbol as usize, GSM_READONLY);
        self.program_
            .set_symbol_binding(symbol as usize, SBM_INTERNAL);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .globals
                .set(self.counters_.globals.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.globals.get();
                counter.pre_increment();
                self.counters_.globals.set(counter);
            }
        }
        Ok(symbol)
    }
}

pub(super) fn TemporarySequence(n: usize) -> Result<ByteString, StringError> {
    let mut sequence = ByteString::new();
    if n == 0 {
        return Ok(sequence);
    }
    let mut value = n - 1;
    loop {
        crate::compat::cpp_try!(
            sequence.insert_prefix(&[b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"[value % 36]])
        );
        if value < 36 {
            break;
        }
        value /= 36;
    }
    Ok(sequence)
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn readonly_object(&self, mut r#type: &'u SemanticType) -> Result<bool, BadAlloc> {
        r#type = r#type.canonical_type();
        if r#type.is_reference() {
            return Ok(false);
        }
        let mut cv = r#type.cv;
        while r#type.kind == SemanticKind::Array {
            r#type = r#type.element_type().must();
            cv |= r#type.cv;
        }
        if cv & kConst == 0 || cv & kVolatile != 0 || FunctionLowering::needs_destruction(r#type) {
            return Ok(false);
        }
        let cls = ClassOfRef(r#type);
        Ok(match cls {
            None => true,
            Some(cls) => !crate::compat::cpp_try!(self.changeable_class(cls)),
        })
    }
    pub fn changeable_class(&self, cls: &'u ClassEntity) -> Result<bool, BadAlloc> {
        let known = self.changeable_classes_.find(ptr::from_ref(cls).cast());
        if known != PointerMap::kMissing {
            return Ok(known == 2);
        }
        let mut changeable = false;
        let mut base = cls.bases.get();
        while let Some(record) = base {
            if changeable {
                break;
            }
            changeable = crate::compat::cpp_try!(self.changeable_class(record.base.get().must()));
            base = record.next.get();
        }
        let mut member = cls.members.get();
        while let Some(record) = member {
            if changeable {
                break;
            }
            let variable = record.variable.get().must();
            changeable = record
                .variable
                .get_as::<VariableEntity>()
                .is_some_and(|var| var.is_mutable.get());
            let mut r#type = variable.r#type.get().must().canonical_type();
            if changeable || r#type.is_reference() {
                member = record.next.get();
                continue;
            }
            let mut cv = r#type.cv;
            while r#type.kind == SemanticKind::Array {
                r#type = r#type.element_type().must();
                cv |= r#type.cv;
            }
            let inner = ClassOfRef(r#type);
            changeable = cv & kVolatile != 0
                || match inner {
                    Some(inner) => crate::compat::cpp_try!(self.changeable_class(inner)),
                    None => false,
                };
            member = record.next.get();
        }
        crate::compat::cpp_try!(
            self.changeable_classes_
                .set(ptr::from_ref(cls).cast(), if changeable { 2 } else { 1 })
        );
        Ok(changeable)
    }
}

impl ProgramLowering<'_> {
    #[inline(never)]
    pub fn state_storage_type(
        &self,
        global: &mut Global,
        size: u64,
        alignment: u64,
    ) -> Result<(), BadAlloc> {
        if global.init != GlobalInit::Data {
            if !global.typed
                || global.r#type.is_object()
                || alignment <= data_alignment(global.r#type) as u64
            {
                return Ok(());
            }
            let item = DataItem {
                r#type: global.r#type,
                kind: if global.init == GlobalInit::Address {
                    DataItemKind::Address
                } else if global.init == GlobalInit::Zero {
                    DataItemKind::Zero
                } else {
                    DataItemKind::Scalar
                },
                constant: global.constant,
                address: if global.init == GlobalInit::Address {
                    global.address
                } else {
                    kNoId
                },
                amount: if global.init == GlobalInit::Address {
                    global.addend
                } else if global.init == GlobalInit::Zero {
                    size as i64
                } else {
                    0
                },
            };
            global.init = GlobalInit::Data;
            global.typed = false;
            global.first_item = self.program_.data_items_len() as u32;
            global.item_count = 1;
            crate::compat::cpp_try!(self.program_.push_data_item(item,));
        }
        let mut implied = 0u64;
        for i in 0..global.item_count {
            let item = self
                .program_
                .data_item(global.first_item.wrapping_add(i) as usize);
            if item.kind == DataItemKind::Scalar || item.has_address() {
                implied = implied.max(item.placement_alignment(if item.has_address() {
                    self.program_.pointer_type()
                } else {
                    item.r#type
                }));
            }
        }
        if alignment
            <= if implied != 0 {
                implied
            } else if self.object_mode_.get() {
                16
            } else {
                1
            }
        {
            return Ok(());
        }
        let mut log2 = 0;
        while (1u64 << log2) < alignment {
            log2 += 1;
        }
        global.typed = true;
        global.r#type = Type::object(
            if self.object_mode_.get() || size == 0 {
                size.max(alignment)
            } else {
                (size.wrapping_add(alignment).wrapping_sub(1) / alignment).wrapping_mul(alignment)
            },
            log2,
        );
        Ok(())
    }
    pub fn same_string_object(
        &self,
        symbol: SymbolId,
        unit: Type,
        units: &StringCodeUnits<'_>,
    ) -> bool {
        // All indices come from the source string global; keep count
        // mismatch before any data-item access and the original comparison order.
        let global = self
            .program_
            .global(self.program_.symbol(symbol as usize).detail as usize);
        if global.item_count as usize != units.size() {
            return false;
        }
        for i in 0..global.item_count {
            let item = self
                .program_
                .data_item(global.first_item.wrapping_add(i) as usize);
            if item.r#type != unit || item.constant.bits.low != units.unit(i as usize) {
                return false;
            }
        }
        true
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn static_temporary(
        &self,
        r#type: &'u SemanticType,
        initialized: Option<&StaticData>,
    ) -> Result<SymbolId, SymbolFailure> {
        let owner = self.temporary_names_.get().variable;
        let spelling = match owner {
            None => {
                self.static_temporaries_
                    .set(self.static_temporaries_.get().wrapping_add(1));
                let number = crate::compat::cpp_try!(decimal::unsigned(
                    self.static_temporaries_.get() as u64,
                ));
                let mut text = number;
                crate::compat::cpp_try!(text.insert_prefix(b"__ref_tmp__"));
                text
            }
            Some(owner)
                if !owner.base.r#type.get().must().is_reference()
                    && r#type.kind == SemanticKind::Array =>
            {
                self.initializer_list_backings_
                    .set(self.initializer_list_backings_.get().wrapping_add(1));
                let mut text = crate::compat::cpp_try!(decimal::unsigned(
                    self.initializer_list_backings_.get() as u64,
                ));
                crate::compat::cpp_try!(text.insert_prefix(b"__cppgm_initlist_backing_"));
                text
            }
            Some(_) => {
                let name = self
                    .program_
                    .symbol(self.temporary_names_.get().symbol as usize)
                    .name;
                let mut text = crate::compat::cpp_try!(
                    self.program_
                        .spelling_bytes_with(name, ByteString::from_bytes)
                );
                crate::compat::cpp_try!(text.insert_prefix(b"__cppgm_ref_temporary__"));
                crate::compat::cpp_try!(text.append(b"_"));
                let sequence = crate::compat::cpp_try!(decimal::unsigned(
                    self.temporary_names_.get().sequence as u64,
                ));
                crate::compat::cpp_try!(text.append(sequence.as_bytes()));
                text
            }
        };
        let temporary = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        let mut storage = zero_global();
        if let Some(initialized) = initialized {
            storage.init = GlobalInit::Data;
            storage.first_item = self.program_.data_items_len() as u32;
            storage.item_count = initialized.items.len() as u32;
            crate::compat::cpp_try!(self.program_.insert_data_items(&initialized.items,));
        } else if r#type.unqualified_type().kind == SemanticKind::Class
            || r#type.kind == SemanticKind::Array
        {
            let mut data = StaticData::default();
            crate::compat::cpp_try!(ProgramLowering::append_zero(
                crate::compat::cpp_try!(self.size_of(r#type, 0)),
                &mut data,
            ));
            storage.init = GlobalInit::Data;
            storage.first_item = self.program_.data_items_len() as u32;
            storage.item_count = data.items.len() as u32;
            crate::compat::cpp_try!(self.program_.insert_data_items(&data.items,));
        } else {
            storage.typed = true;
            storage.r#type = crate::compat::cpp_try!(self.storage_type(r#type));
            storage.init = GlobalInit::Zero;
        }
        let alignment = crate::compat::cpp_try!(self.alignment_of(r#type, 0));
        let size = crate::compat::cpp_try!(self.size_of(r#type, 0));
        crate::compat::cpp_try!(self.state_storage_type(&mut storage, size, alignment,));
        crate::compat::cpp_try!(self.program_.declare_global(
            temporary,
            SymbolKind::GlobalDefinition,
            &storage,
        ));
        self.program_
            .set_symbol_binding(temporary as usize, SBM_INTERNAL);
        if self.object_mode_.get() && owner.is_some_and(|owner| owner.is_thread_local().get()) {
            self.program_
                .set_symbol_storage(temporary as usize, GSM_THREAD_LOCAL);
        }
        crate::compat::cpp_try!(self.name_temporary(temporary));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .globals
                .set(self.counters_.globals.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.globals.get();
                counter.pre_increment();
                self.counters_.globals.set(counter);
            }
        }
        if self.temporary_owner_.get().is_some() {
            crate::compat::cpp_try!(self.owned_temporaries_.push((temporary, kNoId),));
        }
        Ok(temporary)
    }
    #[inline(never)]
    pub fn name_temporary(&self, temporary: SymbolId) -> Result<(), SymbolFailure> {
        let Some(owner) = self.temporary_names_.get().variable else {
            return Ok(());
        };
        let index = self.temporary_names_.get().sequence as usize;
        {
            let stored = self.temporary_names_.get().sequence.wrapping_add(1);
            let mut value = self.temporary_names_.get();
            value.sequence = stored;
            self.temporary_names_.set(value);
        }
        let local =
            owner.is_static.get()
                && owner.base.owner.get().is_some_and(|scope| {
                    matches!(scope.kind, ScopeKind::Block | ScopeKind::Function)
                });
        if owner.base.name.is_null()
            && self
                .unit_graph()
                .decomposition_ref(ptr::from_ref(&owner.base))
                .is_none()
        {
            return Ok(());
        }
        let name = if local {
            crate::compat::cpp_try!(self.local_static_name(owner))
        } else {
            crate::compat::cpp_try!(self.variable_name(owner))
        };
        let guard = crate::compat::cpp_try!(self.special_object(ABI_TARGET_GUARD_VARIABLE, name,));
        let mut object = crate::compat::cpp_try!(ByteString::from_bytes(&guard.as_bytes()[4..]));
        crate::compat::cpp_try!(object.insert_prefix(b"_ZGR"));
        crate::compat::cpp_try!(
            object.append(crate::compat::cpp_try!(TemporarySequence(index)).as_bytes())
        );
        crate::compat::cpp_try!(object.append(b"_"));
        let object = crate::compat::cpp_try!(self.local_object(object.as_bytes(), false,));
        self.program_.set_symbol_object(temporary as usize, object);
        Ok(())
    }
    pub fn begin_owned_temporaries(&self, variable: &'u VariableEntity) {
        let owned = self.host_objects_.get()
            && variable
                .templ
                .get()
                .is_some_and(|templ| !templ.pattern.is_null());
        self.temporary_owner_
            .set(if owned { Some(variable) } else { None });
        self.owned_temporaries_.clear();
    }
}

impl ProgramLowering<'_> {
    #[inline(never)]
    pub fn temporary_registration_guard(
        &self,
        temporary: SymbolId,
    ) -> Result<SymbolId, SymbolFailure> {
        for i in 0..self.owned_temporaries_.len() {
            if self.owned_temporaries_.at(i).0 != temporary {
                continue;
            }
            if self.owned_temporaries_.at(i).1 == kNoId {
                let name = self.program_.symbol(temporary as usize).name;
                let mut spelling = crate::compat::cpp_try!(
                    self.program_
                        .spelling_bytes_with(name, ByteString::from_bytes)
                );
                crate::compat::cpp_try!(spelling.insert_prefix(b"__cppgm_guard__"));
                let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes(),));
                self.owned_temporaries_.update_at(i, |updated| {
                    updated.1 = symbol;
                });
                drop(spelling);
                let flag = Global {
                    typed: true,
                    r#type: Type::scalar(TypeKind::I64),
                    init: GlobalInit::Zero,
                    constant: Constant {
                        kind: ValueKind::None,
                        float_kind: TypeKind::Void,
                        bits: Literal { low: 0, high: 0 },
                    },
                    address: 0,
                    addend: 0,
                    first_item: 0,
                    item_count: 0,
                };
                crate::compat::cpp_try!(self.program_.declare_global(
                    symbol,
                    SymbolKind::GlobalDefinition,
                    &flag,
                ));
                self.program_
                    .set_symbol_binding(symbol as usize, SBM_INTERNAL);
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.counters_
                        .globals
                        .set(self.counters_.globals.get().wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    {
                        let mut counter = self.counters_.globals.get();
                        counter.pre_increment();
                        self.counters_.globals.set(counter);
                    }
                }
            }
            return Ok(self.owned_temporaries_.at(i).1);
        }
        Ok(kNoId)
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn end_owned_temporaries(&self) -> Result<(), SymbolFailure> {
        let named = if self.owned_temporaries_.is_empty() {
            ByteString::new()
        } else {
            let name =
                crate::compat::cpp_try!(self.variable_name(self.temporary_owner_.get().must(),));
            crate::compat::cpp_try!(self.special_object(ABI_TARGET_GUARD_VARIABLE, name,))
        };
        for i in 0..self.owned_temporaries_.len() {
            let symbol = self.owned_temporaries_.at(i).1;
            if symbol == kNoId {
                continue;
            }
            let mut guard = crate::compat::cpp_try!(TemporarySequence(i));
            crate::compat::cpp_try!(guard.insert_prefix(named.as_bytes()));
            crate::compat::cpp_try!(guard.append(b"_"));
            self.program_.set_symbol_binding(symbol as usize, SBM_WEAK);
            let object = crate::compat::cpp_try!(self.intern_bytes(guard.as_bytes()));
            self.program_.set_symbol_object(symbol as usize, object);
        }
        self.temporary_owner_.set(None);
        self.owned_temporaries_.clear();
        Ok(())
    }
}

impl ProgramLowering<'_> {
    #[inline(never)]
    pub fn constructed_flag(&self, temporary: SymbolId) -> Result<SymbolId, SymbolFailure> {
        let name = self.program_.symbol(temporary as usize).name;
        let mut spelling = crate::compat::cpp_try!(
            self.program_
                .spelling_bytes_with(name, ByteString::from_bytes)
        );
        crate::compat::cpp_try!(spelling.append(b"_constructed"));
        let flag = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        drop(spelling);
        let storage = Global {
            typed: true,
            r#type: Type::scalar(TypeKind::I8),
            init: GlobalInit::Zero,
            constant: Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: 0,
            addend: 0,
            first_item: 0,
            item_count: 0,
        };
        crate::compat::cpp_try!(self.program_.declare_global(
            flag,
            SymbolKind::GlobalDefinition,
            &storage,
        ));
        self.program_
            .set_symbol_binding(flag as usize, SBM_INTERNAL);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .globals
                .set(self.counters_.globals.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.globals.get();
                counter.pre_increment();
                self.counters_.globals.set(counter);
            }
        }
        Ok(flag)
    }
    pub fn append_item(item: &DataItem, out: &mut StaticData) -> Result<(), BadAlloc> {
        if item.kind == DataItemKind::Zero {
            crate::compat::cpp_try!(Self::append_zero(item.amount as u64, out));
            return Ok(());
        }
        vector::push(&mut out.items, *item)
    }
    pub fn append_zero(bytes: u64, out: &mut StaticData) -> Result<(), BadAlloc> {
        if bytes == 0 {
            return Ok(());
        }
        if let Some(last) = out.items.last_mut()
            && last.kind == DataItemKind::Zero
        {
            last.amount = last.amount.wrapping_add(bytes as i64);
            return Ok(());
        }
        let item = DataItem {
            kind: DataItemKind::Zero,
            r#type: Type::scalar(TypeKind::Void),
            constant: Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: 0,
            amount: bytes as i64,
        };
        vector::push(&mut out.items, item)
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn finalize(
        &self,
        symbol: u32,
        ty: &'u SemanticType,
        location: u32,
        guard: u32,
    ) -> Result<(), SymbolFailure> {
        let mut finalizer = crate::compat::cpp_try!(self.finalizer_for(symbol, ty, location));
        finalizer.guard = guard;
        crate::compat::cpp_try!(self.finalizers_.push(finalizer));
        Ok(())
    }
    pub fn finalizer_for(
        &self,
        symbol: u32,
        ty: &'u SemanticType,
        location: u32,
    ) -> Result<Finalizer, SymbolFailure> {
        let mut count = 1u64;
        let mut element = ty;
        while element.kind == SemanticKind::Array {
            count = count.wrapping_mul(element.bound);
            element = element.element_type().must();
        }
        let destructor = ClassOfRef(element).must().destructor.get().must();
        crate::compat::cpp_try!(self.demand(destructor, EntryVariant::Complete,));
        let finalizer = Finalizer {
            global: symbol,
            destructor: crate::compat::cpp_try!(self.function_symbol(destructor)),
            array: ty.kind == SemanticKind::Array,
            count,
            element_size: crate::compat::cpp_try!(self.size_of(element, location)),
            guard: kNoId,
            constructed: kNoId,
            reference_temporary: false,
        };
        Ok(finalizer)
    }
    pub fn static_temporary_constructed(
        &self,
        temporary: u32,
        ty: &'u SemanticType,
        location: u32,
    ) -> Result<u32, SymbolFailure> {
        let flag = crate::compat::cpp_try!(self.constructed_flag(temporary));
        crate::compat::cpp_try!(self.finalize(temporary, ty, location, kNoId));
        let at = self.finalizers_.len() - 1;
        self.finalizers_.update_at(at, |last| {
            last.constructed = flag;
            last.reference_temporary = true;
        });
        Ok(flag)
    }
    pub fn thread_local_init_entry(
        &self,
        global: u32,
        variable: &'u VariableEntity,
        define: bool,
    ) -> Result<u32, SymbolFailure> {
        let name = crate::compat::cpp_try!(self.thread_local_name(variable));
        let object = crate::compat::cpp_try!(
            self.special_object(super::abi_mangle_h::ABI_TARGET_TLS_INIT, name,)
        );
        let name = self.program_.symbol(global as usize).name;
        let mut spelling = crate::compat::cpp_try!(
            self.program_
                .spelling_bytes_with(name, ByteString::from_bytes)
        );
        crate::compat::cpp_try!(spelling.insert_prefix(b"__cppgm_tls_init__"));
        let symbol =
            crate::compat::cpp_try!(self.external_symbol(object.as_bytes(), spelling.as_bytes(),));
        drop(spelling);
        let entry = self.program_.symbol(symbol as usize);
        if entry.kind == SymbolKind::FunctionDeclaration && define {
            self.program_
                .set_symbol_kind(symbol as usize, SymbolKind::FunctionDefinition);
            let body = crate::compat::cpp_try!(crate::compat::owned::Owned::try_new_with(|| Ok::<
                _,
                BadAlloc,
            >(
                super::lowir_program_h::FunctionBody::default()
            ),));
            self.program_
                .set_function_body(entry.detail as usize, Some(body));
        } else if entry.kind != SymbolKind::Unresolved {
            return Ok(symbol);
        } else {
            let signature = super::lowir_program_h::Signature {
                first_parameter: self.program_.parameters_len() as u32,
                parameter_count: 0,
                result: Type::scalar(TypeKind::Void),
                boundary: Default::default(),
            };
            let signature = crate::compat::cpp_try!(self.program_.add_signature(&signature));
            crate::compat::cpp_try!(self.program_.declare_function(
                symbol,
                if define {
                    SymbolKind::FunctionDefinition
                } else {
                    SymbolKind::FunctionDeclaration
                },
                signature,
            ));
        }
        let binding = if !define
            || self.program_.symbol(global as usize).metadata.facts.binding == SBM_WEAK
        {
            SBM_WEAK
        } else {
            super::ir_symbol_model_h::SBM_STRONG
        };
        self.program_.set_symbol_binding(symbol as usize, binding);
        if define
            && self.program_.symbol(global as usize).metadata.facts.flags
                & super::ir_symbol_model_h::SF_REPLACEABLE.0
                != 0
        {
            self.program_
                .or_symbol_flags(symbol as usize, super::ir_symbol_model_h::SF_REPLACEABLE.0);
        }
        if !define {
            crate::compat::cpp_try!(self.weak_references_.push(symbol,));
        }
        self.program_
            .set_symbol_object(symbol as usize, self.symbol_objects_.at(symbol as usize));
        Ok(symbol)
    }
    #[inline(never)]
    pub fn external_thread_local_wrapper(
        &self,
        global: u32,
        variable: &'u VariableEntity,
    ) -> Result<u32, super::function_lowering_cpp::EmissionFailure> {
        let wrapper =
            crate::compat::cpp_try!(self.thread_local_wrapper_symbol(global, variable, true,));
        if self.darwin_host_objects() || self.thread_local_wrapper_complete(wrapper) {
            return Ok(wrapper);
        }
        let init = crate::compat::cpp_try!(self.thread_local_init_entry(global, variable, false,));
        {
            let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                self,
                wrapper,
                None,
                EntryVariant::Complete,
            ));
            crate::compat::cpp_try!(scope.lowering().lower_thread_local_wrapper(init, global));
        }
        crate::compat::cpp_try!(self.release_definition(wrapper));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .functions
                .set(self.counters_.functions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.functions.get();
                counter.pre_increment();
                self.counters_.functions.set(counter);
            }
        }
        Ok(wrapper)
    }
    #[inline(never)]
    pub fn thread_local_wrapper_symbol(
        &self,
        global: u32,
        variable: &'u VariableEntity,
        used: bool,
    ) -> Result<u32, SymbolFailure> {
        let imported = self.darwin_host_objects() && !variable.defined.get();
        let found = self.tls_wrappers_.find(ptr::from_ref(variable).cast());
        if found != PointerMap::kMissing
            && (imported
                || self.program_.symbol(found as usize).kind != SymbolKind::FunctionDeclaration)
        {
            return Ok(found);
        }
        let name = self.program_.symbol(global as usize).name;
        let base = crate::compat::cpp_try!(
            self.program_
                .spelling_bytes_with(name, ByteString::from_bytes)
        );
        let object = crate::compat::cpp_try!(self.tls_wrapper_object(variable));
        let local = crate::compat::cpp_try!(self.unit_local_variable(variable));
        let wrapper = if found != PointerMap::kMissing {
            found
        } else {
            let spelling = crate::compat::cpp_try!(ByteString::concat(
                b"__cppgm_tls_wrapper__",
                base.as_bytes(),
            ));
            if local {
                crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()))
            } else {
                crate::compat::cpp_try!(
                    self.external_symbol(object.as_bytes(), spelling.as_bytes(),)
                )
            }
        };
        let symbol = self.program_.symbol(wrapper as usize);
        if symbol.kind == SymbolKind::Unresolved {
            let returning = super::lowir_program_h::Signature {
                first_parameter: self.program_.parameters_len() as u32,
                parameter_count: 0,
                result: self.program_.pointer_type(),
                boundary: Default::default(),
            };
            let signature = crate::compat::cpp_try!(self.program_.add_signature(&returning));
            crate::compat::cpp_try!(self.program_.declare_function(
                wrapper,
                if imported {
                    SymbolKind::FunctionDeclaration
                } else {
                    SymbolKind::FunctionDefinition
                },
                signature,
            ));
        } else if !imported && symbol.kind == SymbolKind::FunctionDeclaration {
            self.program_
                .set_symbol_kind(wrapper as usize, SymbolKind::FunctionDefinition);
            let body = crate::compat::cpp_try!(crate::compat::owned::Owned::try_new_with(|| Ok::<
                _,
                BadAlloc,
            >(
                super::lowir_program_h::FunctionBody::default()
            ),));
            self.program_
                .set_function_body(symbol.detail as usize, Some(body));
        } else {
            if used {
                crate::compat::cpp_try!(
                    self.tls_wrappers_
                        .set(ptr::from_ref(variable).cast(), wrapper)
                );
            }
            return Ok(wrapper);
        }
        let binding = if imported {
            super::ir_symbol_model_h::SBM_STRONG
        } else if local {
            SBM_INTERNAL
        } else {
            SBM_WEAK
        };
        self.program_.set_symbol_binding(wrapper as usize, binding);
        let object = if local {
            crate::compat::cpp_try!(self.local_object(object.as_bytes(), false))
        } else {
            self.symbol_objects_.at(wrapper as usize)
        };
        self.program_.set_symbol_object(wrapper as usize, object);
        self.program_
            .set_symbol_tls_for(wrapper as usize, if imported { kNoId } else { global });
        if used {
            crate::compat::cpp_try!(
                self.tls_wrappers_
                    .set(ptr::from_ref(variable).cast(), wrapper)
            );
        }
        Ok(wrapper)
    }
}

impl ProgramLowering<'_> {
    fn thread_local_wrapper_complete(&self, wrapper: u32) -> bool {
        let symbol = self.program_.symbol(wrapper as usize);
        if symbol.kind != SymbolKind::FunctionDefinition {
            return false;
        }
        !self.program_.has_function_body(symbol.detail as usize)
            || self
                .program_
                .with_function_body(symbol.detail as usize, |body| !body.blocks.is_empty())
    }
}

fn SingleInitializer<'a>(initializer: RefNode<'a, Initializer>) -> Option<Node<'a, Expr>> {
    match initializer.kind {
        InitializerKind::Assign
            if initializer.get().expression.get().must().kind != ExprKind::BracedInit =>
        {
            initializer.get().expression.get()
        }
        InitializerKind::Assign | InitializerKind::Braced => {
            let list = initializer
                .get()
                .expression
                .get()
                .must()
                .downcast::<BracedInitList>()
                .must();
            if list.elements.len() == 1 {
                let first = list.get().elements.get(0).must().get().must();
                if first.kind != ExprKind::BracedInit {
                    return Some(first);
                }
            }
            None
        }
        InitializerKind::Parenthesized => {
            if initializer.arguments.len() == 1 {
                initializer.get().arguments.get(0).must().get()
            } else {
                None
            }
        }
        _ => None,
    }
}

fn ComplexInitializer<'a>(initializer: RefNode<'a, Initializer>) -> Option<Node<'a, Expr>> {
    if initializer.kind != InitializerKind::Parenthesized
        && let Some(list) = initializer
            .get()
            .expression
            .get()
            .must()
            .downcast::<BracedInitList>()
        && list.elements.len() == 2
    {
        return initializer.get().expression.get();
    }
    SingleInitializer(initializer)
}

fn VectorLaneList<'a>(ty: &SemanticType, expr: Node<'a, Expr>) -> Option<Node<'a, BracedInitList>> {
    if let Some(list) = expr.downcast::<BracedInitList>() {
        return Some(list);
    }
    let expr = WithoutParentheses(expr);
    let cast = expr.downcast::<FunctionalCastExpr>()?;
    let facts = expr.get().facts.get()?;
    if !ptr::eq(
        facts.r#type.get().must().unqualified_type(),
        ty.unqualified_type(),
    ) {
        return None;
    }
    cast.get().braced.get()
}

fn IsEmptyBraces(initializer: RefNode<'_, Initializer>) -> bool {
    if initializer.kind != InitializerKind::Braced
        && (initializer.kind != InitializerKind::Assign
            || initializer.get().expression.get().must().kind != ExprKind::BracedInit)
    {
        return false;
    }
    initializer
        .get()
        .expression
        .get()
        .must()
        .downcast::<BracedInitList>()
        .must()
        .elements
        .empty()
}
fn IsIntegralLike(ty: &SemanticType) -> bool {
    super::integral_arithmetic_h::IsIntegralType(ty)
        || ty.unqualified_type().kind == SemanticKind::Enum
}
fn IntegralOperand(expr: Node<'_, Expr>) -> bool {
    let expr = WithoutParentheses(expr);
    expr.facts
        .get()
        .and_then(|facts| facts.r#type.get())
        .is_some_and(IsIntegralLike)
}
fn IsPointerLike(ty: &SemanticType) -> bool {
    let ty = ty.unqualified_type();
    ty.kind == SemanticKind::Pointer
        || (ty.kind == SemanticKind::Fundamental
            && ty.fundamental == super::fundamental_type_h::FundamentalType::NullptrT)
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn static_global(
        &self,
        symbol: SymbolId,
        variable: &'u VariableEntity,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
        mut metadata: super::lowir_program_h::SymbolMetadata,
    ) -> Result<StaticOutcome, SymbolFailure> {
        let declaration = variable;
        let ty = declaration.base.r#type.get().must();
        let mut global = zero_global();
        let mut dynamic = false;
        let mut table_only = false;
        let mut evaluated = false;
        let recorded = if declaration.is_thread_local().get() && !declaration.is_constinit().get() {
            None
        } else {
            crate::compat::cpp_try!(self.analyzer().evaluated_value(declaration))
        };
        let nonconstant = declaration.constant.get() == ConstantState::None;
        let mut parts = StaticData::default();
        if ty.is_reference() {
            global.typed = true;
            global.r#type = self.program_.pointer_type();
            global.init = GlobalInit::Zero;
            dynamic = !crate::compat::cpp_try!(self.define_reference(
                &mut global,
                variable,
                initializer,
                location,
            ));
            let value = if dynamic {
                crate::compat::cpp_try!(self.initialization_value(variable, initializer,))
            } else {
                None
            };
            if let Some(value) = value
                && value.kind() == SemanticValueKind::Pointer
                && crate::compat::cpp_try!(self.constant_global(ty, value, &mut global, location,))
                && global.init == GlobalInit::Address
            {
                dynamic = false;
                let mut target: StaticValue<'u> = crate::compat::zeroed::zeroed();
                target.kind = StaticValueKind::Address;
                target.symbol = global.address;
                target.offset = global.addend;
                crate::compat::cpp_try!(self.reference_index_.set(
                    ptr::from_ref(variable).cast(),
                    self.reference_targets_.len() as u32
                ));
                crate::compat::cpp_try!(self.reference_targets_.push(target,));
            }
            if !dynamic
                && let Some(init) = initializer
                && crate::compat::cpp_try!(self.read_through_storage(Some(variable)))
            {
                crate::compat::cpp_try!(self.demand_initializer_calls(SingleInitializer(init), 0,));
            }
        } else if ty.kind == SemanticKind::Array
            || ty.unqualified_type().kind == SemanticKind::Class
        {
            StaticOutcome {
                dynamic,
                table_only,
                evaluated,
            } = crate::compat::cpp_try!(self.static_aggregate_global(
                &mut global,
                (variable, ty),
                initializer,
                recorded,
                nonconstant,
                location
            ));
        } else if ty.unqualified_type().kind == SemanticKind::MemberPointer && initializer.is_some()
        {
            let mut data = StaticData::default();
            let value = if recorded.is_some() {
                recorded
            } else if nonconstant || declaration.is_thread_local().get() {
                None
            } else {
                crate::compat::cpp_try!(self.initialization_value(variable, initializer,))
            };
            if let Some(value) = value
                && crate::compat::cpp_try!(self.constant_data(ty, value, &mut data, location,))
            {
                global.init = GlobalInit::Data;
                global.first_item = self.program_.data_items_len() as u32;
                global.item_count = data.items.len() as u32;
                crate::compat::cpp_try!(self.program_.insert_data_items(&data.items,));
            } else {
                global.typed = true;
                global.r#type = crate::compat::cpp_try!(self.storage_type(ty));
                global.init = GlobalInit::Zero;
                dynamic = true;
            }
            if global.init == GlobalInit::Zero
                && crate::compat::cpp_try!(self.holds_data_member_pointer(Some(ty)))
            {
                global.init = GlobalInit::Constant;
                global.constant = IntegerConstant(ProgramLowering::null_data_member() as u64);
            }
        } else if ty.unqualified_type().kind == SemanticKind::Complex
            && let Some(init) = initializer
            && ((match ComplexInitializer(init) {
                Some(expr) => crate::compat::cpp_try!(self.static_complex(ty, expr, &mut parts,)),
                None => false,
            }) || crate::compat::cpp_try!(self.evaluated_data(
                variable,
                initializer,
                recorded,
                nonconstant,
                &mut parts,
                location,
            )))
        {
            global.init = GlobalInit::Data;
            global.first_item = self.program_.data_items_len() as u32;
            global.item_count = parts.items.len() as u32;
            crate::compat::cpp_try!(self.program_.insert_data_items(&parts.items,));
        } else if ty.unqualified_type().kind == SemanticKind::Vector
            && let Some(init) = initializer
            && ((init.kind != InitializerKind::Parenthesized
                && VectorLaneList(ty, init.get().expression.get().must()).is_some())
                || crate::compat::cpp_try!(self.evaluated_data(
                    variable,
                    initializer,
                    recorded,
                    nonconstant,
                    &mut parts,
                    location,
                )))
        {
            let mut data = StaticData::default();
            let lanes = if init.kind != InitializerKind::Parenthesized {
                VectorLaneList(ty, init.get().expression.get().must())
            } else {
                None
            };
            let placed;
            if let Some(lanes) = lanes {
                placed = crate::compat::cpp_try!(self.static_vector(ty, lanes, &mut data,))
                    || crate::compat::cpp_try!(self.evaluated_data(
                        variable,
                        initializer,
                        recorded,
                        nonconstant,
                        &mut data,
                        location,
                    ));
            } else {
                std::mem::swap(&mut data.items, &mut parts.items);
                placed = true;
            }
            if placed {
                global.init = GlobalInit::Data;
                global.first_item = self.program_.data_items_len() as u32;
                global.item_count = data.items.len() as u32;
                crate::compat::cpp_try!(self.program_.insert_data_items(&data.items,));
            } else {
                global.typed = true;
                global.r#type = crate::compat::cpp_try!(self.storage_type(ty));
                global.init = GlobalInit::Zero;
                dynamic = true;
            }
        } else if crate::compat::cpp_try!(self.holds_data_member_pointer(Some(ty)))
            && initializer.is_none_or(IsEmptyBraces)
        {
            global.typed = true;
            global.r#type = crate::compat::cpp_try!(self.storage_type(ty));
            global.init = GlobalInit::Constant;
            global.constant = IntegerConstant(ProgramLowering::null_data_member() as u64);
        } else {
            dynamic = crate::compat::cpp_try!(self.static_scalar_global(
                &mut global,
                (variable, ty),
                initializer,
                recorded,
                nonconstant,
                location
            ));
        }
        if dynamic && self.analyzer().c_source() {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a checked C static initializer could not be emitted as data",
            ))
            .into());
        }
        if !dynamic
            && !declaration.is_thread_local().get()
            && crate::compat::cpp_try!(self.readonly_object(ty))
        {
            metadata.facts.storage = GSM_READONLY;
        }
        let mut alignment = if ty.is_reference() {
            u64::from(self.program_.pointer_type().pointer_bytes())
        } else {
            crate::compat::cpp_try!(self.alignment_of(ty, location))
        };
        if declaration.alignment_request.get() as u64 > alignment {
            alignment = declaration.alignment_request.get() as u64;
        }
        let size = if ty.is_reference() {
            u64::from(self.program_.pointer_type().pointer_bytes())
        } else {
            crate::compat::cpp_try!(self.size_of(ty, location))
        };
        if self.object_mode_.get() && ty.kind == SemanticKind::Array && alignment < 16 && size >= 16
        {
            alignment = 16;
        }
        crate::compat::cpp_try!(self.state_storage_type(&mut global, size, alignment,));
        crate::compat::cpp_try!(self.program_.declare_global(
            symbol,
            SymbolKind::GlobalDefinition,
            &global,
        ));
        self.program_.set_symbol_metadata(symbol as usize, metadata);
        Ok(StaticOutcome {
            dynamic,
            table_only,
            evaluated,
        })
    }

    fn static_scalar_global(
        &self,
        global: &mut Global,
        (variable, ty): (&'u VariableEntity, &'u SemanticType),
        initializer: Option<RefNode<'u, Initializer>>,
        recorded: Option<&'u ConstValue>,
        nonconstant: bool,
        location: u32,
    ) -> Result<bool, SymbolFailure> {
        let declaration = variable;
        let mut dynamic = false;
        global.typed = true;
        global.r#type = crate::compat::cpp_try!(self.storage_type(ty));
        global.init = GlobalInit::Zero;
        let mut value: StaticValue<'u> = crate::compat::zeroed::zeroed();
        let single = initializer.and_then(SingleInitializer);
        if let Some(init) = initializer
            && IsEmptyBraces(init)
        {
            global.init = GlobalInit::Constant;
            global.constant = IntegerConstant(0);
        } else if initializer.is_none() && declaration.constant.get() == ConstantState::Value {
            global.init = GlobalInit::Constant;
            global.constant = IntegerConstant(declaration.value.get().bits);
            global.constant.bits = IntegralLiteral(Some(ty), declaration.value.get().bits);
        } else if let Some(recorded) = recorded
            && crate::compat::cpp_try!(self.constant_global(ty, recorded, global, location,))
        {
        } else if let Some(single) = single
            && crate::compat::cpp_try!(self.static_converted(
                single,
                ty.unqualified_type(),
                &mut value,
                nonconstant,
            ))
        {
            let mut item = zero_data_item();
            crate::compat::cpp_try!(self.static_item_value(ty, &value, &mut item,));
            if item.has_address() {
                global.init = GlobalInit::Address;
                global.address = item.address;
                global.addend = item.amount;
            } else if item.kind == DataItemKind::Scalar {
                global.init = GlobalInit::Constant;
                global.constant = item.constant;
                if value.kind == StaticValueKind::Soft {
                    global.r#type = item.r#type;
                }
            } else if value.kind == StaticValueKind::Null {
                global.init = GlobalInit::Constant;
                global.constant = IntegerConstant(0);
            }
        } else if initializer.is_some() {
            let proved = nonconstant || single.is_some_and(IntegralOperand);
            let value = if declaration.is_thread_local().get() || proved {
                None
            } else {
                crate::compat::cpp_try!(self.initialization_value(variable, initializer,))
            };
            dynamic = match value {
                Some(value) => {
                    !crate::compat::cpp_try!(self.constant_global(ty, value, global, location,))
                }
                None => true,
            };
        }

        Ok(dynamic)
    }

    fn static_aggregate_global(
        &self,
        global: &mut Global,
        (variable, ty): (&'u VariableEntity, &'u SemanticType),
        initializer: Option<RefNode<'u, Initializer>>,
        recorded: Option<&'u ConstValue>,
        nonconstant: bool,
        location: u32,
    ) -> Result<StaticOutcome, SymbolFailure> {
        let declaration = variable;
        let mut dynamic = false;
        let mut data = StaticData::default();
        let constructor = declaration.constructor.get();
        let constructed =
            constructor.is_some_and(|ctor| !ctor.trivial.get() || initializer.is_some());
        let mut list = initializer.and_then(|init| init.get().expression.get());
        if let Some(literal) = super::c_initializer_h::StaticCompoundInitializer(list) {
            list = Some(literal.upcast());
        }
        let flexible = list.is_some_and(|expr| {
            expr.kind == ExprKind::BracedInit
                && expr
                    .get()
                    .facts
                    .get()
                    .is_some_and(|facts| facts.flags() & kFlexibleElements != 0)
        });
        let mut evaluated = !flexible
            && match recorded {
                Some(recorded) => {
                    crate::compat::cpp_try!(self.constant_data(ty, recorded, &mut data, location,))
                }
                None => false,
            };
        if !evaluated {
            data.items.clear();
        }
        let construction =
            !evaluated && constructed && !declaration.is_thread_local().get() && !flexible;
        if construction && !nonconstant {
            let value = crate::compat::cpp_try!(self.initialization_value(variable, initializer,));
            evaluated = match value {
                Some(value) => {
                    crate::compat::cpp_try!(self.constant_data(ty, value, &mut data, location,))
                }
                None => false,
            };
            if !evaluated {
                data.items.clear();
            }
        }
        let table_only = construction
            && !evaluated
            && crate::compat::cpp_try!(self.static_construction(
                ty,
                constructor,
                initializer,
                &mut data,
            ));
        if flexible
            && !crate::compat::cpp_try!(self.static_object(ty, initializer.must(), &mut data,))
        {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a flexible array member's elements in a dynamic initialization",
            ))
            .into());
        }
        if !evaluated
            && !table_only
            && !flexible
            && (initializer.is_none()
                || constructed
                || !crate::compat::cpp_try!(self.static_object(ty, initializer.must(), &mut data,)))
        {
            data.items.clear();
            let value = if (initializer.is_some() || constructed) && !nonconstant && !construction {
                crate::compat::cpp_try!(self.initialization_value(variable, initializer,))
            } else {
                None
            };
            evaluated = !declaration.is_thread_local().get()
                && match value {
                    Some(value) => {
                        crate::compat::cpp_try!(self.constant_data(ty, value, &mut data, location,))
                    }
                    None => false,
                };
            if !evaluated {
                dynamic = initializer.is_some() || constructed;
                data.items.clear();
                crate::compat::cpp_try!(ProgramLowering::append_zero(
                    crate::compat::cpp_try!(self.size_of(ty, location)),
                    &mut data,
                ));
            }
        }
        crate::compat::cpp_try!(self.null_member_pointers(ty, &mut data));
        crate::compat::cpp_try!(PreserveStaticOffsets(
            &mut data,
            self.program_.pointer_type().pointer_bytes() as u8
        ));
        // A zero-sized aggregate keeps its logical layout but needs a
        // positive backing span when serialized.
        if data.items.is_empty() {
            crate::compat::cpp_try!(ProgramLowering::append_zero(1, &mut data));
        }
        global.typed = false;
        global.init = GlobalInit::Data;
        crate::compat::cpp_try!(self.program_.with_data_items_mut(|items| {
            global.first_item = items.len() as u32;
            global.item_count = data.items.len() as u32;
            if items.is_empty() {
                vector::swap(items, &mut data.items);
                Ok(())
            } else {
                vector::insert_copy(items, &data.items)
            }
        }));

        Ok(StaticOutcome {
            dynamic,
            table_only,
            evaluated,
        })
    }

    pub fn evaluated_data(
        &self,
        variable: &'u VariableEntity,
        initializer: Option<RefNode<'u, Initializer>>,
        recorded: Option<&'u ConstValue>,
        nonconstant: bool,
        out: &mut StaticData,
        location: u32,
    ) -> Result<bool, SymbolFailure> {
        out.items.clear();
        let ty = variable.base.r#type.get().must();
        if self.analyzer().c_source()
            && recorded.is_none()
            && let Some(single) = initializer.and_then(SingleInitializer)
        {
            let checked = self.analyzer().checked_c_static_value(single);
            if let Some(checked) = checked
                && ptr::eq(
                    checked.r#type().must().unqualified_type(),
                    ty.unqualified_type(),
                )
            {
                return self.constant_data(ty, checked, out, location);
            }
        }
        let value = if recorded.is_some() {
            recorded
        } else if nonconstant || variable.is_thread_local().get() {
            None
        } else {
            crate::compat::cpp_try!(self.initialization_value(variable, initializer,))
        };
        Ok(match value {
            Some(value) => crate::compat::cpp_try!(self.constant_data(ty, value, out, location,)),
            None => false,
        })
    }
}

impl ProgramLowering<'_> {
    pub fn flush_bits(
        bits: &mut Vec<u8>,
        position: &mut u64,
        out: &mut StaticData,
    ) -> Result<(), BadAlloc> {
        if bits.is_empty() {
            return Ok(());
        }
        let mut value = 0u64;
        for i in (0..bits.len()).rev() {
            value = value.wrapping_shl(8) | bits[i] as u64;
        }
        let item = DataItem {
            kind: DataItemKind::Scalar,
            r#type: Type::scalar(match bits.len() {
                1 => TypeKind::U8,
                2 => TypeKind::U16,
                4 => TypeKind::U32,
                _ => TypeKind::I64,
            }),
            constant: IntegerConstant(value),
            address: 0,
            amount: 0,
        };
        crate::compat::cpp_try!(Self::append_item(&item, out));
        *position = position.wrapping_add(bits.len() as u64);
        bits.clear();
        Ok(())
    }
}

impl ProgramLowering<'_> {
    pub fn zero_value_initialized(ty: &SemanticType, depth: u32) -> bool {
        Self::zero_initialized(ty, depth)
    }

    fn zero_initialized(mut ty: &SemanticType, depth: u32) -> bool {
        while let Some(element) = ty.array_element() {
            ty = element;
        }
        let cls = if ty.is_reference() {
            None
        } else {
            ty.unqualified_type().class_entity()
        };
        let Some(cls) = cls else {
            return true;
        };
        if !super::aggregates_h::IsAggregateClass(cls) {
            return cls
                .default_constructor
                .get()
                .is_some_and(|ctor| ctor.trivial.get());
        }
        if depth > 64 {
            return false;
        }
        let mut base = cls.bases.get();
        while let Some(record) = base {
            if !Self::zero_initialized(record.entity().r#type.get().must(), depth.wrapping_add(1)) {
                return false;
            }
            base = record.next.get();
        }
        let mut member = cls.members.get();
        while let Some(record) = member {
            if let Some(variable) = record.variable.get_as::<VariableEntity>()
                && (!variable.member_initializer.is_null() || {
                    let ty = variable.base.r#type.get().must();
                    !ty.is_reference() && !Self::zero_initialized(ty, depth.wrapping_add(1))
                })
            {
                return false;
            }
            member = record.next.get();
        }
        true
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn missing_element(
        &self,
        ty: &'u SemanticType,
        member: bool,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        if !ProgramLowering::zero_initialized(ty, 0) {
            return Ok(false);
        }
        if ty.kind == SemanticKind::Array {
            let size = crate::compat::cpp_try!(self.size_of(ty, 0));
            crate::compat::cpp_try!(ProgramLowering::append_zero(size, out));
            return Ok(true);
        }
        let cls = if ty.is_reference() {
            None
        } else {
            ClassOfRef(ty)
        };
        if let Some(cls) = cls
            && super::aggregates_h::IsAggregateClass(cls)
        {
            let mut next = 0;
            return self.static_aggregate(ty, None, &mut next, out, None, false);
        }
        if ((!member && (IsArithmetic(ty) || ty.unqualified_type().kind == SemanticKind::Enum))
            || (member && IsFloating(ty)))
            && SoftFloatOf(ty) == SoftFloat::None
        {
            let mut item = zero_data_item();
            item.kind = DataItemKind::Scalar;
            item.r#type = crate::compat::cpp_try!(self.storage_type(ty));
            if item.r#type.is_float() {
                item.constant.kind = ValueKind::Float;
                item.constant.float_kind = item.r#type.kind();
                item.constant.bits = crate::compat::cpp_try!(float_literal(
                    item.r#type.kind(),
                    LongDouble::from_unsigned(0),
                ));
            } else {
                item.constant = IntegerConstant(0);
            }
            crate::compat::cpp_try!(ProgramLowering::append_item(&item, out));
            return Ok(true);
        }
        crate::compat::cpp_try!(ProgramLowering::append_zero(
            crate::compat::cpp_try!(self.size_of(ty, 0)),
            out,
        ));
        Ok(true)
    }
}

#[path = "global_lowering/static_values.rs"]
mod static_values;
use static_values::{FloatingArithmetic, IsBaseClass};
#[path = "global_lowering/static_initialization.rs"]
mod static_initialization;
