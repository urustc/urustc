//! [`Module`] builds the shared [`Program`] of `urc-lowir` from the
//! translation's records, which keep the layouts and numbers of the public
//! LowIR C interface: each is rewrapped field by field.

use super::records::{
    AsmAlternative, AsmGroup, AsmImmediate, AsmOperand, AsmPiece, AsmRegister, Assembly, Boundary,
    DataItem, Literal, NO_ID, Parameter,
};
use super::values;
use urc_lowir::ir_symbol_model_h as ir;
use urc_lowir::lowir_assembly_builder_h::{PacketInput, add_assembly, asm_model_h as model};
use urc_lowir::lowir_assembly_functions_cpp::retain_assembly_function;
use urc_lowir::lowir_assembly_h::AssemblyGlobal;
use urc_lowir::lowir_builder_h::{BodyParts, OwnedBodyBuilder};
use urc_lowir::lowir_instruction_h as rec;
use urc_lowir::lowir_program_h::{DataItem as Datum, Global, Program, SymbolKind};
use urc_lowir::lowir_types_h::{DataItemKind, GlobalInit, Type, TypeKind, ValueKind};

/// `CPPGM_BOUNDARY_*`: the bits of a boundary's facts.
const REPEATABLE: u8 = 1;
const NOALIAS_RESULT: u8 = 2;
const THIS_RETURN: u8 = 4;

/// One program under construction.
pub struct Module {
    program: Program,
}

/// The crates report a failed allocation and nothing else.
fn memory<E>(_: E) -> String {
    String::from("the backend's program ran out of memory")
}

fn literal(l: Literal) -> rec::Literal {
    rec::Literal {
        low: l.low,
        high: l.high,
    }
}

fn shape(element: u8, count: u16) -> ir::AggregateShape {
    ir::AggregateShape {
        element: ir::AggregateElement(element),
        count,
        reserved: 0,
    }
}

fn register(r: &AsmRegister) -> model::Register {
    model::Register {
        bank: model::RegisterBank(r.bank),
        number: r.number,
        bits: r.bits,
        offset: r.offset,
    }
}

fn group(g: &AsmGroup) -> model::RegisterGroup {
    model::RegisterGroup {
        first_register: g.first_register,
        register_count: g.register_count,
    }
}

fn immediate(i: &AsmImmediate) -> model::Immediate {
    let bits = |l: Literal| model::Bits {
        low: l.low,
        high: l.high,
    };
    model::Immediate {
        kind: model::ImmediateKind(i.kind),
        is_signed: i.is_signed != 0,
        low: bits(i.low),
        high: bits(i.high),
    }
}

fn alternative(a: &AsmAlternative) -> model::Alternative {
    model::Alternative {
        first_group: a.first_group,
        first_immediate: a.first_immediate,
        matching: a.matching,
        group_count: a.group_count,
        immediate_count: a.immediate_count,
        locations: a.locations,
        early_write: a.early_write != 0,
    }
}

fn operand(o: &AsmOperand) -> model::Operand {
    model::Operand {
        input: o.input,
        output: o.output,
        first_alternative: o.first_alternative,
        alternative_count: o.alternative_count,
        flags: o.flags,
        input_storage: o.input_storage != 0,
        condition: o.condition,
    }
}

fn piece(p: &AsmPiece) -> model::Piece {
    model::Piece {
        kind: model::PieceKind(p.kind),
        format: model::Format(p.format),
        bits: p.bits,
        offset: p.offset,
        operand: p.operand,
        first: p.first,
        count: p.count,
    }
}

impl Module {
    /// An empty program for the Linux x86-64 target.
    pub fn new() -> Result<Module, String> {
        Ok(Module {
            program: Program::new().map_err(memory)?,
        })
    }

    pub fn finish(self) -> Program {
        self.program
    }

    /// Interns `name` and returns its symbol ID.
    pub fn symbol(&mut self, name: &[u8]) -> Result<u32, String> {
        if name.is_empty() || name.contains(&0) {
            return Err(String::from("invalid symbol name"));
        }
        let program = &mut self.program;
        let name = program.intern_name(name).map_err(memory)?;
        program.symbol_for(name).map_err(memory)
    }

