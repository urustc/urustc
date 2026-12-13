//! Translation of dev/src/native/asm/module_symbols.cpp.
use super::{
    allocation_cpp::Error,
    asm_model_h::{Register, SymbolReference},
    assembly_module_expression_h::ExpressionSymbols,
    assembly_module_text_h::{ModuleCursor, ModuleError, ModuleLine},
    assembly_parser_cpp::LabelName,
    assembly_parser_h::{SymbolLookup, SymbolLookupBase, SymbolUse},
    backend_error_h::BackendError,
    internal_error_h::InternalError,
    native_asm_module_symbols_h::{Alias, ModuleSymbolLookup, ModuleSymbols, NumericLabel},
    object_file_h::{Binding, ObjectFile, Symbol, SymbolType, kAbsoluteSection, kUndefinedSection},
    target_h::Target,
    target_model_h::is_darwin,
};
use crate::compat::{
    bit_vector::BitVector, byte_string::ByteString, decimal, ordered_map::OrderedMap, vector,
};

pub(super) fn object_string(out: &ObjectFile, offset: u32) -> &[u8] {
    let rest = &out.strings[offset as usize..];
    &rest[..rest.iter().position(|&c| c == 0).unwrap()]
}

fn digit(c: u8) -> bool {
    c.is_ascii_digit()
}

fn name_character(c: u8) -> bool {
    digit(c) || c.is_ascii_alphabetic() || matches!(c, b'_' | b'.' | b'$')
}

fn space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\r')
}

impl ModuleSymbols {
    pub(super) fn new(out: &ObjectFile, target: Target) -> Result<Self, Error> {
        let mut symbols = Self {
            target_: target,
            names_: OrderedMap::new(),
            bindings_: OrderedMap::new(),
            aliases_: Vec::new(),
            explicit_types_: OrderedMap::new(),
            registers_: OrderedMap::new(),
            numeric_labels_: OrderedMap::new(),
            _base: SymbolLookupBase,
        };
        for i in 1..out.symbols.len() {
            let name = object_string(out, out.symbols[i].name);
            if !name.is_empty() {
                symbols.names_.emplace_copy(name, || {
                    Ok::<_, Error>((LabelName(ByteString::from_bytes(name)?), i as u32))
                })?;
            }
        }
        Ok(symbols)
    }

    fn intern(&mut self, out: &mut ObjectFile, name: &[u8]) -> Result<u32, ModuleError> {
        if let Some(&id) = self.names_.find_ref_by(|key| key.0.as_bytes().cmp(name)) {
            return Ok(id);
        }
        let symbol = Symbol {
            name: out.add_string(name)?,
            binding: Binding::Global,
            ..Symbol::default()
        };
        let id = out.add_symbol(&symbol)?;
        self.names_.emplace_copy(name, || {
            Ok::<_, ModuleError>((LabelName(ByteString::from_bytes(name)?), id))
        })?;
        Ok(id)
    }

    pub(super) fn named(
        &mut self,
        out: &mut ObjectFile,
        name: &ByteString,
    ) -> Result<u32, ModuleError> {
        let name = name.as_bytes();
        if name.is_empty() || name[0].is_ascii_digit() {
            let message = ByteString::concat(b"invalid module linker symbol: ", name)?;
            return Err(Error::from(
                BackendError::from_string(message.as_bytes()).map_err(Error::from)?,
            )
            .into());
        }
        let normalized =
            ByteString::from_bytes(if self.target_ == Target::MacOS && name[0] == b'_' {
                &name[1..]
            } else {
                name
            })
            .map_err(ModuleError::from)?;
        self.intern(out, normalized.as_bytes())
    }

