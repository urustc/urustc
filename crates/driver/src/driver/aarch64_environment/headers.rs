//! Translation of dev/src/driver/aarch64_environment.cpp.
use super::binary128_predefines_h::{
    kBinary64LongDoublePredefines, kBinary128NumericPredefines, kFloatingNumericPredefines,
};
use super::host_environment_h::{StandardIncludes, builtin_template_declarations};
use super::integer_predefines_h::target_integer_predefines;
use super::preprocessor_h::PreprocessorOptions;
use super::source_language_h::SourceLanguage;
use super::target_h::host_target;
use super::target_model_h;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::vector;

const BASE_MACROS: &[u8] = b"\
#undef __x86_64__\n\
#undef __SSE__\n\
#undef __SSE2__\n\
#define __aarch64__ 1\n\
#define __AARCH64EL__ 1\n\
#define __ARM_ARCH 8\n\
#define __ARM_NEON 1\n\
#define __ARM_PCS_AAPCS64 1\n\
#define __ATOMIC_RELAXED 0\n\
#define __ATOMIC_CONSUME 1\n\
#define __ATOMIC_ACQUIRE 2\n\
#define __ATOMIC_RELEASE 3\n\
#define __ATOMIC_ACQ_REL 4\n\
#define __ATOMIC_SEQ_CST 5\n\
#define __GCC_CONSTRUCTIVE_SIZE 64\n\
#define __LP64__ 1\n\
#define _LP64 1\n\
#define __SIZEOF_INT128__ 16\n\
#define __SIZEOF_FLOAT__ 4\n\
#define __SIZEOF_DOUBLE__ 8\n\
#define __ORDER_LITTLE_ENDIAN__ 1234\n\
#define __ORDER_BIG_ENDIAN__ 4321\n\
#define __BYTE_ORDER__ __ORDER_LITTLE_ENDIAN__\n\
";

const DARWIN_MACROS: &[u8] = b"\
#undef __linux__\n\
#undef __linux\n\
#undef __ELF__\n\
#undef __gnu_linux__\n\
#define __APPLE__ 1\n\
#define __MACH__ 1\n\
#define __arm64__ 1\n\
#define __arm64 1\n\
#define __ENVIRONMENT_MAC_OS_X_VERSION_MIN_REQUIRED__ 110000\n\
#define __SIZEOF_LONG_DOUBLE__ 8\n\
";

const LINUX_MACROS: &[u8] = b"\
#define __ELF__ 1\n\
#define __gnu_linux__ 1\n\
#define __unix__ 1\n\
#define __GNUC__ 4\n\
#define __GNUC_MINOR__ 8\n\
#define __GNUC_PATCHLEVEL__ 0\n\
#define __USER_LABEL_PREFIX__\n\
#define __SIZEOF_LONG_DOUBLE__ 16\n\
";

pub fn configure_aarch64_environment(options: &mut PreprocessorOptions) -> Result<(), StringError> {
    let darwin = target_model_h::is_darwin(options.target);
    let native_darwin =
        darwin && options.target == host_target() && !options.host_predefines.as_bytes().is_empty();
    if !native_darwin {
        options.host_predefines.erase_suffix(0);
    }
    options.hosted = true;
    options.popcnt = false;
    options.sse_level = 0;
    let list = b"struct __va_list { void* __stack; void* __gr_top; void* __vr_top; int __gr_offs; int __vr_offs; };";
    if darwin {
        options
            .builtin_declarations
            .assign(b"typedef char* __builtin_va_list;\n")?;
        if options.language != SourceLanguage::C {
            options
                .builtin_declarations
                .append(builtin_template_declarations())?;
        }
    } else if options.language == SourceLanguage::C {
        let mut declarations = ByteString::from_bytes(list)?;
        declarations.append(b"typedef struct __va_list __builtin_va_list;\n")?;
        options.builtin_declarations.move_assign(declarations);
    } else {
        let mut declarations = ByteString::from_bytes(b"namespace std { ")?;
        declarations.append(list)?;
        declarations.append(b"} typedef std::__va_list __builtin_va_list;\n")?;
        declarations.append(builtin_template_declarations())?;
        options.builtin_declarations.move_assign(declarations);
    }
    if native_darwin {
        options.command_line.insert_prefix(b"#undef __x86_64__\n#undef __SSE__\n#undef __SSE2__\n#undef __linux__\n#undef __linux\n#undef __ELF__\n#undef __gnu_linux__\n")?;
        return Ok(());
    }
    let mut macros = ByteString::from_bytes(BASE_MACROS)?;
    macros.append(target_integer_predefines(options.target)?.as_bytes())?;
    macros.append(kFloatingNumericPredefines)?;
    if darwin {
        macros.append(DARWIN_MACROS)?;
        macros.append(kBinary64LongDoublePredefines)?;
        macros.append(b"#define __GCC_DESTRUCTIVE_SIZE 128\n")?;
    } else {
        macros.append(LINUX_MACROS)?;
        macros.append(kBinary128NumericPredefines)?;
        macros.append(b"#define __GCC_DESTRUCTIVE_SIZE 256\n")?;
        if options.language != SourceLanguage::C {
            macros
                .append(b"#define _GNU_SOURCE 1\n#define __GNUG__ 4\n#define __GXX_WEAK__ 1\n")?;
        }
        if options.language != SourceLanguage::C && !options.strict {
            macros.append(
                b"#define __GLIBCXX_TYPE_INT_N_0 __int128\n#define __GLIBCXX_BITSIZE_INT_N_0 128\n",
            )?;
        }
    }
    options.command_line.insert_prefix(macros.as_bytes())
}

pub fn add_aarch64_headers(
    options: &mut PreprocessorOptions,
    sysroot: &ByteString,
    resource_directory: &ByteString,
    includes: StandardIncludes,
) -> Result<(), StringError> {
    if includes == StandardIncludes::None {
        return Ok(());
    }
    if !resource_directory.as_bytes().is_empty() {
        let path = ByteString::concat(resource_directory.as_bytes(), b"/include")?;
        vector::push(&mut options.system_include_paths, path)?;
    }
    if !sysroot.as_bytes().is_empty() {
        if target_model_h::is_darwin(options.target) {
            if includes == StandardIncludes::All && options.language != SourceLanguage::C {
                let path = ByteString::concat(sysroot.as_bytes(), b"/usr/include/c++/v1")?;
                vector::push(&mut options.system_include_paths, path)?;
            }
        } else {
            let path = ByteString::concat(sysroot.as_bytes(), b"/usr/include/aarch64-linux-gnu")?;
            vector::push(&mut options.system_include_paths, path)?;
        }
        let path = ByteString::concat(sysroot.as_bytes(), b"/usr/include")?;
        vector::push(&mut options.system_include_paths, path)?;
        let path = ByteString::concat(sysroot.as_bytes(), b"/include")?;
        vector::push(&mut options.system_include_paths, path)?;
    }
    Ok(())
}
