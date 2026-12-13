//! Translation of dev/src/machine/wide_helpers.cpp.
use super::{
    ir_symbol_model_h::{CUM_NO, LLM_C, SBM_STRONG},
    lowir_builder_cpp::make_instruction,
    lowir_instruction_h::{Instruction, SymbolId, Value, convert_source_type, kNoId},
    lowir_program_h::{FunctionBody, Parameter, Program, Signature, SymbolKind},
    lowir_types_h::{BinaryOp, ConvertOp, Opcode, Type, TypeKind, is_conversion},
    target_model_h::{Target, is_aarch64, is_wasm},
};
use crate::compat::{
    byte_string::{ByteString, StringError},
    ordered_map::OrderedMap,
    vector,
};

#[derive(Clone, Copy)]
struct Helper {
    name: Option<&'static [u8]>,
    argument: Type,
    count: u32,
}

fn helper_for(inst: &Instruction, native_multiply: bool) -> Helper {
    let wide = Type::scalar(TypeKind::I128);
    if inst.op == Opcode::Binary && inst.r#type == wide {
        let name: Option<&[u8]> = match BinaryOp(inst.sub) {
            BinaryOp::Mul => {
                if native_multiply {
                    None
                } else {
                    Some(b"__multi3")
                }
            }
            BinaryOp::Div => Some(b"__divti3"),
            BinaryOp::UDiv => Some(b"__udivti3"),
            BinaryOp::Mod => Some(b"__modti3"),
            BinaryOp::UMod => Some(b"__umodti3"),
            _ => None,
        };
        return Helper {
            name,
            argument: wide,
            count: 2,
        };
    }
    if !is_conversion(inst.op) {
        return Helper {
            name: None,
            argument: wide,
            count: 0,
        };
    }
    let from = convert_source_type(inst);
    let conversion = ConvertOp(inst.sub);
    if from == wide && (inst.r#type.kind() == TypeKind::F32 || inst.r#type.kind() == TypeKind::F64)
    {
        let single = inst.r#type.kind() == TypeKind::F32;
        let name: &[u8] = if conversion == ConvertOp::UIToFP {
            if single {
                b"__floatuntisf"
            } else {
                b"__floatuntidf"
            }
        } else if single {
            b"__floattisf"
        } else {
            b"__floattidf"
        };
        return Helper {
            name: Some(name),
            argument: wide,
            count: 1,
        };
    }
    if inst.r#type == wide && (from.kind() == TypeKind::F32 || from.kind() == TypeKind::F64) {
        let single = from.kind() == TypeKind::F32;
        let name: &[u8] = if conversion == ConvertOp::FPToUI {
            if single {
                b"__fixunssfti"
            } else {
                b"__fixunsdfti"
            }
        } else if single {
            b"__fixsfti"
        } else {
            b"__fixdfti"
        };
        return Helper {
            name: Some(name),
            argument: from,
            count: 1,
        };
    }
    Helper {
        name: None,
        argument: wide,
        count: 0,
    }
}

fn declare_helper(
    program: &mut Program,
    helper: Helper,
    result: Type,
) -> Result<SymbolId, StringError> {
    let name = helper.name.unwrap();
    let mut internal = ByteString::from_bytes(if is_wasm(program.target) {
        b"__cppgm_wasm_runtime_"
    } else {
        b"__cppgm_aarch64_runtime_"
    })?;
    internal.append(name)?;
    let internal_name = program.intern_name(internal.as_bytes())?;
    let symbol = program.symbol_for(internal_name)?;
    if program.symbols[symbol as usize].kind != SymbolKind::Unresolved {
        return Ok(kNoId);
    }
    let mut signature = Signature {
        first_parameter: program.parameters.len() as u32,
        parameter_count: helper.count,
        result,
        boundary: Default::default(),
    };
    signature.boundary.unwind = CUM_NO;
    for _ in 0..helper.count {
        vector::push(
            &mut program.parameters,
            Parameter {
                r#type: helper.argument,
                name: 0,
                metadata: Default::default(),
            },
        )?;
    }
    let signature = program.add_signature(&signature)?;
    program.declare_function(symbol, SymbolKind::FunctionDeclaration, signature)?;
    let metadata = &mut program.symbols[symbol as usize].metadata;
    metadata.facts.linkage = LLM_C;
    metadata.facts.binding = SBM_STRONG;
    program.symbols[symbol as usize].metadata.object = program.intern_name(name)?;
    Ok(symbol)
}

