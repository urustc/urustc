use crate::compat::{
    byte_string::{ByteString, StringError},
    vector,
};
use crate::*;

/// A bound synchronous grammar entry.
#[derive(Clone, Copy)]
pub struct ParseUnit {
    callback: for<'s, 'env, 'tu> fn(
        &mut syntax_unit_h::SyntaxUnit<'s, 'env, 'tu>,
    ) -> Result<bool, syntax_unit_h::SyntaxUnitFailure>,
}
impl ParseUnit {
    pub fn bind(
        callback: for<'s, 'env, 'tu> fn(
            &mut syntax_unit_h::SyntaxUnit<'s, 'env, 'tu>,
        ) -> Result<bool, syntax_unit_h::SyntaxUnitFailure>,
    ) -> Self {
        Self { callback }
    }
    pub fn parse<'s, 'env, 'tu>(
        self,
        unit: &mut syntax_unit_h::SyntaxUnit<'s, 'env, 'tu>,
    ) -> Result<bool, syntax_unit_h::SyntaxUnitFailure> {
        (self.callback)(unit)
    }
}

pub fn assign_options(
    out: &mut preprocessor_h::PreprocessorOptions,
    source: &preprocessor_h::PreprocessorOptions,
) -> Result<(), StringError> {
    // Implicit assignment visits fields in original declaration order.
    out.language = source.language;
    out.target = source.target;
    out.c_freestanding = source.c_freestanding;
    out.c_contract_by_default = source.c_contract_by_default;
    out.atomics_enabled = source.atomics_enabled;
    out.author.assign(source.author.as_bytes())?;
    out.date.assign(source.date.as_bytes())?;
    out.time.assign(source.time.as_bytes())?;
    out.include_paths = vector::copy_strings(&source.include_paths)?;
    out.quote_include_paths = vector::copy_strings(&source.quote_include_paths)?;
    out.embed_paths = vector::copy_strings(&source.embed_paths)?;
    out.hosted = source.hosted;
    out.assembler = source.assembler;
    out.keep_comments = source.keep_comments;
    out.literals = source.literals;
    out.plain_char_unsigned = source.plain_char_unsigned;
    out.short_wchar = source.short_wchar;
    out.ms_anonymous_structs = source.ms_anonymous_structs;
    out.sse = source.sse;
    out.sse2 = source.sse2;
    out.popcnt = source.popcnt;
    out.sse_level = source.sse_level;
    out.system_include_paths = vector::copy_strings(&source.system_include_paths)?;
    out.missing_headers_note
        .assign(source.missing_headers_note.as_bytes())?;
    out.host_predefines
        .assign(source.host_predefines.as_bytes())?;
    out.builtin_declarations
        .assign(source.builtin_declarations.as_bytes())?;
    out.modes = source.modes;
    out.cxx_edition = source.cxx_edition;
    out.c_edition = source.c_edition;
    out.strict = source.strict;
    out.extension_warnings = source.extension_warnings;
    out.warn_system_headers = source.warn_system_headers;
    out.source_lex = source.source_lex;
    out.command_line.assign(source.command_line.as_bytes())?;
    Ok(())
}
pub fn copy_preprocessor_options(
    base: &preprocessor_h::PreprocessorOptions,
) -> Result<preprocessor_h::PreprocessorOptions, StringError> {
    // The original copy constructs the members in declaration order.
    Ok(preprocessor_h::PreprocessorOptions {
        language: base.language,
        target: base.target,
        c_freestanding: base.c_freestanding,
        c_contract_by_default: base.c_contract_by_default,
        atomics_enabled: base.atomics_enabled,
        author: ByteString::from_bytes(base.author.as_bytes())?,
        date: ByteString::from_bytes(base.date.as_bytes())?,
        time: ByteString::from_bytes(base.time.as_bytes())?,
        include_paths: vector::copy_strings(&base.include_paths)?,
        quote_include_paths: vector::copy_strings(&base.quote_include_paths)?,
        embed_paths: vector::copy_strings(&base.embed_paths)?,
        hosted: base.hosted,
        assembler: base.assembler,
        keep_comments: base.keep_comments,
        literals: base.literals,
        plain_char_unsigned: base.plain_char_unsigned,
        short_wchar: base.short_wchar,
        ms_anonymous_structs: base.ms_anonymous_structs,
        sse: base.sse,
        sse2: base.sse2,
        popcnt: base.popcnt,
        sse_level: base.sse_level,
        system_include_paths: vector::copy_strings(&base.system_include_paths)?,
        missing_headers_note: ByteString::from_bytes(base.missing_headers_note.as_bytes())?,
        host_predefines: ByteString::from_bytes(base.host_predefines.as_bytes())?,
        builtin_declarations: ByteString::from_bytes(base.builtin_declarations.as_bytes())?,
        modes: base.modes,
        cxx_edition: base.cxx_edition,
        c_edition: base.c_edition,
        strict: base.strict,
        extension_warnings: base.extension_warnings,
        warn_system_headers: base.warn_system_headers,
        source_lex: base.source_lex,
        command_line: ByteString::from_bytes(base.command_line.as_bytes())?,
    })
}
