//! Translation of dev/src/asm/module_macros.cpp.
use super::assembly_module_expand_h::{
    Bindings, Formal, Macro, ModuleExpander, Output, module_arguments, module_macro_name,
    substitute_module,
};
use super::assembly_module_text_h::{
    ModuleCursor, ModuleError, ModuleLine, module_lines, module_slice,
};
use crate::compat::{byte_string::ByteString, shared::Shared, vector};
use std::cell::RefCell;

impl ModuleExpander {
    pub(super) fn define(
        &mut self,
        declaration: &ModuleLine,
        input: &[ModuleLine],
        first: usize,
        last: usize,
    ) -> Result<(), ModuleError> {
        let mut cursor = ModuleCursor::new(declaration);
        cursor.word()?;
        let name = module_macro_name(cursor.word()?);
        if !self.macros_.find(name.as_bytes()).is_null() {
            return Err(cursor.fail_literal(b"macro is already defined"));
        }
        let mut handle = Shared::try_new_with(|| Ok::<_, ModuleError>(Macro::default()))?;
        let macro_ = handle.get_mut().unwrap();
        cursor.take(b',');
        for part in &module_arguments(declaration, cursor.position(), None, self.dialect_)? {
            let mut formal = ModuleCursor::new(part);
            let defaults = Formal::default();
            let mut entry = Formal {
                name: formal.word()?,
                ..defaults
            };
            for prior in &macro_.formals {
                if prior.name.as_bytes() == entry.name.as_bytes() || prior.variable {
                    return Err(formal.fail_literal(b"duplicate formal or non-final vararg"));
                }
            }
            if formal.take(b':') {
                let kind = formal.word()?;
                entry.required = kind.as_bytes() == b"req";
                entry.variable = kind.as_bytes() == b"vararg";
                if !entry.required && !entry.variable {
                    return Err(formal.fail_literal(b"unknown macro parameter qualifier"));
                }
            }
            if formal.take(b'=') {
                entry.fallback = module_slice(
                    part,
                    formal.position(),
                    part.text.len() as u32 - formal.position(),
                )?;
                formal.rest()?;
                if entry.required || entry.variable {
                    return Err(
                        formal.fail_literal(b"qualified macro parameter cannot have a default")
                    );
                }
            }
            formal.finish()?;
            vector::push(&mut macro_.formals, entry)?;
        }
        for line in &input[first..last] {
            self.account(line.text.len() as u64 + 1, line)?;
        }
        macro_.body = ModuleLine::copy_range(&input[first..last])?;
        self.macros_.set(name.as_bytes(), &handle)?;
        Ok(())
    }

    pub(super) fn invoke(
        &mut self,
        invocation: &ModuleLine,
        first: u32,
        handle: Shared<Macro>,
        output: &mut Output<'_>,
        depth: u32,
    ) -> Result<(), ModuleError> {
        let macro_ = handle.get().unwrap();
        let mut starts = Vec::new();
        let arguments = module_arguments(invocation, first, Some(&mut starts), self.dialect_)?;
        let mut bindings = Bindings::new();
        let mut next = 0;
        let mut keywords = false;
        let mut i = 0;
        while i < arguments.len() {
            let mut value = arguments[i].copy()?;
            let mut index = next;
            if let Some(equal) = value.text.as_bytes().iter().position(|&c| c == b'=') {
                let mut name = ByteString::from_bytes(&value.text.as_bytes()[..equal])?;
                while matches!(name.as_bytes().last(), Some(b' ' | b'\t')) {
                    name.erase_suffix(name.len() - 1);
                }
                let found = macro_
                    .formals
                    .iter()
                    .position(|formal| formal.name.as_bytes() == name.as_bytes());
                if let Some(found) = found {
                    keywords = true;
                    index = found;
                    value = module_slice(
                        &value,
                        (equal + 1) as u32,
                        (value.text.len() - equal - 1) as u32,
                    )?;
                } else if value
                    .text
                    .as_bytes()
                    .iter()
                    .position(|&c| !c.is_ascii_alphanumeric() && c != b'_')
                    == Some(equal)
                {
                    return Err(ModuleError::assembly(
                        b"unknown macro keyword",
                        invocation.line,
                        first.wrapping_add(1),
                    ));
                }
            } else if keywords {
                return Err(ModuleError::assembly(
                    b"positional macro argument after keyword",
                    invocation.line,
                    first.wrapping_add(1),
                ));
            }
            if index >= macro_.formals.len() {
                return Err(ModuleError::assembly(
                    b"too many macro arguments",
                    invocation.line,
                    first.wrapping_add(1),
                ));
            }
            let formal = &macro_.formals[index];
            if formal.variable {
                let mut begin = starts[i];
                if keywords {
                    let mut raw = ModuleCursor::new(invocation);
                    raw.advance(begin);
                    raw.word()?;
                    if !raw.take(b'=') {
                        return Err(raw.fail_literal(b"expected macro keyword assignment"));
                    }
                    begin = raw.position();
                }
                value = module_slice(invocation, begin, invocation.text.len() as u32 - begin)?;
                i = arguments.len() - 1;
            }
            let name = formal.name.as_bytes();
            if !bindings.emplace_with(name, || {
                let key = ByteString::from_bytes(name)?;
                Ok::<_, ModuleError>((RefCell::new(value), key))
            })? {
                return Err(ModuleError::assembly(
                    b"duplicate macro argument",
                    invocation.line,
                    first.wrapping_add(1),
                ));
            }
            next = index + 1;
            i += 1;
        }
        for formal in &macro_.formals {
            let name = formal.name.as_bytes();
            let bound = match bindings.find_ref(&name) {
                Some(bound) => bound,
                None => {
                    bindings.emplace_with(name, || {
                        let key = ByteString::from_bytes(name)?;
                        Ok::<_, ModuleError>((RefCell::new(formal.fallback.copy()?), key))
                    })?;
                    bindings.find_ref(&name).unwrap()
                }
            };
            let mut value = bound.0.borrow_mut();
            if value.text.is_empty() && formal.required {
                return Err(ModuleError::assembly(
                    b"missing required macro argument",
                    invocation.line,
                    first.wrapping_add(1),
                ));
            }
            if value.text.is_empty() {
                value.assign(&formal.fallback)?;
            }
        }
        // g++ evaluates the iteration argument before the unique argument.
        let iteration = macro_.executions.get();
        macro_.executions.set(iteration.wrapping_add(1));
        let unique = self.budget_.unique.get();
        self.budget_.unique.set(unique.wrapping_add(1));
        self.substituted(&macro_.body, &bindings, unique, iteration, output, depth)?;
        Ok(())
    }