    pub(super) fn token(
        &mut self,
        out: &mut ObjectFile,
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<u32, ModuleError> {
        cursor.space();
        if let Some(use_) = cursor.symbol_use().copied() {
            if use_.reference.addend != 0 {
                return Err(cursor.fail_literal(b"symbol declaration cannot have an addend"));
            }
            cursor.advance(use_.count);
            return Ok(use_.reference.symbol);
        }
        self.named(out, &cursor.word()?)
    }

    pub(super) fn define(
        &self,
        out: &mut ObjectFile,
        symbol: u32,
        section: u32,
        offset: u64,
    ) -> Result<(), Error> {
        if out.symbols[symbol as usize].section != kUndefinedSection {
            let message = ByteString::concat(
                b"duplicate module definition: ",
                object_string(out, out.symbols[symbol as usize].name),
            )?;
            return Err(BackendError::from_string(message.as_bytes())?.into());
        }
        let entry = &mut out.symbols[symbol as usize];
        entry.section = section;
        entry.value = offset;
        entry.binding = self
            .bindings_
            .find(&symbol)
            .flatten()
            .unwrap_or(Binding::Local);
        Ok(())
    }

    pub(super) fn bind(
        &mut self,
        out: &mut ObjectFile,
        symbol: u32,
        binding: Binding,
    ) -> Result<(), Error> {
        if self.bindings_.find(&symbol).flatten() == Some(Binding::Weak)
            && binding == Binding::Global
        {
            return Ok(());
        }
        *self
            .bindings_
            .subscript_copy(&symbol, || Ok::<_, Error>(symbol))? = Some(binding);
        out.symbols[symbol as usize].binding = binding;
        Ok(())
    }

    pub(super) fn bind_section_symbol(&self, out: &mut ObjectFile, name: u32, section: u32) {
        let Some(&id) = self
            .names_
            .find_ref_by(|key| key.0.as_bytes().cmp(object_string(out, name)))
        else {
            return;
        };
        if self.bindings_.find(&id).is_some() {
            return;
        }
        let entry = &mut out.symbols[id as usize];
        if entry.section != kUndefinedSection {
            return;
        }
        entry.section = section;
        entry.name = 0;
        entry.binding = Binding::Local;
        entry.r#type = SymbolType::Section;
    }

    pub(super) fn defined(&self, out: &ObjectFile, name: &[u8]) -> bool {
        self.names_
            .find_ref_by(|key| key.0.as_bytes().cmp(name))
            .is_some_and(|&id| out.symbols[id as usize].section != kUndefinedSection)
    }

    pub(super) fn define_register_alias(
        &mut self,
        name: &ByteString,
        reg: Register,
    ) -> Result<(), ModuleError> {
        *self.registers_.subscript_copy(name.as_bytes(), || {
            Ok::<_, ModuleError>(LabelName(ByteString::from_bytes(name.as_bytes())?))
        })? = reg;
        Ok(())
    }

    pub(super) fn r#type(
        &mut self,
        out: &mut ObjectFile,
        symbol: u32,
        ty: SymbolType,
    ) -> Result<(), Error> {
        self.explicit_types_
            .insert_set_copy(&symbol, || Ok::<_, Error>(symbol), false)?;
        out.symbols[symbol as usize].r#type = ty;
        Ok(())
    }

    pub(super) fn define_absolute(
        &mut self,
        out: &mut ObjectFile,
        symbol: u32,
        value: u64,
    ) -> Result<(), Error> {
        if !self.registers_.is_empty() {
            let name =
                ByteString::from_bytes(object_string(out, out.symbols[symbol as usize].name))?;
            self.remove_register_alias(name.as_bytes());
        }
        let entry = &mut out.symbols[symbol as usize];
        if entry.section == kAbsoluteSection {
            entry.value = value;
            Ok(())
        } else {
            self.define(out, symbol, kAbsoluteSection, value)
        }
    }

    pub(super) fn alias(
        &mut self,
        out: &ObjectFile,
        symbol: u32,
        target: u32,
        addend: i64,
    ) -> Result<(), Error> {
        if !self.registers_.is_empty() {
            let name =
                ByteString::from_bytes(object_string(out, out.symbols[symbol as usize].name))?;
            self.remove_register_alias(name.as_bytes());
        }
        vector::push(
            &mut self.aliases_,
            Alias {
                symbol,
                target,
                addend,
            },
        )?;
        Ok(())
    }

    fn numeric_symbol(&mut self, out: &mut ObjectFile) -> Result<u32, Error> {
        let entry = Symbol {
            alternate_entry: is_darwin(self.target_),
            ..Symbol::default()
        };
        let symbol = out.add_symbol(&entry)?;
        self.r#type(out, symbol, SymbolType::None)?;
        Ok(symbol)
    }

