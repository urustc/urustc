use super::asm_model_h::{Dialect, Register, RegisterBank, SymbolReference, kNoId};
use super::asm_registers_cpp::parse_register;
use super::assembly_module_expression_h::{
    ExpressionSymbols, ModuleValue, assembly_instruction_addend, assembly_instruction_expression,
    assembly_integer_addend, assembly_integer_expression,
};
use super::assembly_module_text_h::{ModuleCursor, ModuleError};
use super::assembly_parser_h::*;
use crate::compat::{
    algorithm::lower_bound, byte_string::ByteString, ordered_map::OrderedMap, vector,
};

struct Parser<'a, 'b, 'c> {
    source_: &'a [u8],
    symbols_: &'a [SymbolUse],
    labels_: &'a [LabelUse],
    dialect_: Dialect,
    register_prefix_: bool,
    lookup_: Option<&'b mut dyn SymbolLookup>,
    state_: Option<&'c mut Syntax>,
    expressions_: Option<&'b mut dyn ExpressionSymbols>,
    pos_: usize,
    line_: u32,
    column_: u32,
}

#[repr(transparent)]
pub struct LabelName(pub ByteString);

impl std::borrow::Borrow<[u8]> for LabelName {
    fn borrow(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl PartialEq for LabelName {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_bytes() == other.0.as_bytes()
    }
}

impl Eq for LabelName {}

impl PartialOrd for LabelName {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for LabelName {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.as_bytes().cmp(other.0.as_bytes())
    }
}

fn alpha(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c == b'.'
}

fn segment_prefix(initial: u8, second: u8) -> u8 {
    if (second | 0x20) != b's' {
        return 0;
    }
    match initial | 0x20 {
        b'e' => 0x26,
        b'c' => 0x2e,
        b's' => 0x36,
        b'd' => 0x3e,
        b'f' => 0x64,
        b'g' => 0x65,
        _ => 0,
    }
}

impl<'a, 'b, 'c> Parser<'a, 'b, 'c> {
    fn new(
        source: &'a ByteString,
        dialect: Dialect,
        symbols: &'a [SymbolUse],
        labels: &'a [LabelUse],
        lookup: Option<&'b mut dyn SymbolLookup>,
        state: Option<&'c mut Syntax>,
        expressions: Option<&'b mut dyn ExpressionSymbols>,
    ) -> Self {
        Self {
            source_: source.as_bytes(),
            symbols_: symbols,
            labels_: labels,
            dialect_: state.as_ref().map_or(dialect, |state| state.dialect),
            register_prefix_: state
                .as_ref()
                .map_or(dialect == Dialect::Att, |state| state.register_prefix),
            lookup_: lookup,
            state_: state,
            expressions_: expressions,
            pos_: 0,
            line_: 1,
            column_: 1,
        }
    }

    fn current(&self) -> u8 {
        self.source_.get(self.pos_).copied().unwrap_or(0)
    }

    fn step(&mut self) {
        if self.current() == b'\n' {
            self.line_ = self.line_.wrapping_add(1);
            self.column_ = 1;
        } else {
            self.column_ = self.column_.wrapping_add(1);
        }
        self.pos_ += 1;
    }

    fn space(&mut self) {
        while matches!(self.current(), b' ' | b'\t' | b'\r') {
            self.step();
        }
    }

    fn take(&mut self, c: u8) -> bool {
        self.space();
        if self.current() != c {
            return false;
        }
        self.step();
        true
    }

    fn expect(&mut self, c: u8) -> Result<(), ModuleError> {
        if !self.take(c) {
            let mut message = ByteString::from_bytes(b"expected '")?;
            message.push_back(c)?;
            message.push_back(b'\'')?;
            return self.fail_owned(message);
        }
        Ok(())
    }

    fn fail<T>(&self, message: &[u8]) -> Result<T, ModuleError> {
        // The source's const string argument and exception payload are
        // distinct owners. Capturing the cursor does not change either.
        let message = ByteString::from_bytes(message)?;
        Err(ModuleError::assembly(
            message.as_bytes(),
            self.line_,
            self.column_,
        ))
    }

    fn word(&mut self, fold: bool) -> Result<ByteString, ModuleError> {
        self.space();
        let mut result = ByteString::new();
        while alpha(self.current()) || self.current().is_ascii_digit() {
            let c = self.current();
            result.push_back(if fold { c.to_ascii_lowercase() } else { c })?;
            self.step();
        }
        if result.is_empty() {
            return self.fail(b"expected assembly identifier");
        }
        Ok(result)
    }

    fn integer(&mut self) -> Result<u64, ModuleError> {
        let mut cursor = ModuleCursor::from_source(
            self.source_,
            self.pos_ as u32,
            self.line_,
            self.column_,
            None,
        );
        let value = cursor.number()?;
        self.column_ += cursor.position() - self.pos_ as u32;
        self.pos_ = cursor.position() as usize;
        Ok(value)
    }

    fn expressions(&mut self) -> Option<&mut dyn ExpressionSymbols> {
        if let Some(expressions) = &mut self.expressions_ {
            return Some(*expressions);
        }
        self.lookup_.as_deref_mut()?.expression_symbols()
    }

    fn expression(&mut self, addend: bool) -> Result<u64, ModuleError> {
        if !addend && self.dialect_ == Dialect::Att && self.expressions().is_some() {
            let value = self.module_expression_value()?;
            if value.relocatable() {
                return self.fail(b"assembly directive requires an absolute expression");
            }
            return Ok(value.bits);
        }
        let mut cursor = ModuleCursor::from_source(
            self.source_,
            self.pos_ as u32,
            self.line_,
            self.column_,
            None,
        );
        let value = if addend {
            assembly_integer_addend(&mut cursor)?
        } else {
            assembly_integer_expression(&mut cursor)?
        };
        self.column_ += cursor.position() - self.pos_ as u32;
        self.pos_ = cursor.position() as usize;
        Ok(value)
    }