    fn substituted(
        &mut self,
        body: &[ModuleLine],
        bindings: &Bindings<'_>,
        unique: u64,
        iteration: u64,
        output: &mut Output<'_>,
        depth: u32,
    ) -> Result<bool, ModuleError> {
        let mut expanded = Vec::new();
        for line in body {
            let result = substitute_module(line, bindings, unique, iteration)?;
            self.account(result.text.len() as u64 + 1, line)?;
            // The C++ range variable is a copy from the live temporary vector.
            for original in
                &module_lines(&result.text, &result.symbols, &result.labels, self.dialect_)?
            {
                let mut item = original.copy()?;
                item.line = line.line;
                vector::push(&mut expanded, item)?;
            }
        }
        self.range(&expanded, 0, expanded.len(), output, depth)
    }

    pub(super) fn repeat(
        &mut self,
        kind: &[u8],
        declaration: &ModuleLine,
        body: &[ModuleLine],
        output: &mut Output<'_>,
        depth: u32,
    ) -> Result<(), ModuleError> {
        let mut cursor = ModuleCursor::new(declaration);
        cursor.word()?;
        let mut count;
        let mut name = ByteString::new();
        let mut values = Vec::new();
        let repetition = matches!(kind, b".rept" | b".rep");
        if repetition {
            count = self.expression(declaration, cursor.position(), output)?;
            if (count as i64) < 0 {
                count = 0;
            }
        } else {
            name = cursor.word()?;
            if !cursor.take(b',') {
                return Err(cursor.fail_literal(b"iteration requires a parameter and values"));
            }
            values = module_arguments(declaration, cursor.position(), None, self.dialect_)?;
            if kind == b".irpc" {
                if values.len() > 1 {
                    return Err(cursor.fail_literal(b"character iteration requires one string"));
                }
                let text = match values.first() {
                    None => ModuleLine::default(),
                    Some(first) => first.copy()?,
                };
                values.clear();
                for i in 0..text.text.len() {
                    vector::push(&mut values, module_slice(&text, i as u32, 1)?)?;
                }
            }
            if values.is_empty() {
                vector::push(&mut values, ModuleLine::default())?;
            }
            count = values.len() as u64;
        }
        if count > 1000000 || count > 1000000u64.wrapping_sub(self.budget_.work.get()) {
            return Err(cursor.fail_literal(b"module repetition exceeds work limit"));
        }
        for i in 0..count {
            self.budget_
                .work
                .set(self.budget_.work.get().wrapping_add(1));
            if repetition {
                if self.range(body, 0, body.len(), output, depth)? {
                    return Ok(());
                }
            } else {
                let mut bindings = Bindings::new();
                bindings.emplace_with(name.as_bytes(), || {
                    let key = ByteString::from_bytes(name.as_bytes())?;
                    Ok::<_, ModuleError>((RefCell::new(values[i as usize].copy()?), key))
                })?;
                if self.substituted(body, &bindings, self.budget_.unique.get(), i, output, depth)? {
                    return Ok(());
                }
            }
        }
        Ok(())
    }
}
