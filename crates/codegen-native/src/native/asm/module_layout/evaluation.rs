//! Translation of dev/src/native/asm/module_layout.cpp.
use super::{
    aarch64_assembler_cpp::append_code_padding,
    allocation_cpp::Error,
    asm_model_h::kNoId,
    assembler_h::{Assembler, fits_i8},
    assembly_module_expression_h::{
        ExpressionSymbols, ModuleExpression, ModuleValue, evaluate_module_expression,
    },
    assembly_module_text_h::{ModuleCursor, ModuleError},
    backend_error_h::BackendError,
    internal_error_h::InternalError,
    native_asm_module_layout_h::{Fragment, Kind, ModuleLayout, Section},
    object_file_h::{Binding, ObjectFile, SectionKind, kAbsoluteSection, kUndefinedSection},
    target_model_h::Architecture,
};
use crate::compat::{BadAlloc, vector};

const kModuleByteLimit: u64 = 64 * 1024 * 1024;

struct Evaluator<'a> {
    layout_: &'a mut ModuleLayout,
    out_: &'a ObjectFile,
    section_: u32,
    offset_: u64,
}

impl<'a> Evaluator<'a> {
    fn new(
        layout_: &'a mut ModuleLayout,
        out_: &'a ObjectFile,
        section_: u32,
        offset_: u64,
    ) -> Self {
        Self {
            layout_,
            out_,
            section_,
            offset_,
        }
    }

    fn origin(&mut self, mut value: ModuleValue) -> Result<u64, ModuleError> {
        let from = self.offset_.wrapping_add_signed(self.layout_.shift(
            self.out_,
            self.section_,
            0,
            self.offset_,
        )?);
        if value.positive != kNoId && value.negative == kNoId {
            value.negative = 0;
            self.fold_difference(&mut value)?;
            value.bits = value.bits.wrapping_add(from);
        }
        if value.relocatable() || value.bits < from {
            return Err(Error::from(BackendError::from_cstr(
                c"module origin must advance within its section",
            )?)
            .into());
        }
        Ok(value.bits - from)
    }

    fn fold_absolute(&self, id: &mut u32, bits: &mut u64, subtract: bool) {
        if *id == 0 || *id == kNoId {
            return;
        }
        let symbol = &self.out_.symbols[*id as usize];
        if symbol.section == kAbsoluteSection {
            *bits = bits.wrapping_add(if subtract {
                symbol.value.wrapping_neg()
            } else {
                symbol.value
            });
            *id = kNoId;
        }
    }

    fn anchor(&self, id: u32) -> (u32, u64) {
        if id == 0 {
            (self.section_, self.offset_)
        } else {
            let symbol = &self.out_.symbols[id as usize];
            (symbol.section, symbol.value)
        }
    }
}

impl ExpressionSymbols for Evaluator<'_> {
    fn expression_symbol(
        &mut self,
        _cursor: &mut ModuleCursor<'_>,
    ) -> Result<ModuleValue, ModuleError> {
        Err(Error::from(InternalError::from_cstr(
            c"layout expressions have already been parsed",
            InternalError::kNoLocation,
        )?)
        .into())
    }

    fn fold_difference(&mut self, value: &mut ModuleValue) -> Result<(), ModuleError> {
        self.fold_absolute(&mut value.positive, &mut value.bits, false);
        self.fold_absolute(&mut value.negative, &mut value.bits, true);
        if value.positive == kNoId || value.negative == kNoId {
            return Ok(());
        }
        let plus = self.anchor(value.positive);
        let minus = self.anchor(value.negative);
        if plus.0 == minus.0 && plus.0 != kUndefinedSection && plus.0 < kAbsoluteSection {
            value.bits = value.bits.wrapping_add(plus.1.wrapping_sub(minus.1));
            if !self.layout_.fixed_ {
                value.bits = value
                    .bits
                    .wrapping_add_signed(self.layout_.shift(self.out_, plus.0, minus.1, plus.1)?);
            }
            value.positive = kNoId;
            value.negative = kNoId;
        }
        Ok(())
    }
}

impl Section {
    fn boundary(&self, offset: u64) -> usize {
        self.fragments
            .partition_point(|fragment| fragment.offset < offset)
    }

    fn subtotal(&self, mut count: usize) -> i64 {
        let mut result = 0;
        while count != 0 {
            result += self.deltas[count];
            count &= count - 1;
        }
        result
    }

