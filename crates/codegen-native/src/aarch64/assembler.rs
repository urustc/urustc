pub use super::aarch64_assembler_cpp::{
    append_code_padding, assemble_word, finish_assembly_branches, set_assembly_features,
};

pub use super::aarch64_assembler_simd::{assemble_simd, uses_simd};

pub struct AssemblyWord {
    pub bits: u32,
    pub relocation: u32,
    pub symbol: u32,
    pub addend: i64,
    pub literal_width: u32,
    // Positive for stack allocation. i32::MIN denotes an unknown change.
    pub stack_change: i32,
}

impl AssemblyWord {
    pub fn new(bits: u32, relocation: u32, symbol: u32, addend: i64) -> Self {
        Self {
            bits,
            relocation,
            symbol,
            addend,
            literal_width: 0,
            stack_change: 0,
        }
    }
}

pub struct AssemblyFeatures {
    pub neon: bool,
    pub fp: bool,
    pub lse: bool,
    pub crc: bool,
    pub sve: bool,
    pub sme: bool,
    pub lsui: bool,
    pub extensions: Extension,
}

/// The extensions of the floating-point and SIMD instructions, a set.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Extension(u16);

impl Extension {
    pub const NONE: Extension = Extension(0);
    pub const AES: Extension = Extension(1);
    pub const SHA2: Extension = Extension(1 << 1);
    pub const SHA3: Extension = Extension(1 << 2);
    pub const SM4: Extension = Extension(1 << 3);
    pub const FP16: Extension = Extension(1 << 4);
    pub const FHM: Extension = Extension(1 << 5);
    pub const DOTPROD: Extension = Extension(1 << 6);
    pub const RDM: Extension = Extension(1 << 7);
    pub const FCMA: Extension = Extension(1 << 8);
    pub const JSCVT: Extension = Extension(1 << 9);
    pub const FRINTTS: Extension = Extension(1 << 10);
    pub const I8MM: Extension = Extension(1 << 11);
    pub const BF16: Extension = Extension(1 << 12);
    pub const FAMINMAX: Extension = Extension(1 << 13);

    /// The names in `.arch_extension`, with what each one brings along.
    const NAMES: [(&'static str, Extension); 18] = [
        ("aes", Extension::AES),
        ("sha2", Extension::SHA2),
        ("sha3", Extension::SHA3.with(Extension::SHA2)),
        ("sm4", Extension::SM4),
        ("fp16", Extension::FP16),
        ("fp16fml", Extension::FHM.with(Extension::FP16)),
        ("dotprod", Extension::DOTPROD),
        ("rdm", Extension::RDM),
        ("fcma", Extension::FCMA),
        ("jscvt", Extension::JSCVT),
        ("frintts", Extension::FRINTTS),
        ("i8mm", Extension::I8MM),
        ("bf16", Extension::BF16),
        ("faminmax", Extension::FAMINMAX),
        // Other names of the same.
        ("crypto", Extension::AES.with(Extension::SHA2)),
        ("rdma", Extension::RDM),
        ("compnum", Extension::FCMA),
        ("complxnum", Extension::FCMA),
    ];

    pub const fn with(self, other: Extension) -> Extension {
        Extension(self.0 | other.0)
    }

    pub const fn without(self, other: Extension) -> Extension {
        Extension(self.0 & !other.0)
    }

    pub fn named(name: &[u8]) -> Option<Extension> {
        let names = Extension::NAMES.iter();
        (names.copied())
            .find_map(|(known, extension)| (known.as_bytes() == name).then_some(extension))
    }

    /// The name of one that is not in `have`.
    pub fn missing(self, have: Extension) -> Option<&'static str> {
        let missing = self.without(have);
        let names = Extension::NAMES.iter();
        (names.copied()).find_map(|(name, one)| {
            (one.without(missing) == Extension::NONE && missing != Extension::NONE).then_some(name)
        })
    }

    /// What every processor of architecture version 8.`minor` has.
    pub fn of_version(minor: u8) -> Extension {
        const SINCE: [(u8, Extension); 5] = [
            (1, Extension::RDM),
            (3, Extension::FCMA.with(Extension::JSCVT)),
            (4, Extension::DOTPROD),
            (5, Extension::FRINTTS),
            (6, Extension::I8MM.with(Extension::BF16)),
        ];
        (SINCE.iter().filter(|(since, _)| *since <= minor))
            .fold(Extension::NONE, |all, &(_, extension)| all.with(extension))
    }
}

impl Default for AssemblyFeatures {
    fn default() -> Self {
        Self {
            neon: true,
            fp: true,
            lse: false,
            crc: false,
            sve: false,
            sme: false,
            lsui: false,
            extensions: Extension::NONE,
        }
    }
}