    fn att_address_tuple(&self) -> Result<bool, ModuleError> {
        if self.current() != b'(' {
            return Ok(false);
        }
        let mut next = self.pos_ + 1;
        while next < self.source_.len() && matches!(self.source_[next], b' ' | b'\t') {
            next += 1;
        }
        if next == self.source_.len() {
            return Ok(false);
        }
        Ok(self.source_[next] == b',' || self.register_start(next)?)
    }

    fn register_start(&self, at: usize) -> Result<bool, ModuleError> {
        let Some(&first) = self.source_.get(at) else {
            return Ok(false);
        };
        if if self.register_prefix_ {
            first == b'%'
        } else {
            alpha(first)
        } {
            return Ok(true);
        }
        if !alpha(first)
            || !self
                .state_
                .as_ref()
                .is_some_and(|state| state.register_aliases)
        {
            return Ok(false);
        }
        let Some(lookup) = self.lookup_.as_ref() else {
            return Ok(false);
        };
        let mut end = at + 1;
        while end < self.source_.len()
            && (alpha(self.source_[end]) || self.source_[end].is_ascii_digit())
        {
            end += 1;
        }
        Ok(lookup.register_alias(
            &ByteString::from_bytes(&self.source_[at..end])?,
            &mut Register::default(),
        ))
    }

    fn reg(&mut self) -> Result<Register, ModuleError> {
        self.space();
        let prefixed = self.register_prefix_ && self.take(b'%');
        let name = self.word(false)?;
        let mut result = Register::default();
        if self
            .state_
            .as_ref()
            .is_some_and(|state| state.register_aliases)
            && self
                .lookup_
                .as_ref()
                .is_some_and(|lookup| lookup.register_alias(&name, &mut result))
        {
            return Ok(result);
        }
        if self.register_prefix_ && !prefixed {
            return self.fail(b"assembly register requires a percent prefix");
        }
        if !parse_register(name.as_bytes(), name.len(), &mut result) {
            return self.fail_owned(ByteString::concat(
                b"unknown architectural register: ",
                name.as_bytes(),
            )?);
        }
        self.x87_index(&name, &mut result)?;
        Ok(result)
    }

    fn x87_index(&mut self, name: &ByteString, reg: &mut Register) -> Result<(), ModuleError> {
        if reg.bank != RegisterBank::X87 || name.len() != 2 || !self.take(b'(') {
            return Ok(());
        }
        let index = self.integer()?;
        if index > 7 {
            return self.fail(b"x87 register index exceeds seven");
        }
        self.expect(b')')?;
        reg.number = index as u8;
        Ok(())
    }

    // Dynamic callers already constructed the const string argument to fail.
    fn fail_owned<T>(&self, message: ByteString) -> Result<T, ModuleError> {
        Err(ModuleError::assembly(
            message.as_bytes(),
            self.line_,
            self.column_,
        ))
    }

    fn address_register(&self, address: &Address, reg: &Register) -> Result<(), ModuleError> {
        if reg.bank != RegisterBank::Gpr
            || (!matches!(reg.bits, 32 | 64)
                && (reg.bits != 16
                    || self.state_.is_none()
                    || self.state_.as_ref().unwrap().code_bits == 64))
            || reg.offset != 0
        {
            return self.fail(
                b"assembly address requires a general register of a supported address width",
            );
        }
        if address.rip
            || (address.has_base && address.base.bits != reg.bits)
            || (address.has_index && address.index.bits != reg.bits)
        {
            return self
                .fail(b"assembly address registers must have the same width and cannot index RIP");
        }
        Ok(())
    }

    /// A constant factor in an address: a number, or an expression in
    /// parentheses.
    fn address_constant(&mut self) -> Result<i64, ModuleError> {
        if !self.take(b'(') {
            return Ok(self.integer()? as i64);
        }
        let value = self.expression(false)?;
        self.expect(b')')?;
        Ok(value as i64)
    }

    /// Adds the register `value` to an address: as its base, or times `scale`
    /// as its index.
    fn address_term(
        &self,
        address: &mut Address,
        value: Register,
        scale: Option<u64>,
    ) -> Result<(), ModuleError> {
        self.address_register(address, &value)?;
        if scale.is_some_and(|scale| !matches!(scale, 1 | 2 | 4 | 8)) {
            return self.fail(b"assembly address scale must be 1, 2, 4 or 8");
        }
        if scale.is_none() && !address.has_base {
            address.base = value;
            address.has_base = true;
        } else if !address.has_index && value.number != 4 {
            address.index = value;
            address.has_index = true;
            address.scale = scale.unwrap_or(1) as u8;
        } else {
            return self.fail(b"invalid or repeated assembly address index");
        }
        Ok(())
    }

