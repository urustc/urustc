//! Translation of dev/src/lowir/text_parser_body.cpp.
use super::lowir_builder_cpp::make_instruction;
use super::lowir_builder_h::BodyBuilder;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::*;
use super::lowir_text_lexer_h::TokenKind;
use super::lowir_text_parser_cpp::{ParseResult, message, prefix_message};
use super::lowir_text_parser_h::*;
use super::lowir_types_h::*;
use crate::compat::byte_string::ByteString;
use crate::compat::nullable_owned::NullableOwned;
use crate::compat::vector;

const kPlaced: u32 = 0xffffffff;
const kVoid: Type = Type(TypeKind::Void.0 as u64);
const kI64: Type = Type(TypeKind::I64.0 as u64);

/// During the body grammar, only metadata is read or edited through Parse's
/// Program. The original allocation stays live at the same address, lent by
/// this guard. The function's owner slot is restored on every exit.
struct TextBodyOwner<'p, 'a> {
    parse: &'p mut Parse<'a>,
    owner: NullableOwned<FunctionBody>,
    definition: usize,
}

impl Drop for TextBodyOwner<'_, '_> {
    fn drop(&mut self) {
        self.parse.program.functions[self.definition].body = std::mem::take(&mut self.owner);
    }
}

impl Parse<'_> {
    pub(super) fn local(&mut self, name: NameId) -> ParseResult<&mut LocalName> {
        if name as usize >= self.parser.locals_.len() {
            let size = if self.program.names.size() > name {
                self.program.names.size()
            } else {
                name.wrapping_add(1)
            };
            crate::compat::cpp_try!(vector::resize(
                &mut self.parser.locals_,
                size as usize,
                LocalName {
                    epoch: 0,
                    temp: kNoId,
                    slot: kNoId,
                    block: kNoId,
                },
            ));
        }
        let entry = &mut self.parser.locals_[name as usize];
        if entry.epoch != self.parser.epoch_ {
            *entry = LocalName {
                epoch: self.parser.epoch_,
                temp: kNoId,
                slot: kNoId,
                block: kNoId,
            };
        }
        Ok(entry)
    }
    pub(super) fn use_temp(
        &mut self,
        builder: &mut BodyBuilder,
        name: NameId,
    ) -> ParseResult<TempId> {
        let entry = crate::compat::cpp_try!(self.local(name));
        if entry.temp == kNoId {
            entry.temp = crate::compat::cpp_try!(builder.add_temp(name));
            // The push leaves the entry as it is.
            let temp = entry.temp;
            let line = self.token().line;
            crate::compat::cpp_try!(vector::push(&mut self.parser.temp_uses_, line));
            return Ok(temp);
        }
        Ok(entry.temp)
    }
    pub(super) fn define_temp(
        &mut self,
        builder: &mut BodyBuilder,
        name: NameId,
    ) -> ParseResult<TempId> {
        let entry = crate::compat::cpp_try!(self.local(name));
        if entry.temp == kNoId {
            entry.temp = crate::compat::cpp_try!(builder.add_temp(name));
            let temp = entry.temp;
            let line = self.token().line;
            crate::compat::cpp_try!(vector::push(&mut self.parser.temp_uses_, line));
            return Ok(temp);
        }
        // Nothing below writes the entry.
        let temp = entry.temp;
        let body = Self::body(builder);
        if temp < body.parameter_count || body.temps[temp as usize].def != kNoId {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"duplicate temporary definition",))
                    .as_bytes(),
            );
        }
        Ok(temp)
    }
    pub(super) fn use_slot(&mut self, name: NameId) -> ParseResult<SlotId> {
        let slot = crate::compat::cpp_try!(self.local(name)).slot;
        if slot == kNoId {
            return self.fail(
                message!(
                    b"undefined slot: ",
                    self.program.spelling_cstr(name).to_bytes()
                )
                .as_bytes(),
            );
        }
        Ok(slot)
    }
    pub(super) fn use_block(
        &mut self,
        builder: &mut BodyBuilder,
        name: NameId,
    ) -> ParseResult<BlockId> {
        let entry = crate::compat::cpp_try!(self.local(name));
        if entry.block == kNoId {
            entry.block = crate::compat::cpp_try!(builder.add_block(name, BlockKind::Plain));
            let block = entry.block;
            let line = self.token().line;
            crate::compat::cpp_try!(vector::push(&mut self.parser.block_uses_, line));
            return Ok(block);
        }
        Ok(entry.block)
    }
    pub(super) fn expect_block(&mut self, builder: &mut BodyBuilder) -> ParseResult<BlockId> {
        if !self.at(TokenKind::Block) {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"undefined or invalid block target",
                ))
                .as_bytes(),
            );
        }
        let name = self.token().name;
        let block = crate::compat::cpp_try!(self.use_block(builder, name));
        crate::compat::cpp_try!(self.advance());
        Ok(block)
    }
    pub(super) fn parse_body(&mut self, function: SymbolId) -> ParseResult<()> {
        let definition = self.program.symbols[function as usize].detail as usize;
        let record = &mut self.program.functions[definition];
        let signature = record.signature;
        let owner = std::mem::take(&mut record.body);
        let mut edit = TextBodyOwner {
            parse: self,
            owner,
            definition,
        };
        let TextBodyOwner { parse, owner, .. } = &mut edit;
        let body = owner.get_mut().expect("function definition body");
        let mut builder =
            crate::compat::cpp_try!(BodyBuilder::from_body(body, parse.program, signature));
        parse.parse_body_with(&mut builder, function)
    }

    fn parse_body_with(
        &mut self,
        builder: &mut BodyBuilder<'_>,
        function: SymbolId,
    ) -> ParseResult<()> {
        self.parser.epoch_ = self.parser.epoch_.wrapping_add(1);
        crate::compat::cpp_try!(vector::assign(
            &mut self.parser.temp_uses_,
            Self::body(builder).temps.len(),
            0,
        ));
        self.parser.block_uses_.clear();
        self.parser.terminated_ = false;
        crate::compat::cpp_try!(vector::push(
            &mut self.parser.body_lines_,
            BodyLines {
                function,
                source: self.parser.source_,
                first: self.parser.inst_lines_.len() as u32,
            },
        ));
        let mut temp = 0u32;
        while temp < Self::body(builder).parameter_count {
            let name = Self::body(builder).temps[temp as usize].name;
            crate::compat::cpp_try!(self.local(name)).temp = temp;
            temp = temp.wrapping_add(1);
        }
        while !crate::compat::cpp_try!(self.accept(TokenKind::RBrace)) {
            if self.at(TokenKind::End) {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(b"unexpected end of LowIR",))
                        .as_bytes(),
                );
            }
            if crate::compat::cpp_try!(self.accept_keyword(Keyword::Slot)) {
                if !Self::body(builder).layout.is_empty() {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"slot declaration after first block",
                        ))
                        .as_bytes(),
                    );
                }
                crate::compat::cpp_try!(self.parse_slot(builder));
            } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::CodeLabel)) {
                if !Self::body(builder).layout.is_empty() {
                    return self.fail(
                        ByteString::from_bytes(b"code label declaration after first block")?
                            .as_bytes(),
                    );
                }
                let name = crate::compat::cpp_try!(
                    self.expect_name(TokenKind::Global, b"code label symbol")
                );
                let symbol = crate::compat::cpp_try!(self.reference_symbol(name));
                if (&self.program.symbols)[symbol as usize].kind == SymbolKind::Unresolved {
                    let global = Global {
                        typed: true,
                        r#type: Type::scalar(TypeKind::I8),
                        init: GlobalInit::None,
                        constant: Constant {
                            kind: ValueKind::None,
                            float_kind: TypeKind::Void,
                            bits: Literal { low: 0, high: 0 },
                        },
                        address: 0,
                        addend: 0,
                        first_item: 0,
                        item_count: 0,
                    };
                    crate::compat::cpp_try!(self.program.declare_global(
                        symbol,
                        SymbolKind::GlobalDeclaration,
                        &global
                    ));
                    (&mut self.program.symbols)[symbol as usize]
                        .metadata
                        .facts
                        .binding = SBM_INTERNAL;
                }
                crate::compat::cpp_try!(self.expect(TokenKind::Equals, b"="));
                let block = crate::compat::cpp_try!(self.expect_block(builder));
                crate::compat::cpp_try!(vector::push(
                    &mut Self::body_mut(builder).code_labels,
                    CodeLabel { symbol, block }
                ));
            } else if crate::compat::cpp_try!(self.accept_keyword(Keyword::Block)) {
                crate::compat::cpp_try!(self.parse_block_label(builder));
            } else {
                if Self::body(builder).layout.is_empty() {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"instruction outside block",
                        ))
                        .as_bytes(),
                    );
                }
                if self.parser.terminated_ {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"instruction after terminator",
                        ))
                        .as_bytes(),
                    );
                }
                crate::compat::cpp_try!(self.parse_instruction(builder));
            }
        }
        crate::compat::cpp_try!(self.finish_body(builder, function));
        builder.finish();
        Ok(())
    }
    pub(super) fn parse_slot(&mut self, builder: &mut BodyBuilder) -> ParseResult<()> {
        let name = crate::compat::cpp_try!(self.expect_name(TokenKind::Slot, b"slot name"));
        crate::compat::cpp_try!(self.expect(TokenKind::Colon, b":"));
        let r#type = crate::compat::cpp_try!(self.parse_type());
        let entry = crate::compat::cpp_try!(self.local(name));
        if entry.slot != kNoId {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"duplicate slot")).as_bytes(),
            );
        }
        entry.slot = crate::compat::cpp_try!(builder.add_slot(name, r#type, SlotKind::Plain, 0,));
        Ok(())
    }
    pub(super) fn parse_block_label(&mut self, builder: &mut BodyBuilder) -> ParseResult<()> {
        let body = Self::body(builder);
        if !body.layout.is_empty() && self.lacks_end(body) {
            let block = *body.layout.last().unwrap();
            return self.fail(
                message!(
                    b"block has no terminator: ",
                    self.program
                        .spelling_cstr(body.blocks[block as usize].name)
                        .to_bytes()
                )
                .as_bytes(),
            );
        }
        let name = crate::compat::cpp_try!(self.expect_name(TokenKind::Block, b"block name"));
        let block = crate::compat::cpp_try!(self.use_block(builder, name));
        if self.parser.block_uses_[block as usize] == kPlaced {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"duplicate block")).as_bytes(),
            );
        }
        self.parser.block_uses_[block as usize] = kPlaced;
        crate::compat::cpp_try!(self.expect(TokenKind::Colon, b":"));
        crate::compat::cpp_try!(builder.place_block(block));
        builder.set_insertion_block(block);
        self.parser.terminated_ = false;
        Ok(())
    }
    pub(super) fn lacks_end(&self, body: &FunctionBody) -> bool {
        let block = &body.blocks[*body.layout.last().unwrap() as usize];
        !self.parser.terminated_
            && (block.last == kNoId || body.instructions[block.last as usize].op != Opcode::Call)
    }
    pub(super) fn finish_body(
        &self,
        builder: &mut BodyBuilder,
        function: SymbolId,
    ) -> ParseResult<()> {
        let _ = function;
        {
            let body = Self::body(builder);
            if body.layout.is_empty() {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(b"function has no blocks",))
                        .as_bytes(),
                );
            }
            if self.lacks_end(body) {
                let block = *body.layout.last().unwrap();
                return self.fail(
                    message!(
                        b"block has no terminator: ",
                        self.program
                            .spelling_cstr(body.blocks[block as usize].name)
                            .to_bytes()
                    )
                    .as_bytes(),
                );
            }
            let mut block = 0u32;
            while (block as usize) < body.blocks.len() {
                if self.parser.block_uses_[block as usize] != kPlaced {
                    return self.parser.fail_at(
                        Position {
                            source: self.parser.source_,
                            line: self.parser.block_uses_[block as usize],
                        },
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"undefined or invalid block target",
                        ))
                        .as_bytes(),
                    );
                }
                block = block.wrapping_add(1);
            }
            let mut temp = body.parameter_count;
            while (temp as usize) < body.temps.len() {
                if body.temps[temp as usize].def == kNoId {
                    return self.parser.fail_at(
                        Position {
                            source: self.parser.source_,
                            line: self.parser.temp_uses_[temp as usize],
                        },
                        message!(
                            b"undefined temporary: ",
                            self.program
                                .spelling_cstr(body.temps[temp as usize].name)
                                .to_bytes()
                        )
                        .as_bytes(),
                    );
                }
                temp = temp.wrapping_add(1);
            }
            crate::compat::cpp_try!(number_temps_as_defined(Self::body_mut(builder)));
            Ok(())
        }
    }
    pub(super) fn at_value_start(&self) -> bool {
        match self.token().kind {
            TokenKind::Temp
            | TokenKind::Slot
            | TokenKind::Global
            | TokenKind::Number
            | TokenKind::Minus => true,
            _ => self.word(self.token()).word_class == WordClass::NamedLiteral,
        }
    }
    pub(super) fn parse_value(
        &mut self,
        builder: &mut BodyBuilder,
        context: TypeKind,
    ) -> ParseResult<Value> {
        let value = match self.token().kind {
            TokenKind::Temp => {
                let name = self.token().name;
                Value::temp(crate::compat::cpp_try!(self.use_temp(builder, name)))
            }
            TokenKind::Slot => {
                let name = self.token().name;
                Value::slot(crate::compat::cpp_try!(self.use_slot(name)))
            }
            TokenKind::Global => {
                let name = self.token().name;
                Value::symbol(crate::compat::cpp_try!(self.reference_symbol(name)))
            }
            TokenKind::Block => {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(b"block label used as value",))
                        .as_bytes(),
                );
            }
            _ => {
                if !self.at_value_start() {
                    return self.fail(
                        prefix_message!(
                            b"expected value, got '",
                            self.spelling(self.token())?,
                            b"'"
                        )
                        .as_bytes(),
                    );
                }
                let constant = crate::compat::cpp_try!(self.parse_constant(context));
                return Ok(crate::compat::cpp_try!(builder.literal(
                    constant.kind,
                    constant.float_kind,
                    constant.bits,
                )));
            }
        };
        crate::compat::cpp_try!(self.advance());
        Ok(value)
    }
    pub(super) fn parse_storage(&mut self, builder: &mut BodyBuilder) -> ParseResult<Value> {
        self.parse_value(builder, TypeKind::Ptr)
    }
    pub(super) fn parse_callee(&mut self, builder: &mut BodyBuilder) -> ParseResult<Value> {
        if !self.at(TokenKind::Temp) && !self.at(TokenKind::Global) {
            return self.fail(
                prefix_message!(
                    b"expected a function, global or temporary callee, got '",
                    self.spelling(self.token())?,
                    b"'"
                )
                .as_bytes(),
            );
        }
        self.parse_value(builder, TypeKind::Void)
    }
    pub(super) fn parse_order(&mut self) -> ParseResult<MemoryOrder> {
        let order = crate::compat::cpp_try!(self.parse_small_integer(b"memory order"));
        if order < 0 || order >= kMemoryOrderCount as i64 {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"invalid memory order",))
                    .as_bytes(),
            );
        }
        Ok(MemoryOrder(order as u8))
    }
    pub(super) fn parse_instruction(&mut self, builder: &mut BodyBuilder) -> ParseResult<()> {
        let line = self.token().line;
        if self.at(TokenKind::Temp) {
            let name = self.token().name;
            crate::compat::cpp_try!(self.advance());
            crate::compat::cpp_try!(self.expect(TokenKind::Equals, b"="));
            let result = crate::compat::cpp_try!(self.define_temp(builder, name));
            crate::compat::cpp_try!(self.parse_rvalue(builder, result));
        } else {
            crate::compat::cpp_try!(self.parse_effect(builder));
        }
        crate::compat::cpp_try!(vector::push(&mut self.parser.inst_lines_, line));
        if self.at(TokenKind::Debug)
            || (self.at(TokenKind::Invalid) && self.lexer.byte(self.token().text) == b'!')
        {
            let location = crate::compat::cpp_try!(self.parse_debug_location());
            let inst = Self::body(builder).instructions.len() - 1;
            crate::compat::cpp_try!(builder.set_location(inst as InstId, location));
        }
        Ok(())
    }
    pub(super) fn parse_rvalue(
        &mut self,
        builder: &mut BodyBuilder,
        result: TempId,
    ) -> ParseResult<()> {
        let head = *self.token();
        let info = self.word(&head);
        if info.word_class != WordClass::Opcode {
            return self.fail(
                prefix_message!(b"unknown rvalue instruction: ", self.spelling(&head)?).as_bytes(),
            );
        }
        crate::compat::cpp_try!(self.advance());
        let keyword = Opcode(info.value);
        let mut inst = make_instruction(Opcode::Const, kVoid);
        let mut r#type = kVoid;
        if !crate::compat::cpp_try!(self.parse_value_instruction(
            builder,
            keyword,
            &mut inst,
            &mut r#type,
        )) && !crate::compat::cpp_try!(self.parse_memory_instruction(
            builder,
            keyword,
            &mut inst,
            &mut r#type,
        )) {
            return self.parser.fail_at(
                Position {
                    source: self.parser.source_,
                    line: head.line,
                },
                prefix_message!(b"unknown rvalue instruction: ", self.spelling(&head)?).as_bytes(),
            );
        }
        if r#type.is_void() {
            return self.parser.fail_at(
                Position {
                    source: self.parser.source_,
                    line: head.line,
                },
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"a void instruction has no result",
                ))
                .as_bytes(),
            );
        }
        let id = crate::compat::cpp_try!(builder.append(inst));
        builder.bind(result, r#type, id);
        Ok(())
    }
    pub(super) fn parse_vector(
        &mut self,
        builder: &mut BodyBuilder,
        inst: &mut Instruction,
        result: &mut Type,
    ) -> ParseResult<()> {
        let info = self.word(self.token());
        if info.word_class != WordClass::Vector {
            return self.fail(
                prefix_message!(b"unknown vector operation: ", self.spelling(self.token())?)
                    .as_bytes(),
            );
        }
        crate::compat::cpp_try!(self.advance());
        let op = VectorOp(info.value);
        let shape = shape_of(op);
        inst.op = Opcode::Vector;
        inst.sub = info.value;
        *result = vector_result_type(op);
        inst.r#type = *result;
        let v128 = TypeKind::V128;
        let next =
            |this: &mut Self, builder: &mut BodyBuilder, kind: TypeKind| -> ParseResult<Value> {
                crate::compat::cpp_try!(this.expect(TokenKind::Comma, b","));
                this.parse_value(builder, kind)
            };
        match shape {
            VectorShape::Zero => {}
            VectorShape::FromScalar => {
                inst.ops[0] =
                    crate::compat::cpp_try!(self.parse_value(builder, vector_scalar_kind(op)))
            }
            VectorShape::Unary | VectorShape::Mask | VectorShape::ToScalar => {
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, v128))
            }
            VectorShape::UnaryImmediate => {
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, v128));
                inst.ops[2] = crate::compat::cpp_try!(next(self, builder, TypeKind::I32));
            }
            VectorShape::Binary | VectorShape::Test => {
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, v128));
                inst.ops[1] = crate::compat::cpp_try!(next(self, builder, v128));
            }
            VectorShape::BinaryImmediate => {
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, v128));
                inst.ops[1] = crate::compat::cpp_try!(next(self, builder, v128));
                inst.ops[2] = crate::compat::cpp_try!(next(self, builder, TypeKind::I32));
            }
            VectorShape::Blend => {
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, v128));
                inst.ops[1] = crate::compat::cpp_try!(next(self, builder, v128));
                inst.ops[2] = crate::compat::cpp_try!(next(self, builder, v128));
            }
            _ => {}
        }
        Ok(())
    }
    pub(super) fn parse_value_instruction(
        &mut self,
        builder: &mut BodyBuilder,
        keyword: Opcode,
        inst: &mut Instruction,
        result: &mut Type,
    ) -> ParseResult<bool> {
        match keyword {
            Opcode::Const => {
                inst.op = Opcode::Const;
                *result = crate::compat::cpp_try!(self.parse_type());
                inst.r#type = *result;
                if !self.at_value_start()
                    || self.at(TokenKind::Temp)
                    || self.at(TokenKind::Slot)
                    || self.at(TokenKind::Global)
                {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(b"expected literal",))
                            .as_bytes(),
                    );
                }
                inst.ops[0] =
                    crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
            }
            Opcode::Copy => {
                inst.op = Opcode::Copy;
                if crate::compat::cpp_try!(self.accept_word(WordClass::Fact, IF_NONNULL.0 as u32)) {
                    inst.flags |= IF_NONNULL.0;
                }
                *result = crate::compat::cpp_try!(self.parse_type());
                inst.r#type = *result;
                inst.ops[0] =
                    crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
            }
            Opcode::Phi => {
                crate::compat::cpp_try!(self.parse_phi(builder, inst));
                *result = inst.r#type;
            }
            Opcode::Unary
            | Opcode::Binary
            | Opcode::FenvBinary
            | Opcode::Compare
            | Opcode::FenvCompare
            | Opcode::FenvCompareSignal => {
                let info = self.word(self.token());
                let compare = is_compare(keyword);
                let expected = if keyword == Opcode::Unary {
                    WordClass::Unary
                } else if compare {
                    WordClass::Compare
                } else {
                    WordClass::Binary
                };
                if info.word_class != expected {
                    return self.fail(
                        prefix_message!(b"unknown LowIR operation: ", self.spelling(self.token())?)
                            .as_bytes(),
                    );
                }
                crate::compat::cpp_try!(self.advance());
                inst.op = keyword;
                inst.sub = info.value;
                if keyword == Opcode::Binary {
                    if crate::compat::cpp_try!(
                        self.accept_word(WordClass::Fact, IF_NO_WRAP.0 as u32)
                    ) {
                        inst.flags |= IF_NO_WRAP.0;
                    }
                    if crate::compat::cpp_try!(self.accept_word(WordClass::Fact, IF_EXACT.0 as u32))
                    {
                        inst.flags |= IF_EXACT.0;
                    }
                }
                inst.r#type = crate::compat::cpp_try!(self.parse_type());
                inst.ops[0] =
                    crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
                if keyword != Opcode::Unary {
                    crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                    inst.ops[1] =
                        crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
                }
                *result = if compare { kI64 } else { inst.r#type };
            }
            Opcode::Select => {
                inst.op = Opcode::Select;
                *result = crate::compat::cpp_try!(self.parse_type());
                inst.r#type = *result;
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::I64));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.ops[1] =
                    crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.ops[2] =
                    crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
            }
            Opcode::FusedMultiplyAdd => {
                inst.op = keyword;
                *result = crate::compat::cpp_try!(self.parse_type());
                inst.r#type = *result;
                inst.ops[0] =
                    crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.ops[1] =
                    crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.ops[2] =
                    crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
            }
            Opcode::Vector => {
                crate::compat::cpp_try!(self.parse_vector(builder, inst, result));
            }
            Opcode::Convert | Opcode::FenvConvert => {
                let info = self.word(self.token());
                if info.word_class != WordClass::Convert {
                    return self.fail(
                        prefix_message!(b"unknown LowIR operation: ", self.spelling(self.token())?)
                            .as_bytes(),
                    );
                }
                crate::compat::cpp_try!(self.advance());
                inst.op = keyword;
                inst.sub = info.value;
                if keyword == Opcode::Convert
                    && crate::compat::cpp_try!(self.accept_word(WordClass::Fact, IF_EXACT.0 as u32))
                {
                    inst.flags |= IF_EXACT.0;
                }
                *result = crate::compat::cpp_try!(self.parse_type());
                inst.r#type = *result;
                let source = crate::compat::cpp_try!(self.parse_type());
                set_convert_source_type(inst, source);
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, source.kind()));
            }
            Opcode::Call => {
                crate::compat::cpp_try!(self.parse_call(builder, inst));
                *result = inst.r#type;
            }
            Opcode::Exception | Opcode::ExceptionSelector => {
                inst.op = if keyword == Opcode::Exception {
                    Opcode::Exception
                } else {
                    Opcode::ExceptionSelector
                };
                inst.r#type = crate::compat::cpp_try!(self.parse_type());
                *result = if keyword == Opcode::Exception {
                    inst.r#type
                } else {
                    kI64
                };
            }
            Opcode::ReadMxcsr => {
                inst.op = keyword;
                *result = Type::scalar(TypeKind::U32);
                inst.r#type = *result;
            }
            Opcode::MemorySize | Opcode::MemoryGrow => {
                inst.op = keyword;
                *result = self.program.wasm_page_type();
                inst.r#type = *result;
                if keyword == Opcode::MemoryGrow {
                    inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, result.kind()));
                }
            }
            Opcode::StackSave | Opcode::FrameAddress => {
                inst.op = keyword;
                *result = self.program.pointer_type();
                inst.r#type = *result;
            }
            Opcode::StackAlloc => {
                inst.op = Opcode::StackAlloc;
                *result = self.program.pointer_type();
                inst.r#type = *result;
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Void));
            }
            Opcode::VaArg => {
                inst.op = Opcode::VaArg;
                *result = crate::compat::cpp_try!(self.parse_type());
                inst.r#type = *result;
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Void));
                if crate::compat::cpp_try!(self.accept(TokenKind::LBracket)) {
                    let id = Self::body(builder).instructions.len() as InstId;
                    loop {
                        let shape = self.at_word(spelling_MetadataKey(MetadataKey::Shape));
                        if !shape && !self.at_word(spelling_MetadataKey(MetadataKey::Classes)) {
                            return self.fail(
                                ByteString::from_bytes(b"invalid va_arg metadata")?.as_bytes(),
                            );
                        }
                        crate::compat::cpp_try!(self.advance());
                        crate::compat::cpp_try!(self.expect(TokenKind::Equals, b"="));
                        if shape {
                            let mut value = AggregateShape::default();
                            if !self.at(TokenKind::Word)
                                || !aggregate_shape_from_spelling(
                                    self.lexer.text(self.token()),
                                    self.token().length as usize,
                                    &mut value,
                                )
                            {
                                return self.fail(
                                    ByteString::from_bytes(b"invalid va_arg aggregate shape")?
                                        .as_bytes(),
                                );
                            }
                            crate::compat::cpp_try!(self.advance());
                            crate::compat::cpp_try!(vector::push(
                                &mut Self::body_mut(builder).argument_facts,
                                ArgumentFacts::with_shape(id, 0, 0, value)
                            ));
                        } else {
                            let classes = crate::compat::cpp_try!(self.parse_object_classes(None));
                            crate::compat::cpp_try!(vector::push(
                                &mut Self::body_mut(builder).argument_facts,
                                ArgumentFacts::new(id, 0, classes, TypeKind::Void)
                            ));
                        }
                        if !crate::compat::cpp_try!(self.accept(TokenKind::Comma)) {
                            break;
                        }
                    }
                    crate::compat::cpp_try!(self.expect(TokenKind::RBracket, b"]"));
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
    pub(super) fn parse_memory_instruction(
        &mut self,
        builder: &mut BodyBuilder,
        keyword: Opcode,
        inst: &mut Instruction,
        result: &mut Type,
    ) -> ParseResult<bool> {
        match keyword {
            Opcode::Addr => {
                inst.op = Opcode::Addr;
                *result = self.program.pointer_type();
                inst.r#type = *result;
                if !self.at(TokenKind::Slot) && !self.at(TokenKind::Global) {
                    return self.fail(
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            if self.at(TokenKind::Block) {
                                b"block label used as value"
                            } else {
                                b"expected a slot, global or function to address"
                            },
                        ))
                        .as_bytes(),
                    );
                }
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Void));
            }
            Opcode::Load => {
                inst.op = Opcode::Load;
                if crate::compat::cpp_try!(self.accept_word(WordClass::Fact, IF_VOLATILE.0 as u32))
                {
                    inst.flags |= IF_VOLATILE.0;
                }
                if crate::compat::cpp_try!(self.accept_word(WordClass::Fact, IF_TYPED.0 as u32)) {
                    inst.flags |= IF_TYPED.0;
                }
                *result = crate::compat::cpp_try!(self.parse_type());
                inst.r#type = *result;
                inst.ops[0] = crate::compat::cpp_try!(self.parse_storage(builder));
            }
            Opcode::AtomicLoad => {
                inst.op = Opcode::AtomicLoad;
                *result = crate::compat::cpp_try!(self.parse_type());
                inst.r#type = *result;
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Ptr));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.order = crate::compat::cpp_try!(self.parse_order());
            }
            Opcode::Index => {
                inst.op = Opcode::Index;
                inst.set_index_bounds(
                    if crate::compat::cpp_try!(
                        self.accept_word(WordClass::IndexBounds, IndexBounds::InBounds.0 as u32)
                    ) {
                        IndexBounds::InBounds
                    } else {
                        IndexBounds::None
                    },
                );
                inst.r#type = crate::compat::cpp_try!(self.parse_type());
                *result = self.program.pointer_type();
                if self.at(TokenKind::LBracket) {
                    crate::compat::cpp_try!(self.parse_index_metadata(inst));
                }
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Ptr));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.ops[1] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Void));
            }
            Opcode::AtomicAddFetch | Opcode::AtomicExchange => {
                inst.op = if keyword == Opcode::AtomicAddFetch {
                    Opcode::AtomicAddFetch
                } else {
                    Opcode::AtomicExchange
                };
                *result = crate::compat::cpp_try!(self.parse_type());
                inst.r#type = *result;
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Ptr));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.ops[1] =
                    crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.order = crate::compat::cpp_try!(self.parse_order());
            }
            Opcode::AtomicCompareExchange => {
                inst.op = Opcode::AtomicCompareExchange;
                inst.r#type = crate::compat::cpp_try!(self.parse_type());
                *result = kI64;
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Ptr));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.ops[1] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Ptr));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.ops[2] =
                    crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.order = crate::compat::cpp_try!(self.parse_order());
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.sub = crate::compat::cpp_try!(self.parse_order()).0;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
    pub(super) fn parse_effect(&mut self, builder: &mut BodyBuilder) -> ParseResult<()> {
        let head = *self.token();
        let info = self.word(&head);
        if info.word_class != WordClass::Opcode {
            return self
                .fail(prefix_message!(b"unknown instruction: ", self.spelling(&head)?).as_bytes());
        }
        crate::compat::cpp_try!(self.advance());
        let keyword = Opcode(info.value);
        let mut inst = make_instruction(Opcode::Store, kVoid);
        match keyword {
            Opcode::Asm => {
                crate::compat::cpp_try!(self.parse_assembly_call(builder, &mut inst));
            }
            Opcode::Store => {
                if crate::compat::cpp_try!(self.accept_word(WordClass::Fact, IF_VOLATILE.0 as u32))
                {
                    inst.flags |= IF_VOLATILE.0;
                }
                if crate::compat::cpp_try!(self.accept_word(WordClass::Fact, IF_TYPED.0 as u32)) {
                    inst.flags |= IF_TYPED.0;
                }
                inst.r#type = crate::compat::cpp_try!(self.parse_type());
                inst.ops[0] =
                    crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.ops[1] = crate::compat::cpp_try!(self.parse_storage(builder));
            }
            Opcode::AtomicStore => {
                inst.op = Opcode::AtomicStore;
                inst.r#type = crate::compat::cpp_try!(self.parse_type());
                inst.ops[0] =
                    crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.ops[1] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Ptr));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.order = crate::compat::cpp_try!(self.parse_order());
            }
            Opcode::AtomicThreadFence | Opcode::AtomicSignalFence => {
                inst.op = if keyword == Opcode::AtomicThreadFence {
                    Opcode::AtomicThreadFence
                } else {
                    Opcode::AtomicSignalFence
                };
                inst.order = crate::compat::cpp_try!(self.parse_order());
            }
            Opcode::WriteMxcsr => {
                inst.op = keyword;
                inst.r#type = Type::scalar(TypeKind::U32);
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::U32));
            }
            Opcode::StackRestore | Opcode::VaStart => {
                inst.op = keyword;
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Ptr));
            }
            Opcode::Call => {
                crate::compat::cpp_try!(self.parse_call(builder, &mut inst));
                if !inst.r#type.is_void() {
                    return self.parser.fail_at(
                        Position {
                            source: self.parser.source_,
                            line: head.line,
                        },
                        crate::compat::cpp_try!(ByteString::from_bytes(
                            b"a call without a result must be void",
                        ))
                        .as_bytes(),
                    );
                }
            }
            Opcode::CopyObject | Opcode::ZeroInit => {
                inst.op = if keyword == Opcode::CopyObject {
                    Opcode::CopyObject
                } else {
                    Opcode::ZeroInit
                };
                let mut bytes = 0;
                let mut align_log2 = 0;
                crate::compat::cpp_try!(self.parse_span(&mut bytes, &mut align_log2));
                inst.immediate = bytes as i64;
                inst.sub = align_log2 as u8;
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Ptr));
                if keyword == Opcode::CopyObject {
                    crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                    inst.ops[1] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Ptr));
                }
            }
            Opcode::EhTry
            | Opcode::EhCleanup
            | Opcode::EhCatch
            | Opcode::EhFilter
            | Opcode::EhCatchAll
            | Opcode::EhEnd => {
                crate::compat::cpp_try!(self.parse_eh_instruction(builder, keyword, &mut inst))
            }
            _ => {
                if !crate::compat::cpp_try!(
                    self.parse_control_instruction(builder, keyword, &mut inst)
                ) {
                    return self.parser.fail_at(
                        Position {
                            source: self.parser.source_,
                            line: head.line,
                        },
                        prefix_message!(b"unknown instruction: ", self.spelling(&head)?).as_bytes(),
                    );
                }
                self.parser.terminated_ = true;
            }
        }
        crate::compat::cpp_try!(builder.append(inst));
        Ok(())
    }
    pub(super) fn parse_control_instruction(
        &mut self,
        builder: &mut BodyBuilder,
        keyword: Opcode,
        inst: &mut Instruction,
    ) -> ParseResult<bool> {
        match keyword {
            Opcode::Throw => {
                inst.op = Opcode::Throw;
                inst.r#type = crate::compat::cpp_try!(self.parse_type());
                inst.ops[0] =
                    crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
            }
            Opcode::Resume => inst.op = Opcode::Resume,
            Opcode::Unreachable => inst.op = Opcode::Unreachable,
            Opcode::Jump => {
                inst.op = Opcode::Jump;
                inst.ops[0] = Value::block(crate::compat::cpp_try!(self.expect_block(builder)));
            }
            Opcode::Branch => {
                inst.op = Opcode::Branch;
                for prediction in [BranchPrediction::Likely, BranchPrediction::Unlikely] {
                    if self.at_word(spelling_BranchPrediction(prediction)) {
                        inst.sub = prediction.0;
                        crate::compat::cpp_try!(self.advance());
                        break;
                    }
                }
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::I64));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.ops[1] = Value::block(crate::compat::cpp_try!(self.expect_block(builder)));
                crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
                inst.ops[2] = Value::block(crate::compat::cpp_try!(self.expect_block(builder)));
            }
            Opcode::Switch => {
                crate::compat::cpp_try!(self.parse_switch(builder, inst))
            }
            Opcode::IndirectJump => {
                inst.op = Opcode::IndirectJump;
                inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Ptr));
                let mut targets = Vec::new();
                while crate::compat::cpp_try!(self.accept(TokenKind::Comma)) {
                    let value = Value::block(crate::compat::cpp_try!(self.expect_block(builder)));
                    crate::compat::cpp_try!(vector::push(&mut targets, value));
                }
                let first = builder.add_operands(&targets);
                inst.extra_first = crate::compat::cpp_try!(first);
                inst.extra_count = targets.len() as u32;
            }
            Opcode::Return => {
                inst.op = Opcode::Return;
                inst.r#type = crate::compat::cpp_try!(self.parse_type());
                if !inst.r#type.is_void() {
                    inst.ops[0] =
                        crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
    pub(super) fn parse_eh_instruction(
        &mut self,
        builder: &mut BodyBuilder,
        keyword: Opcode,
        inst: &mut Instruction,
    ) -> ParseResult<()> {
        match keyword {
            Opcode::EhTry => {
                inst.op = Opcode::EhTry;
                inst.ops[0] = Value::block(crate::compat::cpp_try!(self.expect_block(builder)));
            }
            Opcode::EhCleanup => {
                inst.op = Opcode::EhCleanup;
                if self.at(TokenKind::Block) {
                    inst.ops[0] = Value::block(crate::compat::cpp_try!(self.expect_block(builder)));
                }
            }
            Opcode::EhCatch => {
                inst.op = Opcode::EhCatch;
                let name = crate::compat::cpp_try!(
                    self.expect_name(TokenKind::Global, b"catch type symbol")
                );
                inst.ops[0] = Value::symbol(crate::compat::cpp_try!(self.reference_symbol(name)));
                if crate::compat::cpp_try!(self.accept(TokenKind::Comma)) {
                    inst.immediate =
                        crate::compat::cpp_try!(self.parse_small_integer(b"catch selector"));
                    inst.flags |= IF_SELECTOR.0;
                }
            }
            Opcode::EhFilter => {
                inst.op = Opcode::EhFilter;
                self.parser.operand_scratch_.clear();
                let mut selector = self.at(TokenKind::Number)
                    || self.at(TokenKind::Minus)
                    || crate::compat::cpp_try!(self.accept(TokenKind::Comma));
                while !selector && self.at(TokenKind::Global) {
                    let name = self.token().name;
                    let value = Value::symbol(crate::compat::cpp_try!(self.reference_symbol(name)));
                    crate::compat::cpp_try!(
                        vector::push(&mut self.parser.operand_scratch_, value,)
                    );
                    crate::compat::cpp_try!(self.advance());
                    if !crate::compat::cpp_try!(self.accept(TokenKind::Comma)) {
                        break;
                    }
                    selector = !self.at(TokenKind::Global);
                }
                if selector {
                    inst.immediate =
                        crate::compat::cpp_try!(self.parse_small_integer(b"filter selector"));
                    inst.flags |= IF_SELECTOR.0;
                }
                inst.extra_count = self.parser.operand_scratch_.len() as u32;
                let first = builder.add_operands(&self.parser.operand_scratch_);
                inst.extra_first = crate::compat::cpp_try!(first);
            }
            Opcode::EhCatchAll => {
                inst.op = Opcode::EhCatchAll;
                if crate::compat::cpp_try!(self.accept(TokenKind::Comma)) {
                    inst.immediate =
                        crate::compat::cpp_try!(self.parse_small_integer(b"catch-all selector"));
                    inst.flags |= IF_SELECTOR.0;
                }
            }
            _ => inst.op = Opcode::EhEnd,
        }
        Ok(())
    }
    pub(super) fn parse_call(
        &mut self,
        builder: &mut BodyBuilder,
        inst: &mut Instruction,
    ) -> ParseResult<()> {
        inst.op = Opcode::Call;
        if crate::compat::cpp_try!(self.accept_keyword(Keyword::Tail)) {
            inst.sub = kTailCall;
        }
        inst.r#type = crate::compat::cpp_try!(self.parse_type());
        inst.ops[0] = crate::compat::cpp_try!(self.parse_callee(builder));
        crate::compat::cpp_try!(self.expect(TokenKind::LParen, b"("));
        self.parser.operand_scratch_.clear();
        let mut has_literal = false;
        if !self.at(TokenKind::RParen) {
            loop {
                let argument = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Void));
                crate::compat::cpp_try!(vector::push(&mut self.parser.operand_scratch_, argument,));
                has_literal = has_literal || argument.is_literal();
                if !crate::compat::cpp_try!(self.accept(TokenKind::Comma)) {
                    break;
                }
            }
        }
        crate::compat::cpp_try!(self.expect(TokenKind::RParen, b")"));
        inst.extra_count = self.parser.operand_scratch_.len() as u32;
        let first = builder.add_operands(&self.parser.operand_scratch_);
        inst.extra_first = crate::compat::cpp_try!(first);
        if has_literal {
            // C++ records &builder.body(); the body is the one parse_body
            // opened last, which its body_lines_ entry names by symbol.
            let function = self.parser.body_lines_[self.parser.body_lines_.len() - 1].function;
            let id = Self::body(builder).instructions.len() as InstId;
            crate::compat::cpp_try!(vector::push(
                &mut self.parser.calls_with_literals_,
                (function, id),
            ));
        }
        if crate::compat::cpp_try!(self.accept(TokenKind::LBracket)) {
            let id = Self::body(builder).instructions.len() as InstId;
            loop {
                if self.at_word(spelling_MetadataKey(MetadataKey::Elision))
                    && (inst.flags & IF_COPY_ELISION.0) == 0
                {
                    crate::compat::cpp_try!(self.advance());
                    crate::compat::cpp_try!(self.expect(TokenKind::Equals, b"="));
                    if !self.at_word(elision_copy_spelling()) {
                        return self.fail(
                            crate::compat::cpp_try!(ByteString::from_bytes(
                                b"invalid call metadata",
                            ))
                            .as_bytes(),
                        );
                    }
                    crate::compat::cpp_try!(self.advance());
                    inst.flags |= IF_COPY_ELISION.0;
                } else {
                    let argument_type =
                        self.at_word(spelling_MetadataKey(MetadataKey::ArgumentType));
                    let argument_shape =
                        self.at_word(spelling_MetadataKey(MetadataKey::ArgumentShape));
                    if !argument_type
                        && !argument_shape
                        && !self.at_word(spelling_MetadataKey(MetadataKey::Classes))
                    {
                        return self
                            .fail(ByteString::from_bytes(b"invalid call metadata")?.as_bytes());
                    }
                    crate::compat::cpp_try!(self.advance());
                    crate::compat::cpp_try!(self.expect(TokenKind::Equals, b"="));
                    if !self.at(TokenKind::Number) {
                        return self.fail(
                            crate::compat::cpp_try!(ByteString::from_bytes(
                                b"expected argument index",
                            ))
                            .as_bytes(),
                        );
                    }
                    let argument =
                        crate::compat::cpp_try!(self.parse_natural(self.lexer.text(self.token())));
                    crate::compat::cpp_try!(self.advance());
                    crate::compat::cpp_try!(self.expect(TokenKind::Colon, b":"));
                    if argument >= inst.extra_count as u64 {
                        return self.fail(
                            crate::compat::cpp_try!(ByteString::from_bytes(
                                b"classes metadata names no argument",
                            ))
                            .as_bytes(),
                        );
                    }
                    if argument_shape {
                        let mut shape = AggregateShape::default();
                        if !self.at(TokenKind::Word)
                            || !aggregate_shape_from_spelling(
                                self.lexer.text(self.token()),
                                self.token().length as usize,
                                &mut shape,
                            )
                        {
                            return self.fail(
                                ByteString::from_bytes(b"invalid argument aggregate shape")?
                                    .as_bytes(),
                            );
                        }
                        crate::compat::cpp_try!(self.advance());
                        crate::compat::cpp_try!(vector::push(
                            &mut Self::body_mut(builder).argument_facts,
                            ArgumentFacts::with_shape(id, argument as u32, 0, shape)
                        ));
                    } else if argument_type {
                        let r#type = crate::compat::cpp_try!(self.parse_type());
                        if r#type.is_void() || r#type.is_object() {
                            return self.fail(
                                ByteString::from_bytes(
                                    b"argument_type requires a scalar value type",
                                )?
                                .as_bytes(),
                            );
                        }
                        crate::compat::cpp_try!(vector::push(
                            &mut Self::body_mut(builder).argument_facts,
                            ArgumentFacts::new(id, argument as u32, 0, r#type.kind())
                        ));
                    } else {
                        let classes = crate::compat::cpp_try!(self.parse_object_classes(None));
                        crate::compat::cpp_try!(vector::push(
                            &mut Self::body_mut(builder).argument_facts,
                            ArgumentFacts::new(id, argument as u32, classes, TypeKind::Void)
                        ));
                    }
                }
                if !crate::compat::cpp_try!(self.accept(TokenKind::Comma)) {
                    break;
                }
            }
            crate::compat::cpp_try!(self.expect(TokenKind::RBracket, b"]"));
        }
        if crate::compat::cpp_try!(self.accept_keyword(Keyword::As)) {
            inst.immediate =
                crate::compat::cpp_try!(self.parse_signature(MetadataContext::CallSignature, None))
                    as i64;
            inst.flags |= IF_SIGNATURE.0;
        }
        Ok(())
    }
    pub(super) fn parse_phi(
        &mut self,
        builder: &mut BodyBuilder,
        inst: &mut Instruction,
    ) -> ParseResult<()> {
        inst.op = Opcode::Phi;
        inst.r#type = crate::compat::cpp_try!(self.parse_type());
        crate::compat::cpp_try!(self.expect(TokenKind::LBracket, b"["));
        if !self.at(TokenKind::Block) {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"phi requires predecessor/value pairs",
                ))
                .as_bytes(),
            );
        }
        self.parser.operand_scratch_.clear();
        loop {
            let block = crate::compat::cpp_try!(self.expect_block(builder));
            crate::compat::cpp_try!(self.expect(TokenKind::Colon, b":"));
            crate::compat::cpp_try!(vector::push(
                &mut self.parser.operand_scratch_,
                Value::block(block),
            ));
            let value = crate::compat::cpp_try!(self.parse_value(builder, inst.r#type.kind()));
            crate::compat::cpp_try!(vector::push(&mut self.parser.operand_scratch_, value));
            if !crate::compat::cpp_try!(self.accept(TokenKind::Comma)) {
                break;
            }
        }
        crate::compat::cpp_try!(self.expect(TokenKind::RBracket, b"]"));
        inst.extra_count = self.parser.operand_scratch_.len() as u32;
        let first = builder.add_operands(&self.parser.operand_scratch_);
        inst.extra_first = crate::compat::cpp_try!(first);
        Ok(())
    }
    pub(super) fn parse_switch(
        &mut self,
        builder: &mut BodyBuilder,
        inst: &mut Instruction,
    ) -> ParseResult<()> {
        inst.op = Opcode::Switch;
        inst.ops[0] = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Void));
        crate::compat::cpp_try!(self.expect(TokenKind::Comma, b","));
        inst.ops[1] = Value::block(crate::compat::cpp_try!(self.expect_block(builder)));
        self.parser.operand_scratch_.clear();
        while crate::compat::cpp_try!(self.accept(TokenKind::Comma)) {
            let value = crate::compat::cpp_try!(self.parse_value(builder, TypeKind::Void));
            crate::compat::cpp_try!(self.expect(TokenKind::Colon, b":"));
            crate::compat::cpp_try!(vector::push(&mut self.parser.operand_scratch_, value));
            let block = crate::compat::cpp_try!(self.expect_block(builder));
            crate::compat::cpp_try!(vector::push(
                &mut self.parser.operand_scratch_,
                Value::block(block),
            ));
        }
        inst.extra_count = self.parser.operand_scratch_.len() as u32;
        let first = builder.add_operands(&self.parser.operand_scratch_);
        inst.extra_first = crate::compat::cpp_try!(first);
        Ok(())
    }
    pub(super) fn parse_index_metadata(&mut self, inst: &mut Instruction) -> ParseResult<()> {
        crate::compat::cpp_try!(self.advance());
        if !self.at(TokenKind::Word) || !self.at_word(spelling_MetadataKey(MetadataKey::Projection))
        {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"invalid index metadata",))
                    .as_bytes(),
            );
        }
        crate::compat::cpp_try!(self.advance());
        crate::compat::cpp_try!(self.expect(TokenKind::Equals, b"="));
        let mut projection = IPK_NONE;
        if !self.at(TokenKind::Word)
            || !from_spelling_IndexProjectionKind(
                self.lexer.text(self.token()),
                self.token().length as usize,
                &mut projection,
            )
        {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"invalid index projection",))
                    .as_bytes(),
            );
        }
        crate::compat::cpp_try!(self.advance());
        inst.sub = projection.0;
        if !self.at(TokenKind::RBracket) {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"invalid index metadata",))
                    .as_bytes(),
            );
        }
        crate::compat::cpp_try!(self.advance());
        Ok(())
    }
}
