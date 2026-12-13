// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/src/driver/toolchain.h. Out-of-line bodies stay in .cpp.
//! ParseUnit supplies the original SyntaxUnit::parse grammar call, following
//! the existing raw-owner callback representation of parser bodies.
pub use super::toolchain_cpp::{
    c_environment_option, c_source_filename, configure_c_environment, configure_source_language,
    debug_info_request, debug_type_request, diagnostic_option, embed_directory_option,
    fixed_x18_option, float_contract_option, language_standard, ms_anonymous_structs_option,
    run_query, run_toolchain, source_lex_option, sse_option, trivial_auto_var_init_option,
};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SourceExceptions {
    Default,
    Enabled,
    Disabled,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CEnvironment {
    TargetDefault,
    Hosted,
    Freestanding,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FloatContract {
    Off,
    Scoped,
    Fast,
}
