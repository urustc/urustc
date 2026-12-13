//! Translation of dev/src/native/asm/module_layout.h.
use super::{assembler_h::CodeLabelReference, assembly_module_expression_h::ModuleExpression};
use crate::compat::ordered_map::OrderedMap;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Kind {
    Space,
    Align,
    Origin,
    Jump,
}

pub(super) struct Fragment {
    pub(super) offset: u64,
    pub(super) kind: Kind,
    pub(super) fill: i16,
    pub(super) alignment: u64,
    pub(super) maximum: u64,
    pub(super) expression: ModuleExpression,
    pub(super) size: u64,
    pub(super) jump_relocation: u32,
    pub(super) original_size: u8,
    pub(super) local_jump: bool,
    pub(super) short_jump: bool,
    pub(super) visiting: bool,
}

impl Fragment {
    pub(super) fn align(offset: u64, fill: i16, alignment: u64, maximum: u64) -> Self {
        Self {
            alignment,
            maximum,
            ..Self::expression(offset, Kind::Align, fill, ModuleExpression::default())
        }
    }

    pub(super) fn expression(
        offset: u64,
        kind: Kind,
        fill: i16,
        expression: ModuleExpression,
    ) -> Self {
        Self {
            offset,
            kind,
            fill,
            alignment: 0,
            maximum: 0,
            expression,
            size: 0,
            jump_relocation: 0,
            original_size: 1,
            local_jump: false,
            short_jump: false,
            visiting: false,
        }
    }

    pub(super) fn jump(offset: u64, jump_relocation: u32) -> Self {
        Self {
            jump_relocation,
            original_size: 5,
            ..Self::expression(offset, Kind::Jump, 0, ModuleExpression::default())
        }
    }
}

#[derive(Default)]
pub(super) struct Section {
    pub(super) word_instructions: Vec<u64>,
    pub(super) labels: Vec<CodeLabelReference>,
    pub(super) prefix: Vec<i64>,
    pub(super) deltas: Vec<i64>,
    pub(super) unresolved: OrderedMap<usize, ()>,
    pub(super) fragments: Vec<Fragment>,
}

pub(super) struct ModuleLayout {
    pub(super) sections_: OrderedMap<u32, Section>,
    pub(super) depth_: u32,
    pub(super) fixed_: bool,
    pub(super) live_expressions_: bool,
}

impl ModuleLayout {
    pub(super) fn new() -> Self {
        Self {
            sections_: OrderedMap::new(),
            depth_: 0,
            fixed_: false,
            live_expressions_: false,
        }
    }

    pub(super) fn pending(&self, section: u32) -> bool {
        self.sections_.find_ref(&section).is_some()
    }

    pub(super) fn enable_live_expressions(&mut self) {
        self.live_expressions_ = true;
    }

    pub(super) fn live_expressions(&self) -> bool {
        self.live_expressions_
    }
}
