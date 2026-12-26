//! Native object generation shared by typed frontends and the library entry.
use crate::compat::threads::Threads;
use crate::compat::{
    byte_string::{ByteString, StringError},
    decimal,
};
use crate::*;
use codegen_error::{Error, ErrorKind};
use lowir_instruction_h::kNoId;
use lowir_program_h::Program;
use target_model_h::{is_aarch64, is_darwin, is_wasm};

/// Independently discardable ELF input sections for linker garbage collection.
#[derive(Clone, Copy, Default)]
pub struct SectionOptions {
    pub function_sections: bool,
    pub data_sections: bool,
}

impl SectionOptions {
    pub fn supported(self, target: target_h::Target) -> bool {
        !(self.function_sections || self.data_sections)
            || matches!(
                target,
                target_h::Target::Linux | target_h::Target::AArch64Linux
            )
    }
}

/// What an object's code allows for of where it is linked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Placement {
    /// It is in a shared object, which another may replace symbols of.
    pub pic: bool,
    /// It may be in a library loaded while the program runs: thread-local
    /// storage is reached by descriptors ([`emitter_h::X86CodeOptions`]), and
    /// what the object only declares through the global offset table.
    pub loaded: bool,
    /// It may be in a program whose address the loader chooses. Not every
    /// linker for Arm64 lets such code reach what a library defines by its
    /// distance, so it uses the global offset table there, too.
    pub movable: bool,
}

/// Compile a constructed graph once. Its ownership ends after object emission.
pub fn compile_object(program: Program, level: u32, pic: bool) -> std::io::Result<Vec<u8>> {
    compile_object_with_sections(program, level, pic, SectionOptions::default())
}

/// Compile with optional per-function and per-global sections on Linux ELF.
pub fn compile_object_with_sections(
    program: Program,
    level: u32,
    pic: bool,
    sections: SectionOptions,
) -> std::io::Result<Vec<u8>> {
    compile_object_on_threads(program, level, pic, sections, Threads::ONE)
}

/// Compile on as many of `threads` as the program has work for. The object is
/// the same whatever their number.
pub fn compile_object_on_threads(
    program: Program,
    level: u32,
    pic: bool,
    sections: SectionOptions,
    threads: Threads,
) -> std::io::Result<Vec<u8>> {
    let placement = Placement {
        pic,
        ..Placement::default()
    };
    compile_placed_object(program, level, placement, sections, threads)
}

/// [`compile_object_on_threads`] for what `placement` says of the object.
pub fn compile_placed_object(
    program: Program,
    level: u32,
    placement: Placement,
    sections: SectionOptions,
    threads: Threads,
) -> std::io::Result<Vec<u8>> {
    compile_placed_members(program, level, placement, sections, threads, None)
}

mod split;

/// With an archive destination, emit independent members alongside the main object.
pub fn compile_placed_members(
    mut program: Program,
    level: u32,
    placement: Placement,
    sections: SectionOptions,
    threads: Threads,
    members: Option<&mut Vec<Vec<u8>>>,
) -> std::io::Result<Vec<u8>> {
    if level > 3 || is_wasm(program.target) || !sections.supported(program.target) {
        return Err(std::io::Error::other("invalid native compile options"));
    }
    let mut output = Vec::new();
    let result = (|| {
        if let Some(message) = validate(&mut program)? {
            return Ok(Some(message));
        }
        let _lock = lock();
        emit_with_members(
            &mut program,
            &mut output,
            level,
            placement,
            sections,
            threads,
            members,
        )
    })();
    match result {
        Ok(None) => Ok(output),
        Ok(Some(message)) => Err(std::io::Error::other(
            String::from_utf8_lossy(message.as_bytes()).into_owned(),
        )),
        Err(error) => Err(std::io::Error::other(match error.into_kind() {
            ErrorKind::Allocation(_) => "the compiler is out of memory".into(),
            kind => format!("native compilation failed: {kind:?}"),
        })),
    }
}

pub fn lock() -> std::sync::MutexGuard<'static, ()> {
    static BACKEND_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());
    BACKEND_MUTEX
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Return the validation diagnostic, if any, before handing the graph to an optimizer.
pub fn validate(program: &mut Program) -> Result<Option<ByteString>, Error> {
    super::lowir_validator_cpp::apply_legacy_roles(program);
    let mut diagnostic = super::lowir_validator_h::Diagnostic::default();
    if !super::lowir_validator_cpp::validate_constructed_program(program, &mut diagnostic, false)? {
        // The pinned C++ evaluates the right-hand suffix before describe;
        // keep that temporary alive through the final concatenation/fail.
        let mut suffix = if diagnostic.inst == kNoId {
            ByteString::new()
        } else {
            let mut text = decimal::unsigned(diagnostic.inst as u64)?;
            text.insert_prefix(b" (instruction ")?;
            text.append(b")")?;
            text
        };
        let mut left = super::lowir_validator_cpp::describe(program, &diagnostic)?;
        let size = left.len() + suffix.len();
        let message = if size > left.capacity() && size <= suffix.capacity() {
            suffix.insert_prefix(left.as_bytes())?;
            std::mem::replace(&mut suffix, ByteString::new())
        } else {
            left.append(suffix.as_bytes())?;
            std::mem::replace(&mut left, ByteString::new())
        };
        return Ok(Some(message));
    }
    if !program.debug.is_null() {
        super::lowir_debug_validation_cpp::link_debug_scopes(program)?;
        let mut debug = super::lowir_debug_validation_h::DebugDiagnostic::default();
        if !super::lowir_debug_validation_cpp::validate_debug_info(program, &mut debug)? {
            // Preserve the right operand, left operand, result lifetimes of
            // the pinned rvalue-string concatenation, including buffer reuse.
            let mut suffix = if debug.r#type != 0 {
                let mut text = decimal::unsigned(debug.r#type as u64)?;
                text.insert_prefix(b" (debug type ")?;
                text.append(b")")?;
                text
            } else {
                let name = program.spelling_cstr(program.symbols[debug.function as usize].name);
                let mut text = ByteString::from_bytes(name.to_bytes())?;
                text.insert_prefix(b" (function @")?;
                text.append(b")")?;
                text
            };
            let mut left = ByteString::from_bytes(debug.message.unwrap().to_bytes())?;
            let size = left.len() + suffix.len();
            let message = if size > left.capacity() && size <= suffix.capacity() {
                suffix.insert_prefix(left.as_bytes())?;
                std::mem::replace(&mut suffix, ByteString::new())
            } else {
                left.append(suffix.as_bytes())?;
                std::mem::replace(&mut left, ByteString::new())
            };
            return Ok(Some(message));
        }
    }
    Ok(None)
}

