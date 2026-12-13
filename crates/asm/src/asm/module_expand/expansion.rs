//! Translation of dev/src/asm/module_expand.cpp.
use super::assembly_module_expand_h::{ModuleExpander, module_condition};
use super::assembly_module_text_h::{ModuleCursor, ModuleError, ModuleLine};
use crate::compat::{byte_string::ByteString, vector};

use super::asm_model_h::Dialect;
use super::asm_registers_h::{parse_aarch64_register, parse_register};
use super::assembly_module_expand_h::{ExpansionLayout, Output};
use super::assembly_module_expression_h::{
    ExpressionSymbols, ModuleValue, evaluate_module_expression, module_expression,
    parse_module_expression,
};
use super::assembly_persistent_map_h::PersistentMap;

struct ExpansionConstants<'a> {
    values_: &'a PersistentMap<u64>,
}

impl<'a> ExpansionConstants<'a> {
    fn new(values: &'a PersistentMap<u64>) -> Self {
        Self { values_: values }
    }
}

impl ExpressionSymbols for ExpansionConstants<'_> {
    fn expression_symbol(
        &mut self,
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<ModuleValue, ModuleError> {
        if let Some(typed) = cursor.symbol_use() {
            cursor.advance(typed.count);
        } else if let Some(found) = self.values_.lookup(cursor.word()?.as_bytes()) {
            return Ok(ModuleValue::new(*found));
        }
        let defaults = ModuleValue::default();
        let unknown = ModuleValue {
            positive: 0,
            ..defaults
        };
        Ok(unknown)
    }

    fn fold_difference(&mut self, _value: &mut ModuleValue) -> Result<(), ModuleError> {
        Ok(())
    }
}

fn r#loop(name: &[u8]) -> bool {
    matches!(name, b".rept" | b".rep" | b".irp" | b".irpc")
}

fn head(line: &ModuleLine) -> Result<ByteString, ModuleError> {
    let mut cursor = ModuleCursor::new(line);
    cursor.space();
    if cursor.end() || line.text.as_bytes()[cursor.position() as usize] == b'\\' {
        return Ok(ByteString::new());
    }
    cursor.word()
}

pub fn module_macro_name(mut name: ByteString) -> ByteString {
    for c in name.as_mut_bytes() {
        if c.is_ascii_uppercase() {
            *c += b'a' - b'A';
        }
    }
    name
}

pub fn module_block_end(
    input: &[ModuleLine],
    first: usize,
    last: usize,
) -> Result<usize, ModuleError> {
    let mut closing = Vec::new();
    for (i, line) in input.iter().enumerate().take(last).skip(first) {
        let name = head(line)?;
        let name = name.as_bytes();
        if name == b".macro" {
            vector::push(&mut closing, ByteString::from_bytes(b".endm")?)?;
        } else if r#loop(name) {
            vector::push(&mut closing, ByteString::from_bytes(b".endr")?)?;
        } else if matches!(name, b".endm" | b".endr") {
            if closing.last().is_none_or(|end| end.as_bytes() != name) {
                return Err(ModuleError::assembly(
                    b"mismatched module expansion block",
                    input[i].line,
                    1,
                ));
            }
            closing.pop();
            if closing.is_empty() {
                return Ok(i);
            }
        }
        if closing.len() > 64 {
            return Err(ModuleError::assembly(
                b"module block nesting exceeds limit",
                input[i].line,
                1,
            ));
        }
    }
    Err(ModuleError::assembly(
        b"unterminated module expansion block",
        input[first].line,
        1,
    ))
}

impl ModuleExpander {
    pub fn expand(
        &mut self,
        input: &[ModuleLine],
        layout: Option<&mut dyn ExpansionLayout>,
    ) -> Result<Vec<ModuleLine>, ModuleError> {
        let mut result = Output {
            lines: Vec::new(),
            layout,
        };
        for line in input {
            self.account(line.text.len() as u64 + 1, line)?;
        }
        if self.range(input, 0, input.len(), &mut result, 0)? {
            return Err(ModuleError::assembly(
                b".exitm outside macro expansion",
                1,
                1,
            ));
        }
        Ok(result.lines)
    }

    pub(super) fn account(&self, bytes: u64, line: &ModuleLine) -> Result<(), ModuleError> {
        const LIMIT: u64 = 64 * 1024 * 1024;
        if bytes > LIMIT || self.budget_.bytes.get() > LIMIT - bytes {
            return Err(ModuleError::assembly(
                b"module expansion exceeds byte budget",
                line.line,
                1,
            ));
        }
        self.budget_.bytes.set(self.budget_.bytes.get() + bytes);
        Ok(())
    }

