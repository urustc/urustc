//! `#[target_feature]` requests.
//!
//! [`X86`], [`AARCH64`] and [`WASM`] are rustc 1.98's tables
//! (`rustc_target::target_features`): each feature's stability (stable, unstable behind a
//! language gate, or forbidden to toggle) and the features it implies. A
//! function's enabled set ([`Features`]) holds its requested features
//! with everything they imply, transitively (rustc's
//! `implied_target_features`): a call of a safe function with target
//! features is safe where the caller's set holds the callee's.
//!
//! The attribute takes a parenthesized list of `enable = "a,b"` elements;
//! each comma-separated name is one request, reported at its element.

use crate::attr::AttrInput;
use crate::configuration::Platform;
use crate::lexer::{Punct, TokenKind};
use crate::tree::{Delim, Forest, NodeKind};
use std::sync::OnceLock;

pub const OWNER: &str = "target_feature requires a function";
pub const PARENS: &str = "target_feature requires parenthesized enable arguments";
/// A bracketed or braced list, or the attribute wrapped in `unsafe(..)`
/// (rustc: wrong meta list delimiters; not an unsafe attribute).
pub const FORM: &str = "invalid target_feature attribute form";
/// A value followed by more tokens than its comma.
pub const COMMA: &str = "expected comma between target_feature arguments";
pub const EMPTY: &str = "target_feature requires enable arguments";
pub const ENABLE: &str = "target_feature requires enable = string literal";
pub const LITERAL: &str = "target_feature requires a string literal";
pub const INVALID: &str = "target feature is invalid or forbidden for this target";
pub const GATE: &str = "target feature requires its actual crate language gate";
pub const SAFE_TRAIT: &str = "target_feature cannot be applied to a safe trait method";
pub const INLINE_ALWAYS: &str = "cannot use `#[inline(always)]` with `#[target_feature]`";
pub const CALL: &str = "call requires an unsafe context or the callee's target features";

/// Whether a feature may be enabled by the attribute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stability {
    Stable,
    /// Behind the named language feature.
    Unstable(&'static str),
    /// Never toggled by the attribute (rustc's `Stability::Forbidden`).
    Forbidden,
}

use Stability::{Forbidden, Stable, Unstable};

const AMX: Stability = Unstable("x86_amx_intrinsics");
const AVX10: Stability = Unstable("avx10_target_feature");
const AVX512: [&str; 13] = [
    "avx512bf16",
    "avx512bitalg",
    "avx512bw",
    "avx512cd",
    "avx512dq",
    "avx512f",
    "avx512fp16",
    "avx512ifma",
    "avx512vbmi",
    "avx512vbmi2",
    "avx512vl",
    "avx512vnni",
    "avx512vpopcntdq",
];

const ARM: Stability = Unstable("aarch64_unstable_target_feature");
const ARM_VERSION: Stability = Unstable("aarch64_ver_target_feature");