/// The exclusively borrowed native program after successful validation.
/// Unlike the standalone fallback, it may still undergo its native optimizer
/// phase. No mutable graph reference escapes before the terminal backend call.
struct LibraryNative<'a>(&'a mut lowir_program_h::Program);

impl<'a> LibraryNative<'a> {
    fn new(program: &'a mut lowir_program_h::Program) -> Self {
        Self(program)
    }

    fn target(&self) -> target_h::Target {
        self.0.target
    }

    fn recover_jump_thunks(&mut self) -> Result<(), codegen_error::Error> {
        object_compiler_h::recover_jump_thunks(self.0, mir_h::EhModel::Host)
    }

    fn optimize(self, options: &optimizer_h::OptimizerOptions) -> Result<Self, StringError> {
        optimizer_h::optimize_program(self.0, options, None)?;
        Ok(self)
    }

    fn clear_jump_thunks(&mut self) {
        self.0.jump_thunks.clear();
    }

    fn into_program(self) -> &'a mut lowir_program_h::Program {
        self.0
    }

    fn compile_x86(
        self,
        output: &mut object_file_h::ObjectFile,
        error: &mut ByteString,
        level: i32,
        placement: Placement,
        sections: SectionOptions,
        threads: Threads,
    ) -> Result<bool, codegen_error::Error> {
        object_compiler_h::compile_object(
            self.0,
            output,
            error,
            None,
            (mir_h::EhModel::Host, level, placement.pic),
            (self.0.target, true, sections.function_sections),
            emitter_h::X86CodeOptions {
                data_sections: sections.data_sections,
                tls_descriptors: placement.loaded,
                threads,
                ..Default::default()
            },
        )
    }
}

/// The caller holds the backend lock and has just validated this program.
pub fn emit_validated(
    program: &mut Program,
    output: &mut Vec<u8>,
    level: u32,
    placement: Placement,
    sections: SectionOptions,
    threads: Threads,
) -> Result<Option<ByteString>, Error> {
    emit_with_members(program, output, level, placement, sections, threads, None)
}

fn emit_with_members(
    program: &mut Program,
    output: &mut Vec<u8>,
    level: u32,
    placement: Placement,
    sections: SectionOptions,
    threads: Threads,
    members: Option<&mut Vec<Vec<u8>>>,
) -> Result<Option<ByteString>, Error> {
    let mut program = LibraryNative::new(program);
    let target = program.target();
    let arm = is_aarch64(target);
    if !arm {
        program.recover_jump_thunks()?;
    }
    if level != 0 {
        let mut options = super::optimizer_h::OptimizerOptions {
            level: level as i32,
            threads,
            ..Default::default()
        };
        options.configure_target(target);
        options.configure_function_merging(None);
        program = program.optimize(&options)?;
        program.clear_jump_thunks();
        if !arm {
            program.recover_jump_thunks()?;
        }
    }
    let mut result = super::object_file_h::ObjectFile::new()?;
    let mut message = ByteString::new();
    if arm {
        super::aarch64_backend_h::compile_object(
            program.into_program(),
            &mut result,
            (level as i32, placement.pic || is_darwin(target)),
            None,
            super::aarch64_backend_h::ObjectOptions {
                // AArch64 already places ordinary globals in individual sections.
                function_sections: sections.function_sections,
                host: true,
                minimize_size: false,
                contract_float: false,
                fixed_x18: false,
                general_regs_only: false,
                loaded: placement.loaded,
                movable: placement.movable,
                unwind_tables: true,
            },
        )?;
    } else if !program.compile_x86(
        &mut result,
        &mut message,
        level as i32,
        placement,
        sections,
        threads,
    )? {
        return Ok(Some(message));
    }
    if is_darwin(target) {
        if !super::macho_object_writer_cpp::encode_macho_object(&result, output, &mut message)? {
            return Ok(Some(message));
        }
    } else {
        if !arm
            && sections.function_sections
            && let Some(members) = members
        {
            split::split(&mut result, members)?;
        }
        super::elf_object_writer_cpp::encode_elf_object(&result, output)?;
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
