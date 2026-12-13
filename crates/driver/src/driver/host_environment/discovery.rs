// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/src/driver/host_environment.cpp.
use super::builtin_host_configuration;
use super::feature_probes_h::{FeatureModes, IsLanguageFeatureMacro};
use super::host_environment_h::StandardIncludes;
use super::integer_predefines_h::target_integer_predefines;
use super::preprocessor_h::PreprocessorOptions;
use super::source_language_h::{CEdition, SourceLanguage};
use super::target_h::{Target, host_target};
use super::target_model_h as target_model;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::vector;
use crate::failure::Failure;

pub fn select_standard_includes(arg: &ByteString, includes: &mut StandardIncludes) -> bool {
    if arg.as_bytes() == b"-nostdinc" {
        *includes = StandardIncludes::None;
    } else if arg.as_bytes() != b"-nostdinc++" {
        return false;
    } else if *includes != StandardIncludes::None {
        *includes = StandardIncludes::COnly;
    }
    true
}

pub fn prune_include_paths(options: &mut PreprocessorOptions) -> Result<(), StringError> {
    use crate::compat::file_input::{path_prefix, stat_path};
    let mut seen = Vec::new();
    let identity = |path: &ByteString| {
        let status = stat_path(path_prefix(path))?;
        if status.mode & 0o170000 != 0o040000 {
            return None;
        }
        Some((status.device, status.inode))
    };
    let first = |path: &ByteString, seen: &mut Vec<_>| -> Result<bool, StringError> {
        let Some(id) = identity(path) else {
            return Ok(true);
        };
        for other in seen.iter() {
            if *other == id {
                return Ok(false);
            }
        }
        vector::push(seen, id)?;
        Ok(true)
    };
    let mut system = Vec::new();
    for path in &options.system_include_paths {
        if first(path, &mut seen)? {
            vector::push_string_copy(&mut system, path)?;
        }
    }
    let mut user = Vec::new();
    for path in &options.include_paths {
        if first(path, &mut seen)? {
            vector::push_string_copy(&mut user, path)?;
        }
    }
    if !options.quote_include_paths.is_empty() {
        seen.clear();
        let mut quote = Vec::new();
        for path in &options.quote_include_paths {
            if first(path, &mut seen)? {
                vector::push_string_copy(&mut quote, path)?;
            }
        }
        let angle = if user.is_empty() { &system } else { &user };
        if let (Some(last), Some(first)) = (quote.last(), angle.first())
            && let Some(before) = identity(last)
            && let Some(after) = identity(first)
            && before == after
        {
            quote.pop();
        }
        std::mem::swap(&mut options.quote_include_paths, &mut quote);
    }
    std::mem::swap(&mut options.system_include_paths, &mut system);
    std::mem::swap(&mut options.include_paths, &mut user);
    Ok(())
}

macro_rules! atomic_lock_free {
    ($name:literal, $value:literal) => {
        concat!(
            "#define __GCC_ATOMIC_",
            $name,
            "_LOCK_FREE ",
            $value,
            "\n",
            "#define __CLANG_ATOMIC_",
            $name,
            "_LOCK_FREE ",
            $value,
            "\n"
        )
    };
}

macro_rules! scalar_atomics {
    ($value:literal) => {
        concat!(
            atomic_lock_free!("BOOL", $value),
            atomic_lock_free!("CHAR", $value),
            atomic_lock_free!("CHAR16_T", $value),
            atomic_lock_free!("CHAR32_T", $value),
            atomic_lock_free!("WCHAR_T", $value),
            atomic_lock_free!("SHORT", $value),
            atomic_lock_free!("INT", $value),
            atomic_lock_free!("LONG", $value),
            atomic_lock_free!("LLONG", $value),
            atomic_lock_free!("POINTER", $value)
        )
    };
}

fn configure_target_atomics(
    options: &mut PreprocessorOptions,
    wasm_atomics: bool,
) -> Result<(), StringError> {
    let wasm = target_model::is_wasm(options.target);
    let c_source = options.language == SourceLanguage::C;
    options.atomics_enabled = !wasm || wasm_atomics;
    if !c_source && options.target == host_target() && options.target != Target::AArch64Linux {
        return Ok(());
    }
    const {
        assert!(target_model::inline_atomic_max_bytes >= 8);
    }
    let mut text = ByteString::from_bytes(if options.atomics_enabled {
        scalar_atomics!("2").as_bytes()
    } else {
        scalar_atomics!("0").as_bytes()
    })?;
    text.append(b"#define __GCC_ATOMIC_TEST_AND_SET_TRUEVAL 1\n")?;
    if if c_source {
        options.c_edition >= CEdition::C23
    } else {
        options.cxx_edition >= 20
    } {
        text.append(if options.atomics_enabled {
            atomic_lock_free!("CHAR8_T", "2").as_bytes()
        } else {
            atomic_lock_free!("CHAR8_T", "0").as_bytes()
        })?;
    }
    if wasm && wasm_atomics {
        text.append(b"#define __wasm_atomics__ 1\n")?;
    }
    if !options.atomics_enabled && c_source && options.c_edition >= CEdition::C11 {
        text.append(b"#define __STDC_NO_ATOMICS__ 1\n")?;
    }
    options.command_line.insert_prefix(text.as_bytes())
}

