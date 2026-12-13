//! Translation of dev/src/lower/placeholder_mangling.cpp.
//! Safe key reader using `TypedKeyPrefixed` with strict provenance.
#![forbid(unsafe_code)]
use super::abi_graph_h::*;
use super::abi_mangle_h::*;
use super::ast_expressions_h::ExprKind;
use super::entity_records_h::{
    Entity, EntityKind, EnumeratorEntity, IsPlaceholder, TemplateParameterEntity, VariableEntity,
};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::placeholder_words_h::*;
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::{EntryVariant, ProgramLowering, UnitLowering};
use super::semantic_types_h::{Type, TypeKind};
use super::symbol_lowering_cpp::{OperatorTerminal, SymbolFailure};
use super::template_records_h::TemplateRole;
use super::token_kind_h::TokenKind;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::typed_key::{TypedKeyPrefixed, TypedKeyWord};
use crate::compat::vector;
use std::ptr;

type PlaceholderKey<'u> = TypedKeyPrefixed<'u, Type, Entity, Identifier>;
type PlaceholderWord<'u> = TypedKeyWord<'u, Type, Entity, Identifier>;

fn Code(first: u8, second: u8) -> u16 {
    abi_pack_operation_code(first as i8, second as i8)
}
fn TerminalCode(kind: AbiTerminalKind) -> u16 {
    let code = abi_terminal_code(kind);
    let bytes = code.to_bytes();
    if bytes.len() == 2 {
        return Code(bytes[0], bytes[1]);
    }
    0
}
fn BinaryCode(op: TokenKind) -> u16 {
    if op == TokenKind::OP_DOTSTAR {
        return Code(b'd', b's');
    }
    let kind = OperatorTerminal(op, false);
    if kind == ABI_TERMINAL_NONE {
        0
    } else {
        TerminalCode(abi_terminal_for_operands(kind, 2))
    }
}

#[derive(Clone, Copy)]
struct NameStart<'u> {
    tag: u64,
    word: PlaceholderWord<'u>,
    self_member: bool,
}

struct PlaceholderReader<'p, 'a, 'u> {
    lowering_: &'p UnitLowering<'p, 'a, 'u>,
    placeholder_: &'u TemplateParameterEntity,
    key_: PlaceholderKey<'u>,
    at_: usize,
    end_: usize,
    failed_: bool,
}

impl<'p, 'a, 'u> PlaceholderReader<'p, 'a, 'u> {
    fn new(
        lowering: &'p UnitLowering<'p, 'a, 'u>,
        placeholder: &'u TemplateParameterEntity,
        key: PlaceholderKey<'u>,
    ) -> Self {
        Self {
            lowering_: lowering,
            placeholder_: placeholder,
            key_: key,
            at_: kPlaceholderKeyPrefix as usize,
            end_: key.len(),
            failed_: false,
        }
    }

    fn operand(&mut self) -> Result<AbiNode, SymbolFailure> {
        let node = crate::compat::cpp_try!(self.expression(0));
        Ok(if self.failed_ || self.at_ != self.end_ {
            ABI_NONE
        } else {
            node
        })
    }

