use super::aarch64_mir_h::{
    BitTest, Fixup, Function, Instruction, Op, insert_instructions, remove_instructions,
};
use super::lowir_instruction_h::kNoId;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{IF_VOLATILE, Opcode};
use crate::compat::indexed::{DenseSlice, DenseSliceMut, IndexSpace, ValidIdx};
use crate::compat::{BadAlloc, algorithm::lower_bound, sort::sort, vector};

const kWindow: u32 = 12;
const kPageWindow: u32 = 64;
const kSp: u32 = 1 << 31;

// Registers and memory touched by one instruction. General register 31
// contributes only when it names SP.
#[derive(Default)]
struct Effects {
    gp_use: u32,
    gp_def: u32,
    fp_use: u32,
    fp_def: u32,
    reads: bool,
    writes: bool,
}

impl Effects {
    fn add(&mut self, other: &Self) {
        self.gp_use |= other.gp_use;
        self.gp_def |= other.gp_def;
        self.fp_use |= other.fp_use;
        self.fp_def |= other.fp_def;
        self.reads |= other.reads;
        self.writes |= other.writes;
    }
}

fn gp(reg: u32, sp: bool) -> u32 {
    if reg < 31 {
        1 << reg
    } else if sp {
        kSp
    } else {
        0
    }
}

fn fp(reg: u32) -> u32 {
    1 << (reg & 31)
}

// Bits 10–14: a multiply's addend or a pair's second register.
fn ra_of(ins: &Instruction) -> u32 {
    ((ins.op.0 | ins.field) >> 10) & 31
}
fn integer_effects(ins: &Instruction, e: &mut Effects) -> bool {
    let extended = (ins.field >> 21) & 1 != 0; // Extended ADD/SUB can name SP.
    match ins.op {
        Op::And
        | Op::AndW
        | Op::Orr
        | Op::OrrW
        | Op::Eor
        | Op::EorW
        | Op::OrnW
        | Op::BicW
        | Op::Bic
        | Op::EonW
        | Op::Eon
        | Op::Orn
        | Op::Lsl
        | Op::Lsr
        | Op::Asr
        | Op::LslW
        | Op::LsrW
        | Op::AsrW
        | Op::SDiv
        | Op::UDiv
        | Op::SDivW
        | Op::UDivW
        | Op::Adc
        | Op::Sbc
        | Op::Csel
        | Op::CselW
        | Op::Csinc
        | Op::CsincW
        | Op::Extr
        | Op::ExtrW
        | Op::Adds
        | Op::Subs
        | Op::SubsW => {
            e.gp_def = gp(ins.rd, false);
            e.gp_use = gp(ins.rn, extended) | gp(ins.rm, false);
            true
        }
        Op::Add | Op::AddW | Op::Sub | Op::SubW => {
            e.gp_def = gp(ins.rd, extended);
            e.gp_use = gp(ins.rn, extended) | gp(ins.rm, false);
            true
        }
        Op::Mul
        | Op::MulW
        | Op::Smull
        | Op::Umull
        | Op::Smulh
        | Op::Umulh
        | Op::Madd
        | Op::MaddW
        | Op::Msub
        | Op::MsubW => {
            e.gp_def = gp(ins.rd, false);
            e.gp_use = gp(ins.rn, false) | gp(ins.rm, false) | gp(ra_of(ins), false);
            true
        }
        Op::Ccmp | Op::CcmpW => {
            e.gp_use = gp(ins.rn, false) | gp(ins.rm, false);
            true
        }
        Op::CcmpI | Op::CcmpIW => {
            e.gp_use = gp(ins.rn, false);
            true
        }
        Op::Rev16
        | Op::Rev32
        | Op::Rev64
        | Op::Rbit
        | Op::Clz
        | Op::Sbfm
        | Op::Ubfm
        | Op::UbfmW
        | Op::SbfmW => {
            e.gp_def = gp(ins.rd, false);
            e.gp_use = gp(ins.rn, false);
            true
        }
        Op::AndImm
        | Op::AndImmW
        | Op::OrrImm
        | Op::OrrImmW
        | Op::EorImm
        | Op::EorImmW
        | Op::AndI => {
            e.gp_def = gp(ins.rd, true);
            e.gp_use = gp(ins.rn, false);
            true
        }
        Op::AddI | Op::AddIW | Op::SubI | Op::SubIW | Op::AddPageI => {
            e.gp_def = gp(ins.rd, true);
            e.gp_use = gp(ins.rn, true);
            true
        }
        Op::AddsIW | Op::AddsIX | Op::SubsIW | Op::SubsIX => {
            e.gp_def = gp(ins.rd, false);
            e.gp_use = gp(ins.rn, true);
            true
        }
        Op::MovZ | Op::MovN | Op::MovNW | Op::Adrp => {
            e.gp_def = gp(ins.rd, false);
            true
        }
        Op::MovK => {
            e.gp_use = gp(ins.rd, false);
            e.gp_def = e.gp_use;
            true
        }
        Op::Bfm | Op::BfmW => {
            e.gp_def = gp(ins.rd, false);
            e.gp_use = gp(ins.rd, false) | gp(ins.rn, false);
            true
        }
        _ => false,
    }
}

