//! Translation of dev/src/lowir/exercises.cpp.

use super::lowir_builder_h::FunctionBuilder;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_name_table_h::{NameId, NameTable};
use super::lowir_program_h::{Parameter, Program, Signature, SymbolKind};
use super::lowir_types_h::{BinaryOp, Type, TypeKind};
use crate::body_loan::DetachedFunctionBody;
use crate::compat::byte_string::ByteString;
use crate::compat::{BadAlloc, vector};
use std::ffi::CStr;

// Type::scalar has no side effects: its pinned bitfield representation has
// only the low kind byte set. Rust cannot call that non-const method here.
const kI64: Type = Type(TypeKind::I64.0 as u64);
const kPtr: Type = Type(TypeKind::Ptr.0 as u64);
const kVoid: Type = Type(TypeKind::Void.0 as u64);

struct ParameterSpec {
    name: &'static CStr,
    r#type: Type,
}

/// The C++ takes the Program and interns into its names; the table is
/// passed so a builder can supply it while it holds the program.
fn intern(names: &mut NameTable, text: &CStr) -> Result<NameId, BadAlloc> {
    names.intern_bytes(text.to_bytes())
}

fn add_signature(
    names: &mut NameTable,
    output_parameters: &mut Vec<Parameter>,
    signatures: &mut Vec<Signature>,
    parameters: &[ParameterSpec],
    count: u32,
    result: Type,
) -> Result<SignatureId, BadAlloc> {
    let signature = Signature {
        first_parameter: output_parameters.len() as u32,
        parameter_count: count,
        result,
        boundary: Default::default(),
    };
    for i in 0..count {
        let parameter = Parameter {
            metadata: Default::default(),
            name: crate::compat::cpp_try!(intern(names, parameters[i as usize].name,)),
            r#type: parameters[i as usize].r#type,
        };
        crate::compat::cpp_try!(vector::push(output_parameters, parameter));
    }
    Program::append_signature(signatures, &signature)
}

fn define_function(
    program: &mut Program,
    name: &CStr,
    parameters: &[ParameterSpec],
    count: u32,
    result: Type,
) -> Result<SymbolId, BadAlloc> {
    let name = crate::compat::cpp_try!(intern(&mut program.names, name));
    let symbol = crate::compat::cpp_try!(program.symbol_for(name));
    let signature = crate::compat::cpp_try!(add_signature(
        &mut program.names,
        &mut program.parameters,
        &mut program.signatures,
        parameters,
        count,
        result,
    ));
    crate::compat::cpp_try!(program.declare_function(
        symbol,
        SymbolKind::FunctionDefinition,
        signature,
    ));
    Ok(symbol)
}

fn begin_entry(builder: &mut FunctionBuilder) -> Result<BlockId, BadAlloc> {
    let name = crate::compat::cpp_try!(builder.intern_name(c"entry".to_bytes()));
    let entry = crate::compat::cpp_try!(builder.add_block(name, BlockKind::Plain));
    crate::compat::cpp_try!(builder.place_block(entry));
    builder.set_insertion_block(entry);
    Ok(entry)
}

fn build_sum(program: &mut Program) -> Result<(), BadAlloc> {
    let parameters = [ParameterSpec {
        name: c"n",
        r#type: kI64,
    }];
    let function =
        crate::compat::cpp_try!(define_function(program, c"sum_to", &parameters, 1, kI64));
    let mut detached = DetachedFunctionBody::open(program, function);
    let mut builder = crate::compat::cpp_try!(detached.builder());
    crate::compat::cpp_try!(begin_entry(&mut builder));
    let n = Value::temp(builder.parameter(0));
    // The pinned host evaluates the name argument before integer(1)/(2).
    // Bind those demands explicitly to avoid overlapping Rust receiver borrows.
    let name = crate::compat::cpp_try!(builder.intern_name(c"n_plus_one".to_bytes()));
    let one = crate::compat::cpp_try!(builder.integer(1));
    let next = crate::compat::cpp_try!(builder.binary(BinaryOp::Add, kI64, n, one, name));
    let name = crate::compat::cpp_try!(builder.intern_name(c"product".to_bytes()));
    let product =
        crate::compat::cpp_try!(builder.binary(BinaryOp::Mul, kI64, n, Value::temp(next), name,));
    let name = crate::compat::cpp_try!(builder.intern_name(c"sum".to_bytes()));
    let two = crate::compat::cpp_try!(builder.integer(2));
    let sum = crate::compat::cpp_try!(builder.binary(
        BinaryOp::UDiv,
        kI64,
        Value::temp(product),
        two,
        name,
    ));
    builder.ret(kI64, Value::temp(sum))
}

