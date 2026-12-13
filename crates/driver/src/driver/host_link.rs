// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/src/driver/host_link.h.
use crate::compat::byte_string::ByteString;

pub use super::host_link_cpp::{host_link_available, parse_host_link_option, run_host_linker};

pub struct HostLinkArgument {
    pub before_input: usize,
    pub value: ByteString,
}

#[derive(Default)]
pub struct HostLinkOptions {
    pub internal: bool,
    pub shared: bool,
    pub pie: i32,
    pub arguments: Vec<HostLinkArgument>,
}

pub struct HostLinkObjects {
    pub(super) paths: Vec<ByteString>,
    pub(super) directory: ByteString,
}

impl Default for HostLinkObjects {
    fn default() -> Self {
        let directory = ByteString::new();
        let paths = Vec::new();
        Self { paths, directory }
    }
}

impl HostLinkObjects {
    pub fn deleted_copy_construct(_other: &Self, unavailable: std::convert::Infallible) -> Self {
        match unavailable {}
    }

    pub fn deleted_copy_assign(
        &mut self,
        _other: &Self,
        unavailable: std::convert::Infallible,
    ) -> &mut Self {
        match unavailable {}
    }
}