fn floating_effects(ins: &Instruction, e: &mut Effects) -> bool {
    match ins.op {
        Op::Fadd
        | Op::Fsub
        | Op::Fmul
        | Op::Fdiv
        | Op::Fcsel
        | Op::Fminnm
        | Op::Fmaxnm
        | Op::Fabd => {
            e.fp_def = fp(ins.rd);
            e.fp_use = fp(ins.rn) | fp(ins.rm);
            true
        }
        Op::Fmadd => {
            e.fp_def = fp(ins.rd);
            e.fp_use = fp(ins.rn) | fp(ins.rm) | fp(ra_of(ins));
            true
        }
        Op::Fneg
        | Op::Fabs
        | Op::Fsqrt
        | Op::Frintn
        | Op::Frintp
        | Op::Frintm
        | Op::Frintz
        | Op::FcvtDS
        | Op::FcvtSD
        | Op::FcvtSH
        | Op::FcvtHS
        | Op::FcvtHD
        | Op::FmovFP => {
            e.fp_def = fp(ins.rd);
            e.fp_use = fp(ins.rn);
            true
        }
        Op::FmovI => {
            e.fp_def = fp(ins.rd);
            true
        }
        Op::Fcmp => {
            e.fp_use = fp(ins.rn) | fp(ins.rm);
            true
        }
        Op::FcmpZero => {
            e.fp_use = fp(ins.rn);
            true
        }
        Op::FmovWS | Op::FmovXD | Op::Fcvtzs | Op::Fcvtzu => {
            e.gp_def = gp(ins.rd, false);
            e.fp_use = fp(ins.rn);
            true
        }
        Op::FmovSW | Op::FmovDX | Op::Scvtf | Op::Ucvtf | Op::ScvtfW | Op::UcvtfW => {
            e.fp_def = fp(ins.rd);
            e.gp_use = gp(ins.rn, false);
            true
        }
        Op::VAdd
        | Op::VSub
        | Op::VMul
        | Op::VAnd
        | Op::VOrr
        | Op::VEor
        | Op::VBic
        | Op::VCmeq
        | Op::VCmgt
        | Op::VFadd
        | Op::VFsub
        | Op::VFmul
        | Op::VFmulElem
        | Op::VFdiv
        | Op::VFcmgt
        | Op::VFcmge
        | Op::VFcmeq
        | Op::VBsl
        | Op::VBit
        | Op::VBif
        | Op::VSmax
        | Op::VUmax
        | Op::VSmin
        | Op::VUmin
        | Op::VMla
        | Op::VMls
        | Op::VZip1
        | Op::VZip2
        | Op::VUzp1
        | Op::VUzp2 => {
            e.fp_def = fp(ins.rd);
            e.fp_use = fp(ins.rd) | fp(ins.rn) | fp(ins.rm);
            true
        }
        _ => false,
    }
}

struct MemoryForm {
    op: Op,
    load: bool,
    simd: bool,
    pair: bool,
    unscaled: bool,
    indexed: bool,
}
const MEMORY_FORMS: &[MemoryForm] = &[
    MemoryForm {
        op: Op::LdrB,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrSBW,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrSHW,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrH,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrW,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrX,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::StrB,
        load: false,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::StrH,
        load: false,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::StrW,
        load: false,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::StrX,
        load: false,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdurB,
        load: true,
        simd: false,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdurSBW,
        load: true,
        simd: false,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdurSHW,
        load: true,
        simd: false,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdurH,
        load: true,
        simd: false,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdurW,
        load: true,
        simd: false,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdurX,
        load: true,
        simd: false,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::SturB,
        load: false,
        simd: false,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::SturH,
        load: false,
        simd: false,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::SturW,
        load: false,
        simd: false,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::SturX,
        load: false,
        simd: false,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrBReg,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::LdrSBWReg,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::LdrSHWReg,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::LdrSBX,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrSHX,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrSW,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdurSBX,
        load: true,
        simd: false,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdurSHX,
        load: true,
        simd: false,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdurSW,
        load: true,
        simd: false,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrSBXReg,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::LdrSHXReg,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::LdrSWReg,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::LdrHReg,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::LdrWReg,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::LdrXReg,
        load: true,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::StrBReg,
        load: false,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::StrHReg,
        load: false,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::StrWReg,
        load: false,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::StrXReg,
        load: false,
        simd: false,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::LdpX,
        load: true,
        simd: false,
        pair: true,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdpW,
        load: true,
        simd: false,
        pair: true,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::StpX,
        load: false,
        simd: false,
        pair: true,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::StpW,
        load: false,
        simd: false,
        pair: true,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrHalf,
        load: true,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::StrHalf,
        load: false,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrS,
        load: true,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrD,
        load: true,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrQ,
        load: true,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::StrS,
        load: false,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::StrD,
        load: false,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::StrQ,
        load: false,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdurS,
        load: true,
        simd: true,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdurD,
        load: true,
        simd: true,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdurQ,
        load: true,
        simd: true,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::SturS,
        load: false,
        simd: true,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::SturD,
        load: false,
        simd: true,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::SturQ,
        load: false,
        simd: true,
        pair: false,
        unscaled: true,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdrSReg,
        load: true,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::LdrDReg,
        load: true,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::LdrQReg,
        load: true,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::StrSReg,
        load: false,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::StrDReg,
        load: false,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::StrQReg,
        load: false,
        simd: true,
        pair: false,
        unscaled: false,
        indexed: true,
    },
    MemoryForm {
        op: Op::LdpS,
        load: true,
        simd: true,
        pair: true,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdpD,
        load: true,
        simd: true,
        pair: true,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::LdpQ,
        load: true,
        simd: true,
        pair: true,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::StpS,
        load: false,
        simd: true,
        pair: true,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::StpD,
        load: false,
        simd: true,
        pair: true,
        unscaled: false,
        indexed: false,
    },
    MemoryForm {
        op: Op::StpQ,
        load: false,
        simd: true,
        pair: true,
        unscaled: false,
        indexed: false,
    },
];

