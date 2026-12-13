//! Translation of dev/src/abi/facts/abi_fact_definitions.cpp.
use super::abi_fact_case_h::*;
use super::abi_fact_reader_cpp::{FactReadError, kFactVocabulary, quoted};
use super::abi_graph_h::*;
use super::abi_mangle_h::*;
use crate::compat::byte_string::ByteString;
use crate::compat::{BadAlloc, vector};
use std::ptr;

#[derive(Clone, Copy)]
#[repr(C)]
struct PendingModifier {
    modifier: AbiFactTypePrefix,
    bound_kind: AbiArrayBound,
    bound_value: i64,
    bound_expression: AbiNode,
}

const _: () = assert!(std::mem::size_of::<PendingModifier>() == 24);

fn apply_modifier(
    graph: &mut AbiGraph,
    pending: &PendingModifier,
    ty: AbiNode,
) -> Result<AbiNode, GraphError> {
    match pending.modifier {
        ABI_FACT_PREFIX_PTR => return graph.pointer(ty),
        ABI_FACT_PREFIX_REF => return graph.lvalue_reference(ty),
        ABI_FACT_PREFIX_RREF => return graph.rvalue_reference(ty),
        ABI_FACT_PREFIX_CONST => return graph.qualified(ty, ABI_QUALIFIER_CONST.0 as u32),
        ABI_FACT_PREFIX_VOLATILE => return graph.qualified(ty, ABI_QUALIFIER_VOLATILE.0 as u32),
        ABI_FACT_PREFIX_PACK => return graph.pack_expansion(ty),
        _ => {}
    }
    graph.array(
        ty,
        pending.bound_kind,
        pending.bound_value,
        pending.bound_expression,
    )
}

pub(super) fn drop_void_parameter(graph: &AbiGraph, params: &mut Vec<AbiNode>) {
    if params.len() == 1
        && graph.kind(params[0]) == ABI_NODE_BUILTIN
        && graph.node(params[0]).code == ABI_BUILTIN_TYPE_VOID.0 as u16
    {
        params.clear();
    }
}

pub(super) fn is_generated_lambda_name(word: &[u8]) -> bool {
    let text = word;
    if word.len() < 3 || text[0] != b'$' || text[1] != b'_' {
        return false;
    }
    let mut i = 2;
    while i < word.len() as u32 {
        if text[i as usize] < b'0' || text[i as usize] > b'9' {
            return false;
        }
        i += 1;
    }
    true
}

