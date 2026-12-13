//! Translation of dev/src/asm/module_expression.h.
use super::{
    asm_model_h::kNoId,
    assembly_module_text_h::{ModuleCursor, ModuleError},
};

pub use super::assembly_module_expression_cpp::{
    assembly_instruction_addend, assembly_instruction_expression, assembly_integer_addend,
    assembly_integer_expression, assembly_module_expression, evaluate_module_expression,
    module_expression, module_expression_cursor, parse_module_expression,
};

#[derive(Clone, Copy)]
pub struct ModuleValue {
    pub bits: u64,
    pub positive: u32,
    pub negative: u32,
}

impl Default for ModuleValue {
    fn default() -> Self {
        Self::new(0)
    }
}

impl ModuleValue {
    pub fn new(bits: u64) -> Self {
        Self {
            bits,
            positive: kNoId,
            negative: kNoId,
        }
    }

    pub fn relocatable(&self) -> bool {
        self.positive != kNoId || self.negative != kNoId
    }
}

pub(super) struct Step {
    pub(super) op: Option<&'static [u8]>,
    pub(super) literal: ModuleValue,
    pub(super) unary: bool,
}

#[derive(Default)]
pub struct ModuleExpression {
    pub(super) steps: Vec<Step>,
    pub(super) line: u32,
    pub(super) column: u32,
    pub has_symbols: bool,
}

pub trait ExpressionSymbols {
    fn expression_symbol(
        &mut self,
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<ModuleValue, ModuleError>;
    fn fold_difference(&mut self, value: &mut ModuleValue) -> Result<(), ModuleError>;
}