// A load or store with an immediate or register offset.
fn memory_effects(ins: &Instruction, e: &mut Effects) -> bool {
    // Every load and store has bit 27 set and bit 25 clear.
    if ins.op.0 & 0x0a000000 != 0x08000000 {
        return false;
    }
    for form in MEMORY_FORMS {
        if form.op != ins.op {
            continue;
        }
        let data = (if form.simd {
            fp(ins.rd)
        } else {
            gp(ins.rd, false)
        }) | if form.pair {
            if form.simd {
                fp(ra_of(ins))
            } else {
                gp(ra_of(ins), false)
            }
        } else {
            0
        };
        let data_mask = if form.load {
            if form.simd {
                &mut e.fp_def
            } else {
                &mut e.gp_def
            }
        } else if form.simd {
            &mut e.fp_use
        } else {
            &mut e.gp_use
        };
        *data_mask = data;
        e.gp_use |= gp(ins.rn, true) | if form.indexed { gp(ins.rm, false) } else { 0 };
        if form.unscaled && (ins.field >> 10) & 3 != 0 {
            e.gp_def |= gp(ins.rn, true);
        }
        if form.load {
            e.reads = true;
        } else {
            e.writes = true;
        }
        return true;
    }
    false
}

fn effects(ins: &Instruction, e: &mut Effects) -> bool {
    *e = Effects::default();
    integer_effects(ins, e) || floating_effects(ins, e) || memory_effects(ins, e)
}

// A single immediate access with no writeback.
struct Access {
    load: bool,
    simd: bool,
    bytes: u32,
    rt: u32,
    rn: u32,
    offset: i64,
}

struct SingleForm {
    op: Op,
    load: bool,
    simd: bool,
    unscaled: bool,
    bytes: u32,
}

const kSingleForms: &[SingleForm] = &[
    SingleForm {
        op: Op::LdrW,
        load: true,
        simd: false,
        unscaled: false,
        bytes: 4,
    },
    SingleForm {
        op: Op::LdrX,
        load: true,
        simd: false,
        unscaled: false,
        bytes: 8,
    },
    SingleForm {
        op: Op::StrW,
        load: false,
        simd: false,
        unscaled: false,
        bytes: 4,
    },
    SingleForm {
        op: Op::StrX,
        load: false,
        simd: false,
        unscaled: false,
        bytes: 8,
    },
    SingleForm {
        op: Op::LdurW,
        load: true,
        simd: false,
        unscaled: true,
        bytes: 4,
    },
    SingleForm {
        op: Op::LdurX,
        load: true,
        simd: false,
        unscaled: true,
        bytes: 8,
    },
    SingleForm {
        op: Op::SturW,
        load: false,
        simd: false,
        unscaled: true,
        bytes: 4,
    },
    SingleForm {
        op: Op::SturX,
        load: false,
        simd: false,
        unscaled: true,
        bytes: 8,
    },
    SingleForm {
        op: Op::LdrS,
        load: true,
        simd: true,
        unscaled: false,
        bytes: 4,
    },
    SingleForm {
        op: Op::LdrD,
        load: true,
        simd: true,
        unscaled: false,
        bytes: 8,
    },
    SingleForm {
        op: Op::LdrQ,
        load: true,
        simd: true,
        unscaled: false,
        bytes: 16,
    },
    SingleForm {
        op: Op::StrS,
        load: false,
        simd: true,
        unscaled: false,
        bytes: 4,
    },
    SingleForm {
        op: Op::StrD,
        load: false,
        simd: true,
        unscaled: false,
        bytes: 8,
    },
    SingleForm {
        op: Op::StrQ,
        load: false,
        simd: true,
        unscaled: false,
        bytes: 16,
    },
    SingleForm {
        op: Op::LdurS,
        load: true,
        simd: true,
        unscaled: true,
        bytes: 4,
    },
    SingleForm {
        op: Op::LdurD,
        load: true,
        simd: true,
        unscaled: true,
        bytes: 8,
    },
    SingleForm {
        op: Op::LdurQ,
        load: true,
        simd: true,
        unscaled: true,
        bytes: 16,
    },
    SingleForm {
        op: Op::SturS,
        load: false,
        simd: true,
        unscaled: true,
        bytes: 4,
    },
    SingleForm {
        op: Op::SturD,
        load: false,
        simd: true,
        unscaled: true,
        bytes: 8,
    },
    SingleForm {
        op: Op::SturQ,
        load: false,
        simd: true,
        unscaled: true,
        bytes: 16,
    },
];

fn single_access(ins: &Instruction) -> Option<Access> {
    if ins.fixup != Fixup::None {
        return None;
    }
    for form in kSingleForms {
        if form.op != ins.op {
            continue;
        }
        if form.unscaled && (ins.field >> 10) & 3 != 0 {
            return None;
        }
        let offset = if form.unscaled {
            (i64::from((ins.field >> 12) & 511) ^ 256) - 256
        } else {
            i64::from((ins.field >> 10) & 4095) * i64::from(form.bytes)
        };
        return Some(Access {
            load: form.load,
            simd: form.simd,
            bytes: form.bytes,
            rt: ins.rd,
            rn: ins.rn,
            offset,
        });
    }
    None
}

