pub use super::aarch64_inputs_cpp::read_input;
pub use super::aarch64_link_cpp::apply_relocation;
pub use super::aarch64_runtime_cpp::add_startup;

pub type Relocation = u32;
pub const Abs64: Relocation = 257;
pub const Abs32: Relocation = 258;
pub const Prel64: Relocation = 260;
pub const Prel32: Relocation = 261;
pub const MovwUabsG0: Relocation = 263;
pub const MovwUabsG0Nc: Relocation = 264;
pub const MovwUabsG1: Relocation = 265;
pub const MovwUabsG1Nc: Relocation = 266;
pub const MovwUabsG2: Relocation = 267;
pub const MovwUabsG2Nc: Relocation = 268;
pub const MovwUabsG3: Relocation = 269;
pub const MovwSabsG0: Relocation = 270;
pub const MovwSabsG1: Relocation = 271;
pub const MovwSabsG2: Relocation = 272;
pub const LdPrelLo19: Relocation = 273;
pub const AdrPrelLo21: Relocation = 274;
pub const AdrPrelPage21: Relocation = 275;
pub const AddLo12: Relocation = 277;
pub const Ldst8Lo12: Relocation = 278;
pub const TestBranch14: Relocation = 279;
pub const CondBranch19: Relocation = 280;
pub const Jump26: Relocation = 282;
pub const Call26: Relocation = 283;
pub const Ldst16Lo12: Relocation = 284;
pub const Ldst32Lo12: Relocation = 285;
pub const Ldst64Lo12: Relocation = 286;
pub const Ldst128Lo12: Relocation = 299;
pub const GotPage: Relocation = 311;
pub const GotLo12: Relocation = 312;
pub const TlsGotPage: Relocation = 541;
pub const TlsGotLo12: Relocation = 542;
pub const TlsAddHi12: Relocation = 549;
pub const TlsAddLo12: Relocation = 551;
pub const TlsDescriptorPage: Relocation = 562;
pub const TlsDescriptorLoad: Relocation = 563;
pub const TlsDescriptorLo12: Relocation = 564;
pub const TlsDescriptorCall: Relocation = 569;
pub const DarwinTlvPage: Relocation = 1024;
pub const DarwinTlvLo12: Relocation = 1025;
pub const DarwinPointerToGot: Relocation = 1026;

pub fn wide_move_chunk(relocation: u32) -> u32 {
    if relocation >= MovwSabsG0 {
        relocation - MovwSabsG0
    } else {
        relocation.wrapping_sub(MovwUabsG0) / 2
    }
}