    fn emit(&self, line: ModuleLine, output: &mut Output<'_>) -> Result<(), ModuleError> {
        self.account(line.text.len() as u64 + 1, &line)?;
        if let Some(layout) = &mut output.layout {
            layout.emit_expanded(&line)
        } else {
            Ok(vector::push(&mut output.lines, line)?)
        }
    }

    pub(super) fn expression(
        &self,
        line: &ModuleLine,
        first: u32,
        output: &mut Output<'_>,
    ) -> Result<u64, ModuleError> {
        if let Some(layout) = &mut output.layout {
            return layout.expansion_expression(line, first);
        }
        let mut constants = ExpansionConstants::new(&self.constants_);
        module_expression(line, first, Some(&mut constants))
    }

    fn assignment(
        &mut self,
        name: &[u8],
        cursor: &mut ModuleCursor<'_>,
        line: &mut ModuleLine,
    ) -> Result<(), ModuleError> {
        if name == b"." {
            return Ok(());
        }
        if cursor.take(b'%') {
            let spelling = cursor.word()?;
            if !parse_register(
                spelling.as_bytes(),
                spelling.len(),
                &mut line.register_assignment,
            ) {
                return Err(cursor.fail(&ByteString::concat(
                    b"unknown register in assembly alias: ",
                    spelling.as_bytes(),
                )?));
            }
        } else if cursor.current(0).is_ascii_alphabetic() || cursor.current(0) == b'_' {
            let mut reference = *cursor;
            if let Some(alias) = self.registers_.lookup(reference.word()?.as_bytes()) {
                line.register_assignment = *alias;
                cursor.advance(reference.position().wrapping_sub(cursor.position()));
            }
        }
        if line.register_assignment.bits != 0 {
            cursor.finish()?;
            self.constants_.erase(name)?;
            self.registers_.set(name, &line.register_assignment)?;
            return Ok(());
        }
        self.registers_.erase(name)?;
        let mut constants = ExpansionConstants::new(&self.constants_);
        let plan = parse_module_expression(cursor, &mut constants)?;
        cursor.finish()?;
        if plan.has_symbols {
            self.constants_.erase(name)?;
            return Ok(());
        }
        line.absolute_assignment = true;
        line.assignment = evaluate_module_expression(&plan, &mut constants)?.bits;
        self.constants_.set(name, &line.assignment)?;
        Ok(())
    }