fn single_instruction(access: &Access) -> Option<Instruction> {
    let shift = match access.bytes {
        4 => 2u32,
        8 => 3,
        16 => 4,
        _ => return None,
    };
    let unscaled = access.offset < 0;
    let scaled = access.offset >> shift;
    if if unscaled {
        access.offset < -256
    } else {
        (access.offset & ((1i64 << shift) - 1)) != 0 || scaled > 4095
    } {
        return None;
    }
    for form in kSingleForms {
        if form.load == access.load
            && form.simd == access.simd
            && form.unscaled == unscaled
            && form.bytes == access.bytes
        {
            let field = if unscaled {
                (access.offset as u32 & 511) << 12
            } else {
                (scaled as u32) << 10
            };
            return Some(Instruction {
                op: form.op,
                rd: access.rt,
                rn: access.rn,
                rm: 0,
                field,
                fixup: Fixup::None,
                preserve_fenv: false,
                target: 0,
                addend: 0,
            });
        }
    }
    None
}

fn pair_op(a: &Access) -> Op {
    if !a.simd {
        return if a.bytes == 4 {
            if a.load { Op::LdpW } else { Op::StpW }
        } else if a.load {
            Op::LdpX
        } else {
            Op::StpX
        };
    }
    if a.bytes == 4 {
        return if a.load { Op::LdpS } else { Op::StpS };
    }
    if a.bytes == 8 {
        if a.load { Op::LdpD } else { Op::StpD }
    } else if a.load {
        Op::LdpQ
    } else {
        Op::StpQ
    }
}

// A pair without writeback, lower address first.
fn pair_halves(ins: &Instruction) -> Option<(Access, Access)> {
    let (load, simd, bytes) = match ins.op {
        Op::LdpW => (true, false, 4),
        Op::LdpX => (true, false, 8),
        Op::StpW => (false, false, 4),
        Op::StpX => (false, false, 8),
        Op::LdpS | Op::LdpD | Op::LdpQ | Op::StpS | Op::StpD | Op::StpQ => {
            let load = matches!(ins.op, Op::LdpS | Op::LdpD | Op::LdpQ);
            let bytes = if matches!(ins.op, Op::LdpS | Op::StpS) {
                4
            } else if matches!(ins.op, Op::LdpD | Op::StpD) {
                8
            } else {
                16
            };
            (load, true, bytes)
        }
        _ => return None,
    };
    if ins.fixup != Fixup::None {
        return None;
    }
    let offset = ((i64::from((ins.field >> 15) & 127) ^ 64) - 64) * i64::from(bytes);
    let low = Access {
        load,
        simd,
        bytes,
        rt: ins.rd,
        rn: ins.rn,
        offset,
    };
    let high = Access {
        rt: ra_of(ins),
        offset: offset + i64::from(bytes),
        ..low
    };
    Some((low, high))
}

// The pair instruction and whether it takes the second access's place.
fn join(x: &Access, y: &Access, between: &Effects) -> Option<(Instruction, bool)> {
    if y.load != x.load || y.simd != x.simd || y.bytes != x.bytes || y.rn != x.rn {
        return None;
    }
    let shift = match x.bytes {
        4 => 2u32,
        8 => 3,
        16 => 4,
        _ => return None,
    };
    let bytes = i64::from(x.bytes);
    let ascending = y.offset == x.offset + bytes;
    if !ascending && x.offset != y.offset + bytes {
        return None;
    }
    let low = x.offset.min(y.offset);
    if low & ((1i64 << shift) - 1) != 0 {
        return None;
    }
    let scaled = low >> shift;
    if !(-64..=63).contains(&scaled) {
        return None;
    }
    let data = |reg| if x.simd { fp(reg) } else { gp(reg, false) };
    let defs = if x.simd {
        between.fp_def
    } else {
        between.gp_def
    };
    let uses = if x.simd {
        between.fp_use
    } else {
        between.gp_use
    };
    let at_second = if x.load {
        // Both destinations are written at the first load.
        if x.rt == y.rt || (defs | uses) & data(y.rt) != 0 {
            return None;
        }
        false
    } else if defs & data(x.rt) == 0 {
        true
    } else if defs & data(y.rt) == 0 {
        false
    } else {
        return None;
    };
    let (lo, hi) = if ascending {
        (x.rt, y.rt)
    } else {
        (y.rt, x.rt)
    };
    let pair = Instruction {
        op: pair_op(x),
        rd: lo,
        rn: x.rn,
        rm: 0,
        field: ((scaled as u32 & 127) << 15) | (hi << 10),
        fixup: Fixup::None,
        preserve_fenv: false,
        target: 0,
        addend: 0,
    };
    Some((pair, at_second))
}

// The unscaled writeback form of an access at offset zero.
fn indexed_form(ins: &Instruction) -> Op {
    const FORMS: &[[Op; 2]] = &[
        [Op::LdrB, Op::LdurB],
        [Op::LdrH, Op::LdurH],
        [Op::LdrW, Op::LdurW],
        [Op::LdrX, Op::LdurX],
        [Op::LdrSBW, Op::LdurSBW],
        [Op::LdrSHW, Op::LdurSHW],
        [Op::LdrSBX, Op::LdurSBX],
        [Op::LdrSHX, Op::LdurSHX],
        [Op::LdrSW, Op::LdurSW],
        [Op::StrB, Op::SturB],
        [Op::StrH, Op::SturH],
        [Op::StrW, Op::SturW],
        [Op::StrX, Op::SturX],
        [Op::LdrS, Op::LdurS],
        [Op::LdrD, Op::LdurD],
        [Op::LdrQ, Op::LdurQ],
        [Op::StrS, Op::SturS],
        [Op::StrD, Op::SturD],
        [Op::StrQ, Op::SturQ],
    ];
    if ins.fixup != Fixup::None || ins.field != 0 || ins.rn >= 31 {
        return Op::B;
    }
    for form in FORMS {
        if form[0] == ins.op || form[1] == ins.op {
            let mut e = Effects::default();
            memory_effects(ins, &mut e);
            return if (e.fp_def | e.fp_use) != 0 || ins.rd != ins.rn {
                form[1]
            } else {
                Op::B
            };
        }
    }
    Op::B
}