fn build_swap(program: &mut Program) -> Result<(), BadAlloc> {
    let parameters = [
        ParameterSpec {
            name: c"left",
            r#type: kPtr,
        },
        ParameterSpec {
            name: c"right",
            r#type: kPtr,
        },
    ];
    let function = crate::compat::cpp_try!(define_function(
        program,
        c"swap_values",
        &parameters,
        2,
        kVoid,
    ));
    let mut detached = DetachedFunctionBody::open(program, function);
    let mut builder = crate::compat::cpp_try!(detached.builder());
    crate::compat::cpp_try!(begin_entry(&mut builder));
    let left = Value::temp(builder.parameter(0));
    let right = Value::temp(builder.parameter(1));
    let name = crate::compat::cpp_try!(builder.intern_name(c"left_value".to_bytes()));
    let left_value = crate::compat::cpp_try!(builder.load(kI64, left, name));
    let name = crate::compat::cpp_try!(builder.intern_name(c"right_value".to_bytes()));
    let right_value = crate::compat::cpp_try!(builder.load(kI64, right, name));
    crate::compat::cpp_try!(builder.store(kI64, Value::temp(right_value), left));
    crate::compat::cpp_try!(builder.store(kI64, Value::temp(left_value), right));
    builder.ret(kVoid, Value::none())
}

fn build_call(program: &mut Program) -> Result<(), BadAlloc> {
    let parameters = [
        ParameterSpec {
            name: c"fn",
            r#type: kPtr,
        },
        ParameterSpec {
            name: c"x",
            r#type: kI64,
        },
    ];
    let function = crate::compat::cpp_try!(define_function(
        program,
        c"call_twice",
        &parameters,
        2,
        kI64,
    ));
    let mut detached = DetachedFunctionBody::open(program, function);
    let mut builder = crate::compat::cpp_try!(detached.builder());
    crate::compat::cpp_try!(begin_entry(&mut builder));
    let callee_parameters = [ParameterSpec {
        name: c"value",
        r#type: kI64,
    }];
    let (names, parameters, signatures) = builder.signature_tables();
    let callee = crate::compat::cpp_try!(add_signature(
        names,
        parameters,
        signatures,
        &callee_parameters,
        1,
        kI64,
    ));
    let function = Value::temp(builder.parameter(0));
    let x = Value::temp(builder.parameter(1));
    let name = crate::compat::cpp_try!(builder.intern_name(c"first".to_bytes()));
    let first = crate::compat::cpp_try!(builder.call(
        kI64,
        function,
        std::slice::from_ref(&x),
        callee,
        name,
        0
    ));
    let first_value = Value::temp(first);
    let name = crate::compat::cpp_try!(builder.intern_name(c"second".to_bytes()));
    let second = crate::compat::cpp_try!(builder.call(
        kI64,
        function,
        std::slice::from_ref(&first_value),
        callee,
        name,
        0,
    ));
    builder.ret(kI64, Value::temp(second))
}

pub fn build_exercise(program: &mut Program, exercise: &ByteString) -> Result<bool, BadAlloc> {
    if exercise.as_bytes() == b"sum" {
        crate::compat::cpp_try!(build_sum(program));
    } else if exercise.as_bytes() == b"swap" {
        crate::compat::cpp_try!(build_swap(program));
    } else if exercise.as_bytes() == b"call" {
        crate::compat::cpp_try!(build_call(program));
    } else {
        return Ok(false);
    }
    Ok(true)
}
