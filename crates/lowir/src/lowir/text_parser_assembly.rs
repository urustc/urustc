//! Translation of dev/src/lowir/text_parser_assembly.cpp.
use super::asm_model_h as model;
use super::asm_registers_h::parse_register;
use super::lowir_assembly_h::*;
use super::lowir_builder_h::BodyBuilder;
use super::lowir_instruction_h::*;
use super::lowir_program_h::{FunctionBody, SymbolKind};
use super::lowir_text_lexer_h::TokenKind;
use super::lowir_text_parser_cpp::{ParseResult, message};
use super::lowir_text_parser_h::Parse;
use super::lowir_types_h::*;
use crate::compat::{byte_string::ByteString, owned::Owned, vector};
impl Parse<'_> {
    pub(super) fn assembly_number(
        &mut self,
        limit: u32,
        what: &[u8],
        absent: bool,
    ) -> ParseResult<u32> {
        if absent && crate::compat::cpp_try!(self.accept(TokenKind::Minus)) {
            if !self.at(TokenKind::Number)
                || self.token().length != 1
                || self.lexer.text(self.token())[0] != b'1'
            {
                return self.fail(
                    ByteString::from_bytes(b"an absent assembly index must be -1")?.as_bytes(),
                );
            }
            crate::compat::cpp_try!(self.advance());
            return Ok(kNoId);
        }
        if !self.at(TokenKind::Number) {
            return self.fail(message!(b"expected ", what).as_bytes());
        }
        let value = crate::compat::cpp_try!(self.parse_natural(self.lexer.text(self.token())));
        if value > limit as u64 {
            return self.fail(message!(what, b" is out of range").as_bytes());
        }
        crate::compat::cpp_try!(self.advance());
        Ok(value as u32)
    }
    pub(super) fn parse_assembly_register(&mut self) -> ParseResult<AssemblyRegister> {
        let mut reg = AssemblyRegister::default();
        if !self.at(TokenKind::Word)
            || !parse_register(
                self.lexer.text(self.token()),
                self.token().length as usize,
                &mut reg,
            )
        {
            return self
                .fail(ByteString::from_bytes(b"expected architectural register name")?.as_bytes());
        }
        let x87_stack_name = reg.bank == model::RegisterBank::X87 && self.token().length == 2;
        crate::compat::cpp_try!(self.advance());
        if x87_stack_name && crate::compat::cpp_try!(self.accept(TokenKind::LParen)) {
            reg.number =
                crate::compat::cpp_try!(self.assembly_number(7, b"x87 register index", false))
                    as u8;
            crate::compat::cpp_try!(self.expect(TokenKind::RParen, b")"));
        }
        if crate::compat::cpp_try!(self.accept(TokenKind::Colon)) {
            reg.bits = crate::compat::cpp_try!(self.assembly_number(
                u16::MAX as u32,
                b"assembly register width",
                false
            )) as u16;
            if crate::compat::cpp_try!(self.accept(TokenKind::Colon)) {
                reg.offset = crate::compat::cpp_try!(self.assembly_number(
                    u8::MAX as u32,
                    b"assembly register offset",
                    false
                )) as u8;
            }
        }
        Ok(reg)
    }
    pub(super) fn parse_assembly_alternative(&mut self) -> ParseResult<()> {
        let defaults = AssemblyAlternative::default();
        let mut alt = AssemblyAlternative {
            locations: crate::compat::cpp_try!(self.assembly_number(
                31,
                b"assembly locations",
                false
            )) as u8,
            early_write: crate::compat::cpp_try!(self.assembly_number(
                1,
                b"assembly early-write flag",
                false
            )) != 0,
            matching: crate::compat::cpp_try!(self.assembly_number(
                kNoId - 1,
                b"assembly matching operand",
                true
            )),
            first_group: self.module().groups.len() as u32,
            first_immediate: self.module().immediates.len() as u32,
            ..defaults
        };
        crate::compat::cpp_try!(self.expect(TokenKind::LBrace, b"{"));
        while !crate::compat::cpp_try!(self.accept(TokenKind::RBrace)) {
            if self.at_word(c"group") {
                crate::compat::cpp_try!(self.advance());
                let defaults = AssemblyRegisterGroup::default();
                let mut group = AssemblyRegisterGroup {
                    first_register: self.module().registers.len() as u32,
                    ..defaults
                };
                crate::compat::cpp_try!(self.expect(TokenKind::LParen, b"("));
                loop {
                    let reg = crate::compat::cpp_try!(self.parse_assembly_register());
                    crate::compat::cpp_try!(vector::push(&mut self.module_mut().registers, reg));
                    if group.register_count == u16::MAX {
                        return self.fail(
                            ByteString::from_bytes(b"too many registers in assembly group")?
                                .as_bytes(),
                        );
                    }
                    group.register_count += 1;
                    if !crate::compat::cpp_try!(self.accept(TokenKind::Comma)) {
                        break;
                    }
                }
                crate::compat::cpp_try!(self.expect(TokenKind::RParen, b")"));
                if alt.group_count == u16::MAX {
                    return self.fail(
                        ByteString::from_bytes(b"too many assembly register groups")?.as_bytes(),
                    );
                }
                alt.group_count += 1;
                crate::compat::cpp_try!(vector::push(&mut self.module_mut().groups, group));
            } else if self.at_word(c"range") {
                crate::compat::cpp_try!(self.advance());
                let defaults = AssemblyImmediate::default();
                let mut immediate = AssemblyImmediate {
                    kind: model::ImmediateKind(crate::compat::cpp_try!(self.assembly_number(
                        u32::from(model::ImmediateKind::ArmLogical64.0),
                        b"assembly immediate kind",
                        false
                    )) as u8),
                    is_signed: crate::compat::cpp_try!(self.assembly_number(
                        1,
                        b"assembly immediate signed flag",
                        false
                    )) != 0,
                    ..defaults
                };
                let mut bits = || -> ParseResult<u64> {
                    if !self.at(TokenKind::Number) {
                        return self.fail(
                            ByteString::from_bytes(b"expected unsigned assembly bits")?.as_bytes(),
                        );
                    }
                    let value =
                        crate::compat::cpp_try!(self.parse_natural(self.lexer.text(self.token())));
                    crate::compat::cpp_try!(self.advance());
                    Ok(value)
                };
                immediate.low.low = crate::compat::cpp_try!(bits());
                immediate.low.high = crate::compat::cpp_try!(bits());
                immediate.high.low = crate::compat::cpp_try!(bits());
                immediate.high.high = crate::compat::cpp_try!(bits());
                if alt.immediate_count == u16::MAX {
                    return self.fail(
                        ByteString::from_bytes(b"too many assembly immediate ranges")?.as_bytes(),
                    );
                }
                alt.immediate_count += 1;
                crate::compat::cpp_try!(vector::push(&mut self.module_mut().immediates, immediate));
            } else {
                return self
                    .fail(ByteString::from_bytes(b"expected assembly group or range")?.as_bytes());
            }
        }
        crate::compat::cpp_try!(vector::push(&mut self.module_mut().alternatives, alt));
        Ok(())
    }
    pub(super) fn parse_assembly_operand(&mut self) -> ParseResult<()> {
        let defaults = AssemblyOperand::default();
        let mut operand = AssemblyOperand {
            r#type: crate::compat::cpp_try!(self.parse_type()),
            ..defaults
        };
        operand.base_.input = crate::compat::cpp_try!(self.assembly_number(
            kNoId - 1,
            b"assembly input argument",
            true
        ));
        operand.base_.output = crate::compat::cpp_try!(self.assembly_number(
            kNoId - 1,
            b"assembly output argument",
            true
        ));
        operand.base_.flags =
            crate::compat::cpp_try!(self.assembly_number(127, b"assembly operand flags", false))
                as u8;
        operand.base_.input_storage =
            crate::compat::cpp_try!(self.assembly_number(1, b"assembly storage flag", false)) != 0;
        operand.base_.condition =
            crate::compat::cpp_try!(self.assembly_number(15, b"assembly flag condition", false))
                as u8;
        operand.base_.first_alternative = self.module().alternatives.len() as u32;
        crate::compat::cpp_try!(self.expect(TokenKind::LBrace, b"{"));
        while !crate::compat::cpp_try!(self.accept(TokenKind::RBrace)) {
            if !self.at_word(c"alternative") {
                return self
                    .fail(ByteString::from_bytes(b"expected assembly alternative")?.as_bytes());
            }
            crate::compat::cpp_try!(self.advance());
            if operand.base_.alternative_count == u16::MAX {
                return self
                    .fail(ByteString::from_bytes(b"too many assembly alternatives")?.as_bytes());
            }
            operand.base_.alternative_count += 1;
            crate::compat::cpp_try!(self.parse_assembly_alternative());
        }
        crate::compat::cpp_try!(vector::push(&mut self.module_mut().operands, operand));
        Ok(())
    }
    pub(super) fn parse_assembly(&mut self) -> ParseResult<()> {
        if self.program.assembly.is_null() {
            self.program.assembly.reset(Some(Owned::try_new_with(|| {
                Ok::<_, crate::compat::BadAlloc>(AssemblyModule::default())
            })?));
        }
        let defaults = AssemblyTemplate::default();
        let mut definition = AssemblyTemplate {
            name: crate::compat::cpp_try!(
                self.expect_name(TokenKind::Global, b"assembly template name")
            ),
            ..defaults
        };
        if definition.name as usize >= self.parser.assemblies_.len() {
            crate::compat::cpp_try!(vector::resize(
                &mut self.parser.assemblies_,
                definition.name.wrapping_add(1) as usize,
                kNoId
            ));
        }
        if self.parser.assemblies_[definition.name as usize] != kNoId {
            return self.fail(ByteString::from_bytes(b"duplicate assembly template")?.as_bytes());
        }
        if !self.at(TokenKind::Word)
            || !model::from_spelling_Dialect(
                self.lexer.text(self.token()),
                &mut definition.base_.dialect,
            )
        {
            return self.fail(
                ByteString::from_bytes(b"expected intel or att assembly dialect")?.as_bytes(),
            );
        }
        crate::compat::cpp_try!(self.advance());
        if !self.at(TokenKind::Word)
            || !model::from_spelling_Memory(
                self.lexer.text(self.token()),
                &mut definition.base_.memory,
            )
        {
            return self
                .fail(ByteString::from_bytes(b"expected assembly memory effect")?.as_bytes());
        }
        crate::compat::cpp_try!(self.advance());
        definition.base_.properties =
            crate::compat::cpp_try!(self.assembly_number(127, b"assembly properties", false))
                as u16;
        definition.base_.state_read =
            crate::compat::cpp_try!(self.assembly_number(63, b"assembly state reads", false));
        definition.base_.state_write =
            crate::compat::cpp_try!(self.assembly_number(63, b"assembly state writes", false));
        definition.base_.argument_count = crate::compat::cpp_try!(self.assembly_number(
            kNoId - 1,
            b"assembly argument count",
            false
        ));
        if self.at_word(c"environment") {
            crate::compat::cpp_try!(self.advance());
            definition.base_.environment = crate::compat::cpp_try!(self.assembly_number(
                kNoId - 1,
                b"assembly environment",
                false
            ));
        }
        definition.base_.first_operand = self.module().operands.len() as u32;
        definition.base_.first_piece = self.module().pieces.len() as u32;
        definition.base_.first_clobber = self.module().clobbers.len() as u32;
        crate::compat::cpp_try!(self.expect(TokenKind::LBrace, b"{"));
        while !crate::compat::cpp_try!(self.accept(TokenKind::RBrace)) {
            if self.at_word(c"operand") {
                crate::compat::cpp_try!(self.advance());
                crate::compat::cpp_try!(self.parse_assembly_operand());
                definition.base_.operand_count = definition.base_.operand_count.wrapping_add(1);
            } else if self.at_word(c"clobber") {
                crate::compat::cpp_try!(self.advance());
                let reg = crate::compat::cpp_try!(self.parse_assembly_register());
                crate::compat::cpp_try!(vector::push(&mut self.module_mut().clobbers, reg));
                definition.base_.clobber_count = definition.base_.clobber_count.wrapping_add(1);
            } else {
                let mut piece = AssemblyPiece::default();
                if self.at_word(c"text") {
                    crate::compat::cpp_try!(self.advance());
                    if !self.at(TokenKind::String) {
                        return self.fail(
                            ByteString::from_bytes(b"expected quoted assembly text")?.as_bytes(),
                        );
                    }
                    let name = self.token().name;
                    let module = self.program.assembly.get_mut().unwrap();
                    piece.first = module.text.len() as u32;
                    piece.count = self.program.names.length(name);
                    // spelling(name) has length(name) bytes.
                    crate::compat::cpp_try!(
                        module.text.append(self.program.names.spelling_bytes(name))
                    );
                    crate::compat::cpp_try!(self.advance());
                } else if self.at_word(c"use") {
                    crate::compat::cpp_try!(self.advance());
                    piece.kind = model::PieceKind::Operand;
                    piece.operand = crate::compat::cpp_try!(self.assembly_number(
                        kNoId - 1,
                        b"assembly template operand",
                        false
                    ));
                    piece.format = model::Format(crate::compat::cpp_try!(self.assembly_number(
                        u32::from(model::Format::Address.0),
                        b"assembly operand format",
                        false
                    )) as u8);
                    piece.bits = crate::compat::cpp_try!(self.assembly_number(
                        u16::MAX as u32,
                        b"assembly operand width",
                        false
                    )) as u16;
                    piece.offset = crate::compat::cpp_try!(self.assembly_number(
                        u8::MAX as u32,
                        b"assembly operand offset",
                        false
                    )) as u8;
                } else if self.at_word(c"unique") {
                    crate::compat::cpp_try!(self.advance());
                    piece.kind = model::PieceKind::Unique;
                } else {
                    return self.fail(
                        ByteString::from_bytes(
                            b"expected assembly operand, clobber or template piece",
                        )?
                        .as_bytes(),
                    );
                }
                crate::compat::cpp_try!(vector::push(&mut self.module_mut().pieces, piece));
                definition.base_.piece_count = definition.base_.piece_count.wrapping_add(1);
            }
        }
        if self.at(TokenKind::Debug) {
            definition.location = crate::compat::cpp_try!(self.parse_debug_location());
        }
        self.parser.assemblies_[definition.name as usize] = self.module().templates.len() as u32;
        crate::compat::cpp_try!(vector::push(&mut self.module_mut().templates, definition));
        Ok(())
    }
    pub(super) fn parse_assembly_call(
        &mut self,
        builder: &mut BodyBuilder,
        inst: &mut Instruction,
    ) -> ParseResult<()> {
        let name =
            crate::compat::cpp_try!(self.expect_name(TokenKind::Global, b"assembly template name"));
        if self.program.assembly.is_null()
            || name as usize >= self.parser.assemblies_.len()
            || self.parser.assemblies_[name as usize] == kNoId
        {
            return self.fail(
                ByteString::from_bytes(b"assembly template must be defined before its invocation")?
                    .as_bytes(),
            );
        }
        inst.op = Opcode::Asm;
        inst.immediate = self.parser.assemblies_[name as usize] as i64;
        let definition = self.module().templates[inst.immediate as usize];
        if definition.base_.argument_count as u64 > definition.base_.operand_count as u64 * 2 {
            return self.fail(
                ByteString::from_bytes(b"too many assembly arguments for its operands")?.as_bytes(),
            );
        }
        let mut types = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut types,
            definition.base_.argument_count as usize,
            Type::scalar(TypeKind::Void)
        ));
        for i in 0..definition.base_.operand_count {
            let operand =
                self.module().operands[definition.base_.first_operand.wrapping_add(i) as usize];
            if (operand.base_.input != kNoId && operand.base_.input as usize >= types.len())
                || (operand.base_.output != kNoId && operand.base_.output as usize >= types.len())
            {
                return self.fail(
                    ByteString::from_bytes(b"assembly argument index is out of range")?.as_bytes(),
                );
            }
            if operand.base_.input != kNoId {
                types[operand.base_.input as usize] = if operand.base_.input_storage {
                    self.program.pointer_type()
                } else {
                    operand.r#type
                };
            }
            if operand.base_.output != kNoId {
                types[operand.base_.output as usize] = self.program.pointer_type();
            }
        }
        crate::compat::cpp_try!(self.expect(TokenKind::LParen, b"("));
        let mut values = Vec::new();
        for i in 0..definition.base_.argument_count {
            if i != 0 {
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
            }
            let value =
                crate::compat::cpp_try!(self.parse_value(builder, types[i as usize].kind()));
            crate::compat::cpp_try!(vector::push(&mut values, value));
        }
        crate::compat::cpp_try!(self.expect(TokenKind::RParen, b")"));
        inst.extra_count = values.len() as u32;
        let first = builder.add_operands(&values);
        inst.extra_first = crate::compat::cpp_try!(first);
        Ok(())
    }
    pub(super) fn parse_assembly_global(&mut self) -> ParseResult<()> {
        let name = crate::compat::cpp_try!(
            self.expect_name(TokenKind::Global, b"module assembly template")
        );
        if self.program.assembly.is_null()
            || name as usize >= self.parser.assemblies_.len()
            || self.parser.assemblies_[name as usize] == kNoId
        {
            return self.fail(
                ByteString::from_bytes(
                    b"assembly template must be defined before a module invocation",
                )?
                .as_bytes(),
            );
        }
        let mut item = AssemblyGlobal::default();
        item.definition = self.parser.assemblies_[name as usize];
        let definition = self.module().templates[item.definition as usize];
        if definition.base_.argument_count as u64 > definition.base_.operand_count as u64 * 2 {
            return self.fail(
                ByteString::from_bytes(b"module assembly argument count exceeds its operands")?
                    .as_bytes(),
            );
        }
        let mut types = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut types,
            definition.base_.argument_count as usize,
            TypeKind::Void
        ));
        for i in 0..definition.base_.operand_count {
            let operand =
                self.module().operands[definition.base_.first_operand.wrapping_add(i) as usize];
            if (operand.base_.input as usize) < types.len() {
                types[operand.base_.input as usize] = operand.r#type.kind();
            }
        }
        crate::compat::cpp_try!(self.expect(TokenKind::LParen, b"("));
        for i in 0..definition.base_.argument_count {
            if i != 0 {
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
            }
            if self.at(TokenKind::Global) {
                let value = Value::symbol(crate::compat::cpp_try!(
                    self.reference_symbol(self.token().name)
                ));
                crate::compat::cpp_try!(vector::push(&mut item.arguments, value));
                crate::compat::cpp_try!(self.advance());
            } else {
                let constant = crate::compat::cpp_try!(self.parse_constant(types[i as usize]));
                let mut value = Value::make(constant.kind, item.literals.len() as u32);
                value.float_kind = constant.float_kind;
                crate::compat::cpp_try!(vector::push(&mut item.literals, constant.bits));
                crate::compat::cpp_try!(vector::push(&mut item.arguments, value));
            }
        }
        crate::compat::cpp_try!(self.expect(TokenKind::RParen, b")"));
        crate::compat::cpp_try!(vector::push(&mut self.module_mut().globals, item));
        Ok(())
    }
    pub(super) fn parse_assembly_function(&mut self) -> ParseResult<()> {
        let name =
            crate::compat::cpp_try!(self.expect_name(TokenKind::Global, b"assembly function name"));
        let symbol = self.program.find_symbol(name);
        if symbol == kNoId
            || (&self.program.symbols)[symbol as usize].kind != SymbolKind::FunctionDeclaration
            || !find_assembly_function(self.program, symbol).is_null()
        {
            return self.fail(
                ByteString::from_bytes(
                    b"assembly function requires a prior, undefined function declaration",
                )?
                .as_bytes(),
            );
        }
        let mut unwind = model::FunctionUnwind::None;
        if self.at_word(model::spelling_FunctionUnwind(
            model::FunctionUnwind::Initial,
        )) {
            crate::compat::cpp_try!(self.advance());
            unwind = model::FunctionUnwind::Initial;
        }
        let detail = (&self.program.symbols)[symbol as usize].detail;
        (&mut self.program.functions)[detail as usize]
            .body
            .reset(Some(Owned::try_new_with(|| {
                Ok::<_, crate::compat::BadAlloc>(FunctionBody::default())
            })?));
        crate::compat::cpp_try!(self.expect(TokenKind::LBrace, b"{"));
        crate::compat::cpp_try!(self.parse_body(symbol));
        crate::compat::cpp_try!(retain_assembly_function(self.program, symbol, unwind));
        Ok(())
    }
}