    fn intel_memory(&mut self, bits: u16) -> Result<Operand, ModuleError> {
        let mut result = Operand::default();
        result.kind = OperandKind::Memory;
        result.bits = bits;
        self.expect(b'[')?;
        let mut first = true;
        let mut displacement = 0i64;
        loop {
            let mut minus = false;
            if !first {
                minus = self.take(b'-');
                if !minus {
                    self.expect(b'+')?;
                }
            }
            self.space();
            let mut bound = Operand::default();
            if self.rip_register(&mut result.address)? {
                if minus {
                    return self.fail(b"an assembly address cannot subtract RIP");
                }
            } else if self.symbol(&mut bound)? {
                if bound.kind == OperandKind::Immediate {
                    let term = bound.immediate as i64;
                    if i32::try_from(term).is_err() {
                        return self.fail(b"assembly address displacement exceeds 32 bits");
                    }
                    displacement += if minus { -term } else { term };
                } else {
                    if minus || result.address.symbol.symbol != kNoId {
                        return self.fail(b"invalid assembly symbol expression");
                    }
                    result.address.symbol = bound.address.symbol;
                    result
                        .address
                        .local
                        .assign(bound.address.local.as_bytes())?;
                    result.address.relocation = bound.address.relocation;
                    displacement += bound.address.displacement;
                }
            } else if self.register_start(self.pos_)? {
                if minus {
                    return self.fail(b"an assembly address cannot subtract a register");
                }
                let value = self.reg()?;
                let scale = match self.take(b'*') {
                    true => Some(self.integer()?),
                    false => None,
                };
                self.address_term(&mut result.address, value, scale)?;
            } else {
                let mut term = self.address_constant()?;
                let mut scale = None;
                while scale.is_none() && self.take(b'*') {
                    self.space();
                    if !minus && self.register_start(self.pos_)? {
                        scale = Some(std::mem::take(&mut term) as u64);
                        let value = self.reg()?;
                        self.address_term(&mut result.address, value, scale)?;
                    } else {
                        term = term.saturating_mul(self.address_constant()?);
                    }
                }
                if i32::try_from(term).is_err() {
                    return self.fail(b"assembly address displacement exceeds 32 bits");
                }
                displacement += if minus { -term } else { term };
            }
            if i32::try_from(displacement).is_err() {
                return self.fail(b"assembly address displacement exceeds 32 bits");
            }
            first = false;
            self.space();
            if matches!(self.current(), b']' | 0 | b'\n') {
                break;
            }
        }
        self.expect(b']')?;
        if i32::try_from(displacement).is_err() {
            return self.fail(b"assembly address displacement exceeds 32 bits");
        }
        result.address.displacement = displacement;
        Ok(result)
    }

    fn att_memory(&mut self, displacement: i64) -> Result<Operand, ModuleError> {
        if displacement < i32::MIN as i64 || displacement > i32::MAX as i64 {
            return self.fail(b"assembly address displacement exceeds 32 bits");
        }
        let mut result = Operand::default();
        result.kind = OperandKind::Memory;
        result.address.displacement = displacement;
        if !self.take(b'(') {
            return Ok(result);
        }
        self.space();
        if !self.rip_register(&mut result.address)? && self.register_start(self.pos_)? {
            result.address.base = self.reg()?;
            self.address_register(&result.address, &result.address.base)?;
            result.address.has_base = true;
        }
        if self.take(b',') {
            result.address.index = self.reg()?;
            self.address_register(&result.address, &result.address.index)?;
            if result.address.index.number == 4 {
                return self.fail(b"rsp cannot be an assembly address index");
            }
            result.address.has_index = true;
            if self.take(b',') {
                let scale = self.expression(false)?;
                if !matches!(scale, 1 | 2 | 4 | 8) {
                    return self.fail(b"assembly address scale must be 1, 2, 4 or 8");
                }
                result.address.scale = scale as u8;
            }
        }
        self.expect(b')')?;
        if !result.address.has_base && !result.address.has_index && !result.address.rip {
            return self.fail(b"empty assembly address");
        }
        Ok(result)
    }

    fn segment_override(&mut self) -> u8 {
        let mut first = self.pos_;
        if self.register_prefix_ {
            if self.current() != b'%' {
                return 0;
            }
            first += 1;
            while first < self.source_.len() && matches!(self.source_[first], b' ' | b'\t') {
                first += 1;
            }
        }
        if first + 2 >= self.source_.len() {
            return 0;
        }
        let prefix = segment_prefix(self.source_[first], self.source_[first + 1]);
        if prefix == 0 {
            return 0;
        }
        let mut colon = first + 2;
        while colon < self.source_.len() && matches!(self.source_[colon], b' ' | b'\t') {
            colon += 1;
        }
        if self.source_.get(colon) != Some(&b':') {
            return 0;
        }
        while self.pos_ <= colon {
            self.step();
        }
        prefix
    }

    fn operand(&mut self, mnemonic: &[u8]) -> Result<Operand, ModuleError> {
        self.space();
        if self.dialect_ == Dialect::Att
            && self.current() == b'('
            && self.att_address_tuple()?
            && matches!(
                mnemonic,
                b"in" | b"inb" | b"inw" | b"inl" | b"out" | b"outb" | b"outw" | b"outl"
            )
        {
            self.step();
            let mut result = Operand::default();
            result.kind = OperandKind::Register;
            result.reg = self.reg()?;
            result.bits = result.reg.bits;
            self.expect(b')')?;
            return Ok(result);
        }
        let segment = self.segment_override();
        let mut result = self.unsegmented_operand()?;
        if segment != 0 {
            if result.kind != OperandKind::Memory {
                return self.fail(b"segment override requires a memory operand");
            }
            result.address.segment = segment;
        }
        Ok(result)
    }

