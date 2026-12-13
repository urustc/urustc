//! Translation of dev/src/asm/module_expand.h.
use super::{
    asm_model_h::{Dialect, Register},
    assembly_module_text_h::{ModuleError, ModuleLine},
    assembly_persistent_map_h::PersistentMap,
};
use crate::compat::{
    byte_string::ByteString,
    ordered_map::OrderedMap,
    shared::{InplaceShared, Shared},
};
use std::cell::{Cell, RefCell};

pub use super::assembly_module_arguments_cpp::module_arguments;
pub use super::assembly_module_conditions_cpp::{module_condition, module_text_condition};
pub use super::assembly_module_expand_cpp::{module_block_end, module_macro_name};
pub(super) use super::assembly_module_substitution_cpp::substitute_module;

pub trait ExpansionLayout {
    fn emit_expanded(&mut self, line: &ModuleLine) -> Result<(), ModuleError>;
    fn expansion_expression(&mut self, line: &ModuleLine, first: u32) -> Result<u64, ModuleError>;
    fn expansion_condition(
        &mut self,
        kind: &[u8],
        line: &ModuleLine,
        first: u32,
    ) -> Result<bool, ModuleError>;
    fn expansion_defined(&self, name: &[u8]) -> bool;
}

#[derive(Default)]
pub struct ExpansionBudget {
    pub unique: Cell<u64>,
    pub work: Cell<u64>,
    pub bytes: Cell<u64>,
}

#[derive(Clone)]
pub struct ModuleExpander {
    pub(super) budget_: InplaceShared<ExpansionBudget>,
    pub(super) registers_: PersistentMap<Register>,
    pub(super) constants_: PersistentMap<u64>,
    pub(super) macros_: PersistentMap<Shared<Macro>>,
    pub(super) dialect_: Dialect,
}

impl ModuleExpander {
    pub fn new(budget: Option<InplaceShared<ExpansionBudget>>) -> Result<Self, ModuleError> {
        let budget_ = match budget {
            Some(budget) => budget,
            None => {
                InplaceShared::try_new_with(|| Ok::<_, ModuleError>(ExpansionBudget::default()))?
            }
        };
        Ok(Self {
            macros_: PersistentMap::default(),
            constants_: PersistentMap::default(),
            registers_: PersistentMap::default(),
            budget_,
            dialect_: Dialect::Att,
        })
    }

    pub fn with_dialect(dialect: Dialect) -> Result<Self, ModuleError> {
        let mut result = Self::new(None)?;
        result.dialect_ = dialect;
        Ok(result)
    }
}

pub(super) struct Output<'a> {
    pub(super) lines: Vec<ModuleLine>,
    pub(super) layout: Option<&'a mut dyn ExpansionLayout>,
}

pub(super) struct Formal {
    pub(super) fallback: ModuleLine,
    pub(super) name: ByteString,
    pub(super) required: bool,
    pub(super) variable: bool,
}

impl Default for Formal {
    fn default() -> Self {
        Self {
            fallback: ModuleLine::default(),
            name: ByteString::new(),
            required: false,
            variable: false,
        }
    }
}

#[derive(Default)]
pub(super) struct Macro {
    pub(super) body: Vec<ModuleLine>,
    pub(super) formals: Vec<Formal>,
    pub(super) executions: Cell<u64>,
}

// The lookup borrows immutable key bytes from the invocation's retained
// definition or repetition name. The tree owns the corresponding C++ key
// copies alongside the values, with allocation inside emplace.
pub(super) type Bindings<'a> = OrderedMap<&'a [u8], (RefCell<ModuleLine>, ByteString)>;
