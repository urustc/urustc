//! Translation of dev/src/native/select/call_abi.h.
use crate::compat::array::CopyPrefix;
use crate::lowir_types_h::TypeKind;
use crate::mir_h::{Reg, is_xmm, kArgGprs};
use std::mem::MaybeUninit;

pub use super::call_abi_cpp::{classify_call, classify_i386_call, value_align, value_bytes};
pub use super::machine_call_arguments_h::call_argument_types;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgClass {
    None,
    Gpr,
    Xmm,
    Memory,
    X87,
    X87Pair,
    Mixed,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ArgPart {
    pub reg: Reg,
    pub stack: i32,
    pub offset: u32,
    pub size: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ArgLayout {
    pub cls: ArgClass,
    pub first_part: u32,
    pub part_count: u32,
}

#[repr(C)]
pub struct CallLayout {
    pub sret: bool,
    pub args: Vec<ArgLayout>,
    pub parts: Vec<ArgPart>,
    pub stack_bytes: u32,
    pub stack_align: u32,
    pub gprs: u32,
    pub xmms: u32,
    pub result: ArgClass,
    // Same count and two slots as the source, with the count owning the
    // initialization frontier. Clearing it leaves inactive slots alone.
    pub(super) results: CopyPrefix<ArgPart, 2>,
}
impl Default for CallLayout {
    fn default() -> Self {
        Self {
            sret: false,
            args: Vec::new(),
            parts: Vec::new(),
            stack_bytes: 0,
            stack_align: 16,
            gprs: 0,
            xmms: 0,
            result: ArgClass::None,
            results: CopyPrefix::new(),
        }
    }
}
impl CallLayout {
    pub fn result_parts(&self) -> u32 {
        self.results.len()
    }

    pub fn result_parts_slice(&self) -> &[ArgPart] {
        self.results.as_slice()
    }

    pub fn result_slots(&self) -> &[MaybeUninit<ArgPart>; 2] {
        self.results.slots()
    }

    pub fn seed_result_slots(&mut self, parts: [ArgPart; 2]) {
        self.results.write_slots(parts);
    }
}
impl Drop for CallLayout {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.parts));
        drop(std::mem::take(&mut self.args));
    }
}

pub type CallLayoutCache = super::machine_call_arguments_h::CallPlanCache<CallLayout>;
impl super::machine_call_arguments_h::CallPlanLayout for CallLayout {
    fn value_initialized() -> Self {
        let mut layout = Self::default();
        layout.seed_result_slots(
            [ArgPart {
                reg: 0,
                stack: 0,
                offset: 0,
                size: 0,
            }; 2],
        );
        layout
    }
}

pub fn arg_gpr_slot(reg: Reg) -> u32 {
    let mut k = 0;
    while k < 5 && kArgGprs[k as usize] != reg {
        k += 1;
    }
    k
}

pub fn part_type(part: &ArgPart) -> TypeKind {
    if !is_xmm(part.reg) {
        return TypeKind::I64;
    }
    if part.size > 8 {
        return TypeKind::I128;
    }
    if part.size <= 4 {
        TypeKind::F32
    } else {
        TypeKind::F64
    }
}

#[cfg(test)]
mod layout_tests {
    use super::{ArgClass, ArgLayout, ArgPart, CallLayout, MaybeUninit};

    #[repr(C)]
    struct PreviousCallLayout {
        sret: bool,
        args: Vec<ArgLayout>,
        parts: Vec<ArgPart>,
        stack_bytes: u32,
        stack_align: u32,
        gprs: u32,
        xmms: u32,
        result: ArgClass,
        result_parts: u32,
        result_part: [MaybeUninit<ArgPart>; 2],
    }

    #[test]
    fn result_prefix_keeps_native_call_layout() {
        assert_eq!(size_of::<CallLayout>(), size_of::<PreviousCallLayout>());
        assert_eq!(align_of::<CallLayout>(), align_of::<PreviousCallLayout>());
        assert_eq!(
            std::mem::offset_of!(CallLayout, results),
            std::mem::offset_of!(PreviousCallLayout, result_parts)
        );
    }
}
