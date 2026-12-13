//! Translation of dev/src/wasm/mir_facts.cpp.

use super::{
    machine_model_h::*,
    wasm_model_h::{AtomicForm, Op, SimdForm, atomic_info, simd_info},
};

pub fn natural_memory_alignment(op: Op) -> u32 {
    match op {
        Op::I32Load8S
        | Op::I32Load8U
        | Op::I64Load8S
        | Op::I64Load8U
        | Op::I32Store8
        | Op::I64Store8 => return 0,
        Op::I32Load16S
        | Op::I32Load16U
        | Op::I64Load16S
        | Op::I64Load16U
        | Op::I32Store16
        | Op::I64Store16 => return 1,
        Op::I64Load | Op::I64Store | Op::F64Load | Op::F64Store => return 3,
        _ => {}
    }
    let simd = simd_info(op);
    if simd.form != SimdForm::None {
        return u32::from(simd.alignment);
    }
    let atomic = atomic_info(op);
    if atomic.form == AtomicForm::None {
        2
    } else {
        u32::from(atomic.alignment)
    }
}

pub fn effects(op: Op) -> u16 {
    let code = op.0;
    if (code >> 8) == 0xfe {
        return ReadMemory
            | WriteMemory
            | if atomic_info(op).form == AtomicForm::Fence {
                0
            } else {
                MayTrap
            };
    }
    if (0x28..=0x3e).contains(&code) {
        return (if code >= 0x36 {
            WriteMemory
        } else {
            ReadMemory
        }) | MayTrap;
    }
    let simd = simd_info(op).form;
    if simd == SimdForm::Load || simd == SimdForm::LoadLane {
        return ReadMemory | MayTrap;
    }
    if simd == SimdForm::Store {
        return WriteMemory | MayTrap;
    }
    match op {
        Op::MemoryCopy => ReadMemory | WriteMemory | MayTrap,
        Op::MemoryFill => WriteMemory | MayTrap,
        Op::MemorySize => ReadMemory,
        Op::MemoryGrow => ReadMemory | WriteMemory,
        Op::GlobalGet => ReadGlobal,
        Op::GlobalSet => WriteGlobal,
        Op::TableGet => ReadGlobal | MayTrap,
        Op::TableSize => ReadGlobal,
        Op::TableSet | Op::TableFill | Op::TableCopy => ReadGlobal | WriteGlobal | MayTrap,
        Op::TableGrow => ReadGlobal | WriteGlobal,
        Op::Call | Op::CallIndirect => {
            Call | ReadMemory | WriteMemory | ReadGlobal | WriteGlobal | MayTrap | MayThrow
        }
        Op::ReturnCallIndirect => {
            Control
                | Call
                | ReadMemory
                | WriteMemory
                | ReadGlobal
                | WriteGlobal
                | MayTrap
                | MayThrow
        }
        Op::Throw | Op::ThrowRef => Control | MayThrow,
        Op::Unreachable
        | Op::I32DivS
        | Op::I32DivU
        | Op::I32RemS
        | Op::I32RemU
        | Op::I64DivS
        | Op::I64DivU
        | Op::I64RemS
        | Op::I64RemU
        | Op::I32TruncF32S
        | Op::I32TruncF32U
        | Op::I32TruncF64S
        | Op::I32TruncF64U
        | Op::I64TruncF32S
        | Op::I64TruncF32U
        | Op::I64TruncF64S
        | Op::I64TruncF64U => MayTrap,
        Op::Block
        | Op::Loop
        | Op::If
        | Op::Else
        | Op::End
        | Op::Br
        | Op::BrIf
        | Op::BrTable
        | Op::Return
        | Op::TryTable => Control,
        _ => 0,
    }
}
