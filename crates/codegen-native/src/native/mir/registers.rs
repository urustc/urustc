//! Translation of dev/src/native/mir/registers.h.

use std::ffi::CStr;

pub type Reg = u8;

pub const RAX: Reg = 0;
pub const RCX: Reg = 1;
pub const RDX: Reg = 2;
pub const RBX: Reg = 3;
pub const RSP: Reg = 4;
pub const RBP: Reg = 5;
pub const RSI: Reg = 6;
pub const RDI: Reg = 7;
pub const R8: Reg = 8;
pub const R9: Reg = 9;
pub const R10: Reg = 10;
pub const R11: Reg = 11;
pub const R12: Reg = 12;
pub const R13: Reg = 13;
pub const R14: Reg = 14;
pub const R15: Reg = 15;
pub const XMM0: Reg = 16;
pub const XMM1: Reg = 17;
pub const XMM2: Reg = 18;
pub const XMM3: Reg = 19;
pub const XMM4: Reg = 20;
pub const XMM5: Reg = 21;
pub const XMM6: Reg = 22;
pub const XMM7: Reg = 23;
pub const XMM8: Reg = 24;
pub const XMM9: Reg = 25;
pub const XMM10: Reg = 26;
pub const XMM11: Reg = 27;
pub const XMM12: Reg = 28;
pub const XMM13: Reg = 29;
pub const XMM14: Reg = 30;
pub const XMM15: Reg = 31;

pub const kGprCount: u32 = 16;
pub const kXmmCount: u32 = 16;
pub const kNoReg: Reg = 0xff;
pub const kSt0: Reg = 0xfe;

pub fn is_gpr(reg: Reg) -> bool {
    (reg as u32) < kGprCount
}

pub fn is_xmm(reg: Reg) -> bool {
    reg >= XMM0 && (reg as u32) < XMM0 as u32 + kXmmCount
}

pub fn reg_bit(reg: Reg) -> u32 {
    1u32 << reg
}

pub fn register_spelling(reg: Reg) -> Option<&'static CStr> {
    static kRegisters: [&CStr; (kGprCount + kXmmCount) as usize] = [
        c"rax", c"rcx", c"rdx", c"rbx", c"rsp", c"rbp", c"rsi", c"rdi", c"r8", c"r9", c"r10",
        c"r11", c"r12", c"r13", c"r14", c"r15", c"xmm0", c"xmm1", c"xmm2", c"xmm3", c"xmm4",
        c"xmm5", c"xmm6", c"xmm7", c"xmm8", c"xmm9", c"xmm10", c"xmm11", c"xmm12", c"xmm13",
        c"xmm14", c"xmm15",
    ];
    if (reg as u32) < kGprCount + kXmmCount {
        Some(kRegisters[reg as usize])
    } else if reg == kSt0 {
        Some(c"st0")
    } else {
        None
    }
}

pub fn register_from_spelling(text: &[u8], length: usize, reg: &mut Reg) -> bool {
    let mut r = 0u32;
    while r < kGprCount + kXmmCount {
        let name = register_spelling(r as Reg).unwrap();
        if name.to_bytes().len() == length && name.to_bytes() == &text[..length] {
            *reg = r as Reg;
            return true;
        }
        r += 1;
    }
    if length == 3 && &text[..3] == b"st0" {
        *reg = kSt0;
        return true;
    }
    false
}

pub const kArgGprs: [Reg; 6] = [RDI, RSI, RDX, RCX, R8, R9];
pub const kArgXmmCount: u32 = 8;
pub const kCallerSavedGprs: u32 = (1 << RAX)
    | (1 << RCX)
    | (1 << RDX)
    | (1 << RSI)
    | (1 << RDI)
    | (1 << R8)
    | (1 << R9)
    | (1 << R10)
    | (1 << R11);
pub const kCalleeSavedGprs: u32 = (1 << RBX) | (1 << R12) | (1 << R13) | (1 << R14) | (1 << R15);
pub const kAllXmms: u32 = 0xffff0000;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cond(pub u8);

pub const CC_O: Cond = Cond(0);
pub const CC_NO: Cond = Cond(1);
pub const CC_B: Cond = Cond(2);
pub const CC_AE: Cond = Cond(3);
pub const CC_E: Cond = Cond(4);
pub const CC_NE: Cond = Cond(5);
pub const CC_BE: Cond = Cond(6);
pub const CC_A: Cond = Cond(7);
pub const CC_S: Cond = Cond(8);
pub const CC_NS: Cond = Cond(9);
pub const CC_P: Cond = Cond(10);
pub const CC_NP: Cond = Cond(11);
pub const CC_L: Cond = Cond(12);
pub const CC_GE: Cond = Cond(13);
pub const CC_LE: Cond = Cond(14);
pub const CC_G: Cond = Cond(15);
pub const kCondCount: u32 = CC_G.0 as u32 + 1;

pub fn invert(cond: Cond) -> Cond {
    Cond(cond.0 ^ 1)
}

pub fn spelling_Cond(cond: Cond) -> &'static CStr {
    static kConds: [&CStr; kCondCount as usize] = [
        c"o", c"no", c"b", c"ae", c"e", c"ne", c"be", c"a", c"s", c"ns", c"p", c"np", c"l", c"ge",
        c"le", c"g",
    ];
    kConds[cond.0 as usize]
}

pub fn from_spelling_Cond(text: &[u8], length: usize, cond: &mut Cond) -> bool {
    let mut c = 0u32;
    while c < kCondCount {
        let name = spelling_Cond(Cond(c as u8));
        if name.to_bytes().len() == length && name.to_bytes() == &text[..length] {
            *cond = Cond(c as u8);
            return true;
        }
        c += 1;
    }
    false
}