    fn complete(&mut self, mut index: usize, size: u64) {
        self.fragments[index].size = size;
        self.unresolved.erase_key(&index);
        let delta = size as i64 - i64::from(self.fragments[index].original_size);
        index += 1;
        while index < self.deltas.len() {
            self.deltas[index] += delta;
            index += index.isolate_lowest_one();
        }
    }
}

impl ModuleLayout {
    pub(super) fn crosses(&self, section: u32, from: u64, to: u64) -> bool {
        let found = self.sections_.find_ref(&section);
        !self.fixed_ && found.is_some_and(|layout| layout.boundary(from) != layout.boundary(to))
    }

    pub(super) fn append(&mut self, section: u32, fragment: Fragment) -> Result<(), BadAlloc> {
        let state = self.sections_.subscript_default(section)?;
        let index = state.fragments.len();
        vector::push(&mut state.fragments, fragment)?;
        if self.live_expressions_ {
            if state.deltas.is_empty() {
                vector::push(&mut state.deltas, 0)?;
            }
            let node = index + 1;
            let first = node & (node - 1);
            let delta = state.subtotal(index) - state.subtotal(first);
            vector::push(&mut state.deltas, delta)?;
            state.unresolved.insert_end_with(index, || Ok(()))?;
        }
        Ok(())
    }

    pub(super) fn fold_for_expansion(
        &mut self,
        out: &ObjectFile,
        value: &mut ModuleValue,
        section: u32,
        offset: u64,
    ) -> Result<(), ModuleError> {
        Evaluator::new(self, out, section, offset).fold_difference(value)
    }

    pub(super) fn record_labels(
        &mut self,
        section: u32,
        assembler: &Assembler,
    ) -> Result<bool, BadAlloc> {
        assembler.record_label_references(&mut self.sections_.subscript_default(section)?.labels)
    }

    pub(super) fn record_word_instruction(
        &mut self,
        section: u32,
        offset: u64,
    ) -> Result<(), BadAlloc> {
        vector::push(
            &mut self.sections_.find_mut(&section).unwrap().word_instructions,
            offset,
        )
    }

    fn shift(
        &mut self,
        out: &ObjectFile,
        section: u32,
        from: u64,
        to: u64,
    ) -> Result<i64, ModuleError> {
        let Some(layout) = self.sections_.find_ref(&section).filter(|_| from != to) else {
            return Ok(0);
        };
        let first = layout.boundary(from.min(to));
        let end = layout.boundary(from.max(to));
        while let Some(index) = self
            .sections_
            .find_ref(&section)
            .unwrap()
            .unresolved
            .lower_bound_key(&first)
            .filter(|&index| index < end)
        {
            self.resolve(out, section, index)?;
        }
        let layout = self.sections_.find_ref(&section).unwrap();
        let delta = layout.subtotal(end) - layout.subtotal(first);
        Ok(if from < to { delta } else { -delta })
    }

    fn resolve(&mut self, out: &ObjectFile, section: u32, index: usize) -> Result<(), ModuleError> {
        let fragment = &mut self.sections_.find_mut(&section).unwrap().fragments[index];
        if fragment.visiting {
            return Err(
                Error::from(BackendError::from_cstr(c"cyclic module section layout")?).into(),
            );
        }
        self.depth_ += 1;
        if self.depth_ > 1024 {
            return Err(Error::from(BackendError::from_cstr(
                c"module section layout dependency depth exceeds limit",
            )?)
            .into());
        }
        fragment.visiting = true;
        let kind = fragment.kind;
        let offset = fragment.offset;
        let size = if kind == Kind::Jump {
            if fragment.short_jump {
                2
            } else {
                u64::from(fragment.original_size)
            }
        } else if kind == Kind::Align {
            let alignment = fragment.alignment;
            let maximum = fragment.maximum;
            let at = offset.wrapping_add_signed(self.shift(out, section, 0, offset)?);
            let padding = at.wrapping_neg() & (alignment - 1);
            if padding <= maximum { padding } else { 0 }
        } else {
            // A recursive demand for this index stops at visiting. Keep the plan
            // locally owned during replay and restore it even if replay fails.
            let expression = std::mem::take(&mut fragment.expression);
            let value = evaluate_module_expression(
                &expression,
                &mut Evaluator::new(self, out, section, offset),
            );
            self.sections_.find_mut(&section).unwrap().fragments[index].expression = expression;
            let value = value?;
            if kind == Kind::Origin {
                Evaluator::new(self, out, section, offset).origin(value)?
            } else if !value.relocatable() {
                value.bits
            } else {
                return Err(Error::from(BackendError::from_cstr(
                    c"module space requires an absolute expression",
                )?)
                .into());
            }
        };
        if size > kModuleByteLimit {
            return Err(Error::from(BackendError::from_cstr(
                c"module section exceeds the byte limit",
            )?)
            .into());
        }
        let layout = self.sections_.find_mut(&section).unwrap();
        layout.complete(index, size);
        layout.fragments[index].visiting = false;
        self.depth_ -= 1;
        Ok(())
    }