pub fn configure_target_environment(
    options: &mut PreprocessorOptions,
    target: Target,
    wasm_atomics: bool,
) -> Result<(), Failure> {
    options.target = target;
    if options.short_wchar {
        if options.language != SourceLanguage::C {
            return Err(Failure::invocation(b"-fshort-wchar requires C input")?);
        }
        options.command_line.insert_prefix(
            b"\
#undef __WCHAR_TYPE__\n#define __WCHAR_TYPE__ short unsigned int\n\
#undef __SIZEOF_WCHAR_T__\n#define __SIZEOF_WCHAR_T__ 2\n\
#undef __WCHAR_WIDTH__\n#define __WCHAR_WIDTH__ 16\n\
#undef __WCHAR_MAX__\n#define __WCHAR_MAX__ 65535\n\
#undef __WCHAR_MIN__\n#define __WCHAR_MIN__ 0\n\
#undef __WCHAR_UNSIGNED__\n#define __WCHAR_UNSIGNED__ 1\n",
        )?;
    }
    configure_target_atomics(options, wasm_atomics)?;
    if target_model::is_aarch64(target) {
        super::aarch64_environment_h::configure_aarch64_environment(options)?;
        return Ok(());
    }
    if target_model::is_wasm(target) {
        super::wasm_environment_h::configure_wasm_environment(options)?;
        return Ok(());
    }
    if target == Target::Linux && target == host_target() {
        return Ok(());
    }
    if target != host_target() {
        options
            .command_line
            .insert_prefix(target_integer_predefines(target)?.as_bytes())?;
    }
    options.command_line.insert_prefix(if target == Target::MacOS {
        b"#undef __linux__\n#undef __linux\n#undef __gnu_linux__\n#undef __ELF__\n#define __APPLE__ 1\n#define __MACH__ 1\n"
    } else {
        b"#undef __APPLE__\n#undef __MACH__\n#define __linux__ 1\n#define __linux 1\n#define __ELF__ 1\n"
    })?;
    if target_model::is_i386(target) {
        options.command_line.insert_prefix(
            b"\
#undef __x86_64\n#undef __x86_64__\n#undef __amd64\n#undef __amd64__\n\
#undef __LP64__\n#undef _LP64\n#define __ILP32__ 1\n\
#define __i386 1\n#define __i386__ 1\n\
#undef __SIZEOF_LONG_DOUBLE__\n#define __SIZEOF_LONG_DOUBLE__ 12\n",
        )?;
    }
    Ok(())
}

// Build-owned empty-input discovery is the existing equivalent of
// gen_builtin_host_config.pl. No host compiler is invoked by these queries.
const kHostCxx: &[u8] = builtin_host_configuration::COMMAND;
const kStdlibFlags: &[u8] = builtin_host_configuration::FLAGS;
const kTarget: &[u8] = builtin_host_configuration::TARGET;
const kVersion: &[u8] = builtin_host_configuration::VERSION;
const kSearchDirs: &[u8] = builtin_host_configuration::SEARCH;
const kHostPredefinedMacros: &[u8] = builtin_host_configuration::MACROS;
const kHostStrictPredefinedMacros: &[u8] = builtin_host_configuration::STRICT;
const kHostCPredefinedMacros: &[u8] = builtin_host_configuration::C_MACROS;
const kHostStrictCPredefinedMacros: &[u8] = builtin_host_configuration::C_STRICT;
const kCStandardIncludePaths: &[u8] = builtin_host_configuration::C_INCLUDES;
// The generated list contains nonempty paths, separated by newline, without
// a trailing newline. An empty blob represents the original null first slot.
const kStandardIncludePaths: &[u8] = builtin_host_configuration::INCLUDES;

