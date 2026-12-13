//! Translation of dev/src/native/object/host_builtins.h.
use std::ffi::CStr;

pub const kHostBuiltinCount: usize = 9;
pub const kHostBuiltins: [[&CStr; 2]; kHostBuiltinCount] = [
    [c"cppgm_builtin_strlen", c"strlen"],
    [c"cppgm_builtin_memcpy", c"memcpy"],
    [c"cppgm_builtin_memmove", c"memmove"],
    [c"cppgm_builtin_memset", c"memset"],
    [c"cppgm_builtin_memcmp", c"memcmp"],
    [c"cppgm_builtin_operator_new", c"_Znwm"],
    [c"cppgm_builtin_operator_new_array", c"_Znam"],
    [c"cppgm_builtin_operator_delete", c"_ZdlPv"],
    [c"cppgm_builtin_operator_delete_array", c"_ZdaPv"],
];