fn install_helper_call(
    inst: &mut Instruction,
    operands: &mut Vec<Value>,
    count: u32,
    symbol: SymbolId,
) -> Result<(), StringError> {
    let first = operands.len() as u32;
    for i in 0..count as usize {
        vector::push(operands, inst.ops[i])?;
    }
    let mut call = make_instruction(Opcode::Call, inst.r#type);
    call.ops[0] = Value::symbol(symbol);
    call.extra_first = first;
    call.extra_count = count;
    call.result = inst.result;
    call.next = inst.next;
    call.location = inst.location;
    *inst = call;
    Ok(())
}

struct MissingHelper {
    block: usize,
    inst: u32,
    helper: Helper,
    result: Type,
}

enum WideScan {
    Complete,
    Need(MissingHelper),
    Conflict,
}

// Cache hits only need the body. Suspend a miss before the demand that may
// grow Program's function table, then resume at the same instruction.
fn lower_wide_body(
    body: &mut FunctionBody,
    helpers: &OrderedMap<ByteString, SymbolId>,
    target: Target,
    start: usize,
    mut next: Option<u32>,
) -> Result<WideScan, StringError> {
    for (block, &id) in body.layout.iter().enumerate().skip(start) {
        let mut i = next
            .take()
            .unwrap_or_else(|| body.blocks[id as usize].first);
        while i != kNoId {
            let inst = &mut body.instructions[i as usize];
            let helper = helper_for(inst, is_aarch64(target));
            if let Some(name) = helper.name {
                // C++ find's std::string conversion is a separate temporary.
                let found = {
                    let lookup = ByteString::from_bytes(name)?;
                    helpers.find_ref_by(|key| key.cmp(&lookup)).copied()
                };
                let Some(symbol) = found else {
                    return Ok(WideScan::Need(MissingHelper {
                        block,
                        inst: i,
                        helper,
                        result: inst.r#type,
                    }));
                };
                if symbol == kNoId {
                    return Ok(WideScan::Conflict);
                }
                install_helper_call(inst, &mut body.operands, helper.count, symbol)?;
            }
            i = inst.next;
        }
    }
    Ok(WideScan::Complete)
}

pub fn legalize_wide_helpers(program: &mut Program) -> Result<bool, StringError> {
    let mut helpers = OrderedMap::<ByteString, SymbolId>::new();
    let functions = program.functions.len();
    for f in 0..functions {
        let Some(mut body) = program.functions[f].body.get_mut() else {
            continue;
        };
        let mut block = 0;
        let mut next = None;
        loop {
            let demand = match lower_wide_body(body, &helpers, program.target, block, next)? {
                WideScan::Need(demand) => demand,
                WideScan::Complete => break,
                WideScan::Conflict => return Ok(false),
            };
            let symbol = declare_helper(program, demand.helper, demand.result)?;
            let key = ByteString::from_bytes(demand.helper.name.unwrap())?;
            helpers.emplace_owned(key, symbol)?;
            if symbol == kNoId {
                return Ok(false);
            }
            // Declaring a helper only appends records. Reborrow the existing
            // body once the function vector has stopped moving.
            body = program.functions[f]
                .body
                .get_mut()
                .expect("retained definition");
            let inst = &mut body.instructions[demand.inst as usize];
            install_helper_call(inst, &mut body.operands, demand.helper.count, symbol)?;
            block = demand.block;
            next = Some(inst.next);
        }
    }
    Ok(true)
}