/// A feature: its name, stability and directly implied features.
type Row = (&'static str, Stability, &'static [&'static str]);

const WASM_GATE: Stability = Unstable("wasm_target_feature");

/// The WebAssembly features.
const WASM: &[Row] = &[
    ("atomics", WASM_GATE, &[]),
    ("bulk-memory", Stable, &[]),
    ("exception-handling", WASM_GATE, &[]),
    ("extended-const", Stable, &[]),
    ("gc", WASM_GATE, &[]),
    ("multivalue", Stable, &[]),
    ("mutable-globals", Stable, &[]),
    ("nontrapping-fptoint", Stable, &[]),
    ("reference-types", Stable, &[]),
    ("relaxed-simd", Stable, &["simd128"]),
    ("sign-ext", Stable, &[]),
    ("simd128", Stable, &[]),
    ("tail-call", Stable, &[]),
    ("wide-arithmetic", WASM_GATE, &[]),
];

/// The AArch64 features.
const AARCH64: &[Row] = &[
    ("aes", Stable, &["neon"]),
    ("bf16", Stable, &[]),
    ("bti", Stable, &[]),
    ("crc", Stable, &[]),
    ("cssc", ARM, &[]),
    ("dit", Stable, &[]),
    ("dotprod", Stable, &["neon"]),
    ("dpb", Stable, &[]),
    ("dpb2", Stable, &["dpb"]),
    ("ecv", ARM, &[]),
    ("f32mm", Stable, &["sve"]),
    ("f64mm", Stable, &["sve"]),
    ("faminmax", ARM, &[]),
    ("fcma", Stable, &["neon"]),
    ("fhm", Stable, &["fp16"]),
    ("flagm", Stable, &[]),
    ("flagm2", ARM, &[]),
    ("fp-armv8", Forbidden, &[]),
    ("fp8", ARM, &["faminmax", "lut", "bf16"]),
    ("fp8dot2", ARM, &["fp8dot4"]),
    ("fp8dot4", ARM, &["fp8fma"]),
    ("fp8fma", ARM, &["fp8"]),
    ("fp16", Stable, &["neon"]),
    ("frintts", Stable, &[]),
    ("hbc", ARM, &[]),
    ("i8mm", Stable, &[]),
    ("jsconv", Stable, &["neon"]),
    ("lor", Stable, &[]),
    ("lse", Stable, &[]),
    ("lse2", ARM, &[]),
    ("lse128", ARM, &["lse"]),
    ("lut", ARM, &[]),
    ("mops", ARM, &[]),
    ("mte", Stable, &[]),
    ("neon", Stable, &[]),
    ("outline-atomics", ARM, &[]),
    ("paca", Stable, &[]),
    ("pacg", Stable, &[]),
    ("pan", Stable, &[]),
    ("pauth-lr", ARM, &[]),
    ("pmuv3", Stable, &[]),
    ("rand", Stable, &[]),
    ("ras", Stable, &[]),
    ("rcpc", Stable, &[]),
    ("rcpc2", Stable, &["rcpc"]),
    ("rcpc3", ARM, &["rcpc2"]),
    ("rdm", Stable, &["neon"]),
    ("reserve-x18", Forbidden, &[]),
    ("sb", Stable, &[]),
    ("sha2", Stable, &["neon"]),
    ("sha3", Stable, &["sha2"]),
    ("sm4", Stable, &["neon"]),
    ("sme", ARM, &["bf16"]),
    ("sme-b16b16", ARM, &["bf16", "sme2", "sve-b16b16"]),
    ("sme-f8f16", ARM, &["sme-f8f32"]),
    ("sme-f8f32", ARM, &["sme2", "fp8"]),
    ("sme-f16f16", ARM, &["sme2"]),
    ("sme-f64f64", ARM, &["sme"]),
    ("sme-fa64", ARM, &["sme", "sve2"]),
    ("sme-i16i64", ARM, &["sme"]),
    ("sme-lutv2", ARM, &[]),
    ("sme2", ARM, &["sme"]),
    ("sme2p1", ARM, &["sme2"]),
    ("spe", Stable, &[]),
    ("ssbs", Stable, &[]),
    ("ssve-fp8dot2", ARM, &["ssve-fp8dot4"]),
    ("ssve-fp8dot4", ARM, &["ssve-fp8fma"]),
    ("ssve-fp8fma", ARM, &["sme2", "fp8"]),
    ("sve", Stable, &["neon", "fp16"]),
    ("sve-b16b16", ARM, &["bf16"]),
    ("sve2", Stable, &["sve"]),
    ("sve2-aes", Stable, &["sve2", "aes"]),
    ("sve2-bitperm", Stable, &["sve2"]),
    ("sve2-sha3", Stable, &["sve2", "sha3"]),
    ("sve2-sm4", Stable, &["sve2", "sm4"]),
    ("sve2p1", ARM, &["sve2"]),
    ("tme", Stable, &[]),
    (
        "v8.1a",
        ARM_VERSION,
        &["crc", "lse", "rdm", "pan", "lor", "vh"],
    ),
    ("v8.2a", ARM_VERSION, &["v8.1a", "ras", "dpb"]),
    (
        "v8.3a",
        ARM_VERSION,
        &["v8.2a", "rcpc", "paca", "pacg", "jsconv"],
    ),
    ("v8.4a", ARM_VERSION, &["v8.3a", "dotprod", "dit", "flagm"]),
    (
        "v8.5a",
        ARM_VERSION,
        &["v8.4a", "ssbs", "sb", "dpb2", "bti"],
    ),
    ("v8.6a", ARM_VERSION, &["v8.5a", "bf16", "i8mm"]),
    ("v8.7a", ARM_VERSION, &["v8.6a", "wfxt"]),
    ("v8.8a", ARM_VERSION, &["v8.7a", "hbc", "mops"]),
    ("v8.9a", ARM_VERSION, &["v8.8a", "cssc"]),
    ("v9.1a", ARM_VERSION, &["v9a", "v8.6a"]),
    ("v9.2a", ARM_VERSION, &["v9.1a", "v8.7a"]),
    ("v9.3a", ARM_VERSION, &["v9.2a", "v8.8a"]),
    ("v9.4a", ARM_VERSION, &["v9.3a", "v8.9a"]),
    ("v9.5a", ARM_VERSION, &["v9.4a"]),
    ("v9a", ARM_VERSION, &["v8.5a", "sve2"]),
    ("vh", Stable, &[]),
    ("wfxt", ARM, &[]),
];

/// The x86 features.
const X86: &[Row] = &[
    ("adx", Stable, &[]),
    ("aes", Stable, &["sse2"]),
    ("amx-avx512", AMX, &["amx-tile"]),
    ("amx-bf16", AMX, &["amx-tile"]),
    ("amx-complex", AMX, &["amx-tile"]),
    ("amx-fp8", AMX, &["amx-tile"]),
    ("amx-fp16", AMX, &["amx-tile"]),
    ("amx-int8", AMX, &["amx-tile"]),
    ("amx-movrs", AMX, &["amx-tile"]),
    ("amx-tf32", AMX, &["amx-tile"]),
    ("amx-tile", AMX, &[]),
    ("apxf", Unstable("apx_target_feature"), &[]),
    ("avx", Stable, &["sse4.2"]),
    ("avx2", Stable, &["avx"]),
    ("avx10.1", AVX10, &AVX512),
    (
        "avx10.2",
        AVX10,
        &["avx10.1", "avxvnni", "avxvnniint8", "avxvnniint16"],
    ),
    ("avx512bf16", Stable, &["avx512bw"]),
    ("avx512bitalg", Stable, &["avx512bw"]),
    ("avx512bw", Stable, &["avx512f"]),
    ("avx512cd", Stable, &["avx512f"]),
    ("avx512dq", Stable, &["avx512f"]),
    ("avx512f", Stable, &["avx2", "fma", "f16c"]),
    ("avx512fp16", Stable, &["avx512bw"]),
    ("avx512ifma", Stable, &["avx512f"]),
    ("avx512vbmi", Stable, &["avx512bw"]),
    ("avx512vbmi2", Stable, &["avx512bw"]),
    ("avx512vl", Stable, &["avx512f"]),
    ("avx512vnni", Stable, &["avx512f"]),
    ("avx512vp2intersect", Stable, &["avx512f"]),
    ("avx512vpopcntdq", Stable, &["avx512f"]),
    ("avxifma", Stable, &["avx2"]),
    ("avxneconvert", Stable, &["avx2"]),
    ("avxvnni", Stable, &["avx2"]),
    ("avxvnniint8", Stable, &["avx2"]),
    ("avxvnniint16", Stable, &["avx2"]),
    ("bmi1", Stable, &[]),
    ("bmi2", Stable, &[]),
    ("clflushopt", Unstable("clflushopt_target_feature"), &[]),
    ("cmpxchg16b", Stable, &[]),
    ("ermsb", Unstable("ermsb_target_feature"), &[]),
    ("f16c", Stable, &["avx"]),
    ("fma", Stable, &["avx"]),
    ("fma4", Unstable("fma4_target_feature"), &["avx", "sse4a"]),
    ("fxsr", Stable, &[]),
    ("gfni", Stable, &["sse2"]),
    ("kl", Stable, &["sse2"]),
    ("lahfsahf", Unstable("lahfsahf_target_feature"), &[]),
    ("lzcnt", Stable, &[]),
    ("movbe", Stable, &[]),
    ("movrs", Unstable("movrs_target_feature"), &[]),
    ("pclmulqdq", Stable, &["sse2"]),
    ("popcnt", Stable, &[]),
    ("prfchw", Unstable("prfchw_target_feature"), &[]),
    ("rdrand", Stable, &[]),
    ("rdseed", Stable, &[]),
    ("retpoline-external-thunk", Forbidden, &[]),
    ("retpoline-indirect-branches", Forbidden, &[]),
    ("retpoline-indirect-calls", Forbidden, &[]),
    ("rtm", Unstable("rtm_target_feature"), &[]),
    ("sha", Stable, &["sse2"]),
    ("sha512", Stable, &["avx2"]),
    ("sm3", Stable, &["avx"]),
    ("sm4", Stable, &["avx2"]),
    ("soft-float", Forbidden, &[]),
    ("sse", Stable, &[]),
    ("sse2", Stable, &["sse"]),
    ("sse3", Stable, &["sse2"]),
    ("sse4.1", Stable, &["ssse3"]),
    ("sse4.2", Stable, &["sse4.1"]),
    ("sse4a", Stable, &["sse3"]),
    ("ssse3", Stable, &["sse3"]),
    ("tbm", Stable, &[]),
    ("vaes", Stable, &["avx2", "aes"]),
    ("vpclmulqdq", Stable, &["avx", "pclmulqdq"]),
    ("widekl", Stable, &["kl"]),
    ("x87", Unstable("x87_target_feature"), &[]),
    (
        "xop",
        Unstable("xop_target_feature"),
        &["fma4", "avx", "sse4a"],
    ),
    ("xsave", Stable, &[]),
    ("xsavec", Stable, &["xsave"]),
    ("xsaveopt", Stable, &["xsave"]),
    ("xsaves", Stable, &["xsave"]),
];

/// A function's target features: its enabled set and whether it is
/// declared safe (rustc's `SafeTargetFeatures`, whose signature is
/// `unsafe`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FnFeatures {
    pub set: Features,
    pub safe: bool,
}

/// A set of a [`Table`]'s features by index.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Features(pub u128);

impl Features {
    pub const EMPTY: Features = Features(0);

    /// Whether every feature of `other` is in the set.
    pub fn holds(self, other: Features) -> bool {
        other.0 & !self.0 == 0
    }

    pub fn union(self, other: Features) -> Features {
        Features(self.0 | other.0)
    }
}

/// The features of a target.
#[derive(Clone, Copy)]
pub struct Table(Platform);

impl Table {
    pub fn of(platform: Platform) -> Table {
        Table(platform)
    }

    fn rows(self) -> &'static [Row] {
        match self.0 {
            Platform::X86_64Linux => X86,
            Platform::AArch64Linux => AARCH64,
            Platform::Wasm32Wasi => WASM,
        }
    }

    /// Whether a function with features is unsafe to call from one without
    /// them. WebAssembly's belong to the whole module, which a host refuses if
    /// it does not have them.
    pub fn restrict_calls(self) -> bool {
        self.0 != Platform::Wasm32Wasi
    }

    /// The index of feature `name`.
    pub fn index(self, name: &str) -> Option<usize> {
        self.rows().iter().position(|&(n, ..)| n == name)
    }

    /// Whether `set` holds feature `name`: not if it is another target's.
    pub fn has(self, set: Features, name: &str) -> bool {
        self.index(name).is_some_and(|at| set.0 & (1 << at) != 0)
    }

    /// The names rustc supports for `#[target_feature]` and
    /// `cfg(target_feature)` (excluding forbidden features).
    pub fn supported_names(self) -> impl Iterator<Item = &'static str> {
        self.rows()
            .iter()
            .filter(|&&(_, stability, _)| stability != Stability::Forbidden)
            .map(|&(name, ..)| name)
    }

    /// The stability of the feature at `at`.
    pub fn stability(self, at: usize) -> Stability {
        self.rows()[at].1
    }

    /// The feature at `at` with everything it implies.
    pub fn enabled(self, at: usize) -> Features {
        static CLOSURES: [OnceLock<Vec<u128>>; Platform::ALL.len()] =
            [const { OnceLock::new() }; Platform::ALL.len()];
        let closures = CLOSURES[self.0 as usize].get_or_init(|| self.closures());
        Features(closures[at])
    }

    fn closures(self) -> Vec<u128> {
        let rows = self.rows();
        let mut sets: Vec<u128> = (0..rows.len()).map(|at| 1 << at).collect();
        // The implications are acyclic and shallow: iterate to a fixed
        // point over the rows.
        let mut changed = true;
        while changed {
            changed = false;
            for (at, &(_, _, implied)) in rows.iter().enumerate() {
                let mut set = sets[at];
                for name in implied {
                    let i = self.index(name).expect("an implied feature of the table");
                    set |= sets[i];
                }
                if set != sets[at] {
                    sets[at] = set;
                    changed = true;
                }
            }
        }
        sets
    }
}

