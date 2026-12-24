use crate::compat::long_double::LongDouble;
use crate::compat::vector;
use crate::compat::{BadAlloc, u32_map::UnorderedU32Map};
use crate::ir_symbol_model_h::{SBM_INTERNAL, SBM_WEAK};
use crate::lowir_instruction_h::Constant;
use crate::lowir_instruction_h::kNoId;
use crate::lowir_literals_h::{float_literal, float_value};
use crate::lowir_program_h::{
    DataItem, Global, Program, SymbolKind, is_function_kind, is_global_kind,
};
use crate::lowir_types_h::{
    DataItemKind, GlobalInit, Type, TypeKind, ValueKind, data_alignment, storage_bytes,
};
use crate::machine_global_data_h::GlobalAddress;

pub fn object_identities(program: &Program, canonical: &mut Vec<u32>) -> Result<u32, BadAlloc> {
    vector::assign(canonical, program.symbols.len(), kNoId)?;
    let mut external = UnorderedU32Map::new();
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        if !is_global_kind(symbol.kind) && !is_function_kind(symbol.kind) {
            continue;
        }
        canonical[id as usize] = id;
        if symbol.metadata.facts.binding == SBM_INTERNAL {
            continue;
        }
        let name = if symbol.metadata.object != 0 {
            symbol.metadata.object
        } else {
            symbol.name
        };
        let (selected, inserted) = external.emplace(name, id)?;
        if inserted {
            continue;
        }
        let previous = &program.symbols[*selected as usize];
        if is_function_kind(symbol.kind) != is_function_kind(previous.kind) {
            return Ok(id);
        }
        let defined = symbol.kind == SymbolKind::GlobalDefinition
            || symbol.kind == SymbolKind::FunctionDefinition;
        let prior_defined = previous.kind == SymbolKind::GlobalDefinition
            || previous.kind == SymbolKind::FunctionDefinition;
        let weak = symbol.metadata.facts.binding == SBM_WEAK;
        let prior_weak = previous.metadata.facts.binding == SBM_WEAK;
        if defined && prior_defined && !weak && !prior_weak {
            return Ok(id);
        }
        if (defined && !prior_defined) || (defined == prior_defined && prior_weak && !weak) {
            *selected = id;
        }
    }
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        if (is_global_kind(symbol.kind) || is_function_kind(symbol.kind))
            && symbol.metadata.facts.binding != SBM_INTERNAL
        {
            canonical[id as usize] = external
                .find(&if symbol.metadata.object != 0 {
                    symbol.metadata.object
                } else {
                    symbol.name
                })
                .unwrap();
        }
    }
    Ok(kNoId)
}