    pub(super) fn range(
        &mut self,
        input: &[ModuleLine],
        first: usize,
        last: usize,
        output: &mut Output<'_>,
        depth: u32,
    ) -> Result<bool, ModuleError> {
        if depth > 64 {
            return Err(ModuleError::assembly(
                b"module expansion nesting exceeds limit",
                1,
                1,
            ));
        }
        let mut i = first;
        while i < last {
            let line = &input[i];
            let work = self.budget_.work.get().wrapping_add(1);
            self.budget_.work.set(work);
            if work > 1000000 {
                return Err(ModuleError::assembly(
                    b"module expansion work exceeds limit",
                    line.line,
                    1,
                ));
            }
            let mut cursor = ModuleCursor::new(line);
            let name = cursor.word()?;
            match name.as_bytes() {
                kind if kind == b".macro" || r#loop(kind) => {
                    let end = module_block_end(input, i, last)?;
                    if name.as_bytes() == b".macro" {
                        self.define(line, input, i + 1, end)?;
                    } else {
                        self.repeat(
                            name.as_bytes(),
                            line,
                            &ModuleLine::copy_range(&input[i + 1..end])?,
                            output,
                            depth + 1,
                        )?;
                    }
                    i = end;
                }
                kind if kind.starts_with(b".if") => {
                    let (mut taken, mut after_else) = (false, false);
                    let evaluate = |constants: &PersistentMap<u64>,
                                    kind: &[u8],
                                    position: &mut ModuleCursor<'_>,
                                    part: &ModuleLine,
                                    output: &mut Output<'_>| {
                        if let Some(layout) = &mut output.layout {
                            layout.expansion_condition(kind, part, position.position())
                        } else {
                            module_condition(
                                kind,
                                position,
                                part,
                                &mut ExpansionConstants::new(constants),
                            )
                        }
                    };
                    let mut enabled = if matches!(kind, b".ifdef" | b".ifndef") {
                        let symbol = cursor.word()?;
                        cursor.finish()?;
                        let symbol = symbol.as_bytes();
                        let defined = self.constants_.lookup(symbol).is_some()
                            || self.registers_.lookup(symbol).is_some()
                            || output
                                .layout
                                .as_deref()
                                .is_some_and(|layout| layout.expansion_defined(symbol));
                        defined == (kind == b".ifdef")
                    } else {
                        evaluate(&self.constants_, kind, &mut cursor, line, output)?
                    };
                    let mut begin = i + 1;
                    let mut nested = 0;
                    let mut closed = false;
                    let mut j = begin;
                    while j < last {
                        let mut branch = ModuleCursor::new(&input[j]);
                        let part = head(&input[j])?;
                        let part = part.as_bytes();
                        if part.is_empty() {
                            j += 1;
                            continue;
                        }
                        branch.word()?;
                        if part == b".macro" || r#loop(part) {
                            j = module_block_end(input, j, last)? + 1;
                            continue;
                        }
                        if part.starts_with(b".if") {
                            nested += 1;
                            if nested > 64 {
                                return Err(branch
                                    .fail_literal(b"module conditional nesting exceeds limit"));
                            }
                        } else if part == b".endif" && nested != 0 {
                            nested -= 1;
                        } else if nested == 0 && matches!(part, b".else" | b".elseif" | b".endif") {
                            if enabled && !taken {
                                if self.range(input, begin, j, output, depth + 1)? {
                                    return Ok(true);
                                }
                                taken = true;
                            }
                            if part == b".endif" {
                                branch.finish()?;
                                i = j;
                                closed = true;
                                break;
                            }
                            if after_else {
                                return Err(branch.fail_literal(b"conditional branch after .else"));
                            }
                            after_else = part == b".else";
                            if after_else {
                                branch.finish()?;
                                enabled = true;
                            } else {
                                enabled = !taken
                                    && evaluate(
                                        &self.constants_,
                                        b".if",
                                        &mut branch,
                                        &input[j],
                                        output,
                                    )?;
                            }
                            begin = j + 1;
                        }
                        j += 1;
                    }
                    if !closed {
                        return Err(cursor.fail_literal(b"unterminated module conditional"));
                    }
                }
                b".endm" | b".endr" | b".else" | b".elseif" | b".endif" => {
                    return Err(cursor.fail_literal(b"unmatched module expansion directive"));
                }
                b".exitm" => {
                    cursor.finish()?;
                    return Ok(true);
                }
                b".purgem" => {
                    if !self
                        .macros_
                        .erase(module_macro_name(cursor.word()?).as_bytes())?
                    {
                        return Err(cursor.fail_literal(b"cannot purge an undefined macro"));
                    }
                    cursor.finish()?;
                }
                b".error" => {
                    let message = cursor.quoted()?;
                    return Err(cursor.fail(&message));
                }
                _ => {
                    // The frozen const lvalue is copied into the by-value name parameter.
                    let spelling = ByteString::from_bytes(name.as_bytes())?;
                    let macro_ = self.macros_.find(module_macro_name(spelling).as_bytes());
                    if !macro_.is_null() && !cursor.take(b':') {
                        self.invoke(line, cursor.position(), macro_, output, depth + 1)?;
                    } else {
                        let mut emitted = line.copy()?;
                        let name = name.as_bytes();
                        if matches!(name, b".set" | b".equ") {
                            let symbol = cursor.word()?;
                            if cursor.take(b',') {
                                self.assignment(symbol.as_bytes(), &mut cursor, &mut emitted)?;
                            }
                        } else if cursor.take(b'=') {
                            self.assignment(name, &mut cursor, &mut emitted)?;
                        } else if self.dialect_ == Dialect::AArch64 && name == b".unreq" {
                            self.registers_.erase(cursor.word()?.as_bytes())?;
                            cursor.finish()?;
                        } else if self.dialect_ == Dialect::AArch64
                            && cursor.starts_with(b".req")
                            && cursor.word()?.as_bytes() == b".req"
                        {
                            let spelling = cursor.word()?;
                            let reg = &mut emitted.register_assignment;
                            if let Some(prior) = self.registers_.lookup(spelling.as_bytes()) {
                                *reg = *prior;
                            } else if !parse_aarch64_register(
                                spelling.as_bytes(),
                                spelling.len(),
                                reg,
                            ) {
                                return Err(cursor.fail(&ByteString::concat(
                                    b"unknown AArch64 register in alias: ",
                                    spelling.as_bytes(),
                                )?));
                            }
                            cursor.finish()?;
                            self.registers_.set(name, reg)?;
                        }
                        self.emit(emitted, output)?;
                    }
                }
            }
            i += 1;
        }
        Ok(false)
    }
}
