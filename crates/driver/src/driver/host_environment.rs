// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/src/driver/host_environment.h.
//! The declarations retain their bodies in the separately mapped .cpp module.
pub use super::host_environment_cpp::{
    add_host_environment, builtin_template_declarations, configure_target_environment,
    host_link_command, host_query, host_stdlib_selected, prune_include_paths,
    select_standard_includes,
};

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandardIncludes {
    All,
    COnly,
    None,
}