    fn unsegmented_operand(&mut self) -> Result<Operand, ModuleError> {
        self.space();
        let mut result = Operand::default();
        if self.dialect_ == Dialect::Att {
            if self.take(b'$') {
                if !self.att_symbol(&mut result)? {
                    if self.expressions().is_some() {
                        let value = self.module_expression_value()?;
                        self.module_operand_value(&mut result, value)?;
                    } else {
                        result.immediate = self.expression(false)?;
                    }
                }
                return Ok(result);
            }
            if !self.att_symbol(&mut result)? {
                if self.register_start(self.pos_)? {
                    result.kind = OperandKind::Register;
                    result.reg = self.reg()?;
                    result.bits = result.reg.bits;
                    return Ok(result);
                }
                if self.att_address_tuple()? {
                    return self.att_memory(0);
                }
                if self.expressions().is_none() {
                    let displacement = self.expression(false)? as i64;
                    return self.att_memory(displacement);
                }
                let value = self.module_expression_value()?;
                self.module_operand_value(&mut result, value)?;
            }
            if result.kind == OperandKind::Immediate {
                return self.att_memory(result.immediate as i64);
            }
            let binding = result.address.copy()?;
            result = self.att_memory(0)?;
            result.address.displacement = binding.displacement;
            result.address.symbol = binding.symbol;
            result.address.subtrahend = binding.subtrahend;
            result.address.local.assign(binding.local.as_bytes())?;
            result.address.relocation = binding.relocation;
            return Ok(result);
        }
        if self.register_prefix_ && self.current() == b'%' {
            result.kind = OperandKind::Register;
            result.reg = self.reg()?;
            result.bits = result.reg.bits;
            return Ok(result);
        }
        if self.current() == b'[' {
            return self.intel_memory(0);
        }
        if self.symbol(&mut result)? {
            return Ok(result);
        }
        if alpha(self.current()) {
            let name = self.word(true)?;
            let alias = self
                .state_
                .as_ref()
                .is_some_and(|state| state.register_aliases)
                && self
                    .lookup_
                    .as_ref()
                    .is_some_and(|lookup| lookup.register_alias(&name, &mut result.reg));
            if alias || parse_register(name.as_bytes(), name.len(), &mut result.reg) {
                if self.register_prefix_ && !alias {
                    return self.fail(b"assembly register requires a percent prefix");
                }
                if !alias {
                    self.x87_index(&name, &mut result.reg)?;
                }
                result.kind = OperandKind::Register;
                result.bits = result.reg.bits;
                return Ok(result);
            }
            let sizes: [&[u8]; 8] = [
                b"byte", b"word", b"dword", b"qword", b"tbyte", b"xmmword", b"ymmword", b"zmmword",
            ];
            let bits = [8, 16, 32, 64, 80, 128, 256, 512];
            for i in 0..8 {
                if name.as_bytes() == sizes[i] {
                    if self.word(true)?.as_bytes() != b"ptr" {
                        return self.fail(b"expected ptr after assembly memory width");
                    }
                    return self.intel_memory(bits[i]);
                }
            }
            return self.fail_owned(ByteString::concat(
                b"unsupported assembly symbol expression: ",
                name.as_bytes(),
            )?);
        }
        result.immediate = self.expression(false)?;
        Ok(result)
    }

    fn decorators(&mut self, operand: &mut Operand) -> Result<(), ModuleError> {
        while self.take(b'{') {
            self.take(b'%');
            let name = self.word(true)?;
            let mut reg = Register::default();
            if parse_register(name.as_bytes(), name.len(), &mut reg)
                && reg.bank == RegisterBank::Mask
            {
                if reg.number == 0 || operand.mask != 0 {
                    return self.fail(b"invalid or repeated assembly write mask");
                }
                operand.mask = reg.number;
            } else if name.as_bytes() == b"z" {
                if operand.zero {
                    return self.fail(b"repeated zero-mask modifier");
                }
                operand.zero = true;
            } else {
                let counts: [&[u8]; 6] = [b"1to2", b"1to4", b"1to8", b"1to16", b"1to32", b"1to64"];
                let mut found = false;
                for (i, count) in counts.iter().enumerate() {
                    if name.as_bytes() == *count {
                        if operand.broadcast != 0 {
                            return self.fail(b"repeated broadcast modifier");
                        }
                        operand.broadcast = 2 << i;
                        found = true;
                    }
                }
                if !found {
                    return self.fail_owned(ByteString::concat(
                        b"assembly decorator is not implemented: ",
                        name.as_bytes(),
                    )?);
                }
            }
            self.expect(b'}')?;
        }
        Ok(())
    }

    fn rip_register(&mut self, address: &mut Address) -> Result<bool, ModuleError> {
        let mut first = self.pos_;
        if self.register_prefix_ {
            if self.current() != b'%' {
                return Ok(false);
            }
            first += 1;
            while first < self.source_.len() && matches!(self.source_[first], b' ' | b'\t') {
                first += 1;
            }
        }
        let end = first + 3;
        if !self
            .source_
            .get(first..end)
            .is_some_and(|bytes| bytes.eq_ignore_ascii_case(b"rip"))
        {
            return Ok(false);
        }
        let following = self.source_.get(end).copied().unwrap_or(0);
        if alpha(following) || following.is_ascii_digit() {
            return Ok(false);
        }
        if address.rip || address.has_base || address.has_index {
            return self.fail(b"invalid RIP-relative assembly address");
        }
        while self.pos_ < end {
            self.step();
        }
        address.rip = true;
        Ok(true)
    }

    fn att_symbol(&mut self, operand: &mut Operand) -> Result<bool, ModuleError> {
        self.space();
        if self.current() != b'(' || self.att_address_tuple()? {
            return self.symbol(operand);
        }
        let saved_position = self.pos_;
        let saved_column = self.column_;
        self.step();
        if self.symbol(operand)? {
            self.expect(b')')?;
            return Ok(true);
        }
        self.pos_ = saved_position;
        self.column_ = saved_column;
        Ok(false)
    }

    fn symbol_at(&self, position: usize) -> Option<SymbolUse> {
        let found = lower_bound(self.symbols_, &position, &|span, position| {
            (span.first as usize) < *position
        });
        self.symbols_
            .get(found)
            .copied()
            .filter(|span| span.first as usize == position)
    }

    fn module_expression_value(&mut self) -> Result<ModuleValue, ModuleError> {
        let mut cursor = ModuleCursor::from_source(
            self.source_,
            self.pos_ as u32,
            self.line_,
            self.column_,
            Some(self.symbols_),
        );
        let value = assembly_instruction_expression(&mut cursor, self.expressions().unwrap())?;
        self.column_ += cursor.position() - self.pos_ as u32;
        self.pos_ = cursor.position() as usize;
        Ok(value)
    }

    fn module_symbol_addend(
        &mut self,
        operand: &mut Operand,
        absolute: bool,
        bits: u64,
    ) -> Result<(), ModuleError> {
        let mut initial = ModuleValue::new(bits.wrapping_add(operand.address.symbol.addend as u64));
        if !absolute {
            initial.positive = operand.address.symbol.symbol;
        }
        let mut cursor = ModuleCursor::from_source(
            self.source_,
            self.pos_ as u32,
            self.line_,
            self.column_,
            Some(self.symbols_),
        );
        let value = assembly_instruction_addend(&mut cursor, self.expressions().unwrap(), initial)?;
        self.column_ += cursor.position() - self.pos_ as u32;
        self.pos_ = cursor.position() as usize;
        self.module_operand_value(operand, value)
    }