    /// States a signature and returns its ID.
    pub fn boundary(
        &mut self,
        result: u64,
        parameters: &[Parameter],
        boundary: &Boundary,
    ) -> Result<u32, String> {
        let program = &mut self.program;
        let signature = rec::Signature {
            first_parameter: program.parameters.len() as u32,
            parameter_count: parameters.len() as u32,
            result: Type(result),
            boundary: ir::FunctionBoundaryMetadata {
                arity: ir::CallArityMode(boundary.arity),
                effects: ir::CallEffectsMode(boundary.effects),
                unwind: ir::CallUnwindMode(boundary.unwind),
                returns: ir::CallReturnMode(boundary.returns),
                repeatable: boundary.facts & REPEATABLE != 0,
                noalias_result: boundary.facts & NOALIAS_RESULT != 0,
                this_return: boundary.facts & THIS_RETURN != 0,
                result_classes: boundary.result_classes,
                result_shape: shape(boundary.result_shape_element, boundary.result_shape_count),
            },
        };
        program.parameters.reserve(parameters.len());
        for p in parameters {
            program.parameters.push(rec::Parameter {
                name: 0,
                r#type: Type(p.ty),
                metadata: ir::ParameterMetadata {
                    pass: ir::ParamPassingMode(p.pass),
                    alias: ir::ParamAliasMode(p.alias),
                    classes: p.classes,
                    shape: shape(p.shape_element, p.shape_count),
                    object_bytes: p.object_bytes,
                },
            });
        }
        program.add_signature(&signature).map_err(memory)
    }

    /// Declares or defines function `symbol`; a definition may follow
    /// its declaration.
    pub fn function(
        &mut self,
        symbol: u32,
        signature: u32,
        binding: u32,
        definition: bool,
    ) -> Result<(), String> {
        let program = &mut self.program;
        let at = symbol as usize;
        if at >= program.symbols.len() || signature as usize >= program.signatures.len() {
            return Err(String::from("invalid function declaration"));
        }
        let stated = program.symbols[at];
        if stated.kind == SymbolKind::Unresolved {
            let kind = match definition {
                true => SymbolKind::FunctionDefinition,
                false => SymbolKind::FunctionDeclaration,
            };
            (program.declare_function(symbol, kind, signature)).map_err(memory)?;
        } else {
            if stated.kind != SymbolKind::FunctionDeclaration || !definition {
                return Err(String::from("duplicate function declaration or definition"));
            }
            if program.functions[stated.detail as usize].signature != signature {
                return Err(String::from("function signature differs from declaration"));
            }
            // Its body is made when it is opened.
            program.symbols[at].kind = SymbolKind::FunctionDefinition;
        }
        program.symbols[at].metadata.facts.binding = ir::SymbolBindingMode(binding as u8);
        Ok(())
    }