    fn jump_displacement(
        out: &ObjectFile,
        id: u32,
        layout: &Section,
        fragment: &Fragment,
        origin: u64,
    ) -> i64 {
        let relocation = &out.sections[id as usize].relocations[fragment.jump_relocation as usize];
        let target = out.symbols[relocation.symbol as usize].value;
        let destination = target.wrapping_add_signed(layout.subtotal(layout.boundary(target)));
        destination
            .wrapping_sub(origin.wrapping_add(fragment.size))
            .wrapping_add_signed(relocation.addend)
            .wrapping_add(4) as i64
    }

    fn widen_jumps(out: &ObjectFile, id: u32, layout: &mut Section) -> bool {
        let mut changed = false;
        let mut delta = 0;
        for i in 0..layout.fragments.len() {
            let fragment = &layout.fragments[i];
            if fragment.short_jump
                && !fits_i8(Self::jump_displacement(
                    out,
                    id,
                    layout,
                    fragment,
                    fragment.offset.wrapping_add_signed(delta),
                ))
            {
                layout.fragments[i].short_jump = false;
                changed = true;
            }
            let fragment = &layout.fragments[i];
            delta += fragment.size as i64 - i64::from(fragment.original_size);
        }
        changed
    }

    fn materialize(&self, out: &mut ObjectFile, id: u32, layout: &Section) -> Result<(), Error> {
        let section = &out.sections[id as usize];
        let size = section
            .size
            .wrapping_add_signed(*layout.prefix.last().unwrap());
        if size > kModuleByteLimit {
            return Err(BackendError::from_cstr(c"module section exceeds the byte limit")?.into());
        }
        let mut folded_jumps = Vec::new();
        if !layout.fragments.is_empty() && section.kind != SectionKind::Bss {
            let mut bytes = Vec::new();
            vector::reserve(&mut bytes, size as usize)?;
            {
                let mut code = Assembler::over(&mut bytes);
                let mut first = 0;
                for fragment in &layout.fragments {
                    let offset = fragment.offset as usize;
                    let end = offset + usize::from(fragment.original_size);
                    vector::insert_copy(code.code(), &section.bytes[first..offset])?;
                    if fragment.kind == Kind::Jump {
                        let displacement = if fragment.local_jump {
                            Self::jump_displacement(
                                out,
                                id,
                                layout,
                                fragment,
                                u64::from(code.size()),
                            )
                        } else {
                            i64::MAX
                        };
                        if i32::try_from(displacement).is_ok() {
                            code.byte(if fragment.short_jump { 0xeb } else { 0xe9 })?;
                            code.imm(displacement, (fragment.size - 1) as u32)?;
                            vector::push(&mut folded_jumps, fragment.jump_relocation)?;
                        } else {
                            vector::insert_copy(code.code(), &section.bytes[offset..end])?;
                        }
                    } else if fragment.fill < 0 && out.architecture == Architecture::AArch64 {
                        append_code_padding(code.code(), fragment.size)?;
                    } else if fragment.fill < 0 {
                        code.nops(fragment.size as u32)?;
                    } else {
                        let end = code.code().len() + fragment.size as usize;
                        vector::resize(code.code(), end, fragment.fill as u8)?;
                    }
                    first = end;
                }
                vector::insert_copy(code.code(), &section.bytes[first..])?;
                vector::swap(code.code(), &mut out.sections[id as usize].bytes);
            }
        }
        let section = &mut out.sections[id as usize];
        section.size = size;
        if !folded_jumps.is_empty() {
            let mut next = 0;
            let mut removed = 0;
            for i in 0..section.relocations.len() {
                if folded_jumps.get(removed) == Some(&(i as u32)) {
                    removed += 1;
                } else {
                    section.relocations[next] = section.relocations[i];
                    next += 1;
                }
            }
            section.relocations.truncate(next);
        }
        for relocation in &mut section.relocations {
            relocation.offset = self.position(id, relocation.offset);
        }
        for reference in &layout.labels {
            let displacement = self
                .position(id, u64::from(reference.target))
                .wrapping_sub(self.position(id, u64::from(reference.base)))
                as i64;
            if (reference.size == 1 && !fits_i8(displacement))
                || (reference.size == 2 && displacement != i64::from(displacement as i16))
            {
                return Err(BackendError::from_cstr(
                    c"short local branch is out of range after module layout",
                )?
                .into());
            }
            let offset = self.position(id, u64::from(reference.offset)) as usize;
            for i in 0..usize::from(reference.size) {
                section.bytes[offset + i] = (displacement as u64 >> (8 * i)) as u8;
            }
        }
        Ok(())
    }

