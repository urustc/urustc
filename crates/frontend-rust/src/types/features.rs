//! The unstable features the type rules ask for, per crate of the graph.
//!
//! rustc's gates are per crate: an application beside a source `core`
//! does not inherit the features `core` requests (`fn f(x: str)`,
//! `Option<!>` and `try { }` in a hosted program). Each crate's root
//! attributes are read once, under that crate's configuration, and a
//! rule asks for the crate whose syntax it judges.

use super::Cx;
use crate::names::{Crate, FxMap, walk};

/// A feature some type rule asks for, the `rustc_coherence_is_core` root
/// attribute among them.
#[derive(Clone, Copy)]
pub(super) enum Feature {
    AbiUnadjusted,
    /// `asm!` for a target where its form is not settled.
    AsmExperimentalArch,
    /// `asm!` may have both label operands and outputs.
    AsmGotoWithOutputs,
    /// `adt_const_params` or `min_adt_const_params` (aggregate const
    /// parameter types).
    AdtConstParams,
    /// Custom auto traits.
    AutoTraits,
    /// `#![rustc_coherence_is_core]`: inherent impls of primitive types
    /// ([`super::inherent::primitive_owner`]).
    CoherenceIsCore,
    /// Functions may be defined with a variadic tail.
    CVariadic,
    ConstClosures,
    ConstDestruct,
    DiagnosticOnConst,
    DiagnosticOnMove,
    F16,
    F128,
    GenBlocks,
    InherentAssociatedTypes,
    /// A source core [`super::specialize`].
    MinSpecialization,
    /// A source core source providers.
    NegativeImpls,
    NeverType,
    OffsetOfEnum,
    /// A function may be `#[rustc_comptime]`.
    RustcAttrs,
    SimdFfi,
    Specialization,
    SuperLet,
    TransparentUnions,
    TryBlocks,
    /// The callable traits' members may declare the `"rust-call"`
    /// convention.
    UnboxedClosures,
    /// Unsized by-value parameters (core's `intrinsics::forget<T:
    /// ?Sized>(_: T)`).
    UnsizedFnParams,
    /// core: `impl<F: FnPtr> PartialEq for F` beside `impl
    /// PartialEq<&B> for &A`.
    WithNegativeCoherence,
}

/// The feature `#![feature(word)]` requests.
fn requested(word: &str) -> Option<Feature> {
    Some(match word {
        "abi_unadjusted" => Feature::AbiUnadjusted,
        "asm_experimental_arch" => Feature::AsmExperimentalArch,
        "asm_goto_with_outputs" => Feature::AsmGotoWithOutputs,
        "adt_const_params" | "min_adt_const_params" => Feature::AdtConstParams,
        "auto_traits" => Feature::AutoTraits,
        "c_variadic" => Feature::CVariadic,
        "const_closures" => Feature::ConstClosures,
        "const_destruct" => Feature::ConstDestruct,
        "diagnostic_on_const" => Feature::DiagnosticOnConst,
        "diagnostic_on_move" => Feature::DiagnosticOnMove,
        "f16" => Feature::F16,
        "f128" => Feature::F128,
        "gen_blocks" => Feature::GenBlocks,
        "inherent_associated_types" => Feature::InherentAssociatedTypes,
        "min_specialization" => Feature::MinSpecialization,
        "negative_impls" => Feature::NegativeImpls,
        "never_type" => Feature::NeverType,
        "offset_of_enum" => Feature::OffsetOfEnum,
        "rustc_attrs" => Feature::RustcAttrs,
        "simd_ffi" => Feature::SimdFfi,
        "specialization" => Feature::Specialization,
        "super_let" => Feature::SuperLet,
        "transparent_unions" => Feature::TransparentUnions,
        "try_blocks" => Feature::TryBlocks,
        "unboxed_closures" => Feature::UnboxedClosures,
        "unsized_fn_params" => Feature::UnsizedFnParams,
        "with_negative_coherence" => Feature::WithNegativeCoherence,
        _ => return None,
    })
}