    fn module_operand_value(
        &self,
        operand: &mut Operand,
        value: ModuleValue,
    ) -> Result<(), ModuleError> {
        let address = &mut operand.address;
        if !value.relocatable() {
            if address.relocation != Relocation::Address {
                return self.fail(b"absolute assembly symbols have no relocation");
            }
            operand.kind = OperandKind::Immediate;
            operand.immediate = value.bits;
            return Ok(());
        }
        if value.positive == kNoId
            || (value.negative != kNoId && address.relocation != Relocation::Address)
        {
            return self.fail(b"assembly instruction expression cannot use this symbol difference");
        }
        operand.kind = OperandKind::Symbol;
        address.symbol.symbol = value.positive;
        address.subtrahend = value.negative;
        address.displacement = value.bits as i64;
        Ok(())
    }

    fn symbol(&mut self, operand: &mut Operand) -> Result<bool, ModuleError> {
        self.space();
        let mut reference = SymbolReference::default();
        if let Some(found) = self.symbol_at(self.pos_) {
            reference = found.reference;
            for _ in 0..found.count {
                self.step();
            }
        } else {
            let begin = self.pos_;
            let mut end = begin;
            let numeric = self.current().is_ascii_digit();
            if numeric {
                while end < self.source_.len() && self.source_[end].is_ascii_digit() {
                    end += 1;
                }
                if end == self.source_.len() || !matches!(self.source_[end], b'f' | b'b') {
                    return Ok(false);
                }
                end += 1;
                if end < self.source_.len()
                    && (alpha(self.source_[end]) || self.source_[end].is_ascii_digit())
                {
                    return Ok(false);
                }
            } else {
                if !alpha(self.current()) {
                    return Ok(false);
                }
                while end < self.source_.len()
                    && (alpha(self.source_[end]) || self.source_[end].is_ascii_digit())
                {
                    end += 1;
                }
            }
            let name = ByteString::from_bytes(&self.source_[begin..end])?;
            let mut keyword = ByteString::new();
            if self.dialect_ == Dialect::Intel && name.len() <= 7 {
                keyword.assign(name.as_bytes())?;
                keyword.as_mut_bytes().make_ascii_lowercase();
            }
            let spelling = if keyword.is_empty() {
                name.as_bytes()
            } else {
                keyword.as_bytes()
            };
            let mut reg = Register::default();
            if matches!(
                spelling,
                b"rip"
                    | b"byte"
                    | b"word"
                    | b"dword"
                    | b"qword"
                    | b"xmmword"
                    | b"ymmword"
                    | b"zmmword"
                    | b"tbyte"
            ) || parse_register(name.as_bytes(), name.len(), &mut reg)
                || (self
                    .state_
                    .as_ref()
                    .is_some_and(|state| state.register_aliases)
                    && self
                        .lookup_
                        .as_ref()
                        .is_some_and(|lookup| lookup.register_alias(&name, &mut reg)))
            {
                return Ok(false);
            }
            if self.lookup_.is_some() && !numeric {
                if name.as_bytes() == b"."
                    && self.dialect_ == Dialect::Att
                    && self.expressions().is_some()
                {
                    reference.symbol = 0;
                } else if !self
                    .lookup_
                    .as_deref_mut()
                    .unwrap()
                    .lookup(&name, &mut reference)?
                {
                    return Ok(false);
                }
            } else {
                operand.address.local.assign(name.as_bytes())?;
            }
            while self.pos_ < end {
                self.step();
            }
        }
        operand.kind = OperandKind::Symbol;
        operand.address.symbol = reference;
        let mut displacement = reference.addend;
        let mut bits = 0;
        let absolute = self
            .lookup_
            .as_ref()
            .is_some_and(|lookup| lookup.absolute(reference.symbol, &mut bits));
        self.space();
        if self.take(b'@') {
            let relocation = self.word(true)?;
            operand.address.relocation = match relocation.as_bytes() {
                b"gotpcrel" => Relocation::Got,
                b"gottpoff" => Relocation::GotTpOff,
                b"tlvp" => Relocation::Tlv,
                b"plt" => Relocation::Plt,
                _ => Relocation::Address,
            };
            if operand.address.relocation == Relocation::Address {
                return self.fail(b"unsupported assembly symbol relocation");
            }
        }
        self.space();
        if reference.symbol != kNoId
            && self.dialect_ == Dialect::Att
            && self.expressions().is_some()
        {
            self.module_symbol_addend(operand, absolute, bits)?;
            return Ok(true);
        }
        if matches!(self.current(), b'+' | b'-') {
            let mut next = self.pos_ + 1;
            while next < self.source_.len() && matches!(self.source_[next], b' ' | b'\t') {
                next += 1;
            }
            if next < self.source_.len()
                && (self.source_[next].is_ascii_digit() || self.source_[next] == b'(')
            {
                let term = if self.dialect_ == Dialect::Att {
                    self.expression(true)?
                } else {
                    self.integer()?
                } as i64;
                if !absolute && i32::try_from(term).is_err() {
                    return self.fail(b"assembly symbol displacement exceeds 32 bits");
                }
                if absolute {
                    bits = bits.wrapping_add(term as u64);
                } else {
                    displacement = displacement.wrapping_add(term);
                }
            }
        }
        if absolute {
            if operand.address.relocation != Relocation::Address {
                return self.fail(b"absolute assembly symbols have no relocation");
            }
            operand.kind = OperandKind::Immediate;
            operand.immediate = bits.wrapping_add(displacement as u64);
            return Ok(true);
        }
        if i32::try_from(displacement).is_err() {
            return self.fail(b"assembly symbol displacement exceeds 32 bits");
        }
        operand.address.displacement = displacement;
        Ok(true)
    }

