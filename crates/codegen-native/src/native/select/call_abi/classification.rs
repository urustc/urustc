//! Translation of dev/src/native/select/call_abi.cpp.
use crate::backend_error_h::BackendError;
use crate::call_abi_h::{ArgClass, ArgLayout, ArgPart, CallLayout};
use crate::compat::BadAlloc;
use crate::compat::vector;
use crate::ir_symbol_model_h::{
    EB_INTEGER, EB_NONE, EB_SSE, EB_SSEUP, OC_COMPLEX_X87, OC_MEMORY, OC_X87, eightbyte_class,
    object_vector_bytes,
};
use crate::lowir_object_classes_h::sysv_object_result_in_memory;
use crate::lowir_types_h::{Type, TypeKind};
use crate::mir_h::{RAX, RCX, RDX, Reg, XMM0, kArgGprs, kNoReg};

// The source functions can throw either bad_alloc or BackendError. Keep their
// identities distinct through Rust's explicit exception propagation.
// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum Error as ErrorKind {
        Allocation(BadAlloc),
        Backend(BackendError),
    }
}
impl From<BadAlloc> for Error {
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}
impl From<BackendError> for Error {
    fn from(error: BackendError) -> Self {
        Self::Backend(error)
    }
}

pub fn value_bytes(r#type: Type) -> Result<u32, Error> {
    Ok(match r#type.kind() {
        TypeKind::Void => 0,
        TypeKind::I1 | TypeKind::I8 | TypeKind::U8 => 1,
        TypeKind::I16 | TypeKind::U16 => 2,
        TypeKind::I32 | TypeKind::U32 | TypeKind::F32 => 4,
        TypeKind::I64 | TypeKind::F64 => 8,
        TypeKind::Ptr => r#type.pointer_bytes(),
        TypeKind::I128 | TypeKind::F80 | TypeKind::V128 => 16,
        TypeKind::Obj => {
            if r#type.bytes() > 0x7fff0000 {
                return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                    c"object larger than the 32-bit displacement range",
                ))
                .into());
            }
            r#type.bytes() as u32
        }
        _ => 8,
    })
}