fn advance(ins: &Instruction, base: u32, amount: &mut i32) -> bool {
    if (ins.op != Op::AddI && ins.op != Op::SubI)
        || ins.fixup != Fixup::None
        || ins.rd != base
        || ins.rn != base
        || ins.field & !(4095 << 10) != 0
    {
        return false;
    }
    let imm = ((ins.field >> 10) & 4095) as i32;
    *amount = if ins.op == Op::AddI { imm } else { -imm };
    (-256..=255).contains(amount) && *amount != 0
}

fn index_accesses<'pc>(
    pcs: IndexSpace<'pc>,
    code: &mut DenseSliceMut<'pc, '_, Instruction>,
    first: u32,
    bnd0: DenseSlice<'pc, '_, u8>,
    bnd1: DenseSlice<'pc, '_, u8>,
    gone: &mut DenseSliceMut<'pc, '_, u8>,
    removed: &mut Vec<u32>,
) -> Result<(), BadAlloc> {
    let start = first.min(pcs.len_u32());
    let mut iter = pcs.range(start, pcs.len_u32());
    while let Some(a) = iter.next() {
        if gone[a] != 0 {
            continue;
        }
        let head = &code[a];
        let single = indexed_form(head);
        let mut amount = 0;
        let step = single == Op::B && head.rd < 31 && advance(head, head.rd, &mut amount);
        if single == Op::B && !step {
            continue;
        }
        let base = if step { head.rd } else { head.rn };
        for b in iter.take(kWindow as usize) {
            if bnd0[b] != 0 {
                break;
            }
            if gone[b] != 0 {
                continue;
            }
            let (matched, later) = {
                let ins = &code[b];
                let later = if step { indexed_form(ins) } else { Op::B };
                let ok = bnd1[b] == 0
                    && if step {
                        later != Op::B && ins.rn == base
                    } else {
                        advance(ins, base, &mut amount)
                    };
                (ok, later)
            };
            if matched {
                let access = &mut code[if step { b } else { a }];
                access.op = if step { later } else { single };
                access.field = ((amount as u32 & 511) << 12) | ((if step { 3 } else { 1 }) << 10);
                let dropped = if step { a } else { b };
                gone[dropped] = 1;
                vector::push(removed, dropped.raw())?;
                break;
            }
            let mut e = Effects::default();
            if !effects(&code[b], &mut e) || (e.gp_use | e.gp_def) & gp(base, false) != 0 {
                break;
            }
        }
    }
    Ok(())
}

fn share_pages<'pc>(
    pcs: IndexSpace<'pc>,
    code: DenseSlice<'pc, '_, Instruction>,
    first: u32,
    bnd0: DenseSlice<'pc, '_, u8>,
    gone: &mut DenseSliceMut<'pc, '_, u8>,
    removed: &mut Vec<u32>,
) -> Result<(), BadAlloc> {
    let start = first.min(pcs.len_u32());
    let mut iter = pcs.range(start, pcs.len_u32());
    while let Some(a) = iter.next() {
        let page = &code[a];
        if gone[a] != 0 || page.op != Op::Adrp || page.fixup != Fixup::Page || page.rd >= 31 {
            continue;
        }
        for b in iter.take(kPageWindow as usize) {
            if bnd0[b] != 0 {
                break;
            }
            let ins = &code[b];
            if ins.op == Op::Adrp
                && ins.fixup == Fixup::Page
                && ins.rd == page.rd
                && ins.target == page.target
                && ins.addend == page.addend
            {
                gone[b] = 1;
                vector::push(removed, b.raw())?;
                continue;
            }
            let mut e = Effects::default();
            if !effects(ins, &mut e) || e.gp_def & gp(page.rd, false) != 0 {
                break;
            }
        }
    }
    Ok(())
}

// A 4-byte cell, ordered by loop, base, kind, address and instruction.
#[repr(C)]
#[derive(Clone, Copy)]
struct Cell {
    loop_: u32,
    key: u32,
    pc: u32,
}