    fn target(&mut self) -> Result<Operand, ModuleError> {
        self.space();
        let mut result = Operand::default();
        let label = lower_bound(self.labels_, &self.pos_, &|span, position| {
            (span.first as usize) < *position
        });
        if label != self.labels_.len() && self.labels_[label].first as usize == self.pos_ {
            let label = self.labels_[label];
            result.kind = OperandKind::Label;
            result.label = label.operand;
            result.external_label = true;
            for _ in 0..label.count {
                self.step();
            }
            return Ok(result);
        }
        if self.symbol_at(self.pos_).is_some() {
            let numeric = self.current().is_ascii_digit();
            self.symbol(&mut result)?;
            result.numeric_branch = numeric
                && result.address.displacement == 0
                && result.address.relocation == Relocation::Address
                && result.address.subtrahend == kNoId;
            return Ok(result);
        }
        result.kind = OperandKind::Label;
        if self.dialect_ == Dialect::Intel && self.current() == b'[' {
            return self.intel_memory(0);
        }
        if self.dialect_ == Dialect::Intel && self.register_prefix_ && self.current() == b'%' {
            result.kind = OperandKind::Register;
            result.reg = self.reg()?;
            result.bits = result.reg.bits;
            return Ok(result);
        }
        result.target = self.word(false)?;
        if (self.lookup_.is_some()
            || self
                .state_
                .as_ref()
                .is_some_and(|state| state.named_externals))
            && self.take(b'@')
        {
            if self.word(true)?.as_bytes() != b"plt" {
                return self.fail(b"unsupported direct module branch relocation");
            }
            if let Some(lookup) = self.lookup_.as_deref_mut() {
                if !lookup.lookup(&result.target, &mut result.address.symbol)? {
                    return self.fail(b"unsupported direct module branch relocation");
                }
            } else {
                result.address.local.assign(result.target.as_bytes())?;
            }
            result.kind = OperandKind::Symbol;
            result.address.relocation = Relocation::Plt;
            return Ok(result);
        }
        if self.dialect_ == Dialect::Intel {
            if parse_register(
                result.target.as_bytes(),
                result.target.len(),
                &mut result.reg,
            ) {
                if self.register_prefix_ {
                    return self.fail(b"assembly register requires a percent prefix");
                }
                result.kind = OperandKind::Register;
                result.bits = result.reg.bits;
            } else if result.target.as_bytes() == b"qword" {
                if self.word(true)?.as_bytes() != b"ptr" {
                    return self.fail(b"expected ptr after assembly branch width");
                }
                return self.intel_memory(64);
            }
        }
        Ok(result)
    }

    fn resolve_labels(&mut self, instructions: &mut [Instruction]) -> Result<(), ModuleError> {
        let named_externals = self
            .state_
            .as_ref()
            .is_some_and(|state| state.named_externals);
        let mut local_symbols = OrderedMap::new();
        let mut named = OrderedMap::new();
        let mut numbered = OrderedMap::new();
        for (i, inst) in instructions.iter().enumerate() {
            if !inst.label {
                continue;
            }
            let mnemonic = inst.mnemonic.as_bytes();
            if inst.symbol_definition != kNoId {
                if mnemonic.iter().all(u8::is_ascii_digit) {
                    local_symbols
                        .emplace_with(inst.symbol_definition, || Ok::<_, ModuleError>(i as u32))?;
                }
                continue;
            }
            if mnemonic.iter().all(u8::is_ascii_digit) {
                let positions = numbered.subscript_copy(mnemonic, || {
                    Ok::<_, ModuleError>(LabelName(ByteString::from_bytes(mnemonic)?))
                })?;
                vector::push(positions, i as u32)?;
            } else if !named.emplace_copy(mnemonic, || {
                Ok::<_, ModuleError>((LabelName(ByteString::from_bytes(mnemonic)?), i as u32))
            })? {
                return Err(ModuleError::Assembly(AssemblyError {
                    message: ByteString::concat(b"duplicate assembly label: ", mnemonic)?,
                    line: inst.line,
                    column: inst.column,
                }));
            }
        }
        for (i, inst) in instructions.iter_mut().enumerate() {
            for operand in &mut inst.operands {
                if operand.numeric_branch {
                    if let Some(index) = local_symbols.find(&operand.address.symbol.symbol) {
                        operand.kind = OperandKind::Label;
                        operand.label = index;
                    }
                    continue;
                }
                let local_name = !operand.address.local.is_empty();
                let absolute = operand.kind == OperandKind::Symbol && local_name;
                if absolute && !named_externals {
                    return Err(ModuleError::assembly(
                        b"local code address requires RIP-relative memory",
                        inst.line,
                        inst.column,
                    ));
                }
                let memory = operand.kind == OperandKind::Memory && local_name;
                if (!memory && !absolute && operand.kind != OperandKind::Label)
                    || operand.external_label
                {
                    continue;
                }
                let name = if memory || absolute {
                    &operand.address.local
                } else {
                    &operand.target
                };
                if let Some(lookup) = self.lookup_.as_deref_mut()
                    && lookup.interposable(name)?
                    && lookup.lookup(name, &mut operand.address.symbol)?
                {
                    operand.kind = OperandKind::Symbol;
                    continue;
                }
                let bytes = name.as_bytes();
                let mut selected = u32::MAX;
                if bytes.len() >= 2
                    && matches!(bytes[bytes.len() - 1], b'f' | b'b')
                    && bytes.iter().position(|c| !c.is_ascii_digit()) == Some(bytes.len() - 1)
                {
                    let number = ByteString::from_bytes(&bytes[..bytes.len() - 1])?;
                    if let Some(positions) =
                        numbered.find_ref_by(|key| key.0.as_bytes().cmp(number.as_bytes()))
                    {
                        let next =
                            lower_bound(positions, &(i as u32), &|position, at| position < at);
                        if bytes[bytes.len() - 1] == b'f' && next != positions.len() {
                            selected = positions[next];
                        } else if bytes[bytes.len() - 1] == b'b' && next != 0 {
                            selected = positions[next - 1];
                        }
                    }
                } else if let Some(index) = named.find_ref_by(|key| key.0.as_bytes().cmp(bytes)) {
                    selected = *index;
                }
                if selected == u32::MAX {
                    if let Some(lookup) = self.lookup_.as_deref_mut()
                        && lookup.lookup(name, &mut operand.address.symbol)?
                    {
                        if !memory {
                            operand.kind = OperandKind::Symbol;
                        }
                        continue;
                    }
                    if !named_externals
                        || bytes.is_empty()
                        || bytes[0].is_ascii_digit()
                        || bytes.starts_with(b".L")
                    {
                        return Err(ModuleError::Assembly(AssemblyError {
                            message: ByteString::concat(
                                b"undefined assembly-local label: ",
                                bytes,
                            )?,
                            line: inst.line,
                            column: inst.column,
                        }));
                    }
                    if !memory {
                        if !absolute {
                            operand.address.local.assign(operand.target.as_bytes())?;
                        }
                        operand.kind = OperandKind::Symbol;
                    }
                    continue;
                }
                if memory || absolute {
                    operand.address.label = selected;
                } else {
                    operand.label = selected;
                }
            }
        }
        Ok(())
    }