fn OwnMacro(name: &[u8], length: usize) -> bool {
    if IsLanguageFeatureMacro(name, length as u32) {
        return true;
    }
    const kOwn: &[&[u8]] = &[
        b"__cplusplus",
        b"__STDC_HOSTED__",
        b"__DATE__",
        b"__TIME__",
        b"__FILE__",
        b"__LINE__",
        b"__CPPGM__",
        b"__CPPGM_AUTHOR__",
        b"__STDC__",
        b"__STDC_VERSION__",
        b"__STDC_NO_THREADS__",
        b"__STDC_NO_VLA__",
        b"__BITINT_MAXWIDTH__",
        b"__CHAR_UNSIGNED__",
        b"__POPCNT__",
        b"__OPTIMIZE__",
        b"__OPTIMIZE_SIZE__",
        b"__NO_INLINE__",
        b"__PIC__",
        b"__pic__",
        b"__PIE__",
        b"__pie__",
        b"__CET__",
        b"__STDCPP_DEFAULT_NEW_ALIGNMENT__",
        b"__cpp_aligned_new",
        b"__cpp_deduction_guides",
        b"__SSE__",
        b"__SSE2__",
        b"__SSE3__",
        b"__SSSE3__",
        b"__SSE4_1__",
        b"__SSE4_2__",
        b"__EXCEPTIONS",
        b"__GXX_RTTI",
        b"__FLT_EVAL_METHOD__",
    ];
    for own in kOwn {
        if own.len() == length && *own == &name[..length] {
            return true;
        }
    }
    false
}

fn UnsupportedTypeMacro(name: &[u8], length: usize) -> bool {
    const kPrefixes: &[&[u8]] = &[
        b"__BFLT16_",
        b"__FLT16_",
        b"__FLT32_",
        b"__FLT64_",
        b"__FLT128_",
        b"__FLT32X_",
        b"__FLT64X_",
        b"__FLT128X_",
    ];
    for prefix in kPrefixes {
        let size = prefix.len();
        if length >= size && &name[..size] == *prefix {
            return true;
        }
    }
    Named(name, length, b"__SIZEOF_FLOAT80__")
}

fn Named(name: &[u8], length: usize, spelling: &[u8]) -> bool {
    spelling.len() == length && spelling == &name[..length]
}

fn CxxMacro(name: &[u8], length: usize) -> bool {
    Named(name, length, b"__GNUG__")
        || (length >= 5 && &name[..5] == b"__GXX")
        || (length >= 6 && &name[..6] == b"__cpp_")
}

fn ReplacedCMacro(name: &[u8], length: usize) -> bool {
    const suffix: &[u8] = b"_LOCK_FREE";
    const gcc: &[u8] = b"__GCC_ATOMIC_";
    const clang: &[u8] = b"__CLANG_ATOMIC_";
    let suffix_size = suffix.len();
    (length > suffix_size
        && &name[length - suffix_size..length] == suffix
        && ((length >= gcc.len() && &name[..gcc.len()] == gcc)
            || (length >= clang.len() && &name[..clang.len()] == clang)))
        || Named(name, length, b"__GCC_ATOMIC_TEST_AND_SET_TRUEVAL")
        || Named(name, length, b"__STDC_NO_ATOMICS__")
        || Named(name, length, b"__GNUC_GNU_INLINE__")
        || Named(name, length, b"__GNUC_STDC_INLINE__")
        || Named(name, length, b"__STDC_EMBED_NOT_FOUND__")
        || Named(name, length, b"__STDC_EMBED_FOUND__")
        || Named(name, length, b"__STDC_EMBED_EMPTY__")
        || Named(name, length, b"__CHAR8_TYPE__")
        || Named(name, length, b"__BOOL_WIDTH__")
}

fn ReservedMacro(name: &[u8], length: usize) -> bool {
    length >= 2 && name[0] == b'_' && (name[1] == b'_' || (name[1] >= b'A' && name[1] <= b'Z'))
}

fn HostMacroText(modes: &FeatureModes, strict: bool) -> Result<ByteString, StringError> {
    let mut text = crate::compat::cpp_try!(ByteString::from_bytes(b"#define __STDC__ 1\n"));
    let c_source = modes.language == 0;
    let lines = if c_source {
        if strict {
            kHostStrictCPredefinedMacros
        } else {
            kHostCPredefinedMacros
        }
    } else if strict {
        kHostStrictPredefinedMacros
    } else {
        kHostPredefinedMacros
    };
    let mut line = 0;
    while line < lines.len() && lines[line] != 0 {
        let end = lines[line..]
            .iter()
            .position(|&b| b == b'\n')
            .map_or(lines.len(), |n| line + n);
        const kDefine: &[u8] = b"#define ";
        let prefix = kDefine.len();
        if end - line > prefix && &lines[line..line + prefix] == kDefine {
            let name = line + prefix;
            let mut name_end = name;
            while name_end < end && lines[name_end] != b' ' && lines[name_end] != b'(' {
                name_end += 1;
            }
            let length = name_end - name;
            if ReservedMacro(&lines[name..], length)
                && !OwnMacro(&lines[name..], length)
                && !UnsupportedTypeMacro(&lines[name..], length)
                && (!c_source
                    || (!CxxMacro(&lines[name..], length)
                        && !ReplacedCMacro(&lines[name..], length)))
            {
                crate::compat::cpp_try!(text.append(&lines[line..end]));
                crate::compat::cpp_try!(text.push_back(b'\n'));
            }
        }
        line = if end < lines.len() && lines[end] == b'\n' {
            end + 1
        } else {
            end
        };
    }
    if modes.language >= 20 {
        let gcc = b"#define __GCC_ATOMIC_CHAR_LOCK_FREE ";
        if text.as_bytes().windows(gcc.len()).any(|w| w == gcc) {
            text.append(b"#define __GCC_ATOMIC_CHAR8_T_LOCK_FREE __GCC_ATOMIC_CHAR_LOCK_FREE\n")?;
        }
        let clang = b"#define __CLANG_ATOMIC_CHAR_LOCK_FREE ";
        if text.as_bytes().windows(clang.len()).any(|w| w == clang) {
            text.append(
                b"#define __CLANG_ATOMIC_CHAR8_T_LOCK_FREE __CLANG_ATOMIC_CHAR_LOCK_FREE\n",
            )?;
        }
    }
    Ok(text)
}