fn item_align(r#type: Type) -> u32 {
    let align = data_alignment(r#type);
    if align > 16 { 16 } else { align }
}

// Rust's bounded slice replaces the source's temporary output pointer. No
// storage is owned here, and only the source-selected bytes are overwritten.
fn write_constant(out: &mut [u8], r#type: Type, c: &Constant) -> Result<(), BadAlloc> {
    let mut bits = c.bits;
    if r#type.is_float() {
        if c.kind != ValueKind::Float || c.float_kind != r#type.kind() {
            let value = if c.kind == ValueKind::Float {
                crate::compat::cpp_try!(float_value(c.float_kind, &c.bits))
            } else {
                LongDouble::from_signed(c.bits.low as i64)
            };
            bits = crate::compat::cpp_try!(float_literal(r#type.kind(), value));
        }
        let low_bytes = if r#type.kind() == TypeKind::F32 { 4 } else { 8 };
        for (k, output_byte) in out[..low_bytes].iter_mut().enumerate() {
            *output_byte = (bits.low >> (8 * k)) as u8;
        }
        if r#type.kind() == TypeKind::F80 {
            out[8] = bits.high as u8;
            out[9] = (bits.high >> 8) as u8;
        }
        return Ok(());
    }
    let bytes = storage_bytes(r#type) as u32;
    let mut k = 0;
    while k < bytes && k < 8 {
        out[k as usize] = (bits.low >> (8 * k)) as u8;
        k += 1;
    }
    for k in 8..bytes {
        out[k as usize] = (bits.high >> (8 * (k - 8))) as u8;
    }
    Ok(())
}

fn item_type(program: &Program, item: &DataItem) -> Type {
    if item.has_address() {
        program.pointer_type()
    } else {
        item.r#type
    }
}

fn constant_is_zero(r#type: Type, c: &Constant) -> Result<bool, BadAlloc> {
    let mut bytes = [0u8; 16];
    crate::compat::cpp_try!(write_constant(&mut bytes, r#type, c));
    for byte in bytes {
        if byte != 0 {
            return Ok(false);
        }
    }
    Ok(true)
}

pub fn global_size(program: &Program, g: &Global, align: &mut u32) -> u64 {
    if g.init != GlobalInit::Data {
        let r#type = if g.typed {
            g.r#type
        } else {
            program.pointer_type()
        };
        *align = item_align(r#type);
        return if storage_bytes(r#type) == 0 {
            8
        } else {
            storage_bytes(r#type)
        };
    }
    let mut size = 0u64;
    *align = 1;
    let mut typed = false;
    for i in 0..g.item_count {
        let item = &program.data_items[g.first_item.wrapping_add(i) as usize];
        if item.kind == DataItemKind::Zero {
            size = size.wrapping_add(item.amount as u64);
            continue;
        }
        let r#type = item_type(program, item);
        let a = item.placement_alignment(r#type).min(16) as u32;
        typed = true;
        if a > *align {
            *align = a;
        }
        size = ((size.wrapping_add(a as u64).wrapping_sub(1)) & !(a.wrapping_sub(1) as u64))
            .wrapping_add(storage_bytes(r#type));
    }
    if g.typed {
        let stated = data_alignment(g.r#type);
        if stated > *align {
            *align = stated;
        }
        if g.r#type.bytes() > size {
            size = g.r#type.bytes();
        }
    } else if !typed {
        *align = 16;
    }
    if size == 0 { 1 } else { size }
}

/// Extends a section's data with zeros to `size` bytes. A compiler with 32-bit
/// addresses can be asked for more than it can hold.
pub fn extend_data(data: &mut Vec<u8>, size: u64) -> Result<(), BadAlloc> {
    vector::resize(data, usize::try_from(size).map_err(|_| BadAlloc)?, 0)
}

pub fn write_global(
    program: &Program,
    g: &Global,
    out: &mut [u8],
    base: u64,
    addresses: &mut Vec<GlobalAddress>,
) -> Result<(), BadAlloc> {
    if g.init != GlobalInit::Data {
        let r#type = if g.typed {
            g.r#type
        } else {
            program.pointer_type()
        };
        if g.init == GlobalInit::Constant {
            crate::compat::cpp_try!(write_constant(
                &mut out[base as usize..],
                r#type,
                &g.constant
            ));
        } else if g.init == GlobalInit::Address {
            crate::compat::cpp_try!(vector::push(
                addresses,
                GlobalAddress {
                    offset: 0,
                    target: g.address,
                    addend: g.addend,
                },
            ));
        }
        return Ok(());
    }
    let mut at = 0u64;
    for i in 0..g.item_count {
        let item = &program.data_items[g.first_item.wrapping_add(i) as usize];
        if item.kind == DataItemKind::Zero {
            at = at.wrapping_add(item.amount as u64);
            continue;
        }
        let r#type = item_type(program, item);
        let a = item.placement_alignment(r#type).min(16) as u32;
        at = at.wrapping_add(a as u64).wrapping_sub(1) & !(a.wrapping_sub(1) as u64);
        if item.has_address() {
            crate::compat::cpp_try!(vector::push(
                addresses,
                GlobalAddress {
                    offset: at,
                    target: item.address,
                    addend: item.amount,
                },
            ));
        } else {
            crate::compat::cpp_try!(write_constant(
                &mut out[base.wrapping_add(at) as usize..],
                r#type,
                &item.constant,
            ));
        }
        at = at.wrapping_add(storage_bytes(r#type));
    }
    Ok(())
}

pub fn global_is_zero(program: &Program, g: &Global) -> Result<bool, BadAlloc> {
    match g.init {
        GlobalInit::Zero => Ok(true),
        GlobalInit::Constant => constant_is_zero(
            if g.typed {
                g.r#type
            } else {
                program.pointer_type()
            },
            &g.constant,
        ),
        GlobalInit::Data => {
            for i in 0..g.item_count {
                let item = &program.data_items[g.first_item.wrapping_add(i) as usize];
                if item.has_address()
                    || (item.kind == DataItemKind::Scalar
                        && !crate::compat::cpp_try!(constant_is_zero(item.r#type, &item.constant)))
                {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}

pub fn global_has_addresses(program: &Program, g: &Global) -> bool {
    if g.init == GlobalInit::Address {
        return true;
    }
    if g.init != GlobalInit::Data {
        return false;
    }
    for i in 0..g.item_count {
        if program.data_items[g.first_item.wrapping_add(i) as usize].has_address() {
            return true;
        }
    }
    false
}
