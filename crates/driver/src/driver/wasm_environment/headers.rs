//! Translation of dev/src/driver/wasm_environment.cpp.
use super::binary128_predefines_h::{kBinary128NumericPredefines, kFloatingNumericPredefines};
use super::host_environment_h::StandardIncludes;
use super::integer_predefines_h::target_integer_predefines;
use super::preprocessor_h::PreprocessorOptions;
use super::source_language_h::SourceLanguage;
use super::target_model_h::Target;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::vector;
const BASE_MACROS: &[u8] = b"\
#undef __linux__\n\
#undef __linux\n\
#undef __gnu_linux__\n\
#undef __ELF__\n\
#undef __APPLE__\n\
#undef __MACH__\n\
#undef __x86_64__\n\
#undef __SSE__\n\
#undef __SSE2__\n\
#define __wasm__ 1\n\
#define __SIZEOF_FLOAT__ 4\n\
#define __SIZEOF_DOUBLE__ 8\n\
#define __SIZEOF_LONG_DOUBLE__ 16\n\
#define __ATOMIC_RELAXED 0\n\
#define __ATOMIC_CONSUME 1\n\
#define __ATOMIC_ACQUIRE 2\n\
#define __ATOMIC_RELEASE 3\n\
#define __ATOMIC_ACQ_REL 4\n\
#define __ATOMIC_SEQ_CST 5\n\
#define __GCC_CONSTRUCTIVE_SIZE 64\n\
#define __GCC_DESTRUCTIVE_SIZE 64\n\
#define __ORDER_LITTLE_ENDIAN__ 1234\n\
#define __ORDER_BIG_ENDIAN__ 4321\n\
#define __BYTE_ORDER__ __ORDER_LITTLE_ENDIAN__\n\
";

pub fn add_wasm_headers(
    options: &mut PreprocessorOptions,
    sysroot: &ByteString,
    resource_directory: &ByteString,
    includes: StandardIncludes,
) -> Result<(), StringError> {
    if includes == StandardIncludes::None {
        return Ok(());
    }
    if includes == StandardIncludes::All
        && !sysroot.as_bytes().is_empty()
        && options.language != SourceLanguage::C
    {
        if options.target != Target::Emscripten {
            let mut path = ByteString::concat(sysroot.as_bytes(), b"/include/wasm32-wasip1/")?;
            path.append(if options.modes.exceptions {
                b"eh"
            } else {
                b"noeh"
            })?;
            path.append(b"/c++/v1")?;
            vector::push(&mut options.system_include_paths, path)?;
            let path = ByteString::concat(sysroot.as_bytes(), b"/include/wasm32-wasip1/c++/v1")?;
            vector::push(&mut options.system_include_paths, path)?;
        }
        let path = ByteString::concat(sysroot.as_bytes(), b"/include/c++/v1")?;
        vector::push(&mut options.system_include_paths, path)?;
    }
    if !resource_directory.as_bytes().is_empty() {
        let path = ByteString::concat(resource_directory.as_bytes(), b"/include")?;
        vector::push(&mut options.system_include_paths, path)?;
    }
    if !sysroot.as_bytes().is_empty() {
        if options.target != Target::Emscripten {
            let path = ByteString::concat(sysroot.as_bytes(), b"/include/wasm32-wasip1")?;
            vector::push(&mut options.system_include_paths, path)?;
        }
        let path = ByteString::concat(sysroot.as_bytes(), b"/include")?;
        vector::push(&mut options.system_include_paths, path)?;
    }
    Ok(())
}

pub fn configure_wasm_environment(options: &mut PreprocessorOptions) -> Result<(), StringError> {
    options.host_predefines.erase_suffix(0);
    options.hosted = true;
    options
        .builtin_declarations
        .assign(b"typedef char* __builtin_va_list;\n")?;
    if options.language != SourceLanguage::C {
        options
            .builtin_declarations
            .append(super::host_environment_cpp::builtin_template_declarations())?;
    }
    options.popcnt = false;
    options.sse_level = 0;
    let mut text = ByteString::from_bytes(BASE_MACROS)?;
    text.append(if options.target == Target::Wasm64 {
        b"#define __wasm 1\n#define __wasm64 1\n#define __wasm64__ 1\n\
          #define __LP64__ 1\n#define _LP64 1\n#define __SIZEOF_INT128__ 16\n"
    } else {
        b"#define __wasm32__ 1\n#define __ILP32__ 1\n"
    })?;
    text.append(target_integer_predefines(options.target)?.as_bytes())?;
    text.append(kFloatingNumericPredefines)?;
    text.append(kBinary128NumericPredefines)?;
    if options.target == Target::Wasi {
        text.append(b"#define __wasi__ 1\n")?;
        if options.language == SourceLanguage::C {
            text.append(b"#define __wasip1__ 1\n#define __wasm_exception_handling__ 1\n")?;
        }
    }
    if options.target == Target::Emscripten {
        text.append(b"#define __EMSCRIPTEN__ 1\n#define __unix__ 1\n#define __unix 1\n")?;
    }
    options.command_line.insert_prefix(text.as_bytes())
}