const kBuiltinDeclarations: &[u8] = b"struct __va_list_tag { unsigned int gp_offset; unsigned int fp_offset; void* overflow_arg_area; void* reg_save_area; };\ntypedef __va_list_tag __builtin_va_list[1];\n";
const kBuiltinTemplateDeclarations: &[u8] = b"template<template<class _Tp, _Tp...> class _Sp, class _Tp, _Tp _Np> using __make_integer_seq = _Sp<_Tp, __integer_pack(_Np)...>;\ntemplate<unsigned long _Ip, class... _Tp> struct __cppgm_type_pack_element;\ntemplate<class _Hp, class... _Tp> struct __cppgm_type_pack_element<0, _Hp, _Tp...> { typedef _Hp type; };\ntemplate<unsigned long _Ip, class _Hp, class... _Tp> struct __cppgm_type_pack_element<_Ip, _Hp, _Tp...> : __cppgm_type_pack_element<_Ip - 1, _Tp...> {};\ntemplate<unsigned long _Ip, class... _Tp> using __type_pack_element = typename __cppgm_type_pack_element<_Ip, _Tp...>::type;\n";
pub fn builtin_template_declarations() -> &'static [u8] {
    kBuiltinTemplateDeclarations
}

fn IsDirectory(path: &ByteString) -> bool {
    crate::compat::file_input::stat_path(crate::compat::file_input::path_prefix(path))
        .is_some_and(|status| status.mode & 0o170000 == 0o040000)
}

fn Entries(directory: &ByteString) -> Result<Vec<ByteString>, StringError> {
    use crate::compat::process as host;
    let mut names = Vec::new();
    let Some(mut handle) = host::Directory::open(crate::compat::file_input::path_prefix(directory))
    else {
        return Ok(names);
    };
    while let Some(entry) = handle.next_entry() {
        let name = entry.name_cstr();
        if name.to_bytes().first() != Some(&b'.') {
            let value = ByteString::from_bytes(name.to_bytes())?;
            // As in C++, allocation failure before closedir leaves the foreign
            // DIR open; adding a Rust cleanup guard would change that lifetime.
            vector::push(&mut names, value)?;
        }
    }
    handle.close();
    crate::compat::string_sort::sort(&mut names, |a, b| a.as_bytes() < b.as_bytes());
    Ok(names)
}

fn IsVersion(name: &ByteString) -> bool {
    let name = name.as_bytes();
    if name.is_empty() || name[0] == b'.' || name[name.len() - 1] == b'.' {
        return false;
    }
    for &c in name {
        if c != b'.' && !c.is_ascii_digit() {
            return false;
        }
    }
    true
}

fn OlderVersion(a: &ByteString, b: &ByteString) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut i = 0;
    let mut j = 0;
    while i < a.len() || j < b.len() {
        let mut x = 0u64;
        let mut y = 0u64;
        while i < a.len() && a[i] != b'.' {
            x = x
                .wrapping_mul(10)
                .wrapping_add((a[i] as i8 as i64 - b'0' as i64) as u64);
            i += 1;
        }
        while j < b.len() && b[j] != b'.' {
            y = y
                .wrapping_mul(10)
                .wrapping_add((b[j] as i8 as i64 - b'0' as i64) as u64);
            j += 1;
        }
        if x != y {
            return x < y;
        }
        i += usize::from(i < a.len());
        j += usize::from(j < b.len());
    }
    false
}