impl Cell {
    fn less(self, other: Self) -> bool {
        if self.loop_ != other.loop_ {
            self.loop_ < other.loop_
        } else if self.key != other.key {
            self.key < other.key
        } else {
            self.pc < other.pc
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Stage {
    #[default]
    None,
    Loops,
    Indexed,
}

// Pointer-cell forwarding in flight. The cache is built at first demand
// against the live code and reset after insertion changes its positions.
struct Flights {
    open_: Vec<u8>,
    cells_: Vec<Cell>,
    moved_: Vec<u32>,
    calls_: Vec<u32>,
    block_: Vec<u32>,
    loop_: Vec<u32>,
    loops_: u32,
    stage_: Stage,
}

impl Flights {
    fn new() -> Self {
        Self {
            stage_: Stage::None,
            loops_: 0,
            loop_: Vec::new(),
            block_: Vec::new(),
            calls_: Vec::new(),
            moved_: Vec::new(),
            cells_: Vec::new(),
            open_: Vec::new(),
        }
    }

    fn reset(&mut self) {
        self.stage_ = Stage::None;
    }

    fn keeps_single<'pc>(
        &mut self,
        pcs: IndexSpace<'pc>,
        code: &[Instruction],
        labels: &[u32],
        (first, second): (ValidIdx<'pc>, ValidIdx<'pc>),
        (x, y): (&Access, &Access),
    ) -> Result<bool, BadAlloc> {
        if self.stage_ == Stage::None {
            self.find_loops(code, labels)?;
        }
        let loop_ = self.loop_.get(first.usize()).copied().unwrap_or(0);
        if loop_ == 0 {
            return Ok(false);
        }
        if self.stage_ == Stage::Loops {
            self.index_loops(code, labels)?;
        }
        let low = x.offset.min(y.offset);
        if self.moved_.get(loop_ as usize).copied().unwrap_or(0) & gp(x.rn, true) != 0
            || !Self::placed(low, 2 * x.bytes)
        {
            return Ok(false);
        }
        let cells = self.cells_.as_slice();
        let block = pcs.slice(&self.block_);
        let calls = pcs.slice(&self.calls_);
        let open = self.open_.as_mut_slice();
        let half = Self::cell_of(low) + x.bytes / 4;
        for cell in Self::cell_of(low)..half + x.bytes / 4 {
            // x is the store of either the low or the high half.
            let store = if (cell < half) == (x.offset == low) {
                first
            } else {
                second
            };
            if if x.load {
                Self::fed_in_flight(pcs, cells, block, calls, loop_, x.rn, (cell, first))
            } else {
                Self::read_in_flight(pcs, cells, block, calls, open, loop_, x.rn, cell, store)
            } {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn placed(offset: i64, bytes: u32) -> bool {
        offset % 4 == 0 && offset >= -256 && bytes.is_multiple_of(4)
    }

    fn cell_of(offset: i64) -> u32 {
        ((offset + 256) / 4) as u32
    }

    fn key(rn: u32, load: bool, cell: u32) -> u32 {
        (rn << 20) | (if load { 1 << 19 } else { 0 }) | cell
    }

    fn cell_slice(cells: &[Cell], loop_: u32, rn: u32, load: bool, cell: u32) -> (&[Cell], usize) {
        let low = Cell {
            loop_,
            key: Self::key(rn, load, cell),
            pc: 0,
        };
        let first = lower_bound(cells, &low, &|a, b| a.less(*b));
        let tail = cells.get(first..).unwrap_or(&[]);
        let slice = match tail
            .iter()
            .position(|c| c.loop_ != low.loop_ || c.key != low.key)
        {
            Some(count) => tail.get(..count).unwrap_or(tail),
            None => tail,
        };
        (slice, first)
    }

    // The last store before pc in its block.
    fn feeder<'pc>(
        pcs: IndexSpace<'pc>,
        block: DenseSlice<'pc, '_, u32>,
        stores: &[Cell],
        pc: ValidIdx<'pc>,
    ) -> Option<ValidIdx<'pc>> {
        let last = stores.iter().take_while(|c| c.pc < pc.raw()).last()?;
        let last_pc = pcs.get(last.pc)?;
        (block[last_pc] == block[pc]).then_some(last_pc)
    }

    fn fed_in_flight<'pc>(
        pcs: IndexSpace<'pc>,
        cells: &[Cell],
        block: DenseSlice<'pc, '_, u32>,
        calls: DenseSlice<'pc, '_, u32>,
        loop_: u32,
        rn: u32,
        (cell, pc): (u32, ValidIdx<'pc>),
    ) -> bool {
        let (stores, _) = Self::cell_slice(cells, loop_, rn, false, cell);
        if stores.is_empty() {
            return false;
        }
        Self::feeder(pcs, block, stores, pc).is_none_or(|from| calls[from] == calls[pc])
    }

    #[allow(clippy::too_many_arguments)]
    fn read_in_flight<'pc>(
        pcs: IndexSpace<'pc>,
        cells: &[Cell],
        block: DenseSlice<'pc, '_, u32>,
        calls: DenseSlice<'pc, '_, u32>,
        open_buf: &mut [u8],
        loop_: u32,
        rn: u32,
        cell: u32,
        pc: ValidIdx<'pc>,
    ) -> bool {
        let (loads, open) = Self::cell_slice(cells, loop_, rn, true, cell);
        if loads.is_empty() {
            return false;
        }
        let (stores, _) = Self::cell_slice(cells, loop_, rn, false, cell);
        let Some(open_slot) = open_buf.get_mut(open) else {
            return false;
        };
        let mut state = *open_slot;
        if state == 0 {
            state = 1;
            for load in loads {
                let Some(load_pc) = pcs.get(load.pc) else {
                    continue;
                };
                if Self::feeder(pcs, block, stores, load_pc).is_none() {
                    state = 2;
                    break;
                }
            }
            *open_slot = state;
        }
        if state == 2 {
            return true;
        }
        let Some(next) = loads.iter().find(|c| c.pc >= pc.raw()) else {
            return false;
        };
        let Some(next_pc) = pcs.get(next.pc) else {
            return false;
        };
        if block[next_pc] != block[pc] || calls[next_pc] != calls[pc] {
            return false;
        }
        Self::feeder(pcs, block, stores, next_pc).is_some_and(|from| from == pc)
    }

    // Overlapping spans of backward branches make one loop.
    fn find_loops(&mut self, code: &[Instruction], labels: &[u32]) -> Result<(), BadAlloc> {
        self.stage_ = Stage::Loops;
        self.loop_.clear();
        self.loops_ = 0;
        let n = code.len();
        let mut iter = code.iter().enumerate();
        let first_back = loop {
            let Some((at, ins)) = iter.next() else {
                return Ok(());
            };
            if ins.fixup != Fixup::Block {
                continue;
            }
            let Some(&target) = labels.get(ins.target as usize) else {
                continue;
            };
            if (target as usize) > at {
                continue;
            }
            break (at, target as usize);
        };
        let mut depth = Vec::<i32>::new();
        vector::resize(&mut depth, n + 2, 0)?;
        if let Some(d) = depth.get_mut(..=n) {
            d[first_back.1] += 1;
            d[first_back.0 + 1] -= 1;
            for (at, ins) in iter {
                if ins.fixup != Fixup::Block {
                    continue;
                }
                let Some(&target) = labels.get(ins.target as usize) else {
                    continue;
                };
                let target = target as usize;
                if target > at {
                    continue;
                }
                d[target] += 1;
                d[at + 1] -= 1;
            }
        }
        vector::resize(&mut self.loop_, n + 1, 0)?;
        let mut inside = 0u32;
        for (&delta, loop_id) in depth.iter().zip(&mut self.loop_).take(n) {
            let before = inside;
            inside = inside.wrapping_add_signed(delta);
            self.loops_ += u32::from(inside != 0 && before == 0);
            *loop_id = if inside != 0 { self.loops_ } else { 0 };
        }
        Ok(())
    }

    fn index_loops(&mut self, code: &[Instruction], labels: &[u32]) -> Result<(), BadAlloc> {
        self.stage_ = Stage::Indexed;
        let n = code.len();
        vector::assign(&mut self.block_, n + 1, 0)?;
        vector::assign(&mut self.calls_, n + 1, 0)?;
        if let Some(block_n) = self.block_.get_mut(..n) {
            for &pc in labels {
                if let Some(slot) = block_n.get_mut(pc as usize) {
                    *slot = 1;
                }
            }
        }
        vector::assign(&mut self.moved_, self.loops_ as usize + 1, 0)?;
        self.cells_.clear();
        let mut blocks_before = 0;
        let mut calls_before = 0;
        let iter = code
            .iter()
            .zip(&self.loop_)
            .zip(&mut self.block_)
            .zip(self.calls_.iter_mut().skip(1));
        for (i, (((ins, &loop_), block), calls)) in iter.enumerate() {
            let pc = i as u32;
            let call = ins.op == Op::Bl || ins.op == Op::Blr;
            *block += blocks_before;
            blocks_before = *block;
            *calls = calls_before + u32::from(call);
            calls_before = *calls;
            if loop_ == 0 {
                continue;
            }
            let Some(moved) = self.moved_.get_mut(loop_ as usize) else {
                continue;
            };
            let mut e = Effects::default();
            if integer_effects(ins, &mut e) || floating_effects(ins, &mut e) {
                *moved |= e.gp_def;
                continue;
            }
            let access = if let Some((low, high)) = pair_halves(ins) {
                Some((low, Some(high)))
            } else {
                single_access(ins).map(|single| (single, None))
            };
            if let Some((access, high)) = access {
                if access.load && !access.simd {
                    *moved |=
                        gp(access.rt, false) | high.as_ref().map_or(0, |high| gp(high.rt, false));
                }
                if !Self::placed(access.offset, access.bytes) {
                    continue;
                }
                let cells = (if high.is_some() { 2 } else { 1 }) * access.bytes / 4;
                let cell = Self::cell_of(access.offset);
                for cell in cell..cell + cells {
                    vector::push(
                        &mut self.cells_,
                        Cell {
                            loop_,
                            key: Self::key(access.rn, access.load, cell),
                            pc,
                        },
                    )?;
                }
            } else if memory_effects(ins, &mut e) {
                *moved |= e.gp_def;
            } else if call {
                *moved |= 0x4007ffff;
            } else if ins.fixup != Fixup::Block && ins.op != Op::Ret && ins.op != Op::Br {
                *moved |= !kSp;
            }
        }
        let moved = &self.moved_;
        self.cells_.retain(|c| {
            moved
                .get(c.loop_ as usize)
                .is_none_or(|&m| m & gp(c.key >> 20, true) == 0)
        });
        sort(&mut self.cells_, Cell::less);
        vector::assign(&mut self.open_, self.cells_.len() + 1, 0)
    }
}

// A selected pair can become singles again. A load into the base goes last.
fn split_pairs(
    f: &mut Function,
    first: u32,
    tests: &mut [BitTest],
    flights: &mut Flights,
) -> Result<(), BadAlloc> {
    let mut places = Vec::new();
    let mut added = Vec::new();
    let n = f.code.len();
    {
        let labels = &f.labels;
        IndexSpace::with(n, |pcs| -> Result<(), BadAlloc> {
            let mut code_d = pcs.slice_mut(&mut f.code);
            let start = first.min(pcs.len_u32());
            for pc in pcs.range(start, pcs.len_u32()) {
                let Some((low, high)) = pair_halves(&code_d[pc]) else {
                    continue;
                };
                if low.rn == 31 {
                    continue;
                }
                let Some(one) = single_instruction(&low) else {
                    continue;
                };
                let Some(other) = single_instruction(&high) else {
                    continue;
                };
                if !flights.keeps_single(pcs, code_d.as_slice(), labels, (pc, pc), (&low, &high))? {
                    continue;
                }
                let base_first = low.load && !low.simd && low.rt == low.rn;
                code_d[pc] = if base_first { other } else { one };
                vector::push(&mut places, pc.raw())?;
                vector::push(&mut added, if base_first { one } else { other })?;
            }
            Ok(())
        })?;
    }
    if places.is_empty() {
        return Ok(());
    }
    for test in tests {
        test.pc = test
            .pc
            .wrapping_add(lower_bound(&places, &test.pc, &|a, b| a < b) as u32);
    }
    insert_instructions(f, &places, &added)?;
    flights.reset();
    Ok(())
}

pub fn orders_memory(body: &FunctionBody) -> bool {
    for inst in &body.instructions {
        match inst.op {
            Opcode::Asm
            | Opcode::AtomicLoad
            | Opcode::AtomicStore
            | Opcode::AtomicAddFetch
            | Opcode::AtomicExchange
            | Opcode::AtomicCompareExchange
            | Opcode::AtomicThreadFence
            | Opcode::AtomicSignalFence => return true,
            _ => {
                if inst.flags & IF_VOLATILE.0 != 0 {
                    return true;
                }
            }
        }
    }
    false
}

pub fn pair_accesses(
    f: &mut Function,
    first: u32,
    tests: &mut [BitTest],
    ordered: bool,
) -> Result<(), BadAlloc> {
    let mut flights = Flights::new();
    if !ordered {
        split_pairs(f, first, tests, &mut flights)?;
    }
    let n_usize = f.code.len();
    // Block starts, exception ranges, landing pads and frame events end a search.
    let mut boundary = Vec::<u8>::new();
    vector::resize(&mut boundary, n_usize + 2, 0)?;
    if let Some(bnd_n1) = boundary.get_mut(..=n_usize) {
        for &pc in &f.labels {
            if let Some(slot) = bnd_n1.get_mut(pc as usize) {
                *slot = 1;
            }
        }
        for site in &f.sites {
            bnd_n1[((site.begin / 4) as usize).min(n_usize)] = 1;
            bnd_n1[((site.end / 4) as usize).min(n_usize)] = 1;
        }
        for &pad in &f.pads {
            if pad != kNoId {
                bnd_n1[((pad / 4) as usize).min(n_usize)] = 1;
            }
        }
    }
    if let Some(bnd) = boundary.get_mut(..n_usize + 2) {
        for event in &f.frame_events {
            bnd[((event.pc / 4) as usize).min(n_usize + 1)] = 1;
        }
    }
    let mut gone = Vec::<u8>::new();
    vector::resize(&mut gone, n_usize, 0)?;
    let mut removed = Vec::new();
    {
        let labels = &f.labels;
        let bnd0_raw = boundary.as_slice();
        let bnd1_raw = boundary.get(1..).unwrap_or(&[]);
        IndexSpace::with(n_usize, |pcs| -> Result<(), BadAlloc> {
            let mut code_d = pcs.slice_mut(&mut f.code);
            let mut gone_d = pcs.slice_mut(&mut gone);
            let bnd0 = pcs.slice(bnd0_raw);
            let bnd1 = pcs.slice(bnd1_raw);
            share_pages(pcs, code_d.as_ref(), first, bnd0, &mut gone_d, &mut removed)?;
            if !ordered {
                let start = first.min(pcs.len_u32());
                let mut iter = pcs.range(start, pcs.len_u32());
                while let Some(a) = iter.next() {
                    if gone_d[a] != 0 {
                        continue;
                    }
                    let Some(x) = single_access(&code_d[a]) else {
                        continue;
                    };
                    // A general load into its own base changes the second address.
                    if x.load && !x.simd && x.rt == x.rn {
                        continue;
                    }
                    let mut between = Effects::default();
                    for b in iter.take(kWindow as usize) {
                        if bnd0[b] != 0 {
                            break;
                        }
                        if gone_d[b] != 0 {
                            continue;
                        }
                        if let Some(y) = single_access(&code_d[b])
                            && bnd1[b] == 0
                            && let Some((pair, at_second)) = join(&x, &y, &between)
                            && !flights.keeps_single(
                                pcs,
                                code_d.as_slice(),
                                labels,
                                (a, b),
                                (&x, &y),
                            )?
                        {
                            let kept = if at_second { b } else { a };
                            let dropped = if at_second { a } else { b };
                            code_d[kept] = pair;
                            gone_d[dropped] = 1;
                            vector::push(&mut removed, dropped.raw())?;
                            break;
                        }
                        let mut e = Effects::default();
                        if !effects(&code_d[b], &mut e) {
                            break;
                        }
                        between.add(&e);
                        if between.gp_def & gp(x.rn, true) != 0
                            || between.writes
                            || (!x.load && between.reads)
                        {
                            break;
                        }
                    }
                }
                index_accesses(
                    pcs,
                    &mut code_d,
                    first,
                    bnd0,
                    bnd1,
                    &mut gone_d,
                    &mut removed,
                )?;
            }
            Ok(())
        })?;
    }
    if removed.is_empty() {
        return Ok(());
    }
    sort(&mut removed, |a, b| a < b);
    for test in tests {
        test.pc -= lower_bound(&removed, &test.pc, &|a, b| a < b) as u32;
    }
    remove_instructions(f, &removed);
    Ok(())
}