    fn numeric_reference(
        &mut self,
        out: &mut ObjectFile,
        name: &[u8],
        use_: u8,
        line: &ModuleLine,
        first: usize,
    ) -> Result<u32, Error> {
        let label = self.numeric_labels_.subscript_copy(name, || {
            Ok::<_, Error>(LabelName(ByteString::from_bytes(name)?))
        })?;
        if use_ == b'b' {
            if label.previous == 0 {
                let mut message = decimal::unsigned(u64::from(line.line))?;
                message.insert_prefix(b"module assembly line ")?;
                message.append(b", column ")?;
                message.append(decimal::unsigned(first as u64 + 1)?.as_bytes())?;
                message.append(b": undefined backward label ")?;
                message.append(name)?;
                return Err(BackendError::from_string(message.as_bytes())?.into());
            }
            return Ok(label.previous);
        }
        let label = if label.pending == 0 {
            let symbol = self.numeric_symbol(out)?;
            let label = self.numeric_labels_.find_mut(name).unwrap();
            label.pending = symbol;
            label
        } else {
            label
        };
        if use_ == b':' {
            label.previous = label.pending;
            label.pending = 0;
            return Ok(label.previous);
        }
        Ok(label.pending)
    }

    pub(super) fn numeric_uses(
        &mut self,
        out: &mut ObjectFile,
        line: &ModuleLine,
    ) -> Result<Vec<SymbolUse>, Error> {
        let mut numbered = Vec::new();
        let mut typed = line.symbols.iter().peekable();
        let text = line.text.as_bytes();
        let mut i = 0;
        let mut quote = false;
        while i < text.len() {
            if let Some(use_) = typed.peek()
                && i == use_.first as usize
            {
                i += use_.count as usize;
                typed.next();
                continue;
            }
            let c = text[i];
            if c == b'"' {
                quote = !quote;
            }
            if quote && c == b'\\' && i + 1 < text.len() {
                i += 1;
            }
            if quote || !name_character(c) || c == b'$' {
                i += 1;
                continue;
            }
            let first = i;
            i += 1;
            while i < text.len()
                && typed.peek().is_none_or(|use_| i < use_.first as usize)
                && name_character(text[i])
            {
                i += 1;
            }
            if !digit(c) {
                continue;
            }
            let mut end = first + 1;
            while end < i && digit(text[end]) {
                end += 1;
            }
            let mut use_ = 0;
            if end + 1 == i && matches!(text[end], b'f' | b'b') {
                use_ = text[end];
            } else if end == i && text.iter().position(|&c| !space(c)) == Some(first) {
                let mut separator = i;
                while separator < text.len() && space(text[separator]) {
                    separator += 1;
                }
                if text.get(separator) == Some(&b':') {
                    use_ = b':';
                }
            }
            if use_ == 0 {
                continue;
            }
            let mut normalized = first;
            while normalized + 1 < end && text[normalized] == b'0' {
                normalized += 1;
            }
            let name = ByteString::from_bytes(&text[normalized..end])?;
            let reference = SymbolReference {
                symbol: self.numeric_reference(out, name.as_bytes(), use_, line, first)?,
                ..SymbolReference::default()
            };
            vector::push(
                &mut numbered,
                SymbolUse {
                    first: first as u32,
                    count: (i - first) as u32,
                    reference,
                },
            )?;
        }
        if numbered.is_empty() || line.symbols.is_empty() {
            return Ok(numbered);
        }
        let mut combined = Vec::new();
        vector::reserve(&mut combined, numbered.len() + line.symbols.len())?;
        let mut typed = line.symbols.iter().peekable();
        for use_ in numbered {
            while typed.peek().is_some_and(|other| other.first < use_.first) {
                combined.push(*typed.next().unwrap());
            }
            combined.push(use_);
        }
        combined.extend(typed.copied());
        Ok(combined)
    }