pub fn value_align(r#type: Type) -> Result<u32, Error> {
    if r#type.kind() == TypeKind::Obj {
        return Ok(1u32 << r#type.align_log2());
    }
    let bytes = crate::compat::cpp_try!(value_bytes(r#type));
    Ok(if bytes == 0 { 1 } else { bytes })
}

fn add_part(
    layout: &mut CallLayout,
    reg: Reg,
    stack: i32,
    offset: u32,
    size: u32,
) -> Result<(), BadAlloc> {
    let part = ArgPart {
        reg,
        stack,
        offset,
        size,
    };
    vector::push(&mut layout.parts, part)
}

fn align_up(value: u32, align: u32) -> u32 {
    value.wrapping_add(align).wrapping_sub(1) & !align.wrapping_sub(1)
}

fn add_stack_value(
    layout: &mut CallLayout,
    arg: &mut ArgLayout,
    bytes: u32,
    align: u32,
) -> Result<(), BadAlloc> {
    layout.stack_bytes = align_up(layout.stack_bytes, if align < 8 { 8 } else { align });
    if align > layout.stack_align {
        layout.stack_align = align;
    }
    arg.cls = ArgClass::Memory;
    arg.part_count = 1;
    crate::compat::cpp_try!(add_part(
        layout,
        kNoReg,
        layout.stack_bytes as i32,
        0,
        bytes,
    ));
    layout.stack_bytes = layout.stack_bytes.wrapping_add(align_up(bytes, 8));
    Ok(())
}

fn classify_object(
    r#type: Type,
    classes: u8,
    arg: &mut ArgLayout,
    layout: &mut CallLayout,
) -> Result<(), Error> {
    let bytes = crate::compat::cpp_try!(value_bytes(r#type));
    let eightbytes = bytes.wrapping_add(7) / 8;
    let (mut gprs, mut xmms) = (0u32, 0u32);
    for k in 0..eightbytes {
        let cls = eightbyte_class(classes, k);
        gprs = gprs.wrapping_add(u32::from(cls == EB_INTEGER));
        xmms = xmms.wrapping_add(u32::from(cls == EB_SSE));
    }
    if bytes > 16
        || (classes & (OC_MEMORY.0 | OC_X87.0 | OC_COMPLEX_X87.0)) != 0
        || layout.gprs.wrapping_add(gprs) > 6
        || layout.xmms.wrapping_add(xmms) > 8
    {
        crate::compat::cpp_try!(add_stack_value(
            layout,
            arg,
            bytes,
            crate::compat::cpp_try!(value_align(r#type)),
        ));
        return Ok(());
    }
    arg.cls = if xmms != 0 {
        ArgClass::Mixed
    } else if gprs != 0 {
        ArgClass::Gpr
    } else {
        ArgClass::None
    };
    for k in 0..eightbytes {
        let cls = eightbyte_class(classes, k);
        if cls == EB_NONE {
            continue;
        }
        if cls == EB_SSEUP {
            layout.parts.last_mut().unwrap().size = bytes;
            continue;
        }
        let reg = if cls == EB_INTEGER {
            let reg = kArgGprs[layout.gprs as usize];
            layout.gprs = layout.gprs.wrapping_add(1);
            reg
        } else {
            let reg = (XMM0 as u32).wrapping_add(layout.xmms) as Reg;
            layout.xmms = layout.xmms.wrapping_add(1);
            reg
        };
        crate::compat::cpp_try!(add_part(
            layout,
            reg,
            0,
            8 * k,
            if bytes - 8 * k < 8 { bytes - 8 * k } else { 8 },
        ));
        arg.part_count = arg.part_count.wrapping_add(1);
    }
    Ok(())
}

fn classify_one(
    r#type: Type,
    classes: u8,
    unnamed: bool,
    layout: &mut CallLayout,
) -> Result<(), Error> {
    let mut arg = ArgLayout {
        cls: ArgClass::Gpr,
        first_part: layout.parts.len() as u32,
        part_count: 0,
    };
    let kind = r#type.kind();
    let vector_bytes = object_vector_bytes(classes);
    if vector_bytes != 0 {
        if unnamed || layout.xmms == 8 {
            crate::compat::cpp_try!(add_stack_value(
                layout,
                &mut arg,
                vector_bytes,
                vector_bytes
            ));
        } else {
            arg.cls = ArgClass::Mixed;
            arg.part_count = 1;
            let reg = (XMM0 as u32).wrapping_add(layout.xmms) as Reg;
            layout.xmms = layout.xmms.wrapping_add(1);
            crate::compat::cpp_try!(add_part(layout, reg, 0, 0, vector_bytes));
        }
    } else if kind == TypeKind::Obj && classes != 0 {
        crate::compat::cpp_try!(classify_object(r#type, classes, &mut arg, layout));
    } else if kind == TypeKind::I128 && classes != 0 {
        crate::compat::cpp_try!(classify_object(
            Type::object(16, 3),
            classes,
            &mut arg,
            layout,
        ));
    } else if kind == TypeKind::F32 || kind == TypeKind::F64 {
        if layout.xmms < 8 {
            arg.cls = ArgClass::Xmm;
            arg.part_count = 1;
            let reg = (XMM0 as u32).wrapping_add(layout.xmms) as Reg;
            layout.xmms = layout.xmms.wrapping_add(1);
            crate::compat::cpp_try!(add_part(
                layout,
                reg,
                0,
                0,
                crate::compat::cpp_try!(value_bytes(r#type)),
            ));
        } else {
            crate::compat::cpp_try!(add_stack_value(layout, &mut arg, 8, 8));
        }
    } else if kind == TypeKind::V128 {
        if layout.xmms < 8 {
            arg.cls = ArgClass::Xmm;
            arg.part_count = 1;
            let reg = (XMM0 as u32).wrapping_add(layout.xmms) as Reg;
            layout.xmms = layout.xmms.wrapping_add(1);
            crate::compat::cpp_try!(add_part(layout, reg, 0, 0, 16));
        } else {
            crate::compat::cpp_try!(add_stack_value(layout, &mut arg, 16, 16));
        }
    } else if kind == TypeKind::F80 {
        crate::compat::cpp_try!(add_stack_value(layout, &mut arg, 16, 16));
    } else if kind == TypeKind::I128 || kind == TypeKind::Obj {
        let bytes = crate::compat::cpp_try!(value_bytes(r#type));
        let chunks = bytes.wrapping_add(7) / 8;
        if bytes <= 16 && bytes > 0 && layout.gprs.wrapping_add(chunks) <= 6 {
            arg.part_count = chunks;
            for i in 0..chunks {
                let size = if bytes - 8 * i < 8 { bytes - 8 * i } else { 8 };
                let reg = kArgGprs[layout.gprs as usize];
                layout.gprs = layout.gprs.wrapping_add(1);
                crate::compat::cpp_try!(add_part(layout, reg, 0, 8 * i, size));
            }
        } else {
            crate::compat::cpp_try!(add_stack_value(
                layout,
                &mut arg,
                bytes,
                crate::compat::cpp_try!(value_align(r#type)),
            ));
        }
    } else if layout.gprs < 6 {
        arg.part_count = 1;
        let reg = kArgGprs[layout.gprs as usize];
        layout.gprs = layout.gprs.wrapping_add(1);
        crate::compat::cpp_try!(add_part(
            layout,
            reg,
            0,
            0,
            crate::compat::cpp_try!(value_bytes(r#type)),
        ));
    } else {
        crate::compat::cpp_try!(add_stack_value(layout, &mut arg, 8, 8));
    }
    crate::compat::cpp_try!(vector::push(&mut layout.args, arg));
    Ok(())
}

pub fn classify_object_result(
    result: Type,
    classes: u8,
    layout: &mut CallLayout,
) -> Result<(), Error> {
    let bytes = crate::compat::cpp_try!(value_bytes(result));
    if object_vector_bytes(classes) != 0 {
        layout.result = ArgClass::Mixed;
        layout.results.clear();
        layout.results.push(ArgPart {
            reg: XMM0,
            stack: 0,
            offset: 0,
            size: bytes,
        });
        return Ok(());
    }
    if (classes & OC_COMPLEX_X87.0) != 0 {
        layout.result = ArgClass::X87Pair;
        return Ok(());
    }
    if sysv_object_result_in_memory(u64::from(bytes), classes) {
        layout.result = ArgClass::Memory;
        layout.sret = true;
        layout.gprs = 1;
        return Ok(());
    }
    if (classes & OC_X87.0) != 0 {
        layout.result = ArgClass::X87;
        return Ok(());
    }
    layout.result = ArgClass::Mixed;
    let (mut gprs, mut xmms) = (0u32, 0u32);
    for k in 0..bytes.wrapping_add(7) / 8 {
        let cls = eightbyte_class(classes, k);
        if cls == EB_NONE {
            continue;
        }
        if cls == EB_SSEUP {
            layout
                .results
                .as_mut_slice()
                .last_mut()
                .expect("SSEUP predecessor")
                .size = bytes;
            continue;
        }
        let reg = if cls == EB_INTEGER {
            let reg = if gprs == 0 { RAX } else { RDX };
            gprs = gprs.wrapping_add(1);
            reg
        } else {
            let reg = (XMM0 as u32).wrapping_add(xmms) as Reg;
            xmms = xmms.wrapping_add(1);
            reg
        };
        layout.results.push(ArgPart {
            reg,
            stack: 0,
            offset: 8 * k,
            size: if bytes - 8 * k < 8 { bytes - 8 * k } else { 8 },
        });
    }
    Ok(())
}

pub fn classify_call(
    params: &[Type],
    classes: Option<&[u8]>,
    count: u32,
    named: u32,
    result: Type,
    result_classes: u8,
    layout: &mut CallLayout,
) -> Result<(), Error> {
    layout.sret = false;
    layout.args.clear();
    layout.parts.clear();
    layout.stack_bytes = 0;
    layout.stack_align = 16;
    layout.gprs = 0;
    layout.xmms = 0;
    layout.results.clear();
    if result.kind() == TypeKind::Obj && result_classes != 0 {
        crate::compat::cpp_try!(classify_object_result(result, result_classes, layout));
        for i in 0..count {
            crate::compat::cpp_try!(classify_one(
                params[i as usize],
                if let Some(classes) = classes {
                    classes[i as usize]
                } else {
                    0
                },
                i >= named,
                layout,
            ));
        }
        return Ok(());
    }
    let result_parts = match result.kind() {
        TypeKind::Void => {
            layout.result = ArgClass::None;
            0
        }
        TypeKind::F32 | TypeKind::F64 | TypeKind::V128 => {
            layout.result = ArgClass::Xmm;
            0
        }
        TypeKind::F80 => {
            layout.result = ArgClass::X87;
            0
        }
        TypeKind::I128 => {
            layout.result = ArgClass::Gpr;
            2
        }
        TypeKind::Obj => {
            if sysv_object_result_in_memory(result.bytes(), 0) {
                layout.result = ArgClass::Memory;
                layout.sret = true;
                layout.gprs = 1;
                0
            } else {
                layout.result = ArgClass::Gpr;
                if result.bytes() > 8 { 2 } else { 1 }
            }
        }
        _ => {
            layout.result = ArgClass::Gpr;
            1
        }
    };
    for k in 0..result_parts {
        layout.results.push(ArgPart {
            reg: if k == 0 { RAX } else { RDX },
            stack: 0,
            offset: 8 * k,
            size: 8,
        });
    }
    for i in 0..count {
        crate::compat::cpp_try!(classify_one(
            params[i as usize],
            if let Some(classes) = classes {
                classes[i as usize]
            } else {
                0
            },
            i >= named,
            layout,
        ));
    }
    Ok(())
}

pub fn classify_i386_call(
    params: &[Type],
    count: u32,
    result: Type,
    mut regparm: u8,
    layout: &mut CallLayout,
) -> Result<(), Error> {
    layout.sret = false;
    layout.args.clear();
    layout.parts.clear();
    layout.stack_bytes = 0;
    layout.stack_align = 4;
    layout.gprs = 0;
    layout.xmms = 0;
    layout.results.clear();
    layout.result = if result.is_void() {
        ArgClass::None
    } else {
        ArgClass::Gpr
    };
    if !result.is_void() {
        let parts = if crate::compat::cpp_try!(value_bytes(result)) > 4 {
            2
        } else {
            1
        };
        layout.results.set_written(
            [
                ArgPart {
                    reg: RAX,
                    stack: 0,
                    offset: 0,
                    size: 4,
                },
                ArgPart {
                    reg: RDX,
                    stack: 0,
                    offset: 4,
                    size: 4,
                },
            ],
            parts,
        );
    }

    let registers = [RAX, RDX, RCX];
    for i in 0..count {
        let param = params[i as usize];
        let bytes = if param.kind() == TypeKind::F80 {
            12
        } else {
            crate::compat::cpp_try!(value_bytes(param))
        };
        let mut arg = ArgLayout {
            cls: ArgClass::Memory,
            first_part: layout.parts.len() as u32,
            part_count: 1,
        };
        let words = align_up(bytes, 4) / 4;
        if (param.is_integer() || param.is_pointer())
            && words <= u32::from(regparm).wrapping_sub(layout.gprs)
        {
            arg.cls = ArgClass::Gpr;
            arg.part_count = words;
            for word in 0..words {
                // The original post-increment takes effect before add_part can throw.
                let reg = registers[layout.gprs as usize];
                layout.gprs += 1;
                crate::compat::cpp_try!(add_part(layout, reg, 0, word * 4, bytes.min(4)));
            }
        } else {
            // A value that cannot fit crosses entirely on the stack. Later
            // integer words and pointers also use the stack.
            if param.is_integer() || param.is_pointer() {
                regparm = layout.gprs as u8;
            }
            crate::compat::cpp_try!(add_part(
                layout,
                kNoReg,
                layout.stack_bytes as i32,
                0,
                bytes
            ));
            layout.stack_bytes = layout.stack_bytes.wrapping_add(words.wrapping_mul(4));
        }
        crate::compat::cpp_try!(vector::push(&mut layout.args, arg));
    }
    Ok(())
}
