//! Assembly syntax and register models.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_imports
)]
use urc_common::*;
#[path = "asm_model.rs"]
pub mod asm_model_h;
#[path = "asm/registers/names.rs"]
pub mod asm_registers_cpp;
#[path = "asm/registers.rs"]
pub mod asm_registers_h;
#[path = "asm/gnu_constraints.rs"]
pub mod assembly_gnu_constraints_cpp;
#[path = "asm/gnu_template.rs"]
pub mod assembly_gnu_template_cpp;
#[path = "asm/module_arguments.rs"]
pub mod assembly_module_arguments_cpp;
#[path = "asm/module_conditions.rs"]
pub mod assembly_module_conditions_cpp;
#[path = "asm/module_expand/expansion.rs"]
pub mod assembly_module_expand_cpp;
#[path = "asm/module_expand.rs"]
pub mod assembly_module_expand_h;
#[path = "asm/module_expression/evaluation.rs"]
pub mod assembly_module_expression_cpp;
#[path = "asm/module_expression.rs"]
pub mod assembly_module_expression_h;
#[path = "asm/module_macros.rs"]
pub mod assembly_module_macros_cpp;
#[path = "asm/module_substitution.rs"]
pub mod assembly_module_substitution_cpp;
#[path = "asm/module_text/spans.rs"]
pub mod assembly_module_text_cpp;
#[path = "asm/module_text.rs"]
pub mod assembly_module_text_h;
#[path = "asm/packet.rs"]
pub mod assembly_packet_h;
#[path = "asm/parser/expressions.rs"]
pub mod assembly_parser_cpp;
#[path = "asm/parser.rs"]
pub mod assembly_parser_h;
#[path = "asm/persistent_map.rs"]
pub mod assembly_persistent_map_h;
#[path = "asm/x86_asm_model.rs"]
pub mod x86_asm_model_h;