/// One `enable = "..."` element: its decoded string and its offset.
pub struct Request {
    pub value: String,
    pub at: u32,
    /// Tokens follow the value before the next comma: [`COMMA`] once its
    /// names are valid (the reference's order, `tf/p/e03`, `tf/q/f5`).
    pub trailing: bool,
}

/// A malformed `#[target_feature]` input's message and its offset when
/// not the attribute's.
#[derive(Clone, Copy, Debug)]
pub struct RequestError {
    pub message: &'static str,
    pub at: Option<u32>,
}

impl RequestError {
    fn new(message: &'static str) -> RequestError {
        RequestError { message, at: None }
    }
}

impl From<&'static str> for RequestError {
    fn from(message: &'static str) -> RequestError {
        RequestError::new(message)
    }
}

/// The requests of a `#[target_feature]` input, or the reference's
/// message for a malformed one (reported at the attribute, a string's
/// escape error at the string). A value token may be a captured string
/// literal, which `captured` reads
/// ([`crate::expand::State::captured_str`]).
pub fn requests(
    forest: &Forest,
    src: &str,
    input: AttrInput,
    captured: &dyn Fn(&crate::tree::Node) -> Option<String>,
) -> Result<Vec<Request>, RequestError> {
    let AttrInput::Group(group) = input else {
        return Err(PARENS.into());
    };
    if forest.node(group).group() != Some(Delim::Paren) {
        return Err(FORM.into());
    }
    let children = forest.children(group);
    if children.is_empty() {
        return Err(EMPTY.into());
    }
    let mut out = Vec::new();
    let mut start = children.start;
    while start < children.end {
        let end = forest.find_sibling(start, children.end, Punct::Comma);
        let named = end >= start + 2
            && matches!(
                crate::tree::ident_name(src, forest.node(start)),
                Some(("enable", _))
            )
            && forest.node(start + 1).is_punct(Punct::Eq);
        if !named {
            return Err(ENABLE.into());
        }
        // The value is the first token: a string literal (its decoding
        // error the message) or a captured one.
        let first = start + 2;
        let value = match (first < end).then(|| forest.node(first).kind) {
            Some(NodeKind::Token(kind @ (TokenKind::Str | TokenKind::RawStr))) => {
                let token = crate::lexer::Token {
                    span: forest.node(first).span,
                    kind,
                };
                let mut scratch = Vec::new();
                match crate::literal::decode(src, token, &mut scratch) {
                    Ok(Some(crate::literal::Literal::Str(value))) => Some(value.to_owned()),
                    // A suffix is the attribute's error, an escape the
                    // literal's (`tf/p/e11`, `tf/q/f12`).
                    Err(error) => {
                        return Err(match error.kind {
                            crate::literal::LiteralErrorKind::NonNumericSuffix => {
                                RequestError::new(error.kind.message())
                            }
                            kind => RequestError {
                                message: kind.message(),
                                at: Some(token.span.lo),
                            },
                        });
                    }
                    _ => None,
                }
            }
            Some(NodeKind::Group(_)) | None => None,
            Some(_) => captured(forest.node(first)),
        };
        let Some(value) = value else {
            return Err(LITERAL.into());
        };
        out.push(Request {
            value,
            at: forest.node(start).span.lo,
            trailing: end > first + 1,
        });
        start = end + 1;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn implications_are_transitive() {
        let table = Table::of(Platform::X86_64Linux);
        let enabled = |name| table.enabled(table.index(name).unwrap());
        let avx = enabled("avx");
        assert!(
            ["sse2", "sse", "sse4.2"]
                .iter()
                .all(|name| table.has(avx, name))
        );
        assert!(!table.has(avx, "avx2"));
        assert!(!enabled("sse").holds(enabled("sse2")));
        assert!(table.has(enabled("avx10.1"), "avx512bw"));
        assert!(table.has(enabled("aes"), "sse"));
        assert_eq!(table.index(""), None);
        assert_eq!(table.index("neon"), None);
        let arm = Table::of(Platform::AArch64Linux);
        let newest = arm.enabled(arm.index("v9.5a").unwrap());
        assert!(
            ["neon", "sve2", "lse", "wfxt"]
                .iter()
                .all(|name| arm.has(newest, name))
        );
        assert!(!arm.has(newest, "sme"));
        assert_eq!(arm.index("sse2"), None);
    }

    #[test]
    fn supported_names_are_unique_and_non_forbidden() {
        for (platform, known) in Platform::ALL.into_iter().zip([78, 93, 15]) {
            let table = Table::of(platform);
            assert!(table.rows().len() <= 128);
            let mut names: Vec<&str> = table.supported_names().chain(["crt-static"]).collect();
            names.sort_unstable();
            let count = names.len();
            names.dedup();
            assert_eq!((names.len(), count), (known, known));
            let forbidden = ["soft-float", "retpoline-external-thunk", "reserve-x18"];
            assert!(!forbidden.iter().any(|name| names.contains(name)));
        }
    }
}