/// Each crate's requested features, a bit of [`Feature`] each: the root
/// crate's, then the whole-graph guests'.
pub(super) struct Features(Vec<u32>);

/// Each crate's requests by name, for the library's features.
pub type Requests = Vec<FxMap<Box<str>, ()>>;

impl Features {
    pub(super) fn of(k: &Crate, expansion: &crate::expand::State) -> (Features, Requests) {
        let mut requests = Requests::new();
        let configs = std::iter::once(&expansion.config).chain(&expansion.guest_configs);
        let crates = configs.enumerate().map(|(krate, config)| {
            let root = &k.files[k.modules[k.root_of_crate(krate as u32) as usize].file as usize];
            let attrs = walk::effective_attrs(&root.ast, &root.text, config, root.ast.root())
                .unwrap_or_default();
            let core =
                walk::has_word_attr(&root.ast, &root.text, &attrs, "rustc_coherence_is_core")
                    .then_some(Feature::CoherenceIsCore);
            let words = walk::listed_words(&root.ast, &root.text, &attrs, "feature");
            requests.push(words.iter().map(|&word| (word.into(), ())).collect());
            (words.into_iter())
                .filter_map(requested)
                .chain(core)
                .fold(0, |set, feature| set | 1 << feature as u32)
        });
        let features = Features(crates.collect());
        (features, requests)
    }

    fn has(&self, krate: u32, feature: Feature) -> bool {
        self.0[krate as usize] & 1 << feature as u32 != 0
    }

    /// Whether any crate of the graph requests `feature`.
    pub(super) fn any(&self, feature: Feature) -> bool {
        self.0.iter().any(|set| set & 1 << feature as u32 != 0)
    }
}

impl Cx<'_> {
    /// Whether the crate of unit `file` requests `feature`.
    pub(super) fn feature(&self, file: u32, feature: Feature) -> bool {
        self.features.has(self.k.crate_of_file(file), feature)
    }

    /// Whether the constants of `file`'s crate may run a `const`
    /// destructor.
    pub(super) fn destructs_const(&self, file: u32) -> bool {
        let krate = self.k.crate_of_file(file);
        runs_destructors(
            self.k,
            krate,
            self.features.has(krate, Feature::ConstDestruct),
        )
    }

    /// Whether definition `def`'s own crate requests `feature`.
    pub(super) fn feature_of(&self, def: u32, feature: Feature) -> bool {
        self.features.has(self.k.crate_of_def(def), feature)
    }

    /// How impl `self_def`'s crate specializes: 2 under `specialization`,
    /// 1 under `min_specialization`, else 0 (rustc asks the specializing
    /// impl's crate).
    pub(super) fn specialization_of(&self, self_def: u32) -> u8 {
        if self.feature_of(self_def, Feature::Specialization) {
            2
        } else {
            u8::from(self.feature_of(self_def, Feature::MinSpecialization))
        }
    }

    /// Whether inherent impls of unit `file` may name a primitive: in a
    /// crate whose coherence is the core's, or a library crate of the
    /// graph (rustc's `rustc_allow_incoherent_impl` members, which need
    /// `rustc_attrs`: alloc's `impl<T> [T]`).
    pub(super) fn owns_primitives(&self, file: u32) -> bool {
        self.feature(file, Feature::CoherenceIsCore) || self.extends_foreign(file)
    }

    /// Whether unit `file` is a library crate's over the core that may
    /// declare members of another crate's types (rustc's
    /// `rustc_allow_incoherent_impl`): a guest of the graph, or a library
    /// compiled by itself.
    pub(super) fn extends_foreign(&self, file: u32) -> bool {
        (self.k.source_library || self.k.crate_of_file(file) != 0)
            && self.feature(file, Feature::RustcAttrs)
    }
}

/// Whether crate `krate`'s constants may destroy a value whose destructor
/// is `const` (rustc's `LiveDrop` gate): it requests `const_destruct`, or
/// is the course's root crate, which the reference does not gate.
pub fn runs_destructors(k: &crate::names::Crate, krate: u32, requested: bool) -> bool {
    requested || krate == 0 && !k.hosted
}
