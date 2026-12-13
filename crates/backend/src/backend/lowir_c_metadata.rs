//! Translation of dev/src/backend/lowir_c_metadata.cpp.
use super::allocation_cpp::Error;
use super::backend_lowir_c_module_cpp::{r#type, valid_type};
use super::backend_lowir_c_module_h::{CppgmLowir, ErrorText, Text};
use super::ir_symbol_model_h::{self as ir, MetadataKey};
use super::lowir_argument_facts_cpp::{
    valid_aggregate_shape, valid_object_classes, valid_this_return,
};
use super::lowir_interface_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::{Type, TypeKind};
use super::target_model_h::Target;
use crate::compat::vector;
fn shape(element: u8, count: u16) -> ir::AggregateShape {
    ir::AggregateShape {
        element: ir::AggregateElement(element),
        count,
        reserved: 0,
    }
}
fn parameter_problem(
    input: &CppgmParameter,
    index: u32,
    result: Type,
    target: Target,
) -> Option<&'static [u8]> {
    if !valid_type(input.r#type, target) || r#type(input.r#type).is_void() {
        return Some(b"invalid parameter type");
    }
    let t = r#type(input.r#type);
    if input.reserved != 0
        || u32::from(input.pass) >= ir::kParamPassingModeCount
        || u32::from(input.alias) >= ir::kParamAliasModeCount
    {
        return Some(b"invalid parameter metadata");
    }
    if input.pass != ir::PPM_DIRECT.0 && !t.is_pointer() {
        return Some(b"non-direct passing requires ptr");
    }
    if input.alias != ir::PALM_DEFAULT.0 && !t.is_pointer() {
        return Some(b"alias metadata requires ptr");
    }
    if input.object_bytes != 0 && !t.is_pointer() {
        return Some(b"object_bytes metadata requires ptr");
    }
    if !valid_aggregate_shape(t, shape(input.shape_element, input.shape_count)) {
        return Some(b"invalid aggregate parameter shape");
    }
    if !valid_object_classes(t, input.classes, target) {
        return Some(b"invalid classes metadata");
    }
    if input.pass == ir::PPM_INDIRECT_RESULT.0 && (index != 0 || !result.is_void()) {
        return Some(b"invalid indirect result parameter");
    }
    if input.alias == ir::PALM_EXCLUSIVE_RESULT.0
        && (input.pass != ir::PPM_INDIRECT_RESULT.0 || input.object_bytes == 0)
    {
        return Some(b"exclusive result alias requires bounded indirect result storage");
    }
    None
}
fn boundary_problem(
    result: CppgmType,
    input: &CppgmBoundary,
    target: Target,
) -> Option<&'static [u8]> {
    let facts = (CPPGM_BOUNDARY_REPEATABLE
        | CPPGM_BOUNDARY_NOALIAS_RESULT
        | CPPGM_BOUNDARY_THIS_RETURN) as u8;
    if !valid_type(result, target) {
        return Some(b"invalid signature");
    }
    if u32::from(input.arity) >= ir::kCallArityModeCount
        || u32::from(input.effects) >= ir::kCallEffectsModeCount
        || u32::from(input.unwind) >= ir::kCallUnwindModeCount
        || u32::from(input.returns) >= ir::kCallReturnModeCount
        || (input.facts & !facts) != 0
        || input.reserved != 0
        || input.reserved2 != 0
    {
        return Some(b"invalid boundary metadata");
    }
    if !valid_aggregate_shape(
        r#type(result),
        shape(input.result_shape_element, input.result_shape_count),
    ) {
        return Some(b"invalid aggregate result shape");
    }
    if !valid_object_classes(r#type(result), input.result_classes, target) {
        return Some(b"invalid result_classes metadata");
    }
    None
}
fn section_name(name: &[u8]) -> bool {
    for &c in name {
        if !(c.is_ascii_digit()
            || c.is_ascii_lowercase()
            || c.is_ascii_uppercase()
            || c == b'_'
            || c == b'.')
        {
            return false;
        }
    }
    true
}
// Raw receivers retain legal aliases into the handle as well as its body pools.
impl CppgmLowir {
    pub fn boundary(
        &mut self,
        error: &mut ErrorText<'_>,
        mut result: CppgmType,
        parameters: Option<&[CppgmParameter]>,
        count: u32,
        stated: Option<&CppgmBoundary>,
    ) -> Result<u32, Error> {
        {
            if !self.ready(error) {
                return Ok(CPPGM_NO_ID);
            }
            let mut input = match stated {
                None => CppgmBoundary::default(),
                Some(stated) => *stated,
            };
            let result_record = Self::resolve_record(&self.records, &mut result);
            input.result_classes =
                Self::record_classes(&self.records, result_record, input.result_classes);
            let mut resolved = Vec::new();
            let mut parameter_record = Vec::new();
            if let Some(parameters) = parameters {
                vector::assign_copy(&mut resolved, parameters)?;
            }
            for parameter in &mut resolved {
                let record = Self::resolve_record(&self.records, &mut parameter.r#type);
                vector::push(&mut parameter_record, record)?;
                if parameter.pass == ir::PPM_DIRECT.0 {
                    parameter.classes =
                        Self::record_classes(&self.records, record, parameter.classes);
                }
            }
            let target = self.program.target;
            let mut problem = if count != 0 && parameters.is_none() {
                Some(&b"invalid signature"[..])
            } else {
                boundary_problem(result, &input, target)
            };
            let mut i = 0;
            while problem.is_none() && i < count {
                problem = parameter_problem(&resolved[i as usize], i, r#type(result), target);
                i += 1;
            }
            if let Some(problem) = problem {
                Self::fail(error, problem);
                return Ok(CPPGM_NO_ID);
            }
            let signature = Signature {
                result: r#type(result),
                first_parameter: self.program.parameters.len() as u32,
                parameter_count: count,
                boundary: ir::FunctionBoundaryMetadata {
                    arity: ir::CallArityMode(input.arity),
                    effects: ir::CallEffectsMode(input.effects),
                    unwind: ir::CallUnwindMode(input.unwind),
                    returns: ir::CallReturnMode(input.returns),
                    repeatable: input.facts & CPPGM_BOUNDARY_REPEATABLE as u8 != 0,
                    noalias_result: input.facts & CPPGM_BOUNDARY_NOALIAS_RESULT as u8 != 0,
                    this_return: input.facts & CPPGM_BOUNDARY_THIS_RETURN as u8 != 0,
                    result_classes: input.result_classes,
                    result_shape: Self::record_shape(
                        &self.records,
                        result_record,
                        shape(input.result_shape_element, input.result_shape_count),
                    ),
                },
            };
            for i in 0..count as usize {
                let from = &resolved[i];
                let record = parameter_record[i];
                let parameter = Parameter {
                    name: 0,
                    r#type: r#type(from.r#type),
                    metadata: ir::ParameterMetadata {
                        pass: ir::ParamPassingMode(from.pass),
                        alias: ir::ParamAliasMode(from.alias),
                        classes: from.classes,
                        shape: Self::record_shape(
                            &self.records,
                            record,
                            shape(from.shape_element, from.shape_count),
                        ),
                        object_bytes: from.object_bytes,
                    },
                };
                let index = self.program.parameters.len() as u32;
                Self::note_parameter_record(&mut self.parameter_records, index, record)?;
                vector::push(&mut self.program.parameters, parameter)?;
            }
            if !valid_this_return(&self.program, &signature) {
                Self::fail(error, b"this_return requires a void boundary with a first pointer parameter on a supporting target");
                return Ok(CPPGM_NO_ID);
            }
            Ok(self.program.add_signature(&signature)?)
        }
    }
    pub fn symbol_fact(
        &mut self,
        error: &mut ErrorText<'_>,
        id: u32,
        key_number: u32,
        value: u32,
    ) -> bool {
        {
            if !self.ready(error) {
                return false;
            }
            if id as usize >= self.program.symbols.len()
                || self.program.symbols[id as usize].kind == SymbolKind::Unresolved
            {
                return Self::fail(
                    error,
                    b"symbol metadata requires a declared function or global",
                );
            }
            let key = MetadataKey(key_number as u8);
            if key_number >= ir::kMetadataKeyCount || !ir::is_symbol_key(key) {
                return Self::fail(error, b"unknown symbol metadata");
            }
            let on_global = is_global_kind(self.program.symbols[id as usize].kind);
            match key {
                MetadataKey::Storage => {
                    if !on_global {
                        return Self::fail(error, b"storage metadata on non-global");
                    }
                    if value >= ir::kGlobalStorageModeCount {
                        return Self::fail(error, b"invalid global storage metadata");
                    }
                    self.program.symbols[id as usize].metadata.facts.storage =
                        ir::GlobalStorageMode(value as u8);
                    return true;
                }
                MetadataKey::Role => {
                    if value >= ir::kSymbolRoleCount {
                        return Self::fail(error, b"invalid symbol role");
                    }
                    if value != ir::SR_NONE.0 as u32
                        && ir::is_global_role(ir::SymbolRole(value as u8)) != on_global
                    {
                        return Self::fail(
                            error,
                            if on_global {
                                b"function role on global"
                            } else {
                                b"invalid symbol role"
                            },
                        );
                    }
                    self.program.symbols[id as usize].metadata.facts.role =
                        ir::SymbolRole(value as u8);
                    return true;
                }
                MetadataKey::Linkage => {
                    if value >= ir::kLanguageLinkageModeCount {
                        return Self::fail(error, b"invalid linkage metadata");
                    }
                    self.program.symbols[id as usize].metadata.facts.linkage =
                        ir::LanguageLinkageMode(value as u8);
                    return true;
                }
                MetadataKey::Binding => {
                    if value >= ir::kSymbolBindingModeCount {
                        return Self::fail(error, b"invalid binding metadata");
                    }
                    self.program.symbols[id as usize].metadata.facts.binding =
                        ir::SymbolBindingMode(value as u8);
                    return true;
                }
                MetadataKey::Visibility => {
                    if value >= ir::kSymbolVisibilityCount {
                        return Self::fail(error, b"invalid symbol visibility");
                    }
                    self.program.symbols[id as usize].metadata.facts.visibility =
                        ir::SymbolVisibility(value as u8);
                    return true;
                }
                MetadataKey::NoBuiltin => {
                    if on_global {
                        return Self::fail(error, b"no_builtin metadata requires a function");
                    }
                    if value > 1 {
                        return Self::fail(error, b"no_builtin metadata is 1 or 0");
                    }
                    self.program.symbols[id as usize].metadata.facts.no_builtin = value != 0;
                    return true;
                }
                MetadataKey::TlsFor => {
                    if on_global {
                        return Self::fail(error, b"tls_for metadata requires a function");
                    }
                    if value != CPPGM_NO_ID && value as usize >= self.program.symbols.len() {
                        return Self::fail(error, b"invalid tls_for target");
                    }
                    self.program.symbols[id as usize].metadata.tls_for = value;
                    return true;
                }
                MetadataKey::Section | MetadataKey::Object => {
                    return Self::fail(
                        error,
                        b"this symbol metadata is a name: use cppgm_lowir_symbol_name",
                    );
                }
                _ => {}
            }
            if on_global
                && (key == MetadataKey::ForceInline
                    || key == MetadataKey::InlineHint
                    || key == MetadataKey::NoInline
                    || key == MetadataKey::Cold)
            {
                return Self::fail(error, b"this symbol metadata requires a function");
            }
            if value > 1 {
                return Self::fail(error, b"a symbol flag is 1 or 0");
            }
            let flag = ir::symbol_flag_of(key);
            let flags = &mut self.program.symbols[id as usize].metadata.facts.flags;
            *flags = if value != 0 {
                *flags | flag
            } else {
                *flags & !flag
            };
            true
        }
    }
    pub fn symbol_name(
        &mut self,
        error: &mut ErrorText<'_>,
        id: u32,
        key: u32,
        name: Text<'_>,
    ) -> Result<bool, Error> {
        let length = name.length();
        {
            if !self.ready(error) {
                return Ok(false);
            }
            if id as usize >= self.program.symbols.len()
                || self.program.symbols[id as usize].kind == SymbolKind::Unresolved
            {
                return Ok(Self::fail(
                    error,
                    b"symbol metadata requires a declared function or global",
                ));
            }
            let object = key == MetadataKey::Object.0 as u32;
            if !object && key != MetadataKey::Section.0 as u32 {
                return Ok(Self::fail(error, b"unknown symbol name metadata"));
            }
            {
                if length != 0 && (name.is_null() || name.bytes(error).contains(&0)) {
                    return Ok(Self::fail(
                        error,
                        if object {
                            b"invalid object name"
                        } else {
                            b"invalid global section name"
                        },
                    ));
                }
                if object {
                    self.program.symbols[id as usize].metadata.object = if length != 0 {
                        self.program.intern_name(name.bytes(error))?
                    } else {
                        0
                    };
                    return Ok(true);
                }
                if !is_global_kind(self.program.symbols[id as usize].kind) {
                    return Ok(Self::fail(error, b"section metadata requires a global"));
                }
                if !section_name(name.bytes(error)) {
                    return Ok(Self::fail(error, b"invalid global section name"));
                }
                self.program.symbols[id as usize].metadata.section = if length != 0 {
                    self.program.intern_name(name.bytes(error))?
                } else {
                    0
                };
            }
            Ok(true)
        }
    }
    /// The function index of a defined function's body after
    /// cppgm_lowir_body_commit (the C++ returns the body pointer), or None.
    pub fn committed_body(program: &Program, symbol: u32) -> Option<usize> {
        if symbol as usize >= program.symbols.len()
            || program.symbols[symbol as usize].kind != SymbolKind::FunctionDefinition
        {
            return None;
        }
        let detail = program.symbols[symbol as usize].detail as usize;
        if program.functions[detail]
            .body
            .get()
            .is_some_and(|body| body.construction_state == 2)
        {
            Some(detail)
        } else {
            None
        }
    }
    pub fn argument_facts(
        &mut self,
        error: &mut ErrorText<'_>,
        symbol: u32,
        facts: Option<&[CppgmArgumentFact]>,
        count: u32,
    ) -> Result<bool, Error> {
        {
            if !self.ready(error) {
                return Ok(false);
            }
            let Some(body) = Self::committed_body(&self.program, symbol) else {
                return Ok(Self::fail(
                    error,
                    b"argument facts require a committed body",
                ));
            };
            if count != 0 && facts.is_none() {
                return Ok(Self::fail(error, b"null argument facts"));
            }
            let facts = facts.unwrap_or_default();
            let mut result = Vec::new();
            vector::reserve(&mut result, count as usize)?;
            {
                for i in 0..count {
                    let fact = &facts[i as usize];
                    let typed = fact.r#type != TypeKind::Void.0;
                    let shaped = fact.shape_element != 0;
                    if fact.reserved != 0
                        || fact.reserved2 != 0
                        || fact.r#type >= TypeKind::Obj.0
                        || u32::from(fact.shape_element) >= ir::kAggregateElementCount
                        || (typed && shaped)
                        || (!shaped && fact.shape_count != 0)
                        || (fact.classes == 0 && !typed && !shaped)
                    {
                        return Ok(Self::fail(error, b"invalid argument fact"));
                    }
                    if shaped {
                        vector::push(
                            &mut result,
                            ArgumentFacts::with_shape(
                                fact.instruction,
                                fact.argument,
                                fact.classes,
                                shape(fact.shape_element, fact.shape_count),
                            ),
                        )?;
                    } else {
                        vector::push(
                            &mut result,
                            ArgumentFacts::new(
                                fact.instruction,
                                fact.argument,
                                fact.classes,
                                TypeKind(fact.r#type),
                            ),
                        )?;
                    }
                }
                let body = self.program.functions[body]
                    .body
                    .get_mut()
                    .expect("committed body");
                std::mem::swap(&mut body.argument_facts, &mut result);
            }
            Ok(true)
        }
    }
}