    fn next_word(&mut self) -> PlaceholderWord<'u> {
        if self.at_ == self.end_ {
            self.failed_ = true;
            return TypedKeyWord::Word(kWordAbsent);
        }
        let word = self.key_.at(self.at_);
        self.at_ += 1;
        word
    }

    fn next(&mut self) -> u64 {
        self.next_word().bits()
    }

    fn peek_tag(&self) -> u64 {
        if self.at_ == self.end_ {
            kWordAbsent
        } else {
            WordTag(self.key_.word_bits(self.at_))
        }
    }

    fn fail(&mut self) -> AbiNode {
        self.failed_ = true;
        ABI_NONE
    }

    fn string(&mut self, identifier: &'u Identifier) -> Result<AbiNode, SymbolFailure> {
        Ok(crate::compat::cpp_try!(
            self.lowering_
                .abi_graph_
                .string(identifier.spelling_bytes())
        ))
    }

    fn r#type(&mut self, ty: Option<&'u Type>) -> Result<AbiNode, SymbolFailure> {
        let Some(ty) = ty else {
            return Ok(self.fail());
        };
        let placeholder = if ty.unqualified_type().kind == TypeKind::TemplateParameter {
            ty.unqualified_type()
                .entity
                .get_as::<TemplateParameterEntity>()
        } else {
            None
        };
        if let Some(placeholder) = placeholder
            && !placeholder.expression.is_null()
            && let Some(key) = placeholder.key.get()
            && key.len() > kPlaceholderKeyPrefix as usize
            && (key.word_bits(0) & 1) == 0
        {
            return Ok(self.fail());
        }
        self.lowering_.abi_type(ty)
    }

    fn expression_type(&mut self, word: PlaceholderWord<'u>) -> Result<AbiNode, SymbolFailure> {
        let Some(written) = word.as_p0() else {
            return Ok(self.fail());
        };
        let mut result = if written.is_reference() {
            written.element_type().must()
        } else {
            written
        };
        if !written.is_reference() && result.cv != 0 && Self::FixedScalar(result.unqualified_type())
        {
            result = result.unqualified_type();
        }
        self.r#type(Some(result))
    }

    fn FixedScalar(ty: &Type) -> bool {
        match ty.kind {
            TypeKind::Fundamental | TypeKind::Enum => true,
            TypeKind::Pointer => {
                let mut pointee = ty.pointee().must().unqualified_type();
                while let Some(next) = pointee.pointee() {
                    pointee = next.unqualified_type();
                }
                pointee.kind == TypeKind::Fundamental
                    || pointee.kind == TypeKind::Enum
                    || pointee
                        .class_entity()
                        .is_some_and(|entity| entity.templ.is_null())
            }
            _ => false,
        }
    }

    fn arguments(&mut self, build: bool) -> Result<u32, SymbolFailure> {
        if self.peek_tag() != kWordArguments {
            return Ok(0);
        }
        let count = WordValue(self.next()) as u32;
        let mut i = 0;
        while i < count && !self.failed_ {
            let word = self.next_word();
            if build {
                let ty = crate::compat::cpp_try!(self.r#type(word.as_p0()));
                crate::compat::cpp_try!(self.lowering_.abi_scratch_.push(ty));
            }
            i += 1;
        }
        Ok(count)
    }

    fn dependent_arguments(&self, mut at: usize) -> bool {
        if at == self.end_ || WordTag(self.key_.word_bits(at)) != kWordArguments {
            return false;
        }
        let count = WordValue(self.key_.word_bits(at));
        at += 1;
        let mut i = 0;
        while i < count && at != self.end_ {
            if let Some(argument) = self.key_.at(at).as_p0()
                && self.lowering_.analyzer().dependent(argument)
            {
                return true;
            }
            i += 1;
            at += 1;
        }
        false
    }

    fn type_query(
        &mut self,
        code: u16,
        word: PlaceholderWord<'u>,
        size: bool,
    ) -> Result<AbiNode, SymbolFailure> {
        let operand = word.as_p0();
        if let Some(operand) = operand
            && !self.lowering_.analyzer().dependent(operand)
            && Self::Sized(operand)
        {
            let value = if size {
                crate::compat::cpp_try!(self.lowering_.size_of(operand, 0))
            } else {
                crate::compat::cpp_try!(self.lowering_.alignment_of(operand, 0))
            };
            let ty = crate::compat::cpp_try!(
                self.lowering_
                    .abi_graph_
                    .builtin(ABI_BUILTIN_TYPE_UNSIGNED_LONG)
            );
            return Ok(crate::compat::cpp_try!(self.lowering_.abi_graph_.literal(
                ty,
                value as i64,
                false,
            )));
        }
        let ty = crate::compat::cpp_try!(self.r#type(operand));
        Ok(crate::compat::cpp_try!(
            self.lowering_
                .abi_graph_
                .with_graph_mut(|g| g.type_operation(code, ty))
        ))
    }

    fn Sized(mut ty: &Type) -> bool {
        while ty.kind == TypeKind::Array && ty.bound != 0 {
            ty = ty.array_element().must();
        }
        let ty = ty.unqualified_type();
        match ty.kind {
            TypeKind::Fundamental => ty.fundamental != FundamentalType::Void,
            TypeKind::Pointer
            | TypeKind::MemberPointer
            | TypeKind::Enum
            | TypeKind::LValueReference
            | TypeKind::RValueReference => true,
            TypeKind::Class => ty.class_entity().must().complete.get(),
            _ => false,
        }
    }

    fn constant(&mut self) -> Result<AbiNode, SymbolFailure> {
        let ty = self.next_word().as_p0();
        let bits = self.next();
        if self.failed_ {
            return Ok(self.fail());
        }
        let Some(ty) = ty else {
            return Ok(self.fail());
        };
        self.lowering_.abi_literal(ty, bits)
    }

    fn literal(&mut self, head: u64) -> Result<AbiNode, SymbolFailure> {
        let spelling = WordValue(head).wrapping_add(7) / 8;
        if spelling.wrapping_add(2) > (self.end_ - self.at_) as u64 {
            return Ok(self.fail());
        }
        self.at_ += spelling as usize;
        let ty = self.next_word().as_p0();
        let bits = self.next();
        let Some(ty) = ty else {
            return Ok(self.fail());
        };
        if ty.kind != TypeKind::Fundamental {
            return Ok(self.fail());
        }
        let node = crate::compat::cpp_try!(self.lowering_.abi_type(ty));
        if ty.fundamental == FundamentalType::Float || ty.fundamental == FundamentalType::Double {
            return Ok(crate::compat::cpp_try!(
                self.lowering_.abi_graph_.floating_literal(node, bits)
            ));
        }
        Ok(crate::compat::cpp_try!(self.lowering_.abi_graph_.literal(
            node,
            bits as i64,
            false,
        )))
    }

    fn entity(&mut self, entity: GraphRef<'u, Entity>) -> Result<AbiNode, SymbolFailure> {
        match entity.kind() {
            EntityKind::TemplateParameter => {
                let parameter = entity.downcast::<TemplateParameterEntity>().must().get();
                if !parameter.expression.is_null() {
                    return if !ptr::eq(parameter, self.placeholder_) {
                        self.lowering_.placeholder_expression(parameter)
                    } else {
                        Ok(self.fail())
                    };
                }
                if let Some(qualifier) = parameter.qualifier.get() {
                    let name =
                        crate::compat::cpp_try!(self.string(parameter.base.name.borrow().must()));
                    let prefix =
                        crate::compat::cpp_try!(self.lowering_.unresolved_prefix(qualifier));
                    return Ok(crate::compat::cpp_try!(
                        self.lowering_
                            .abi_graph_
                            .with_graph_mut(|g| g.scoped_member(prefix, name, false, &[]))
                    ));
                }
                if parameter.non_type.get() {
                    let level = self.lowering_.own_level(parameter);
                    Ok(crate::compat::cpp_try!(
                        self.lowering_.abi_graph_.template_param(
                            parameter.index.get() as u32,
                            false,
                            level,
                            0,
                        )
                    ))
                } else {
                    Ok(self.fail())
                }
            }
            EntityKind::Variable => {
                let variable = entity.downcast::<VariableEntity>().must().get();
                if !variable.member.get() {
                    let name = crate::compat::cpp_try!(self.lowering_.variable_name(variable));
                    return Ok(crate::compat::cpp_try!(
                        self.lowering_.abi_graph_.entity_reference(name)
                    ));
                }
                if self.placeholder_.this_type.is_null() {
                    return Ok(self.fail());
                }
                let self_member = crate::compat::cpp_try!(
                    self.lowering_
                        .abi_graph_
                        .with_graph_mut(AbiGraph::this_param)
                );
                let object = crate::compat::cpp_try!(self.lowering_.abi_graph_.operation(
                    Code(b'd', b'e'),
                    std::slice::from_ref(&self_member),
                    false,
                ));
                let name = crate::compat::cpp_try!(self.string(variable.base.name.borrow().must()));
                Ok(crate::compat::cpp_try!(
                    self.lowering_
                        .abi_graph_
                        .with_graph_mut(|g| g.member_access(Code(b'd', b't'), object, name, &[]))
                ))
            }
            EntityKind::Enumerator => {
                let enumerator = entity.downcast::<EnumeratorEntity>().must().get();
                if !enumerator.argument.is_null() {
                    return Ok(self.fail());
                }
                let ty = if let Some(enumeration) = enumerator.enumeration.get() {
                    enumeration.base.r#type.get().must()
                } else {
                    enumerator.value.type_ref().must()
                };
                self.lowering_.abi_literal(ty, enumerator.value.get().bits)
            }
            _ => Ok(self.fail()),
        }
    }

    fn name(
        &mut self,
        call_arguments: i32,
        named_type: Option<&mut AbiNode>,
    ) -> Result<AbiNode, SymbolFailure> {
        let header = self.next();
        if WordTag(header) != kWordName {
            return Ok(self.fail());
        }
        let count = (WordValue(header) >> 1) as u32;
        let global = (WordValue(header) & 1) != 0;
        if count == 0 {
            return Ok(self.fail());
        }
        let mut first = self.next_word();
        let self_member = !global && WordTag(first.bits()) == kWordThis;
        if self_member {
            self.next_word();
            first = self.next_word();
        }
        let first_bits = first.bits();
        let tag = WordTag(first_bits);
        let start = if global || (first_bits & 7) == 0 {
            NameStart {
                tag: 0,
                word: first,
                self_member,
            }
        } else if tag == kWordName {
            NameStart {
                tag: kWordName,
                word: first,
                self_member,
            }
        } else if tag == kWordParameter {
            self.next_word();
            NameStart {
                tag,
                word: first,
                self_member,
            }
        } else if tag == kWordFreeName
            || tag == kWordEntity
            || tag == kWordType
            || tag == kWordFunction
        {
            NameStart {
                tag,
                word: self.next_word(),
                self_member,
            }
        } else {
            return Ok(self.fail());
        };
        if count == 1 && !global {
            return self.unqualified(&start, call_arguments, named_type);
        }
        let base = self.lowering_.abi_scratch_.len();
        let qualifier_at = self.at_;
        let mut last_arguments = crate::compat::cpp_try!(self.arguments(count == 1));
        let mut last = start.word;
        let mut i = 1;
        while i < count && !self.failed_ {
            last = self.next_word();
            last_arguments = crate::compat::cpp_try!(self.arguments(i + 1 == count));
            i += 1;
        }
        let resolution = self.next();
        let mut node = ABI_NONE;
        let last_ident = last.as_p2();
        if self.failed_ || last_ident.is_none() {
            node = self.fail();
        } else if WordTag(resolution) == kWordType {
            let qualifier_type = self.next_word().as_p0();
            let resume = self.at_;
            self.at_ = qualifier_at;
            let prefix =
                crate::compat::cpp_try!(self.qualifier(&start, global, count - 1, qualifier_type,));
            self.at_ = resume;
            if !self.failed_ {
                let name = crate::compat::cpp_try!(self.string(last_ident.must()));
                node = crate::compat::cpp_try!(self.lowering_.abi_scratch_.with_range(
                    base..base + last_arguments as usize,
                    |args| {
                        self.lowering_
                            .abi_graph_
                            .with_graph_mut(|g| g.scoped_member(prefix, name, false, args))
                    },
                ));
            }
        } else if WordTag(resolution) == kWordFunction {
            let function = if WordValue(resolution) == 1 {
                self.next_word().as_p1()
            } else {
                None
            };
            let parameter = start.tag == kWordEntity
                && start
                    .word
                    .as_p1()
                    .is_some_and(|e| e.kind() == EntityKind::TemplateParameter);
            let mut prefix = ABI_NONE;
            if let Some(function) = function
                && !start.self_member
                && !parameter
            {
                if !self.failed_ {
                    let encoding = crate::compat::cpp_try!(self.lowering_.function_encoding(
                        function.downcast::<FunctionEntity>().must().get(),
                        EntryVariant::Complete,
                    ));
                    node = crate::compat::cpp_try!(
                        self.lowering_.abi_graph_.entity_reference(encoding)
                    );
                }
            } else {
                if count == 1 && global {
                    prefix = crate::compat::cpp_try!(self.lowering_.abi_graph_.unresolved_prefix(
                        ABI_NONE,
                        &[],
                        true
                    ));
                } else if !start.self_member && !parameter {
                    let resume = self.at_;
                    self.at_ = qualifier_at;
                    prefix =
                        crate::compat::cpp_try!(self.qualifier(&start, global, count - 1, None));
                    self.at_ = resume;
                }
                let member = crate::compat::cpp_try!(self.string(last_ident.must()));
                if !self.failed_ {
                    node = crate::compat::cpp_try!(self.lowering_.abi_scratch_.with_range(
                        base..base + last_arguments as usize,
                        |args| {
                            if prefix == ABI_NONE {
                                self.lowering_.abi_graph_.unresolved_name(member, args)
                            } else {
                                self.lowering_.abi_graph_.with_graph_mut(|g| {
                                    g.scoped_member(prefix, member, false, args)
                                })
                            }
                        },
                    ));
                }
            }
        } else if WordTag(resolution) == kWordEntity {
            let Some(denoted) = self.next_word().as_p1() else {
                self.lowering_.abi_scratch_.truncate(base);
                return Ok(self.fail());
            };
            if denoted.kind() == EntityKind::Class
                || denoted.kind() == EntityKind::Enum
                || denoted.kind() == EntityKind::Typedef
            {
                if let Some(named_type) = named_type {
                    *named_type = crate::compat::cpp_try!(
                        self.lowering_.abi_type(denoted.get().r#type.get().must())
                    );
                } else {
                    node = self.fail();
                }
            } else {
                node = if last_arguments == 0 {
                    crate::compat::cpp_try!(self.entity(denoted))
                } else {
                    self.fail()
                };
            }
        } else {
            node = self.fail();
        }
        self.lowering_.abi_scratch_.truncate(base);
        Ok(node)
    }

    fn qualifier(
        &mut self,
        start: &NameStart<'u>,
        global: bool,
        levels: u32,
        qualifier_type: Option<&'u Type>,
    ) -> Result<AbiNode, SymbolFailure> {
        if levels == 0 {
            return Ok(self.fail());
        }
        if start.self_member {
            let Some(qualifier_type) = qualifier_type else {
                return Ok(self.fail());
            };
            return self.lowering_.unresolved_prefix(qualifier_type);
        }
        let first = if start.tag == kWordEntity {
            start.word.as_p1()
        } else {
            None
        };
        let parameter =
            !global && first.is_some_and(|first| first.kind() == EntityKind::TemplateParameter);
        if parameter && levels == 1 {
            let ty = crate::compat::cpp_try!(self.r#type(qualifier_type));
            return Ok(crate::compat::cpp_try!(
                self.lowering_.abi_graph_.unresolved_prefix(ty, &[], false)
            ));
        }
        let base = self.lowering_.abi_scratch_.len();
        let mut unresolved = ABI_NONE;
        if parameter {
            let first = first.must();
            let mut given = Vec::new();
            let count = if self.peek_tag() == kWordArguments {
                WordValue(self.next()) as u32
            } else {
                0
            };
            let mut i = 0;
            while i < count && !self.failed_ {
                let arg = self.next_word().as_p0();
                crate::compat::cpp_try!(vector::push(&mut given, arg));
                if arg.is_none() {
                    return Ok(self.fail());
                }
                i += 1;
            }
            if self.failed_ {
                return Ok(ABI_NONE);
            }
            unresolved = if count == 0 {
                crate::compat::cpp_try!(self.lowering_.abi_type(first.get().r#type.get().must()))
            } else {
                crate::compat::cpp_try!(
                    self.lowering_
                        .name_template_id(first.get().r#type.get().must(), &given)
                )
            };
        } else if !global && start.tag == kWordType {
            crate::compat::cpp_try!(self.arguments(false));
            let Some(bound) = start.word.as_p0() else {
                return Ok(self.fail());
            };
            unresolved = crate::compat::cpp_try!(self.lowering_.qualifier_levels(bound));
        } else if global {
            let Some(ident) = start.word.as_p2() else {
                return Ok(self.fail());
            };
            crate::compat::cpp_try!(self.level(ident));
        } else if let Some(first) = first
            && let Some(ident) = first.get().name.borrow()
            && first.kind() != EntityKind::Function
            && first.kind() != EntityKind::Variable
        {
            crate::compat::cpp_try!(self.level(ident));
        } else {
            return Ok(self.fail());
        }
        let mut i = 1;
        while i < levels && !self.failed_ {
            let Some(ident) = self.next_word().as_p2() else {
                return Ok(self.fail());
            };
            crate::compat::cpp_try!(self.level(ident));
            i += 1;
        }
        let node = if self.failed_ {
            ABI_NONE
        } else {
            crate::compat::cpp_try!(self.lowering_.abi_scratch_.with_range(base.., |slice| {
                self.lowering_
                    .abi_graph_
                    .unresolved_prefix(unresolved, slice, global)
            }))
        };
        self.lowering_.abi_scratch_.truncate(base);
        Ok(node)
    }

    fn level(&mut self, identifier: &'u Identifier) -> Result<(), SymbolFailure> {
        let base = self.lowering_.abi_scratch_.len();
        let count = crate::compat::cpp_try!(self.arguments(true));
        let name = crate::compat::cpp_try!(self.string(identifier));
        let node = crate::compat::cpp_try!(
            self.lowering_
                .abi_scratch_
                .with_range(base..base + count as usize, |args| self
                    .lowering_
                    .abi_graph_
                    .unresolved_name(name, args),)
        );
        self.lowering_.abi_scratch_.truncate(base);
        crate::compat::cpp_try!(self.lowering_.abi_scratch_.push(node));
        Ok(())
    }

    fn functions(
        &mut self,
        identifier: &'u Identifier,
        base: usize,
        count: u32,
        self_member: bool,
    ) -> Result<AbiNode, SymbolFailure> {
        if !self_member {
            let name = crate::compat::cpp_try!(self.string(identifier));
            return Ok(crate::compat::cpp_try!(
                self.lowering_
                    .abi_scratch_
                    .with_range(base..base + count as usize, |args| self
                        .lowering_
                        .abi_graph_
                        .unresolved_name(name, args),)
            ));
        }
        let pointer = crate::compat::cpp_try!(
            self.lowering_
                .abi_graph_
                .with_graph_mut(AbiGraph::this_param)
        );
        let object = crate::compat::cpp_try!(self.lowering_.abi_graph_.operation(
            Code(b'd', b'e'),
            std::slice::from_ref(&pointer),
            false,
        ));
        let name = crate::compat::cpp_try!(self.string(identifier));
        Ok(crate::compat::cpp_try!(
            self.lowering_
                .abi_scratch_
                .with_range(base..base + count as usize, |args| {
                    self.lowering_
                        .abi_graph_
                        .with_graph_mut(|g| g.member_access(Code(b'd', b't'), object, name, args))
                },)
        ))
    }

    fn unqualified(
        &mut self,
        start: &NameStart<'u>,
        call_arguments: i32,
        named_type: Option<&mut AbiNode>,
    ) -> Result<AbiNode, SymbolFailure> {
        let base = self.lowering_.abi_scratch_.len();
        let arguments_at = self.at_;
        let count = crate::compat::cpp_try!(self.arguments(true));
        let mut node = ABI_NONE;
        match start.tag {
            0 | kWordFreeName => {
                node = if let Some(ident) = start.word.as_p2() {
                    crate::compat::cpp_try!(self.functions(ident, base, count, start.self_member))
                } else {
                    self.fail()
                };
            }
            kWordName => {
                let value = WordValue(start.word.bits());
                let kind = if call_arguments < 0 {
                    ABI_TERMINAL_NONE
                } else {
                    abi_terminal_for_operands(
                        OperatorTerminal(TokenKind((value >> 1) as u8), (value & 1) != 0),
                        call_arguments as usize,
                    )
                };
                node = if kind != ABI_TERMINAL_NONE && TerminalCode(kind) != 0 {
                    let name =
                        crate::compat::cpp_try!(self.lowering_.abi_graph_.operator_name(kind));
                    crate::compat::cpp_try!(
                        self.lowering_.abi_scratch_.with_range(
                            base..base + count as usize,
                            |args| self.lowering_.abi_graph_.unresolved_name(name, args),
                        )
                    )
                } else {
                    self.fail()
                };
            }
            kWordParameter => {
                let bits = start.word.bits();
                node = if count == 0 {
                    crate::compat::cpp_try!(self.lowering_.abi_graph_.with_graph_mut(|g| {
                        g.function_param(ParameterIndex(bits), ParameterLevel(bits))
                    }))
                } else {
                    self.fail()
                };
            }
            kWordEntity => {
                let Some(denoted) = start.word.as_p1() else {
                    self.lowering_.abi_scratch_.truncate(base);
                    return Ok(self.fail());
                };
                if denoted.kind() == EntityKind::Class
                    || denoted.kind() == EntityKind::Enum
                    || denoted.kind() == EntityKind::Typedef
                {
                    if count != 0 {
                        node = self.fail();
                    } else if let Some(named_type) = named_type {
                        *named_type = crate::compat::cpp_try!(
                            self.lowering_.abi_type(denoted.get().r#type.get().must())
                        );
                    } else {
                        node = self.fail();
                    }
                } else if denoted.kind() == EntityKind::Function {
                    node = if let Some(ident) = denoted.get().name.borrow() {
                        crate::compat::cpp_try!(self.functions(
                            ident,
                            base,
                            count,
                            start.self_member
                        ))
                    } else {
                        self.fail()
                    };
                } else if count != 0
                    && denoted.kind() == EntityKind::Variable
                    && let Some(ident) = denoted.get().name.borrow()
                    && !start.self_member
                    && self.dependent_arguments(arguments_at)
                {
                    let name = crate::compat::cpp_try!(self.string(ident));
                    node = crate::compat::cpp_try!(
                        self.lowering_.abi_scratch_.with_range(
                            base..base + count as usize,
                            |args| self.lowering_.abi_graph_.unresolved_name(name, args),
                        )
                    );
                } else {
                    node = if count == 0 {
                        crate::compat::cpp_try!(self.entity(denoted))
                    } else {
                        self.fail()
                    };
                }
            }
            kWordType => {
                if count != 0 {
                    node = self.fail();
                } else if let Some(named_type) = named_type {
                    *named_type = crate::compat::cpp_try!(self.r#type(start.word.as_p0()));
                } else {
                    node = self.fail();
                }
            }
            kWordFunction => {
                node = if let Some(function) = start.word.as_p1()
                    && !start.self_member
                {
                    let encoding = crate::compat::cpp_try!(self.lowering_.function_encoding(
                        function.downcast::<FunctionEntity>().must().get(),
                        EntryVariant::Complete,
                    ));
                    crate::compat::cpp_try!(self.lowering_.abi_graph_.entity_reference(encoding))
                } else {
                    self.fail()
                };
            }
            _ => {
                node = self.fail();
            }
        }
        self.lowering_.abi_scratch_.truncate(base);
        Ok(node)
    }

    fn member(&mut self, code: u16, object: AbiNode) -> Result<AbiNode, SymbolFailure> {
        let header = self.next();
        if WordTag(header) != kWordName || WordValue(header) != 2 {
            return Ok(self.fail());
        }
        let Some(ident) = self.next_word().as_p2() else {
            return Ok(self.fail());
        };
        let base = self.lowering_.abi_scratch_.len();
        let count = crate::compat::cpp_try!(self.arguments(true));
        let node = if self.failed_ {
            ABI_NONE
        } else {
            let name = crate::compat::cpp_try!(self.string(ident));
            crate::compat::cpp_try!(self.lowering_.abi_scratch_.with_range(
                base..base + count as usize,
                |args| {
                    self.lowering_
                        .abi_graph_
                        .with_graph_mut(|g| g.member_access(code, object, name, args))
                },
            ))
        };
        self.lowering_.abi_scratch_.truncate(base);
        Ok(node)
    }

    fn operation(
        &mut self,
        code: u16,
        count: u32,
        depth: u32,
        prefix: bool,
    ) -> Result<AbiNode, SymbolFailure> {
        let base = self.lowering_.abi_scratch_.len();
        let mut i = 0;
        while i < count && !self.failed_ {
            let operand = crate::compat::cpp_try!(self.expression(depth.wrapping_add(1)));
            crate::compat::cpp_try!(self.lowering_.abi_scratch_.push(operand));
            i += 1;
        }
        let node = if self.failed_ || code == 0 {
            self.fail()
        } else {
            crate::compat::cpp_try!(
                self.lowering_
                    .abi_scratch_
                    .with_range(base..base + count as usize, |args| self
                        .lowering_
                        .abi_graph_
                        .operation(code, args, prefix),)
            )
        };
        self.lowering_.abi_scratch_.truncate(base);
        Ok(node)
    }

    fn list(
        &mut self,
        code: u16,
        list_type: AbiNode,
        count: u32,
        depth: u32,
    ) -> Result<AbiNode, SymbolFailure> {
        let base = self.lowering_.abi_scratch_.len();
        let mut i = 0;
        while i < count && !self.failed_ {
            let element = crate::compat::cpp_try!(self.expression(depth.wrapping_add(1)));
            crate::compat::cpp_try!(self.lowering_.abi_scratch_.push(element));
            i += 1;
        }
        let node = if self.failed_ {
            ABI_NONE
        } else {
            crate::compat::cpp_try!(self.lowering_.abi_scratch_.with_range(
                base..base + count as usize,
                |args| {
                    self.lowering_
                        .abi_graph_
                        .expression_list(code, list_type, args)
                },
            ))
        };
        self.lowering_.abi_scratch_.truncate(base);
        Ok(node)
    }

    fn braced(&mut self, list_type: AbiNode, depth: u32) -> Result<AbiNode, SymbolFailure> {
        let head = self.next();
        let value = WordValue(head);
        if WordTag(head) != kWordNode || ExprKind((value & 0xff) as u8) != ExprKind::BracedInit {
            return Ok(self.fail());
        }
        self.list(
            if list_type != ABI_NONE {
                Code(b't', b'l')
            } else {
                Code(b'i', b'l')
            },
            list_type,
            (value >> 8) as u32,
            depth,
        )
    }

    fn at_node(&self, at: usize, kind: ExprKind) -> bool {
        at < self.end_
            && WordTag(self.key_.word_bits(at)) == kWordNode
            && ExprKind((WordValue(self.key_.word_bits(at)) & 0xff) as u8) == kind
    }

    fn call(&mut self, count: u32, depth: u32) -> Result<AbiNode, SymbolFailure> {
        let mut named_type = ABI_NONE;

        let parenthesized =
            self.at_node(self.at_, ExprKind::Paren) && self.at_node(self.at_ + 1, ExprKind::Id);
        if parenthesized {
            self.next();
        }
        let callee = if self.at_node(self.at_, ExprKind::Id) {
            self.next();
            crate::compat::cpp_try!(self.name(count as i32, Some(&mut named_type)))
        } else {
            crate::compat::cpp_try!(self.expression(depth.wrapping_add(1)))
        };
        if self.failed_ {
            return Ok(ABI_NONE);
        }
        if named_type != ABI_NONE {
            if count == 1 {
                let operand = crate::compat::cpp_try!(self.expression(depth.wrapping_add(1)));
                return Ok(if self.failed_ {
                    ABI_NONE
                } else {
                    crate::compat::cpp_try!(self.lowering_.abi_graph_.cast(
                        Code(b'c', b'v'),
                        named_type,
                        operand,
                    ))
                });
            }
            return self.list(Code(b'c', b'v'), named_type, count, depth);
        }
        let base = self.lowering_.abi_scratch_.len();
        crate::compat::cpp_try!(self.lowering_.abi_scratch_.push(callee));
        let mut i = 0;
        while i < count && !self.failed_ {
            let argument = crate::compat::cpp_try!(self.expression(depth.wrapping_add(1)));
            crate::compat::cpp_try!(self.lowering_.abi_scratch_.push(argument));
            i += 1;
        }
        let node = if self.failed_ {
            ABI_NONE
        } else {
            let is_unresolved =
                parenthesized && self.lowering_.abi_graph_.kind(callee) == ABI_NODE_UNRESOLVED_NAME;
            crate::compat::cpp_try!(self.lowering_.abi_scratch_.with_range(
                base..base + count.wrapping_add(1) as usize,
                |args| {
                    self.lowering_
                        .abi_graph_
                        .with_graph_mut(|g| g.call(args, is_unresolved))
                },
            ))
        };
        self.lowering_.abi_scratch_.truncate(base);
        Ok(node)
    }

    fn expression(&mut self, depth: u32) -> Result<AbiNode, SymbolFailure> {
        let head = self.next();
        if self.failed_ || depth > 64 {
            return Ok(self.fail());
        }
        if WordTag(head) == kWordLiteral {
            return self.literal(head);
        }
        if WordTag(head) == kWordConstant {
            return self.constant();
        }
        if WordTag(head) != kWordNode {
            return Ok(self.fail());
        }
        let value = WordValue(head);
        let above = value >> 8;
        let kind = ExprKind((value & 0xff) as u8);
        match kind {
            ExprKind::Id => self.name(-1, None),
            ExprKind::KeywordLiteral => match TokenKind(above as u8) {
                TokenKind::KW_TRUE | TokenKind::KW_FALSE => {
                    let ty = crate::compat::cpp_try!(
                        self.lowering_.abi_graph_.builtin(ABI_BUILTIN_TYPE_BOOL)
                    );
                    Ok(crate::compat::cpp_try!(self.lowering_.abi_graph_.literal(
                        ty,
                        i64::from(TokenKind(above as u8) == TokenKind::KW_TRUE),
                        false,
                    )))
                }
                TokenKind::KW_NULLPTR => Ok(crate::compat::cpp_try!(
                    self.lowering_
                        .abi_graph_
                        .with_graph_mut(AbiGraph::nullptr_literal)
                )),
                TokenKind::KW_THIS => {
                    self.next();
                    self.next();
                    Ok(crate::compat::cpp_try!(
                        self.lowering_
                            .abi_graph_
                            .with_graph_mut(AbiGraph::this_param)
                    ))
                }
                _ => Ok(self.fail()),
            },
            ExprKind::Paren => self.expression(depth.wrapping_add(1)),
            ExprKind::Binary | ExprKind::Assign => {
                self.operation(BinaryCode(TokenKind(above as u8)), 2, depth, false)
            }
            ExprKind::Conditional => self.operation(Code(b'q', b'u'), 3, depth, false),
            ExprKind::Unary | ExprKind::Postfix => {
                let op = TokenKind(above as u8);
                let terminal = OperatorTerminal(op, false);
                let code = if terminal == ABI_TERMINAL_NONE {
                    0
                } else {
                    TerminalCode(abi_terminal_for_operands(terminal, 1))
                };
                let step = op == TokenKind::OP_INC || op == TokenKind::OP_DEC;
                self.operation(code, 1, depth, step && kind == ExprKind::Unary)
            }
            ExprKind::Call => self.call(above as u32, depth),
            ExprKind::FunctionalCast => {
                let count = (above & 0xffff) as u32;
                let is_braced = ((above >> 16) & 1) != 0;
                let word = self.next_word();
                let cast_type = crate::compat::cpp_try!(self.r#type(word.as_p0()));
                if self.failed_ {
                    return Ok(ABI_NONE);
                }
                if is_braced {
                    return self.braced(cast_type, depth);
                }
                if count == 1 {
                    let operand = crate::compat::cpp_try!(self.expression(depth.wrapping_add(1)));
                    return Ok(if self.failed_ {
                        ABI_NONE
                    } else {
                        crate::compat::cpp_try!(self.lowering_.abi_graph_.cast(
                            Code(b'c', b'v'),
                            cast_type,
                            operand,
                        ))
                    });
                }
                self.list(Code(b'c', b'v'), cast_type, count, depth)
            }
            ExprKind::Subscript => self.operation(Code(b'i', b'x'), 2, depth, false),
            ExprKind::Member => {
                let code = if TokenKind(above as u8) == TokenKind::OP_ARROW {
                    Code(b'p', b't')
                } else {
                    Code(b'd', b't')
                };
                let object = crate::compat::cpp_try!(self.expression(depth.wrapping_add(1)));
                if self.failed_ {
                    Ok(ABI_NONE)
                } else {
                    self.member(code, object)
                }
            }
            ExprKind::Cast => {
                let code = match TokenKind(above as u8) {
                    TokenKind::KW_STATIC_CAST => Code(b's', b'c'),
                    TokenKind::KW_DYNAMIC_CAST => Code(b'd', b'c'),
                    TokenKind::KW_REINTERPET_CAST => Code(b'r', b'c'),
                    TokenKind::KW_CONST_CAST => Code(b'c', b'c'),
                    TokenKind::OP_LPAREN => Code(b'c', b'v'),
                    _ => return Ok(self.fail()),
                };
                let word = self.next_word();
                let cast_type = crate::compat::cpp_try!(self.expression_type(word));
                let operand = if self.failed_ {
                    ABI_NONE
                } else {
                    crate::compat::cpp_try!(self.expression(depth.wrapping_add(1)))
                };
                Ok(if self.failed_ {
                    ABI_NONE
                } else {
                    crate::compat::cpp_try!(
                        self.lowering_.abi_graph_.cast(code, cast_type, operand)
                    )
                })
            }
            ExprKind::Sizeof => {
                if ((above >> 16) & 1) != 0 {
                    let word = self.next_word();
                    self.type_query(Code(b's', b't'), word, true)
                } else {
                    self.operation(Code(b's', b'z'), 1, depth, false)
                }
            }
            ExprKind::TypeTrait => {
                let of_type = ((above >> 16) & 1) != 0;
                match TokenKind((above & 0xffff) as u8) {
                    TokenKind::KW_ALIGNOF => {
                        if of_type {
                            let word = self.next_word();
                            self.type_query(Code(b'a', b't'), word, false)
                        } else {
                            self.operation(Code(b'a', b'z'), 1, depth, false)
                        }
                    }
                    TokenKind::KW_TYPEID => {
                        if of_type {
                            let word = self.next_word();
                            let ty = crate::compat::cpp_try!(self.r#type(word.as_p0()));
                            Ok(crate::compat::cpp_try!(
                                self.lowering_
                                    .abi_graph_
                                    .with_graph_mut(|g| g.type_operation(Code(b't', b'i'), ty))
                            ))
                        } else {
                            self.operation(Code(b't', b'e'), 1, depth, false)
                        }
                    }
                    TokenKind::KW_NOEXCEPT => {
                        if of_type {
                            Ok(self.fail())
                        } else {
                            self.operation(Code(b'n', b'x'), 1, depth, false)
                        }
                    }
                    _ => Ok(self.fail()),
                }
            }
            ExprKind::SizeofPack => {
                if (above & 2) != 0 {
                    let Some(captured) = self.next_word().as_p0() else {
                        return Ok(self.fail());
                    };
                    if captured.kind != TypeKind::Pack {
                        return Ok(self.fail());
                    }
                    let mut arguments = Vec::new();
                    crate::compat::cpp_try!(vector::reserve(
                        &mut arguments,
                        captured.param_count() as usize
                    ));
                    for &param_ty in captured.param_list() {
                        let argument = crate::compat::cpp_try!(self.lowering_.abi_type(param_ty));
                        if argument == ABI_NONE {
                            return Ok(self.fail());
                        }
                        crate::compat::cpp_try!(vector::push(&mut arguments, argument));
                    }
                    return Ok(crate::compat::cpp_try!(
                        self.lowering_
                            .abi_graph_
                            .operation(Code(b's', b'P'), &arguments, false,)
                    ));
                }

                let pack = if (above & 1) != 0 {
                    let word = self.next();
                    self.next();
                    crate::compat::cpp_try!(self.lowering_.abi_graph_.with_graph_mut(|g| {
                        g.function_param(ParameterIndex(word), ParameterLevel(word))
                    }))
                } else {
                    let Some(parameter) = self.next_word().as_p1() else {
                        return Ok(self.fail());
                    };
                    let Some(own) = parameter.downcast::<TemplateParameterEntity>() else {
                        return Ok(self.fail());
                    };
                    let own = own.get();
                    let level = self.lowering_.own_level(own);
                    crate::compat::cpp_try!(self.lowering_.abi_graph_.template_param(
                        own.index.get() as u32,
                        false,
                        level,
                        0,
                    ))
                };
                Ok(if self.failed_ {
                    ABI_NONE
                } else {
                    crate::compat::cpp_try!(self.lowering_.abi_graph_.operation(
                        Code(b's', b'Z'),
                        std::slice::from_ref(&pack),
                        false,
                    ))
                })
            }
            ExprKind::PackExpansion => self.operation(Code(b's', b'p'), 1, depth, false),
            ExprKind::Throw => self.operation(
                if (above & 1) != 0 {
                    Code(b't', b'r')
                } else {
                    Code(b't', b'w')
                },
                if (above & 1) != 0 { 0 } else { 1 },
                depth,
                false,
            ),
            ExprKind::BracedInit => self.list(Code(b'i', b'l'), ABI_NONE, above as u32, depth),
            ExprKind::New => {
                let placement = (above & 0xffff) as u32;
                let global = ((above >> 16) & 1) != 0;
                let array = ((above >> 17) & 1) != 0;
                let form = (above >> 18) & 3;
                let count = (above >> 20) as u32;
                let word = self.next_word();
                let allocated = crate::compat::cpp_try!(self.r#type(word.as_p0()));
                if array && !self.failed_ {
                    crate::compat::cpp_try!(self.expression(depth.wrapping_add(1)));
                }
                let base = self.lowering_.abi_scratch_.len();
                let mut i = 0;
                while i < placement && !self.failed_ {
                    let argument = crate::compat::cpp_try!(self.expression(depth.wrapping_add(1)));
                    crate::compat::cpp_try!(self.lowering_.abi_scratch_.push(argument));
                    i += 1;
                }
                let initializer = if self.failed_ || form == 0 {
                    ABI_NONE
                } else {
                    crate::compat::cpp_try!(self.list(
                        if form == 1 {
                            Code(b'p', b'i')
                        } else {
                            Code(b'i', b'l')
                        },
                        ABI_NONE,
                        count,
                        depth,
                    ))
                };
                let node = if self.failed_ {
                    ABI_NONE
                } else {
                    let op_code = if array {
                        Code(b'n', b'a')
                    } else {
                        Code(b'n', b'w')
                    };
                    crate::compat::cpp_try!(self.lowering_.abi_scratch_.with_range(
                        base..base + placement as usize,
                        |args| {
                            self.lowering_.abi_graph_.with_graph_mut(|g| {
                                g.allocation(op_code, global, allocated, args, initializer)
                            })
                        },
                    ))
                };
                self.lowering_.abi_scratch_.truncate(base);
                Ok(node)
            }
            ExprKind::Delete => {
                let operand = crate::compat::cpp_try!(self.expression(depth.wrapping_add(1)));
                Ok(if self.failed_ {
                    ABI_NONE
                } else {
                    let op_code = if (above & 2) != 0 {
                        Code(b'd', b'a')
                    } else {
                        Code(b'd', b'l')
                    };
                    crate::compat::cpp_try!(self.lowering_.abi_graph_.with_graph_mut(|g| {
                        g.allocation(
                            op_code,
                            (above & 1) != 0,
                            ABI_NONE,
                            std::slice::from_ref(&operand),
                            ABI_NONE,
                        )
                    }))
                })
            }
            ExprKind::BuiltinTrait => {
                let r#trait = super::gnu_builtins_h::GnuTrait((above & 0xff) as u8);
                if depth != 0
                    || !super::gnu_builtins_h::IsGnuTypeTransform(r#trait)
                    || ((above >> 8) & 0xff) != 1
                {
                    return Ok(self.fail());
                }
                let word = self.next_word();
                let argument = crate::compat::cpp_try!(self.r#type(word.as_p0()));
                let spelling = super::gnu_builtins_cpp::GnuTraitName(r#trait);
                Ok(if self.failed_ {
                    ABI_NONE
                } else {
                    let spelling = spelling.to_bytes();
                    let name = crate::compat::cpp_try!(self.lowering_.abi_graph_.string(spelling));
                    crate::compat::cpp_try!(self.lowering_.abi_graph_.with_graph_mut(|g| {
                        g.vendor_type(name, std::slice::from_ref(&argument))
                    }))
                })
            }
            _ => Ok(self.fail()),
        }
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn unresolved_prefix(&self, qualifier: &'u Type) -> Result<AbiNode, SymbolFailure> {
        let base = self.abi_scratch_.len();
        let unresolved = crate::compat::cpp_try!(self.qualifier_levels(qualifier));
        let prefix = crate::compat::cpp_try!(self.abi_scratch_.with_range(base.., |slice| {
            self.abi_graph_.unresolved_prefix(unresolved, slice, false)
        }));
        self.abi_scratch_.truncate(base);
        Ok(prefix)
    }

    pub fn qualifier_levels(&self, qualifier: &'u Type) -> Result<AbiNode, SymbolFailure> {
        let mut root = qualifier.unqualified_type();
        while root.kind == TypeKind::TemplateParameter {
            let placeholder = root.entity.get_as::<TemplateParameterEntity>().must();
            let Some(enclosing) = placeholder.qualifier.get() else {
                break;
            };
            if !placeholder.expression.is_null() {
                break;
            }
            root = enclosing.unqualified_type();
        }
        if root.kind == TypeKind::Class
            && let Some(aliased) = self.analyzer().aliased_of(root)
        {
            root = aliased.unqualified_type();
        }
        let facts = if root.kind == TypeKind::Class {
            root.class_entity().must().templ.get()
        } else {
            None
        };
        let mut unresolved = ABI_NONE;
        if let Some(facts) = facts
            && facts.role.get() == TemplateRole::Specialization
            && facts
                .pattern
                .get()
                .must()
                .templ
                .get()
                .must()
                .template_name
                .is_null()
            && let Some(ident) = root.entity.get().must().name.borrow()
        {
            let arguments = self.abi_scratch_.len();
            let args_slice = facts.argument_types().unwrap_or(&[]);
            let spelled = crate::compat::cpp_try!(
                self.analyzer().qualifier_arguments_ref(
                    facts
                        .pattern
                        .get()
                        .must()
                        .templ
                        .get()
                        .must()
                        .head
                        .get()
                        .must(),
                    args_slice,
                )
            );
            for args_slice_entry in args_slice[..spelled as usize].iter() {
                let argument = crate::compat::cpp_try!(self.abi_type(args_slice_entry.must()));
                crate::compat::cpp_try!(self.abi_scratch_.push(argument));
            }
            let spelling = ident.spelling_cstr().to_bytes();
            let name = crate::compat::cpp_try!(self.abi_graph_.string(spelling));
            let level = crate::compat::cpp_try!(
                self.abi_scratch_
                    .with_range(arguments..arguments + spelled as usize, |args| self
                        .abi_graph_
                        .unresolved_name(name, args),)
            );
            self.abi_scratch_.truncate(arguments);
            crate::compat::cpp_try!(self.abi_scratch_.push(level));
        } else {
            unresolved = crate::compat::cpp_try!(self.abi_type(root));
        }
        let members = self.abi_scratch_.len();
        let mut member = qualifier.unqualified_type();
        while member.kind == TypeKind::TemplateParameter {
            let placeholder = member.entity.get_as::<TemplateParameterEntity>().must();
            let Some(enclosing) = placeholder.qualifier.get() else {
                break;
            };
            if !placeholder.expression.is_null() {
                break;
            }
            let spelling = placeholder
                .base
                .name
                .borrow()
                .must()
                .spelling_cstr()
                .to_bytes();
            let name = crate::compat::cpp_try!(self.abi_graph_.string(spelling));
            let node = crate::compat::cpp_try!(self.abi_graph_.unresolved_name(name, &[]));
            crate::compat::cpp_try!(self.abi_scratch_.push(node));
            member = enclosing.unqualified_type();
        }
        self.abi_scratch_.with_mut(|v| v[members..].reverse());
        Ok(unresolved)
    }

    #[inline(never)]
    pub fn placeholder_expression(
        &self,
        placeholder: &'u TemplateParameterEntity,
    ) -> Result<AbiNode, SymbolFailure> {
        let Some(key) = placeholder.key.get() else {
            return Ok(ABI_NONE);
        };
        if key.len() <= kPlaceholderKeyPrefix as usize || (key.word_bits(0) & 1) == 0 {
            return Ok(ABI_NONE);
        }
        if self.abi_bound_pattern_.get() {
            return PlaceholderReader::new(self, placeholder, key).operand();
        }
        let known = self
            .placeholder_nodes_
            .find(std::ptr::from_ref(placeholder).cast());
        if known != PointerMap::kMissing {
            return Ok(known);
        }
        crate::compat::cpp_try!(
            self.placeholder_nodes_
                .set(std::ptr::from_ref(placeholder).cast(), ABI_NONE)
        );
        let node =
            crate::compat::cpp_try!(PlaceholderReader::new(self, placeholder, key).operand());
        crate::compat::cpp_try!(
            self.placeholder_nodes_
                .set(std::ptr::from_ref(placeholder).cast(), node)
        );
        Ok(node)
    }

    #[inline(never)]
    pub fn placeholder_type(
        &self,
        placeholder: &'u TemplateParameterEntity,
    ) -> Result<AbiNode, SymbolFailure> {
        let expression = crate::compat::cpp_try!(self.placeholder_expression(placeholder));
        if expression == ABI_NONE || self.abi_graph_.kind(expression) == ABI_NODE_VENDOR_TYPE {
            return Ok(expression);
        }
        if placeholder.non_type.get() {
            if self.abi_graph_.kind(expression) == ABI_NODE_LITERAL {
                return Ok(expression);
            }
            if self.abi_graph_.kind(expression) == ABI_NODE_ENTITY_REFERENCE {
                let entity = self.abi_graph_.node(expression).a;
                return Ok(crate::compat::cpp_try!(
                    self.abi_graph_.entity_argument(entity, false)
                ));
            }
            return Ok(crate::compat::cpp_try!(
                self.abi_graph_.expression_argument(expression)
            ));
        }
        let head = placeholder
            .key
            .get()
            .must()
            .word_bits(kPlaceholderKeyPrefix as usize);
        let kind = ExprKind((WordValue(head) & 0xff) as u8);
        let named =
            WordTag(head) == kWordNode && (kind == ExprKind::Id || kind == ExprKind::Member);
        Ok(crate::compat::cpp_try!(
            self.abi_graph_.decltype_of(expression, named)
        ))
    }

    #[inline(never)]
    pub fn unmangled_placeholder(&self, ty: &'u Type) -> Result<bool, SymbolFailure> {
        match ty.kind {
            TypeKind::TemplateParameter => {
                let parameter = ty.entity.get_as::<TemplateParameterEntity>().must();
                Ok(!parameter.expression.is_null()
                    && crate::compat::cpp_try!(self.placeholder_expression(parameter)) == ABI_NONE)
            }
            TypeKind::Array => {
                let bound = ty
                    .owner_type()
                    .map(|owner| owner.entity.get_as::<TemplateParameterEntity>().must());
                Ok((bound.is_some_and(|bound| bound.named.is_null())
                    && crate::compat::cpp_try!(self.placeholder_expression(bound.must()))
                        == ABI_NONE)
                    || crate::compat::cpp_try!(
                        self.unmangled_placeholder(ty.element_type().must())
                    ))
            }
            TypeKind::Class => {
                let Some(facts) = ty.class_entity().must().templ.get() else {
                    return Ok(false);
                };
                if facts.role.get() != TemplateRole::Specialization || !facts.dependent.get() {
                    return Ok(false);
                }
                for arg in facts.argument_types().unwrap_or(&[]) {
                    if crate::compat::cpp_try!(self.unmangled_placeholder(arg.must())) {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            TypeKind::Pack => {
                for &param in ty.param_list() {
                    if crate::compat::cpp_try!(self.unmangled_placeholder(param)) {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            TypeKind::Pointer
            | TypeKind::LValueReference
            | TypeKind::RValueReference
            | TypeKind::Expansion => self.unmangled_placeholder(ty.element_type().must()),
            TypeKind::MemberPointer => Ok(crate::compat::cpp_try!(
                self.unmangled_placeholder(ty.owner_type().must())
            ) || crate::compat::cpp_try!(
                self.unmangled_placeholder(ty.element_type().must())
            )),
            TypeKind::Function => {
                for &param in ty.param_list() {
                    if crate::compat::cpp_try!(self.unmangled_placeholder(param)) {
                        return Ok(true);
                    }
                }
                self.unmangled_placeholder(ty.element_type().must())
            }
            _ => Ok(false),
        }
    }
}

impl ProgramLowering<'_> {
    pub(super) fn scalar_sizeof_pack_argument(ty: &Type) -> bool {
        if ty.kind != TypeKind::TemplateParameter {
            return false;
        }
        let placeholder = ty.entity.get_as::<TemplateParameterEntity>().must();
        let Some(key) = placeholder.key.get() else {
            return false;
        };
        if !placeholder.non_type.get()
            || key.len() != (kPlaceholderKeyPrefix + 2) as usize
            || (key.word_bits(0) & 1) == 0
            || key.word_bits(kPlaceholderKeyPrefix as usize)
                != Word(kWordNode, ExprKind::SizeofPack.0 as u64)
        {
            return false;
        }
        let Some(entity) = key.at(1 + kPlaceholderKeyPrefix as usize).as_p1() else {
            return false;
        };
        let Some(parameter) = entity.downcast::<TemplateParameterEntity>() else {
            return false;
        };
        let parameter = parameter.get();
        !parameter.pack.get() && !IsPlaceholder(parameter)
    }
}
