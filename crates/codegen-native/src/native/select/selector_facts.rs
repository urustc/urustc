//! Translation of dev/src/native/select/selector_facts.h.
use crate::lowir_instruction_h::{BlockId, kNoId};
use crate::lowir_types_h::{ComparePredicate, TypeKind};
use crate::mir_h::*;
use std::mem::MaybeUninit;

pub const kResumeTerminal: u32 = 0xffffffff;
pub const kWeightScale: u64 = 4096;
pub const kCompareScratch: Reg = RDX;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DivideForm(pub u8);
impl DivideForm {
    pub const Hardware: Self = Self(0);
    pub const UnsignedShift: Self = Self(1);
    pub const SignedShift: Self = Self(2);
    pub const Exact: Self = Self(3);
    pub const UnsignedMagic: Self = Self(4);
    pub const SignedMagic: Self = Self(5);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VClass(pub u8);
impl VClass {
    pub const None: Self = Self(0);
    pub const Gpr: Self = Self(1);
    pub const Xmm: Self = Self(2);
    pub const Memory: Self = Self(3);
}
// Unscoped flag enums remain integer aliases: C++ combines their bits.
pub type TempFlag = u16;
pub const TF_GLOBAL: TempFlag = 1 << 0;
pub const TF_LAZY: TempFlag = 1 << 1;
pub const TF_FOLDED: TempFlag = 1 << 2;
pub const TF_FUSED: TempFlag = 1 << 3;
pub const TF_PARAM: TempFlag = 1 << 4;
pub const TF_DEAD: TempFlag = 1 << 5;
pub const TF_ALIAS: TempFlag = 1 << 6;
pub const TF_VALUE_USE: TempFlag = 1 << 7;
pub const TF_PINNED: TempFlag = 1 << 8;
pub const TF_DEFINED: TempFlag = 1 << 9;
pub const TF_HOMED: TempFlag = 1 << 10;
pub const TF_STORED: TempFlag = 1 << 11;
pub const TF_TESTED: TempFlag = 1 << 12;
pub const TF_RMW: TempFlag = 1 << 13;
pub const TF_ROTATED: TempFlag = 1 << 14;
pub const TF_MAGNITUDE: TempFlag = 1 << 15;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddrKind(pub u8);
impl AddrKind {
    pub const Absolute: Self = Self(0);
    pub const Frame: Self = Self(1);
    pub const Symbol: Self = Self(2);
    pub const Temp: Self = Self(3);
    pub const Home: Self = Self(4);
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AddrExpr {
    pub kind: AddrKind,
    pub scale: u8,
    pub base: u32,
    pub index: u32,
    pub disp: i64,
}
impl Default for AddrExpr {
    fn default() -> Self {
        Self {
            kind: AddrKind::Absolute,
            scale: 1,
            base: kNoId,
            index: kNoId,
            disp: 0,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordPair {
    pub lo: super::lowir_instruction_h::Value,
    pub hi: super::lowir_instruction_h::Value,
}
impl Default for WordPair {
    fn default() -> Self {
        Self {
            lo: super::lowir_instruction_h::Value::none(),
            hi: super::lowir_instruction_h::Value::none(),
        }
    }
}
impl WordPair {
    pub fn new(
        lo: super::lowir_instruction_h::Value,
        hi: super::lowir_instruction_h::Value,
    ) -> Self {
        Self { lo, hi }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TempInfo {
    pub block: u32,
    pub def: i32,
    pub last: i32,
    pub uses: u32,
    pub user: u32,
    pub flags: u16,
    pub cls: VClass,
    pub hint: Reg,
    pub reg: Reg,
    pub firm_hint: bool,
    pub forbid: u32,
    pub greg: Reg,
    pub block_last: i32,
    pub home: i32,
    pub addr: u32,
}
impl Default for TempInfo {
    fn default() -> Self {
        Self {
            block: kNoId,
            def: -1,
            last: -1,
            uses: 0,
            user: kNoId,
            flags: 0,
            cls: VClass::None,
            hint: kNoReg,
            reg: kNoReg,
            firm_hint: false,
            forbid: 0,
            greg: kNoReg,
            block_last: -1,
            home: 0,
            addr: kNoId,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct BlockInfo {
    pub id: BlockId,
    pub reachable: bool,
    pub handler: bool,
    pub has_phi: bool,
    pub preds: u32,
    pub count: u32,
    pub mir: u32,
}
impl Default for BlockInfo {
    fn default() -> Self {
        Self {
            id: 0,
            reachable: false,
            handler: false,
            has_phi: false,
            preds: 0,
            count: 0,
            mir: kNoId,
        }
    }
}
// Records with no member initializers are constructed by their producers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchTest {
    pub lo: i64,
    pub hi: i64,
    pub target: u32,
    pub window: bool,
}
#[repr(C)]
pub struct SwitchTree {
    pub tests: Vec<SwitchTest>,
    pub masks: Vec<(u64, u32)>,
    pub selector: Reg,
    pub kind: TypeKind,
    pub sign: bool,
    pub tree: bool,
    pub narrow: bool,
    pub window_first: bool,
    pub fallback: u32,
    pub location: u32,
}
impl Default for SwitchTree {
    fn default() -> Self {
        Self {
            tests: Vec::new(),
            masks: Vec::new(),
            selector: kNoReg,
            kind: TypeKind::Void,
            sign: false,
            tree: false,
            narrow: false,
            window_first: false,
            fallback: 0,
            location: 0,
        }
    }
}
impl Drop for SwitchTree {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.masks));
        drop(std::mem::take(&mut self.tests));
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchNode {
    pub tree: u32,
    pub first: u32,
    pub past: u32,
    pub lo: i64,
    pub hi: i64,
    pub mir: u32,
    pub outside_window: bool,
}
#[repr(C)]
#[derive(Default)]
pub struct SwitchLowering {
    pub trees: Vec<SwitchTree>,
    pub nodes: Vec<SwitchNode>,
    pub extra_mir: u32,
}
impl Drop for SwitchLowering {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.nodes));
        drop(std::mem::take(&mut self.trees));
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EdgeBlock {
    pub from: u32,
    pub to: u32,
    pub mir: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitMove {
    pub from: u32,
    pub to: u32,
    pub temp: u32,
    pub store: bool,
    pub reg: Reg,
}
#[repr(C)]
#[derive(Default)]
pub struct SplitHomes {
    pub first: Vec<u32>,
    pub temps: Vec<u32>,
    pub cleared: Vec<(u32, Reg)>,
}
impl Drop for SplitHomes {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.cleared));
        drop(std::mem::take(&mut self.temps));
        drop(std::mem::take(&mut self.first));
    }
}
pub type SlotState = u8;
pub const SS_UNUSED: SlotState = 0;
pub const SS_NORMAL: SlotState = 1;
pub const SS_DEAD: SlotState = 2;
pub const SS_PROMOTED: SlotState = 3;
pub type InstMark = u8;
pub const IM_DEAD: InstMark = 1;
pub const IM_REACHABLE: InstMark = 2;

pub fn int_cond(pred: ComparePredicate) -> Cond {
    const CONDS: [Cond; 10] = [
        CC_E, CC_NE, CC_L, CC_LE, CC_G, CC_GE, CC_B, CC_BE, CC_A, CC_AE,
    ];
    CONDS[pred.0 as usize]
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Move {
    pub dst: Operand,
    pub src: Operand,
    pub r#type: TypeKind,
    pub src_type: TypeKind,
    pub address: bool,
    pub extend_register: bool,
    pub vector_load_bytes: u8,
}
impl Default for Move {
    fn default() -> Self {
        Self {
            dst: Operand::default(),
            src: Operand::default(),
            r#type: TypeKind::I64,
            src_type: TypeKind::Void,
            address: false,
            extend_register: false,
            vector_load_bytes: 0,
        }
    }
}
impl Move {
    pub fn read_type(&self) -> TypeKind {
        if self.src_type == TypeKind::Void {
            self.r#type
        } else {
            self.src_type
        }
    }
}