// Physical field order retains C++ reverse member destruction. Named access
// and assignments below retain original declaration and publication order.
struct GccInstallation {
    version: ByteString,
    triple: ByteString,
    prefix: ByteString,
    directory: ByteString,
}
impl GccInstallation {
    fn new() -> Self {
        Self {
            directory: ByteString::new(),
            prefix: ByteString::new(),
            triple: ByteString::new(),
            version: ByteString::new(),
        }
    }
    fn library(&self) -> Result<ByteString, StringError> {
        let mut out = ByteString::concat(self.prefix.as_bytes(), b"/include/c++/")?;
        out.append(self.version.as_bytes())?;
        Ok(out)
    }
    fn target_library(&self) -> Result<ByteString, StringError> {
        let mut debian = ByteString::concat(self.prefix.as_bytes(), b"/include/")?;
        debian.append(self.triple.as_bytes())?;
        debian.append(b"/c++/")?;
        debian.append(self.version.as_bytes())?;
        if IsDirectory(&debian) {
            return ByteString::from_bytes(debian.as_bytes());
        }
        let mut own = self.library()?;
        own.append(b"/")?;
        own.append(self.triple.as_bytes())?;
        if IsDirectory(&own) {
            ByteString::from_bytes(own.as_bytes())
        } else {
            Ok(ByteString::new())
        }
    }
    fn usable(&self, c_only: bool) -> Result<bool, StringError> {
        let directory = ByteString::concat(self.directory.as_bytes(), b"/include")?;
        if !IsDirectory(&directory) {
            return Ok(false);
        }
        if c_only {
            return Ok(true);
        }
        let library = self.library()?;
        if !IsDirectory(&library) {
            return Ok(false);
        }
        let target = self.target_library()?;
        Ok(!target.as_bytes().is_empty())
    }
}

fn ParseInstallation(
    directory: &mut ByteString,
    out: &mut GccInstallation,
) -> Result<bool, StringError> {
    while directory.len() > 1 && directory.as_bytes()[directory.len() - 1] == b'/' {
        directory.erase_suffix(directory.len() - 1);
    }
    let mut slash = [0usize; 4];
    let mut at = directory.len();
    for found in &mut slash {
        at = if at == 0 {
            usize::MAX
        } else {
            directory.as_bytes()[..at]
                .iter()
                .rposition(|&c| c == b'/')
                .unwrap_or(usize::MAX)
        };
        if at == usize::MAX {
            return Ok(false);
        }
        *found = at;
    }
    if &directory.as_bytes()[slash[2] + 1..slash[1]] != b"gcc" {
        return Ok(false);
    }
    out.directory.assign(directory.as_bytes())?;
    out.prefix
        .move_assign(ByteString::from_bytes(&directory.as_bytes()[..slash[3]])?);
    out.triple.move_assign(ByteString::from_bytes(
        &directory.as_bytes()[slash[1] + 1..slash[0]],
    )?);
    out.version.move_assign(ByteString::from_bytes(
        &directory.as_bytes()[slash[0] + 1..],
    )?);
    Ok(!out.triple.as_bytes().is_empty() && !out.version.as_bytes().is_empty())
}