    /// Declares or defines global `symbol` with initializer `items`.
    pub fn global(
        &mut self,
        symbol: u32,
        ty: u64,
        (binding, storage): (u32, u32),
        items: &[DataItem],
        declaration: bool,
    ) -> Result<(), String> {
        let program = &mut self.program;
        let at = symbol as usize;
        if at >= program.symbols.len() || program.symbols[at].kind != SymbolKind::Unresolved {
            return Err(String::from("invalid global declaration"));
        }
        let ty = Type(ty);
        let none = rec::Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: rec::Literal { low: 0, high: 0 },
        };
        let global = Global {
            typed: !ty.is_void(),
            r#type: ty,
            init: match declaration {
                true => GlobalInit::None,
                false => GlobalInit::Data,
            },
            constant: none,
            address: 0,
            addend: 0,
            first_item: program.data_items.len() as u32,
            item_count: items.len() as u32,
        };
        program.data_items.reserve(items.len());
        for item in items {
            let ty = Type(item.ty);
            let float = ty.is_float();
            program.data_items.push(Datum {
                kind: DataItemKind(item.kind as u8),
                r#type: ty,
                constant: rec::Constant {
                    kind: match float {
                        true => ValueKind::Float,
                        false => ValueKind::Integer,
                    },
                    float_kind: match float {
                        true => ty.kind(),
                        false => TypeKind::Void,
                    },
                    bits: literal(item.bits),
                },
                address: item.symbol,
                amount: item.amount,
            });
        }
        let kind = match declaration {
            true => SymbolKind::GlobalDeclaration,
            false => SymbolKind::GlobalDefinition,
        };
        (program.declare_global(symbol, kind, &global)).map_err(memory)?;
        let facts = &mut program.symbols[at].metadata.facts;
        facts.binding = ir::SymbolBindingMode(binding as u8);
        facts.storage = ir::GlobalStorageMode(storage as u8);
        Ok(())
    }

    /// States one fact of a declared symbol.
    pub fn symbol_fact(&mut self, symbol: u32, key: u32, value: u32) -> Result<(), String> {
        let program = &mut self.program;
        let Some(stated) = program.symbols.get_mut(symbol as usize) else {
            return Err(String::from("invalid symbol"));
        };
        let facts = &mut stated.metadata.facts;
        match key {
            values::KEY_ROLE => facts.role = ir::SymbolRole(value as u8),
            values::KEY_LINKAGE => facts.linkage = ir::LanguageLinkageMode(value as u8),
            values::KEY_FORCE_INLINE => facts.flags |= ir::SF_FORCE_INLINE.0,
            values::KEY_INLINE_HINT => facts.flags |= ir::SF_INLINE_HINT.0,
            values::KEY_NO_INLINE => facts.flags |= ir::SF_NO_INLINE.0,
            values::KEY_COLD => facts.flags |= ir::SF_COLD.0,
            _ => return Err(String::from("this symbol fact has no typed form")),
        }
        Ok(())
    }

    /// States one name of a declared symbol.
    pub fn symbol_name(&mut self, symbol: u32, key: u32, name: &[u8]) -> Result<(), String> {
        let program = &mut self.program;
        if symbol as usize >= program.symbols.len() {
            return Err(String::from("invalid symbol"));
        }
        let name = program.intern_name(name).map_err(memory)?;
        let metadata = &mut program.symbols[symbol as usize].metadata;
        match key {
            values::KEY_OBJECT => metadata.object = name,
            values::KEY_SECTION => metadata.section = name,
            _ => return Err(String::from("this symbol name has no typed form")),
        }
        Ok(())
    }

    /// States the body of function `symbol` directly from owned buffers.
    pub fn body_owned(&mut self, symbol: u32, blocks: u32, owned: BodyParts) -> Result<(), String> {
        // The crates take a body's blocks from their places: one the
        // body only jumps to has none.
        if owned.layout.len() as u32 != blocks || owned.layout.contains(&NO_ID) {
            return Err(String::from("a block of the body has no place"));
        }
        let program = &mut self.program;
        let mut builder = OwnedBodyBuilder::open(program, symbol).map_err(memory)?;
        let done = builder.with_program_builder(program, |body| match body.commit_owned(owned) {
            Ok(true) => Ok(()),
            Ok(false) => Err(body.construction_error().to_string_lossy().into_owned()),
            Err(error) => Err(memory(error)),
        });
        builder.into_attached(program);
        done
    }

    /// States the body of naked function `symbol`, a declaration the
    /// program's assembly then defines.
    pub fn naked_owned(
        &mut self,
        symbol: u32,
        blocks: u32,
        owned: BodyParts,
    ) -> Result<(), String> {
        self.body_owned(symbol, blocks, owned)?;
        retain_assembly_function(&mut self.program, symbol, model::FunctionUnwind::None)
            .map_err(memory)
    }

    /// States a module assembly block: template `template` invoked on
    /// `arguments`, which name `literals`.
    pub fn module_assembly_owned(
        &mut self,
        template: u32,
        arguments: Vec<rec::Value>,
        literals: Vec<rec::Literal>,
    ) -> Result<(), String> {
        let program = &mut self.program;
        let Some(assembly) = program.assembly.get_mut() else {
            return Err(String::from("module assembly names no template"));
        };
        assembly.globals.push(AssemblyGlobal {
            definition: template,
            arguments,
            literals,
        });
        Ok(())
    }

    /// Defines an assembly template and returns its ID.
    pub fn assembly(&mut self, a: &Assembly<'_>) -> Result<u32, String> {
        let registers: Vec<_> = a.registers.iter().map(register).collect();
        let clobbers: Vec<_> = a.clobbers.iter().map(register).collect();
        let groups: Vec<_> = a.groups.iter().map(group).collect();
        let immediates: Vec<_> = a.immediates.iter().map(immediate).collect();
        let alternatives: Vec<_> = a.alternatives.iter().map(alternative).collect();
        let operands: Vec<_> = a.operands.iter().map(operand).collect();
        let types: Vec<_> = a.operands.iter().map(|o| Type(o.ty)).collect();
        let pieces: Vec<_> = a.pieces.iter().map(piece).collect();
        let packet = PacketInput {
            definition: model::Template {
                dialect: model::Dialect(a.dialect),
                memory: model::Memory(a.memory),
                properties: a.properties,
                state_read: a.state_read,
                state_write: a.state_write,
                argument_count: a.argument_count,
                operand_count: operands.len() as u32,
                piece_count: pieces.len() as u32,
                clobber_count: clobbers.len() as u32,
                ..model::Template::default()
            },
            text: a.text,
            operands: &operands,
            alternatives: &alternatives,
            groups: &groups,
            immediates: &immediates,
            pieces: &pieces,
            registers: &registers,
            clobbers: &clobbers,
        };
        let nowhere = rec::DebugLocation {
            file: 0,
            line: 0,
            column: 0,
            scope: 0,
        };
        add_assembly(&mut self.program, &packet, &types, nowhere).map_err(memory)
    }
}