    fn strings(&mut self, inst: &mut Instruction, terminate: bool) -> Result<(), ModuleError> {
        let mut cursor = ModuleCursor::from_source(
            self.source_,
            self.pos_ as u32,
            self.line_,
            self.column_,
            None,
        );
        inst.data = true;
        inst.string_data = true;
        loop {
            loop {
                let value = cursor.quoted()?;
                if value.len() + inst.bytes.len() + usize::from(terminate) > (1 << 20) {
                    return Err(cursor.fail_literal(b"assembly data exceeds byte limit"));
                }
                vector::insert_copy(&mut inst.bytes, value.as_bytes())?;
                if !cursor.quoted_start() {
                    break;
                }
            }
            if terminate {
                vector::push(&mut inst.bytes, 0)?;
            }
            if !cursor.take(b',') {
                break;
            }
        }
        while self.pos_ < cursor.position() as usize {
            self.step();
        }
        Ok(())
    }

    fn directive(&mut self, inst: &mut Instruction) -> Result<bool, ModuleError> {
        let name = inst.mnemonic.as_bytes();
        if matches!(name, b".ascii" | b".asciz" | b".string") {
            let terminate = name != b".ascii";
            self.strings(inst, terminate)?;
            return Ok(true);
        }
        if matches!(name, b".p2align" | b".balign" | b".align") {
            let mut alignment = self.expression(false)?;
            if name == b".p2align"
                || (name == b".align"
                    && self
                        .state_
                        .as_ref()
                        .is_some_and(|state| state.power_alignment))
            {
                if alignment > 20 {
                    return self.fail(b"assembly alignment exponent exceeds limit");
                }
                alignment = 1 << alignment;
            }
            if alignment == 0 || alignment > (1 << 20) || (alignment & (alignment - 1)) != 0 {
                return self.fail(b"assembly alignment requires a bounded power of two");
            }
            inst.alignment = alignment as u32;
            if self.take(b',') {
                if self.current() != b',' {
                    let fill = self.expression(false)?;
                    if fill > 255 {
                        return self.fail(b"assembly alignment fill exceeds one byte");
                    }
                    inst.fill = fill as i16;
                }
                if self.take(b',') {
                    let limit = self.expression(false)?;
                    if limit > u32::MAX as u64 {
                        return self.fail(b"assembly padding limit exceeds range");
                    }
                    inst.max_padding = limit as u32;
                }
            }
            return Ok(true);
        }
        let width = match name {
            b".byte" => 1,
            b".short" | b".word" => 2,
            b".long" => 4,
            b".quad" => 8,
            _ => 0,
        };
        if width != 0 {
            inst.data = true;
            loop {
                let value = self.expression(false)?;
                if inst.bytes.len() + width > (1 << 20) {
                    return self.fail(b"assembly data exceeds byte limit");
                }
                for i in 0..width {
                    vector::push(&mut inst.bytes, (value >> (8 * i)) as u8)?;
                }
                if !self.take(b',') {
                    break;
                }
            }
            return Ok(true);
        }
        if !matches!(name, b".zero" | b".space" | b".skip") {
            return Ok(false);
        }
        let count = self.expression(false)?;
        if count > (1 << 20) {
            return self.fail(b"assembly data exceeds byte limit");
        }
        let fill = if self.take(b',') {
            self.expression(false)?
        } else {
            0
        };
        if fill > 255 {
            return self.fail(b"assembly data fill exceeds one byte");
        }
        inst.data = true;
        vector::assign(&mut inst.bytes, count as usize, fill as u8)?;
        Ok(true)
    }

    fn syntax(&mut self, name: &ByteString) -> Result<bool, ModuleError> {
        if !matches!(name.as_bytes(), b".intel_syntax" | b".att_syntax") {
            return Ok(false);
        }
        self.dialect_ = if name.as_bytes() == b".intel_syntax" {
            Dialect::Intel
        } else {
            Dialect::Att
        };
        self.register_prefix_ = true;
        self.space();
        if !matches!(self.current(), b'\n' | b';' | b'#') && self.pos_ != self.source_.len() {
            let mode = self.word(true)?;
            if !matches!(mode.as_bytes(), b"prefix" | b"noprefix") {
                return self.fail(b"unknown assembly register-prefix mode");
            }
            self.register_prefix_ = mode.as_bytes() == b"prefix";
        }
        self.space();
        if !matches!(self.current(), b'\n' | b';' | b'#') && self.pos_ != self.source_.len() {
            return self.fail(b"unexpected token after assembly syntax directive");
        }
        Ok(true)
    }

