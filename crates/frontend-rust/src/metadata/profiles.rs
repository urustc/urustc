//! Source profiles: what an artifact's templates hold, which its clients
//! check, and the role a crate has in a source sysroot.

/// A crate's role in the selected source sysroot (PA31).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SourceRole {
    #[default]
    None,
    /// `--source-core NAME@DISAMBIGUATOR`: the crate is the source core,
    /// whose language items stand for the library's, built for
    /// `--source-profile PROFILE` when it publishes metadata. An ordinary
    /// library built for [`BOOTSTRAP_PROFILE`] is the source provider of
    /// its own identity (PA29): it publishes every definition and its
    /// checked bodies as templates, as a source core does.
    Core { profile: Option<String> },
    /// `--source-client NAME@DISAMBIGUATOR`: the crate uses that
    /// provider's source declarations. One built for
    /// [`LIBRARY_PROFILE`] is a library of the hosted
    /// toolchain (PA46): it is compiled by a source core's rules, as a
    /// guest of a whole graph is, and provides its own definitions.
    Client {
        name: String,
        disambiguator: String,
        library: bool,
    },
}

impl SourceRole {
    /// Whether the crate is compiled by a source core's rules and
    /// provides its definitions to its clients: a source core, or a
    /// library of the hosted toolchain (PA46).
    pub fn provides(&self) -> bool {
        match self {
            SourceRole::None => false,
            SourceRole::Core { .. } => true,
            SourceRole::Client { library, .. } => *library,
        }
    }

    /// The source profile the crate's metadata is published for.
    pub fn profile(&self) -> Option<&str> {
        match self {
            SourceRole::Core { profile } => profile.as_deref(),
            SourceRole::Client { library: true, .. } => Some(LIBRARY_PROFILE),
            _ => None,
        }
    }
}

/// The source profiles a source core may be built for (PA31).
pub const SOURCE_PROFILES: &[&str] = &[
    "module-contracts-v2",
    "module-availability-v3",
    "module-definitions-v5",
    "module-compatibility-v6",
    "module-callables-v7",
    "module-safety-v8",
    "module-conversions-v9",
    "module-nominals-v10",
    "module-compiler-operations-v11",
    "module-branches-v12",
    "module-bodies-v13",
    PROVIDING_PROFILE,
    BOOTSTRAP_PROFILE,
    GENERATED_PROFILE,
    PROVIDED_CONTRACTS,
    LIBRARY_PROFILE,
    HOSTED_CORE_PROFILE,
];

/// The source profile whose clients resolve trait-qualified callables
/// after typing (PA29).
pub const PROVIDED_CONTRACTS: &str = "provided-contracts-v1";

/// The descriptor of an ordinary library's artifact whose generic
/// functions travel as templates (the reference's row version zero,
/// PA29); no `--source-profile` names it.
pub const ROW_ZERO_PROFILE: &str = "ordinary-generic-templates";

/// The ordinary library profile whose bodies travel as templates (PA29).
pub const BOOTSTRAP_PROFILE: &str = "bootstrap-bodies-v15";

/// The source profile whose templates include generated bodies (PA43).
pub const GENERATED_PROFILE: &str = "module-generated-bodies-v16";

/// The source profile whose core compiles its concrete functions in its
/// own unit for its clients (PA32, [`HEAD_PROVIDED`]) and shares its type
/// identities with them ([`crate::types::typeid`]). An earlier profile's
/// clients instantiate every body themselves, as the reference's text
/// does.
pub const PROVIDING_PROFILE: &str = "module-body-operations-v14";

/// The source profile of a library of the hosted toolchain (PA46): a
/// client of a source core, compiled by its rules and provided as it is.
pub const LIBRARY_PROFILE: &str = "library-bodies-v1";

/// The source profile of the hosted toolchain's core (PA46).
pub const HOSTED_CORE_PROFILE: &str = "hosted-core-bodies-v1";

/// Whether an artifact of source profile `profile` is a provider's: its
/// unit defines its concrete functions for its clients.
pub fn is_providing(profile: &str) -> bool {
    profile == PROVIDING_PROFILE || is_hosted(profile)
}

/// Whether a source profile is one of the hosted toolchain's crates
/// ([`crate::names::Crate::hosted`]): its core or another library.
pub fn is_hosted(profile: &str) -> bool {
    profile == HOSTED_CORE_PROFILE || profile == LIBRARY_PROFILE
}

/// A crate disambiguator: 1 to 64 ASCII letters, digits and `_`.
pub fn is_disambiguator(value: &str) -> bool {
    (1..=64).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

/// A crate name: an ASCII identifier of at most 64 bytes other than `_`.
pub fn is_crate_name(value: &str) -> bool {
    let mut bytes = value.bytes();
    value != "_"
        && value.len() <= 64
        && bytes
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
