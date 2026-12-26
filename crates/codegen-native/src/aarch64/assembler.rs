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

/// Extensions of the architecture, a set.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Extension(u64);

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
    pub const LUT: Extension = Extension(1 << 14);
    pub const FP8: Extension = Extension(1 << 15);
    /// The bits before these are for floating-point and SIMD instructions.
    const GENERAL: u32 = 16;
    pub const LOR: Extension = Extension(1 << 16);
    pub const PAUTH: Extension = Extension(1 << 17);
    pub const RCPC: Extension = Extension(1 << 18);
    pub const RCPC2: Extension = Extension(1 << 19);
    pub const RCPC3: Extension = Extension(1 << 20);
    pub const FLAGM: Extension = Extension(1 << 21);
    pub const SB: Extension = Extension(1 << 22);
    pub const MEMTAG: Extension = Extension(1 << 23);
    pub const LS64: Extension = Extension(1 << 24);
    pub const WFXT: Extension = Extension(1 << 25);
    pub const HBC: Extension = Extension(1 << 26);
    pub const MOPS: Extension = Extension(1 << 27);
    pub const CSSC: Extension = Extension(1 << 28);
    pub const LSE128: Extension = Extension(1 << 29);
    pub const GCS: Extension = Extension(1 << 30);

    /// The names in `.arch_extension`, with what each one brings along.
    const NAMES: &[(&'static str, Extension)] = &[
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
        ("lut", Extension::LUT),
        ("fp8", Extension::FP8),
        ("lor", Extension::LOR),
        ("pauth", Extension::PAUTH),
        ("rcpc", Extension::RCPC),
        ("rcpc2", Extension::RCPC2.with(Extension::RCPC)),
        (
            "rcpc3",
            Extension::RCPC3
                .with(Extension::RCPC2)
                .with(Extension::RCPC),
        ),
        ("flagm", Extension::FLAGM),
        ("sb", Extension::SB),
        ("memtag", Extension::MEMTAG),
        ("ls64", Extension::LS64),
        ("wfxt", Extension::WFXT),
        ("hbc", Extension::HBC),
        ("mops", Extension::MOPS),
        ("cssc", Extension::CSSC),
        ("lse128", Extension::LSE128),
        ("gcs", Extension::GCS),
        // Other names of the same.
        ("crypto", Extension::AES.with(Extension::SHA2)),
        ("rdma", Extension::RDM),
        ("compnum", Extension::FCMA),
        ("complxnum", Extension::FCMA),
        ("mte", Extension::MEMTAG),
    ];

    /// Whether this is for floating-point or SIMD instructions.
    pub fn uses_vectors(self) -> bool {
        self.0 >> Extension::GENERAL == 0
    }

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

    /// The name of one that is not in `have`: of one that `have` has nothing
    /// of, if there is such a one, as a name can bring others along.
    pub fn missing(self, have: Extension) -> Option<&'static str> {
        let missing = self.without(have);
        let brings = |whole: bool| {
            (Extension::NAMES.iter()).find(|(_, one)| match whole {
                true => one.without(missing) == Extension::NONE,
                false => one.without(missing) != *one,
            })
        };
        let named = (missing != Extension::NONE).then(|| brings(true).or_else(|| brings(false)));
        named.flatten().map(|(name, _)| *name)
    }

    /// What every processor of architecture version 8.`minor` has.
    pub fn of_version(minor: u8) -> Extension {
        const SINCE: [(u8, Extension); 10] = [
            (1, Extension::RDM.with(Extension::LOR)),
            (3, Extension::FCMA.with(Extension::JSCVT)),
            (3, Extension::PAUTH.with(Extension::RCPC)),
            (
                4,
                Extension::DOTPROD
                    .with(Extension::RCPC2)
                    .with(Extension::FLAGM),
            ),
            (5, Extension::FRINTTS.with(Extension::SB)),
            (6, Extension::I8MM.with(Extension::BF16)),
            (7, Extension::WFXT),
            (8, Extension::HBC.with(Extension::MOPS)),
            (9, Extension::CSSC),
            (10, Extension::LUT.with(Extension::FAMINMAX)),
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

#[cfg(test)]
mod tests {
    use super::Extension;

    /// `sha3` brings `sha2` along and is missing beside it all the same.
    #[test]
    fn a_missing_extension_has_a_name() {
        for &(name, all) in Extension::NAMES {
            assert!(all.missing(Extension::NONE).is_some(), "{name}");
            assert!(all.missing(all).is_none(), "{name}");
        }
        let rest = Extension::SHA3.missing(Extension::SHA2);
        assert_eq!(rest, Some("sha3"));
        assert_eq!(Extension::RCPC3.missing(Extension::RCPC2), Some("rcpc3"));
        assert_eq!(Extension::FHM.missing(Extension::FP16), Some("fp16fml"));
    }
}