    fn run(&mut self) -> Result<Vec<Instruction>, ModuleError> {
        let mut result = Vec::new();
        let mut pending_prefix = 0;
        let mut pending_segment = 0;
        let mut segment_count = 0;
        while self.pos_ < self.source_.len() {
            self.space();
            if self.current() == b'#' {
                while self.pos_ < self.source_.len() && self.current() != b'\n' {
                    self.step();
                }
            }
            if matches!(self.current(), b'\n' | b';') {
                self.step();
                continue;
            }
            if self.pos_ == self.source_.len() {
                break;
            }
            if self.current() == 0 {
                return self.fail(b"NUL byte in assembly source");
            }
            let mut inst = Instruction::default();
            inst.line = self.line_;
            inst.column = self.column_;
            inst.dialect = self.dialect_;
            if let Some(state) = &self.state_ {
                inst.code_bits = state.code_bits;
                inst.code16gcc = state.code16gcc;
            }
            let definition_first = self.pos_;
            inst.mnemonic = self.word(false)?;
            self.space();
            if self.take(b':') {
                if pending_prefix != 0 || pending_segment != 0 {
                    return self.fail(b"assembly prefix cannot precede a label");
                }
                inst.label = true;
                if self.lookup_.is_some()
                    && let Some(span) = self.symbol_at(definition_first)
                {
                    if span.reference.addend != 0 {
                        return self.fail(b"module label cannot define an address addend");
                    }
                    inst.symbol_definition = span.reference.symbol;
                }
                vector::push_with(&mut result, || inst.copy())?;
                continue;
            }
            inst.mnemonic.as_mut_bytes().make_ascii_lowercase();
            if self.syntax(&inst.mnemonic)? {
                if pending_prefix != 0 || pending_segment != 0 {
                    return self.fail(b"assembly prefix cannot precede a syntax directive");
                }
                continue;
            }
            let prefix = match inst.mnemonic.as_bytes() {
                b"lock" => 0xf0,
                b"rep" | b"repe" | b"repz" => 0xf3,
                b"repne" | b"repnz" => 0xf2,
                _ => 0,
            };
            if prefix != 0 {
                if pending_prefix != 0 {
                    return self.fail(b"conflicting assembly instruction prefixes");
                }
                pending_prefix = prefix;
                continue;
            }
            let segment = if let [initial, second] = inst.mnemonic.as_bytes() {
                segment_prefix(*initial, *second)
            } else {
                0
            };
            if segment != 0 {
                if pending_segment != 0 && pending_segment != segment {
                    return self.fail(b"conflicting assembly segment prefixes");
                }
                segment_count += 1;
                if segment_count == 15 {
                    return self.fail(b"too many assembly segment prefixes");
                }
                pending_segment = segment;
                continue;
            }
            inst.prefix = pending_prefix;
            inst.segment = pending_segment;
            inst.segment_count = segment_count;
            segment_count = 0;
            pending_prefix = 0;
            pending_segment = 0;
            if self.directive(&mut inst)? {
                if inst.prefix != 0 || inst.segment != 0 {
                    return self.fail(b"assembly prefix cannot precede data or alignment");
                }
                self.space();
                if self.pos_ != self.source_.len() && !matches!(self.current(), b'\n' | b';' | b'#')
                {
                    return self.fail(b"unexpected token after assembly directive");
                }
                vector::push(&mut result, inst)?;
                continue;
            }
            let mnemonic = inst.mnemonic.as_bytes();
            let branch = mnemonic[0] == b'j'
                || matches!(mnemonic, b"call" | b"callq" | b"calll" | b"callw")
                || mnemonic.starts_with(b"loop");
            let far_branch = mnemonic.starts_with(b"lcall") || mnemonic.starts_with(b"ljmp");
            if !matches!(self.current(), b'\n' | b';' | b'#') && self.pos_ != self.source_.len() {
                loop {
                    let indirect =
                        (branch || far_branch) && self.dialect_ == Dialect::Att && self.take(b'*');
                    let mut value = if branch && !indirect {
                        self.target()?
                    } else {
                        self.operand(mnemonic)?
                    };
                    self.decorators(&mut value)?;
                    vector::push(&mut inst.operands, value)?;
                    if inst.operands.len() > 5 {
                        return self.fail(b"too many assembly instruction operands");
                    }
                    if !self.take(b',') {
                        break;
                    }
                }
            }
            self.space();
            if self.pos_ != self.source_.len() && !matches!(self.current(), b'\n' | b';' | b'#') {
                return self.fail(b"unexpected token after assembly instruction");
            }
            if self.dialect_ == Dialect::Att {
                inst.operands.reverse();
            }
            vector::push_with(&mut result, || inst.copy())?;
        }
        if pending_prefix != 0 || pending_segment != 0 {
            return self.fail(b"assembly prefix has no instruction");
        }
        self.resolve_labels(&mut result)?;
        if let Some(state) = self.state_.as_deref_mut() {
            state.dialect = self.dialect_;
            state.register_prefix = self.register_prefix_;
        }
        Ok(result)
    }
}

pub fn parse(
    source: &ByteString,
    dialect: Dialect,
    symbols: &[SymbolUse],
    labels: &[LabelUse],
    lookup: Option<&mut dyn SymbolLookup>,
    state: Option<&mut Syntax>,
) -> Result<Vec<Instruction>, ModuleError> {
    parse_with_expressions(source, dialect, symbols, labels, lookup, state, None)
}

pub fn parse_with_expressions<'a>(
    source: &ByteString,
    dialect: Dialect,
    symbols: &[SymbolUse],
    labels: &[LabelUse],
    lookup: Option<&'a mut dyn SymbolLookup>,
    state: Option<&mut Syntax>,
    expressions: Option<&'a mut dyn ExpressionSymbols>,
) -> Result<Vec<Instruction>, ModuleError> {
    Parser::new(source, dialect, symbols, labels, lookup, state, expressions).run()
}