fn BuiltInstallation(out: &mut GccInstallation) -> Result<bool, StringError> {
    const kInclude: &[u8] = b"/include";
    let suffix = kInclude.len();
    for path in kStandardIncludePaths
        .split(|&b| b == b'\n')
        .filter(|p| !p.is_empty())
    {
        let directory = ByteString::from_bytes(path)?;
        if directory.len() > suffix
            && &directory.as_bytes()[directory.len() - suffix..] == kInclude
            && ParseInstallation(
                &mut ByteString::from_bytes(&directory.as_bytes()[..directory.len() - suffix])?,
                out,
            )?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn BuiltLibrary() -> Result<ByteString, StringError> {
    for path in kStandardIncludePaths
        .split(|&b| b == b'\n')
        .filter(|p| !p.is_empty())
    {
        // strstr uses the C-string prefix, not the entire generated byte blob.
        if path.windows(5).any(|p| p == b"/c++/") {
            return ByteString::from_bytes(path);
        }
    }
    Ok(ByteString::new())
}

fn DefaultCompilerVersion() -> Result<ByteString, StringError> {
    let mut path = ByteString::from_bytes(b"/usr/bin/g++")?;
    for _depth in 0..8 {
        let mut target = [0u8; 1024];
        let size = crate::compat::host_environment::read_link(&path, &mut target);
        if size <= 0 || size as usize == target.len() {
            break;
        }
        let link = ByteString::from_bytes(&target[..size as usize])?;
        // The source conditional combines const link with a prvalue: its
        // const result selects copy assignment, retaining path's allocation.
        let next = if link.as_bytes()[0] == b'/' {
            ByteString::from_bytes(link.as_bytes())?
        } else {
            let at = path
                .as_bytes()
                .iter()
                .rposition(|&c| c == b'/')
                .map_or(0, |n| n + 1);
            let mut next = ByteString::from_bytes(&path.as_bytes()[..at])?;
            next.append(link.as_bytes())?;
            next
        };
        path.assign(next.as_bytes())?;
    }
    let dash = path.as_bytes().iter().rposition(|&c| c == b'-');
    let version = if let Some(dash) = dash {
        ByteString::from_bytes(&path.as_bytes()[dash + 1..])?
    } else {
        ByteString::new()
    };
    if IsVersion(&version) {
        ByteString::from_bytes(version.as_bytes())
    } else {
        Ok(ByteString::new())
    }
}

fn FindInstallation(
    built: &GccInstallation,
    found: &mut GccInstallation,
    c_only: bool,
) -> Result<bool, StringError> {
    let at = built
        .triple
        .as_bytes()
        .iter()
        .position(|&c| c == b'-')
        .map_or(0, |n| n + 1);
    let architecture = ByteString::from_bytes(&built.triple.as_bytes()[..at])?;
    let wanted = DefaultCompilerVersion()?;
    let last = built
        .directory
        .as_bytes()
        .iter()
        .rposition(|&c| c == b'/')
        .unwrap();
    let triple_slash = built.directory.as_bytes()[..last]
        .iter()
        .rposition(|&c| c == b'/')
        .unwrap();
    // Empty slots have no resources; sequential construction in the existing
    // reverse-drop array preserves cleanup of every successfully built prefix.
    let mut roots =
        crate::compat::array::CppArray::new(std::array::from_fn::<_, 5, _>(|_| ByteString::new()));
    roots[0].move_assign(ByteString::from_bytes(
        &built.directory.as_bytes()[..triple_slash],
    )?);
    roots[1].move_assign(ByteString::from_bytes(b"/usr/lib/gcc")?);
    roots[2].move_assign(ByteString::from_bytes(b"/usr/lib64/gcc")?);
    roots[3].move_assign(ByteString::from_bytes(b"/usr/local/lib/gcc")?);
    roots[4].move_assign(ByteString::from_bytes(b"/usr/local/lib64/gcc")?);
    let mut any = false;
    let mut found_wanted = false;
    for r in 0..roots.len() {
        if r != 0 && roots[r].as_bytes() == roots[0].as_bytes() {
            continue;
        }
        let triples = Entries(&roots[r])?;
        for triple in &triples {
            if !triple.as_bytes().starts_with(architecture.as_bytes()) {
                continue;
            }
            let mut path = ByteString::concat(roots[r].as_bytes(), b"/")?;
            path.append(triple.as_bytes())?;
            let versions = Entries(&path)?;
            drop(path);
            for version in &versions {
                let mut candidate = GccInstallation::new();
                if !IsVersion(version) {
                    continue;
                }
                let mut directory = ByteString::concat(roots[r].as_bytes(), b"/")?;
                directory.append(triple.as_bytes())?;
                directory.append(b"/")?;
                directory.append(version.as_bytes())?;
                let unusable = !ParseInstallation(&mut directory, &mut candidate)?
                    || !candidate.usable(c_only)?;
                // The source by-value argument is caller-owned through the
                // complete short-circuit condition, including usable().
                drop(directory);
                if unusable {
                    continue;
                }
                let is_wanted = !wanted.as_bytes().is_empty()
                    && (version.as_bytes() == wanted.as_bytes() || {
                        let prefix = ByteString::concat(wanted.as_bytes(), b".")?;
                        version.as_bytes().starts_with(prefix.as_bytes())
                    });
                if !any
                    || (is_wanted && !found_wanted)
                    || (is_wanted == found_wanted && OlderVersion(&found.version, version))
                {
                    found.directory.assign(candidate.directory.as_bytes())?;
                    found.prefix.assign(candidate.prefix.as_bytes())?;
                    found.triple.assign(candidate.triple.as_bytes())?;
                    found.version.assign(candidate.version.as_bytes())?;
                    found_wanted = is_wanted;
                    any = true;
                }
            }
        }
    }
    Ok(any)
}

fn InstallationDirectories(
    built: &GccInstallation,
    use_: &GccInstallation,
    paths: &[u8],
    directories: &mut Vec<ByteString>,
) -> Result<(), StringError> {
    let library = ByteString::concat(b"/c++/", built.version.as_bytes())?;
    let internal = ByteString::concat(built.directory.as_bytes(), b"/")?;
    let mut library_done = false;
    let mut internal_done = false;
    let mut fixed_done = false;
    for path in paths.split(|&b| b == b'\n').filter(|p| !p.is_empty()) {
        let directory = ByteString::from_bytes(path)?;
        let at = directory
            .as_bytes()
            .windows(library.len())
            .position(|p| p == library.as_bytes())
            .unwrap_or(usize::MAX);
        let end = at.wrapping_add(library.len());
        if at != usize::MAX && (end == directory.len() || directory.as_bytes()[end] == b'/') {
            if !library_done {
                vector::push(directories, use_.library()?)?;
                vector::push(directories, use_.target_library()?)?;
                let mut path = use_.library()?;
                path.append(b"/backward")?;
                vector::push(directories, path)?;
            }
            library_done = true;
        } else if directory.as_bytes().starts_with(internal.as_bytes()) {
            if !internal_done {
                vector::push(
                    directories,
                    ByteString::concat(use_.directory.as_bytes(), b"/include")?,
                )?;
            }
            internal_done = true;
        } else {
            vector::push(directories, ByteString::from_bytes(directory.as_bytes())?)?;
            if !fixed_done
                && IsDirectory(&ByteString::concat(
                    use_.directory.as_bytes(),
                    b"/include-fixed",
                )?)
            {
                vector::push(
                    directories,
                    ByteString::concat(use_.directory.as_bytes(), b"/include-fixed")?,
                )?;
            }
            fixed_done = true;
        }
    }
    Ok(())
}

pub fn add_host_environment(
    options: &mut PreprocessorOptions,
    target: Target,
    includes: StandardIncludes,
    gcc_install_dir: &ByteString,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    options.modes.language = options.cxx_edition;
    options.hosted = true;
    let host = host_target();
    if !target_model::is_wasm(target)
        && target != Target::AArch64Linux
        && (target != Target::AArch64MacOS || target == host)
    {
        options
            .host_predefines
            .move_assign(HostMacroText(&options.modes, options.strict)?);
        if target_model::is_i386(target) {
            options
                .builtin_declarations
                .assign(b"typedef char* __builtin_va_list;\n")?;
        } else if options.language == SourceLanguage::C {
            options.builtin_declarations.assign(b"struct __va_list_tag { unsigned int gp_offset; unsigned int fp_offset; void* overflow_arg_area; void* reg_save_area; }; typedef struct __va_list_tag __builtin_va_list[1];\n")?;
        } else {
            options.builtin_declarations.assign(kBuiltinDeclarations)?;
            options
                .builtin_declarations
                .append(builtin_template_declarations())?;
        }
    }
    if target != host || includes == StandardIncludes::None {
        return Ok(true);
    }
    let c_only = options.language == SourceLanguage::C || includes == StandardIncludes::COnly;
    let paths = if c_only {
        kCStandardIncludePaths
    } else {
        kStandardIncludePaths
    };
    let mut built = GccInstallation::new();
    let gcc = BuiltInstallation(&mut built)?;
    let library = BuiltLibrary()?;
    if !gcc_install_dir.as_bytes().is_empty() {
        let mut named = GccInstallation::new();
        if !gcc {
            error.assign(b"--gcc-install-dir needs a cppgm built with GCC's headers")?;
        } else if !ParseInstallation(
            &mut ByteString::from_bytes(gcc_install_dir.as_bytes())?,
            &mut named,
        )? {
            error.move_assign(ByteString::concat(
                b"not a GCC installation directory (<prefix>/lib/gcc/<triple>/<version>): ",
                gcc_install_dir.as_bytes(),
            )?);
        } else if !named.usable(c_only)? {
            if c_only {
                error.move_assign(ByteString::concat(
                    b"no builtin C headers for the GCC installation ",
                    named.directory.as_bytes(),
                )?);
            } else {
                // GCC evaluates the right string operand before the left chain.
                // Keep its owner through assignment and exception cleanup.
                let library = named.library()?;
                let mut message = ByteString::concat(
                    b"no C++ library headers for the GCC installation ",
                    named.directory.as_bytes(),
                )?;
                message.append(b" (")?;
                message.append(library.as_bytes())?;
                message.append(b")")?;
                error.move_assign(message);
            }
        }
        if !error.as_bytes().is_empty() {
            return Ok(false);
        }
        InstallationDirectories(&built, &named, paths, &mut options.system_include_paths)?;
        return Ok(true);
    }
    let missing = if c_only {
        gcc && !built.usable(true)?
    } else {
        !library.as_bytes().is_empty() && !IsDirectory(&library)
    };
    let mut found = GccInstallation::new();
    if missing && gcc && FindInstallation(&built, &mut found, c_only)? {
        InstallationDirectories(&built, &found, paths, &mut options.system_include_paths)?;
        return Ok(true);
    }
    for path in paths.split(|&b| b == b'\n').filter(|p| !p.is_empty()) {
        vector::push(
            &mut options.system_include_paths,
            ByteString::from_bytes(path)?,
        )?;
    }
    if missing && !c_only {
        let mut note = ByteString::concat(
            b"note: the standard headers this cppgm was built with are not on this system: ",
            library.as_bytes(),
        )?;
        note.append(if gcc { b"\nnote: no GCC installation with C++ library headers was found; name one with --gcc-install-dir=<dir>, or pass the header directories with -nostdinc -isystem <dir>" } else { b"\nnote: pass the header directories with -nostdinc -isystem <dir>" })?;
        options.missing_headers_note.move_assign(note);
    }
    Ok(true)
}

pub fn host_stdlib_selected(name: &ByteString) -> Result<bool, StringError> {
    let flags = crate::compat::cpp_try!(ByteString::from_bytes(kStdlibFlags));
    let option = crate::compat::cpp_try!(ByteString::from_bytes(b"-stdlib="));
    let mut selected = ByteString::new();
    let mut begin = 0;
    while begin < flags.len() {
        let end = flags.as_bytes()[begin..]
            .iter()
            .position(|&b| b == b' ')
            .map_or(flags.len(), |n| begin + n);
        if flags.as_bytes()[begin..].starts_with(option.as_bytes()) && end - begin >= option.len() {
            let mut value = crate::compat::cpp_try!(ByteString::from_bytes(
                &flags.as_bytes()[begin + option.len()..end],
            ));
            // libstdc++ move assignment retains destination heap storage when
            // its source is local; otherwise the temporary takes the old heap
            // and releases it at the end of this full expression.
            if value.len() <= 15 {
                crate::compat::cpp_try!(selected.assign(value.as_bytes()));
            } else {
                std::mem::swap(&mut selected, &mut value);
            }
        }
        begin = end + 1;
    }
    if !selected.is_empty() {
        return Ok(name.as_bytes() == selected.as_bytes());
    }
    let mut libcxx = false;
    let mut libstdcxx = false;
    for path in kStandardIncludePaths
        .split(|&b| b == b'\n')
        .filter(|p| !p.is_empty())
    {
        let directory = crate::compat::cpp_try!(ByteString::from_bytes(path));
        let Some(at) = directory.as_bytes().windows(5).position(|p| p == b"/c++/") else {
            continue;
        };
        if &directory.as_bytes()[at..] == b"/c++/v1" {
            libcxx = true;
        } else {
            libstdcxx = true;
        }
    }
    Ok(if name.as_bytes() == b"libc++" {
        libcxx
    } else {
        name.as_bytes() == b"libstdc++" && libstdcxx && !libcxx
    })
}

pub fn host_link_command() -> Result<Vec<ByteString>, StringError> {
    use crate::compat::host_environment::shellwords;
    const DRIVER: ([u8; kHostCxx.len() + 1], usize) = shellwords(kHostCxx);
    const FLAGS: ([u8; kStdlibFlags.len() + 1], usize) = shellwords(kStdlibFlags);
    let mut command = Vec::new();
    for words in [&DRIVER.0[..DRIVER.1], &FLAGS.0[..FLAGS.1]] {
        let mut args = words.split(|&byte| byte == 0);
        // The final empty split item represents the pointer-list sentinel.
        args.next_back();
        for arg in args {
            vector::emplace_string_bytes(&mut command, arg)?;
        }
    }
    Ok(command)
}

pub fn host_query(flag: &ByteString) -> Result<ByteString, StringError> {
    if flag.as_bytes() == b"--version" || flag.as_bytes() == b"-v" {
        let mut answer = crate::compat::cpp_try!(ByteString::from_bytes(
            concat!(
                "cppgm ",
                urc_common::CPPGM_VERSION!(),
                " (host configuration: "
            )
            .as_bytes()
        ));
        crate::compat::cpp_try!(answer.append(kHostCxx));
        crate::compat::cpp_try!(answer.append(b")\n"));
        return Ok(answer);
    }
    if flag.as_bytes() == b"-dumpmachine" {
        return ByteString::from_bytes(kTarget);
    }
    if flag.as_bytes() == b"-dumpversion" {
        return ByteString::from_bytes(kVersion);
    }
    if flag.as_bytes().starts_with(b"-print-file-name=") {
        let name = ByteString::from_bytes(&flag.as_bytes()[17..])?;
        let mut built = GccInstallation::new();
        if name.as_bytes() == b"include" && BuiltInstallation(&mut built)? {
            if built.usable(true)? {
                return ByteString::concat(built.directory.as_bytes(), b"/include\n");
            }
            let mut found = GccInstallation::new();
            if FindInstallation(&built, &mut found, true)? {
                return ByteString::concat(found.directory.as_bytes(), b"/include\n");
            }
        }
        // C++ appends to a const lvalue via the combined-length constructor.
        return ByteString::concat(name.as_bytes(), b"\n");
    }
    ByteString::from_bytes(kSearchDirs)
}
