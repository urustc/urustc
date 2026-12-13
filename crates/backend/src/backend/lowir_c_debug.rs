//! Translation of dev/src/backend/lowir_c_debug.cpp.
use super::allocation_cpp::Error;
use super::backend_lowir_c_module_h::{CppgmLowir, ErrorText, Text};
use super::lowir_debug_info_h::*;
use super::lowir_instruction_h::DebugLocation;
use super::lowir_interface_h::*;
use super::lowir_program_h::SymbolKind;
use crate::compat::{nullable_owned::NullableOwned, owned::Owned, vector};
fn file_token(name: Text<'_>, error: &ErrorText<'_>) -> bool {
    if name.is_null() || name.length() == 0 {
        return false;
    }
    for &c in name.bytes(error) {
        if c == 0
            || c == b' '
            || c == b'\t'
            || c == b'\n'
            || c == b'\r'
            || c == 12
            || c == 11
            || c == b','
            || c == b'('
            || c == b')'
        {
            return false;
        }
    }
    true
}
const _: () = assert!(
    CPPGM_DEBUG_METHOD == DebugKind::Method.0 as u32
        && CPPGM_DEBUG_ENCODING_ADDRESS == DebugEncoding::Address.0 as u32
        && CPPGM_DEBUG_FLAG_SCOPED_ENUM == DF_SCOPED_ENUM.0
);
impl CppgmLowir {
    pub fn debug_file(&mut self, error: &mut ErrorText<'_>, name: Text<'_>) -> Result<u32, Error> {
        if !self.ready(error) {
            return Ok(CPPGM_NO_ID);
        }
        if !file_token(name, error) {
            Self::fail(
                error,
                b"a debug file name is one token: no space, comma or parenthesis",
            );
            return Ok(CPPGM_NO_ID);
        }
        let file = self.program.intern_name(name.bytes(error))?;
        if file as usize >= self.debug_files.len() {
            vector::resize(&mut self.debug_files, file as usize + 1, 0)?;
        }
        self.debug_files[file as usize] = 1;
        Ok(file)
    }
    /// The C++ member reads debug_files and program.debug; they are passed
    /// as fields so a caller may hold a function body while it runs.
    pub fn location(
        debug_files: &[u8],
        debug: &NullableOwned<DebugInfo>,
        error: &mut ErrorText<'_>,
        from: &CppgmDebugLocation,
        to: &mut DebugLocation,
    ) -> bool {
        *to = DebugLocation {
            file: 0,
            line: 0,
            column: 0,
            scope: 0,
        };
        if from.file == 0 {
            return (from.line == 0 && from.column == 0 && from.scope == 0)
                || Self::fail(error, b"a location without a file is zero");
        }
        if from.file as usize >= debug_files.len() || debug_files[from.file as usize] == 0 {
            return Self::fail(
                error,
                b"a location's file is an ID of cppgm_lowir_debug_file",
            );
        }
        if from.line == 0 || from.column == 0 {
            return Self::fail(error, b"a location's line and column count from 1");
        }
        if from.scope != 0
            && debug
                .get()
                .is_none_or(|debug| from.scope as usize >= debug.scopes.len())
        {
            return Self::fail(error, b"undefined debug scope");
        }
        *to = DebugLocation {
            file: from.file,
            line: from.line,
            column: from.column,
            scope: from.scope,
        };
        true
    }
    pub fn function_location(
        &mut self,
        error: &mut ErrorText<'_>,
        symbol: u32,
        from: Option<&CppgmDebugLocation>,
    ) -> bool {
        if !self.ready(error) {
            return false;
        }
        if symbol as usize >= self.program.symbols.len()
            || self.program.symbols[symbol as usize].kind != SymbolKind::FunctionDefinition
        {
            return Self::fail(error, b"a function location requires a defined function");
        }
        let Some(from) = from else {
            return Self::fail(error, b"null location");
        };
        let detail = self.program.symbols[symbol as usize].detail as usize;
        // from is a foreign record, which cannot be a module Function's location.
        Self::location(
            &self.debug_files,
            &self.program.debug,
            error,
            from,
            &mut self.program.functions[detail].location,
        )
    }
    pub fn body_locations(
        &mut self,
        error: &mut ErrorText<'_>,
        symbol: u32,
        locations: Option<&[CppgmDebugLocation]>,
        count: u32,
        indices: Option<&[u32]>,
    ) -> Result<bool, Error> {
        if !self.ready(error) {
            return Ok(false);
        }
        let Some(detail) = Self::committed_body(&self.program, symbol) else {
            return Ok(Self::fail(
                error,
                b"instruction locations require a committed body",
            ));
        };
        let body = self.program.functions[detail]
            .body
            .get_mut()
            .expect("committed body");
        if (count != 0 && locations.is_none())
            || (!body.instructions.is_empty() && indices.is_none())
        {
            return Ok(Self::fail(error, b"null locations"));
        }
        let locations = locations.unwrap_or_default();
        let indices = indices.unwrap_or_default();
        let mut table = Vec::new();
        vector::resize(
            &mut table,
            count as usize,
            DebugLocation {
                file: 0,
                line: 0,
                column: 0,
                scope: 0,
            },
        )?;
        for i in 0..count {
            let from = &locations[i as usize];
            if from.file == 0 {
                return Ok(Self::fail(error, b"a listed location names a file"));
            }
            if !Self::location(
                &self.debug_files,
                &self.program.debug,
                error,
                from,
                &mut table[i as usize],
            ) {
                return Ok(false);
            }
        }
        for index_entry in indices[..body.instructions.len()].iter() {
            if *index_entry > count {
                return Ok(Self::fail(
                    error,
                    b"an instruction's location is 0 or 1 + a position in the list",
                ));
            }
        }
        for (i, index_entry) in indices[..body.instructions.len()].iter().enumerate() {
            body.instructions[i].location = *index_entry;
        }
        std::mem::swap(&mut body.locations, &mut table);
        Ok(true)
    }
    pub fn debug_type(
        &mut self,
        error: &mut ErrorText<'_>,
        from: &CppgmDebugType,
        name: Text<'_>,
    ) -> Result<u32, Error> {
        if !self.ready(error) {
            return Ok(CPPGM_NO_ID);
        }
        if from.kind > DebugKind::Method.0
            || from.encoding > DebugEncoding::Address.0
            || from.reserved != 0
            || (from.name_length != 0 && (name.is_null() || name.bytes(error).contains(&0)))
        {
            Self::fail(error, b"invalid debug type kind, encoding or name");
            return Ok(CPPGM_NO_ID);
        }
        if self.program.debug.is_null() {
            self.program
                .debug
                .reset(Some(Owned::try_new_with(DebugInfo::new)?));
        }
        let t = DebugType {
            kind: DebugKind(from.kind),
            encoding: DebugEncoding(from.encoding),
            name: if from.name_length != 0 {
                self.program.intern_name(name.bytes(error))?
            } else {
                0
            },
            parent: from.parent,
            r#type: from.r#type,
            flags: from.flags,
            bytes: from.bytes,
            bit_offset: from.bit_offset,
            count: from.count,
            constant: from.constant,
        };
        let debug = self.program.debug.get_mut().expect("debug owner");
        vector::push(&mut debug.types, t)?;
        Ok((debug.types.len() - 1) as u32)
    }
    pub fn debug_scope(
        &mut self,
        error: &mut ErrorText<'_>,
        function: u32,
        parent: u32,
    ) -> Result<u32, Error> {
        if !self.ready(error) {
            return Ok(CPPGM_NO_ID);
        }
        if function as usize >= self.program.symbols.len()
            || self.program.symbols[function as usize].kind != SymbolKind::FunctionDefinition
        {
            Self::fail(error, b"a debug scope requires a defined function");
            return Ok(CPPGM_NO_ID);
        }
        if self.program.debug.is_null() {
            self.program
                .debug
                .reset(Some(Owned::try_new_with(DebugInfo::new)?));
        }
        let owner = self.program.symbols[function as usize].name;
        let debug = self.program.debug.get_mut().expect("debug owner");
        if parent != 0
            && (parent as usize >= debug.scopes.len()
                || debug.scopes[parent as usize].owner != owner)
        {
            Self::fail(
                error,
                if parent as usize >= debug.scopes.len() {
                    b"debug scope parent must precede child"
                } else {
                    b"debug scope parent belongs to another function"
                },
            );
            return Ok(CPPGM_NO_ID);
        }
        vector::push(
            &mut debug.scopes,
            DebugLexicalScope {
                owner,
                parent,
                next: 0,
            },
        )?;
        Ok((debug.scopes.len() - 1) as u32)
    }
    pub fn debug_local(
        &mut self,
        error: &mut ErrorText<'_>,
        function: u32,
        slot: u32,
        r#type: u32,
        scope: u32,
        (name, declaration): (Text<'_>, Option<&CppgmDebugLocation>),
    ) -> Result<bool, Error> {
        let length = name.length();
        if !self.ready(error) {
            return Ok(false);
        }
        if function as usize >= self.program.symbols.len()
            || self.program.symbols[function as usize].kind != SymbolKind::FunctionDefinition
        {
            return Ok(Self::fail(
                error,
                b"debug locals require a defined function",
            ));
        }
        if length != 0 && (name.is_null() || name.bytes(error).contains(&0)) {
            return Ok(Self::fail(error, b"invalid debug local name"));
        }
        if scope != 0
            && self.program.debug.get().is_none_or(|debug| {
                scope as usize >= debug.scopes.len()
                    || debug.scopes[scope as usize].owner
                        != self.program.symbols[function as usize].name
            })
        {
            return Ok(Self::fail(error, b"undefined or foreign debug local scope"));
        }
        let mut where_ = DebugLocation {
            file: 0,
            line: 0,
            column: 0,
            scope: 0,
        };
        if let Some(declaration) = declaration
            && !Self::location(
                &self.debug_files,
                &self.program.debug,
                error,
                declaration,
                &mut where_,
            )
        {
            return Ok(false);
        }
        if self.program.debug.is_null() {
            self.program
                .debug
                .reset(Some(Owned::try_new_with(DebugInfo::new)?));
        }
        if function as usize
            >= self
                .program
                .debug
                .get()
                .expect("debug owner")
                .functions
                .len()
        {
            vector::resize_default(
                &mut self.program.debug.get_mut().expect("debug owner").functions,
                function as usize + 1,
            )?;
        }
        let local = DebugLocal {
            slot,
            r#type,
            name: if length != 0 {
                self.program.intern_name(name.bytes(error))?
            } else {
                0
            },
            declaration: where_,
            scope,
        };
        vector::push(
            &mut self.program.debug.get_mut().expect("debug owner").functions[function as usize]
                .locals,
            local,
        )?;
        Ok(true)
    }
}