    pub(super) fn finish(&self, out: &mut ObjectFile) -> Result<(), Error> {
        self.numeric_labels_.try_for_each_entry(|name, label| {
            if label.pending != 0 {
                let message = ByteString::concat(b"undefined forward label ", name.0.as_bytes())?;
                return Err::<(), Error>(BackendError::from_string(message.as_bytes())?.into());
            }
            Ok(())
        })?;
        let mut pending = OrderedMap::new();
        for (i, alias) in self.aliases_.iter().enumerate() {
            let symbol = alias.symbol;
            if out.symbols[symbol as usize].section != kUndefinedSection
                || !pending.emplace_with(symbol, || Ok::<_, Error>(i))?
            {
                let message = ByteString::concat(
                    b"duplicate module definition: ",
                    object_string(out, out.symbols[symbol as usize].name),
                )?;
                return Err(BackendError::from_string(message.as_bytes())?.into());
            }
        }
        let mut active = BitVector::new();
        active.resize(self.aliases_.len(), false)?;
        let mut path = Vec::new();
        for root in 0..self.aliases_.len() {
            let mut i = root;
            while out.symbols[self.aliases_[i].symbol as usize].section == kUndefinedSection {
                if active.get(i) {
                    return Err(
                        BackendError::from_cstr(c"cyclic or undefined module alias")?.into(),
                    );
                }
                active.set(i, true);
                vector::push(&mut path, i)?;
                let target = self.aliases_[i].target;
                if out.symbols[target as usize].section != kUndefinedSection {
                    break;
                }
                let Some(next) = pending.find(&target) else {
                    return Err(
                        BackendError::from_cstr(c"cyclic or undefined module alias")?.into(),
                    );
                };
                i = next;
            }
            while let Some(i) = path.pop() {
                let alias = self.aliases_[i];
                let target = out.symbols[alias.target as usize];
                self.define(
                    out,
                    alias.symbol,
                    target.section,
                    target.value.wrapping_add(alias.addend as u64),
                )?;
                if self.explicit_types_.find(&alias.symbol).is_none() {
                    out.symbols[alias.symbol as usize].r#type = target.r#type;
                }
                out.symbols[alias.symbol as usize].size = target.size;
            }
        }
        Ok(())
    }
}

impl SymbolLookup for ModuleSymbolLookup<'_> {
    fn lookup(
        &mut self,
        name: &ByteString,
        reference: &mut SymbolReference,
    ) -> Result<bool, ModuleError> {
        let bytes = name.as_bytes();
        if bytes.is_empty() || bytes[0].is_ascii_digit() {
            return Ok(false);
        }
        reference.symbol = self.0.named(self.1, name)?;
        Ok(true)
    }

    fn interposable(&self, name: &ByteString) -> Result<bool, ModuleError> {
        let bytes = name.as_bytes();
        let normalized = ByteString::from_bytes(
            if self.0.target_ == Target::MacOS && bytes.first() == Some(&b'_') {
                &bytes[1..]
            } else {
                bytes
            },
        )?;
        let Some(&id) = self
            .0
            .names_
            .find_ref_by(|key| key.0.as_bytes().cmp(normalized.as_bytes()))
        else {
            return Ok(false);
        };
        Ok(self
            .0
            .bindings_
            .find(&id)
            .flatten()
            .unwrap_or_else(|| self.1.symbols[id as usize].binding)
            != Binding::Local)
    }
    fn expression_symbols(&mut self) -> Option<&mut dyn ExpressionSymbols> {
        if self.2.is_some() { Some(self) } else { None }
    }

    fn absolute(&self, symbol: u32, value: &mut u64) -> bool {
        let Some(entry) = self.1.symbols.get(symbol as usize) else {
            return false;
        };
        if entry.section != kAbsoluteSection {
            return false;
        }
        *value = entry.value;
        true
    }

    fn register_alias(&self, name: &ByteString, reg: &mut Register) -> bool {
        let Some(&found) = self
            .0
            .registers_
            .find_ref_by(|key| key.0.as_bytes().cmp(name.as_bytes()))
        else {
            return false;
        };
        *reg = found;
        true
    }
}

pub fn remap_assembly_symbols(uses: &mut [SymbolUse], symbols: &[u32]) -> Result<(), Error> {
    for use_ in uses {
        let symbol = use_.reference.symbol as usize;
        if symbol >= symbols.len() || symbols[symbol] == 0 {
            return Err(InternalError::from_cstr(
                c"assembly symbol has no object identity",
                InternalError::kNoLocation,
            )?
            .into());
        }
        use_.reference.symbol = symbols[symbol];
    }
    Ok(())
}