impl CaseReader<'_> {
    pub(super) fn read_definition(
        &mut self,
        definition: &Definition,
    ) -> Result<AbiNode, FactReadError> {
        let words = self.line_words(definition.line).wrapping_add(2);
        let count = self.line_size(definition.line).wrapping_sub(2);
        match definition.kind {
            ABI_FACT_DEFINITION_TYPE => return self.type_spec(definition.line, words, count),
            ABI_FACT_DEFINITION_ARGUMENT => {
                return self.read_argument_definition(definition.line, words, count);
            }
            ABI_FACT_DEFINITION_EXPRESSION => {
                return self.read_expression_definition(definition.line, words, count);
            }
            ABI_FACT_DEFINITION_CONTEXT => {
                return self.read_context_definition(definition.line, words, count);
            }
            ABI_FACT_DEFINITION_ENTITY => {
                return self.read_entity_definition(definition.line, words, count);
            }
            _ => {}
        }
        self.fail(
            definition.line,
            crate::compat::cpp_try!(ByteString::from_bytes(b"invalid definition")).as_bytes(),
        )
    }

    pub(super) fn type_spec(
        &mut self,
        line: u32,
        mut words: *const FactWord,
        mut count: u32,
    ) -> Result<AbiNode, FactReadError> {
        #[derive(Clone, Copy)]
        #[repr(C)]
        struct Wrapper {
            form: AbiFactTypeForm,
            operand: *const FactWord,
        }
        let mut wrappers = Vec::new();
        let mut form = if count != 0 {
            classify(self.text_of(&word_at(self.words_from(words), 0)))
        } else {
            classify(self.text_of(&FactWord {
                text: ptr::null(),
                length: 0,
            }))
        };
        while count >= 2 {
            let wrapper = AbiFactTypeForm(form.type_form);

            let width = if wrapper.0 <= ABI_FACT_TYPE_VOLATILE.0 {
                1
            } else if (wrapper == ABI_FACT_TYPE_VENDOR
                || wrapper == ABI_FACT_TYPE_BUILTIN_TRANSFORM)
                && count >= 3
            {
                2
            } else {
                break;
            };
            crate::compat::cpp_try!(vector::push(
                &mut wrappers,
                Wrapper {
                    form: wrapper,
                    operand: words.wrapping_add(1),
                },
            ));
            words = words.wrapping_add(width);
            count -= width as u32;
            form = classify(self.text_of(&word_at(self.words_from(words), 0)));
        }
        let mut ty = crate::compat::cpp_try!(self.type_form(line, words, count, form));
        let mut i = wrappers.len();
        while i > 0 {
            let wrapper = &wrappers[i - 1];
            ty = match wrapper.form {
                ABI_FACT_TYPE_PTR => crate::compat::cpp_try!(self.graph_.pointer(ty)),
                ABI_FACT_TYPE_REF => crate::compat::cpp_try!(self.graph_.lvalue_reference(ty)),
                ABI_FACT_TYPE_RREF => crate::compat::cpp_try!(self.graph_.rvalue_reference(ty)),
                ABI_FACT_TYPE_PACK => crate::compat::cpp_try!(self.graph_.pack_expansion(ty)),
                ABI_FACT_TYPE_CONST => {
                    crate::compat::cpp_try!(self.graph_.qualified(ty, ABI_QUALIFIER_CONST.0 as u32))
                }
                ABI_FACT_TYPE_VOLATILE => {
                    crate::compat::cpp_try!(
                        self.graph_.qualified(ty, ABI_QUALIFIER_VOLATILE.0 as u32)
                    )
                }
                ABI_FACT_TYPE_VENDOR => {
                    let qualifier = crate::compat::cpp_try!(
                        self.string(&word_at(self.words_from(wrapper.operand), 0))
                    );
                    crate::compat::cpp_try!(self.graph_.vendor_qualified(ty, qualifier))
                }
                _ => {
                    let name = crate::compat::cpp_try!(
                        self.string(&word_at(self.words_from(wrapper.operand), 0))
                    );
                    crate::compat::cpp_try!(
                        self.graph_.vendor_type(name, std::slice::from_ref(&ty))
                    )
                }
            };
            i -= 1;
        }
        Ok(ty)
    }

    fn type_form(
        &mut self,
        line: u32,
        words: *const FactWord,
        count: u32,
        form: &FactWordClass,
    ) -> Result<AbiNode, FactReadError> {
        if count == 0 {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(b"missing type")).as_bytes(),
            );
        }
        let first = word_at(self.words_from(words), 0);
        if count == 1 {
            if form.type_form != kNotFactWord {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(quoted(
                        b"incomplete type form '",
                        self.text_of(&first),
                        b"'",
                    ))
                    .as_bytes(),
                );
            }
            return self.compact_type(line, first.text, first.length, Some(form));
        }
        let operands = words.wrapping_add(1);
        let n = count - 1;
        let operands_from = self.words_from(operands);
        let op = |i| word_at(operands_from, i);
        match AbiFactTypeForm(form.type_form) {
            ABI_FACT_TYPE_NAMED | ABI_FACT_TYPE_NAME => {
                if n == 1 {
                    return self.named_type(line, op(0).text, op(0).length);
                }
            }
            ABI_FACT_TYPE_TEMPLATE => {
                if n >= 2 {
                    let templ = crate::compat::cpp_try!(self.qualified_name(
                        line,
                        op(0).text,
                        op(0).length,
                    ));
                    crate::compat::cpp_try!(self.argument_list(
                        operands.wrapping_add(1),
                        n - 1,
                        None
                    ));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_
                            .template_id(templ, AbiItems::Caller(&self.scratch_))
                    ));
                }
            }
            ABI_FACT_TYPE_STD_TEMPLATE => {
                if n >= 4 {
                    let kind =
                        abi_standard_substitution_kind(self.text_of(&op(0)), op(0).length as usize);
                    if kind == ABI_STANDARD_SUBSTITUTION_NONE {
                        return self.fail(
                            line,
                            crate::compat::cpp_try!(quoted(
                                b"unknown standard substitution '",
                                self.text_of(&op(0)),
                                b"'",
                            ))
                            .as_bytes(),
                        );
                    }
                    let abbreviation = crate::compat::cpp_try!(self.graph_.std_abbreviation(kind));
                    crate::compat::cpp_try!(self.argument_list(
                        operands.wrapping_add(3),
                        n - 3,
                        None
                    ));
                    if crate::compat::cpp_try!(self.flag_value(line, &op(1))) {
                        return Ok(abbreviation);
                    }
                    return Ok(crate::compat::cpp_try!(
                        self.graph_
                            .template_id(abbreviation, AbiItems::Caller(&self.scratch_))
                    ));
                }
            }
            ABI_FACT_TYPE_TEMPLATE_PARAM | ABI_FACT_TYPE_TEMPLATE_PARAM_SUBST => {
                if n == 1 {
                    let index = crate::compat::cpp_try!(self.index_value(line, &op(0)));
                    return Ok(crate::compat::cpp_try!(self.graph_.template_param(
                        index,
                        form.type_form == ABI_FACT_TYPE_TEMPLATE_PARAM_SUBST.0,
                        0,
                        0,
                    )));
                }
            }
            ABI_FACT_TYPE_TEMPLATE_PARAM_TEMPLATE => {
                if n >= 2 {
                    let index = crate::compat::cpp_try!(self.index_value(line, &op(0)));
                    let param =
                        crate::compat::cpp_try!(self.graph_.template_param(index, true, 0, 0));
                    crate::compat::cpp_try!(self.argument_list(
                        operands.wrapping_add(1),
                        n - 1,
                        None
                    ));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_
                            .template_id(param, AbiItems::Caller(&self.scratch_))
                    ));
                }
            }
            ABI_FACT_TYPE_MEMBER => {
                if n == 2 {
                    let name = crate::compat::cpp_try!(self.string(&op(1)));
                    let owner = crate::compat::cpp_try!(self.compact_type(
                        line,
                        op(0).text,
                        op(0).length,
                        None,
                    ));
                    return Ok(crate::compat::cpp_try!(self.graph_.name(
                        owner,
                        name,
                        AbiItems::Caller(&[]),
                        0,
                        false
                    )));
                }
            }
            ABI_FACT_TYPE_MEMBER_TEMPLATE => {
                if n >= 3 {
                    let owner = crate::compat::cpp_try!(self.compact_type(
                        line,
                        op(0).text,
                        op(0).length,
                        None,
                    ));
                    let name = crate::compat::cpp_try!(self.string(&op(1)));
                    let templ = crate::compat::cpp_try!(self.graph_.name(
                        owner,
                        name,
                        AbiItems::Caller(&[]),
                        0,
                        false
                    ));
                    crate::compat::cpp_try!(self.argument_list(
                        operands.wrapping_add(2),
                        n - 2,
                        None
                    ));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_
                            .template_id(templ, AbiItems::Caller(&self.scratch_))
                    ));
                }
            }
            ABI_FACT_TYPE_DECLTYPE | ABI_FACT_TYPE_DECLTYPE_ID => {
                if n == 1 {
                    let expression = crate::compat::cpp_try!(self.reference(
                        &op(0),
                        ABI_FACT_DEFINITION_EXPRESSION,
                        b"expression",
                    ));
                    return Ok(crate::compat::cpp_try!(self.graph_.decltype_of(
                        expression,
                        form.type_form == ABI_FACT_TYPE_DECLTYPE_ID.0,
                    )));
                }
            }
            ABI_FACT_TYPE_LAMBDA_CLOSURE => {
                if n == 2 {
                    return self.closure_entity(line, &op(0), &op(1), ptr::null(), 0);
                }
            }
            ABI_FACT_TYPE_LOCAL_TYPE => {
                if n == 3 {
                    let name = crate::compat::cpp_try!(self.string(&op(1)));
                    return self.local_entity(line, &op(0), name, &op(2));
                }
            }
            ABI_FACT_TYPE_NAMESPACE_LAMBDA => {
                let name = crate::compat::cpp_try!(self.string(&op(0)));
                let scope = crate::compat::cpp_try!(self.namespace_path(
                    line,
                    operands.wrapping_add(1),
                    n - 1,
                ));
                return Ok(crate::compat::cpp_try!(self.graph_.name(
                    scope,
                    name,
                    AbiItems::Caller(&[]),
                    0,
                    false
                )));
            }
            ABI_FACT_TYPE_TAGGED => {
                if n >= 2 {
                    let ty = crate::compat::cpp_try!(self.compact_type(
                        line,
                        op(0).text,
                        op(0).length,
                        None,
                    ));
                    let named = if self.graph_.kind(ty) == ABI_NODE_TEMPLATE_ID {
                        self.graph_.node(ty).a
                    } else {
                        ty
                    };
                    if self.graph_.kind(named) != ABI_NODE_NAME
                        && self.graph_.kind(named) != ABI_NODE_STD_ABBREVIATION
                    {
                        return self.fail(
                            line,
                            crate::compat::cpp_try!(ByteString::from_bytes(
                                b"tagged type needs a named or class-template type",
                            ))
                            .as_bytes(),
                        );
                    }
                    let mut tags = Vec::new();
                    let mut i = 1;
                    while i < n {
                        let tag = crate::compat::cpp_try!(self.string(&op(i)));
                        crate::compat::cpp_try!(vector::push(&mut tags, tag));
                        i += 1;
                    }
                    return Ok(crate::compat::cpp_try!(
                        self.graph_.with_tags(ty, AbiItems::Caller(&tags))
                    ));
                }
            }
            ABI_FACT_TYPE_FUNCTION_TYPE
            | ABI_FACT_TYPE_FUNCTION_TYPE_VARIADIC
            | ABI_FACT_TYPE_FUNCTION_TYPE_NOEXCEPT => {
                let result = crate::compat::cpp_try!(self.compact_type(
                    line,
                    op(0).text,
                    op(0).length,
                    None,
                ));
                let mut params = Vec::new();
                let mut i = 1;
                while i < n {
                    let param = crate::compat::cpp_try!(self.compact_type(
                        line,
                        op(i).text,
                        op(i).length,
                        None,
                    ));
                    crate::compat::cpp_try!(vector::push(&mut params, param));
                    i += 1;
                }
                drop_void_parameter(self.graph_, &mut params);
                return Ok(crate::compat::cpp_try!(self.graph_.function_type(
                    result,
                    &params,
                    form.type_form == ABI_FACT_TYPE_FUNCTION_TYPE_VARIADIC.0,
                    0,
                    form.type_form == ABI_FACT_TYPE_FUNCTION_TYPE_NOEXCEPT.0,
                    ABI_NONE,
                )));
            }
            ABI_FACT_TYPE_MEMBER_POINTER if n == 2 => {
                let owner = crate::compat::cpp_try!(self.compact_type(
                    line,
                    op(0).text,
                    op(0).length,
                    None,
                ));
                let member = crate::compat::cpp_try!(self.compact_type(
                    line,
                    op(1).text,
                    op(1).length,
                    None,
                ));
                return Ok(crate::compat::cpp_try!(
                    self.graph_.member_pointer(owner, member)
                ));
            }
            _ => {}
        }
        self.fail(
            line,
            crate::compat::cpp_try!(quoted(
                b"unknown or malformed type form '",
                self.text_of(&first),
                b"'",
            ))
            .as_bytes(),
        )
    }

    pub(super) fn compact_type(
        &mut self,
        line: u32,
        mut text: *const u8,
        mut length: u32,
        word_class: Option<&FactWordClass>,
    ) -> Result<AbiNode, FactReadError> {
        let empty = PendingModifier {
            modifier: ABI_FACT_PREFIX_PTR,
            bound_kind: ABI_ARRAY_BOUND_NONE,
            bound_value: 0,
            bound_expression: ABI_NONE,
        };
        let mut modifiers = [empty; 64];
        let mut modifier_count = 0;
        let mut overflow = Vec::new();
        let mut head = kNotFactWord;
        let mut head_length = 0;
        loop {
            let prefix = if length != 0 {
                kFactVocabulary.prefix_at(self.text_at(text, length))
            } else {
                kNotFactWord
            };
            if prefix == kNotFactWord {
                break;
            }
            let prefix_length = kFactVocabulary.prefix_length(prefix);
            if prefix > ABI_FACT_PREFIX_ARRAY.0 {
                head = prefix;
                head_length = prefix_length;
                break;
            }
            text = text.wrapping_add(prefix_length as usize);
            length -= prefix_length;
            let mut pending = PendingModifier {
                modifier: AbiFactTypePrefix(prefix),
                bound_kind: ABI_ARRAY_BOUND_NONE,
                bound_value: 0,
                bound_expression: ABI_NONE,
            };
            if prefix == ABI_FACT_PREFIX_ARRAY.0 {
                let text_word = FactWord { text, length };
                let bytes = self.text_of(&text_word);
                let end = bytes.iter().position(|&b| b == b':');
                if end.is_none() || end == Some(0) {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(ByteString::from_bytes(b"missing array bound",))
                            .as_bytes(),
                    );
                }
                let bound = FactWord {
                    text,
                    length: end.unwrap() as u32,
                };
                if bytes[0] >= b'0' && bytes[0] <= b'9' {
                    pending.bound_kind = ABI_ARRAY_BOUND_VALUE;
                    pending.bound_value = crate::compat::cpp_try!(self.integer_value(line, &bound));
                } else {
                    pending.bound_kind = ABI_ARRAY_BOUND_EXPRESSION;
                    pending.bound_expression = crate::compat::cpp_try!(self.reference(
                        &bound,
                        ABI_FACT_DEFINITION_EXPRESSION,
                        b"array bound expression",
                    ));
                }
                length -= bound.length + 1;
                text = text.wrapping_add(bound.length as usize + 1);
            }
            if modifier_count < 64 {
                modifiers[modifier_count] = pending;
                modifier_count += 1;
            } else {
                crate::compat::cpp_try!(vector::push(&mut overflow, pending));
            }
        }
        if length == 0 {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"missing ABI type after prefix modifier",
                ))
                .as_bytes(),
            );
        }
        let mut ty;
        if head == ABI_FACT_PREFIX_NAMED.0 {
            ty = crate::compat::cpp_try!(self.named_type(
                line,
                text.wrapping_add(head_length as usize),
                length - head_length,
            ));
        } else if head == ABI_FACT_PREFIX_MEMBERPTR.0 {
            ty = crate::compat::cpp_try!(self.compact_member_pointer(
                line,
                text.wrapping_add(head_length as usize),
                length - head_length,
            ));
        } else {
            let word = FactWord { text, length };
            if self.is_defined_as(&word, ABI_FACT_DEFINITION_TYPE) {
                ty = crate::compat::cpp_try!(self.reference(
                    &word,
                    ABI_FACT_DEFINITION_TYPE,
                    b"type",
                ));
            } else {
                let builtin = if modifier_count == 0 {
                    word_class
                        .unwrap_or_else(|| classify(self.text_of(&word)))
                        .builtin
                } else {
                    classify(self.text_of(&word)).builtin
                };
                ty = if builtin != ABI_BUILTIN_TYPE_NONE {
                    crate::compat::cpp_try!(self.graph_.builtin(builtin))
                } else {
                    crate::compat::cpp_try!(self.named_type(line, text, length))
                };
            }
        }
        let mut i = overflow.len();
        while i > 0 {
            ty = crate::compat::cpp_try!(apply_modifier(&mut *self.graph_, &overflow[i - 1], ty));
            i -= 1;
        }
        let mut i = modifier_count;
        while i > 0 {
            ty = crate::compat::cpp_try!(apply_modifier(&mut *self.graph_, &modifiers[i - 1], ty));
            i -= 1;
        }
        Ok(ty)
    }

    fn compact_member_pointer(
        &mut self,
        line: u32,
        text: *const u8,
        length: u32,
    ) -> Result<AbiNode, FactReadError> {
        let text_word = FactWord { text, length };
        let bytes = self.text_of(&text_word);
        let mut split = 0;
        while split < length {
            if bytes[split as usize] == b':' {
                if split + 1 < length && bytes[split as usize + 1] == b':' {
                    split += 2;
                    continue;
                }
                break;
            }
            split += 1;
        }
        if split == 0 || split >= length.wrapping_sub(1) {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"invalid compact member-pointer type",
                ))
                .as_bytes(),
            );
        }
        let owner_word = FactWord {
            text,
            length: split,
        };
        let owner = if self.is_defined_as(&owner_word, ABI_FACT_DEFINITION_TYPE) {
            crate::compat::cpp_try!(self.reference(&owner_word, ABI_FACT_DEFINITION_TYPE, b"type",))
        } else {
            crate::compat::cpp_try!(self.named_type(line, text, split))
        };
        let member = crate::compat::cpp_try!(self.compact_type(
            line,
            text.wrapping_add(split as usize + 1),
            length - split - 1,
            None,
        ));
        Ok(crate::compat::cpp_try!(
            self.graph_.member_pointer(owner, member)
        ))
    }

    pub(super) fn named_type(
        &mut self,
        line: u32,
        text: *const u8,
        length: u32,
    ) -> Result<AbiNode, FactReadError> {
        let name = crate::compat::cpp_try!(self.qualified_name(line, text, length));
        if self.graph_.kind(name) != ABI_NODE_NAME {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(b"empty named ABI type")).as_bytes(),
            );
        }
        Ok(name)
    }

    // args None is this reader's scratch_, the vector every C++ caller passes;
    // a Rust borrow of it cannot span the recursive reference demands.
    pub(super) fn argument_list(
        &mut self,
        words: *const FactWord,
        count: u32,
        args: Option<&mut Vec<AbiNode>>,
    ) -> Result<(), FactReadError> {
        let mut resolved = Vec::new();
        crate::compat::cpp_try!(
            resolved
                .try_reserve_exact(count as usize)
                .map_err(|_| BadAlloc)
        );
        let mut i = 0;
        while i < count {
            let node = crate::compat::cpp_try!(self.reference(
                &word_at(self.words_from(words), i),
                ABI_FACT_DEFINITION_ARGUMENT,
                b"template argument",
            ));
            crate::compat::cpp_try!(vector::push(&mut resolved, node));
            i += 1;
        }
        match args {
            None => std::mem::swap(&mut self.scratch_, &mut resolved),
            Some(args) => std::mem::swap(args, &mut resolved),
        }
        Ok(())
    }

    fn read_argument_definition(
        &mut self,
        line: u32,
        words: *const FactWord,
        count: u32,
    ) -> Result<AbiNode, FactReadError> {
        let form = word_at(self.words_from(words), 0);
        let operands = words.wrapping_add(1);
        let n = count - 1;
        let operands_from = self.words_from(operands);
        let op = |i| word_at(operands_from, i);
        let argument_form = classify(self.text_of(&form)).argument_form;
        match AbiFactArgumentForm(argument_form) {
            ABI_FACT_ARGUMENT_TYPE => return self.type_spec(line, operands, n),
            ABI_FACT_ARGUMENT_VALUE => {
                if n == 2 {
                    let ty = crate::compat::cpp_try!(self.compact_type(
                        line,
                        op(0).text,
                        op(0).length,
                        None,
                    ));
                    return self.typed_literal(line, ty, &op(1));
                }
            }
            ABI_FACT_ARGUMENT_DEPENDENT_VALUE => {
                if n == 3 {
                    let ty = crate::compat::cpp_try!(self.compact_type(
                        line,
                        op(0).text,
                        op(0).length,
                        None,
                    ));
                    let literal_type = crate::compat::cpp_try!(self.compact_type(
                        line,
                        op(1).text,
                        op(1).length,
                        None,
                    ));
                    let literal =
                        crate::compat::cpp_try!(self.typed_literal(line, literal_type, &op(2),));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_.typed_argument(ty, literal)
                    ));
                }
            }
            ABI_FACT_ARGUMENT_EXPRESSION => {
                if n == 1 {
                    let expression = crate::compat::cpp_try!(self.reference(
                        &op(0),
                        ABI_FACT_DEFINITION_EXPRESSION,
                        b"expression",
                    ));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_.expression_argument(expression)
                    ));
                }
            }
            ABI_FACT_ARGUMENT_TEMPLATE_ENTITY => {
                if n == 1 {
                    return self.named_type(line, op(0).text, op(0).length);
                }
            }
            ABI_FACT_ARGUMENT_MEMBER_TEMPLATE_ENTITY => {
                if n == 3 {
                    let name = crate::compat::cpp_try!(self.string(&op(1)));
                    let owner = crate::compat::cpp_try!(self.compact_type(
                        line,
                        op(0).text,
                        op(0).length,
                        None,
                    ));
                    return Ok(crate::compat::cpp_try!(self.graph_.name(
                        owner,
                        name,
                        AbiItems::Caller(&[]),
                        0,
                        false
                    )));
                }
            }
            ABI_FACT_ARGUMENT_TEMPLATE_PARAM_TEMPLATE => {
                if n == 1 {
                    let index = crate::compat::cpp_try!(self.index_value(line, &op(0)));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_.template_param(index, false, 0, 0)
                    ));
                }
            }
            ABI_FACT_ARGUMENT_ENTITY_ADDRESS | ABI_FACT_ARGUMENT_ENTITY_REFERENCE => {
                if n == 1 {
                    let entity = crate::compat::cpp_try!(self.reference(
                        &op(0),
                        ABI_FACT_DEFINITION_ENTITY,
                        b"entity",
                    ));
                    return Ok(crate::compat::cpp_try!(self.graph_.entity_argument(
                        entity,
                        argument_form == ABI_FACT_ARGUMENT_ENTITY_ADDRESS.0,
                    )));
                }
            }
            ABI_FACT_ARGUMENT_MEMBER_EXTERNAL_ADDRESS => {
                return self.read_member_address(line, operands, n);
            }
            ABI_FACT_ARGUMENT_PACK => {
                crate::compat::cpp_try!(self.argument_list(operands, n, None));
                return Ok(crate::compat::cpp_try!(
                    self.graph_.argument_pack(&self.scratch_)
                ));
            }
            _ => {}
        }
        self.fail(
            line,
            crate::compat::cpp_try!(quoted(
                b"unknown or malformed template argument form '",
                self.text_of(&form),
                b"'",
            ))
            .as_bytes(),
        )
    }

    fn read_member_address(
        &mut self,
        line: u32,
        operands: *const FactWord,
        n: u32,
    ) -> Result<AbiNode, FactReadError> {
        let operands_from = self.words_from(operands);
        let op = |i| word_at(operands_from, i);
        if n < 9 || op(0).length == 0 {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"member external address has invalid operands",
                ))
                .as_bytes(),
            );
        }
        let owner =
            crate::compat::cpp_try!(self.compact_type(line, op(1).text, op(1).length, None,));
        let name = crate::compat::cpp_try!(self.string(&op(2)));
        let member =
            crate::compat::cpp_try!(
                self.graph_
                    .name(owner, name, AbiItems::Caller(&[]), 0, false)
            );
        if !crate::compat::cpp_try!(self.flag_value(line, &op(3))) {
            if n != 9 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"member data address has parameter types",
                    ))
                    .as_bytes(),
                );
            }
            return Ok(crate::compat::cpp_try!(
                self.graph_.entity_argument(member, true)
            ));
        }
        let mut qualifiers = 0;
        if crate::compat::cpp_try!(self.flag_value(line, &op(4))) {
            qualifiers |= ABI_QUALIFIER_CONST.0 as u32;
        }
        if crate::compat::cpp_try!(self.flag_value(line, &op(5))) {
            qualifiers |= ABI_QUALIFIER_VOLATILE.0 as u32;
        }
        if crate::compat::cpp_try!(self.flag_value(line, &op(6))) {
            qualifiers |= ABI_QUALIFIER_LVALUE_REF.0 as u32;
        }
        if crate::compat::cpp_try!(self.flag_value(line, &op(7))) {
            qualifiers |= ABI_QUALIFIER_RVALUE_REF.0 as u32;
        }
        if qualifiers & ABI_QUALIFIER_LVALUE_REF.0 as u32 != 0
            && qualifiers & ABI_QUALIFIER_RVALUE_REF.0 as u32 != 0
        {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"member external entity has conflicting ref qualifiers",
                ))
                .as_bytes(),
            );
        }
        let variadic = crate::compat::cpp_try!(self.flag_value(line, &op(8)));
        let mut params = Vec::new();
        let mut i = 9;
        while i < n {
            let param =
                crate::compat::cpp_try!(self.compact_type(line, op(i).text, op(i).length, None,));
            crate::compat::cpp_try!(vector::push(&mut params, param));
            i += 1;
        }
        drop_void_parameter(self.graph_, &mut params);
        let encoding = crate::compat::cpp_try!(
            self.graph_
                .function_encoding(member, ABI_NONE, &params, variadic, qualifiers)
        );
        Ok(crate::compat::cpp_try!(
            self.graph_.entity_argument(encoding, true)
        ))
    }

    fn typed_literal(
        &mut self,
        line: u32,
        ty: AbiNode,
        word: &FactWord,
    ) -> Result<AbiNode, FactReadError> {
        let mut value = crate::compat::cpp_try!(self.integer_value(line, word));
        let data = *self.graph_.node(ty);
        if data.kind != ABI_NODE_BUILTIN {
            return Ok(crate::compat::cpp_try!(
                self.graph_.literal(ty, value, false)
            ));
        }
        let builtin = AbiBuiltinTypeKind(data.code as u8);
        let bits = abi_builtin_type_integral_bits(builtin);
        if bits == 0 {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(b"value needs an integral type",))
                    .as_bytes(),
            );
        }
        let negative_input = self.text_of(word)[0] == b'-';
        if builtin == ABI_BUILTIN_TYPE_BOOL && value != 0 && value != 1 {
            return self.fail(
                line,
                crate::compat::cpp_try!(ByteString::from_bytes(b"bool ABI value must be 0 or 1",))
                    .as_bytes(),
            );
        }
        if abi_builtin_type_is_unsigned(builtin) {
            if bits < 64 {
                let mask = (1u64 << bits) - 1;
                if !negative_input && value as u64 > mask {
                    return self.fail(
                        line,
                        crate::compat::cpp_try!(quoted(
                            b"unsigned ABI value out of range '",
                            self.text_of(word),
                            b"'",
                        ))
                        .as_bytes(),
                    );
                }
                value = (value as u64 & mask) as i64;
            }
            return Ok(crate::compat::cpp_try!(
                self.graph_.literal(ty, value, false)
            ));
        }
        if !negative_input && value < 0 {
            return self.fail(
                line,
                crate::compat::cpp_try!(quoted(
                    b"signed ABI value out of range '",
                    self.text_of(word),
                    b"'",
                ))
                .as_bytes(),
            );
        }
        if bits < 64 {
            let limit = 1i64 << (bits - 1);
            if value < -limit || value >= limit {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(quoted(
                        b"signed ABI value out of range '",
                        self.text_of(word),
                        b"'",
                    ))
                    .as_bytes(),
                );
            }
        }
        Ok(crate::compat::cpp_try!(
            self.graph_.literal(ty, value, false)
        ))
    }

    fn read_expression_definition(
        &mut self,
        line: u32,
        words: *const FactWord,
        count: u32,
    ) -> Result<AbiNode, FactReadError> {
        let form = word_at(self.words_from(words), 0);
        let operands = words.wrapping_add(1);
        let n = count - 1;
        let operands_from = self.words_from(operands);
        let op = |i| word_at(operands_from, i);
        let mut shape = ABI_EXPRESSION_SHAPE_UNARY;
        let mut operand_count = 0;
        let mut first_operand = operands.wrapping_add(1);
        let mut code = 0;
        match AbiFactExpressionForm(classify(self.text_of(&form)).expression_form) {
            ABI_FACT_EXPRESSION_TEMPLATE_PARAM => {
                if n == 1 {
                    let index = crate::compat::cpp_try!(self.index_value(line, &op(0)));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_.template_param(index, false, 0, 0)
                    ));
                }
            }
            ABI_FACT_EXPRESSION_FUNCTION_PARAM => {
                if n == 1 {
                    let index = crate::compat::cpp_try!(self.index_value(line, &op(0)));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_.function_param(index, 0)
                    ));
                }
            }
            ABI_FACT_EXPRESSION_LITERAL => {
                if n == 1 {
                    let value = crate::compat::cpp_try!(self.integer_value(line, &op(0)));
                    let ty = crate::compat::cpp_try!(self.graph_.builtin(ABI_BUILTIN_TYPE_INT));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_.literal(ty, value, false)
                    ));
                }
            }
            ABI_FACT_EXPRESSION_SIZEOF_TYPE => {
                if n == 1 {
                    let ty = crate::compat::cpp_try!(self.compact_type(
                        line,
                        op(0).text,
                        op(0).length,
                        None,
                    ));
                    return Ok(crate::compat::cpp_try!(self.graph_.sizeof_type(ty)));
                }
            }
            ABI_FACT_EXPRESSION_PACK => {
                if n == 1 {
                    let operand = crate::compat::cpp_try!(self.reference(
                        &op(0),
                        ABI_FACT_DEFINITION_EXPRESSION,
                        b"expression",
                    ));
                    return Ok(crate::compat::cpp_try!(self.graph_.operation(
                        abi_pack_operation_code(b's' as i8, b'p' as i8),
                        std::slice::from_ref(&operand),
                        false,
                    )));
                }
            }
            ABI_FACT_EXPRESSION_CAPTURED_PACK_SIZE => {
                crate::compat::cpp_try!(self.argument_list(operands, n, None));
                let node = self.graph_.operation(
                    abi_pack_operation_code(b's' as i8, b'P' as i8),
                    &self.scratch_,
                    false,
                );
                return Ok(crate::compat::cpp_try!(node));
            }
            ABI_FACT_EXPRESSION_ENTITY_REFERENCE => {
                if n == 1 {
                    let entity = crate::compat::cpp_try!(self.reference(
                        &op(0),
                        ABI_FACT_DEFINITION_ENTITY,
                        b"entity",
                    ));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_.entity_reference(entity)
                    ));
                }
            }
            ABI_FACT_EXPRESSION_MEMBER => {
                if n >= 3 {
                    let scope = crate::compat::cpp_try!(self.compact_type(
                        line,
                        op(0).text,
                        op(0).length,
                        None,
                    ));
                    let flag = crate::compat::cpp_try!(self.flag_value(line, &op(1)));
                    let member = crate::compat::cpp_try!(self.string(&op(2)));
                    if n != 3 {
                        crate::compat::cpp_try!(self.argument_list(
                            operands.wrapping_add(3),
                            n - 3,
                            None
                        ));
                        return Ok(crate::compat::cpp_try!(self.graph_.scoped_member(
                            scope,
                            member,
                            flag,
                            &self.scratch_
                        )));
                    }
                    return Ok(crate::compat::cpp_try!(self.graph_.scoped_member(
                        scope,
                        member,
                        flag,
                        &[]
                    )));
                }
            }
            ABI_FACT_EXPRESSION_SOURCE_NAME => {
                if n == 1 {
                    let name = crate::compat::cpp_try!(self.string(&op(0)));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_.unresolved_name(name, &[])
                    ));
                }
            }
            ABI_FACT_EXPRESSION_TEMPLATE_ID => {
                if n >= 1 {
                    crate::compat::cpp_try!(self.argument_list(
                        operands.wrapping_add(1),
                        n - 1,
                        None
                    ));
                    let name = crate::compat::cpp_try!(self.string(&op(0)));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_.unresolved_name(name, &self.scratch_)
                    ));
                }
            }
            ABI_FACT_EXPRESSION_TYPE_TRAIT => {
                if n >= 2 {
                    let mut types = Vec::new();
                    let mut i = 1;
                    while i < n {
                        let ty = crate::compat::cpp_try!(self.compact_type(
                            line,
                            op(i).text,
                            op(i).length,
                            None,
                        ));
                        crate::compat::cpp_try!(vector::push(&mut types, ty));
                        i += 1;
                    }
                    let name = crate::compat::cpp_try!(self.string(&op(0)));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_.vendor_expression(name, &types)
                    ));
                }
            }
            ABI_FACT_EXPRESSION_CAST => {
                if n == 3 {
                    let cast = abi_expression_operation_code(
                        self.text_of(&op(0)),
                        op(0).length as usize,
                        ABI_EXPRESSION_SHAPE_CAST,
                    );
                    if cast == 0 {
                        return self.fail(
                            line,
                            crate::compat::cpp_try!(quoted(
                                b"unknown cast operation '",
                                self.text_of(&op(0)),
                                b"'",
                            ))
                            .as_bytes(),
                        );
                    }
                    let ty = crate::compat::cpp_try!(self.compact_type(
                        line,
                        op(1).text,
                        op(1).length,
                        None,
                    ));
                    let expression = crate::compat::cpp_try!(self.reference(
                        &op(2),
                        ABI_FACT_DEFINITION_EXPRESSION,
                        b"expression",
                    ));
                    return Ok(crate::compat::cpp_try!(
                        self.graph_.cast(cast, ty, expression)
                    ));
                }
            }
            ABI_FACT_EXPRESSION_OBJECT_MEMBER => {
                if n >= 3 {
                    let access = abi_expression_operation_code(
                        self.text_of(&op(0)),
                        op(0).length as usize,
                        ABI_EXPRESSION_SHAPE_MEMBER_ACCESS,
                    );
                    if access == 0 {
                        return self.fail(
                            line,
                            crate::compat::cpp_try!(quoted(
                                b"unknown member access operation '",
                                self.text_of(&op(0)),
                                b"'",
                            ))
                            .as_bytes(),
                        );
                    }
                    let object = crate::compat::cpp_try!(self.reference(
                        &op(1),
                        ABI_FACT_DEFINITION_EXPRESSION,
                        b"expression",
                    ));
                    crate::compat::cpp_try!(self.argument_list(
                        operands.wrapping_add(3),
                        n - 3,
                        None
                    ));
                    let name = crate::compat::cpp_try!(self.string(&op(2)));
                    return Ok(crate::compat::cpp_try!(self.graph_.member_access(
                        access,
                        object,
                        name,
                        &self.scratch_
                    )));
                }
            }
            ABI_FACT_EXPRESSION_UNARY => {
                if n == 2 {
                    operand_count = 1;
                }
            }
            ABI_FACT_EXPRESSION_BINARY => {
                if n == 3 {
                    shape = ABI_EXPRESSION_SHAPE_BINARY;
                    operand_count = 2;
                }
            }
            ABI_FACT_EXPRESSION_CONDITIONAL => {
                if n == 3 {
                    code = abi_pack_operation_code(b'q' as i8, b'u' as i8);
                    operand_count = 3;
                    first_operand = operands;
                }
            }
            ABI_FACT_EXPRESSION_CALL if n >= 1 => {
                let mut items = Vec::new();
                let mut i = 0;
                while i < n {
                    let item = crate::compat::cpp_try!(self.reference(
                        &op(i),
                        ABI_FACT_DEFINITION_EXPRESSION,
                        b"expression",
                    ));
                    crate::compat::cpp_try!(vector::push(&mut items, item));
                    i += 1;
                }
                return Ok(crate::compat::cpp_try!(self.graph_.call(&items, false)));
            }
            _ => {}
        }
        if operand_count == 0 {
            return self.fail(
                line,
                crate::compat::cpp_try!(quoted(
                    b"unknown or malformed dependent expression form '",
                    self.text_of(&form),
                    b"'",
                ))
                .as_bytes(),
            );
        }
        if code == 0 {
            code =
                abi_expression_operation_code(self.text_of(&op(0)), op(0).length as usize, shape);
            if code == 0 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(quoted(
                        b"unknown expression operation '",
                        self.text_of(&op(0)),
                        b"'",
                    ))
                    .as_bytes(),
                );
            }
        }
        let mut items = [ABI_NONE; 3];
        let mut i = 0;
        while i < operand_count {
            items[i as usize] = crate::compat::cpp_try!(self.reference(
                &word_at(self.words_from(first_operand), i),
                ABI_FACT_DEFINITION_EXPRESSION,
                b"expression",
            ));
            i += 1;
        }
        Ok(crate::compat::cpp_try!(self.graph_.operation(
            code,
            &items[..operand_count as usize],
            false
        )))
    }

    fn read_context_definition(
        &mut self,
        line: u32,
        words: *const FactWord,
        count: u32,
    ) -> Result<AbiNode, FactReadError> {
        let context_form = classify(self.text_of(&word_at(self.words_from(words), 0))).context_form;
        if context_form == ABI_FACT_CONTEXT_RAW.0 {
            if count != 2 {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"raw context takes one fragment",
                    ))
                    .as_bytes(),
                );
            }
            let fragment =
                crate::compat::cpp_try!(self.string(&word_at(self.words_from(words), 1)));
            return Ok(crate::compat::cpp_try!(
                self.graph_.raw_function_scope(fragment)
            ));
        }
        if context_form == ABI_FACT_CONTEXT_FUNCTION.0 && count >= 2 {
            // The C++ subtracts the word pointers; their addresses give the index.
            let first = ((words.wrapping_add(1).addr() - self.line_words(line).addr())
                / std::mem::size_of::<FactWord>()) as u32;
            let function = crate::compat::cpp_try!(self.function_entity(line, first));
            return Ok(crate::compat::cpp_try!(
                self.graph_.function_scope(function, 0)
            ));
        }
        self.fail(
            line,
            crate::compat::cpp_try!(quoted(
                b"unknown context form '",
                self.text_of(&word_at(self.words_from(words), 0)),
                b"'",
            ))
            .as_bytes(),
        )
    }

    fn read_entity_definition(
        &mut self,
        line: u32,
        words: *const FactWord,
        count: u32,
    ) -> Result<AbiNode, FactReadError> {
        let form = word_at(self.words_from(words), 0);
        let entity_form = classify(self.text_of(&form)).entity_form;
        if (entity_form == ABI_FACT_ENTITY_VARIABLE.0
            || entity_form == ABI_FACT_ENTITY_INTERNAL_VARIABLE.0)
            && count == 2
        {
            let word = word_at(self.words_from(words), 1);
            let name = crate::compat::cpp_try!(self.named_type(line, word.text, word.length));
            if entity_form == ABI_FACT_ENTITY_VARIABLE.0 {
                return Ok(name);
            }
            let data = *self.graph_.node(name);
            return Ok(crate::compat::cpp_try!(self.graph_.name(
                data.a,
                data.b,
                AbiItems::ListOf(name),
                data.c,
                true
            )));
        }
        if entity_form == ABI_FACT_ENTITY_SYMBOL.0 && count == 2 {
            let name = crate::compat::cpp_try!(self.string(&word_at(self.words_from(words), 1)));
            return Ok(crate::compat::cpp_try!(self.graph_.external_symbol(name)));
        }
        if entity_form == ABI_FACT_ENTITY_FUNCTION.0 && count >= 2 {
            // The C++ subtracts the word pointers; their addresses give the index.
            let first = ((words.wrapping_add(1).addr() - self.line_words(line).addr())
                / std::mem::size_of::<FactWord>()) as u32;
            return self.function_entity(line, first);
        }
        self.fail(
            line,
            crate::compat::cpp_try!(quoted(
                b"unknown or malformed entity form '",
                self.text_of(&form),
                b"'",
            ))
            .as_bytes(),
        )
    }

    pub(super) fn local_entity(
        &mut self,
        line: u32,
        context: &FactWord,
        unqualified: AbiNode,
        discriminator: &FactWord,
    ) -> Result<AbiNode, FactReadError> {
        let scope = crate::compat::cpp_try!(self.reference(
            context,
            ABI_FACT_DEFINITION_CONTEXT,
            b"context",
        ));
        let discriminator = crate::compat::cpp_try!(self.index_value(line, discriminator));
        Ok(crate::compat::cpp_try!(self.graph_.name(
            scope,
            unqualified,
            AbiItems::Caller(&[]),
            discriminator,
            false,
        )))
    }

    pub(super) fn closure_entity(
        &mut self,
        line: u32,
        context: &FactWord,
        number: &FactWord,
        signature: *const FactWord,
        count: u32,
    ) -> Result<AbiNode, FactReadError> {
        let scope = crate::compat::cpp_try!(self.reference(
            context,
            ABI_FACT_DEFINITION_CONTEXT,
            b"context",
        ));
        let closure_number = if is_word(self.text_of(number), ABI_FACT_WORD_PLACEHOLDER) {
            0
        } else {
            crate::compat::cpp_try!(self.index_value(line, number)).wrapping_add(1)
        };
        let mut types = Vec::new();
        let mut i = 0;
        while i < count {
            let word = word_at(self.words_from(signature), i);
            let ty =
                crate::compat::cpp_try!(self.compact_type(line, word.text, word.length, None,));
            crate::compat::cpp_try!(vector::push(&mut types, ty));
            i += 1;
        }
        drop_void_parameter(self.graph_, &mut types);
        let name =
            crate::compat::cpp_try!(self.graph_.closure_name(&types, closure_number, false, 0));
        Ok(crate::compat::cpp_try!(self.graph_.name(
            scope,
            name,
            AbiItems::Caller(&[]),
            0,
            false
        )))
    }

    pub(super) fn namespace_path(
        &mut self,
        line: u32,
        names: *const FactWord,
        count: u32,
    ) -> Result<AbiNode, FactReadError> {
        let mut scope = ABI_NONE;
        let mut i = 0;
        while i < count {
            let word = word_at(self.words_from(names), i);
            if self.text_of(&word).contains(&b':') {
                return self.fail(
                    line,
                    crate::compat::cpp_try!(quoted(
                        b"stray ':' in ABI namespace qualifier '",
                        self.text_of(&word),
                        b"'",
                    ))
                    .as_bytes(),
                );
            }
            scope = if i == 0 && is_word(self.text_of(&word), ABI_FACT_WORD_STD) {
                crate::compat::cpp_try!(self.graph_.std_scope())
            } else {
                let name = crate::compat::cpp_try!(self.string(&word));
                crate::compat::cpp_try!(self.graph_.name(
                    scope,
                    name,
                    AbiItems::Caller(&[]),
                    0,
                    false
                ))
            };
            i += 1;
        }
        Ok(scope)
    }
}

use super::abi_fact_reader_cpp::{classify, is_word, word_at};