    pub(super) fn finish(&mut self, out: &mut ObjectFile) -> Result<(), ModuleError> {
        if self.sections_.is_empty() {
            return Ok(());
        }
        let mut next = 0;
        while let Some(id) = self.sections_.lower_bound_key(&next) {
            for fragment in &mut self.sections_.find_mut(&id).unwrap().fragments {
                if fragment.kind == Kind::Jump {
                    let relocation =
                        &out.sections[id as usize].relocations[fragment.jump_relocation as usize];
                    let target = &out.symbols[relocation.symbol as usize];
                    fragment.local_jump = target.section == id && target.binding == Binding::Local;
                    fragment.short_jump = fragment.local_jump;
                }
            }
            next = id + 1;
        }
        loop {
            let mut next = 0;
            while let Some(id) = self.sections_.lower_bound_key(&next) {
                let layout = self.sections_.find_mut(&id).unwrap();
                if !self.live_expressions_ {
                    vector::assign(&mut layout.deltas, layout.fragments.len() + 1, 0)?;
                    for i in 0..layout.fragments.len() {
                        layout
                            .unresolved
                            .insert_end_with(i, || Ok::<_, BadAlloc>(()))?;
                    }
                }
                next = id + 1;
            }
            let mut next = 0;
            while let Some(id) = self.sections_.lower_bound_key(&next) {
                while let Some(index) = self
                    .sections_
                    .find_ref(&id)
                    .unwrap()
                    .unresolved
                    .lower_bound_key(&0)
                {
                    self.resolve(out, id, index)?;
                }
                next = id + 1;
            }
            let mut widened = false;
            let mut next = 0;
            while let Some(id) = self.sections_.lower_bound_key(&next) {
                widened |= Self::widen_jumps(out, id, self.sections_.find_mut(&id).unwrap());
                next = id + 1;
            }
            if !widened {
                break;
            }
        }
        let mut next = 0;
        while let Some(id) = self.sections_.lower_bound_key(&next) {
            let layout = self.sections_.find_mut(&id).unwrap();
            vector::reserve(&mut layout.prefix, layout.fragments.len() + 1)?;
            vector::push(&mut layout.prefix, 0)?;
            for fragment in &layout.fragments {
                let sum = layout.prefix.last().unwrap() + fragment.size as i64
                    - i64::from(fragment.original_size);
                vector::push(&mut layout.prefix, sum)?;
            }
            let layout = self.sections_.find_ref(&id).unwrap();
            for &site in &layout.word_instructions {
                if self.position(id, site) & 3 != 0 {
                    return Err(Error::from(BackendError::from_cstr(
                        c"AArch64 instruction is not word aligned after module layout",
                    )?)
                    .into());
                }
            }
            self.materialize(out, id, layout)?;
            next = id + 1;
        }
        self.fixed_ = true;
        for symbol in &mut out.symbols {
            symbol.value = self.position(symbol.section, symbol.value);
        }
        for span in &mut out.assembly_strings {
            span.offset = self.position(span.section, span.offset);
        }
        Ok(())
    }

    pub(super) fn position(&self, section: u32, old: u64) -> u64 {
        self.sections_.find_ref(&section).map_or(old, |layout| {
            old.wrapping_add_signed(layout.prefix[layout.boundary(old)])
        })
    }

    pub(super) fn evaluate_fixed(
        &mut self,
        out: &ObjectFile,
        expression: &ModuleExpression,
        section: u32,
        offset: u64,
    ) -> Result<ModuleValue, ModuleError> {
        evaluate_module_expression(expression, &mut Evaluator::new(self, out, section, offset))
    }
}
